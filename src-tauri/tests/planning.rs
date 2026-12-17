mod common;
use common::Case;
use serde_json::{Value, json};
fn plan() -> Value {
    let mut p: Value =
        serde_json::from_str(include_str!("../../schemas/plan-template.json")).unwrap();
    p["plan"] =
        json!({"title":"Year","start_date":"2026-01-01","end_date":"2026-12-31","status":"draft"});
    p["goals"] = json!([{"key":"a","title":"A","area_key":"math"},{"key":"b","title":"B","parent_key":"a","area_key":"math","weight":3,"metrics":[{"key":"v","title":"count","type":"quantity","baseline":4,"target":8}]}]);
    p["milestones"] = json!([{"key":"s","goal_key":"a","title":"proof","metrics":[{"key":"m","title":"early","type":"checkpoint"}]}]);
    p["goal_dependencies"] = json!([{"key":"ab","goal_key":"b","prerequisite_key":"a"}]);
    p["periods"] = json!([{"key":"w","title":"Week 1","kind":"weekly","goal_key":"a","start_date":"2026-01-01","end_date":"2026-01-07"}]);
    p
}
#[test]
fn tree_and_change_impact() {
    let mut c = Case::default();
    let mut doc = plan();
    let mut cycle = doc.clone();
    cycle["goal_dependencies"]
        .as_array_mut()
        .unwrap()
        .push(json!({"key":"ba","goal_key":"a","prerequisite_key":"b"}));
    assert!(c.tryit("draft", json!({"doc":cycle})).is_err());
    c.go("draft", json!({"doc":doc}));
    let old = c.go("publish", json!({}));
    assert!(
        c.tryit(
            "archive_version",
            json!({"id":old,"reason":"bad","confirm":true})
        )
        .is_err()
    );
    let rows = c.list("goal_metrics");
    for (title, value, coverage) in [("early", 1, 0.25), ("count", 6, 1.0)] {
        let m = rows
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["title"] == title)
            .unwrap();
        c.save("metric_observations",json!({"metric_id":m["id"],"observed_date":"2026-02-01","value":value,"evidence":"verified work"}));
        let r = c.go("state", json!({"route":"goals"}));
        let parent = &r["strategy"]["scores"][0];
        assert_eq!(parent["coverage"], coverage);
        assert_eq!(parent["milestones"][0]["value"], 1.0);
        if title == "count" {
            assert_eq!(parent["value"], 0.625);
        }
    }
    doc["goals"][1]["title"] = json!("B2");
    c.go("draft", json!({"doc":doc}));
    let id = c.go("request_change", json!({"reason":"clarify"}));
    assert!(
        c.list("change_requests")[0]["impact_json"]
            .as_str()
            .unwrap()
            .contains("modified")
    );
    c.go(
        "decide",
        json!({"id":id,"decision":"approved","override":true}),
    );
    c.go("apply", json!({"id":id}));
    c.go(
        "archive_version",
        json!({"id":old,"reason":"superseded","confirm":true}),
    );
    c.restart();
    let r = c.go("state", json!({"route":"goals"}));
    assert_eq!(r["strategy"]["versions"][1]["archive_reason"], "superseded");
    assert_eq!(r["strategy"]["scores"][0]["value"], 0.625);
}

