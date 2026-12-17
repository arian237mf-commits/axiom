mod common;
use axiom::engines::schedule::{Candidate, free, optimize};
use chrono::NaiveDate;
use common::Case;
use serde_json::{Value, json};
use std::collections::HashSet;
#[test]
fn planner_invariants_over_generated_inputs() {
    let day = NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
    let mut rng = 1254559u64;
    let mut draw = |max: u64| {
        rng = rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((rng >> 32) % max) as i64
    };
    for n in 0..320 {
        let slots = free(
            vec![(0, 120), (140, 275)],
            vec![(10 + draw(50), 78), (190, 190 + draw(50))],
        );
        let cap = draw(250);
        let input: Vec<_> = (0..if n == 319 { 513 } else { 1 + draw(30) })
            .map(|i| Candidate {
                id: i.to_string(),
                title: format!("job {i}"),
                due: (draw(2) == 0).then_some(day),
                cutoff: (draw(3) == 1).then_some(10 + draw(230)),
                fixed: draw(4) == 0,
                review: draw(6) == 0,
                minutes: (draw(7) != 0).then_some(1 + draw(60)),
                created: draw(200),
                factors: [0.5, draw(100) as f64 / 100., 0., 1., 0.2],
                blocked: (draw(6) == 0).then_some("blocked".into()),
            })
            .collect();
        let run = || {
            optimize(
                day,
                slots.clone(),
                cap,
                [0.3, 0.25, 0.2, 0.15, 0.1],
                input.clone(),
            )
        };
        let p = run();
        assert_eq!(json!(p), json!(run()));
        assert!(p.total <= cap && p.expansions <= 24 * 24 * 16);
        assert_eq!(
            p.total,
            p.blocks.iter().map(|x| x.end - x.start).sum::<i64>()
        );
        assert_eq!(p.blocks.len() + p.unscheduled.len(), input.len());
        let mut ids = HashSet::new();
        for block in &p.blocks {
            assert!(ids.insert(block.id.as_str()));
            let task = &input[block.id.parse::<usize>().unwrap()];
            assert!(task.blocked.is_none() && block.end <= task.cutoff.unwrap_or(i64::MAX));
            assert!(
                block.start < block.end
                    && slots
                        .iter()
                        .any(|(a, b)| *a <= block.start && block.end <= *b)
            );
        }
        for pair in p.blocks.windows(2) {
            assert!(pair[0].end <= pair[1].start);
        }
        if n == 319 {
            assert_eq!(p.strategy, "bounded-fallback");
        }
    }
}
#[test]
fn atlas_types_edit_import_and_override() {
    let mut c = Case::default();
    let a=c.save("knowledge_nodes",json!({"title":"source","description_md":"body","mastery_rubric":"proof","exercises":"work","why":"reason"}));
    let b = c.save("knowledge_nodes", json!({"title":"target"}));
    for kind in [
        "related",
        "part_of",
        "prerequisite",
        "application",
        "generalizes",
    ] {
        let data = json!({"from_node_id":a,"to_node_id":b,"edge_type":kind});
        let edge = c.save("knowledge_edges", data.clone());
        assert!(
            c.tryit("save", json!({"table":"knowledge_edges","data":data}))
                .is_err()
        );
        assert!(c.tryit("save",json!({"table":"knowledge_edges","data":{"from_node_id":a,"to_node_id":a,"edge_type":kind}})).is_err());
        c.go(
            "save",
            json!({"table":"knowledge_edges","id":edge,"data":{"required_level":2}}),
        );
    }
    let t = c.save(
        "tasks",
        json!({"title":"practice","status":"todo","estimated_minutes":15}),
    );
    let link = c.save(
        "task_knowledge_links",
        json!({"task_id":t,"node_id":b,"hard":1}),
    );
    assert!(
        c.tryit("start", json!({"task_id":t,"mode":"quick"}))
            .is_err()
    );
    c.go("save",json!({"table":"task_knowledge_links","id":link,"data":{"override_reason":"diagnostic session"}}));
    let sid = c.go("start", json!({"task_id":t,"mode":"quick"}));
    c.go("discard", json!({"id":sid}));
    let graph = c.go("graph_export", json!({}));
    assert_eq!(graph["edges"].as_array().unwrap().len(), 5);
    let mut entries = vec![
        json!({"table":"knowledge_nodes","key":"$a","data":{"title":"first"}}),
        json!({"table":"knowledge_nodes","key":"$b","data":{"title":"second"}}),
    ];
    for x in graph["edges"].as_array().unwrap() {
        entries.push(json!({"table":"knowledge_edges","data":{"from_node_id":"$a","to_node_id":"$b","edge_type":x["edge_type"],"required_level":x["required_level"]}}));
    }
    let mut other = Case::default();
    other.go("bulk", json!({"entries":entries}));
    assert_eq!(other.list("knowledge_edges").as_array().unwrap().len(), 5);
    for id in [&a, &b] {
        c.go("trash", json!({"table":"knowledge_nodes","id":id}));
        c.go("restore", json!({"table":"knowledge_nodes","id":id}));
    }
    assert_eq!(graph, c.go("graph_export", json!({})));
}
#[test]
fn task_transitions_and_relative_dates() {
    let mut c = Case::default();
    let t = c.save(
        "tasks",
        json!({"title":"study","status":"inbox","due_date":"2026-12-16","estimated_minutes":5}),
    );
    let cfg = json!({"date":"2026-12-16","start":"09:00","end":"10:00","mode":"standard"});
    let update = |c: &mut Case, d: Value| c.go("save", json!({"table":"tasks","id":t,"data":d}));
    for (status, minutes) in [
        ("inbox", 0),
        ("todo", 5),
        ("blocked", 0),
        ("in_progress", 5),
        ("cancelled", 0),
        ("todo", 5),
    ] {
        update(&mut c, json!({"status":status}));
        assert_eq!(c.go("proposal", cfg.clone())["total"], minutes);
    }
    assert!(
        c.tryit(
            "save",
            json!({"table":"tasks","id":t,"data":{"status":"done"}})
        )
        .is_err()
    );
    assert!(c.tryit("complete", json!({"id":t})).is_err());
    update(&mut c, json!({"snoozed_until":"2026-12-17"}));
    assert_eq!(c.go("proposal", cfg)["total"], 0);
    assert_eq!(
        c.go("state", json!({"route":"recovery"}))["overdue"],
        json!([])
    );
    c.now += 86400000;
    assert_eq!(
        c.go("state", json!({"route":"recovery"}))["overdue"][0]["id"],
        t
    );
    c.go("complete", json!({"id":t,"confirm":true}));
    c.restart();
    assert_eq!(c.list("tasks")[0]["completed_at_ms"], c.now);
    update(&mut c, json!({"status":"todo"}));
    assert!(c.list("tasks")[0]["completed_at_ms"].is_null());
}
#[test]
fn recovery_edit_authorization_and_replay() {
    let mut c = Case::default();
    let t = c.save(
        "tasks",
        json!({"title":"flexible","status":"todo","estimated_minutes":55,"due_date":"2026-12-01"}),
    );
    let p = json!({"changes":[{"id":t,"action":"split","minutes":45,"title":"remaining"}],"input":{"mode":"minimum","date":"2026-12-16","start":"09:00","end":"10:00","reserve":0}});
    let preview = c.go("preview_recovery", p.clone());
    assert_eq!(preview["total"], 10);
    assert_eq!(c.list("tasks").as_array().unwrap().len(), 1);
    let mut altered = p.clone();
    altered["proposal"] = preview.clone();
    altered["changes"][0]["title"] = json!("other");
    assert_eq!(c.tryit("recover", altered).unwrap_err().code, "STALE");
    let mut accept = p;
    accept["proposal"] = preview;
    c.go("recover", accept.clone());
    assert!(c.tryit("recover", accept).is_err());
    c.restart();
    let tasks = c.list("tasks");
    assert_eq!(tasks.as_array().unwrap().len(), 2);
    assert_eq!(
        tasks
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["estimated_minutes"].as_i64().unwrap())
            .sum::<i64>(),
        55
    );
    assert_eq!(c.list("recovery_runs").as_array().unwrap().len(), 1);
}

