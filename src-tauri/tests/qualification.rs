mod common;
use axiom::{App, Request};
use common::Case;
use serde_json::{Value, json};
use std::fs;
#[test]
fn seven_day_pause_and_fixed_deadline() {
    let mut a = Case::default();
    let fixed=a.save("tasks",json!({"title":"hard deadline","status":"todo","due_date":"2026-12-17","due_time":"09:00","fixed":1,"estimated_minutes":30}));
    let soft = a.save(
        "tasks",
        json!({"title":"carry","status":"todo","due_date":"2026-12-19","estimated_minutes":25}),
    );
    a.save(
        "interruptions",
        json!({"start_date":"2026-12-17","end_date":"2026-12-23","status":"pause"}),
    );
    let before = a.list("tasks");
    a.now += 8 * 86_400_000;
    let state = a.go("state", json!({"route":"recovery"}));
    assert_eq!(state["overdue"][0]["id"], fixed);
    assert_eq!(state["overdue"][0]["fixed"], 1);
    assert_eq!(state["report"]["recover"], false);
    let input = json!({"date":"2026-12-24","mode":"minimum","start":"08:00","end":"09:00"});
    for action in ["defer", "cancel", "split"] {
        assert_eq!(
            a.tryit(
                "preview_recovery",
                json!({"input":input,"changes":[{"id":fixed,"action":action}]})
            )
            .unwrap_err()
            .code,
            "FIXED"
        );
    }
    let p = json!({"input":input,"changes":[{"id":fixed,"action":"keep"},{"id":soft,"action":"defer","date":"2026-12-25"}]});
    let proposal = a.go("preview_recovery", p.clone());
    assert_eq!(a.list("tasks"), before);
    assert!(proposal["total"].as_i64().unwrap() <= 25);
    let mut confirmed = p;
    confirmed["proposal"] = proposal;
    a.go("recover", confirmed);
    a.restart();
    assert_eq!(a.list("tasks").as_array().unwrap().len(), 2);
    assert_eq!(
        a.go("record", json!({"table":"tasks","id":fixed}))["due_date"],
        "2026-12-17"
    );
    assert_eq!(a.list("recovery_runs").as_array().unwrap().len(), 1);
}

#[test]
fn closed_and_restored_goal_resource_history() {
    let mut a = Case::default();
    let mut plan: Value =
        serde_json::from_str(include_str!("../../schemas/plan-template.json")).unwrap();
    plan["plan"]["start_date"] = json!("2026-01-01");
    plan["plan"]["end_date"] = json!("2026-12-31");
    let goal = json!({"key":"g","area_key":"math","title":"preserve"});
    plan["goals"] = json!([goal,{"key":"k","area_key":"math","title":"keep"}]);
    a.go("draft", json!({"doc":plan}));
    a.go("publish", json!({}));
    let original = a
        .list("goals")
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["title"] == "preserve")
        .unwrap()["id"]
        .clone();
    assert_eq!(
        a.tryit("trash", json!({"table":"goals","id":original}))
            .unwrap_err()
            .code,
        "CHANGE_REQUEST_REQUIRED"
    );
    let save_version = |a: &mut Case, d: &Value| {
        a.go("draft", json!({"doc":d}));
        let req = a.go("request_change", json!({"reason":"schedule scope"}));
        a.go(
            "decide",
            json!({"id":req,"decision":"approved","override":true}),
        );
        a.go("apply", json!({"id":req}));
    };
    plan["goals"].as_array_mut().unwrap().remove(0);
    save_version(&mut a, &plan);
    assert_eq!(a.list("goals").as_array().unwrap().len(), 1);
    plan["goals"].as_array_mut().unwrap().push(goal);
    save_version(&mut a, &plan);
    assert!(
        a.list("goals")
            .as_array()
            .unwrap()
            .iter()
            .any(|g| g["id"] == original)
    );
    let r = a.save("resources", json!({"title":"book","kind":"file"}));
    let src = a.root.path().join("book.txt");
    fs::write(&src, "sample").unwrap();
    let f = a
        .app
        .attach(r.as_str().unwrap(), &src, true, a.rev())
        .unwrap();
    a.go("trash", json!({"table":"resources","id":r}));
    assert!(
        a.tryit(
            "purge",
            json!({"table":"resources","id":r,"confirm":"DELETE"})
        )
        .is_err()
    );
    a.go("restore", json!({"table":"resources","id":r}));
    a.restart();
    assert_eq!(a.list("resources")[0]["revision"], 3);
    assert_eq!(a.list("plan_versions").as_array().unwrap().len(), 3);
    assert_eq!(
        fs::read_to_string(a.app.resource_target(f.as_str().unwrap(), true).unwrap()).unwrap(),
        "sample"
    );
    assert_eq!(a.go("health", json!({}))["integrity"], "ok");
}

