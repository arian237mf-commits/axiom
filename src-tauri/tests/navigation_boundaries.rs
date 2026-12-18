mod common;
use common::Case;
use serde_json::{Value, json};

fn noon(day: &str) -> i64 {
    chrono::DateTime::parse_from_rfc3339(&format!("{day}T12:00:00Z"))
        .unwrap()
        .timestamp_millis()
}

#[test]
fn midnight_offsets_dst_and_capacity_overrides() {
    let mut c = Case::default();
    c.go(
        "settings",
        json!({"timezone":"America/New_York","locale":"en"}),
    );
    let mut window =
        json!({"date":"2027-03-14","mode":"standard","start":"00:00","end":"04:00","reserve":15});
    let probe = |c: &mut Case, w: &Value, expected: i64| {
        let rev = c.rev();
        let p = c.go("proposal", w.clone());
        assert_eq!(p["capacity"], expected, "{p}");
        assert!(p["total"].as_i64().unwrap() <= expected);
        assert_eq!(c.rev(), rev);
    };
    probe(&mut c, &window, 165); // 00:00–04:00 loses one hour in New York.
    for (zone, day, from, to, kind, expected) in [
        (
            "America/Los_Angeles",
            "2027-03-13",
            "20:45",
            "21:20",
            "exam",
            145,
        ),
        ("UTC", "2027-03-14", "06:30", "07:00", "exam", 115),
        ("Europe/London", "2027-03-14", "06:45", "07:15", "rest", 100),
    ] {
        c.go("save",json!({"table":"calendar_events","override":true,"data":{"title":zone,"timezone":zone,"start_date":day,"start":from,"end":to,"kind":kind,"fixed":1}}));
        probe(&mut c, &window, expected);
    }
    c.save("interruptions",json!({"status":"exception","start_date":"2027-03-14","end_date":"2027-03-14","capacity_override":40}));
    window["cap"] = json!(200);
    probe(&mut c, &window, 40);
    window["mode"] = json!("minimum");
    probe(&mut c, &window, 25);
    window["mode"] = json!("rest");
    probe(&mut c, &window, 0);
    window["mode"] = json!("deep");
    window["start"] = json!("02:15");
    assert_eq!(
        c.tryit("proposal", window.clone()).unwrap_err().code,
        "DST_GAP"
    );
    window["start"] = json!("00:00");
    window["cap"] = Value::Null;
    window["date"] = json!("2027-11-07");
    c.restart();
    probe(&mut c, &window, 285); // The fall transition adds one hour.
    c.go("settings", json!({"timezone":"UTC","locale":"en"}));
    probe(&mut c, &window, 225);
    window["date"] = json!("2027-03-14");
    window["reserve"] = json!(300);
    probe(&mut c, &window, 0);
}

#[test]
fn two_calendar_windows_keep_strategy_and_distinct_exception_targets() {
    let mut c = Case {
        now: noon("2027-03-17"),
        ..Case::default()
    };
    let settings = |c: &mut Case, calendar: &str, tz: &str| {
        c.go(
            "settings",
            json!({"locale":"fa","calendar":calendar,"timezone":tz}),
        );
    };
    settings(&mut c, "gregory", "UTC");
    let mut doc = json!({"kind":"axiom.plan","schema_version":1,"seasons":[],"milestones":[],"knowledge_nodes":[],"knowledge_edges":[],"resources":[],"capacity_profiles":[],"calendar_events":[],"task_templates":[]});
    doc["plan"] = json!({"title":"Calendar boundaries","start_date":"2027-01-01","end_date":"2027-12-31","status":"draft"});
    doc["areas"] = json!([{"key":"a","title":"A","allocation_bp":10000},{"key":"b","title":"B","allocation_bp":0}]);
    doc["goals"] = json!([{"key":"g","title":"G","area_key":"a"}]);
    c.go("draft", json!({"doc":doc}));
    let v1 = c.go("publish", json!({}));
    let id = |c: &mut Case, title: &str| {
        c.list("life_areas")
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["title"] == title)
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned()
    };
    let a = id(&mut c, "A");
    let b = id(&mut c, "B");
    c.now = noon("2027-03-24");
    settings(&mut c, "persian", "Asia/Tehran");
    for r in doc["areas"].as_array_mut().unwrap() {
        r["allocation_bp"] = json!(5000);
    }
    c.go("draft", json!({"doc":doc}));
    let change = c.go("request_change", json!({"reason":"New weights"}));
    c.go(
        "decide",
        json!({"id":change,"decision":"approved","override":true}),
    );
    c.go("apply", json!({"id":change}));
    let v2 = c.go("dashboard", json!({}))["navigation"]["version"].clone();
    assert_ne!(v1, v2);
    c.now = noon("2027-03-31");
    for day in [17, 18, 22, 24, 25, 29] {
        c.save("study_sessions",json!({"title":"Activity","local_date":format!("2027-03-{day}"),"start":"08:00","duration_seconds":2400,"area_id":if day<24 {&b} else {&a}}));
    }
    let range = json!({"from":"2027-03-17","to":"2027-03-30"});
    let before = c.go("report", range.clone());
    assert_eq!(before["comparison"]["recommend"], true);
    for (start, end, target) in [(18, 19, &b), (23, 25, &a)] {
        c.save("allocation_exceptions",json!({"title":"Temporary","reason":"Exam","start_date":format!("2027-03-{start}"),"end_date":format!("2027-03-{end}"),"shares_json":json!({target.clone():10000}).to_string()}));
    }
    let r = c.go("report", range.clone());
    assert_eq!(r["distribution"]["reference_days"], 0);
    assert_eq!(r["distribution"]["areas"][&a]["target"], 7500);
    assert_eq!(r["distribution"]["drift"], 0.25);
    assert_eq!(r["distribution"]["adjusted"]["areas"][&a]["target"], 6786);
    assert_eq!(r["comparison"]["recommend"], false);
    for (i, (baseline, temporary)) in [(1., 0.7143), (0.5, 0.3571)].into_iter().enumerate() {
        let w = &r["comparison"]["windows"][i];
        assert_eq!(w["status"], "measured");
        assert_eq!(w["exception"], true);
        assert_eq!(w["drift"], baseline);
        assert!((w["adjusted"].as_f64().unwrap() - temporary).abs() < 1e-10);
    }
    c.restart();
    settings(&mut c, "gregory", "America/New_York");
    let rev = c.rev();
    let again = c.go("report", range);
    for k in ["distribution", "comparison", "version"] {
        assert_eq!(r[k], again[k]);
    }
    assert_eq!(again["version"], v2);
    assert_eq!(c.list("plan_versions").as_array().unwrap().len(), 2);
    assert_eq!(c.rev(), rev);
}

