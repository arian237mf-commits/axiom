mod common;
use common::Case;
use serde_json::json;
use std::time::Instant;
#[test]
fn specified_volume() {
    let mut c = Case::default();
    let db = c.db();
    db.execute_batch("
 BEGIN;
 CREATE TEMP TABLE seq(i INTEGER PRIMARY KEY);
 WITH RECURSIVE s(x) AS (SELECT 1 UNION ALL SELECT x+1 FROM s WHERE x<50000) INSERT INTO seq SELECT x FROM s;
 INSERT INTO tasks(id,title,created_at_ms,updated_at_ms,status,estimated_minutes) SELECT 't'||i,'تمرین '||i,i,i,'todo',15 FROM seq WHERE i<=10000;
 INSERT INTO knowledge_nodes(id,title,created_at_ms,updated_at_ms) SELECT 'n'||i,'مفهوم '||i,i,i FROM seq WHERE i<=5000;
 INSERT INTO knowledge_edges(id,from_node_id,to_node_id,edge_type,created_at_ms,updated_at_ms) SELECT 'e'||i,'n'||((i-1)%5000+1),'n'||((i+(i-1)/5000)%5000+1),'related',i,i FROM seq WHERE i<=15000;
 INSERT INTO study_sessions(id,title,created_at_ms,updated_at_ms,local_date,start,duration_seconds,start_at_ms,end_at_ms,node_id) SELECT 's'||i,'session',i,i,date('2026-12-16',printf('-%d days',(i-1)/16)),'09:00',600,i*600000,(i+1)*600000,'n'||((i-1)%5000+1) FROM seq WHERE i<=20000;
 INSERT INTO projects(id,title,status,project_type,created_at_ms,updated_at_ms) SELECT 'p'||i,'project '||i,'archived','research',i,i FROM seq WHERE i<=1000;
 INSERT INTO experiments(id,title,project_id,created_at_ms,updated_at_ms) SELECT 'trial'||i,'test '||i,'p'||((i-1)%1000+1),i,i FROM seq WHERE i<=10000;
 INSERT INTO experiment_results(id,experiment_id,metric_name,unit,value,outcome,observed_date,created_at_ms,updated_at_ms) SELECT 'out'||i,'trial'||i,'size','m',i,'inconclusive',date('2026-12-16',printf('-%d days',(i-1)%365)),i,i FROM seq WHERE i<=10000;
 INSERT INTO review_items(id,front,stage,active,created_at_ms,updated_at_ms,due_date) SELECT 'r'||i,'question',0,1,i,i,'2026-12-01' FROM seq WHERE i<=50000;
 INSERT INTO review_logs(id,review_item_id,outcome,local_date,request_id,created_at_ms,updated_at_ms) SELECT 'l'||i,'r'||i,'good','2026-12-01','q'||i,i,i FROM seq;
 COMMIT;").unwrap();
    drop(db);
    let start = Instant::now();
    c.restart();
    let open = start.elapsed();
    let mut times = vec![];
    for _ in 0..40 {
        let now = Instant::now();
        let d = c.go(
            "state",
            json!({"route":"dashboard","tables":[],"options":["life_areas"]}),
        );
        times.push(now.elapsed().as_micros());
        assert_eq!(d["dashboard"]["due"], 50000);
    }
    times.sort();
    let t = Instant::now();
    let graph=c.go("state",json!({"route":"knowledge","tables":["knowledge_nodes","knowledge_edges","assessments","mastery_evidence"],"options":["knowledge_nodes"]}));
    let q = t.elapsed();
    assert_eq!(graph["atlas"]["nodes"].as_array().unwrap().len(), 500);
    let s = Instant::now();
    let hits = c.go("search", json!({"q":"تمرین ۱۲"}));
    assert!(!hits.as_array().unwrap().is_empty());
    println!(
        "Rust debug fixture · reopen {open:?} · dashboard n=40 p50={}us p95={}us · knowledge DTO {q:?} · search {:?}",
        times[19],
        times[37],
        s.elapsed()
    );
    let timer = Instant::now();
    let report = c.go("report", json!({"from":"2025-12-17","to":"2026-12-16"}));
    assert_eq!(report["research"].as_array().unwrap().len(), 1000);
    assert_eq!(report["series"].as_array().unwrap().len(), 365);
    let annual = timer.elapsed();
    let timer = Instant::now();
    let day = c.go(
        "proposal",
        json!({"date":"2026-12-17","mode":"standard","start":"08:00","end":"10:00","reserve":12}),
    );
    assert!(day["total"].as_i64().is_some_and(|v| v > 0 && v <= 108));
    let scheduling = timer.elapsed();
    let timer = Instant::now();
    let copy = c.app.backup("manual").unwrap();
    let backup = timer.elapsed();
    let timer = Instant::now();
    c.app
        .replace(copy["name"].as_str(), "RESTORE", c.rev())
        .unwrap();
    let restore = timer.elapsed();
    let timer = Instant::now();
    assert_eq!(c.go("health", json!({}))["integrity"], "ok");
    let health = timer.elapsed();
    let db = c.db();
    for (table, count) in [
        ("tasks", 10000),
        ("review_logs", 50000),
        ("study_sessions", 20000),
        ("experiment_results", 10000),
    ] {
        let actual: i64 = db
            .query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap();
        assert_eq!(actual, count);
    }
    println!(
        "annual report {annual:?} · proposal {scheduling:?} · verified backup {backup:?} · restore with safety copy {restore:?} · integrity {health:?}"
    );
}
