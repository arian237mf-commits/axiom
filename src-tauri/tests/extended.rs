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
