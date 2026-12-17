mod common;
use common::Case;
use serde_json::{Value as V, json};
fn new_task(c: &mut Case, title: &str, m: i64) -> V {
    c.save(
        "tasks",
        json!({"title":title,"status":"todo","estimated_minutes":m}),
    )
}
#[test]
fn persisted_constraints_reassess() {
    let mut c = Case::default();
    let t = new_task(&mut c, "work", 15);
    let cfg = json!({"date":"2026-12-16","start":"09:00","end":"10:00","reserve":5,"mode":"standard","cap":20});
    let p = c.go("proposal", cfg.clone());
    c.go("accept", json!({"input":cfg,"proposal":p}));
    c.restart();
    let nav = c.go("dashboard", json!({}))["navigation"].clone();
    assert_eq!(nav["recommended"]["id"], t);
    assert_eq!(nav["capacity"], 20);
    c.now += 3600000;
    c.save(
        "study_sessions",
        json!({"local_date":"2026-12-16","title":"review","duration_seconds":600,"start":"00:00"}),
    );
    let n = c.go("navigate", json!({}));
    assert_eq!(n["capacity"], 10);
    assert!(n["recommended"].is_null());
    c.save(
        "interruptions",
        json!({"start_date":"2026-12-16","status":"pause"}),
    );
    c.save(
        "interruptions",
        json!({"start_date":"2026-12-16","status":"exception","capacity_override":60}),
    );
    assert_eq!(c.go("navigate", json!({}))["capacity"], 0);
    assert_eq!(c.list("daily_plans").as_array().unwrap().len(), 1);
}
#[test]
fn batch_undo_is_atomic_and_stale_safe() {
    let mut c = Case::default();
    let a = new_task(&mut c, "a", 20);
    let b = new_task(&mut c, "b", 10);
    let fixed = c.save(
        "tasks",
        json!({"title":"deadline","status":"todo","fixed":1}),
    );
    let revision = c.rev();
    assert!(
        c.tryit(
            "change_tasks",
            json!({"ids":[a,fixed],"action":"cancel","confirm":true})
        )
        .is_err()
    );
    assert_eq!(c.rev(), revision);
    let events = c.go("change_tasks", json!({"ids":[b,a],"action":"order"}));
    assert_eq!(c.list("tasks")[0]["id"], b);
    c.go("undo_tasks", json!({"events":events}));
    let events = c.go(
        "change_tasks",
        json!({"ids":[b,a],"action":"cancel","confirm":true}),
    );
    c.restart();
    c.go("undo_tasks", json!({"events":events}));
    assert_eq!(
        c.go("record", json!({"table":"tasks","id":b}))["status"],
        "todo"
    );
    let events = c.go(
        "change_tasks",
        json!({"ids":[b,a],"action":"priority","priority":"low"}),
    );
    c.go("complete", json!({"id":a,"confirm":true}));
    let rev = c.rev();
    assert!(c.tryit("undo_tasks", json!({"events":events})).is_err());
    assert_eq!(c.rev(), rev);
    assert_eq!(
        c.go("record", json!({"table":"tasks","id":b}))["priority"],
        "low"
    );
}
fn import(g: &V) -> V {
    let mut entries = vec![];
    for mut n in g["nodes"].as_array().unwrap().clone() {
        let k = n.as_object_mut().unwrap().remove("key").unwrap();
        entries.push(
            json!({"key":format!("${}",k.as_str().unwrap()),"table":"knowledge_nodes","data":n}),
        );
    }
    for mut e in g["edges"].as_array().unwrap().clone() {
        for (name, field) in [("from", "from_node_id"), ("to", "to_node_id")] {
            let value = e.as_object_mut().unwrap().remove(name).unwrap();
            e[field] = json!(format!("${}", value.as_str().unwrap()));
        }
        entries.push(json!({"table":"knowledge_edges","data":e}));
    }
    json!({"entries":entries})
}
#[test]
fn graph_paging_roundtrip_rollback() {
    let mut a = Case::default();
    let nodes: Vec<_> = (0..521)
        .map(|i| json!({"key":format!("n{i}"),"title":format!("node{i}"),"sort_order":i}))
        .collect();
    let edges:Vec<_>=(1..521).map(|i|json!({"from":format!("n{}",i-1),"to":format!("n{i}"),"edge_type":"prerequisite","hard":1})).collect();
    a.go("bulk", import(&json!({"nodes":nodes,"edges":edges})));
    let export = a.go("graph_export", json!({}));
    assert_eq!(export["nodes"].as_array().unwrap().len(), 521);
    assert_eq!(export["edges"].as_array().unwrap().len(), 520);
    assert_eq!(
        a.go("atlas_page", json!({"offset":500}))["nodes"]
            .as_array()
            .unwrap()
            .len(),
        21
    );
    let mut b = Case::default();
    let mut invalid = export.clone();
    let mut edge = invalid["edges"][0].clone();
    let x = edge["from"].clone();
    edge["from"] = edge["to"].clone();
    edge["to"] = x;
    invalid["edges"].as_array_mut().unwrap().push(edge);
    let rev = b.rev();
    assert_eq!(
        b.tryit("bulk", import(&invalid)).unwrap_err().code,
        "CYCLE_DETECTED"
    );
    assert_eq!(b.rev(), rev);
    b.go("bulk", import(&export));
    b.restart();
    let found = b.go("atlas_page", json!({"q":"node520"}));
    assert_eq!(found["total"], 1);
    let path = b.go("path_for", json!({"id":found["nodes"][0]["id"]}));
    assert_eq!(path["path"].as_array().unwrap().len(), 520);
    assert_eq!(path["next"][0]["title"], "node0");
}
#[test]
fn compatible_measurement_series() {
    let mut c = Case::default();
    let language = c.save("languages", json!({"title":"Track","code":"xx","active":1}));
    let reading = c.save(
        "language_skills",
        json!({"language_id":language,"title":"Reading"}),
    );
    let writing = c.save(
        "language_skills",
        json!({"language_id":language,"title":"Writing"}),
    );
    for (d, skill, conditions) in [
        (10, &reading, "timed"),
        (11, &writing, "timed"),
        (12, &reading, "free"),
        (13, &reading, "timed"),
    ] {
        c.save("assessments",json!({"title":"paper","type":"exam","rubric":"standard","source":"paper","conditions":conditions,"raw_score":d,"max_score":20,"language_skill_id":skill,"result":"partial","assessed_date":format!("2026-12-{d}")}));
    }
    let pr = c.save(
        "projects",
        json!({"title":"research","status":"draft","project_type":"research"}),
    );
    for (day, dataset, unit) in [
        (10, "A", "m"),
        (11, "A", "s"),
        (12, "B", "m"),
        (13, "A", "m"),
    ] {
        let experiment = c.save(
            "experiments",
            json!({"title":"trial","project_id":pr,"dataset_ref":dataset}),
        );
        c.save("experiment_results",json!({"experiment_id":experiment,"metric_name":"test","unit":unit,"value":day,"outcome":"inconclusive","observed_date":format!("2026-12-{day}")}));
    }
    let r = c.go("report", json!({}));
    for k in ["trends", "measurements"] {
        let v = r[k].as_array().unwrap();
        assert_eq!(v.len(), 4);
        assert!(v[..3].iter().all(|t| t["previous_id"].is_null()));
        assert_eq!(v[3]["previous_id"], v[0]["id"]);
    }
    assert_eq!(r["trends"][3]["previous"], 0.5);
    assert_eq!(r["measurements"][3]["previous"].as_f64(), Some(10.));
}
#[test]
fn notification_wake_and_exclusions() {
    let mut c = Case::default();
    c.now = c.now.div_euclid(86400000) * 86400000 + 9 * 3600000 + 40000;
    let event=c.save("calendar_events",json!({"title":"exam","start_date":"2026-12-15","start":"09:01","end":"10:00","timezone":"UTC","kind":"exam"}));
    c.save(
        "recurrence_rules",
        json!({"title":"daily","event_id":event,"frequency":"daily","start_date":"2026-12-15"}),
    );
    let r = c.go("reconcile", json!({}));
    assert_eq!(r["wake"], 20);
    c.now += 20000;
    let r = c.go("reconcile", json!({}));
    assert!(r["digest"].as_array().unwrap().contains(&json!("exam")));
    assert_eq!(c.go("reconcile", json!({}))["digest"], json!([]));
    let reminder = c
        .list("reminders")
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["kind"] == "exam")
        .unwrap()
        .clone();
    c.go("snooze", json!({"id":reminder["id"],"minutes":5}));
    c.go(
        "settings",
        json!({"timezone":"UTC","locale":"en","disabled":"exam"}),
    );
    c.now += 300000;
    assert_eq!(c.go("reconcile", json!({}))["digest"], json!([]));
}

