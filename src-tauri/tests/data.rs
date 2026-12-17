mod common;
use axiom::sync::{FileCodec, SyncEnvelope, SyncTransport};
use common::Case;
use serde_json::json;
use std::{
    fs,
    io::{Read, Write},
};
#[test]
fn archive_roundtrip() {
    let mut source = Case::default();
    let mut dest = Case::default();
    let id = source.save("resources", json!({"title":"reference","kind":"file"}));
    let doc = source.root.path().join("sample.txt");
    fs::write(&doc, "hello").unwrap();
    let mut file = String::new();
    for managed in [true, false] {
        let f = source
            .app
            .attach(id.as_str().unwrap(), &doc, managed, source.rev())
            .unwrap();
        if managed {
            file = f.as_str().unwrap().into()
        }
    }
    source.save("tasks", json!({"title":"before","status":"todo"}));
    let backup = source.app.backup("manual").unwrap();
    let name = backup["name"].as_str().unwrap();
    assert_eq!(source.app.verify(name).unwrap()["files"], 1);
    assert_eq!(backup["linked"], 1);
    source.save("tasks", json!({"title":"later","status":"todo"}));
    let external = source.root.path().join("out.zip");
    source.app.export_archive(name, &external).unwrap();
    let imported = dest.app.import_archive(&external).unwrap();
    dest.app
        .replace(imported["name"].as_str(), "RESTORE", dest.rev())
        .unwrap();
    dest.restart();
    assert_eq!(dest.list("tasks").as_array().unwrap().len(), 1);
    assert_eq!(
        fs::read_to_string(dest.app.resource_target(&file, true).unwrap()).unwrap(),
        "hello"
    );
    assert_eq!(dest.go("health", json!({}))["integrity"], "ok");
    assert!(dest.app.replace(None, "", dest.rev()).is_err());
    dest.app.replace(None, "RESET", dest.rev()).unwrap();
    assert_eq!(dest.list("tasks"), json!([]));
}
#[test]
fn hostile_and_corrupt() {
    let mut a = Case::default();
    a.save("tasks", json!({"title":"safe","status":"todo"}));
    let source = a.app.backup("manual").unwrap();
    let input = a
        .root
        .path()
        .join("production/backups")
        .join(source["name"].as_str().unwrap());
    let invalid = a.root.path().join("malformed.zip");
    for attack in [
        "../outside",
        "C:/a",
        "/tmp/foo",
        "bad",
        "hash",
        "truncated",
        "symlink",
        "schema",
    ] {
        let mut src = zip::ZipArchive::new(fs::File::open(&input).unwrap()).unwrap();
        let mut zip = zip::ZipWriter::new(fs::File::create(&invalid).unwrap());
        let opt = zip::write::SimpleFileOptions::default();
        for i in 0..src.len() {
            let mut f = src.by_index(i).unwrap();
            let mut bytes = vec![];
            f.read_to_end(&mut bytes).unwrap();
            if attack == "hash" && i == 0 {
                bytes[0] ^= 1;
            }
            if attack == "schema" && f.name().unwrap().into_owned() == "manifest.json" {
                let mut m: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
                m["schema"] = json!(999);
                bytes = serde_json::to_vec(&m).unwrap();
            }
            zip.start_file(f.name().unwrap().into_owned(), opt).unwrap();
            zip.write_all(&bytes).unwrap();
        }
        match attack {
            "symlink" => {
                zip.add_symlink("link", "outside", opt).unwrap();
            }
            "hash" | "schema" | "truncated" => {}
            _ => {
                zip.start_file(attack, opt).unwrap();
                zip.write_all(b"x").unwrap();
            }
        }
        let f = zip.finish().unwrap();
        if attack == "truncated" {
            f.set_len(17).unwrap();
        }
        drop(f);
        assert!(a.app.import_archive(&invalid).is_err(), "{attack}");
    }
    assert_eq!(a.list("tasks")[0]["title"], "safe");
    assert!(!a.root.path().join("production/outside").exists());
}
#[test]
fn interrupted_restore_and_auto() {
    let mut a = Case::default();
    a.save("notes", json!({"title":"keep"}));
    a.app.background().unwrap();
    a.app.background().unwrap();
    assert_eq!(a.app.backups().unwrap().len(), 1);
    let root = a.root.path().join("production");
    let prior = root.join("rollback");
    // Simulate process shutdown before reconstructing the on-disk crash state.
    // NTFS cannot move a directory containing an open SQLite handle.
    drop(a.app);
    fs::create_dir(&prior).unwrap();
    fs::rename(root.join("database"), prior.join("database")).unwrap();
    fs::create_dir(root.join("database")).unwrap();
    a.app = axiom::App::open(a.root.path(), false).unwrap();
    assert_eq!(a.list("notes")[0]["title"], "keep");
}
#[test]
fn envelope_and_trash() {
    let mut a = Case::default();
    let id = a.save("tasks", json!({"title":"x","status":"todo"}));
    a.go("trash", json!({"table":"tasks","id":id}));
    assert!(a.list("tasks").as_array().unwrap().is_empty());
    a.go("restore", json!({"table":"tasks","id":id}));
    assert_eq!(a.list("tasks")[0]["revision"], 3);
    let data:String=a.db().query_row("select json_group_array(json_object('event_id',event_id,'device_id',device_id,'device_seq',device_seq,'entity_type',entity_type,'entity_id',entity_id,'operation',operation,'base_revision',base_revision,'payload_json',payload_json,'created_at_ms',created_at_ms,'schema_version',schema_version)) from sync_events",[],|r|r.get(0)).unwrap();
    let events: Vec<SyncEnvelope> = FileCodec.read(data.as_bytes()).unwrap();
    assert_eq!(
        events,
        FileCodec.read(&FileCodec.write(&events).unwrap()).unwrap()
    );
    let dup = json!([events[0], events[0]]);
    assert!(FileCodec.read(dup.to_string().as_bytes()).is_err());
}

#[test]
fn relocated_external_files_and_detach() {
    let mut a = Case::default();
    let resource = a.save("resources", json!({"title":"paper","kind":"file"}));
    let old = a.root.path().join("old.txt");
    let new = a.root.path().join("new.txt");
    fs::write(&old, "study").unwrap();
    let id = a
        .app
        .attach(resource.as_str().unwrap(), &old, false, a.rev())
        .unwrap();
    let key = id.as_str().unwrap();
    fs::rename(old, &new).unwrap();
    assert!(a.app.resource_target(key, true).is_err());
    assert!(a.app.relink(key, &new, 0).is_err());
    assert_eq!(a.app.relink(key, &new, a.rev()).unwrap(), id);
    assert_eq!(
        a.app.resource_target(key, true).unwrap(),
        new.to_str().unwrap()
    );
    assert!(a.tryit("detach", json!({"id":id})).is_err());
    a.go("detach", json!({"id":id,"confirm":true}));
    assert!(a.app.resource_target(key, true).is_err());
    assert_eq!(fs::read_to_string(new).unwrap(), "study");
}
