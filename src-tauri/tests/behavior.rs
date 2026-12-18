mod common;
use serde_json::json;
#[test]
fn focus_unique_pause_and_capture() {
    let mut a = common::Case::default();
    let id = a.go("start", json!({"mode":"free"}));
    assert!(a.tryit("start", json!({"mode":"free"})).is_err());
    a.now += 10000;
    a.save("ideas", json!({"title":"new idea","status":"inbox"}));
    assert!(a.app.is_active().unwrap());
    a.go("pause", json!({"id":id}));
    a.now += 60000;
    a.go("resume", json!({"id":id}));
    a.now += 12000;
    let token = uuid::Uuid::new_v4();
    let rev = a.rev();
    for _ in 0..2 {
        a.app
            .at(
                axiom::Request {
                    op: "finish".into(),
                    request_id: token,
                    expected_revision: Some(rev),
                    payload: json!({"id":id}),
                },
                a.now,
            )
            .unwrap();
    }
    assert_eq!(a.list("study_sessions")[0]["duration_seconds"], 22);
    let report = a.go("report", json!({}));
    assert_eq!(report["distribution"]["seconds"], 22);
    assert_eq!(a.list("mastery_evidence"), json!([]));
}
#[test]
fn interrupted() {
    for (restart, delta) in [(true, 5000), (false, 200000), (false, -10000)] {
        let mut a = common::Case::default();
        let id = a.go("start", json!({"mode":"free"}));
        a.now += 30000;
        a.go("heartbeat", json!({"id":id}));
        if restart {
            a.restart()
        }
        a.now += delta;
        a.go("heartbeat", json!({"id":id}));
        let r = a.list("focus_sessions")[0].clone();
        assert_eq!(r["confirmed_seconds"], 30);
        assert_eq!(r["state"], "paused");
        assert!(a.tryit("resume", json!({"id":id})).is_err());
        a.go("correct", json!({"id":id,"seconds":18}));
        a.go("discard", json!({"id":id}));
        assert!(a.list("study_sessions").as_array().unwrap().is_empty());
    }
}
#[test]
fn drift() {
    use axiom::engines::metrics::drift;
    assert!((drift(&[5500, 2000, 1500, 1000], &[40, 35, 15, 10]).unwrap() - 0.15).abs() < 1e-8);
    assert_eq!(drift(&[10000, 0], &[0, 100]), Some(1.));
    assert!(drift(&[10000], &[0]).is_none());
}
#[test]
fn silence_digest() {
    let mut a = common::Case {
        now: 1797462000000,
        ..Default::default()
    };
    let start = a.now / 86400000 * 86400000;
    a.now = start + 23 * 3600000;
    assert_eq!(a.go("reconcile", json!({}))["digest"], json!([]));
    a.now = start + 34 * 3600000;
    let r = a.go("reconcile", json!({}));
    assert!(!r["digest"].as_array().unwrap().is_empty());
    assert_eq!(a.go("reconcile", json!({}))["digest"], json!([]));
}
#[test]
fn recovery() {
    let mut a = common::Case {
        now: chrono::DateTime::parse_from_rfc3339("2026-11-05T08:00:00Z")
            .unwrap()
            .timestamp_millis(),
        ..Default::default()
    };
    a.save(
        "tasks",
        json!({"title":"A","status":"todo","estimated_minutes":5}),
    );
    for d in 5..=7 {
        let cfg =
            json!({"date":format!("2026-11-0{d}"),"start":"09:00","end":"10:30","mode":"standard"});
        let p = a.go("proposal", cfg.clone());
        a.go("accept", json!({"input":cfg,"proposal":p}));
    }
    a.now += 86400000 * 3;
    assert_eq!(a.go("report", json!({}))["recover"], true);
    a.save(
        "interruptions",
        json!({"start_date":"2026-11-05","end_date":"2026-11-07","status":"pause"}),
    );
    assert_eq!(a.go("report", json!({}))["recover"], false);
    let cfg = json!({"date":"2026-11-08","start":"09:00","end":"10:30","mode":"minimum"});
    let before = a.list("tasks");
    let rev = a.rev();
    let changes = json!([{"id":before[0]["id"],"action":"defer","date":"2026-11-09"}]);
    let p = a.go("preview_recovery", json!({"input":cfg, "changes":changes}));
    assert_eq!(a.list("tasks"), before);
    assert_eq!(a.rev(), rev);
    assert!(
        a.tryit(
            "recover",
            json!({"input":cfg,"changes":changes,"proposal":{}})
        )
        .is_err()
    );
    assert_eq!(a.list("tasks"), before);
    a.go(
        "recover",
        json!({"input":cfg,"changes":changes,"proposal":p}),
    );
    assert_eq!(a.list("tasks")[0]["snoozed_until"], "2026-11-09");
    assert_eq!(a.list("daily_plans").as_array().unwrap().len(), 4);
    a.go("record_review", json!({"kind":"weekly"}));
    assert_eq!(a.list("periodic_reviews")[0]["status"], "confirmed");
}

#[test]
fn complete_weeks_require_evidence() {
    let mut a = common::Case {
        now: chrono::DateTime::parse_from_rfc3339("2026-12-16T16:00:00Z")
            .unwrap()
            .timestamp_millis(),
        ..Default::default()
    };
    let mut doc: serde_json::Value =
        serde_json::from_str(include_str!("../../schemas/plan-template.json")).unwrap();
    doc["plan"]["start_date"] = json!("2026-01-01");
    doc["plan"]["end_date"] = json!("2026-12-31");
    doc["goals"] = json!([{"key":"g","title":"A","area_key":"math","metrics":[{"key":"m","title":"sets","type":"count","baseline":0,"target":5}]}]);
    a.go("draft", json!({"doc":doc}));
    a.go("publish", json!({}));
    assert_eq!(a.go("report", json!({}))["comparison"]["recommend"], false);
    for day in [2, 3, 4, 9, 10, 11] {
        a.save("study_sessions",json!({"local_date":format!("2026-12-{day:02}"),"title":"Other","start":"08:00","duration_seconds":2400}));
    }
    let report = a.go("report", json!({}));
    assert_eq!(report["comparison"]["windows"][1]["days"], 3);
    assert_eq!(report["comparison"]["recommend"], true);
    let period = report["comparison"]["period"].clone();
    a.go("dismiss_drift", json!({"period":period}));
    a.restart();
    let muted = a.go("report", json!({}));
    assert_eq!(muted["comparison"]["recommend"], false);
    assert_eq!(muted["comparison"]["dismissed"], true);
    a.now += 86400000;
    let later = a.go("report", json!({}));
    assert_ne!(later["comparison"]["period"], period);
    assert_eq!(later["comparison"]["dismissed"], false);
    assert!(a.tryit("dismiss_drift", json!({"period":period})).is_err());
    a.now -= 86400000;
    a.go("dismiss_drift", json!({"period":period,"restore":true}));
    assert_eq!(a.go("report", json!({}))["comparison"]["recommend"], true);
    let area = a.list("life_areas")[0]["id"].clone();
    let filtered = a.go("report", json!({"area":area}));
    assert!(filtered["comparison"].is_null());
    assert!(filtered["distribution"]["drift"].is_null());
    a.save(
        "interruptions",
        json!({"start_date":"2026-12-09","end_date":"2026-12-10","status":"exception"}),
    );
    assert_eq!(a.go("report", json!({}))["comparison"]["recommend"], false);
}
