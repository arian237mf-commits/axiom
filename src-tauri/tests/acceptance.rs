mod common;
use axiom::{App, Request};
use common::Case;
use serde_json::{Value, json};
use std::sync::{Arc, Barrier};
#[test]
fn concurrent_start_and_approval() {
    let mut c = Case::default();
    let race = |c: &Case, op: &'static str, payload: Value| {
        let gate = Arc::new(Barrier::new(2));
        let rev = c.rev();
        let now = c.now;
        let handles = (0..2)
            .map(|_| {
                let mut app = App::open(c.root.path(), false).unwrap();
                let ready = gate.clone();
                let r = Request {
                    op: op.into(),
                    request_id: uuid::Uuid::new_v4(),
                    expected_revision: Some(rev),
                    payload: payload.clone(),
                };
                std::thread::spawn(move || {
                    ready.wait();
                    app.at(r, now)
                })
            })
            .collect::<Vec<_>>();
        let outcomes = handles
            .into_iter()
            .map(|t| t.join().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(outcomes.iter().filter(|v| v.is_ok()).count(), 1);
        assert!(
            outcomes
                .iter()
                .any(|x| matches!(x,Err(e) if e.code=="STALE"))
        );
    };
    race(&c, "start", json!({"mode":"free"}));
    assert_eq!(c.list("focus_sessions").as_array().unwrap().len(), 1);
    let mut p: Value =
        serde_json::from_str(include_str!("../../schemas/plan-template.json")).unwrap();
    p["plan"]["start_date"] = json!("2027-01-01");
    p["plan"]["end_date"] = json!("2027-12-31");
    p["goals"] = json!([{"key":"g","area_key":"math","title":"A"}]);
    c.go("draft", json!({"doc":p}));
    c.go("publish", json!({}));
    p["goals"][0]["title"] = json!("B");
    c.go("draft", json!({"doc":p}));
    let id = c.go("request_change", json!({"reason":"Adjust"}));
    race(
        &c,
        "decide",
        json!({"id":id,"override":true,"decision":"approved"}),
    );
    c.go("apply", json!({"id":id}));
    assert_eq!(c.list("plan_versions").as_array().unwrap().len(), 2);
    let snapshot = c
        .list("plan_versions")
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["version_no"] == 2)
        .unwrap()["snapshot_json"]
        .as_str()
        .unwrap()
        .to_owned();
    let mut target = Case::default();
    let doc: Value = serde_json::from_str(&snapshot).unwrap();
    target.go("draft", json!({"doc":doc}));
    target.restart();
    let st = target.go("state", json!({"route":"goals"}));
    assert_eq!(st["strategy"]["draft"], p);
    assert!(st["strategy"]["active"].is_null());
    assert_eq!(target.list("goals"), json!([]));
}
#[test]
fn explicit_deadline_and_all_day() {
    let mut c = Case::default();
    c.save("tasks",json!({"title":"fixed","status":"todo","fixed":1,"due_date":"2027-01-05","due_time":"09:10","estimated_minutes":30}));
    let id=c.save("calendar_events",json!({"title":"event","timezone":"UTC","start_date":"2027-01-05","end_date":"2027-01-06","all_day":1,"fixed":1}));
    let day =
        json!({"date":"2027-01-05","start":"09:00","end":"10:00","reserve":0,"mode":"standard"});
    let preview = c.go("proposal", day.clone());
    assert_eq!(preview["capacity"], 60);
    assert_eq!(preview["conflicts"], json!(["fixed"]));
    assert_eq!(preview["total"], 0);
    c.go("accept", json!({"input":day,"proposal":preview}));
    let t = c.list("tasks")[0].clone();
    assert_eq!(t["due_time"], "09:10");
    assert_eq!(t["due_date"], "2027-01-05");
    let recovery =
        json!({"input":day,"changes":[{"id":t["id"],"action":"cancel","reason":"late"}]});
    assert_eq!(
        c.tryit("preview_recovery", recovery).unwrap_err().code,
        "FIXED"
    );
    c.go(
        "save",
        json!({"table":"calendar_events","id":id,"data":{"blocks_capacity":1}}),
    );
    assert_eq!(c.go("proposal", day.clone())["capacity"], 0);
    let mut next = day;
    next["date"] = json!("2027-01-06");
    assert_eq!(c.go("proposal", next)["capacity"], 60);
}
#[test]
fn dst_fold_gap_and_month_end() {
    let mut c = Case::default();
    let r=c.tryit("save",json!({"table":"calendar_events","data":{"title":"DST","start_date":"2026-03-08","timezone":"America/New_York","start":"02:30","end":"04:00"}}));
    assert_eq!(r.unwrap_err().code, "DST_GAP");
    c.save("calendar_events",json!({"title":"DST","start_date":"2026-11-01","timezone":"America/New_York","start":"01:30","end":"02:30"}));
    let e = c.list("calendar_events")[0].clone();
    assert_eq!(
        e["end_at_ms"].as_i64().unwrap() - e["start_at_ms"].as_i64().unwrap(),
        7200000
    );
    let task = c.save("tasks", json!({"title":"repeat","status":"todo"}));
    let rule=c.save("recurrence_rules",json!({"task_id":task,"title":"month-end","last_day":1,"frequency":"monthly","start_date":"2028-01-31"}));
    let input = json!({"id":rule,"date":"2028-02-29"});
    let first = c.go("occurrence", input.clone());
    c.go("settings", json!({"locale":"fa","timezone":"Asia/Tehran"}));
    c.restart();
    assert_eq!(c.go("occurrence", input), first);
    assert_eq!(c.list("calendar_events")[0], e);
}
#[test]
fn review_calendar_outcomes() {
    for (grade, stage, due) in [
        ("again", 0, "2026-03-08"),
        ("hard", 0, "2026-03-08"),
        ("good", 1, "2026-03-08"),
        ("easy", 2, "2026-03-10"),
    ] {
        let mut c = Case {
            now: chrono::DateTime::parse_from_rfc3339("2026-03-07T23:30:00-05:00")
                .unwrap()
                .timestamp_millis(),
            ..Default::default()
        };
        c.go(
            "settings",
            json!({"timezone":"America/New_York","locale":"en"}),
        );
        let id = c.save("review_items", json!({"front":"Q","due_date":"2026-03-07"}));
        c.go("grade", json!({"id":id,"outcome":grade}));
        let item = c.list("review_items")[0].clone();
        assert_eq!(item["stage"], stage);
        assert_eq!(item["due_date"], due);
        assert!(c.tryit("grade", json!({"id":id,"outcome":grade})).is_err());
    }
}
