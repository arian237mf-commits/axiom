mod common;
use common::Case;
use serde_json::{Value as V, json};
const DAY: i64 = 86_400_000;
fn day(date: &str) -> V {
    json!({"date":date,"mode":"standard","start":"09:00","end":"21:00","reserve":0})
}
fn accept(c: &mut Case, input: &V) {
    let plan = c.go("proposal", input.clone());
    c.go("accept", json!({"input":input,"proposal":plan}));
}
fn doc() -> V {
    let mut d: V = serde_json::from_str(include_str!("../../schemas/plan-template.json")).unwrap();
    d["plan"] = json!({"title":"Synthetic","start_date":"2026-01-01","end_date":"2026-12-31","status":"draft","weekly_minutes":1680});
    d["knowledge_nodes"] = json!([]);
    d["areas"] = json!([{"key":"math","title":"Algebra","allocation_bp":2857},{"key":"analysis","title":"Analysis","allocation_bp":2143},{"key":"ml","title":"ML","allocation_bp":1429},{"key":"ar","title":"العَرَبِيَّة","allocation_bp":2500},{"key":"en","title":"English","allocation_bp":1071}]);
    d["goals"] = json!([{"key":"root","title":"Theory","area_key":"math"},{"key":"leaf","parent_key":"root","title":"Algebra","area_key":"math","metrics":[{"key":"proof","title":"Proof","type":"count","baseline":0,"target":10}]},{"key":"other","area_key":"analysis","title":"Series","metrics":[{"key":"steps","title":"Steps","type":"count","baseline":0,"target":10}]}]);
    d
}
fn publish(c: &mut Case) -> V {
    c.go("draft", json!({"doc":doc()}));
    c.go("publish", json!({}))
}
fn key(c: &Case, k: &str) -> V {
    json!(
        c.db()
            .query_row("SELECT row_id FROM plan_keys WHERE key=?", [k], |r| r
                .get::<_, String>(0))
            .unwrap()
    )
}
fn session(c: &mut Case, date: &str, seconds: i64) -> V {
    c.save("study_sessions",json!({"title":"Proof","start":"01:00","local_date":date,"duration_seconds":seconds,"outcome":"Lemma","continuation":"paused"}))
}
fn period() -> V {
    json!({"from":"2026-12-10","to":"2026-12-16","kind":"weekly"})
}
fn apply(c: &mut Case, mut p: V) -> V {
    let preview = c.go("preview_handoff", p.clone());
    p["proposal"] = preview;
    assert_eq!(
        c.tryit("apply_handoff", p.clone()).unwrap_err().code,
        "CONFIRM"
    );
    p["confirm"] = json!(true);
    let result = c.go("apply_handoff", p.clone());
    let rev = c.rev();
    assert_eq!(c.go("apply_handoff", p), result);
    assert_eq!(rev, c.rev());
    result
}
#[test]
fn qa7_a_raw_ratios_and_thresholds() {
    let mut c = Case::default();
    c.go("settings", json!({"timezone":"UTC","locale":"en"}));
    publish(&mut c);
    for (i, (k, planned, actual)) in [
        ("math", 8, 5),
        ("analysis", 6, 2),
        ("ml", 4, 9),
        ("ar", 7, 5),
        ("en", 3, 2),
    ]
    .into_iter()
    .enumerate()
    {
        let date = format!("2026-12-{}", 16 + i);
        let area = key(&c, k);
        let t=c.save("tasks",json!({"title":k,"status":"todo","area_id":area,"estimated_minutes":planned*60,"due_date":date}));
        accept(&mut c, &day(&date));
        c.now += DAY;
        c.save("study_sessions",json!({"title":k,"area_id":area,"task_id":t,"local_date":date,"start":"09:00","duration_seconds":actual*3600}));
        c.go("complete", json!({"id":t,"confirm":true}));
    }
    let r = c.go("report", json!({"from":"2026-12-16","to":"2026-12-22"}));
    assert_eq!(r["totals"]["baseline_minutes"], 28 * 60);
    assert_eq!(r["totals"]["actual_seconds"], 23 * 3600);
    assert!((r["totals"]["ratio"].as_f64().unwrap() - 23. / 28.).abs() < 1e-9);
    for (k, ratio) in [("analysis", 1. / 3.), ("ml", 2.25)] {
        let a = r["allocation"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["id"] == key(&c, k))
            .unwrap();
        assert_eq!(a["ratio"], ratio);
    }
    assert_eq!(r["completion"]["done"], 5);
    assert_eq!(r["distribution"]["status"], "measured");
    assert!(r["distribution"]["drift"].as_f64().unwrap() > 0.2);
    assert_ne!(r["comparison"]["recommend"], true);
}
#[test]
fn qa7_b_known_zero_missing_rest_pause() {
    let mut c = Case::default();
    for i in 16..=20 {
        let date = format!("2026-12-{i}");
        c.save(
            "tasks",
            json!({"title":date,"estimated_minutes":10,"due_date":date,"status":"todo"}),
        );
        accept(&mut c, &day(&date));
    }
    c.now += 5 * DAY;
    c.go(
        "day_observation",
        json!({"date":"2026-12-16","state":"zero"}),
    );
    c.go(
        "day_observation",
        json!({"date":"2026-12-18","state":"holiday"}),
    );
    c.save("interruptions",json!({"start_date":"2026-12-19","end_date":"2026-12-19","status":"pause","reason":"Illness"}));
    session(&mut c, "2026-12-20", 600);
    let r = c.go("report", json!({"from":"2026-12-16","to":"2026-12-20"}));
    assert_eq!(r["series"][0]["seconds"], 0);
    assert!(r["series"][1]["seconds"].is_null());
    for (i, state) in ["zero", "missing", "rest", "pause", "recorded"]
        .into_iter()
        .enumerate()
    {
        assert_eq!(r["series"][i]["state"], state);
    }
    assert_eq!(
        r["consistency"],
        json!({"met":1,"planned":3,"unknown":1,"zero":1,"ratio":0.5})
    );
    assert_eq!(r["recover"], false);
    assert!(
        c.tryit(
            "day_observation",
            json!({"date":"2026-12-20","state":"zero"})
        )
        .is_err()
    );
    let empty = c.go("report", period());
    assert_eq!(empty["totals"]["actual_seconds"], 0);
    assert!(empty["curriculum"]["ratio"].is_null());
}
#[test]
fn qa7_c_shared_fact_is_a_set() {
    let mut c = Case::default();
    publish(&mut c);
    let leaf = key(&c, "leaf");
    let area = key(&c, "math");
    let project=c.save("projects",json!({"title":"Research","status":"active","project_type":"university","goal_id":leaf,"area_id":area}));
    let node = c.save("knowledge_nodes", json!({"title":"Proofs","area_id":area}));
    c.save(
        "goal_knowledge_links",
        json!({"knowledge_node_id":node,"goal_id":leaf}),
    );
    let id=c.save("study_sessions",json!({"title":"Lemma","local_date":"2026-12-16","start":"00:30","duration_seconds":900,"goal_id":leaf,"project_id":project,"node_id":node,"outcome":"Proof"}));
    for m in c.list("goal_metrics").as_array().unwrap() {
        c.save("metric_observations",json!({"metric_id":m["id"],"source":format!("study:{}",id.as_str().unwrap()),"value":1,"observed_date":"2026-12-16","evidence":"checked"}));
    }
    for g in [V::Null, key(&c, "root"), leaf, key(&c, "other")] {
        let r = c.go("report", json!({"goal":g}));
        assert_eq!(r["totals"]["actual_seconds"], 900, "{g}");
        assert_eq!(r["outputs"], 1);
        assert_eq!(r["activity"][0]["id"], id);
    }
}
#[test]
fn qa7_d_local_history_rebuild() {
    let mut c = Case {
        now: chrono::DateTime::parse_from_rfc3339("2026-12-14T00:01:00+03:30")
            .unwrap()
            .timestamp_millis(),
        ..Default::default()
    };
    c.go("settings", json!({"timezone":"Asia/Tehran","locale":"fa"}));
    let v = publish(&mut c);
    c.now += 3 * DAY;
    let s = session(&mut c, "2026-12-14", 1200);
    c.go(
        "settings",
        json!({"timezone":"America/Los_Angeles","locale":"en"}),
    );
    let mut d = doc();
    d["plan"]["weekly_minutes"] = json!(1200);
    c.go("draft", json!({"doc":d}));
    let id = c.go(
        "request_change",
        json!({"reason":"Capacity","impact":"Hours","evidence":"Fixture"}),
    );
    c.go(
        "decide",
        json!({"id":id,"decision":"approved","override":true}),
    );
    c.go("apply", json!({"id":id}));
    c.go(
        "correct_duration",
        json!({"id":s,"seconds":600,"reason":"Correction"}),
    );
    let r = c.go("report", period());
    assert_eq!(r["series"][3]["strategy"]["state"], "unpublished");
    assert!(r["series"][3]["strategy"]["approved"].is_null());
    assert_eq!(r["series"][4]["strategy"]["approved"], v);
    assert_eq!(r["series"][4]["strategy"]["zone"], "Asia/Tehran");
    assert_eq!(r["series"][4]["seconds"], 600);
    assert_eq!(r["series"][6]["strategy"]["original_weekly_minutes"], 1680);
    assert_eq!(r["series"][6]["strategy"]["weekly_minutes"], 1200);
    c.restart();
    assert_eq!(c.go("report", period()), r);
}
#[test]
fn qa7_e_review_successor_and_authorized_proposal() {
    let mut c = Case::default();
    let v = publish(&mut c);
    let s = session(&mut c, "2026-12-15", 600);
    let goal = key(&c, "leaf");
    c.save(
        "tasks",
        json!({"title":"Late proof","goal_id":goal,"due_date":"2026-12-15","status":"todo"}),
    );
    let mut p = period();
    p["next_action"] = json!("Repeat");
    p["create_followup"] = json!(true);
    p["next_date"] = json!("2026-12-23");
    c.go("review_draft", p.clone());
    c.restart();
    assert_eq!(
        c.go("state", json!({"route":"reviews"}))["review_drafts"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let summary = c.go("review_summary", p.clone());
    assert_eq!(summary["risks"][0]["reasons"][0], "overdue_commitment");
    let first = c.go("record_review", p.clone());
    let read = json!({"id":first});
    let before = c.go("review_snapshot", read.clone());
    c.go(
        "correct_duration",
        json!({"id":s,"seconds":300,"reason":"Break"}),
    );
    p["source_revision"] = summary["source_revision"].clone();
    assert_eq!(
        c.tryit("record_review", p.clone()).unwrap_err().code,
        "STALE"
    );
    p["previous_id"] = first;
    p["source_revision"] = json!(c.rev());
    let second = c.go("record_review", p);
    let next = c.go("review_snapshot", json!({"id":second}));
    assert_eq!(next["version_no"], 2);
    assert_eq!(next["followup_id"], before["followup_id"]);
    assert_eq!(c.list("tasks").as_array().unwrap().len(), 2);
    assert_eq!(
        serde_json::from_str::<V>(next["snapshot_json"].as_str().unwrap()).unwrap()["totals"]["actual_seconds"],
        300
    );
    assert_eq!(c.go("review_snapshot", read), before);
    let result = apply(
        &mut c,
        json!({"review_id":second,"action":"change","input":{"weekly_minutes":1500,"reason":"Reconsider hours"}}),
    );
    assert!(result["target"].is_string());
    assert_eq!(c.list("plan_versions")[0]["id"], v);
    assert_eq!(c.list("plan_versions").as_array().unwrap().len(), 1);
    c.now += 8 * DAY;
    c.now += 5 * 3_600_000;
    c.go("reconcile", json!({}));
    c.go("reconcile", json!({}));
    assert_eq!(
        c.list("reminders")
            .as_array()
            .unwrap()
            .iter()
            .filter(|r| r["kind"] == "checkin")
            .count(),
        1
    );
    let state = c.go("state", json!({"route":"reviews"}));
    assert_eq!(state["pending_reviews"][0]["id"], second);
    c.go(
        "record_review",
        json!({"kind":"weekly","from":"2026-12-17","to":"2026-12-23","skip":true}),
    );
    assert_eq!(
        c.go("state", json!({"route":"reviews"}))["pending_reviews"],
        json!([])
    );
}
#[test]
fn qa7_f_two_week_restart() {
    let mut c = Case::default();
    let t=c.save("tasks",json!({"title":"Essential","priority":"critical","status":"todo","due_date":"2026-12-18","estimated_minutes":40}));
    c.go(
        "change_tasks",
        json!({"ids":[t],"action":"partial","minutes":25}),
    );
    for i in 17..=19 {
        accept(&mut c, &day(&format!("2026-12-{i}")));
    }
    let template = c.save(
        "tasks",
        json!({"title":"Routine","estimated_minutes":10,"status":"todo"}),
    );
    let rule = c.save(
        "recurrence_rules",
        json!({"task_id":template,"title":"Daily","frequency":"daily","start_date":"2026-12-16"}),
    );
    for i in 16..=29 {
        c.go(
            "occurrence",
            json!({"id":rule,"date":format!("2026-12-{i}")}),
        );
    }
    let exam=c.save("calendar_events",json!({"title":"Final","kind":"exam","fixed":1,"start_date":"2026-12-30","end_date":"2026-12-30","start":"09:00","end":"10:00","timezone":"UTC"}));
    c.now += 14 * DAY;
    let state = c.go("state", json!({"route":"recovery"}));
    let nav = &state["navigation"];
    assert_eq!(nav["state"], "recovery");
    let changes: Vec<_> = nav["backlog"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| x["triage"] == "expired")
        .map(|x| json!({"id":x["id"],"action":"skip"}))
        .collect();
    assert_eq!(changes.len(), 14);
    let mut p = json!({"input":{"date":"2026-12-30","start":"09:00","end":"10:30","mode":"minimum","reserve":0},"changes":changes});
    let rev = c.rev();
    p["proposal"] = c.go("preview_recovery", p.clone());
    assert_eq!(c.rev(), rev);
    assert!(p["proposal"]["total"].as_i64().unwrap() <= 25);
    let mut stale = p.clone();
    stale["changes"] = json!([]);
    assert!(c.tryit("recover", stale).is_err());
    assert_eq!(c.rev(), rev);
    c.go("recover", p);
    assert_eq!(c.go("workload", json!({"id":t}))["remaining"], 15);
    assert_eq!(
        c.go("record", json!({"table":"calendar_events","id":exam}))["fixed"],
        1
    );
    let state = c.go("state", json!({"route":"recovery"}));
    assert_eq!(state["recoveries"][0]["changes"], 14);
    assert_eq!(state["report"]["recover"], false);
    assert!(
        !state["navigation"]["backlog"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["triage"] == "expired")
    );
}
#[test]
fn qa7_g_return_and_relink() {
    let mut c = Case::default();
    let path = c.root.path().join("read.txt");
    std::fs::write(&path, "local").unwrap();
    let target = path.with_file_name("relocated.txt");
    let r = c.save("resources", json!({"title":"Book","kind":"file"}));
    let link = c
        .app
        .attach(r.as_str().unwrap(), &path, false, c.rev())
        .unwrap();
    let session=c.save("study_sessions",json!({"title":"Proof","local_date":"2026-12-15","start":"10:00","duration_seconds":600,"resource_id":r,"bookmark":"§12","continuation":"paused"}));
    let id=c.save("interruptions",json!({"start_date":"2026-12-16","status":"pause","reason":"Vacation","excluded_from_consistency":1}));
    std::fs::rename(&path, &target).unwrap();
    c.now += 3 * DAY;
    let start = json!({"mode":"quick","checkpoint_id":session,"resource_id":r});
    assert_eq!(c.tryit("start", start.clone()).unwrap_err().code, "PAUSED");
    let state = c.go("state", json!({"route":"recovery"}));
    assert_eq!(state["navigation"]["previous"]["bookmark"], "§12");
    let q = json!({"owner":"resources","id":r});
    assert_eq!(c.go("owner_files", q.clone())[0]["available"], false);
    c.app
        .relink(link.as_str().unwrap(), &target, c.rev())
        .unwrap();
    assert_eq!(c.go("owner_files", q)[0]["available"], true);
    c.go("return_from_pause", json!({"id":id}));
    let timer = c.go("start", start);
    c.now += 30_000;
    c.go("finish", json!({"id":timer,"outcome":"Continued"}));
    assert_eq!(
        c.go("record", json!({"table":"study_sessions","id":session}))["bookmark"],
        "§12"
    );
    let a = c.go("report", json!({}));
    assert_eq!(a["totals"]["actual_seconds"], 630);
    assert_eq!(a["exceptions"][0]["end_date"], "2026-12-18");
    assert_eq!(c.list("focus_contexts")[0]["resumed_from"], session);
}
#[test]
fn qa7_h_private_search_and_rebuild() {
    let mut c = Case::default();
    publish(&mut c);
    let goal = key(&c, "root");
    let idea = c.save("ideas", json!({"title":"Observation","status":"inbox"}));
    let session = session(&mut c, "2026-12-12", 120);
    c.go(
        "settings",
        json!({"locale":"fa","timezone":"UTC","journal_search":1}),
    );
    let title = "یادداشت كِتاب ۱۲ Mixed";
    let entry=c.save("journal_entries",json!({"title":title,"goal_id":goal,"session_id":session,"idea_id":idea,"local_date":"2026-12-12","entry_kind":"daily","energy":"0","mood":"quiet","body_md":"**عَرَبِيّ**","tags":"private"}));
    for text in ["عَرَبِيّ", "Private entry"] {
        c.save(
            "journal_entries",
            json!({"title":text,"entry_kind":"independent","local_date":"2026-12-13"}),
        );
    }
    let hit = c.go("search", json!({"q":"کتاب 12 MIXED"}))[0].clone();
    assert_eq!(hit["id"], entry);
    assert_eq!(
        c.go("resolve_hit", hit.clone())["links"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    c.go("settings",json!({"locale":"fa","timezone":"UTC","journal_search":0,"journal_mood":0,"journal_energy":1}));
    assert_eq!(c.go("search", json!({"q":"کتاب 12 mixed"})), json!([]));
    assert!(c.tryit("resolve_hit", hit).is_err());
    assert!(
        c.tryit(
            "save",
            json!({"table":"journal_entries","id":entry,"data":{"mood":"change"}})
        )
        .is_err()
    );
    c.go(
        "save",
        json!({"table":"journal_entries","id":entry,"data":{"tags":"new"}}),
    );
    let rows = c.go("journal", json!({"q":"new","date":"2026-12-12"}));
    assert_eq!(rows[0]["mood"], "quiet");
    assert_eq!(rows[0]["energy"], "0");
    assert_eq!(rows[0]["title"], title);
    assert_eq!(c.go("journal", json!({})).as_array().unwrap().len(), 3);
    assert!(!c.go("review_summary", period()).to_string().contains(title));
    assert!(!c.go("reconcile", json!({})).to_string().contains(title));
    let items: Vec<_> = (0..85)
        .map(|i| json!({"table":"tasks","data":{"title":format!("paginated {i}"),"status":"todo"}}))
        .collect();
    c.go("bulk", json!({"entries":items}));
    let index = c.go("rebuild_search", json!({}));
    assert_eq!(
        index["fts5"],
        c.db()
            .query_row("SELECT sqlite_compileoption_used('ENABLE_FTS5')", [], |r| r
                .get::<_, bool>(0))
            .unwrap()
    );
    assert_eq!(c.go("search", json!({"q":"%_"})), json!([]));
    let page = c.go("search", json!({"q":"paginated","offset":80}));
    assert_eq!(page.as_array().unwrap().len(), 5);
    let id = &page[4]["id"];
    let target = json!({"table":"tasks","id":id});
    c.go(
        "save",
        json!({"table":"tasks","id":id,"data":{"title":"Rare word"}}),
    );
    let query = json!({"q":"rare word"});
    assert_eq!(c.go("search", query.clone())[0]["id"], *id);
    let backup = c.go("backup", json!({}));
    c.go("trash", target.clone());
    assert_eq!(c.go("search", query.clone()), json!([]));
    c.go("restore", target.clone());
    assert_eq!(c.go("search", query.clone())[0]["id"], *id);
    c.go("trash", target);
    c.go(
        "replace",
        json!({"name":backup["name"],"confirm":"RESTORE"}),
    );
    assert_eq!(c.go("search", query)[0]["id"], *id);
    assert_eq!(c.go("search", json!({"q":"کتاب 12 mixed"})), json!([]));
}
#[test]
fn qa7_i_filters_and_review_parity() {
    let mut c = Case::default();
    publish(&mut c);
    let goal = key(&c, "leaf");
    let parent = key(&c, "root");
    let area = key(&c, "math");
    let node = c.save(
        "knowledge_nodes",
        json!({"title":"موضوع","chapter":"1","area_id":area}),
    );
    c.save(
        "goal_knowledge_links",
        json!({"goal_id":goal,"knowledge_node_id":node}),
    );
    c.save("study_sessions",json!({"title":"Proof","area_id":area,"node_id":node,"goal_id":goal,"local_date":"2026-12-15","start":"09:00","duration_seconds":1800,"outcome":"Output"}));
    session(&mut c, "2026-12-15", 600);
    c.save(
        "tasks",
        json!({"title":"Elsewhere","due_date":"2026-12-15","status":"todo","estimated_minutes":40}),
    );
    for n in [
        node.clone(),
        c.save("knowledge_nodes", json!({"title":"Other"})),
    ] {
        let item = c.save("review_items", json!({"node_id":n,"due_date":"2026-12-15"}));
        c.go("grade", json!({"id":item,"outcome":"good"}));
    }
    let mut p = period();
    p["area"] = area;
    p["goal"] = parent;
    let r = c.go("report", p.clone());
    let review = c.go("review_summary", p.clone());
    for (k, v) in r.as_object().unwrap() {
        assert_eq!(v, &review[k], "{k}");
    }
    assert_eq!(r["outputs"], 1);
    assert_eq!(r["review_count"], 1);
    assert_eq!(r["totals"]["actual_seconds"], 1800);
    assert!(r["totals"]["ratio"].is_null());
    assert_eq!(r["curriculum"]["topics"], 1);
    assert_eq!(r["curriculum"]["covered"], 1);
    assert!(r["chapters"][0]["level"].is_null());
    assert_eq!(r["completion"]["remaining_minutes"], 0);
    let stored = c.go("record_review", p);
    let snap = c.go("review_snapshot", json!({"id":stored}));
    assert_eq!(
        serde_json::from_str::<V>(snap["snapshot_json"].as_str().unwrap()).unwrap(),
        review
    );
}
#[test]
fn qa7_j_feedback_loop() {
    let mut c = Case::default();
    let version = publish(&mut c);
    let area = key(&c, "math");
    let goal = key(&c, "leaf");
    let node = c.save("knowledge_nodes", json!({"title":"Sets","area_id":area}));
    let mut last = V::Null;
    for i in 13..=15 {
        last=c.save("study_sessions",json!({"title":"Sets","local_date":format!("2026-12-{i}"),"start":"09:00","duration_seconds":3600,"area_id":area,"goal_id":goal,"node_id":node,"outcome":"Proof","bookmark":"Exercise 2","continuation":"paused"}));
    }
    let a=c.save("assessments",json!({"node_id":node,"session_id":last,"area_id":area,"title":"Test","type":"external","result":"fail","raw_score":4,"max_score":20,"source":"External paper","rubric":"Proof steps","conditions":"closed","difficulty":"standard","scoring_system":"points","exam_scope":"Sets","assessed_date":"2026-12-15"}));
    let retry = c.go(
        "corrective_review",
        json!({"id":a,"title":"Retry proof","minutes":15}),
    );
    let report = c.go("review_summary", period());
    assert_eq!(report["distribution"]["status"], "measured");
    assert!(report["distribution"]["drift"].as_f64().unwrap() > 0.7);
    assert_eq!(report["assessments"][0]["id"], a);
    let review = c.go("record_review", period());
    let snapshot = c.go("review_snapshot", json!({"id":review}));
    let input = day("2026-12-17");
    accept(&mut c, &input);
    let mut p = json!({"action":"week","input":input,"review_id":review});
    let before = c.list("daily_plans")[0].clone();
    let preview = c.go("preview_handoff", p.clone());
    c.save(
        "tasks",
        json!({"title":"New commitment","estimated_minutes":10,"status":"todo"}),
    );
    p["proposal"] = preview;
    p["confirm"] = json!(true);
    assert_eq!(
        c.tryit("apply_handoff", p.clone()).unwrap_err().code,
        "STALE"
    );
    let result = apply(
        &mut c,
        json!({"action":"week","input":input,"review_id":review}),
    );
    assert_eq!(result["applied"], true);
    let schedules = c.list("daily_plans");
    let first: Vec<_> = schedules
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| x["local_date"] == "2026-12-17")
        .collect();
    assert_eq!(first, vec![&before]);
    c.now += 14 * DAY;
    let mut recovery = json!({"input":day("2026-12-30"),"changes":[{"id":retry,"action":"keep"}]});
    recovery["proposal"] = c.go("preview_recovery", recovery.clone());
    c.go("recover", recovery);
    let id = c.go(
        "start",
        json!({"mode":"quick","checkpoint_id":last,"node_id":node}),
    );
    c.now += 30_000;
    c.go("finish", json!({"id":id,"outcome":"Resumed"}));
    assert_eq!(c.go("review_snapshot", json!({"id":review})), snapshot);
    assert_eq!(c.list("plan_versions")[0]["id"], version);
    assert_eq!(c.go("report", period())["totals"]["actual_seconds"], 10800);
    assert_eq!(c.go("health", json!({}))["integrity"], "ok");
}
#[test]
fn qa7_each_period_can_prepare_a_week_without_writing() {
    let mut c = Case::default();
    for kind in ["daily", "weekly", "monthly", "quarterly", "annual"] {
        let review = c.go(
            "record_review",
            json!({"kind":kind,"from":"2026-12-10","to":"2026-12-16"}),
        );
        let rev = c.rev();
        let result = c.go(
            "preview_handoff",
            json!({"action":"week","review_id":review,"input":day("2026-12-20")}),
        );
        assert_eq!(result["days"].as_array().unwrap().len(), 7);
        assert_eq!(c.rev(), rev);
    }
    assert_eq!(c.list("daily_plans"), json!([]));
}