#[test]
fn focus_checkpoint_and_distinct_exercises() {
    let mut c = Case::default();
    let r = c.save("resources", json!({"title":"book","kind":"book"}));
    let id = c.go("start", json!({"mode":"quick","resource_id":r}));
    c.now += 30000;
    c.go("finish",json!({"id":id,"outcome":"example","bookmark":"p10","next_action":"try again","checklist":"example,summary"}));
    c.restart();
    let n = c.go("navigate", json!({}));
    assert_eq!(n["previous"]["bookmark"], "p10");
    assert_eq!(n["previous"]["resource_id"], r);
    assert_eq!(c.list("study_sessions")[0]["checklist"], "example,summary");
    assert_eq!(c.list("resources")[0]["bookmark"], "p10");
    let a = c.save(
        "problem_records",
        json!({"title":"one","independent":0,"status":"open"}),
    );
    c.save(
        "problem_records",
        json!({"title":"second attempt","independent":1,"unique_problem_key":a,"status":"solved"}),
    );
    let counts = c.go("state", json!({"route":"study"}))["atlas"]["exercises"].clone();
    assert_eq!(
        counts,
        json!({"unique_count":1,"independent":1,"assisted":1,"unclassified":0})
    );
}
#[test]
fn review_periods_and_atomic_followup() {
    let mut c = Case::default();
    for kind in ["daily", "weekly", "monthly", "quarterly", "annual"] {
        let mut p = json!({"kind":kind,"from":"2026-12-16","to":"2026-12-16","next_action":"follow up","create_followup":true});
        let r = c.go("review_summary", p.clone());
        assert_eq!(r["goal_progress"], json!([]));
        assert!(r["distribution"]["drift"].is_null());
        c.go("record_review", p.clone());
        p["skip"] = json!(true);
        c.go("record_review", p);
    }
    assert_eq!(c.list("tasks").as_array().unwrap().len(), 5);
    assert_eq!(c.list("periodic_reviews").as_array().unwrap().len(), 10);
    let rev = c.rev();
    assert!(
        c.tryit(
            "record_review",
            json!({"kind":"weekly","create_followup":true})
        )
        .is_err()
    );
    assert_eq!(rev, c.rev());
}