#[test]
fn weekly_capacity_and_atomic_replan() {
    let mut c = Case::default();
    for i in 0..6 {
        c.save(
            "tasks",
            json!({"title":format!("job{i}"),"status":"todo","estimated_minutes":30}),
        );
    }
    let input = json!({"date":"2027-01-02","mode":"standard","start":"09:00","end":"10:00","reserve":0,"weekly_cap":90});
    let rev = c.rev();
    let p = c.go("preview_week", json!({"input":input}));
    assert_eq!(rev, c.rev());
    assert_eq!(p, c.go("preview_week", json!({"input":input})));
    assert_eq!(p["total"], 90);
    assert_eq!(p["days"][0]["plan"]["total"], 60);
    assert_eq!(p["days"][1]["plan"]["total"], 30);
    assert_eq!(p["days"][2]["plan"]["capacity"], 0);
    c.go("accept_week", json!({"input":input,"proposal":p}));
    assert_eq!(c.list("daily_plans").as_array().unwrap().len(), 7);
    let ids = c.list("daily_plan_items");
    assert_eq!(
        ids.as_array()
            .unwrap()
            .iter()
            .map(|v| v["task_id"].as_str().unwrap())
            .collect::<std::collections::HashSet<_>>()
            .len(),
        3
    );
    assert!(
        c.tryit("accept_week", json!({"input":input,"proposal":p}))
            .is_err()
    );
    assert_eq!(c.list("daily_plan_items"), ids);
}
#[test]
fn rest_and_manual_slots() {
    let mut c = Case::default();
    let id = c.save(
        "tasks",
        json!({"title":"early","status":"todo","estimated_minutes":15}),
    );
    c.save("calendar_events",json!({"title":"protected","kind":"rest","fixed":0,"start_date":"2027-01-03","timezone":"UTC","start":"09:15","end":"09:45"}));
    let mut input = json!({"date":"2027-01-03","mode":"standard","start":"09:00","end":"10:00","reserve":0,"manual_task":id,"manual_start":"09:30"});
    assert!(c.tryit("proposal", input.clone()).is_err());
    input["manual_start"] = json!("09:45");
    let p = c.go("proposal", input.clone());
    assert_eq!(p["total"], 15);
    assert_eq!(p["capacity"], 30);
    c.save(
        "interruptions",
        json!({"status":"pause","start_date":"2027-01-03"}),
    );
    input["cap"] = json!(90);
    assert!(c.tryit("proposal", input).is_err());
}

#[test]
fn historical_and_temporary_targets() {
    let mut a = Case::default();
    let mut doc = plan();
    a.go("draft", json!({"doc":doc}));
    a.go("publish", json!({}));
    let id: String = a
        .db()
        .query_row("select row_id from plan_keys where key='math'", [], |r| {
            r.get(0)
        })
        .unwrap();
    a.go(
        "settings",
        json!({"timezone":"UTC","locale":"en","sample_minutes":0,"sample_days":1,"window_days":3}),
    );
    a.now += 3_600_000;
    a.save("study_sessions",json!({"title":"practice","local_date":"2026-12-16","start":"00:00","duration_seconds":1800,"area_id":id}));
    let range = json!({"from":"2026-12-16","to":"2026-12-16"});
    let make = |n| json!({"title":"exam","start_date":"2026-12-16","end_date":"2026-12-17","reason":"exam","shares_json":json!({id.clone():n}).to_string()});
    assert!(
        a.tryit(
            "save",
            json!({"table":"allocation_exceptions","data":make(9999)})
        )
        .is_err()
    );
    a.save("allocation_exceptions", make(10000));
    assert!(
        a.tryit(
            "save",
            json!({"table":"allocation_exceptions","data":make(10000)})
        )
        .is_err()
    );
    a.now += 86_400_000;
    doc["areas"][0]["allocation_bp"] = json!(4500);
    doc["areas"][1]["allocation_bp"] =
        json!(doc["areas"][1]["allocation_bp"].as_i64().unwrap() + 1000);
    a.go("draft", json!({"doc":doc}));
    let req = a.go("request_change", json!({"reason":"rebalance"}));
    a.go(
        "decide",
        json!({"id":req,"decision":"approved","override":true}),
    );
    a.go("apply", json!({"id":req}));
    let r = a.go("report", range);
    assert_eq!(r["distribution"]["areas"][&id]["target"], 5500);
    assert_eq!(r["distribution"]["adjusted"]["drift"], 0.);
    assert_eq!(r["comparison"]["recommend"], false);
    assert_eq!(r["comparison"]["windows"][1]["from"], "2026-12-14");
    let r = a.go("report", json!({"from":"2026-12-16","to":"2026-12-17"}));
    assert_eq!(r["distribution"]["areas"][&id]["target"], 5000);
}
#[test]
fn long_gap_recovery() {
    let mut a = Case::default();
    a.save(
        "tasks",
        json!({"title":"essential","status":"todo","estimated_minutes":15}),
    );
    for d in 17..=19 {
        let input =
            json!({"date":format!("2026-12-{d}"),"start":"09:00","end":"10:30","mode":"standard"});
        let p = a.go("proposal", input.clone());
        a.go("accept", json!({"input":input,"proposal":p}));
    }
    a.now += 400 * 86_400_000;
    let r = a.go("report", json!({}));
    assert_eq!(r["recover"], true);
    assert_eq!(r["restart"]["missed"], 3);
    assert_eq!(a.list("tasks").as_array().unwrap().len(), 1);
    a.save(
        "interruptions",
        json!({"start_date":"2027-11-01","status":"pause"}),
    );
    assert_eq!(a.go("report", json!({}))["recover"], false);
}
