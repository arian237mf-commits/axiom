use super::*;
use application::files::{checked_path, fingerprint};
use serde::{Deserialize, Serialize};
use std::io::{Read, Seek, SeekFrom, Write};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};
const MAX: u64 = 2_147_483_648;
const LIMIT: usize = 10002;
const DB: &str = "database/main.sqlite";
impl From<zip::result::ZipError> for Error {
    fn from(_: zip::result::ZipError) -> Error {
        err("ARCHIVE")
    }
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    path: String,
    sha256: String,
    size: u64,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema: usize,
    app: String,
    created: i64,
    files: Vec<Entry>,
}
pub(crate) fn allowed(name: &str) -> bool {
    if matches!(name, "manifest.json" | DB) {
        return true;
    }
    let Some((digest, suffix)) = name
        .strip_prefix("attachments/")
        .and_then(|s| s.split_once('.'))
    else {
        return false;
    };
    digest.len() == 64
        && digest
            .bytes()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
        && matches!(
            suffix,
            "jpg" | "jpeg" | "png" | "pdf" | "txt" | "wav" | "mp3" | "mp4"
        )
}
fn schema(db: &Db) -> R<Vec<V>> {
    rows(
        db,
        "SELECT name,sql,type FROM sqlite_schema WHERE name NOT LIKE 'sqlite_%' ORDER BY name",
        &[],
    )
}
fn inspect(dir: &Path, files: &[Entry], version: usize) -> R<V> {
    let db = Db::open_with_flags(dir.join(DB), rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.execute_batch("PRAGMA trusted_schema=OFF;PRAGMA query_only=ON;PRAGMA cell_size_check=ON;")?;
    check(
        scalar(&db, "pragma user_version")? == version as i64,
        "NEW_SCHEMA",
    )?;
    let mut clean = Db::open_in_memory()?;
    migrate_to(&mut clean, dir, version)?;
    check(
        schema(&db)? == schema(&clean)?
            && rows(&db, "SELECT * FROM migrations ORDER BY version", &[])?
                == rows(&clean, "SELECT * FROM migrations ORDER BY version", &[])?,
        "SCHEMA",
    )?;
    health(&db)?;
    // A matching digest only proves internal consistency of bytes.
    // Check the domain invariants too, including those outside SQLite's FKs.
    for (table, from, to, predicate) in [
        (
            "task_dependencies",
            "prerequisite_task_id",
            "dependent_task_id",
            "1",
        ),
        ("tasks", "id", "parent_task_id", "1"),
        (
            "knowledge_edges",
            "from_node_id",
            "to_node_id",
            "edge_type='prerequisite'",
        ),
        (
            "knowledge_edges",
            "from_node_id",
            "to_node_id",
            "edge_type='part_of'",
        ),
        ("project_dependencies", "prerequisite_id", "project_id", "1"),
    ] {
        if table == "project_dependencies" && version < 4 {
            continue;
        }
        let mut query=db.prepare(&format!("SELECT {from},{to} FROM {table} WHERE deleted_at_ms IS NULL AND {to} IS NOT NULL AND {predicate}"))?;
        let pairs = query
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<Vec<(String, String)>>>()?;
        engines::graph::dag(&pairs)?;
    }
    check(
        scalar(
            &db,
            "SELECT count(*) FROM mastery_evidence m JOIN assessments a ON a.id=m.assessment_id WHERE m.verified=1 AND m.deleted_at_ms IS NULL AND (m.node_id IS NOT a.node_id OR a.assessed_date>m.effective_date)",
        )? == 0,
        "EVIDENCE",
    )?;
    check(
        scalar(
            &db,
            "SELECT count(*) FROM study_sessions WHERE deleted_at_ms IS NULL AND (duration_seconds<=0 OR end_at_ms<=start_at_ms)",
        )? == 0,
        "DURATION",
    )?;
    if version >= 4 {
        check(
            scalar(
                &db,
                "SELECT count(*) FROM language_records r JOIN language_skills s ON s.id=r.skill_id WHERE r.deleted_at_ms IS NULL AND r.language_id<>s.language_id",
            )? == 0,
            "LANGUAGE",
        )?;
    }
    for v in rows(
        &db,
        "SELECT snapshot_json,snapshot_hash FROM plan_versions",
        &[],
    )? {
        check(hash(s(&v["snapshot_json"])) == v["snapshot_hash"], "HASH")?;
        application::plans::validate(&parse(&v["snapshot_json"])?, true)?;
    }
    for f in rows(
        &db,
        "SELECT relative_path,sha256,size_bytes FROM attachments WHERE managed=1 AND deleted_at_ms IS NULL",
        &[],
    )? {
        let name = format!("attachments/{}", s(&f["relative_path"]));
        check(
            files.iter().any(|e| {
                e.path == name
                    && f["sha256"] == e.sha256
                    && f["size_bytes"] == e.size
                    && name.starts_with(&format!("attachments/{}.", e.sha256))
            }),
            "ATTACHMENT",
        )?;
    }
    check(scalar(&db, "SELECT count(*) FROM devices")? == 1, "DEVICE")?;
    Ok(
        json!({"tasks":scalar(&db,"SELECT count(*) FROM tasks WHERE deleted_at_ms IS NULL")?,"sessions":scalar(&db,"SELECT count(*) FROM study_sessions")?,"linked":scalar(&db,"SELECT count(*) FROM attachments WHERE managed=0 AND deleted_at_ms IS NULL")?,"files":files.len()-1,"revision":revision(&db)?}),
    )
}
fn stage(root: &Path, path: &Path) -> R<(tempfile::TempDir, V)> {
    checked_path(path)?;
    check(path.metadata()?.len() <= MAX, "LIMIT")?;
    // V1 archives use one disk, no comment and a 32-bit end record. The ZIP
    // reader coalesces identical names, so compare its count to the original.
    let mut input = fs::File::open(path)?;
    input.seek(SeekFrom::End(-22))?;
    let mut tail = [0u8; 22];
    input.read_exact(&mut tail)?;
    let count = u16::from_le_bytes([tail[10], tail[11]]) as usize;
    check(
        &tail[..8] == b"PK\x05\x06\0\0\0\0"
            && tail[8..10] == tail[10..12]
            && tail[20..22] == [0, 0]
            && (2..=LIMIT).contains(&count),
        "ARCHIVE",
    )?;
    input.rewind()?;
    let mut zip = ZipArchive::new(input)?;
    check(count == zip.len(), "DUPLICATE")?;
    check((2..=LIMIT).contains(&zip.len()), "LIMIT")?;
    let dir = tempfile::Builder::new()
        .prefix("restore-")
        .tempdir_in(root)?;
    for d in ["database", "attachments"] {
        fs::create_dir(dir.path().join(d))?;
    }
    let mut seen = HashSet::new();
    let mut remaining = MAX;
    for idx in 0..zip.len() {
        let mut item = zip.by_index(idx)?;
        let name = item.name()?.into_owned();
        check(
            allowed(&name)
                && seen.insert(name.clone())
                && item.is_file()
                && item
                    .unix_mode()
                    .is_none_or(|m| matches!(m & 0o170000, 0 | 0o100000)),
            "ARCHIVE_PATH",
        )?;
        let size = item.size();
        check(
            size <= remaining
                && size
                    <= item
                        .compressed_size()
                        .saturating_mul(250)
                        .saturating_add(1048576)
                && (name != "manifest.json" || size < 4000000),
            "LIMIT",
        )?;
        remaining -= size;
        let mut target = fs::File::create_new(dir.path().join(name))?;
        let len = std::io::copy(&mut (&mut item).take(size + 1), &mut target)?;
        check(len == size, "SIZE")?;
        target.sync_all()?;
    }
    let m: Manifest = serde_json::from_slice(&fs::read(dir.path().join("manifest.json"))?)?;
    check(
        (1..=MIGRATIONS.len()).contains(&m.schema) && seen.contains(DB),
        "SCHEMA",
    )?;
    seen.remove("manifest.json");
    for f in &m.files {
        check(seen.remove(&f.path), "MANIFEST")?;
        let (digest, size) = fingerprint(&dir.path().join(&f.path))?;
        check(digest == f.sha256 && size == f.size, "HASH")?;
    }
    check(seen.is_empty(), "MANIFEST")?;
    let mut preview = inspect(dir.path(), &m.files, m.schema)?;
    // Only the staging copy may be upgraded. Check the original schema before running SQL.
    if m.schema < MIGRATIONS.len() {
        fs::create_dir(dir.path().join("backups"))?;
        let mut db = Db::open(dir.path().join(DB))?;
        migrate(&mut db, dir.path())?;
        db.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        drop(db);
        preview = inspect(dir.path(), &m.files, MIGRATIONS.len())?;
    }
    preview["source_schema"] = json!(m.schema);
    preview["created"] = json!(m.created);
    preview["app"] = json!(m.app);
    preview["schema"] = json!(MIGRATIONS.len());
    Ok((dir, preview))
}
// A scanner may briefly hold a directory after SQLite closed its handles.
// Retry only the failed rename, never the entire replacement transaction.
fn rename_step(
    mut attempt: impl FnMut() -> std::io::Result<()>,
    windows: bool,
) -> std::io::Result<()> {
    for delay in [10, 25, 50, 100, 200, 400] {
        match attempt() {
            Err(e) if windows && matches!(e.raw_os_error(), Some(5 | 32 | 33)) => {
                std::thread::sleep(std::time::Duration::from_millis(delay))
            }
            result => return result,
        }
    }
    attempt()
}
fn move_directory(from: impl AsRef<Path>, to: impl AsRef<Path>) -> std::io::Result<()> {
    rename_step(|| fs::rename(from.as_ref(), to.as_ref()), cfg!(windows))
}
pub(crate) fn rollback(root: &Path) -> R<()> {
    let prior = root.join("rollback");
    if !prior.exists() {
        return Ok(());
    }
    let failed = root.join(format!("interrupted-{}", uid()));
    fs::create_dir(&failed)?;
    for part in ["database", "attachments"] {
        if prior.join(part).exists() {
            if root.join(part).exists() {
                move_directory(root.join(part), failed.join(part))?;
            }
            move_directory(prior.join(part), root.join(part))?;
        }
    }
    fs::remove_dir(prior)?;
    Ok(())
}
fn file_id(name: &str) -> bool {
    name.ends_with(".zip")
        && name.len() < 110
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))
        && name.matches('.').count() == 1
}
impl App {
    pub fn backups(&self) -> R<Vec<V>> {
        let mut result = vec![];
        for entry in fs::read_dir(self.root.join("backups"))? {
            let e = entry?;
            let name = e.file_name().to_string_lossy().to_string();
            if !file_id(&name) || !e.file_type()?.is_file() {
                continue;
            }
            result.push(json!({"name":name,"bytes":e.metadata()?.len()}));
        }
        result.sort_by(|a, b| s(&b["name"]).cmp(s(&a["name"])));
        Ok(result)
    }
    fn archive_path(&self, name: &str) -> R<PathBuf> {
        check(file_id(name), "PATH")?;
        Ok(self.root.join("backups").join(name))
    }
    pub fn backup(&self, kind: &str) -> R<V> {
        check(
            matches!(kind, "daily" | "manual" | "before-restore" | "before-reset"),
            "KIND",
        )?;
        let now = Utc::now().timestamp_millis();
        let dir = self.root.join("backups");
        let tmp = tempfile::tempdir_in(&dir)?;
        let snap = tmp.path().join("main.sqlite");
        self.db.backup(
            rusqlite::MAIN_DB,
            &snap,
            None::<fn(rusqlite::backup::Progress)>,
        )?;
        let mut source = vec![(DB.to_owned(), snap)];
        for r in rows(
            &self.db,
            "SELECT DISTINCT relative_path FROM attachments WHERE managed=1 AND deleted_at_ms IS NULL",
            &[],
        )? {
            let name = format!("attachments/{}", s(&r["relative_path"]));
            check(allowed(&name), "PATH")?;
            source.push((name.clone(), self.root.join(name)));
        }
        let mut temp = tempfile::NamedTempFile::new_in(&dir)?;
        let mut writer = ZipWriter::new(temp.as_file_mut());
        let mut files = vec![];
        let mut total = 0;
        let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        for (path, local) in source {
            checked_path(&local)?;
            let (sha256, size) = fingerprint(&local)?;
            total += size;
            check(total < MAX && files.len() < LIMIT - 1, "LIMIT")?;
            writer.start_file(&path, opts)?;
            std::io::copy(&mut fs::File::open(local)?, &mut writer)?;
            files.push(Entry { path, sha256, size });
        }
        writer.start_file("manifest.json", opts)?;
        writer.write_all(&serde_json::to_vec(&Manifest {
            schema: MIGRATIONS.len(),
            app: env!("CARGO_PKG_VERSION").to_string(),
            created: now,
            files,
        })?)?;
        writer.finish()?.sync_all()?;
        let (_, mut result) = stage(&self.root, temp.path())?;
        let name = format!("{now}-{kind}-{}.zip", uid());
        temp.persist_noclobber(dir.join(&name))
            .map_err(|_| err("IO"))?;
        result["name"] = json!(name);
        Ok(result)
    }
    pub fn verify(&self, name: &str) -> R<V> {
        Ok(stage(&self.root, &self.archive_path(name)?)?.1)
    }
    pub fn import_archive(&self, path: &Path) -> R<V> {
        checked_path(path)?;
        let mut temp = tempfile::NamedTempFile::new_in(self.root.join("backups"))?;
        let size = std::io::copy(&mut fs::File::open(path)?.take(MAX + 1), &mut temp)?;
        check(size <= MAX, "LIMIT")?;
        temp.as_file().sync_all()?;
        let (_, mut result) = stage(&self.root, temp.path())?;
        let name = format!("{}-import-{}.zip", Utc::now().timestamp_millis(), uid());
        temp.persist_noclobber(self.archive_path(&name)?)
            .map_err(|_| err("IO"))?;
        result["name"] = json!(name);
        Ok(result)
    }
    pub fn export_archive(&self, name: &str, to: &Path) -> R<()> {
        self.verify(name)?;
        let mut tmp = tempfile::NamedTempFile::new_in(to.parent().ok_or(err("PATH"))?)?;
        std::io::copy(&mut fs::File::open(self.archive_path(name)?)?, &mut tmp)?;
        tmp.as_file().sync_all()?;
        tmp.persist_noclobber(to).map_err(|_| err("EXISTS"))?;
        Ok(())
    }
    pub fn replace(&mut self, name: Option<&str>, confirm: &str, rev: i64) -> R<V> {
        check(!self.is_active()?, "ACTIVE")?;
        check(rev == revision(&self.db)?, "STALE")?;
        let dir = match name {
            Some(name) => {
                check(confirm == "RESTORE", "CONFIRM")?;
                let (stage, info) = stage(&self.root, &self.archive_path(name)?)?;
                self.backup("before-restore")?;
                check(info["schema"] == MIGRATIONS.len(), "SCHEMA")?;
                stage
            }
            None => {
                check(confirm == "RESET", "CONFIRM")?;
                self.backup("before-reset")?;
                let tmp = tempfile::tempdir_in(&self.root)?;
                fs::create_dir(tmp.path().join("database"))?;
                fs::create_dir(tmp.path().join("attachments"))?;
                let mut db = Db::open(tmp.path().join(DB))?;
                migrate(&mut db, tmp.path())?;
                tmp
            }
        };
        self.install_staged(dir, rev, name.is_some())
    }
    fn install_staged(&mut self, dir: tempfile::TempDir, rev: i64, restoring: bool) -> R<V> {
        self.db.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")?;
        self.db = Db::open_in_memory()?;
        let prior = self.root.join("rollback");
        let swap = (|| -> R<Db> {
            fs::create_dir(&prior)?;
            for part in ["database", "attachments"] {
                move_directory(self.root.join(part), prior.join(part))?;
                move_directory(dir.path().join(part), self.root.join(part))?;
            }
            let mut db = Db::open(self.root.join(DB))?;
            migrate(&mut db, &self.root)?;
            health(&db)?;
            let tx = db.transaction()?;
            let now = Utc::now();
            let a = Service {
                db: &tx,
                now: now.timestamp_millis(),
                req: uid(),
                rev,
                settings: V::Null,
                today: now.date_naive(),
                tz: chrono_tz::UTC,
            };
            a.log(
                "workspace",
                &json!(uid()),
                "update",
                0,
                if restoring {
                    "WorkspaceRestored"
                } else {
                    "WorkspaceReset"
                },
                &json!({}),
            )?;
            tx.commit()?;
            move_directory(&prior, dir.path().join("previous"))?;
            Ok(db)
        })();
        match swap {
            Ok(db) => {
                self.db = db;
                self.clock = None;
                health(&self.db)
            }
            Err(e) => {
                rollback(&self.root)?;
                self.db = Db::open(self.root.join(DB))?;
                migrate(&mut self.db, &self.root)?;
                Err(e)
            }
        }
    }
    // Machine-local opt-in. Never accept a destination from a restored database.
    pub fn set_mirror(&self, path: Option<&Path>) -> R<()> {
        let config = self.root.join("config");
        let file = config.join("mirror.json");
        let dest = if let Some(p) = path {
            check(
                p.is_absolute()
                    && p.is_dir()
                    && !p.to_string_lossy().starts_with(r"\")
                    && !p.to_string_lossy().starts_with("//"),
                "PATH",
            )?;
            let d = fs::canonicalize(p)?;
            check(!d.starts_with(fs::canonicalize(&self.root)?), "PATH")?;
            Some(d)
        } else {
            None
        };
        let mut temp = tempfile::NamedTempFile::new_in(config)?;
        temp.write_all(&serde_json::to_vec(&dest)?)?;
        temp.as_file().sync_all()?;
        temp.persist(file).map_err(|_| err("IO"))?;
        Ok(())
    }
    pub fn mirror(&self) -> R<Option<std::path::PathBuf>> {
        let file = self.root.join("config/mirror.json");
        if !file.try_exists()? {
            return Ok(None);
        }
        Ok(serde_json::from_slice(&fs::read(file)?)?)
    }
    pub(crate) fn auto_backup(&self, now: i64) -> R<()> {
        let prefs: V = serde_json::from_str(
            &self
                .db
                .query_row(
                    "SELECT value_json FROM settings WHERE key='user'",
                    [],
                    |r| r.get::<_, String>(0),
                )
                .optional()?
                .unwrap_or_else(|| "{}".into()),
        )?;
        let rev = revision(&self.db)?;
        if rev == 0 || prefs["auto_backup"] == 0 {
            return Ok(());
        }
        let zone = zone(&prefs["timezone"]).unwrap_or(chrono_tz::UTC);
        let date = zone.timestamp_millis_opt(now).unwrap().date_naive();
        let marker = self.root.join("config/automatic.json");
        if let Ok(bytes) = fs::read(&marker)
            && let Ok(status) = serde_json::from_slice::<V>(&bytes)
            && (status["date"] == date.to_string() || status["revision"] == rev)
            && self.archive_path(s(&status["name"]))?.is_file()
        {
            return self.copy_daily(s(&status["name"]));
        }
        let archive = self.backup("daily")?;
        self.write_marker(
            "automatic",
            json!({"revision":rev,"name":archive["name"],"date":date}),
        )?;
        let mut days = HashSet::new();
        let mut weeks = HashSet::new();
        let mut months = HashSet::new();
        let cap = |key: &str, d: i64| prefs[key].as_i64().unwrap_or(d).clamp(1, 365) as usize;
        for r in self.backups()? {
            let name = s(&r["name"]);
            if !name.contains("-daily-") {
                continue;
            }
            let Some(d) = name
                .split('-')
                .next()
                .and_then(|x| x.parse().ok())
                .and_then(|x| zone.timestamp_millis_opt(x).single())
            else {
                continue;
            };
            let day = days.len() < cap("keep_days", 7) && days.insert(d.date_naive());
            let week = weeks.len() < cap("keep_weeks", 4) && weeks.insert(d.iso_week());
            let month =
                months.len() < cap("keep_months", 3) && months.insert((d.year(), d.month()));
            if !day && !week && !month && archive["name"] != name {
                fs::remove_file(self.archive_path(name)?)?;
            }
        }
        self.copy_daily(s(&archive["name"]))
    }
    fn write_marker(&self, key: &str, status: V) -> R<()> {
        let config = self.root.join("config");
        let mut temp = tempfile::NamedTempFile::new_in(&config)?;
        temp.write_all(&serde_json::to_vec(&status)?)?;
        temp.as_file().sync_all()?;
        temp.persist(config.join(format!("{key}.json")))
            .map_err(|_| err("IO"))?;
        Ok(())
    }
    fn copy_daily(&self, name: &str) -> R<()> {
        let Some(dir) = self.mirror()? else {
            return Ok(());
        };
        let target = dir.join(name);
        let receipt = json!({"path":target});
        let marker = self.root.join("config/mirrored.json");
        if fs::read(marker)
            .ok()
            .and_then(|b| serde_json::from_slice::<V>(&b).ok())
            .as_ref()
            == Some(&receipt)
        {
            return Ok(());
        }
        check(dir.is_dir() && fs::canonicalize(&dir)? == dir, "PATH")?;
        if target.try_exists()? {
            check(
                target.symlink_metadata()?.is_file()
                    && fingerprint(&target)? == fingerprint(&self.archive_path(name)?)?,
                "EXISTS",
            )?;
        } else {
            self.export_archive(name, &target)?;
        }
        self.write_marker("mirrored", receipt)
    }
}

#[cfg(test)]
mod atomic_tests {
    use super::*;
    #[test]
    fn transient_directory_locks_and_permanent_failure() {
        let mut calls = 0;
        rename_step(
            || {
                calls += 1;
                if calls == 1 {
                    Err(std::io::Error::from_raw_os_error(32))
                } else {
                    Ok(())
                }
            },
            true,
        )
        .unwrap();
        assert_eq!(calls, 2);
        for (code, windows, expected) in [(2, true, 1), (32, false, 1), (5, true, 7)] {
            let mut attempts = 0;
            let e = rename_step(
                || {
                    attempts += 1;
                    Err(std::io::Error::from_raw_os_error(code))
                },
                windows,
            )
            .unwrap_err();
            assert_eq!(e.raw_os_error(), Some(code));
            assert_eq!(attempts, expected);
        }
    }
    #[test]
    fn failed_second_swap_restores_database_and_files() {
        let root = tempfile::tempdir().unwrap();
        let mut app = App::open(root.path(), false).unwrap();
        let original: String = app
            .db
            .query_row("select id from devices", [], |r| r.get(0))
            .unwrap();
        let marker = app.root.join("attachments/marker.txt");
        fs::write(&marker, b"original").unwrap();
        let stage = tempfile::tempdir_in(&app.root).unwrap();
        fs::create_dir(stage.path().join("database")).unwrap();
        // Move one new directory successfully, then fail the attachments rename.
        assert!(app.install_staged(stage, 0, true).is_err());
        assert_eq!(
            app.db
                .query_row("select id from devices", [], |r| r.get::<_, String>(0))
                .unwrap(),
            original
        );
        assert_eq!(fs::read(&marker).unwrap(), b"original");
        assert!(!app.root.join("rollback").exists());
        health(&app.db).unwrap();
    }
}
