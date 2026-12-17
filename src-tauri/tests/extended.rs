mod common;
use common::Case;
use serde_json::json;
#[test]
fn bounded_reviews_and_history() {
    let mut a = Case::default();
    for days in [
        "1,2,3",
        "1,2,3,3,4,5,6,7",
        "0,1,2,3,4,5,6,7",
        "1,2,3,4,5,6,7,99999",
    ] {
        assert!(
            a.tryit(
                "settings",
                json!({"locale":"en","timezone":"UTC","review_days":days})
            )
            .is_err()
        );
    }
    a.go(
        "settings",
        json!({"locale":"en","timezone":"UTC","review_days":"2,4,7,14,30,60,90,180","review_limit":1}),
    );
    for f in ["first", "second"] {
        a.save("flashcards", json!({"front":f,"back":"answer"}));
    }
    let q = a.go("state", json!({"route":"study"}))["queue"].clone();
    assert_eq!(q.as_array().unwrap().len(), 1);
    a.go("grade", json!({"id":q[0]["id"],"outcome":"good"}));
    assert_eq!(a.list("review_logs")[0]["due_after"], "2026-12-18");
    assert_eq!(a.go("state", json!({"route":"study"}))["queue"], json!([]));
    let other = a
        .list("review_items")
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["stage"] == 0)
        .unwrap()["id"]
        .clone();
    assert!(
        a.tryit("grade", json!({"id":other,"outcome":"good"}))
            .is_err()
    );
    a.now += 86_400_000;
    a.go("grade", json!({"id":other,"outcome":"good"}));
    assert_eq!(a.list("review_policies").as_array().unwrap().len(), 1);
}
#[test]
fn prerequisite_closure_and_freshness() {
    let mut a = Case::default();
    let x = a.save("knowledge_nodes", json!({"title":"start"}));
    let y = a.save("knowledge_nodes", json!({"title":"middle"}));
    let z = a.save("knowledge_nodes", json!({"title":"target"}));
    for (u, v) in [(&x, &y), (&y, &z)] {
        a.save(
            "knowledge_edges",
            json!({"from_node_id":u,"to_node_id":v,"edge_type":"prerequisite"}),
        );
    }
    let id=a.save("assessments",json!({"node_id":x,"assessed_date":"2025-01-01","type":"exam","title":"Exam","rubric":"proof","source":"paper","result":"pass"}));
    a.save("mastery_evidence",json!({"node_id":x,"assessment_id":id,"claimed_level":3,"verified":1,"evidence_kind":"assessment","notes":"independent proof","effective_date":"2025-01-01"}));
    for d in [json!({"node_id":y}), json!({"assessed_date":"2026-01-01"})] {
        assert!(
            a.tryit("save", json!({"table":"assessments","id":id,"data":d}))
                .is_err()
        );
    }
    let r = a.go("path_for", json!({"id":z}));
    assert_eq!(r["path"].as_array().unwrap().len(), 2);
    assert_eq!(r["path"][1]["level"], 3);
    let atlas = a.go("state", json!({"route":"knowledge"}));
    let topic = atlas["atlas"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|k| k["id"] == x)
        .unwrap();
    assert_eq!(topic["stale"], 1);
    assert_eq!(topic["level"], 3);
    assert_eq!(
        a.go("path_for", json!({"id":x}))["history"][0]["result"],
        "pass"
    );
}

#[test]
fn no_coverage_warning_without_confirmed_scope() {
    let mut a = Case::default();
    let area = a.save("life_areas", json!({"title":"test"}));
    a.save(
        "knowledge_nodes",
        json!({"title":"topic","course_scope_key":"c1","area_id":area}),
    );
    a.save("calendar_events",json!({"title":"exam","kind":"exam","start_date":"2026-12-27","all_day":1,"timezone":"UTC","area_id":area}));
    let warnings =
        |a: &mut Case| a.go("state", json!({"route":"study"}))["atlas"]["warnings"].clone();
    assert_eq!(warnings(&mut a), json!([]));
    a.go(
        "settings",
        json!({"timezone":"UTC","locale":"en","confirmed_courses":"c1"}),
    );
    assert_eq!(warnings(&mut a)[0]["open"], 1);
    a.go(
        "settings",
        json!({"timezone":"UTC","locale":"en","confirmed_courses":"c1","exam_days":5}),
    );
    assert_eq!(warnings(&mut a), json!([]));
}