#[test]
fn restore_and_replay_linked_grades_across_policy_changes() {
    let mut c = Case::default();
    let first = "2,4,7,14,27,56,90,180";
    let second = "3,5,9,15,28,59,93,181";
    let standard = "1,3,7,14,30,60,90,180";
    let node = c.save("knowledge_nodes", json!({"title":"Topic"}));
    let id = c.save(
        "review_items",
        json!({"node_id":node,"due_date":"2027-03-13"}),
    );
    let mut expected = vec![];
    // Include the US change to daylight saving time, a missed card and policy reuse.
    for (day, policy, version, outcome, before, after, due) in [
        ("2027-03-13", standard, 1, "good", 0, 1, "2027-03-14"),
        ("2027-03-14", first, 2, "easy", 1, 3, "2027-03-21"),
        ("2027-03-22", second, 3, "hard", 3, 2, "2027-03-31"),
        ("2027-03-31", first, 2, "again", 2, 0, "2027-04-01"),
        ("2027-04-01", standard, 1, "good", 0, 1, "2027-04-02"),
    ] {
        c.now = noon(day);
        c.go(
            "settings",
            json!({"locale":"en","timezone":"America/New_York","review_days":policy}),
        );
        let session=c.save("study_sessions",json!({"title":"Recall","node_id":node,"local_date":day,"start":"06:30","duration_seconds":600}));
        let grade = c.go(
            "grade",
            json!({"id":id,"outcome":outcome,"session_id":session}),
        );
        expected.push((
            grade, session, version, outcome, before, after, day, due, policy,
        ));
        assert!(
            c.go("state", json!({"route":"study"}))["queue"]
                .as_array()
                .unwrap()
                .is_empty()
        );
    }
    let backup = c.go("backup", json!({}));
    c.now = noon("2027-04-06");
    c.go("grade", json!({"id":id,"outcome":"again"}));
    c.go(
        "replace",
        json!({"name":backup["name"],"confirm":"RESTORE"}),
    );
    c.restart();
    let logs = c.list("review_logs");
    assert_eq!(logs.as_array().unwrap().len(), 5);
    assert_eq!(c.list("mastery_evidence"), json!([]));
    let db = c.db();
    let mut previous = "2027-03-13";
    for (grade, session, version, outcome, before, after, day, due, policy) in expected {
        let row = logs
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == grade)
            .unwrap();
        assert_eq!(row["stage_before"], before);
        assert_eq!(row["stage_after"], after);
        assert_eq!(row["outcome"], outcome);
        assert_eq!(row["due_before"], previous);
        assert_eq!(row["due_after"], due);
        assert_eq!(row["local_date"], day);
        assert_eq!(row["session_id"], session);
        previous = due;
        // Each grade atomically records a reschedule before the immutable log.
        let (saved_version,saved_due):(i64,String)=db.query_row(
            "SELECT json_extract(i.payload_json,'$.policy_version'), json_extract(i.payload_json,'$.due_date') FROM sync_events g JOIN sync_events i ON i.device_seq=g.device_seq-1 WHERE g.entity_type='review_logs' AND g.entity_id=? AND i.entity_type='review_items' AND i.entity_id=?",
            [grade.as_str().unwrap(),id.as_str().unwrap()],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
        assert_eq!(saved_version, version);
        assert_eq!(saved_due, due);
        let intervals = if version == 1 {
            standard.to_owned()
        } else {
            let serialized: String = db
                .query_row(
                    "SELECT days FROM review_policies WHERE rowid+1=?",
                    [version],
                    |r| r.get(0),
                )
                .unwrap();
            serialized.trim_matches(['[', ']']).to_owned()
        };
        assert_eq!(intervals, policy);
        let days: Vec<i64> = intervals.split(',').map(|s| s.parse().unwrap()).collect();
        let interval = match outcome {
            "good" => days[before as usize],
            "easy" => days[(before + 1) as usize],
            "hard" => days[after as usize],
            "again" => 1,
            _ => unreachable!(),
        };
        let replay = day.parse::<chrono::NaiveDate>().unwrap() + chrono::Duration::days(interval);
        assert_eq!(replay.to_string(), due);
    }
}
