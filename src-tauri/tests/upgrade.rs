mod common;
use axiom::App;
use common::Case;
use rusqlite::{Connection, params};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path};
use zip::{ZipWriter, write::SimpleFileOptions};
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn historical(root: &Path, version: usize) {
    let path = root.join("production/database");
    fs::create_dir_all(&path).unwrap();
    let db = Connection::open(path.join("main.sqlite")).unwrap();
    db.execute_batch(
        "create table migrations(version integer primary key,checksum text not null);",
    )
    .unwrap();
    for (i, migration) in [
        include_str!("../migrations/001_base.sql"),
        include_str!("../migrations/002_indexes.sql"),
        include_str!("../migrations/003_coverage.sql"),
    ]
    .iter()
    .take(version)
    .enumerate()
    {
        db.execute_batch(migration).unwrap();
        db.execute(
            "INSERT INTO migrations VALUES(?,?)",
            params![i as i64 + 1, digest(migration.as_bytes())],
        )
        .unwrap();
    }
    db.pragma_update(None, "user_version", version as i64)
        .unwrap();
    db.execute_batch("INSERT INTO devices VALUES('8a3fb68d-4d82-4bd2-817f-af77e6f9c4ce',0);INSERT INTO tasks(id,title,status,created_at_ms,updated_at_ms) VALUES('6cb8f65f-c027-45b5-b3cf-e33e21a6a0a8','preserved','todo',1,1);").unwrap();
}
#[test]
fn previous_releases_and_archives() {
    for version in 1..=3 {
        let root = tempfile::tempdir().unwrap();
        historical(root.path(), version);
        let data = fs::read(root.path().join("production/database/main.sqlite")).unwrap();
        let path = root.path().join("historical.zip");
        let mut zip = ZipWriter::new(fs::File::create(&path).unwrap());
        let opt = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        zip.start_file("database/main.sqlite", opt).unwrap();
        zip.write_all(&data).unwrap();
        let manifest = json!({"schema":version,"app":"1.0.0","created":1,"files":[{"path":"database/main.sqlite","size":data.len(),"sha256":digest(&data)}]});
        zip.start_file("manifest.json", opt).unwrap();
        zip.write_all(manifest.to_string().as_bytes()).unwrap();
        zip.finish().unwrap();
        let mut target = Case::default();
        let archive = target.app.import_archive(&path).unwrap();
        assert_eq!(archive["source_schema"], version);
        assert_eq!(archive["schema"], 4);
        target
            .app
            .replace(archive["name"].as_str(), "RESTORE", target.rev())
            .unwrap();
        assert_eq!(target.list("tasks")[0]["title"], "preserved");
        let app = App::open(root.path(), false).unwrap();
        drop(app);
        let db = Connection::open(root.path().join("production/database/main.sqlite")).unwrap();
        assert_eq!(
            db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
                .unwrap(),
            4
        );
        assert_eq!(
            db.query_row("SELECT title FROM tasks", [], |r| r.get::<_, String>(0))
                .unwrap(),
            "preserved"
        );
    }
}
#[test]
fn migration_fails_atomically() {
    let root = tempfile::tempdir().unwrap();
    historical(root.path(), 3);
    let db = Connection::open(root.path().join("production/database/main.sqlite")).unwrap();
    db.execute_batch("CREATE TABLE receipt_digests(bad TEXT)")
        .unwrap();
    assert!(App::open(root.path(), false).is_err());
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        3
    );
    assert_eq!(
        db.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name='project_dependencies'",
            [],
            |r| r.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    assert_eq!(
        db.query_row("SELECT title FROM tasks", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "preserved"
    );
}
#[test]
fn interrupted_sqlite_writer() {
    if let Some(root) = std::env::var_os("AXIOM_DISPOSABLE_CHILD") {
        let root = Path::new(&root);
        assert!(root.join("test-only").is_file());
        let db = Connection::open(root.join("production/database/main.sqlite")).unwrap();
        db.execute_batch("BEGIN IMMEDIATE;UPDATE tasks SET title='uncommitted';")
            .unwrap();
        std::process::exit(73)
    }
    let mut c = Case::default();
    c.save("tasks", json!({"title":"committed","status":"todo"}));
    fs::write(c.root.path().join("test-only"), "").unwrap();
    let code = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "interrupted_sqlite_writer"])
        .env("AXIOM_DISPOSABLE_CHILD", c.root.path())
        .status()
        .unwrap();
    assert_eq!(code.code(), Some(73));
    c.restart();
    assert_eq!(c.list("tasks")[0]["title"], "committed");
    assert_eq!(c.go("health", json!({}))["integrity"], "ok");
}
