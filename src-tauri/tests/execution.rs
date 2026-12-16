mod common;
use common::Case;
use serde_json::{Value as V, json};
#[test]
fn planner() {
    let mut a = Case::default();
    let mut ids = vec![];
    for (title, priority, m) in [
        ("A", "critical", 25),
        ("B", "high", 35),
        ("C", "normal", 40),
    ] {
        ids.push(a.save("tasks",json!({"title":title,"priority":priority,"estimated_minutes":m,"status":"todo","due_date":"2027-01-01"})));
    }
    let cfg = json!({"date":"2027-01-01","start":"09:00","end":"10:30","mode":"standard","reserve":0,"cap":60});
    let p = a.go("proposal", cfg.clone());
    assert_eq!(p["total"], 60);
    assert_eq!(p["blocks"][1]["title"], "B");
    assert_eq!(p["conflicts"][0], "C");
    a.go("accept", json!({"input":cfg,"proposal":p}));
    assert!(
        a.tryit("accept", json!({"input":cfg,"proposal":p}))
            .is_err()
    );
    for (x, y) in [(2, 1), (1, 0)] {
        a.save(
            "task_dependencies",
            json!({"prerequisite_task_id":ids[x],"dependent_task_id":ids[y],"hard":1}),
        );
    }
    assert_eq!(a.tryit("save",json!({"table":"task_dependencies","data":{"prerequisite_task_id":ids[0],"dependent_task_id":ids[2]}})).unwrap_err().code,"CYCLE_DETECTED");
    assert_eq!(a.go("proposal", cfg)["total"], 40);
    for _ in 0..2 {
        a.go("complete", json!({"id":ids[2],"confirm":true}));
    }
    a.restart();
    assert_eq!(
        a.db()
            .query_row(
                "select count(*) from domain_events where event_type='TaskCompleted'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        1
    );
}
#[test]
fn capacity() {
    let mut a = Case::default();
    a.save("calendar_events",json!({"title":"A","start_date":"2027-01-01","start":"09:20","end":"09:50","timezone":"UTC","fixed":1}));
    let mut cfg =
        json!({"date":"2027-01-01","start":"09:00","end":"10:30","mode":"standard","reserve":10});
    assert_eq!(a.go("proposal", cfg.clone())["capacity"], 50);
    cfg["mode"] = json!("rest");
    assert_eq!(a.go("proposal", cfg)["capacity"], 0);
    for x in 0..1000 {
        let w = axiom::engines::schedule::free(
            vec![(0, 90), (30, 100)],
            vec![(x % 40, 50), (x % 30, 60)],
        );
        assert_eq!(
            w.iter().map(|(a, b)| b - a).sum::<i64>(),
            40 + (x % 40).min(x % 30)
        );
    }
}
#[test]
fn recurrence() {
    let mut a = Case::default();
    let id=a.save("calendar_events",json!({"title":"A","start_date":"2026-03-01","start":"09:20","end":"09:50","timezone":"America/New_York","fixed":1}));
    let rule = a.save(
        "recurrence_rules",
        json!({"event_id":id,"title":"weekly","frequency":"weekly","start_date":"2026-03-01"}),
    );
    let range = json!({"from":"2026-03-01","to":"2026-03-16"});
    let list = a.go("calendar", range.clone());
    assert_eq!(
        list[1]["start_at_ms"].as_i64().unwrap() - list[0]["start_at_ms"].as_i64().unwrap(),
        167 * 3600000
    );
    a.save("recurrence_exceptions",json!({"rule_id":rule,"occurrence_date":"2026-03-08","exception_type":"move","replacement_date":"2026-03-09"}));
    a.restart();
    let new = a.go("calendar", range);
    assert_eq!(new[1]["occurrence_key"], list[1]["occurrence_key"]);
    assert_eq!(new[2], list[2]);
    assert_eq!(new[3], V::Null);
    let t = a.save("tasks", json!({"title":"M","status":"todo"}));
    let r = a.save(
        "recurrence_rules",
        json!({"title":"monthly","frequency":"monthly","start_date":"2026-01-31","task_id":t}),
    );
    assert!(
        a.tryit("occurrence", json!({"id":r,"date":"2026-02-28"}))
            .is_err()
    );
    let x = json!({"id":r,"date":"2026-03-31"});
    assert_eq!(a.go("occurrence", x.clone()), a.go("occurrence", x));
}
