mod common;
use common::Case;
use serde_json::{Value as V, json};
#[test]
fn annual_to_backup() {
    let mut a = Case {
        now: chrono::DateTime::parse_from_rfc3339("2027-01-01T08:00:00Z")
            .unwrap()
            .timestamp_millis(),
        ..Default::default()
    };
    let mut d: V = serde_json::from_str(include_str!("../../schemas/plan-template.json")).unwrap();
    d["plan"]["start_date"] = json!("2027-01-01");
    d["plan"]["end_date"] = json!("2027-12-31");
    d["goals"] = json!([{"key":"analysis","title":"تحلیل","area_key":"math","metrics":[{"key":"proof","type":"count","title":"برهان","baseline":0,"target":4}]}]);
    d["task_templates"] = json!([{"key":"exercise","title":"تمرین","area_key":"math","goal_key":"analysis","due_date":"2027-01-01","estimated_minutes":15}]);
    a.go("draft", json!({"doc":d}));
    a.go("publish", json!({}));
    let node = a.list("knowledge_nodes")[0]["id"].clone();
    let input = json!({"date":"2027-01-01","start":"09:00","end":"10:00","mode":"standard"});
    let proposal = a.go("proposal", input.clone());
    assert_eq!(proposal["total"], 15);
    a.go("accept", json!({"proposal":proposal,"input":input}));
    let task = a.go("dashboard", json!({}))["tasks"][0]["id"].clone();
    assert!(task.is_string());
    let id = a.go(
        "start",
        json!({"task_id":task,"node_id":node,"mode":"quick"}),
    );
    for _ in 0..10 {
        a.now += 30000;
        a.go("heartbeat", json!({"id":id}));
    }
    a.go("finish", json!({"id":id,"outcome":"برهان","complete":true}));
    let assessment=a.save("assessments",json!({"node_id":node,"assessed_date":"2027-01-01","type":"paper","title":"Test","rubric":"درستی","source":"exam","result":"pass"}));
    a.save("mastery_evidence",json!({"node_id":node,"assessment_id":assessment,"claimed_level":2,"verified":1,"evidence_kind":"assessment","notes":"proof","effective_date":"2027-01-01"}));
    let metric = a.list("goal_metrics")[0]["id"].clone();
    a.save(
        "metric_observations",
        json!({"metric_id":metric,"evidence":"paper","value":1,"observed_date":"2027-01-01"}),
    );
    let card = a.save(
        "review_items",
        json!({"node_id":node,"due_date":"2027-01-01"}),
    );
    a.go("grade", json!({"id":card,"outcome":"good"}));
    a.go(
        "record_review",
        json!({"kind":"weekly","decisions":"continue"}),
    );
    let r = a.go("report", json!({}));
    assert_eq!(r["distribution"]["seconds"], 300);
    assert_eq!(r["completion"]["done"], 1);
    assert_eq!(r["review_count"], 1);
    let backup = a.go("backup", json!({}));
    a.go(
        "replace",
        json!({"name":backup["name"],"confirm":"RESTORE"}),
    );
    a.restart();
    assert_eq!(a.go("report", json!({})), r);
    assert_eq!(
        a.go("state", json!({"route":"goals"}))["strategy"]["scores"][0]["value"],
        0.25
    );
    assert_eq!(a.list("periodic_reviews").as_array().unwrap().len(), 1);
}
#[test]
fn deletion_gates() {
    let mut a = Case::default();
    let t = a.save("tasks", json!({"title":"t","status":"todo"}));
    let q = a.save(
        "tasks",
        json!({"title":"q","status":"todo","parent_task_id":t}),
    );
    a.go("trash", json!({"table":"tasks","id":t}));
    assert_eq!(
        a.tryit("purge", json!({"table":"tasks","id":t,"confirm":"DELETE"}))
            .unwrap_err()
            .code,
        "DEPENDENCIES"
    );
    a.go("restore", json!({"table":"tasks","id":t}));
    a.go("trash", json!({"table":"tasks","id":q}));
    a.go("purge", json!({"table":"tasks","id":q,"confirm":"DELETE"}));
    assert!(a.go("trash_list", json!({})).as_array().unwrap().is_empty());
}
