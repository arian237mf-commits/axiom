mod common;
use common::Case;
use serde_json::{Value as V, json};
fn annual() -> V {
    let mut doc: V =
        serde_json::from_str(include_str!("../../schemas/plan-template.json")).unwrap();
    doc["plan"] = json!({"title":"Synthetic","start_date":"2027-01-01","end_date":"2027-12-31","weekly_minutes":180,"assessment":"No assessment yet","status":"draft"});
    doc["goals"] = json!([{"key":"goal","title":"A","area_key":"math","metrics":[{"key":"pages","type":"count","title":"Output","baseline":0,"target":10}]}]);
    doc["resources"] = json!([{"key":"text","title":"Synthetic","kind":"book"}]);
    doc["seasons"] = json!([{"key":"term","kind":"exam","title":"Exam period","start_date":"2027-01-02","end_date":"2027-01-08","weekly_minutes":60,"daily_cap_minutes":30}]);
    doc["capacity_profiles"] =
        json!([{"key":"sat","weekday":6,"start":"09:00","end":"11:00","reserve_bp":0}]);
    doc["task_templates"] = json!([{"key":"paper","title":"Draft","estimated_minutes":30,"due_date":"2027-01-04","due_time":"13:30","area_key":"math","goal_key":"goal","resource_key":"text"},{"key":"check","title":"Check","estimated_minutes":30,"goal_key":"goal","area_key":"math"}]);
    doc
}
fn change(c: &mut Case, doc: &V) {
    c.go("draft", json!({"doc":doc}));
    let id = c.go(
        "request_change",
        json!({"reason":"Fixture","impact":"Hours","evidence":"Fixture"}),
    );
    assert!(c.tryit("apply", json!({"id":id})).is_err());
    c.go(
        "decide",
        json!({"id":id,"decision":"approved","override":true}),
    );
    c.go("apply", json!({"id":id}));
}
fn day() -> V {
    json!({"date":"2027-01-02","mode":"standard","start":"09:00","end":"11:00","reserve":0})
}
#[test]
fn abhi_seasonal_plan_to_week_and_versioned_restoration() {
    let mut c = Case::default();
    let doc = annual();
    c.go("draft", json!({"doc":doc}));
    c.restart();
    let original = c.go("publish", json!({}));
    let original_rows = c.list("plan_versions");
    let profile = json!({"date":"2027-01-02","mode":"standard"});
    assert_eq!(c.go("proposal", profile.clone())["capacity"], 30);
    let week = c.go("preview_week", json!({"input":day()}));
    assert_eq!(week["total"], 60);
    assert_eq!(week["days"][0]["plan"]["total"], 30);
    c.go("accept_week", json!({"input":day(),"proposal":week}));
    let tasks = c.list("tasks");
    let paper = tasks
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["title"] == "Draft")
        .unwrap();
    assert!(paper["due_at_ms"].is_number() && paper["resource_id"].is_string());
    let done = tasks
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["title"] == "Check")
        .unwrap();
    c.go("complete", json!({"id":done["id"],"confirm":true}));
    let historical = c.go("record", json!({"table":"tasks","id":done["id"]}));
    let mut revision = doc.clone();
    revision["capacity_profiles"][0]["start"] = json!("10:30");
    revision["task_templates"][0]["due_time"] = json!("12:00");
    revision["task_templates"][0]
        .as_object_mut()
        .unwrap()
        .remove("resource_key");
    revision["resources"] = json!([]);
    revision["task_templates"][1]["title"] = json!("Should not rewrite completed work");
    revision["calendar_events"] = json!([{"key":"exam","title":"Exam","kind":"exam","fixed":1,"start_date":"2027-01-02","start":"10:30","end":"11:00","timezone":"UTC"}]);
    change(&mut c, &revision);
    let open = c.go("record", json!({"table":"tasks","id":paper["id"]}));
    assert!(open["resource_id"].is_null());
    assert_eq!(open["due_time"], "12:00");
    assert_eq!(c.go("proposal", profile.clone())["capacity"], 0);
    change(&mut c, &doc);
    c.restart();
    assert_eq!(c.go("proposal", profile)["capacity"], 30);
    assert_eq!(
        c.go("record", json!({"table":"tasks","id":paper["id"]}))["resource_id"],
        paper["resource_id"]
    );
    assert_eq!(
        c.go("record", json!({"table":"tasks","id":done["id"]})),
        historical
    );
    assert_eq!(c.list("plan_versions").as_array().unwrap().len(), 3);
    assert!(
        c.list("plan_versions")
            .as_array()
            .unwrap()
            .contains(&original_rows[0])
    );
    assert!(
        c.list("daily_plans")
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["plan_version_id"] == original)
    );
}
#[test]
fn cj_exam_displaces_work_without_double_booking() {
    let mut c = Case::default();
    let id=c.save("tasks",json!({"title":"Paper","status":"todo","estimated_minutes":30,"fixed":1,"due_date":"2027-01-02","due_time":"10:00"}));
    let input = day();
    let first = c.go("proposal", input.clone());
    c.go("accept", json!({"input":input,"proposal":first}));
    let exam=c.save("calendar_events",json!({"title":"Exam","kind":"exam","timezone":"UTC","start_date":"2027-01-02","start":"09:00","end":"10:05","fixed":1}));
    let events = c.go("calendar", json!({"from":"2027-01-02","to":"2027-01-02"}));
    assert_eq!(events[0]["conflicting_work"][0], "Paper");
    let impossible = c.go("proposal", input.clone());
    assert_eq!(impossible["total"], 0);
    assert_eq!(impossible["rejected"][0], json!([id, "deadline"]));
    assert!(
        c.tryit("accept", json!({"input":input,"proposal":first}))
            .is_err()
    );
    c.go(
        "save",
        json!({"table":"calendar_events","id":exam,"data":{"end":"09:30"}}),
    );
    let revised = c.go("proposal", input.clone());
    assert_eq!(
        revised["blocks"][0]["start"],
        first["blocks"][0]["start"].as_i64().unwrap() + 30
    );
    c.go("accept", json!({"input":input,"proposal":revised}));
    assert_eq!(c.list("daily_plans").as_array().unwrap().len(), 2);
}
#[test]
fn de_task_remainder_dependency_chain_and_undo() {
    let mut c = Case::default();
    let [a,b,t]=["a","b","c"].map(|title|c.save("tasks",json!({"title":title,"status":"todo","estimated_minutes":50,"due_date":"2027-01-02","due_time":"11:00","sort_order":7,"reason":"proof"})));
    for (x, y) in [(&a, &b), (&b, &t)] {
        c.save(
            "task_dependencies",
            json!({"prerequisite_task_id":x,"dependent_task_id":y,"hard":1}),
        );
    }
    for id in [&a, &b] {
        c.go("complete", json!({"id":id,"confirm":true}));
    }
    let undo = c.go("change_tasks", json!({"ids":[a],"action":"reopen"}));
    assert!(c.tryit("complete", json!({"id":t,"confirm":true})).is_err());
    c.go("undo_tasks", json!({"events":undo}));
    let partial = c.go(
        "change_tasks",
        json!({"action":"partial","ids":[t],"minutes":15}),
    );
    assert_eq!(c.go("proposal", day())["total"], 35);
    let child = c.go("split", json!({"id":t,"minutes":15,"title":"part"}));
    let part = c.go("record", json!({"table":"tasks","id":child}));
    assert_eq!(part["sort_order"], 7);
    assert_eq!(part["reason"], "proof");
    assert!(part["due_at_ms"].is_number());
    assert!(c.tryit("undo_tasks", json!({"events":partial})).is_err());
    assert_eq!(c.go("proposal", day())["total"], 35);
}
#[test]
fn f_habit_zero_skip_pause_resume_and_future() {
    let mut c = Case::default();
    let h = c.save("habits", json!({"title":"Reading","active":1}));
    let id = c.save(
        "recurrence_rules",
        json!({"title":"Routine","habit_id":h,"frequency":"daily","start_date":"2026-12-16"}),
    );
    let read = |c: &mut Case, d: &str| c.go("habit_day", json!({"date":d}));
    assert!(read(&mut c, "2026-12-16")[0]["log"].is_null());
    c.save(
        "habit_logs",
        json!({"habit_id":h,"local_date":"2026-12-16","status":"missed","value":0}),
    );
    c.go(
        "series_change",
        json!({"id":id,"action":"skip","date":"2026-12-17"}),
    );
    let pause = c.go(
        "series_change",
        json!({"id":id,"action":"pause","date":"2026-12-18"}),
    );
    assert_eq!(read(&mut c, "2026-12-18"), json!([]));
    let resume = c.go(
        "series_change",
        json!({"id":pause,"action":"resume","date":"2026-12-20"}),
    );
    c.go("series_change",json!({"id":resume,"action":"future","frequency":"weekdays","days":"1,3","date":"2026-12-21"}));
    c.restart();
    assert_eq!(read(&mut c, "2026-12-16")[0]["log"]["value"], 0.0);
    assert_eq!(read(&mut c, "2026-12-17")[0]["log"]["status"], "skipped");
    assert_eq!(read(&mut c, "2026-12-19"), json!([]));
    assert_eq!(read(&mut c, "2026-12-21")[0]["rule"]["habit_id"], h);
    assert_eq!(read(&mut c, "2026-12-22"), json!([]));
    assert_eq!(c.list("tasks"), json!([]));
}
#[test]
fn g_recurrence_export_reimport_exceptions() {
    let mut c = Case::default();
    let event=c.save("calendar_events",json!({"title":"Class","external_uid":"fixture","start_date":"2027-01-02","start":"23:30","end_date":"2027-01-03","end":"00:30","timezone":"Asia/Tehran","fixed":1}));
    let id = c.save(
        "recurrence_rules",
        json!({"event_id":event,"title":"Class","frequency":"weekly","start_date":"2027-01-02"}),
    );
    c.go("series_change",json!({"id":id,"action":"move","date":"2027-01-09","replacement_date":"2027-01-10","start":"23:40","end":"00:10"}));
    c.go(
        "series_change",
        json!({"id":id,"action":"skip","date":"2027-01-16"}),
    );
    let doc = c.go("calendar_archive", json!({}));
    let range = json!({"from":"2027-01-01","to":"2027-01-19"});
    let before = c.go("calendar", range.clone());
    assert_eq!(before.as_array().unwrap().len(), 2);
    let mut other = Case::default();
    assert_eq!(other.go("bulk", doc.clone())["count"], 4);
    assert_eq!(other.go("bulk", doc)["count"], 0);
    other.restart();
    let after = other.go("calendar", range);
    for k in ["start_at_ms", "end_at_ms", "anchor", "timezone"] {
        assert_eq!(after[1][k], before[1][k]);
    }
    assert_eq!(after.as_array().unwrap().len(), 2);
}
#[test]
fn period_overlap_invalid_and_foreign_zone_conflict() {
    let mut c = Case::default();
    let mut d = annual();
    let period = json!({"key":"w","title":"Week","kind":"weekly","goal_key":"goal","start_date":"2027-01-02","end_date":"2027-01-06"});
    d["periods"] = json!([period, period]);
    d["periods"][1]["key"] = json!("w2");
    assert_eq!(
        c.tryit("draft", json!({"doc":d})).unwrap_err().code,
        "OVERLAP"
    );
    let event=c.save("calendar_events",json!({"title":"Lecture","timezone":"Asia/Tehran","start_date":"2027-01-02","start":"13:00","end":"14:00","fixed":1}));
    c.save(
        "recurrence_rules",
        json!({"title":"Weekly","event_id":event,"frequency":"weekly","start_date":"2027-01-02"}),
    );
    let overlap = json!({"table":"calendar_events","data":{"title":"Call","start_date":"2027-01-09","start":"09:45","end":"10:15","timezone":"UTC","fixed":1}});
    assert_eq!(
        c.tryit("save", overlap.clone()).unwrap_err().code,
        "CONFLICT"
    );
    let mut confirmed = overlap;
    confirmed["override"] = json!(true);
    c.go("save", confirmed);
    let events = c.go("calendar", json!({"from":"2027-01-09","to":"2027-01-09"}));
    assert_eq!(events[0]["overlap"], true);
    let mut input = day();
    input["date"] = json!("2027-01-09");
    assert_eq!(c.go("proposal", input)["capacity"], 60);
}
