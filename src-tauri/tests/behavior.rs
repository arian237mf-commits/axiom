mod common;
use serde_json::json;
#[test]fn focus_unique_pause_and_capture(){
let mut a=common::Case::default();let id=a.go("start",json!({"mode":"free"}));assert!(a.tryit("start",json!({"mode":"free"})).is_err());a.now+=10000;
a.save("ideas",json!({"title":"new idea","status":"inbox"}));assert!(a.app.is_active().unwrap());a.go("pause",json!({"id":id}));a.now+=60000;a.go("resume",json!({"id":id}));a.now+=12000;
let token=uuid::Uuid::new_v4();let rev=a.rev();for _ in 0..2{a.app.at(axiom::Request{op:"finish".into(),request_id:token,expected_revision:Some(rev),payload:json!({"id":id})},a.now).unwrap();}
assert_eq!(a.list("study_sessions")[0]["duration_seconds"],22);let report=a.go("report",json!({}));assert_eq!(report["distribution"]["seconds"],22);assert_eq!(a.list("mastery_evidence"),json!([]));}
#[test]fn interrupted(){for (restart,delta)in [(true,5000),(false,200000),(false,-10000)]{let mut a=common::Case::default();let id=a.go("start",json!({"mode":"free"}));a.now+=30000;a.go("heartbeat",json!({"id":id}));if restart{a.restart()}a.now+=delta;a.go("heartbeat",json!({"id":id}));let r=a.list("focus_sessions")[0].clone();assert_eq!(r["confirmed_seconds"],30);assert_eq!(r["state"],"paused");assert!(a.tryit("resume",json!({"id":id})).is_err());a.go("correct",json!({"id":id,"seconds":18}));a.go("discard",json!({"id":id}));assert!(a.list("study_sessions").as_array().unwrap().is_empty());}}
#[test]fn drift(){use axiom::engines::metrics::drift;assert!((drift(&[5500,2000,1500,1000],&[40,35,15,10]).unwrap()-0.15).abs()<1e-8);assert_eq!(drift(&[10000,0],&[0,100]),Some(1.));assert!(drift(&[10000],&[0]).is_none());}
#[test]fn silence_digest(){let mut a=common::Case::default();a.now=1797462000000;let start=a.now/86400000*86400000;a.now=start+23*3600000;
assert_eq!(a.go("reconcile",json!({}))["digest"],json!([]));a.now=start+34*3600000;
let r=a.go("reconcile",json!({}));assert!(!r["digest"].as_array().unwrap().is_empty());assert_eq!(a.go("reconcile",json!({}))["digest"],json!([]));}
#[test]fn recovery(){
 let mut a=common::Case::default();a.now=chrono::DateTime::parse_from_rfc3339("2026-11-05T08:00:00Z").unwrap().timestamp_millis();a.save("tasks",json!({"title":"A","status":"todo","estimated_minutes":5}));
 for d in 5..=7{let cfg=json!({"date":format!("2026-11-0{d}"),"start":"09:00","end":"10:30","mode":"standard"});let p=a.go("proposal",cfg.clone());a.go("accept",json!({"input":cfg,"proposal":p}));}
 a.now+=86400000*3;assert_eq!(a.go("report",json!({}))["recover"],true);
 a.save("interruptions",json!({"start_date":"2026-11-05","end_date":"2026-11-07","status":"pause"}));assert_eq!(a.go("report",json!({}))["recover"],false);
 let cfg=json!({"date":"2026-11-08","start":"09:00","end":"10:30","mode":"minimum"});let p=a.go("proposal",cfg.clone());a.go("recover",json!({"input":cfg,"proposal":p}));assert_eq!(a.list("daily_plans").as_array().unwrap().len(),4);
 a.go("record_review",json!({"kind":"weekly"}));assert_eq!(a.list("periodic_reviews")[0]["status"],"confirmed");}