fn call(app: &mut App, op: &str, payload: Value, rev: Option<i64>) -> Value {
    app.at(
        Request {
            op: op.into(),
            payload,
            request_id: uuid::Uuid::new_v4(),
            expected_revision: rev,
        },
        1_797_408_000_000,
    )
    .unwrap()
}
#[test]
fn profiles_analytics_and_archive_isolation() {
    let mut a = Case::default();
    let prod = a.go("workspace", json!({"demo":true}));
    assert_eq!(prod, true);
    let demo = &mut a.app;
    let rev = call(demo, "health", json!({}), None)["revision"].as_i64();
    call(
        demo,
        "save",
        json!({"table":"study_sessions","data":{"title":"demo","local_date":"2026-12-15","start":"11:00","duration_seconds":300}}),
        rev,
    );
    assert_eq!(
        call(demo, "report", json!({}), None)["distribution"]["seconds"],
        300
    );
    assert_eq!(call(demo, "backup", json!({}), None)["sessions"], 1);
    let rev = call(demo, "health", json!({}), None)["revision"].as_i64();
    call(demo, "workspace", json!({"demo":false}), rev);
    assert_eq!(a.go("report", json!({}))["distribution"]["seconds"], 0);
    assert_eq!(a.go("backups", json!({})), json!([]));
    let prod = a.go("backup", json!({}));
    assert_eq!(prod["sessions"], 0);
    assert_eq!(prod["tasks"], 0);
}

#[test]
fn backup_while_writing() {
    let mut a = Case::default();
    let mut writer = a.db();
    a.save("notes", json!({"title":"committed"}));
    let transaction = writer.transaction().unwrap();
    transaction
        .execute("UPDATE notes SET title='uncommitted'", [])
        .unwrap();
    let copy = a.app.backup("manual").unwrap();
    transaction.commit().unwrap();
    drop(writer);
    assert_eq!(a.list("notes")[0]["title"], "uncommitted");
    a.app
        .replace(copy["name"].as_str(), "RESTORE", a.rev())
        .unwrap();
    a.restart();
    assert_eq!(a.list("notes")[0]["title"], "committed");
    assert_eq!(a.go("health", json!({}))["integrity"], "ok");
}

#[test]
fn negative_result_keeps_managed_evidence_after_transfer() {
    let mut a = Case::default();
    let project = a.save(
        "projects",
        json!({"title":"study","project_type":"research","status":"draft"}),
    );
    let trial = a.save(
        "experiments",
        json!({"title":"hypothesis test","project_id":project}),
    );
    let artifact = a.save("resources", json!({"title":"evidence","kind":"file"}));
    let src = a.root.path().join("experiment.txt");
    fs::write(&src, "null finding").unwrap();
    let file = a
        .app
        .attach(artifact.as_str().unwrap(), &src, true, a.rev())
        .unwrap();
    a.save("experiment_results",json!({"resource_id":artifact,"experiment_id":trial,"observed_date":"2026-12-14","outcome":"negative","notes":"insufficient signal","next_action":"increase precision","metric_name":"difference","unit":"m","value":0}));
    a.go(
        "save",
        json!({"table":"projects","id":project,"data":{"status":"archived"}}),
    );
    let archive = a.app.backup("manual").unwrap();
    let mut b = Case::default();
    let copy = b
        .app
        .import_archive(
            &a.root
                .path()
                .join("production/backups")
                .join(archive["name"].as_str().unwrap()),
        )
        .unwrap();
    b.app
        .replace(copy["name"].as_str(), "RESTORE", b.rev())
        .unwrap();
    drop(a);
    b.restart();
    assert_eq!(b.list("experiment_results")[0]["resource_id"], artifact);
    assert_eq!(
        b.go("report", json!({}))["research"][0]["outcome"],
        "negative"
    );
    assert_eq!(
        fs::read_to_string(b.app.resource_target(file.as_str().unwrap(), true).unwrap()).unwrap(),
        "null finding"
    );
}
