mod common;
use axiom::Request;
use common::Case;
use serde_json::{Value, json};
use uuid::Uuid;

#[test]
fn receipt_binds_payload() {
    let mut c = Case::default();
    let id = Uuid::new_v4();
    let req = |title: &str| Request {
        op: "save".into(),
        request_id: id,
        expected_revision: Some(0),
        payload: json!({"table":"tasks","data":{"title":title,"status":"todo"}}),
    };
    c.app.run(req("first")).unwrap();
    c.restart();
    assert!(c.app.run(req("second")).is_err());
    assert_eq!(c.list("tasks")[0]["title"], "first");
}
#[test]
fn coverage_includes_offscreen_topics() {
    let mut c = Case::default();
    c.db().execute_batch("WITH RECURSIVE seq(i) AS (SELECT 1 UNION ALL SELECT i+1 FROM seq WHERE i<510) INSERT INTO knowledge_nodes(id,title,course_scope_key,chapter,studied_output,created_at_ms,updated_at_ms) SELECT 'node-'||i,'n','analysis','1',CASE WHEN i>500 THEN 'proof' END,1,1 FROM seq").unwrap();
    let graph = c.go("state", json!({"route":"knowledge"}));
    assert_eq!(
        graph["atlas"]["courses"]["analysis / 1"],
        json!([510, 10, 0, 0])
    );
    assert_eq!(graph["atlas"]["nodes"].as_array().unwrap().len(), 500);
}
#[test]
fn metrics_are_not_goal_keys() {
    let mut c = Case::default();
    let mut doc: Value =
        serde_json::from_str(include_str!("../../schemas/plan-template.json")).unwrap();
    doc["goals"] = json!([{"key":"g","title":"g","area_key":"math","metrics":[{"key":"metric","type":"checkpoint","title":"m"}]}]);
    doc["task_templates"] = json!([{"key":"t","title":"t","goal_key":"metric"}]);
    assert!(c.tryit("draft", json!({"doc":doc})).is_err());
    assert_eq!(c.rev(), 0);
}
#[test]
fn inherited_deadline_and_cancelled_state() {
    let mut c = Case::default();
    let t = c.save(
        "tasks",
        json!({"title":"rec","status":"todo","due_date":"2027-01-03","due_time":"10:00"}),
    );
    let rid = c.save(
        "recurrence_rules",
        json!({"task_id":t,"title":"daily","frequency":"daily","start_date":"2027-01-03"}),
    );
    let instance = c.go("occurrence", json!({"id":rid,"date":"2027-01-04"}));
    let row = c.go("record", json!({"id":instance,"table":"tasks"}));
    assert!(row["due_at_ms"].is_number());
    c.go(
        "save",
        json!({"table":"tasks","id":instance,"data":{"status":"cancelled"}}),
    );
    assert!(
        c.tryit("complete", json!({"id":instance,"confirm":true}))
            .is_err()
    );
}
#[test]
fn invalid_duration_and_overstatement() {
    let mut c = Case::default();
    for n in [-1, 0, 86401] {
        assert!(c.tryit("save",json!({"table":"study_sessions","data":{"title":"t","local_date":"2026-01-01","start":"10:00","duration_seconds":n}})).is_err());
    }
    let id = c.go("start", json!({"mode":"free"}));
    c.now += 10000;
    c.go("pause", json!({"id":id}));
    assert!(
        c.tryit("correct", json!({"id":id,"seconds":20000}))
            .is_err()
    );
}
#[test]
fn invalid_distribution_is_unknown() {
    use axiom::engines::metrics::drift;
    assert_eq!(drift(&[11000, -1000], &[5, 5]), None);
    assert_eq!(drift(&[5000, 5000], &[-1, 2]), None);
}
