mod common;
use axiom::*;
use common::Case;
use serde_json::json;
#[test]
fn empty_isolated_restart() {
    let mut a = Case::default();
    assert_eq!(a.go("health", json!({}))["schema"], 9);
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
    db.execute_batch(
        "DROP INDEX search_changes;
DROP INDEX assessment_period;
DROP INDEX report_commitments;
DROP INDEX study_goal_range;
DROP INDEX review_period;
DROP INDEX review_successor;
DROP INDEX review_actions_key;
DROP TABLE review_actions;
DROP INDEX review_drafts_key;
DROP TABLE review_drafts;
DROP INDEX day_observations_key;
DROP TABLE day_observations;
ALTER TABLE journal_entries DROP COLUMN entry_kind;
ALTER TABLE focus_contexts DROP COLUMN resumed_from;
ALTER TABLE interruptions DROP COLUMN returned_on;
ALTER TABLE daily_plan_items DROP COLUMN attribution_json;
ALTER TABLE periodic_reviews DROP COLUMN followup_id;
ALTER TABLE periodic_reviews DROP COLUMN obstacles;
ALTER TABLE periodic_reviews DROP COLUMN version_no;
ALTER TABLE periodic_reviews DROP COLUMN previous_id;
DROP INDEX live_cards_by_language;
DROP INDEX skill_assessments;
DROP INDEX corrective_review_lookup;
DROP INDEX attachment_references;
DROP INDEX skill_activity;
DROP INDEX skill_sessions;
DROP TABLE idea_goals;
DROP TABLE resource_distinctions;
DROP TABLE resource_merges;
DROP TABLE remediations;
ALTER TABLE attachments DROP COLUMN session_id;
ALTER TABLE attachments DROP COLUMN language_record_id;
ALTER TABLE attachments DROP COLUMN skill_id;
ALTER TABLE attachments DROP COLUMN assessment_id;
ALTER TABLE attachments DROP COLUMN project_id;
ALTER TABLE resources DROP COLUMN translation;
ALTER TABLE resources DROP COLUMN edition;
ALTER TABLE experiment_results DROP COLUMN stop_reason;
ALTER TABLE experiments DROP COLUMN expected_outcome;
ALTER TABLE ideas DROP COLUMN priority;
ALTER TABLE projects DROP COLUMN execution_state;
ALTER TABLE review_logs DROP COLUMN language_id;
ALTER TABLE review_logs DROP COLUMN skill_id;
ALTER TABLE flashcards DROP COLUMN skill_id;
ALTER TABLE language_records DROP COLUMN session_id;
ALTER TABLE assessments DROP COLUMN session_id;
ALTER TABLE assessments DROP COLUMN cefr;
ALTER TABLE assessments DROP COLUMN scoring_system;
ALTER TABLE assessments DROP COLUMN difficulty;
ALTER TABLE assessments DROP COLUMN exam_scope;
ALTER TABLE problem_records DROP COLUMN session_id;
ALTER TABLE focus_contexts DROP COLUMN skill_id;
ALTER TABLE study_sessions DROP COLUMN skill_id;
ALTER TABLE study_sessions DROP COLUMN project_id;
ALTER TABLE study_sessions DROP COLUMN continuation;",
    )
    .unwrap();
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
    assert_eq!(a.go("health", json!({}))["schema"], 9);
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
