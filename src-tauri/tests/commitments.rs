mod common;
use common::Case;
use serde_json::{Value, json};

fn slot() -> Value {
    json!({"date":"2026-12-17","start":"09:00","end":"10:00","mode":"standard","reserve":0})
}

#[test]
fn retained_deadline_cannot_unlock_a_dependent_day() {
    let mut c = Case::default();
    let a=c.save("tasks",json!({"title":"experiment","estimated_minutes":30,"fixed":1,"status":"todo","due_date":"2026-12-17","due_time":"10:00"}));
    let b=c.save("tasks",json!({"title":"paper","estimated_minutes":30,"fixed":1,"status":"todo","due_date":"2026-12-18"}));
    c.save(
        "task_dependencies",
        json!({"prerequisite_task_id":a,"dependent_task_id":b,"hard":1}),
    );
    let input = slot();
    let proposal = c.go("proposal", input.clone());
    assert_eq!(proposal["blocks"][0]["id"], a);
    c.go("accept", json!({"input":input,"proposal":proposal}));
    let old = c.go("preview_week", json!({"input":input}));
    assert_eq!(old["days"][1]["plan"]["blocks"][0]["id"], b);
    c.go(
        "save",
        json!({"table":"tasks","id":a,"data":{"due_time":"08:30"}}),
    );
    c.restart();
    let rev = c.rev();
    let revised = c.go("preview_week", json!({"input":input}));
    assert_eq!(revised["days"][0]["fits_windows"], false);
    assert_eq!(
        revised["days"][0]["retained_conflicts"][0]["reason"],
        "deadline"
    );
    assert_eq!(revised["days"][0]["retained_conflicts"][0]["id"], a);
    assert_eq!(revised["total"], 0);
    assert!(
        c.tryit("accept_week", json!({"input":input,"proposal":old}))
            .is_err()
    );
    assert_eq!(rev, c.rev());
    assert_eq!(c.list("daily_plans").as_array().unwrap().len(), 1);
}

#[test]
fn manual_pin_revalidated_after_new_prerequisite_and_longer_estimate() {
    let mut c = Case::default();
    let id = c.save(
        "tasks",
        json!({"title":"proof","status":"todo","estimated_minutes":15}),
    );
    let mut manual = slot();
    manual["manual_task"] = id.clone();
    manual["manual_start"] = json!("09:45");
    let proposal = c.go("proposal", manual.clone());
    c.go("accept", json!({"input":manual,"proposal":proposal}));
    let check = |c: &mut Case| c.go("preview_week", json!({"input":slot()}))["days"][0].clone();
    assert_eq!(check(&mut c)["fits_windows"], true);
    c.go(
        "save",
        json!({"table":"tasks","id":id,"data":{"estimated_minutes":20}}),
    );
    assert_eq!(
        check(&mut c)["retained_conflicts"][0]["reason"],
        "estimate_changed"
    );
    c.go(
        "save",
        json!({"table":"tasks","id":id,"data":{"estimated_minutes":15}}),
    );
    let node = c.save("knowledge_nodes", json!({"title":"required lemma"}));
    c.save(
        "task_knowledge_links",
        json!({"task_id":id,"node_id":node,"hard":1,"required_level":3}),
    );
    assert_eq!(
        check(&mut c)["retained_conflicts"][0]["reason"],
        "prerequisite"
    );
    c.save("calendar_events",json!({"title":"rest","kind":"rest","start_date":"2026-12-17","timezone":"UTC","start":"09:30","end":"10:00"}));
    assert!(c.tryit("proposal", manual).is_err());
}

#[test]
fn week_chain_saturates_seven_days_without_claiming_completion() {
    let mut c = Case::default();
    let tasks: Vec<_> = (0..9)
        .map(|i| {
            c.save(
                "tasks",
                json!({"title":format!("step {i}"),"estimated_minutes":60,"status":"todo"}),
            )
        })
        .collect();
    for pair in tasks.windows(2) {
        c.save(
            "task_dependencies",
            json!({"prerequisite_task_id":pair[0],"dependent_task_id":pair[1],"hard":1}),
        );
    }
    let input = slot();
    let p = c.go("preview_week", json!({"input":input}));
    assert_eq!(p["total"], 7 * 60);
    for (i, day) in p["days"].as_array().unwrap().iter().enumerate() {
        assert_eq!(day["plan"]["blocks"][0]["id"], tasks[i]);
        if i > 0 {
            assert_eq!(
                day["plan"]["conditional"][0],
                json!([tasks[i], tasks[i - 1]])
            );
        }
    }
    c.go("accept_week", json!({"input":input,"proposal":p}));
    assert!(
        c.tryit("complete", json!({"id":tasks[6],"confirm":true}))
            .is_err()
    );
    assert_eq!(c.list("daily_plans").as_array().unwrap().len(), 7);
}

#[test]
fn retained_card_and_pin_follow_current_availability_and_zone() {
    let mut c = Case::default();
    c.go("settings", json!({"locale":"en","timezone":"UTC"}));
    let card = c.save("review_items", json!({"front":"A","due_date":"2026-12-16"}));
    let task = c.save(
        "tasks",
        json!({"title":"A","estimated_minutes":10,"status":"todo"}),
    );
    let mut input = slot();
    input["manual_task"] = task.clone();
    input["manual_start"] = json!("09:30");
    let proposal = c.go("proposal", input.clone());
    assert_eq!(proposal["blocks"].as_array().unwrap().len(), 2);
    c.go("accept", json!({"input":input,"proposal":proposal}));
    let preview = |c: &mut Case| c.go("preview_week", json!({"input":slot()}))["days"][0].clone();
    assert_eq!(preview(&mut c)["fits_windows"], true);
    c.go(
        "save",
        json!({"table":"review_items","id":card,"data":{"active":0}}),
    );
    let conflict = preview(&mut c);
    assert_eq!(conflict["retained_conflicts"][0]["id"], card);
    assert_eq!(conflict["retained_conflicts"][0]["reason"], "unavailable");
    c.go("settings", json!({"locale":"en","timezone":"Asia/Tehran"}));
    c.restart();
    let before = c.rev();
    assert!(
        preview(&mut c)["retained_conflicts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["id"] == task && r["reason"] == "window_changed")
    );
    let mut changed = slot();
    changed["redistribute"] = json!(true);
    let replacement = c.go("preview_week", json!({"input":changed}));
    assert_eq!(replacement["total"], 10);
    assert_eq!(c.rev(), before);
    c.go(
        "accept_week",
        json!({"input":changed,"proposal":replacement}),
    );
    assert_eq!(c.list("daily_plans").as_array().unwrap().len(), 8);
    assert_eq!(c.go("health", json!({}))["integrity"], "ok");
}
