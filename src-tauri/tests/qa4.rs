mod common;
use common::Case;
use serde_json::json;
#[test]
fn observed_calibration_and_corrective_work() {
    let mut a = Case::default();
    assert!(a.go("calibration", json!({}))["weekly"].is_null());
    for day in 6..=12 {
        a.save("study_sessions",json!({"title":"Fixture","local_date":format!("2026-12-{day:02}"),"start":"12:00","duration_seconds":1800}));
    }
    let result = a.go("calibration", json!({}));
    assert_eq!(result["days"], 7);
    assert_eq!(result["weekly"], 210);
    let node = a.save("knowledge_nodes", json!({"title":"Topic"}));
    let exam=a.save("assessments",json!({"node_id":node,"assessed_date":"2026-12-10","type":"exam","title":"Exam","rubric":"proof","source":"paper","result":"fail"}));
    let before = a.rev();
    assert!(
        a.tryit(
            "corrective_review",
            json!({"id":exam,"title":"Retry","minutes":-1})
        )
        .is_err()
    );
    assert_eq!(a.rev(), before);
    let id = a.go(
        "corrective_review",
        json!({"id":exam,"title":"Retry","minutes":20}),
    );
    assert_eq!(a.list("task_knowledge_links")[0]["task_id"], id);
    assert_eq!(a.list("review_items")[0]["node_id"], node);
    assert_eq!(a.go("calibration", json!({}))["verified"], 0);
}
#[test]
fn mirror_failure_preserves_primary_and_retries() {
    let mut a = Case::default();
    let disk = tempfile::tempdir().unwrap();
    let dir = disk.path().join("copy");
    std::fs::create_dir(&dir).unwrap();
    a.app.set_mirror(Some(&dir)).unwrap();
    a.save("tasks", json!({"title":"Fixture","status":"todo"}));
    std::fs::rename(&dir, disk.path().join("absent")).unwrap();
    assert!(a.app.background().is_err());
    let archives = a.app.backups().unwrap();
    assert_eq!(archives.len(), 1);
    std::fs::create_dir(&dir).unwrap();
    a.app.background().unwrap();
    assert_eq!(archives, a.app.backups().unwrap());
    assert_eq!(
        std::fs::metadata(dir.join(archives[0]["name"].as_str().unwrap()))
            .unwrap()
            .len(),
        archives[0]["bytes"].as_u64().unwrap()
    );
}
#[test]
fn reciprocal_cards_and_duplicates() {
    let mut a = Case::default();
    let card = json!({"table":"flashcards","data":{"front":"one","back":"یک"}});
    let reverse = json!({"table":"flashcards","data":{"front":"یک","back":"one"}});
    assert_eq!(
        a.go("bulk", json!({"entries":[card,reverse,card]}))["count"],
        2
    );
    assert_eq!(a.list("review_items").as_array().unwrap().len(), 2);
}
#[test]
fn lifecycle_undo_keeps_completion_clock() {
    let mut a = Case::default();
    let id = a.save("tasks", json!({"title":"Fixture","status":"todo"}));
    for (action, undo) in [("cancel", "todo"), ("defer", "todo"), ("complete", "todo")] {
        let events = a.go(
            "change_tasks",
            json!({"ids":[id],"action":action,"date":"2026-12-19","confirm":true}),
        );
        a.go("undo_tasks", json!({"events":events}));
        let task = &a.list("tasks")[0];
        assert_eq!(task["status"], undo);
        assert!(task["completed_at_ms"].is_null() && task["snoozed_until"].is_null());
    }
}
