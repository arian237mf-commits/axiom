mod common;
use common::Case;
use serde_json::{Value as V, json};
use std::fs;

fn period() -> V {
    json!({"from":"2026-12-01","to":"2026-12-16"})
}
fn schedule(c: &mut Case) -> V {
    c.go(
        "proposal",
        json!({"date":"2026-12-16","start":"09:00","end":"11:00","reserve":0,"mode":"standard"}),
    )
}
fn update(c: &mut Case, t: &str, id: &V, d: V) {
    c.go(
        "save",
        json!({"table":t,"id":id,"data":d,"correction_reason":"Correct transcription"}),
    );
}
fn publish(c: &mut Case) {
    let mut doc: V =
        serde_json::from_str(include_str!("../../schemas/plan-template.json")).unwrap();
    doc["plan"] = json!({"title":"Synthetic","start_date":"2026-01-01","end_date":"2026-12-31","weekly_minutes":180,"status":"draft"});
    doc["goals"] = json!([{"key":"first","title":"Proof","area_key":"math"},{"key":"second","title":"Theory","area_key":"math"}]);
    c.go("draft", json!({"doc":doc}));
    c.go("publish", json!({}));
}
fn exam(node: &V) -> V {
    json!({"node_id":node,"title":"Mock exam","type":"external","result":"fail","raw_score":4,"max_score":20,"source":"External paper","rubric":"Proof steps","conditions":"closed","difficulty":"standard","scoring_system":"points","exam_scope":"Sets","assessed_date":"2026-12-10"})
}
fn remediation(c: &mut Case, id: &V) -> V {
    c.go(
        "corrective_review",
        json!({"id":id,"title":"Retry a proof","minutes":15}),
    )
}
fn skill(c: &mut Case) -> (V, V) {
    let language = c.save(
        "languages",
        json!({"code":"ar","title":"العربية","active":1}),
    );
    let skill = c.save(
        "language_skills",
        json!({"title":"Writing","language_id":language,"target":"Write a paragraph"}),
    );
    (language, skill)
}
#[test]
fn qa6_a_quick_session_accounting() {
    let mut c = Case::default();
    let node = c.save("knowledge_nodes", json!({"title":"Sets"}));
    let task = c.save(
        "tasks",
        json!({"title":"Proof","status":"todo","estimated_minutes":120}),
    );
    c.go(
        "change_tasks",
        json!({"action":"partial","ids":[task],"minutes":45}),
    );
    let f = c.go(
        "start",
        json!({"mode":"quick","task_id":task,"node_id":node}),
    );
    c.now += 30_000;
    c.go(
        "finish",
        json!({"id":f,"outcome":"Lemma","continuation":"paused"}),
    );
    c.restart();
    let session = c.list("study_sessions")[0].clone();
    assert_eq!(session["duration_seconds"], 30);
    assert_eq!(session["continuation"], "paused");
    let id = &session["id"];
    update(
        &mut c,
        "study_sessions",
        id,
        json!({"checklist":"prerequisite,concept,example,independent,summary","next_action":"Next lemma","outcome":"Proof recorded"}),
    );
    c.save("problem_records",json!({"title":"Exercise","session_id":id,"node_id":node,"independent":1,"status":"solved"}));
    assert!(
        c.tryit(
            "correct_duration",
            json!({"id":id,"seconds":31,"reason":"excess"})
        )
        .is_err()
    );
    c.go(
        "correct_duration",
        json!({"id":id,"seconds":20,"reason":"Exclude interruption"}),
    );
    let workload = c.go("workload", json!({"id":task}));
    assert_eq!(workload["original"], 120);
    assert_eq!(workload["remaining"], 75);
    assert_eq!(workload["actual"]["seconds"], 20);
    let history = c.go("history", json!({"table":"study_sessions","id":id}));
    assert_eq!(history[0]["reason"], "Exclude interruption");
    assert_eq!(history[1]["action"], "StudySessionCorrected");
    assert_eq!(c.list("focus_sessions")[0]["confirmed_seconds"], 30);
    assert_eq!(c.list("problem_records")[0]["session_id"], *id);
    assert_eq!(c.list("mastery_evidence"), json!([]));
}
#[test]
fn qa6_b_external_correction() {
    let mut c = Case::default();
    let node = c.save("knowledge_nodes", json!({"title":"Sets"}));
    let id = c.save("assessments", exam(&node));
    let file = c.root.path().join("exam.pdf");
    fs::write(&file, b"%PDF-1.4\n% fixture").unwrap();
    c.app
        .attach_to("assessments", id.as_str().unwrap(), &file, true, c.rev())
        .unwrap();
    assert_eq!(
        c.go("owner_files", json!({"owner":"assessments","id":id}))[0]["mime"],
        "application/pdf"
    );
    let task = remediation(&mut c, &id);
    let review = c.list("review_items")[0]["id"].clone();
    update(
        &mut c,
        "assessments",
        &id,
        json!({"raw_score":8,"result":"partial"}),
    );
    assert_eq!(remediation(&mut c, &id), task);
    update(
        &mut c,
        "assessments",
        &id,
        json!({"raw_score":18,"result":"pass"}),
    );
    assert_eq!(c.list("tasks")[0]["status"], "cancelled");
    assert_eq!(c.list("review_items")[0]["active"], 0);
    update(
        &mut c,
        "assessments",
        &id,
        json!({"raw_score":6,"result":"fail"}),
    );
    assert_eq!(remediation(&mut c, &id), task);
    let items = c.list("review_items");
    assert_eq!(items.as_array().unwrap().len(), 1);
    assert_eq!(items[0]["id"], review);
    assert_eq!(items[0]["active"], 1);
    c.go("grade", json!({"id":review,"outcome":"good"}));
    c.go("complete", json!({"id":task,"confirm":true}));
    let events = c.go("history", json!({"table":"assessments","id":id}));
    assert_eq!(events[0]["action"], "AssessmentCorrected");
    assert_eq!(events[0]["reason"], "Correct transcription");
    c.go("trash", json!({"table":"assessments","id":id}));
    assert_eq!(c.list("tasks")[0]["status"], "done");
    assert_eq!(c.list("review_logs")[0]["review_item_id"], review);
    assert_eq!(c.go("assessment_history", period()), json!([]));
}
#[test]
fn qa6_c_incompatible_assessments() {
    let mut c = Case::default();
    let node = c.save("knowledge_nodes", json!({"title":"Topic"}));
    let first = c.save("assessments", exam(&node));
    for (i, (field, v)) in [
        ("exam_scope", json!("Topology")),
        ("conditions", json!("open")),
        ("difficulty", json!("hard")),
        ("scoring_system", json!("weighted")),
        ("max_score", json!(25)),
        ("raw_score", json!(10)),
    ]
    .into_iter()
    .enumerate()
    {
        let mut data = exam(&node);
        data["assessed_date"] = json!(format!("2026-12-{}", 11 + i));
        data[field] = v;
        c.save("assessments", data);
    }
    let h = c.go("assessment_history", period());
    assert_eq!(h.as_array().unwrap().len(), 7);
    for row in &h.as_array().unwrap()[..6] {
        assert!(row["previous"].is_null());
    }
    assert_eq!(h[6]["previous_id"], first);
    assert_eq!(h[6]["previous"], 0.2);
}
#[test]
fn qa6_d_reciprocal_arabic() {
    let mut c = Case::default();
    let (language, skill) = skill(&mut c);
    let resource = c.save("resources", json!({"title":"Dictionary","kind":"book"}));
    let cards = json!([{"front":"عَلَم","back":"پرچم · flag","language_id":language,"skill_id":skill,"resource_id":resource,"tags":"fa, ar","active":1},{"back":"عَلَم","front":"پرچم · flag","language_id":language,"skill_id":skill,"active":1},{"front":"عِلْم","back":"knowledge","language_id":language,"skill_id":skill,"active":1}]);
    assert_eq!(c.go("card_import", json!({"cards":cards}))["inserted"], 3);
    let reviews = c.list("review_items");
    for (i, answer) in ["again", "easy"].iter().enumerate() {
        let target = c
            .list("flashcards")
            .as_array()
            .unwrap()
            .iter()
            .find(|f| f["front"] == cards[i]["front"])
            .unwrap()["id"]
            .clone();
        let item = reviews
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["flashcard_id"] == target)
            .unwrap();
        c.go("grade", json!({"id":item["id"],"outcome":answer}));
    }
    let exported = c.go("card_export", json!({}));
    let before = c.list("review_items");
    let import = json!({"cards":exported,"resolution":"keep"});
    assert_eq!(
        c.go("card_preview", import.clone())["duplicates"],
        json!([1, 2, 3])
    );
    assert_eq!(c.go("card_import", import)["inserted"], 0);
    c.restart();
    assert_eq!(c.list("review_items"), before);
    assert_eq!(c.go("card_export", json!({})), exported);
    assert_ne!(
        c.list("review_logs")[0]["due_after"],
        c.list("review_logs")[1]["due_after"]
    );
    assert_eq!(c.go("skill_report", period())["series"][0]["reviews"], 2);
    let variants =
        json!([{"front":"آ","back":"a"},{"front":"ا\u{653}","back":"a"},{"front":"ا","back":"a"}]);
    assert_eq!(
        c.go("card_preview", json!({"cards":variants}))["duplicates"],
        json!([2])
    );
    let rev = c.rev();
    assert!(c.tryit("card_import", json!({"cards":variants})).is_err());
    assert_eq!(c.rev(), rev);
    let id = c.list("flashcards")[0]["id"].clone();
    update(&mut c, "flashcards", &id, json!({"tags":"edited"}));
    assert_eq!(c.list("review_items"), before);
}
#[test]
fn qa6_e_skill_evidence() {
    let mut c = Case::default();
    let (language, skill) = skill(&mut c);
    assert!(c.go("skill_report", period())["skills"][0]["self_reported_level"].is_null());
    update(
        &mut c,
        "language_skills",
        &skill,
        json!({"self_reported_level":"A2","sample":"نص"}),
    );
    let path = c.root.path().join("reading.wav");
    fs::write(&path, b"RIFF fixture").unwrap();
    c.app
        .attach_to(
            "language_skills",
            skill.as_str().unwrap(),
            &path,
            true,
            c.rev(),
        )
        .unwrap();
    let session=c.save("study_sessions",json!({"title":"Practice","skill_id":skill,"start":"10:00","local_date":"2026-12-10","duration_seconds":1200}));
    c.save("language_records",json!({"kind":"writing","language_id":language,"skill_id":skill,"local_date":"2026-12-10","title":"Essay","session_id":session}));
    let mut assessment = exam(&V::Null);
    assessment["language_skill_id"] = skill.clone();
    assessment["result"] = json!("partial");
    let id = c.save("assessments", assessment);
    c.go(
        "correct_duration",
        json!({"id":session,"seconds":900,"reason":"break"}),
    );
    let r = c.go("skill_report", period());
    assert!(r["assessments"][0]["cefr"].is_null());
    assert_eq!(r["skills"][0]["self_reported_level"], "A2");
    assert_eq!(r["series"][0]["seconds"], 900);
    assert_eq!(r["series"][0]["writing"], 1);
    update(
        &mut c,
        "assessments",
        &id,
        json!({"cefr":"B1","source":"Synthetic placement rubric"}),
    );
    assert_eq!(
        c.go("skill_report", period())["assessments"][0]["cefr"],
        "B1"
    );
    assert_eq!(
        c.go(
            "skill_report",
            json!({"from":"2026-12-11","to":"2026-12-16"})
        )["series"],
        json!([])
    );
    assert_eq!(
        c.go("owner_files", json!({"owner":"language_skills","id":skill}))[0]["available"],
        true
    );
}
#[test]
fn qa6_f_failed_research_and_archive() {
    let mut c = Case::default();
    let project = c.save(
        "projects",
        json!({"title":"Trial","project_type":"research","status":"active","commit_ref":"abc1234"}),
    );
    assert_eq!(
        c.list("projects")[0]["execution_state"],
        "needs_decomposition"
    );
    let folder = c.root.path().join("folder");
    fs::create_dir(&folder).unwrap();
    let link = c
        .app
        .attach_to(
            "projects",
            project.as_str().unwrap(),
            &folder,
            false,
            c.rev(),
        )
        .unwrap();
    let id = c.save(
        "experiments",
        json!({"title":"Experiment","project_id":project,"expected_outcome":"Lower error"}),
    );
    let mut data = json!({"id":id,"hypothesis":"Less error","performed":"Trial run","notes":"Too few samples","observed_date":"2026-12-15","metric_name":"error","unit":"%","value":5,"minutes":20,"schedule":true});
    let rev = c.rev();
    assert!(c.tryit("failure", data.clone()).is_err());
    assert_eq!(c.rev(), rev);
    data["next_action"] = json!("Repeat with more samples");
    c.go("failure", data);
    let task = c.list("tasks")[0]["id"].clone();
    assert_eq!(
        c.go(
            "project_step",
            json!({"id":project,"step":"Repeat with more samples","minutes":20})
        ),
        task
    );
    assert_eq!(c.list("projects")[0]["execution_state"], "actionable");
    for status in ["active", "paused", "active", "archived"] {
        update(&mut c, "projects", &project, json!({"status":status}));
        let p = schedule(&mut c);
        assert_eq!(
            p["blocks"]
                .as_array()
                .unwrap()
                .iter()
                .any(|x| x["id"] == task),
            status == "active"
        );
        if status == "active" {
            c.go("accept",json!({"proposal":p,"input":{"date":"2026-12-16","start":"09:00","end":"11:00","reserve":0,"mode":"standard"}}));
        }
    }
    c.restart();
    let report = c.go("project_report", json!({"id":project}));
    assert_eq!(report["results"][0]["outcome"], "negative");
    assert_eq!(report["experiments"][0]["expected_outcome"], "Lower error");
    assert_eq!(report["project"]["commit_ref"], "abc1234");
    assert_eq!(report["files"][0]["id"], link);
    assert_eq!(
        c.app.resource_target(link.as_str().unwrap(), true).unwrap(),
        folder.to_str().unwrap()
    );
    assert!(
        c.tryit(
            "project_step",
            json!({"id":project,"step":"new","minutes":1})
        )
        .is_err()
    );
}
#[test]
fn qa6_g_incubation() {
    let mut c = Case::default();
    publish(&mut c);
    let history = c.list("plan_versions");
    let idea=c.save("ideas",json!({"title":"Sensor","status":"inbox","priority":"high","relevance":"unrelated","cost":"one day","value":"possible","prerequisite":"kit","experiment":"Test sensor"}));
    let goal = c.list("goals")[0]["id"].clone();
    c.save("idea_goals", json!({"idea_id":idea,"goal_id":goal}));
    assert_eq!(c.list("ideas")[0]["eligible_review_date"], "2026-12-23");
    let args = json!({"id":idea,"confirm":true,"activate":false});
    assert_eq!(c.tryit("convert", args.clone()).unwrap_err().code, "WAIT");
    c.go("defer_idea", json!({"id":idea,"date":"2026-12-23"}));
    assert_eq!(c.go("idea_queue", json!({})), json!([]));
    c.now += 7 * 86400000;
    assert_eq!(c.go("idea_queue", json!({}))[0]["id"], idea);
    let project = c.go("convert", args.clone());
    assert!(c.tryit("convert", args).is_err());
    assert_eq!(c.list("projects")[0]["goal_id"], goal);
    assert_eq!(c.list("ideas")[0]["converted_project_id"], project);
    assert_eq!(c.list("tasks"), json!([]));
    assert_eq!(c.list("plan_versions"), history);
}
#[test]
fn qa6_h_merge_preserves_relationships() {
    let mut c = Case::default();
    publish(&mut c);
    let goals = c.list("goals");
    let [a,b,other]=["first","copy","translation"].map(|edition|c.save("resources",json!({"title":"Paper","kind":"paper","author":"A","edition":edition,"doi":"10.000/test"})));
    for (i, id) in [&a, &b].iter().enumerate() {
        c.save(
            "resource_links",
            json!({"resource_id":id,"goal_id":goals[i]["id"]}),
        );
        c.save("study_sessions",json!({"title":"Read","resource_id":id,"local_date":"2026-12-10","duration_seconds":60,"start":format!("1{i}:00")}));
    }
    let rows = c.go("library", json!({"q":"10.000","kind":"paper"}));
    assert_eq!(rows[0]["total"], 3);
    c.go(
        "resolve_resource",
        json!({"source":a,"target":other,"confirm":true,"action":"distinct"}),
    );
    c.go(
        "resolve_resource",
        json!({"source":b,"target":a,"confirm":true,"action":"merge","reason":"Same reference"}),
    );
    c.restart();
    for t in ["resource_links", "study_sessions"] {
        let list = c.list(t);
        let records = list.as_array().unwrap();
        assert_eq!(records.len(), 2);
        assert!(records.iter().all(|r| r["resource_id"] == a));
    }
    assert_eq!(c.list("resources").as_array().unwrap().len(), 2);
    assert_eq!(c.go("library", json!({}))[0]["suggestions"], "[]");
    assert!(
        c.tryit("restore", json!({"table":"resources","id":b}))
            .is_err()
    );
    assert_eq!(c.go("health", json!({}))["integrity"], "ok");
}
#[test]
fn qa6_i_shared_files_and_repair() {
    let mut c = Case::default();
    let path = c.root.path().join("source.txt");
    fs::write(&path, "نسخه").unwrap();
    let r = c.save("resources", json!({"title":"Doc","kind":"file"}));
    let [a, b, link] = [true, true, false].map(|owned| {
        c.app
            .attach(r.as_str().unwrap(), &path, owned, c.rev())
            .unwrap()
    });
    let root = c.app.resource_target(a.as_str().unwrap(), true).unwrap();
    fs::remove_file(&root).unwrap();
    let new = c.root.path().join("new.txt");
    fs::rename(&path, &new).unwrap();
    let files = c.go("owner_files", json!({"owner":"resources","id":r}));
    assert_eq!(files.as_array().unwrap().len(), 3);
    assert!(
        files
            .as_array()
            .unwrap()
            .iter()
            .all(|f| f["available"] == false)
    );
    fs::write(&path, "wrong").unwrap();
    assert!(
        c.app
            .repair_copy(a.as_str().unwrap(), &path, c.rev())
            .is_err()
    );
    c.app
        .repair_copy(a.as_str().unwrap(), &new, c.rev())
        .unwrap();
    c.app.relink(link.as_str().unwrap(), &new, c.rev()).unwrap();
    c.go("detach", json!({"id":a,"confirm":true}));
    assert_eq!(
        c.go("collect_managed", json!({"confirm":true}))["removed"],
        0
    );
    assert_eq!(
        c.app.resource_target(b.as_str().unwrap(), true).unwrap(),
        root
    );
    let backup = c.app.backup("manual").unwrap();
    assert_eq!(backup["files"], 1);
    c.go("detach", json!({"id":b,"confirm":true}));
    c.go("detach", json!({"id":link,"confirm":true}));
    assert!(c.tryit("collect_managed", json!({})).is_err());
    assert_eq!(
        c.go("collect_managed", json!({"confirm":true}))["removed"],
        1
    );
    assert!(new.exists());
    assert!(!std::path::Path::new(&root).exists());
    assert_eq!(c.app.backup("manual").unwrap()["files"], 0);
    c.app
        .replace(backup["name"].as_str(), "RESTORE", c.rev())
        .unwrap();
    c.restart();
    assert_eq!(
        fs::read_to_string(c.app.resource_target(b.as_str().unwrap(), true).unwrap()).unwrap(),
        "نسخه"
    );
    assert!(c.app.resource_target(link.as_str().unwrap(), true).is_ok());
}
#[test]
fn qa6_j_academic_chain() {
    let mut c = Case::default();
    let resource = c.save("resources", json!({"title":"Theory","kind":"book"}));
    let project = c.save(
        "projects",
        json!({"title":"Lab","status":"active","project_type":"university","resource_id":resource}),
    );
    let topic = c.save(
        "knowledge_nodes",
        json!({"title":"Sets","resource_id":resource}),
    );
    c.save(
        "resource_links",
        json!({"resource_id":resource,"node_id":topic}),
    );
    let session=c.save("study_sessions",json!({"title":"Sets","project_id":project,"resource_id":resource,"node_id":topic,"local_date":"2026-12-09","start":"10:00","duration_seconds":1800}));
    let review = c.go("session_review", json!({"id":session}));
    let mut paper = exam(&topic);
    paper["session_id"] = session.clone();
    let id = c.save("assessments", paper);
    let task = remediation(&mut c, &id);
    assert_eq!(c.list("review_items").as_array().unwrap().len(), 1);
    assert_eq!(c.list("review_items")[0]["id"], review);
    assert_eq!(c.list("tasks")[0]["project_id"], project);
    assert_eq!(c.list("tasks")[0]["resource_id"], resource);
    assert!(
        schedule(&mut c)["blocks"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["id"] == task)
    );
    c.save("mastery_evidence",json!({"assessment_id":id,"node_id":topic,"verified":1,"evidence_kind":"assessment","claimed_level":1,"effective_date":"2026-12-10","notes":"Identified terms"}));
    update(
        &mut c,
        "assessments",
        &id,
        json!({"result":"pass","raw_score":18}),
    );
    assert_eq!(c.list("mastery_evidence")[0]["verified"], 0);
    assert_eq!(c.list("review_items")[0]["active"], 1);
    assert_eq!(c.list("study_sessions")[0]["duration_seconds"], 1800);
    assert_eq!(c.go("health", json!({}))["integrity"], "ok");
}
