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
fn publish(c: &mut Case, doc: &V) -> V {
    c.go("draft", json!({"doc":doc}));
    c.go("publish", json!({}))
}
fn task(c: &mut Case, title: &str, minutes: i64) -> V {
    c.save("tasks",json!({"title":title,"estimated_minutes":minutes,"status":"todo","priority":"normal","due_date":"2027-01-03","due_time":"12:00"}))
}
fn record(c: &mut Case, id: &V) -> V {
    c.go("record", json!({"table":"tasks","id":id}))
}
fn accept(c: &mut Case, day: &V) -> V {
    let p = c.go("proposal", day.clone());
    c.go("accept", json!({"input":day,"proposal":p}));
    p
}
#[test]
fn qa51_a_accounting_and_recombination() {
    let mut c = Case::default();
    let t = task(&mut c, "Proof", 120);
    let node = c.save("knowledge_nodes", json!({"title":"Lemma"}));
    c.save(
        "task_knowledge_links",
        json!({"task_id":t,"node_id":node,"hard":0}),
    );
    let session=c.save("study_sessions",json!({"title":"Notes","task_id":t,"local_date":"2026-12-15","start":"10:00","duration_seconds":900}));
    for minutes in [15, 30] {
        c.go(
            "change_tasks",
            json!({"ids":[t],"action":"partial","minutes":minutes}),
        );
    }
    c.go(
        "save",
        json!({"table":"study_sessions","id":session,"data":{"duration_seconds":1200}}),
    );
    let before = c.go("workload", json!({"id":t}));
    assert_eq!(before["original"], 120);
    assert_eq!(before["remaining"], 75);
    assert_eq!(before["actual"]["seconds"], 1200);
    let plan = accept(&mut c, &day());
    assert_eq!(plan["total"], 75);
    let child = c.go("split", json!({"id":t,"title":"second","minutes":30}));
    let inner = c.go("split", json!({"id":child,"title":"last","minutes":10}));
    assert!(c.tryit("undo_split", json!({"id":child})).is_err());
    c.go("undo_split", json!({"id":inner}));
    let mut moved = day();
    moved["date"] = json!("2027-01-03");
    assert_eq!(accept(&mut c, &moved)["total"], 75);
    c.restart();
    c.go("undo_split", json!({"id":child}));
    assert_eq!(c.go("workload", json!({"id":t})), before);
    assert_eq!(c.list("task_knowledge_links").as_array().unwrap().len(), 1);
    assert_eq!(c.go("proposal", moved)["total"], 0);
    assert_eq!(c.go("proposal", day())["total"], 75);
    assert!(
        c.tryit("restore", json!({"table":"tasks","id":child}))
            .is_err()
    );
    let undo = c.go(
        "change_tasks",
        json!({"ids":[t],"action":"defer","date":"2027-01-05"}),
    );
    c.go("undo_tasks", json!({"events":undo}));
    let cancel = c.go(
        "change_tasks",
        json!({"ids":[t],"action":"cancel","confirm":true}),
    );
    c.go("undo_tasks", json!({"events":cancel}));
    assert_eq!(c.go("workload", json!({"id":t})), before);
    assert_eq!(
        c.go("report", json!({"from":"2026-12-15","to":"2026-12-15"}))["series"][0]["seconds"],
        1200
    );
}
#[test]
fn qa51_b_existing_occurrences() {
    let mut c = Case::default();
    let t = task(&mut c, "Practice", 25);
    let id = c.save(
        "recurrence_rules",
        json!({"title":"Daily","task_id":t,"start_date":"2026-12-15","frequency":"daily"}),
    );
    let week = c.go("next_occurrences", json!({"id":id}));
    assert_eq!(week.as_array().unwrap().len(), 7);
    c.go("complete", json!({"id":week[0],"confirm":true}));
    let done = record(&mut c, &week[0]);
    c.go(
        "change_tasks",
        json!({"ids":[week[1]],"action":"partial","minutes":10}),
    );
    c.go(
        "series_change",
        json!({"id":id,"action":"skip","date":"2026-12-18"}),
    );
    let mut update = json!({"id":id,"date":"2026-12-16","action":"future","frequency":"weekdays","days":"1,3,5","end_date":"2027-01-01"});
    let rev = c.rev();
    assert_eq!(
        c.tryit("series_change", update.clone()).unwrap_err().code,
        "SERIES_CONFLICT"
    );
    assert_eq!(rev, c.rev());
    update["keep_started"] = json!(true);
    let next = c.go("series_change", update);
    c.restart();
    for _ in 0..2 {
        assert_eq!(
            c.go("next_occurrences", json!({"id":next})),
            json!([week[0], week[5]])
        );
    }
    assert_eq!(record(&mut c, &week[0]), done);
    assert_eq!(record(&mut c, &week[1])["estimated_minutes"], 15);
    assert_eq!(record(&mut c, &week[2])["reason"], "SeriesSkipped");
    assert_eq!(record(&mut c, &week[3])["status"], "cancelled");
    let pause = c.go(
        "series_change",
        json!({"id":next,"action":"pause","date":"2026-12-19"}),
    );
    assert_eq!(record(&mut c, &week[5])["status"], "cancelled");
    let resumed = c.go(
        "series_change",
        json!({"id":pause,"action":"resume","date":"2026-12-20"}),
    );
    assert_eq!(
        c.go("next_occurrences", json!({"id":resumed})),
        json!([week[5]])
    );
    let stop = c.go(
        "series_change",
        json!({"id":resumed,"action":"cancel","date":"2026-12-21"}),
    );
    assert!(
        c.tryit(
            "series_change",
            json!({"id":stop,"action":"resume","date":"2026-12-21"})
        )
        .is_err()
    );
    assert_eq!(c.list("tasks").as_array().unwrap().len(), 8);
}
#[test]
fn qa51_c_approval_stales_on_edit() {
    let mut c = Case::default();
    let mut p = annual();
    let ver = publish(&mut c, &p);
    p["task_templates"][0]["estimated_minutes"] = json!(46);
    c.go("draft", json!({"doc":p}));
    let request = c.go("request_change", json!({"reason":"Time"}));
    let state = c.go("state", json!({"route":"goals"}));
    let impact: V = serde_json::from_str(
        state["strategy"]["changes"][0]["impact_json"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert!(
        impact["operations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["key"] == "paper")
    );
    c.go(
        "decide",
        json!({"id":request,"decision":"approved","override":true}),
    );
    let t = c
        .list("tasks")
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["title"] == "Draft")
        .unwrap()
        .clone();
    c.go(
        "change_tasks",
        json!({"action":"partial","minutes":5,"ids":[t["id"]]}),
    );
    let rev = c.rev();
    assert_eq!(
        c.tryit("apply", json!({"id":request})).unwrap_err().code,
        "REBASE"
    );
    assert_eq!(c.rev(), rev);
    let state = c.go("state", json!({"route":"goals"}));
    assert_eq!(state["strategy"]["active"], ver);
    assert_eq!(state["strategy"]["changes"][0]["stale"], true);
    assert_eq!(record(&mut c, &t["id"])["estimated_minutes"], 25);
}
#[test]
fn qa51_d_restore_preserves_divergent_links() {
    let mut c = Case::default();
    let first = annual();
    publish(&mut c, &first);
    let historical = c.list("plan_versions")[0].clone();
    let mut next = first.clone();
    next["task_templates"][0]
        .as_object_mut()
        .unwrap()
        .remove("resource_key");
    next["task_templates"][1]["title"] = json!("Other");
    next["resources"] = json!([]);
    change(&mut c, &next);
    let manual = c.save("resources", json!({"kind":"book","title":"Manual"}));
    let tasks = c.list("tasks");
    let rows = tasks.as_array().unwrap();
    let a = &rows.iter().find(|t| t["title"] == "Draft").unwrap()["id"];
    let b = &rows.iter().find(|t| t["title"] == "Other").unwrap()["id"];
    c.go(
        "save",
        json!({"table":"tasks","id":a,"data":{"resource_id":manual}}),
    );
    let project = c.save(
        "projects",
        json!({"title":"Closed","project_type":"personal","status":"archived","reason":"Finished"}),
    );
    c.go(
        "save",
        json!({"table":"tasks","id":b,"data":{"project_id":project}}),
    );
    let frozen = record(&mut c, b);
    for p in [&first, &next, &first] {
        change(&mut c, p);
        assert_eq!(record(&mut c, a)["resource_id"], manual);
        assert_eq!(record(&mut c, b), frozen);
    }
    c.restart();
    let versions = c.list("plan_versions");
    assert_eq!(versions.as_array().unwrap().len(), 5);
    assert!(versions.as_array().unwrap().contains(&historical));
}
#[test]
fn qa51_e_overnight_transfer() {
    let mut c = Case::default();
    let area = c.save("life_areas", json!({"title":"Study"}));
    let task_id = task(&mut c, "Practice", 20);
    let event=c.save("calendar_events",json!({"title":"Class","area_id":area,"task_id":task_id,"external_uid":"exam","start_date":"2027-01-02","start":"23:30","end_date":"2027-01-03","end":"00:30","timezone":"UTC","fixed":1}));
    let rule = c.save(
        "recurrence_rules",
        json!({"title":"Class","event_id":event,"start_date":"2027-01-02","frequency":"weekly"}),
    );
    let segment = c.go(
        "series_change",
        json!({"action":"future","id":rule,"date":"2027-01-09","span_days":2,"end_clock":"01:00"}),
    );
    c.go("series_change",json!({"action":"move","id":segment,"date":"2027-01-16","replacement_date":"2027-01-17","span_days":0,"start":"19:00","end":"22:00"}));
    let window = json!({"from":"2027-01-01","to":"2027-01-22"});
    let events = c.go("calendar", window.clone());
    for (i, minutes) in [60, 1530, 180].into_iter().enumerate() {
        assert_eq!(
            (events[i]["end_at_ms"].as_i64().unwrap() - events[i]["start_at_ms"].as_i64().unwrap())
                / 60000,
            minutes
        );
    }
    let mut doc = c.go("calendar_archive", json!({}));
    let mut other = Case::default();
    let other_task = task(&mut other, "Practice", 20);
    let other_area = other.save("life_areas", json!({"title":"Study"}));
    let preview = other.go("calendar_preview", doc.clone());
    assert_eq!(preview["missing"].as_array().unwrap().len(), 2);
    assert_eq!(
        other.tryit("bulk", doc.clone()).unwrap_err().code,
        "CALENDAR_LINK"
    );
    for item in preview["missing"].as_array().unwrap() {
        doc["link_map"][item["id"].as_str().unwrap()] = item["match"].clone();
    }
    assert_eq!(other.go("bulk", doc.clone())["count"], 4);
    other.restart();
    assert_eq!(other.go("bulk", doc)["count"], 0);
    let copied = other.go("calendar", window);
    for i in 0..3 {
        for f in ["anchor", "start_at_ms", "end_at_ms"] {
            assert_eq!(copied[i][f], events[i][f]);
        }
    }
    assert_eq!(copied[1]["area_id"], other_area);
    assert_eq!(copied[1]["task_id"], other_task);
    assert_eq!(other.go("bulk",json!({"entries":[{"table":"calendar_events","data":{"external_uid":"exam-axiom-segment-2027-01-09"}}]}))["count"],0);
}
#[test]
fn qa51_f_partial_exception_week() {
    let mut c = Case::default();
    c.now += 3_600_000;
    c.go(
        "settings",
        json!({"timezone":"UTC","locale":"en","week_start":0}),
    );
    let area = c.save("life_areas", json!({"title":"Study"}));
    c.save("allocation_exceptions",json!({"title":"Exam","reason":"exam","start_date":"2026-12-16","end_date":"2026-12-18","shares_json":json!({area.as_str().unwrap():10000}).to_string()}));
    let [a,b]=["A","B"].map(|title|c.save("tasks",json!({"title":title,"area_id":area,"status":"todo","priority":"high","estimated_minutes":30})));
    c.go(
        "change_tasks",
        json!({"ids":[a,b],"action":"partial","minutes":10}),
    );
    c.save("study_sessions",json!({"task_id":a,"title":"Exam practice","local_date":"2026-12-16","area_id":area,"start":"00:10","duration_seconds":600}));
    let mut cfg = json!({"date":"2026-12-16","start":"09:00","end":"10:00","mode":"standard","reserve":0,"weekly_cap":50,"cap":30});
    let preview = c.go("proposal", cfg.clone());
    assert_eq!(preview, c.go("proposal", cfg.clone()));
    assert_eq!(preview["total"], 20);
    assert_eq!(
        preview["blocks"][0]["id"],
        if a.as_str() < b.as_str() {
            a.clone()
        } else {
            b.clone()
        }
    );
    assert!((preview["blocks"][0]["factors"][2].as_f64().unwrap() - 0.8).abs() < 1e-9);
    c.go("accept", json!({"input":cfg,"proposal":preview}));
    cfg["date"] = json!("2026-12-17");
    let second = accept(&mut c, &cfg);
    assert_ne!(second["blocks"][0]["id"], preview["blocks"][0]["id"]);
    assert_eq!(second["capacity"], 20);
    assert!((second["blocks"][0]["factors"][2].as_f64().unwrap() - 0.4).abs() < 1e-9);
    cfg["date"] = json!("2026-12-18");
    assert_eq!(c.go("proposal", cfg.clone())["capacity"], 0);
    let edit = c.go(
        "change_tasks",
        json!({"action":"cancel","ids":[second["blocks"][0]["id"]],"confirm":true}),
    );
    assert_eq!(c.go("proposal", cfg.clone())["capacity"], 20);
    c.go("undo_tasks", json!({"events":edit}));
    assert_eq!(c.go("proposal", cfg)["capacity"], 0);
}
#[test]
fn qa51_g_nested_legacy_and_reparent() {
    let mut c = Case::default();
    let mut doc = annual();
    doc["goals"] = json!([{"key":"goal","area_key":"math","title":"Root"},{"key":"branch","area_key":"math","title":"Branch","parent_key":"goal","weight":2},{"key":"zero","area_key":"math","title":"Zero","parent_key":"goal","weight":1,"metrics":[{"key":"legacy","title":"legacy","type":"checkpoint"}]}]);
    for name in ["x", "y"] {
        doc["goals"].as_array_mut().unwrap().push(json!({"key":name,"title":name,"area_key":"math","parent_key":"branch","weight":3,"metrics":[{"key":format!("m{name}"),"title":name,"type":"checkpoint"}]}));
    }
    doc["milestones"] = json!([{"key":"stage","goal_key":"branch","title":"Checkpoint","weight":3,"metrics":[{"key":"mstage","title":"stage","type":"checkpoint"}]}]);
    let first = publish(&mut c, &doc);
    let session = c.save(
        "study_sessions",
        json!({"title":"Output","local_date":"2026-12-15","start":"10:00","duration_seconds":600}),
    );
    let mut legacy = V::Null;
    for m in c.list("goal_metrics").as_array().unwrap() {
        if m["title"] == "legacy" {
            legacy = m["id"].clone();
            continue;
        }
        c.save("metric_observations",json!({"metric_id":m["id"],"source":format!("study:{}",session.as_str().unwrap()),"value":1,"observed_date":"2026-12-16","evidence":"checked"}));
    }
    let unknown = c.go("version_scores", json!({"id":first}));
    assert_eq!(unknown[0]["sources"].as_array().unwrap().len(), 1);
    assert!(unknown[2]["value"].is_null());
    assert!((unknown[0]["coverage"].as_f64().unwrap() - 0.4).abs() < 1e-9);
    let old = uuid::Uuid::new_v4().to_string();
    c.db().execute("INSERT INTO metric_observations(id,created_at_ms,updated_at_ms,metric_id,value,evidence,observed_date) VALUES(?,1,1,?,0,'legacy','2026-12-15')",rusqlite::params![old,legacy.as_str().unwrap()]).unwrap();
    let original = c.go("version_scores", json!({"id":first}));
    assert!((original[0]["value"].as_f64().unwrap() - 0.4).abs() < 1e-9);
    assert_eq!(original[0]["coverage"], 1.);
    let mut changed = doc.clone();
    changed["goals"][4]["parent_key"] = json!("goal");
    changed["goals"].as_array_mut().unwrap().swap(3, 4);
    let mut cycle = doc.clone();
    cycle["goals"][0]["parent_key"] = json!("x");
    assert!(c.tryit("draft", json!({"doc":cycle})).is_err());
    c.now += 1_000;
    change(&mut c, &changed);
    c.go("save",json!({"table":"metric_observations","id":old,"data":{"metric_id":legacy,"value":1,"evidence":"corrected","observed_date":"2026-12-15"}}));
    change(&mut c, &doc);
    c.restart();
    assert_eq!(c.go("version_scores", json!({"id":first})), original);
    assert_eq!(
        c.go("state", json!({"route":"goals"}))["strategy"]["scores"][0]["value"],
        1.
    );
}
#[test]
fn qa51_h_publication_zone_and_review() {
    let mut c = Case::default();
    c.now -= (11 * 60 + 29) * 60_000;
    c.go(
        "settings",
        json!({"timezone":"Asia/Tehran","locale":"en","review_days":"2,4,7,14,30,60,90,180"}),
    );
    let mut p = annual();
    let first = publish(&mut c, &p);
    let version = c.list("plan_versions")[0].clone();
    assert_eq!(version["effective_date"], "2026-12-16");
    assert_eq!(version["publication_timezone"], "Asia/Tehran");
    let node = c.save("knowledge_nodes", json!({"title":"Lemma"}));
    let item = c.save(
        "review_items",
        json!({"node_id":node,"due_date":"2026-12-16"}),
    );
    c.go("grade", json!({"id":item,"outcome":"again"}));
    c.go(
        "settings",
        json!({"timezone":"America/Los_Angeles","locale":"en"}),
    );
    c.now += 2 * 86_400_000;
    p["goals"][0]["title"] = json!("Later");
    change(&mut c, &p);
    c.restart();
    let review = |c: &mut Case, d: &str| c.go("review_summary", json!({"from":d,"to":d}));
    assert!(review(&mut c, "2026-12-15")["version"].is_null());
    let historical = review(&mut c, "2026-12-16");
    assert_eq!(historical["version"], first);
    assert_eq!(historical["goal_progress"][0]["goal"]["title"], "A");
    assert_eq!(
        historical["review_policies"][0]["policy_json"],
        "[2,4,7,14,30,60,90,180]"
    );
    assert_eq!(
        review(&mut c, "2026-12-17")["goal_progress"][0]["goal"]["title"],
        "Later"
    );
}
#[test]
fn qa51_i_order_filtered_pages() {
    let mut c = Case::default();
    let entries:Vec<_>=(0..205).map(|i|json!({"table":"tasks","data":{"title":format!("{} {i}",if i%2==0{"even"}else{"odd"}),"status":"todo","sort_order":i}})).collect();
    c.go("bulk", json!({"entries":entries}));
    let read = |c: &mut Case, q: &str, offset: i64| {
        c.go(
            "list",
            json!({"table":"tasks","offset":offset,"task_view":{"bucket":"all","q":q}}),
        )["items"][0]
            .clone()
    };
    let a = read(&mut c, "even", 0);
    let b = read(&mut c, "even", 100);
    let odd = read(&mut c, "odd", 0);
    let changes = c.go(
        "change_tasks",
        json!({"action":"order","ids":[b["id"],a["id"]]}),
    );
    c.restart();
    assert_eq!(read(&mut c, "", 0)["id"], b["id"]);
    assert_eq!(read(&mut c, "even", 100)["id"], a["id"]);
    assert_eq!(read(&mut c, "odd", 0), odd);
    c.go("undo_tasks", json!({"events":changes}));
    c.go("complete", json!({"id":a["id"],"confirm":true}));
    c.go("change_tasks", json!({"ids":[a["id"]],"action":"reopen"}));
    c.restart();
    assert_eq!(read(&mut c, "even", 0)["id"], a["id"]);
    assert_eq!(read(&mut c, "", 200)["id"], b["id"]);
}
#[test]
fn qa51_j_completed_child_blocks_undo() {
    let mut c = Case::default();
    let t = task(&mut c, "Proof", 120);
    let b = c.go("split", json!({"id":t,"minutes":30,"title":"Practice"}));
    let focus = c.go("start", json!({"task_id":b,"mode":"quick"}));
    for _ in 0..4 {
        c.now += 30_000;
        c.go("heartbeat", json!({"id":focus}));
    }
    c.go(
        "finish",
        json!({"id":focus,"complete":true,"outcome":"proof"}),
    );
    let rev = c.rev();
    assert_eq!(
        c.tryit("undo_split", json!({"id":b})).unwrap_err().code,
        "SPLIT_EVIDENCE"
    );
    assert_eq!(rev, c.rev());
    let done = c.go("workload", json!({"id":b}));
    assert_eq!(done["remaining"], 0);
    assert_eq!(done["actual"], json!({"records":1,"seconds":120}));
    assert_eq!(record(&mut c, &t)["estimated_minutes"], 90);
    let other = task(&mut c, "Other", 40);
    let part = c.go("split", json!({"id":other,"minutes":10,"title":"Part"}));
    c.save(
        "task_dependencies",
        json!({"prerequisite_task_id":part,"dependent_task_id":t,"hard":1}),
    );
    assert_eq!(
        c.tryit("undo_split", json!({"id":part})).unwrap_err().code,
        "SPLIT_LINKS"
    );
    c.go(
        "change_tasks",
        json!({"action":"partial","minutes":5,"ids":[part]}),
    );
    assert_eq!(
        c.tryit("undo_split", json!({"id":part})).unwrap_err().code,
        "SPLIT_CHANGED"
    );
    assert_eq!(c.go("health", json!({}))["integrity"], "ok");
}
#[test]
fn qa51_b_cancel_successors_atomically() {
    let mut c = Case::default();
    let t = task(&mut c, "Routine", 25);
    let id = c.save(
        "recurrence_rules",
        json!({"title":"Routine","task_id":t,"frequency":"daily","start_date":"2026-12-16"}),
    );
    let week = c.go("next_occurrences", json!({"id":id}));
    let next = c.go(
        "series_change",
        json!({"action":"future","date":"2026-12-19","frequency":"daily","id":id}),
    );
    c.go(
        "change_tasks",
        json!({"action":"partial","minutes":5,"ids":[week[5]]}),
    );
    let mut cut = json!({"action":"cancel","date":"2026-12-17","id":id});
    let rev = c.rev();
    assert_eq!(
        c.tryit("series_change", cut.clone()).unwrap_err().code,
        "SERIES_CONFLICT"
    );
    assert_eq!(rev, c.rev());
    cut["keep_started"] = json!(true);
    c.go("series_change", cut);
    assert_eq!(c.go("next_occurrences", json!({"id":next})), json!([]));
    assert_eq!(record(&mut c, &week[5])["estimated_minutes"], 20);
    assert_eq!(record(&mut c, &week[4])["status"], "cancelled");
    assert_eq!(record(&mut c, &week[0])["status"], "todo");
    assert_eq!(
        c.list("recurrence_rules")
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["ended"] == 1)
            .count(),
        2
    );
}
#[test]
fn qa51_h_same_day_reference_is_immutable() {
    let mut c = Case::default();
    let mut p = annual();
    let first = publish(&mut c, &p);
    let math = c
        .list("life_areas")
        .as_array()
        .unwrap()
        .iter()
        .find(|v| v["title"] == p["areas"][0]["title"])
        .unwrap()["id"]
        .clone();
    p["areas"][0]["allocation_bp"] = json!(4500);
    p["areas"][1]["allocation_bp"] = json!(3000);
    change(&mut c, &p);
    let earlier = c.go("report", json!({"from":"2026-12-15","to":"2026-12-15"}));
    assert!(earlier["version"].is_null());
    assert_eq!(earlier["distribution"]["reference_version"], first);
    assert_eq!(
        earlier["distribution"]["areas"][math.as_str().unwrap()]["target"],
        5500
    );
    let current = c.go("report", json!({"from":"2026-12-16","to":"2026-12-16"}));
    assert_eq!(current["distribution"]["reference_days"], 0);
    assert_eq!(
        current["distribution"]["areas"][math.as_str().unwrap()]["target"],
        4500
    );
}
