mod common;
use common::Case;
use serde_json::json;

#[test]
fn independent_reservations_and_release() {
    let mut c = Case::default();
    let t = c.save(
        "tasks",
        json!({"title":"work","status":"todo","estimated_minutes":15}),
    );
    let r = c.save(
        "review_items",
        json!({"front":"term","due_date":"2026-12-16"}),
    );
    let mut cfg =
        json!({"date":"2026-12-24","start":"09:00","end":"10:00","reserve":0,"mode":"standard"});
    let p = c.go("proposal", cfg.clone());
    assert_eq!(p["blocks"].as_array().unwrap().len(), 2);
    c.go("accept", json!({"input":cfg,"proposal":p}));
    c.restart();
    let mut now = cfg.clone();
    now["date"] = json!("2026-12-16");
    assert_eq!(c.go("proposal", now.clone())["total"], 0);
    assert_eq!(c.go("preview_week", json!({"input":now}))["total"], 0);
    now["redistribute"] = json!(true);
    assert_eq!(c.go("preview_week", json!({"input":now}))["total"], 0);
    cfg["mode"] = json!("rest");
    let p = c.go("proposal", cfg.clone());
    c.go("accept", json!({"input":cfg,"proposal":p}));
    let changed = c.go("proposal", now);
    for id in [t, r] {
        assert!(
            changed["blocks"]
                .as_array()
                .unwrap()
                .iter()
                .any(|b| b["id"] == id)
        );
    }
}

#[test]
fn prerequisites_through_satisfied_intermediate() {
    let mut c = Case::default();
    let nodes = ["root", "bridge", "later", "target"]
        .map(|s| c.save("knowledge_nodes", json!({"title":s})));
    for pair in nodes.windows(2) {
        c.save("knowledge_edges",json!({"from_node_id":pair[0],"to_node_id":pair[1],"edge_type":"prerequisite","required_level":3}));
    }
    for i in [1, 0] {
        let id=c.save("assessments",json!({"node_id":nodes[i],"title":"test","type":"exam","assessed_date":"2026-12-16","rubric":"proof","source":"paper","result":"pass"}));
        c.save("mastery_evidence",json!({"node_id":nodes[i],"assessment_id":id,"effective_date":"2026-12-16","claimed_level":3,"verified":1,"evidence_kind":"assessment","notes":"proof"}));
        let path = c.go("path_for", json!({"id":nodes[3]}));
        assert_eq!(path["next"].as_array().unwrap().len(), 1);
        assert_eq!(path["next"][0]["id"], nodes[if i == 1 { 0 } else { 2 }]);
        for (j, r) in path["ordered"].as_array().unwrap().iter().enumerate() {
            assert_eq!(r["id"], nodes[j]);
        }
    }
}

#[test]
fn planned_continuation_never_duplicates_time_or_outlives_release() {
    let mut c = Case::default();
    c.save(
        "tasks",
        json!({"title":"work","status":"todo","estimated_minutes":15}),
    );
    let mut cfg =
        json!({"date":"2026-12-17","start":"09:00","end":"10:00","reserve":0,"mode":"standard"});
    for i in 17..=19 {
        cfg["date"] = json!(format!("2026-12-{i}"));
        let p = c.go("proposal", cfg.clone());
        if i > 17 {
            assert_eq!(p["total"], 0);
            assert_eq!(p["committed_minutes"], 0);
            assert_eq!(p["continuing_from"], "2026-12-17");
        }
        c.go("accept", json!({"input":cfg,"proposal":p}));
    }
    cfg["date"] = json!("2026-12-17");
    cfg["mode"] = json!("rest");
    let p = c.go("proposal", cfg.clone());
    c.go("accept", json!({"input":cfg,"proposal":p}));
    c.now += 5 * 86400000;
    let report = c.go("report", json!({}));
    assert_eq!(report["restart"]["missed"], 0);
    assert_eq!(report["recover"], false);
}

#[test]
fn deferred_task_is_not_an_unscheduled_deadline_alert() {
    let mut c = Case::default();
    c.now = c.now.div_euclid(86400000) * 86400000 + 10 * 3600000;
    c.save("tasks",json!({"title":"later","status":"todo","due_date":"2026-12-16","snoozed_until":"2026-12-17"}));
    let digest = c.go("reconcile", json!({}));
    assert!(
        !digest["digest"]
            .as_array()
            .unwrap()
            .contains(&json!("task"))
    );
    c.save(
        "tasks",
        json!({"title":"due","status":"todo","due_date":"2026-12-16"}),
    );
    let digest = c.go("reconcile", json!({}));
    assert!(
        digest["digest"]
            .as_array()
            .unwrap()
            .contains(&json!("task"))
    );
}
