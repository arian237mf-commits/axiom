mod common;
use common::Case;
use serde_json::json;
#[test]
fn knowledge_and_dags() {
    let mut a = Case::default();
    let x = a.save("knowledge_nodes", json!({"title":"الف"}));
    let y = a.save("knowledge_nodes", json!({"title":"ب"}));
    let atlas = |a: &mut Case| a.go("state", json!({"route":"knowledge"}))["atlas"].clone();
    assert!(atlas(&mut a)["nodes"][0]["level"].is_null());
    for edge in ["related", "prerequisite", "part_of"] {
        a.save(
            "knowledge_edges",
            json!({"from_node_id":x,"to_node_id":y,"edge_type":edge}),
        );
        assert_eq!(a.tryit("save",json!({"table":"knowledge_edges","data":{"from_node_id":y,"to_node_id":x,"edge_type":edge}})).is_ok(),edge=="related");
    }
    a.save(
        "mastery_evidence",
        json!({"node_id":x,"claimed_level":5,"evidence_kind":"self","effective_date":"2026-09-01"}),
    );
    assert!(
        atlas(&mut a)["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|n| n["level"].is_null())
    );
    let test=a.save("assessments",json!({"node_id":x,"assessed_date":"2026-09-01","type":"exam","title":"Exam","rubric":"proof","source":"paper","result":"pass"}));
    a.save("mastery_evidence",json!({"node_id":x,"assessment_id":test,"claimed_level":3,"verified":1,"evidence_kind":"assessment","notes":"independent proof","effective_date":"2026-09-01"}));
    assert_eq!(atlas(&mut a)["courses"][" / "], json!([2, 0, 1, 1]));
}
#[test]
fn intervals_and_atomic_import() {
    let mut a = Case::default();
    let card = json!({"table":"flashcards","data":{"front":"عَرَبِيّ","back":"Arabic"}});
    assert!(a.tryit("bulk",json!({"entries":[card,{"table":"resources","data":{"title":"x","kind":"link","uri":"file:///bad"}}]})).is_err());
    assert_eq!(a.rev(), 0);
    a.go("bulk", json!({"entries":[card]}));
    let item = a.list("review_items")[0].clone();
    let key = uuid::Uuid::new_v4();
    let rev = a.rev();
    for _ in 0..2 {
        a.app
            .at(
                axiom::Request {
                    op: "grade".into(),
                    request_id: key,
                    expected_revision: Some(rev),
                    payload: json!({"id":item["id"],"outcome":"good"}),
                },
                a.now,
            )
            .unwrap();
    }
    assert_eq!(a.list("review_logs").as_array().unwrap().len(), 1);
    assert_eq!(a.list("review_items")[0]["stage"], 1);
    a.now += 86400000;
    a.go("grade", json!({"id":item["id"],"outcome":"again"}));
    assert_eq!(a.list("review_items")[0]["stage"], 0);
}
#[test]
fn manual_session() {
    let mut a = Case::default();
    let d =
        json!({"title":"read","local_date":"2026-12-01","start":"12:00","duration_seconds":300});
    a.save("study_sessions", d.clone());
    assert_eq!(
        a.tryit("save", json!({"table":"study_sessions","data":d}))
            .unwrap_err()
            .code,
        "OVERLAP"
    );
}

#[test]
fn opt_in_graph_mapping_excludes_local_identifiers_and_paths() {
    let mut c = Case::default();
    let area = c.save("life_areas", json!({"title":"Algebra"}));
    let source = c.save(
        "resources",
        json!({"title":"First textbook","kind":"book","notes_md":"private content"}),
    );
    let mut ids = vec![];
    for i in 1..=2 {
        ids.push(c.save(
            "knowledge_nodes",
            json!({"title":format!("Chapter {i}"),"area_id":area,"resource_id":source}),
        ));
    }
    let rev = c.rev();
    let ordinary = c.go("graph_export", json!({}));
    assert!(ordinary.get("bindings").is_none());
    assert!(!ordinary.to_string().contains("First textbook"));
    let graph = c.go("graph_export", json!({"include_references":true}));
    let bindings = graph["bindings"].as_array().unwrap();
    assert_eq!(bindings.len(), 2);
    assert_eq!(bindings[0]["title"], "Algebra");
    assert_eq!(bindings[1]["title"], "First textbook");
    for binding in bindings {
        for id in &ids {
            assert!(binding["nodes"].as_array().unwrap().contains(id));
        }
    }
    for hidden in [
        area.as_str().unwrap(),
        source.as_str().unwrap(),
        "private content",
    ] {
        assert!(!graph.to_string().contains(hidden));
    }
    assert_eq!(c.rev(), rev);
}
