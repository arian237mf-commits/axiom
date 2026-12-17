mod common;
use common::Case;
use serde_json::{Value, json};
use std::time::Instant;
fn task(c: &mut Case, title: &str, m: i64, priority: &str) -> Value {
    c.save(
        "tasks",
        json!({"title":title,"estimated_minutes":m,"priority":priority,"status":"todo"}),
    )
}
fn compare(c: &mut Case, op: &str, mut cfg: Value, fixture: &str) -> (Value, Value) {
    let mut outputs = vec![];
    for policy in ["greedy", "auto"] {
        cfg["strategy"] = json!(policy);
        let payload = if op == "proposal" {
            cfg.clone()
        } else {
            json!({"input":cfg})
        };
        let rev = c.rev();
        let mut times = vec![];
        let first = c.go(op, payload.clone());
        for _ in 0..9 {
            let clock = Instant::now();
            let p = c.go(op, payload.clone());
            times.push(clock.elapsed().as_micros());
            assert_eq!(first, p);
        }
        times.sort();
        assert_eq!(rev, c.rev());
        println!(
            "{fixture} {policy} total={} strategy={} trials={} median={}us max={}us",
            first["total"], first["strategy"], first["trials"], times[4], times[8]
        );
        outputs.push(first);
    }
    (outputs.remove(0), outputs.remove(0))
}
#[test]
fn fragmented_day() {
    let mut c = Case::default();
    c.save("calendar_events",json!({"title":"rest","kind":"rest","start_date":"2026-12-17","timezone":"UTC","start":"09:40","end":"10:00"}));
    task(&mut c, "short", 30, "high");
    task(&mut c, "long", 40, "normal");
    let cfg =
        json!({"date":"2026-12-17","start":"09:00","end":"10:30","mode":"standard","reserve":0});
    let (base, better) = compare(&mut c, "proposal", cfg, "fragmented");
    assert_eq!(base["total"], 30);
    assert_eq!(better["total"], 70);
    assert_eq!(better["blocks"][0]["title"], "long");
    assert!(better["expansions"].as_i64().unwrap() <= 24 * 24 * 16);
}
#[test]
fn academic_week() {
    let mut c = Case::default();
    let a = task(&mut c, "read", 30, "low");
    let b=c.save("tasks",json!({"title":"paper","estimated_minutes":30,"status":"todo","fixed":1,"due_date":"2026-12-18"}));
    c.save(
        "task_dependencies",
        json!({"prerequisite_task_id":a,"dependent_task_id":b,"hard":1}),
    );
    for i in 0..7 {
        task(&mut c, &format!("project {i}"), 30, "normal");
    }
    let cfg =
        json!({"date":"2026-12-17","start":"09:00","end":"09:30","mode":"standard","reserve":0});
    let (_, better) = compare(&mut c, "preview_week", cfg.clone(), "academic");
    assert_eq!(better["days"][0]["plan"]["blocks"][0]["id"], a);
    assert_eq!(better["days"][1]["plan"]["blocks"][0]["id"], b);
    assert_eq!(better["days"][1]["plan"]["conditional"][0][1], a);
    let p = c.go("preview_week", json!({"input":cfg}));
    c.go("accept_week", json!({"input":cfg,"proposal":p}));
    assert!(
        c.tryit("start", json!({"task_id":b,"mode":"quick"}))
            .is_err()
    );
    assert!(c.tryit("complete", json!({"id":b,"confirm":true})).is_err());
    c.go("complete", json!({"id":a,"confirm":true}));
    c.go("complete", json!({"id":b,"confirm":true}));
}
#[test]
fn split_preserves_dependencies() {
    let mut c = Case::default();
    let a = task(&mut c, "first", 20, "low");
    let b = task(&mut c, "middle", 50, "normal");
    let d = task(&mut c, "last", 10, "high");
    for (x, y) in [(&a, &b), (&b, &d)] {
        c.save(
            "task_dependencies",
            json!({"prerequisite_task_id":x,"dependent_task_id":y,"hard":1}),
        );
    }
    let child = c.go("split", json!({"id":b,"title":"second","minutes":30}));
    assert!(
        c.tryit("complete", json!({"id":child,"confirm":true}))
            .is_err()
    );
    c.go("complete", json!({"id":a,"confirm":true}));
    c.go("complete", json!({"id":b,"confirm":true}));
    assert!(c.tryit("complete", json!({"id":d,"confirm":true})).is_err());
    assert_eq!(
        c.go("record", json!({"table":"tasks","id":b}))["estimated_minutes"],
        20
    );
}