#[test]
fn languages_projects_and_focus_context() {
    let mut a = Case::default();
    let l = a.save("languages", json!({"title":"A","code":"aa","active":1}));
    let b = a.save("languages", json!({"title":"B","code":"bb","active":0}));
    let skill = a.save(
        "language_skills",
        json!({"title":"Reading","language_id":l}),
    );
    for lang in [&l, &b] {
        a.save(
            "flashcards",
            json!({"front":"word","back":"meaning","language_id":lang}),
        );
        assert_eq!(a.tryit("save",json!({"table":"language_records","data":{"title":"passage","kind":"reading","local_date":"2026-11-01","language_id":lang,"skill_id":skill}})).is_ok(),*lang==l);
    }
    let state = a.go("state", json!({"route":"languages"}));
    assert_eq!(state["queue"].as_array().unwrap().len(), 1);
    assert_eq!(state["tracks"][0]["practice"], 1);
    assert_eq!(state["tracks"][1]["practice"], 0);
    let x = a.save(
        "projects",
        json!({"title":"x","project_type":"research","status":"draft"}),
    );
    let y = a.save(
        "projects",
        json!({"title":"y","project_type":"research","status":"draft"}),
    );
    a.save(
        "project_dependencies",
        json!({"prerequisite_id":x,"project_id":y}),
    );
    assert!(
        a.tryit(
            "save",
            json!({"table":"project_dependencies","data":{"prerequisite_id":y,"project_id":x}})
        )
        .is_err()
    );
    a.go(
        "save",
        json!({"table":"projects","id":x,"data":{"status":"active","next_action":"review"}}),
    );
    assert_eq!(
        a.go("history", json!({"table":"projects","id":x}))
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let id = a.go(
        "start",
        json!({"mode":"free","project_id":x,"language_id":l}),
    );
    a.go(
        "settings",
        json!({"locale":"en","timezone":"America/New_York"}),
    );
    a.now += 20_000;
    a.go("finish", json!({"id":id}));
    assert_eq!(a.list("focus_contexts")[0]["project_id"], x);
    assert_eq!(a.list("study_sessions")[0]["timezone"], "UTC");
    assert_eq!(
        a.go("state", json!({"route":"languages"}))["tracks"][0]["seconds"],
        20
    );
}

#[test]
fn outcome_trends_and_immutable_review() {
    let mut a = Case::default();
    let x = a.save(
        "projects",
        json!({"title":"study","project_type":"research","status":"draft"}),
    );
    let e = a.save("experiments", json!({"project_id":x,"title":"trial"}));
    a.save("experiment_results",json!({"experiment_id":e,"metric_name":"error","unit":"m","outcome":"negative","notes":"uncertainty","next_action":"adjust","observed_date":"2026-12-15"}));
    a.save("assessments",json!({"title":"proof","type":"exam","rubric":"steps","source":"paper","result":"partial","assessed_date":"2026-12-13"}));
    a.save("flashcards", json!({"front":"word","back":"meaning"}));
    let id = a.list("review_items")[0]["id"].clone();
    a.go("grade", json!({"id":id,"outcome":"again"}));
    a.go("record_review", json!({"kind":"weekly","notes":"reflect"}));
    let r: serde_json::Value = serde_json::from_str(
        a.list("periodic_reviews")[0]["snapshot_json"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert_eq!(r["recall"][0]["attempts"], 1);
    assert_eq!(r["research"][0]["outcome"], "negative");
    assert_eq!(r["assessments"][0]["result"], "partial");
    assert_eq!(
        a.go("report", json!({"from":"2026-12-16"}))["research"],
        json!([])
    );
    a.go(
        "save",
        json!({"table":"projects","id":x,"data":{"status":"archived"}}),
    );
    assert_eq!(a.go("report", json!({}))["research"], r["research"]);
}
#[test]
fn drift_simplex_properties() {
    use axiom::engines::metrics::drift;
    for p in (0..=10000).step_by(25) {
        for q in (0..=10000).step_by(250) {
            let d = drift(&[p, 10000 - p], &[q, 10000 - q]).unwrap();
            assert!((0.0..=1.0).contains(&d));
            assert!((d - (p - q).abs() as f64 / 10000.).abs() < 1e-12);
            assert_eq!(Some(d), drift(&[10000 - p, p], &[(10000 - q) * 13, q * 13]));
        }
    }
}
