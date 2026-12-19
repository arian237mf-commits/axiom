mod common;
use axiom::*;
use common::Case;
use serde_json::json;
#[test]
fn empty_isolated_restart() {
    let mut a = Case::default();
    assert_eq!(a.go("health", json!({}))["schema"], 7);
    assert_eq!(a.list("tasks"), json!([]));
    let mut demo = App::open(a.root.path(), true).unwrap();
    assert_eq!(
        demo.run(Request {
            op: "list".into(),
            payload: json!({"table":"tasks"}),
            request_id: uuid::Uuid::new_v4(),
            expected_revision: None
        })
        .unwrap()["total"],
        1
    );
    let id = a.save("life_areas", json!({"title":"جبر"}));
    a.restart();
    assert_eq!(a.list("life_areas")[0]["id"], id);
    assert_eq!(a.list("tasks"), json!([]));
}
#[test]
fn retry_stale_and_injection() {
    let mut a = Case::default();
    let token = uuid::Uuid::new_v4();
    let request = |request_id| Request {
        op: "save".into(),
        request_id,
        expected_revision: Some(0),
        payload: json!({"table":"life_areas","data":{"title":"A"}}),
    };
    let id = a.app.run(request(token)).unwrap();
    assert_eq!(a.app.run(request(token)).unwrap(), id);
    assert_eq!(
        a.app.run(request(uuid::Uuid::new_v4())).unwrap_err().code,
        "STALE"
    );
    assert!(
        a.tryit(
            "save",
            json!({"table":"life_areas","data":{"id) values(1)--":"A"}})
        )
        .is_err()
    );
    assert_eq!(a.rev(), 1);
}
#[test]
fn upgrade_then_corrupt_checksum() {
    let mut a = Case::default();
    a.save("life_areas", json!({"title":"safe"}));
    let db = a.db();
    db.execute_batch("ALTER TABLE recurrence_rules DROP COLUMN paused_anchor; ALTER TABLE review_logs DROP COLUMN policy_json; ALTER TABLE plan_versions DROP COLUMN publication_timezone; ALTER TABLE plan_versions DROP COLUMN effective_date; ALTER TABLE recurrence_exceptions DROP COLUMN span_days; ALTER TABLE recurrence_rules DROP COLUMN end_clock; ALTER TABLE recurrence_rules DROP COLUMN span_days;").unwrap();
    for name in [
        "history_entity",
        "latest_observations",
        "live_recurring_tasks",
        "live_experiment_dates",
        "live_evidence",
        "live_cards",
        "study_outputs_by_node",
        "topic_window",
        "topic_by_area",
        "pending_queue",
        "upcoming_starts",
        "task_cutoffs",
        "session_by_node",
        "active_goals",
        "observation_by_metric",
    ] {
        db.execute_batch(&format!("DROP INDEX {name}")).unwrap();
    }
    for i in 0..12 {
        db.execute_batch(&format!("DROP INDEX idx_{i}")).unwrap();
    }
    // Reverse only the index change from migration 005 for the original v1 fixture.
    db.execute_batch(
        "DROP INDEX problem_attempts_by_key;
         CREATE UNIQUE INDEX problem_records_key ON problem_records(unique_problem_key) WHERE deleted_at_ms IS NULL;"
    ).unwrap();
    // Reconstruct the same v1 fixture after adding migration 004.
    for statement in include_str!("../migrations/004_integrity.sql")
        .split(';')
        .rev()
    {
        let tokens = statement.split_whitespace().collect::<Vec<_>>();
        let name = match tokens.as_slice() {
            ["CREATE", "UNIQUE", "INDEX", n, ..] | ["CREATE", "INDEX", n, ..] => {
                format!("INDEX {n}")
            }
            ["CREATE", "TABLE", n, ..] => format!("TABLE {}", n.split('(').next().unwrap()),
            [] => continue,
            _ => panic!("unknown migration element"),
        };
        db.execute_batch(&format!("DROP {name}")).unwrap();
    }
    db.execute_batch("delete from migrations where version>=2;pragma user_version=1")
        .unwrap();
    a.restart();
    assert_eq!(a.go("health", json!({}))["schema"], 7);
    assert!(
        a.root
            .path()
            .join("production/backups")
            .read_dir()
            .unwrap()
            .next()
            .is_some()
    );
    db.execute_batch("update migrations set checksum='bad'")
        .unwrap();
    assert!(App::open(a.root.path(), false).is_err());
    assert_eq!(a.list("life_areas")[0]["title"], "safe");
}