#[test]
fn optional_work_and_retained_conflicts() {
    let mut c = Case::default();
    let essential=c.save("tasks",json!({"title":"work","status":"todo","estimated_minutes":30,"priority":"low","due_date":"2026-12-16"}));
    let stretch = c.save(
        "tasks",
        json!({"title":"optional","status":"todo","estimated_minutes":20,"priority":"high"}),
    );
    let mut input = json!({"date":"2026-12-16","mode":"standard","start":"09:00","end":"10:00","reserve":0,"stretch_task":stretch,"cap":40});
    let first = c.go("proposal", input.clone());
    assert!(first["stretch"].is_null());
    assert_eq!(first["total"], 30);
    assert_eq!(first["blocks"][0]["id"], essential);
    input["cap"] = json!(50);
    let p = c.go("proposal", input.clone());
    assert_eq!(p["stretch"], stretch);
    assert_eq!(p["total"], 50);
    assert_eq!(p["committed_minutes"], 30);
    c.go("accept", json!({"input":input,"proposal":p}));
    assert_eq!(
        c.go("report", json!({"from":"2026-12-16"}))["series"][0]["base"],
        30
    );
    input["stretch_task"] = Value::Null;
    input["cap"] = json!(20);
    let week = c.go("preview_week", json!({"input":input}));
    assert_eq!(week["days"][0]["status"], "retained");
    assert_eq!(week["days"][0]["fits_windows"], false);
    assert_eq!(c.list("daily_plans").as_array().unwrap().len(), 1);
}
