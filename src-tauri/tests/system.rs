mod common;
use common::Case;
use serde_json::{Value as V, json};
const DAY: i64 = 86400000;
fn input() -> V {
    json!({"date":"2026-12-16","start":"09:00","end":"10:00","reserve":0,"mode":"standard"})
}
fn nav(c: &mut Case) -> V {
    c.go("navigate", json!({"input":input()}))
}
fn task(c: &mut Case, title: &str, minutes: i64) -> V {
    c.save(
        "tasks",
        json!({"title":title,"status":"todo","estimated_minutes":minutes}),
    )
}
fn plan(c: &mut Case) -> (V, V) {
    let mut d: V = serde_json::from_str(include_str!("../../schemas/plan-template.json")).unwrap();
    d["plan"] = json!({"title":"Fixture","start_date":"2026-01-01","end_date":"2026-12-31","status":"draft"});
    d["goals"] = json!([{"key":"root","title":"root","area_key":"math"}]);
    for key in ["first", "second", "third"] {
        d["goals"].as_array_mut().unwrap().push(json!({"key":key,"parent_key":"root","title":key,"area_key":"math","metrics":[{"key":format!("m{key}"),"title":key,"type":"quantity","baseline":0,"target":10}]}));
    }
    d["task_templates"] = json!([{"key":"work","title":"work","area_key":"math","goal_key":"first","estimated_minutes":10}]);
    c.go("draft", json!({"doc":d}));
    let id = c.go("publish", json!({}));
    (d, id)
}
fn require(c: &mut Case, t: &V, node: &V) {
    c.save(
        "task_knowledge_links",
        json!({"task_id":t,"node_id":node,"hard":1,"required_level":3}),
    );
}
fn assess(c: &mut Case, node: &V) -> V {
    let id=c.save("assessments",json!({"node_id":node,"title":"test","type":"exam","assessed_date":"2026-12-16","rubric":"proof","source":"paper","result":"pass"}));
    c.save("mastery_evidence",json!({"node_id":node,"assessment_id":id,"effective_date":"2026-12-16","claimed_level":3,"verified":1,"evidence_kind":"assessment","notes":"proof"}));
    id
}
fn missed(c: &mut Case) {
    for i in 17..=19 {
        let mut cfg = input();
        cfg["date"] = json!(format!("2026-12-{i}"));
        let p = c.go("proposal", cfg.clone());
        c.go("accept", json!({"input":cfg,"proposal":p}));
    }
}
#[test]
fn a_exam_after_gap() {
    let mut c = Case::default();
    let t = task(&mut c, "assignment", 20);
    let small = task(&mut c, "review outline", 10);
    missed(&mut c);
    c.now += 21 * DAY;
    let node = c.save("knowledge_nodes", json!({"title":"lemma"}));
    require(&mut c, &t, &node);
    c.save("calendar_events",json!({"title":"exam","kind":"exam","all_day":1,"start_date":"2027-01-08","timezone":"UTC"}));
    c.save(
        "interruptions",
        json!({"status":"exception","start_date":"2027-01-06","capacity_override":10}),
    );
    let n = nav(&mut c);
    assert_eq!(n["state"], "recovery");
    assert_eq!(n["capacity"], 10);
    assert_eq!(n["exams"][0]["title"], "exam");
    assert_eq!(n["requirements"][0]["ready"], false);
    assert_eq!(n["recommended"]["id"], small);
    assert!(c.tryit("complete", json!({"id":t,"confirm":true})).is_err());
}
#[test]
fn b_deadline_review_research() {
    let mut c = Case::default();
    let id=c.save("projects",json!({"title":"lab","status":"active","project_type":"research","next_action":"replicate"}));
    c.save(
        "tasks",
        json!({"title":"trial","status":"todo","project_id":id,"estimated_minutes":15}),
    );
    c.save(
        "review_items",
        json!({"front":"term","due_date":"2026-12-16"}),
    );
    let fixed=c.save("tasks",json!({"title":"submit","fixed":1,"due_date":"2026-12-16","due_time":"10:00","status":"todo","estimated_minutes":60}));
    let n = nav(&mut c);
    assert_eq!(n["recommended"]["id"], fixed);
    assert_eq!(n["deferred_reviews"], 1);
    assert_eq!(n["projects"][0]["id"], id);
    assert_eq!(n["actions"].as_array().unwrap().len(), 1);
    assert!(
        n["adjustments"]
            .as_array()
            .unwrap()
            .contains(&json!("research_scope"))
    );
}
#[test]
fn c_chapter_imbalance() {
    let mut c = Case::default();
    let a = c.save(
        "knowledge_nodes",
        json!({"title":"a","chapter":"1","course_scope_key":"x","sort_order":1}),
    );
    c.save(
        "knowledge_nodes",
        json!({"title":"b","chapter":"2","course_scope_key":"x","sort_order":2}),
    );
    for day in [13, 14, 15] {
        c.save("study_sessions",json!({"node_id":a,"title":"practice","start":"10:00","duration_seconds":600,"outcome":"exercise","local_date":format!("2026-12-{day}")}));
    }
    assert_eq!(
        c.go("state", json!({"route":"study"}))["atlas"]["imbalance"],
        json!([])
    );
    c.go(
        "settings",
        json!({"timezone":"UTC","locale":"en","confirmed_courses":"x"}),
    );
    let r = c.go("state", json!({"route":"study"}));
    assert_eq!(r["atlas"]["imbalance"][0]["neglected"], json!(["2"]));
    assert_eq!(r["atlas"]["imbalance"][0]["sessions"], 3);
    assert!(r["atlas"]["imbalance"][0]["depth"].is_null());
}
#[test]
fn d_ninety_day_triage() {
    let mut c = Case::default();
    let essential=c.save("tasks",json!({"title":"essential","status":"todo","priority":"critical","due_date":"2026-12-19","estimated_minutes":10}));
    let fixed=c.save("tasks",json!({"title":"deadline","status":"todo","fixed":1,"due_date":"2026-12-18","estimated_minutes":5}));
    let pr = c.save(
        "projects",
        json!({"title":"old","project_type":"research","status":"archived","reason":"obsolete"}),
    );
    let old=c.save("tasks",json!({"title":"obsolete","project_id":pr,"due_date":"2026-12-17","status":"todo","estimated_minutes":60}));
    missed(&mut c);
    for series in 0..2 {
        let template = task(&mut c, &format!("repeat {series}"), 10);
        let rule = c.save(
            "recurrence_rules",
            json!({"task_id":template,"title":"routine","frequency":"daily","start_date":"2026-12-16"}),
        );
        for i in 0..65 {
            let day =
                chrono::NaiveDate::from_ymd_opt(2026, 12, 16).unwrap() + chrono::Duration::days(i);
            c.go("occurrence", json!({"id":rule,"date":day}));
        }
    }
    c.now += 90 * DAY;
    let n = nav(&mut c);
    assert_eq!(n["state"], "recovery");
    let rows = n["backlog"].as_array().unwrap();
    assert_eq!(rows.len(), 133);
    assert!(
        rows.iter()
            .any(|r| r["id"] == old && r["triage"] == "obsolete")
    );
    assert_eq!(rows[0]["id"], fixed);
    let changes: Vec<_> = rows
        .iter()
        .filter(|r| r["triage"] == "expired")
        .map(|r| json!({"id":r["id"],"action":"skip"}))
        .collect();
    assert_eq!(changes.len(), 130);
    let mut p = json!({"input":n["input"],"changes":changes});
    let rev = c.rev();
    let preview = c.go("preview_recovery", p.clone());
    assert_eq!(rev, c.rev());
    assert_eq!(preview["blocks"][0]["id"], essential);
    assert!(
        preview["conflicts"]
            .as_array()
            .unwrap()
            .contains(&json!("deadline"))
    );
    p["proposal"] = preview;
    let mut changed = p.clone();
    changed["changes"].as_array_mut().unwrap().pop();
    assert!(c.tryit("recover", changed).is_err());
    assert_eq!(rev, c.rev());
    c.go("recover", p);
    c.restart();
    let r = c.go("state", json!({"route":"recovery"}));
    assert_eq!(r["overdue"].as_array().unwrap().len(), 3);
    assert_eq!(r["recoveries"][0]["changes"], 130);
    assert_eq!(r["report"]["recover"], false);
}
#[test]
fn e_new_evidence_unlocks() {
    let mut c = Case::default();
    let x = c.save("knowledge_nodes", json!({"title":"foundation"}));
    let y = c.save("knowledge_nodes", json!({"title":"lemma"}));
    c.save("knowledge_edges",json!({"from_node_id":x,"to_node_id":y,"edge_type":"prerequisite","hard":1,"required_level":3}));
    let t = task(&mut c, "proof", 20);
    require(&mut c, &t, &y);
    assess(&mut c, &y);
    assert!(nav(&mut c)["recommended"].is_null());
    let assessment = assess(&mut c, &x);
    c.restart();
    let n = nav(&mut c);
    assert_eq!(n["recommended"]["id"], t);
    assert!(
        n["requirements"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["assessment_id"] == assessment && x["ready"] == true)
    );
}
#[test]
fn f_versioned_restoration() {
    let mut c = Case::default();
    let (d, first) = plan(&mut c);
    let task = c.list("tasks")[0].clone();
    let metric = c
        .list("goal_metrics")
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["title"] == "first")
        .unwrap()
        .clone();
    c.save(
        "metric_observations",
        json!({"metric_id":metric["id"],"evidence":"test","observed_date":"2026-12-16","value":5}),
    );
    let mut change = d.clone();
    change["goals"][1]["metrics"][0]["target"] = json!(20);
    change["task_templates"][0]["goal_key"] = json!("second");
    for (i, doc) in [change, d].iter().enumerate() {
        c.go("draft", json!({"doc":doc}));
        assert!(c.tryit("publish", json!({})).is_err());
        let id = c.go("request_change", json!({"reason":"scope"}));
        assert!(c.tryit("apply", json!({"id":id})).is_err());
        assert!(
            c.tryit("decide", json!({"id":id,"decision":"approved"}))
                .is_err()
        );
        c.go(
            "decide",
            json!({"id":id,"decision":"approved","override":true}),
        );
        c.go("apply", json!({"id":id}));
        let current = c.go("record", json!({"table":"tasks","id":task["id"]}));
        assert_eq!(current["goal_id"] == task["goal_id"], i == 1);
        if i == 0 {
            c.save("metric_observations",json!({"metric_id":metric["id"],"evidence":"second","observed_date":"2026-12-16","value":8}));
        }
    }
    c.restart();
    assert_eq!(c.go("version_scores", json!({"id":first}))[0]["value"], 0.5);
    let s = c.go("state", json!({"route":"goals"}));
    assert_eq!(s["strategy"]["versions"].as_array().unwrap().len(), 3);
    assert_eq!(s["strategy"]["scores"][0]["value"], 0.8);
}
#[test]
fn g_shared_evidence() {
    let mut c = Case::default();
    plan(&mut c);
    let node = c.save("knowledge_nodes", json!({"title":"concept"}));
    let a = assess(&mut c, &node);
    for m in c.list("goal_metrics").as_array().unwrap() {
        let shared = m["title"] != "third";
        c.save("metric_observations",json!({"metric_id":m["id"],"evidence":"same text","source":if shared{format!("assessment:{}",a.as_str().unwrap())}else{"different".into()},"observed_date":"2026-12-16","value":if shared{10}else{0}}));
    }
    let n = nav(&mut c);
    assert_eq!(n["goals"][0]["value"], 0.5);
    assert_eq!(n["goals"][0]["coverage"], 1.0);
    assert_eq!(n["goals"][0]["sources"].as_array().unwrap().len(), 2);
}
#[test]
fn h_uncertainty() {
    let mut c = Case::default();
    let rev = c.rev();
    let n = c.go("navigate", json!({}));
    assert_eq!(rev, c.rev());
    assert!(n["recommended"].is_null() && n["alignment"]["drift"].is_null());
    for m in ["assessment", "capacity", "activity", "strategy"] {
        assert!(n["missing"].as_array().unwrap().contains(&json!(m)));
    }
}
#[test]
fn i_closed_loop_restore() {
    let mut c = Case::default();
    let (_, version) = plan(&mut c);
    let n = nav(&mut c);
    c.go(
        "accept",
        json!({"input":n["input"],"proposal":n["proposal"]}),
    );
    let id = c.go(
        "start",
        json!({"task_id":n["recommended"]["id"],"mode":"quick"}),
    );
    for _ in 0..10 {
        c.now += 30000;
        c.go("heartbeat", json!({"id":id}));
    }
    c.go(
        "finish",
        json!({"id":id,"complete":true,"outcome":"completed"}),
    );
    let node = c.save("knowledge_nodes", json!({"title":"topic"}));
    assess(&mut c, &node);
    c.go(
        "record_review",
        json!({"kind":"weekly","next_action":"next","create_followup":true}),
    );
    assert!(
        c.list("tasks")
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["title"] == "next")
    );
    missed(&mut c);
    c.now += 7 * DAY;
    let n = nav(&mut c);
    assert_eq!(n["state"], "recovery");
    let mut p = json!({"input":n["input"],"changes":[]});
    p["proposal"] = c.go("preview_recovery", p.clone());
    c.go("recover", p);
    let backup = c.go("backup", json!({}));
    task(&mut c, "after", 5);
    c.go(
        "replace",
        json!({"name":backup["name"],"confirm":"RESTORE"}),
    );
    c.restart();
    assert_eq!(nav(&mut c)["version"], version);
    for t in [
        "study_sessions",
        "assessments",
        "mastery_evidence",
        "recovery_runs",
        "periodic_reviews",
    ] {
        assert_eq!(c.list(t).as_array().unwrap().len(), 1);
    }
    assert_eq!(c.list("tasks").as_array().unwrap().len(), 2);
    assert_eq!(c.go("health", json!({}))["integrity"], "ok");
}
#[test]
fn j_temporary_exception() {
    let mut c = Case::default();
    let (_, version) = plan(&mut c);
    let area = c.list("life_areas")[0]["id"].clone();
    c.save("allocation_exceptions",json!({"title":"exam","reason":"exam","start_date":"2026-12-16","end_date":"2026-12-19","shares_json":json!({area.as_str().unwrap():10000}).to_string()}));
    c.save(
        "interruptions",
        json!({"status":"exception","start_date":"2026-12-16","capacity_override":15}),
    );
    let urgent=c.save("tasks",json!({"title":"submit","status":"todo","fixed":1,"estimated_minutes":15,"due_date":"2026-12-16"}));
    let n = nav(&mut c);
    assert_eq!(n["capacity"], 15);
    assert_eq!(n["recommended"]["id"], urgent);
    assert!(n["alignment"]["adjusted"].is_object());
    c.go(
        "accept",
        json!({"input":n["input"],"proposal":n["proposal"]}),
    );
    assert_eq!(nav(&mut c)["version"], version);
    assert_eq!(c.list("plan_versions").as_array().unwrap().len(), 1);
}
