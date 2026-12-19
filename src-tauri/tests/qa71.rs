mod common;
use axiom::{
    Request,
    sync::{FileCodec, SyncEnvelope, SyncTransport},
};
use common::Case;
use serde_json::{Value as V, json};
use std::{
    fs,
    io::{Read, Write},
    sync::{Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};
use uuid::Uuid;
fn prefs(c: &mut Case) -> V {
    c.go("state", json!({"route":"settings"}))["settings"].clone()
}
fn records(c: &mut Case) -> V {
    let data = c.go(
        "portable_export",
        json!({"confirm":"EXPORT PRIVATE","journal":true}),
    );
    serde_json::from_str(data.as_str().unwrap()).unwrap()
}
fn attach(c: &mut Case, title: &str) -> (V, V) {
    let resource = c.save("resources", json!({"kind":"file","title":title}));
    let path = c.root.path().join("lesson.txt");
    fs::write(&path, "درس · عَرَبِيّ · Note").unwrap();
    let id = c
        .app
        .attach(resource.as_str().unwrap(), &path, true, c.rev())
        .unwrap();
    (resource, id)
}
fn academic(c: &mut Case) {
    let t = c.save(
        "tasks",
        json!({"title":"Read","status":"todo","estimated_minutes":120}),
    );
    c.go(
        "change_tasks",
        json!({"action":"partial","ids":[t],"minutes":45}),
    );
    let s=c.save("study_sessions",json!({"title":"Practice","task_id":t,"start":"10:00","local_date":"2026-12-10","duration_seconds":1200}));
    c.save("assessments",json!({"title":"Mock","type":"external","assessed_date":"2026-12-10","max_score":20,"raw_score":8,"source":"Paper","result":"fail","rubric":"Steps","session_id":s}));
}
fn restore(c: &mut Case, a: &V) {
    c.go(
        "replace",
        json!({"confirm":"RESTORE","name":a["name"],"archive_sha256":a["archive_sha256"]}),
    );
}
#[test]
fn qa71_b_coordinated_snapshot() {
    let mut c = Case::default();
    academic(&mut c);
    attach(&mut c, "File");
    let before = records(&mut c);
    let rev = c.rev();
    let (tx, rx) = mpsc::sync_channel(0);
    let locked = Mutex::new(&mut c.app);
    let archive = thread::scope(|scope| {
        let backup = scope.spawn(|| {
            let app = locked.lock().unwrap();
            tx.send(()).unwrap();
            app.backup("manual").unwrap()
        });
        rx.recv().unwrap();
        locked
            .lock()
            .unwrap()
            .run(Request {
                request_id: Uuid::new_v4(),
                op: "save".into(),
                expected_revision: Some(rev),
                payload: json!({"table":"tasks","data":{"title":"Later","status":"todo"}}),
            })
            .unwrap();
        backup.join().unwrap()
    });
    assert_eq!(archive["revision"], rev);
    assert!(c.rev() > rev);
    restore(&mut c, &archive);
    assert_eq!(records(&mut c), before);
    assert_eq!(c.go("storage", json!({}))["unique_managed"], 1);
}
#[test]
fn qa71_c_reconnect_and_retry() {
    let mut c = Case::default();
    let disk = tempfile::tempdir().unwrap();
    let dir = disk.path().join("backup");
    fs::create_dir(&dir).unwrap();
    assert!(
        c.app
            .set_mirror(Some(&c.root.path().join("production")))
            .is_err()
    );
    c.app.set_mirror(Some(&dir)).unwrap();
    assert_eq!(c.app.destination().unwrap()["same_volume"], true);
    fs::rename(&dir, disk.path().join("away")).unwrap();
    academic(&mut c);
    assert!(c.app.background().is_err());
    let first = c.app.backups().unwrap();
    assert_eq!(first.len(), 1);
    let name = first[0]["name"].as_str().unwrap();
    c.app.verify(name).unwrap();
    assert_eq!(c.app.destination().unwrap()["pending"], 1);
    fs::rename(disk.path().join("away"), &dir).unwrap();
    for _ in 0..2 {
        assert_eq!(c.go("retry_mirror", json!({})), name);
    }
    assert_eq!(c.app.destination().unwrap()["pending"], 0);
    assert_eq!(c.app.backups().unwrap(), first);
    assert_eq!(
        fs::read(c.root.path().join("production/backups").join(name)).unwrap(),
        fs::read(dir.join(name)).unwrap()
    );
    fs::write(dir.join(name), "unrelated").unwrap();
    assert_eq!(c.app.retry_mirror().unwrap_err().code, "EXISTS");
    assert_eq!(fs::read(dir.join(name)).unwrap(), b"unrelated");
}
#[test]
fn qa71_d_cancel_locked_snapshot() {
    let mut c = Case::default();
    academic(&mut c);
    let handle = c.app.backup_control();
    let db = c.db();
    db.execute_batch("BEGIN IMMEDIATE").unwrap();
    thread::scope(|s| {
        let app = &mut c.app;
        let task = s.spawn(move || app.backup("manual"));
        let start = Instant::now();
        let status = loop {
            let status = handle.status().unwrap();
            if !status.is_null() {
                break status;
            }
            assert!(start.elapsed() < Duration::from_secs(3));
            thread::yield_now()
        };
        assert_eq!(status["phase"], "snapshot");
        assert!(handle.cancel("wrong").is_err());
        handle.cancel(status["id"].as_str().unwrap()).unwrap();
        db.execute_batch("ROLLBACK").unwrap();
        assert_eq!(task.join().unwrap().unwrap_err().code, "CANCELLED");
    });
    assert!(handle.status().unwrap().is_null());
    let backups = c.root.path().join("production/backups");
    fs::write(backups.join("packing-interrupted"), "truncated").unwrap();
    assert!(c.app.backups().unwrap().is_empty());
    let before = records(&mut c);
    assert!(c.tryit("replace", json!({"confirm":"CANCEL"})).is_err());
    let extra = c.root.path().join("production/database/user.txt");
    fs::write(&extra, "independent").unwrap();
    assert_eq!(
        c.tryit("replace", json!({"confirm":"RESET"}))
            .unwrap_err()
            .code,
        "UNOWNED"
    );
    assert_eq!(fs::read(extra).unwrap(), b"independent");
    assert_eq!(records(&mut c), before);
}
#[test]
fn qa71_e_untrusted_directory_and_manifest() {
    let mut c = Case::default();
    attach(&mut c, "paper");
    let before = records(&mut c);
    let archive = c.app.backup("manual").unwrap();
    let file = c
        .root
        .path()
        .join("production/backups")
        .join(archive["name"].as_str().unwrap());
    let bad = c.root.path().join("bad.zip");
    let bytes = fs::read(&file).unwrap();
    let pos = bytes.windows(4).position(|w| w == b"PK\x01\x02").unwrap();
    for (offset, value) in [(24, 0x90000000u32), (38, 1024)] {
        let mut edited = bytes.clone();
        edited[pos + offset..pos + offset + 4].copy_from_slice(&value.to_le_bytes());
        fs::write(&bad, edited).unwrap();
        assert!(c.app.import_archive(&bad).is_err());
    }
    for mode in ["counts", "missing", "schema", "metadata"] {
        let mut reader = zip::ZipArchive::new(fs::File::open(&file).unwrap()).unwrap();
        let mut writer = zip::ZipWriter::new(fs::File::create(&bad).unwrap());
        for i in 0..reader.len() {
            let mut entry = reader.by_index(i).unwrap();
            if mode == "missing" && entry.name().unwrap().starts_with("attachments/") {
                continue;
            }
            let mut body = vec![];
            entry.read_to_end(&mut body).unwrap();
            if entry.name().unwrap() == "manifest.json" {
                let mut m: V = serde_json::from_slice(&body).unwrap();
                match mode {
                    "schema" => m["schema"] = json!(99),
                    "counts" => m["counts"]["tasks"] = json!(888),
                    "metadata" => m["created"] = json!(-1),
                    _ => {}
                }
                body = serde_json::to_vec(&m).unwrap();
            }
            writer
                .start_file(
                    entry.name().unwrap(),
                    zip::write::SimpleFileOptions::default(),
                )
                .unwrap();
            writer.write_all(&body).unwrap();
        }
        writer.finish().unwrap();
        assert!(c.app.import_archive(&bad).is_err(), "{mode}");
    }
    assert_eq!(
        c.tryit(
            "replace",
            json!({"confirm":"RESTORE","name":archive["name"],"archive_sha256":"wrong"})
        )
        .unwrap_err()
        .code,
        "STALE"
    );
    assert_eq!(records(&mut c), before);
    assert_eq!(c.app.backups().unwrap().len(), 1);
}
#[test]
fn qa71_f_academic_restore() {
    let mut c = Case::default();
    let mut d: V = serde_json::from_str(include_str!("../../schemas/plan-template.json")).unwrap();
    d["plan"] = json!({"title":"Synthetic","start_date":"2026-01-01","end_date":"2026-12-31","status":"draft","weekly_minutes":300});
    d["goals"] = json!([{"key":"goal","title":"Proof","area_key":"math"}]);
    c.go("draft", json!({"doc":d}));
    c.go("publish", json!({}));
    d["plan"]["weekly_minutes"] = json!(350);
    c.go("draft", json!({"doc":d}));
    let change = c.go(
        "request_change",
        json!({"reason":"Capacity","impact":"Hours","evidence":"Fixture"}),
    );
    c.go(
        "decide",
        json!({"id":change,"decision":"approved","override":true}),
    );
    c.go("apply", json!({"id":change}));
    academic(&mut c);
    let (_, file) = attach(&mut c, "مقاله");
    c.save("flashcards", json!({"front":"عَرَبِيّ","back":"Arabic"}));
    let review = c.list("review_items")[0]["id"].clone();
    c.go("grade", json!({"id":review,"outcome":"good"}));
    let project = c.save(
        "projects",
        json!({"title":"Research","status":"active","project_type":"university"}),
    );
    c.save(
        "experiments",
        json!({"title":"Experiment","project_id":project,"expected_outcome":"Lower error"}),
    );
    c.save(
        "journal_entries",
        json!({"title":"Private","local_date":"2026-12-12","body_md":"**متن**"}),
    );
    let period = json!({"kind":"weekly","from":"2026-12-10","to":"2026-12-16","decisions":"Keep"});
    c.go("record_review", period.clone());
    let before = records(&mut c);
    assert_eq!(
        before["records"]["plan_versions"].as_array().unwrap().len(),
        2
    );
    let report = c.go("report", period.clone());
    let backup = c.app.backup("manual").unwrap();
    assert_eq!(backup["dates"]["first"], "2026-12-10");
    c.go("replace", json!({"confirm":"RESET"}));
    assert!(c.list("tasks").as_array().unwrap().is_empty());
    restore(&mut c, &backup);
    c.restart();
    assert_eq!(records(&mut c), before);
    assert_eq!(c.go("report", period), report);
    let path = c.app.resource_target(file.as_str().unwrap(), true).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), "درس · عَرَبِيّ · Note");
    assert_eq!(c.go("health", json!({}))["integrity"], "ok");
}
#[test]
fn qa71_g_demo_and_reset() {
    let mut c = Case::default();
    academic(&mut c);
    let (_, id) = attach(&mut c, "Production");
    let file = c.app.resource_target(id.as_str().unwrap(), true).unwrap();
    c.app.backup("manual").unwrap();
    let production = records(&mut c);
    let backups = c.app.backups().unwrap();
    let analysis = c.go("report", json!({}));
    {
        let mut demo = axiom::App::open(c.root.path(), true).unwrap();
        let run = |demo: &mut axiom::App, op: &str, payload: V| {
            let rev = demo
                .run(Request {
                    op: "health".into(),
                    request_id: Uuid::new_v4(),
                    payload: json!({}),
                    expected_revision: None,
                })
                .unwrap()["revision"]
                .as_i64();
            demo.at(
                Request {
                    op: op.into(),
                    request_id: Uuid::new_v4(),
                    payload,
                    expected_revision: rev,
                },
                c.now,
            )
            .unwrap()
        };
        assert_eq!(
            run(&mut demo, "list", json!({"table":"study_sessions"}))["total"],
            0
        );
        run(
            &mut demo,
            "settings",
            json!({"timezone":"Asia/Tehran","locale":"en"}),
        );
        run(
            &mut demo,
            "save",
            json!({"table":"study_sessions","data":{"title":"OnlyDemo","local_date":"2026-12-15","start":"12:00","duration_seconds":300}}),
        );
        run(
            &mut demo,
            "record_review",
            json!({"kind":"weekly","from":"2026-12-10","to":"2026-12-16"}),
        );
        let archive = demo.backup("manual").unwrap();
        assert_eq!(archive["workspace"], "demo");
        let path = c
            .root
            .path()
            .join("demo/backups")
            .join(archive["name"].as_str().unwrap());
        assert_eq!(c.app.import_archive(&path).unwrap_err().code, "WORKSPACE");
        assert_eq!(c.app.backups().unwrap(), backups);
    }
    assert!(
        !c.go("search", json!({"q":"OnlyDemo"}))
            .to_string()
            .contains("OnlyDemo")
    );
    assert!(c.tryit("remove_demo", json!({"confirm":"DELETE"})).is_err());
    let before = c.app.backups().unwrap();
    c.go("remove_demo", json!({"confirm":"DELETE DEMO"}));
    assert!(!c.root.path().join("demo").exists());
    assert_eq!(before, c.app.backups().unwrap());
    assert!(before.contains(&backups[0]));
    assert_eq!(records(&mut c), production);
    assert_eq!(c.go("report", json!({})), analysis);
    assert_eq!(fs::read_to_string(file).unwrap(), "درس · عَرَبِيّ · Note");
}
#[test]
fn qa71_h_shared_trash() {
    let mut c = Case::default();
    let (first, _) = attach(&mut c, "First");
    let (second, second_file) = attach(&mut c, "Second");
    let external = c.root.path().join("other.txt");
    fs::write(&external, "belongs to user").unwrap();
    c.app
        .attach(first.as_str().unwrap(), &external, false, c.rev())
        .unwrap();
    let storage = c.go("storage", json!({}));
    assert_eq!(storage["managed_references"], 2);
    assert_eq!(storage["linked"], 1);
    assert_eq!(storage["unique_managed"], 1);
    assert_eq!(storage["managed"], "درس · عَرَبِيّ · Note".len());
    let item = json!({"table":"resources","id":first});
    c.go("trash", item.clone());
    assert_eq!(c.go("trash_list", json!({}))[0]["id"], first);
    c.go("restore", item.clone());
    assert_eq!(c.go("trash_list", json!({})), json!([]));
    c.go("trash", item.clone());
    assert_eq!(
        c.go("dependencies", item)["references"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let mut p = json!({"table":"resources","id":first,"confirm":"DELETE"});
    assert_eq!(
        c.tryit("purge", p.clone()).unwrap_err().code,
        "DEPENDENCIES"
    );
    p["detach_files"] = json!(true);
    c.go("purge", p);
    assert_eq!(
        c.go("collect_managed", json!({"confirm":true}))["removed"],
        0
    );
    assert_eq!(c.list("resources")[0]["id"], second);
    let path = c
        .app
        .resource_target(second_file.as_str().unwrap(), true)
        .unwrap();
    assert!(fs::metadata(&path).is_ok());
    assert_eq!(fs::read(&external).unwrap(), b"belongs to user");
    fs::rename(&path, c.root.path().join("moved.txt")).unwrap();
    assert_eq!(c.go("storage", json!({}))["missing"][0]["id"], second_file);
    let before = c.app.backups().unwrap();
    assert!(c.app.backup("manual").is_err());
    assert_eq!(c.app.backups().unwrap(), before);
}
#[test]
fn qa71_i_settings_privacy() {
    let mut c = Case::default();
    let defaults = prefs(&mut c);
    assert_eq!(
        defaults,
        serde_json::from_str::<V>(include_str!("../../src/contracts/preferences.json")).unwrap()
    );
    c.save("journal_entries",json!({"title":"Sensitive","body_md":"پنهان","local_date":"2026-12-10","mood":"quiet","energy":"0"}));
    academic(&mut c);
    attach(&mut c, "Secret attachment");
    let entries = c.list("journal_entries");
    let mut settings = json!({"locale":"en","timezone":"Asia/Tehran","daily_capacity":60,"weekly_capacity":240,"pomodoro":45,"week_start":1,"calendar":"gregory","review_limit":21});
    let flags = [
        "journal_mood",
        "journal_energy",
        "journal_search",
        "tray",
        "widget",
        "on_top",
        "hotkeys",
        "notifications",
        "auto_backup",
        "hide_priorities",
        "hide_areas",
        "hide_week",
        "hide_events",
        "reverse_widgets",
        "reduced_motion",
    ];
    for value in [0, 1] {
        for key in flags {
            settings[key] = json!(value);
        }
        c.go("settings", settings.clone());
        c.restart();
        let stored = prefs(&mut c);
        for (key, v) in settings.as_object().unwrap() {
            assert_eq!(&stored[key], v, "{key}");
        }
        assert_eq!(c.list("journal_entries"), entries);
    }
    let rev = c.rev();
    for (key, v) in [
        ("daily_capacity", json!(-1)),
        ("weekly_capacity", json!(10081)),
        ("week_start", json!(7)),
        ("timezone", json!("Unknown")),
        ("review_days", json!("0,1")),
        ("locale", json!("bad")),
        ("pomodoro", json!(181)),
        ("hotkeys", json!(2)),
        ("keep_days", json!(0)),
        ("reserve_bp", json!(10001)),
        ("quiet_end", json!("29:00")),
        ("weights", json!([1, 1, 1, 1, 1])),
        ("journal_search", json!(1.5)),
    ] {
        let mut invalid = settings.clone();
        invalid[key] = v;
        assert!(c.tryit("settings", invalid).is_err(), "{key}");
    }
    assert_eq!(rev, c.rev());
    c.go("reset_settings", json!({"keys":["pomodoro"]}));
    assert_eq!(prefs(&mut c)["pomodoro"], 25);
    assert_eq!(prefs(&mut c)["weekly_capacity"], 240);
    assert!(c.tryit("reset_settings", json!({"all":true})).is_err());
    c.go("reset_settings", json!({"all":true,"confirm":"DEFAULTS"}));
    c.restart();
    assert_eq!(prefs(&mut c), defaults);
    assert_eq!(c.list("journal_entries"), entries);
    let diag = c.go("diagnostics", json!({}));
    assert_eq!(diag["schema"], 9);
    assert_eq!(diag["integrity"], "ok");
    assert_eq!(diag.as_object().unwrap().len(), 6);
    let public = c.go("portable_export", json!({"confirm":"EXPORT"}));
    for term in ["پنهان", "Sensitive"] {
        assert!(!public.as_str().unwrap().contains(term));
    }
    for term in [
        "پنهان",
        "Secret attachment",
        "Practice",
        c.root.path().to_str().unwrap(),
    ] {
        assert!(!diag.to_string().contains(term));
    }
    assert!(records(&mut c).to_string().contains("پنهان"));
}
#[test]
fn qa71_j_file_envelopes() {
    let mut c = Case::default();
    let id = c.save("tasks", json!({"status":"todo","title":"Read"}));
    c.go("trash", json!({"table":"tasks","id":id}));
    let archive = c.app.backup("manual").unwrap();
    for title in ["a", "b", "c"] {
        c.save("life_areas", json!({"title":title}));
    }
    let high = c.rev();
    c.go("replace", json!({"confirm":"RESET"}));
    restore(&mut c, &archive);
    assert!(c.rev() > high);
    let data:String=c.db().query_row("select json_group_array(json_object('event_id',event_id,'device_id',device_id,'device_seq',device_seq,'entity_type',entity_type,'entity_id',entity_id,'operation',operation,'base_revision',base_revision,'payload_json',payload_json,'created_at_ms',created_at_ms,'schema_version',schema_version)) from (select * from sync_events order by device_seq)",[],|r|r.get(0)).unwrap();
    let mut events: Vec<SyncEnvelope> = FileCodec.read(data.as_bytes()).unwrap();
    assert!(
        events
            .iter()
            .any(|e| e.entity_id.to_string() == id && e.operation == "delete")
    );
    let path = c.root.path().join("events.json");
    FileCodec.save(&path, &events).unwrap();
    assert!(FileCodec.save(&path, &events).is_err());
    assert_eq!(FileCodec.load(&path).unwrap(), events);
    events[1].device_seq = events[0].device_seq;
    assert!(FileCodec.write(&events).is_err());
    events[1].device_seq = 2;
    events[1].event_id = events[0].event_id;
    assert!(
        FileCodec
            .read(&serde_json::to_vec(&events).unwrap())
            .is_err()
    );
}
