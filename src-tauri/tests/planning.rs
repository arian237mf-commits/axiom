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
