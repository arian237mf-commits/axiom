use super::*;
mod control;
mod retention;
use application::files::{checked_path, fingerprint};
pub use control::BackupControl;
use control::{Job, space};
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
    #[serde(default)]
    counts: Option<V>,
    #[serde(default)]
    workspace: Option<String>,
    #[serde(default)]
    timezone: Option<String>,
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
fn verify_managed(db: &Db, root: &Path) -> R<()> {
    for f in rows(
        db,
        "SELECT DISTINCT relative_path,sha256,size_bytes FROM attachments WHERE managed=1 AND deleted_at_ms IS NULL",
        &[],
    )? {
        let relative = format!("attachments/{}", s(&f["relative_path"]));
        check(allowed(&relative), "PATH")?;
        let path = root.join(relative);
        checked_path(&path)?;
        let (digest, size) = fingerprint(&path)?;
        check(
            f["sha256"] == digest && f["size_bytes"] == size,
            "ATTACHMENT",
        )?;
    }
    Ok(())
}
fn counts(db: &Db) -> R<V> {
    let mut out = json!({});
    for t in [
        "tasks",
        "study_sessions",
        "assessments",
        "projects",
        "plan_versions",
        "review_items",
        "review_logs",
        "periodic_reviews",
        "journal_entries",
        "attachments",
        "sync_events",
    ] {
        out[t] = json!(scalar(db, &format!("SELECT count(*) FROM {t}"))?);
    }
    Ok(out)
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
    check(
        scalar(
            &db,
            "SELECT count(distinct relative_path) FROM attachments WHERE managed=1 AND deleted_at_ms IS NULL",
        )? == files.len() as i64 - 1,
        "MANIFEST",
    )?;
    for t in rows(
        &db,
        "SELECT value_json,schema_version FROM settings WHERE key='user'",
        &[],
    )? {
        check(n(&t["schema_version"]) <= 2, "SETTINGS")?;
        let prefs = application::preferences::upgrade(&parse(&t["value_json"])?)?;
        application::preferences::validate(&prefs)?;
    }
    if version >= 4 {
        check(
            scalar(
                &db,
                "SELECT count(*) FROM receipt_digests WHERE length(digest)<>64 OR digest GLOB '*[^0-9a-f]*'",
            )? == 0,
            "HASH",
        )?;
    }
    let legacy = if version >= 4 {
        scalar(
            &db,
            "SELECT count(*) FROM receipts LEFT JOIN receipt_digests USING(request_id) WHERE digest IS NULL",
        )?
    } else {
        scalar(&db, "SELECT count(*) FROM receipts")?
    };
    let dates = rows(
        &db,
        "SELECT min(local_date) first,max(local_date) last FROM study_sessions WHERE deleted_at_ms IS NULL",
        &[],
    )?;
    check(scalar(&db, "SELECT count(*) FROM devices")? == 1, "DEVICE")?;
    Ok(
        json!({"counts":counts(&db)?,"dates":dates[0],"legacy_receipts":legacy,"tasks":scalar(&db,"SELECT count(*) FROM tasks WHERE deleted_at_ms IS NULL")?,"sessions":scalar(&db,"SELECT count(*) FROM study_sessions")?,"linked":scalar(&db,"SELECT count(*) FROM attachments WHERE managed=0 AND deleted_at_ms IS NULL")?,"files":files.len()-1,"revision":revision(&db)?}),
    )
}
fn stage(root: &Path, path: &Path, job: Option<&Job>, upgrade: bool) -> R<(tempfile::TempDir, V)> {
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
    check(
        zip.central_directory_start() <= path.metadata()?.len(),
        "ARCHIVE",
    )?;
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
    // Validate the complete directory before writing any member.
    let mut offsets = HashSet::new();
    for idx in 0..zip.len() {
        let item = zip.by_index(idx)?;
        check(
            !item.encrypted()
                && !item.is_symlink()
                && item.external_attributes() & 0x400 == 0
                && offsets.insert(item.header_start()),
            "ARCHIVE_PATH",
        )?;
        remaining = remaining.checked_sub(item.size()).ok_or(err("LIMIT"))?;
    }
    let total = MAX - remaining;
    space(root, total)?;
    remaining = MAX;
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
        let mut len = 0;
        let mut buf = [0u8; 65536];
        loop {
            if let Some(j) = job {
                j.update("verifying", total - remaining - size + len, total)?;
            }
            let got = item.read(&mut buf)?;
            if got == 0 {
                break;
            }
            len += got as u64;
            check(len <= size, "SIZE")?;
            target.write_all(&buf[..got])?;
        }
        check(len == size, "SIZE")?;
        target.sync_all()?;
    }
    let m: Manifest = serde_json::from_slice(&fs::read(dir.path().join("manifest.json"))?)?;
    check(
        (1..=MIGRATIONS.len()).contains(&m.schema) && seen.contains(DB),
        "SCHEMA",
    )?;
    check(
        m.created > 0
            && Utc.timestamp_millis_opt(m.created).single().is_some()
            && m.app.split('.').count() == 3
            && m.app
                .split('.')
                .all(|v| !v.is_empty() && v.bytes().all(|x| x.is_ascii_digit()))
            && m.workspace
                .as_deref()
                .is_none_or(|v| matches!(v, "demo" | "production")),
        "MANIFEST",
    )?;
    if let Some(tz) = &m.timezone {
        zone(&json!(tz))?;
    }
    seen.remove("manifest.json");
    for f in &m.files {
        check(seen.remove(&f.path), "MANIFEST")?;
        let (digest, size) = fingerprint(&dir.path().join(&f.path))?;
        check(digest == f.sha256 && size == f.size, "HASH")?;
    }
    check(seen.is_empty(), "MANIFEST")?;
    let mut preview = inspect(dir.path(), &m.files, m.schema)?;
    if let Some(ref expected) = m.counts {
        check(preview["counts"] == *expected, "COUNTS")?;
    }
    // Only the staging copy may be upgraded. Check the original schema before running SQL.
    if upgrade && m.schema < MIGRATIONS.len() {
        fs::create_dir(dir.path().join("backups"))?;
        let mut db = Db::open(dir.path().join(DB))?;
        persistence::upgrade_staged(&mut db, dir.path())?;
        db.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        drop(db);
        preview = inspect(dir.path(), &m.files, MIGRATIONS.len())?;
    }
    preview["source_schema"] = json!(m.schema);
    preview["created"] = json!(m.created);
    preview["app"] = json!(m.app);
    preview["schema"] = json!(if upgrade { MIGRATIONS.len() } else { m.schema });
    preview["workspace"] = json!(m.workspace);
    preview["timezone"] = json!(m.timezone);
    preview["archive_sha256"] = json!(fingerprint(path)?.0);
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
    application::files::checked_local(&prior, true)?;
    for sub in ["database", "attachments"] {
        if prior.join(sub).try_exists()? {
            application::files::checked_local(&prior.join(sub), true)?;
        }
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
pub(crate) fn owned_archive(name: &str) -> bool {
    if let Some(id) = name
        .strip_prefix("pre-migration-")
        .and_then(|x| x.strip_suffix(".sqlite"))
    {
        return Uuid::parse_str(id).is_ok();
    }
    let Some((stamp, rest)) = name.split_once('-') else {
        return false;
    };
    stamp.parse::<i64>().is_ok()
        && [
            "manual",
            "daily",
            "before-reset",
            "before-restore",
            "import",
            "pre-migration",
        ]
        .iter()
        .any(|kind| {
            rest.strip_prefix(&format!("{kind}-"))
                .and_then(|x| x.strip_suffix(".zip"))
                .is_some_and(|x| Uuid::parse_str(x).is_ok())
        })
}
fn file_id(name: &str) -> bool {
    name.ends_with(".zip")
        && name.len() < 110
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-_".contains(&b))
        && name.matches('.').count() == 1
}
pub(crate) fn preserve_before_upgrade(db: &Db, root: &Path, version: usize) -> R<()> {
    let control = BackupControl::default();
    let job = control.begin()?;
    create_archive(
        db,
        root,
        version,
        "pre-migration",
        Utc::now().timestamp_millis(),
        &job,
    )?;
    Ok(())
}
fn create_archive(db: &Db, root: &Path, version: usize, kind: &str, now: i64, job: &Job) -> R<V> {
    let dir = root.join("backups");
    application::files::checked_local(&dir, true)?;
    // The desktop coordinator serializes AXIOM mutations. Pin a read transaction
    // for counts, paths and sqlite3_backup so an unrelated outstanding WAL writer
    // neither leaks an uncommitted edit nor prevents a committed snapshot.
    job.update("snapshot", 0, 0)?;
    let database = root.join(DB);
    checked_path(&database)?;
    let reader = db.unchecked_transaction()?;
    check(
        scalar(&reader, "SELECT count(*) FROM devices")? == 1,
        "DEVICE",
    )?;
    let mut total = (scalar(&reader, "PRAGMA page_count")? as u64)
        .saturating_mul(scalar(&reader, "PRAGMA page_size")? as u64);
    let tmp = tempfile::Builder::new()
        .prefix("snapshot-")
        .tempdir_in(&dir)?;
    let snap = tmp.path().join("main.sqlite");
    let mut source = vec![(DB.to_owned(), snap.clone())];
    for r in rows(
        &reader,
        "SELECT DISTINCT relative_path FROM attachments WHERE managed=1 AND deleted_at_ms IS NULL ORDER BY relative_path",
        &[],
    )? {
        let name = format!("attachments/{}", s(&r["relative_path"]));
        check(allowed(&name), "PATH")?;
        let path = root.join(&name);
        checked_path(&path)?;
        total = total.saturating_add(path.metadata()?.len());
        source.push((name, path));
    }
    check(total < MAX && source.len() < LIMIT, "LIMIT")?;
    space(
        root,
        total
            .saturating_mul(2)
            .saturating_add(database.metadata()?.len()),
    )?;
    let prefs: V = serde_json::from_str(
        &reader
            .query_row(
                "SELECT value_json FROM settings WHERE key='user'",
                [],
                |r| r.get::<_, String>(0),
            )
            .optional()?
            .unwrap_or_else(|| "{}".into()),
    )?;
    let timezone = zone(&prefs["timezone"])
        .unwrap_or(chrono_tz::UTC)
        .to_string();
    let record_counts = counts(&reader)?;
    job.snapshot(&reader, &snap)?;
    let mut temp = tempfile::Builder::new()
        .prefix("packing-")
        .tempfile_in(&dir)?;
    let mut writer = ZipWriter::new(temp.as_file_mut());
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut files = Vec::new();
    let mut done = 0u64;
    let mut buffer = [0u8; 65536];
    for (path, local) in source {
        checked_path(&local)?;
        writer.start_file(&path, opts)?;
        let mut input = fs::File::open(local)?;
        let mut digest = Sha256::new();
        let mut size = 0;
        loop {
            job.update("packing", done, total)?;
            let got = input.read(&mut buffer)?;
            if got == 0 {
                break;
            }
            size += got as u64;
            done += got as u64;
            check(done < MAX, "LIMIT")?;
            digest.update(&buffer[..got]);
            writer.write_all(&buffer[..got])?;
        }
        files.push(Entry {
            path,
            size,
            sha256: format!("{:x}", digest.finalize()),
        });
    }
    writer.start_file("manifest.json", opts)?;
    let workspace = if root.ends_with("demo") {
        "demo"
    } else {
        "production"
    };
    writer.write_all(&serde_json::to_vec(&Manifest {
        schema: version,
        app: env!("CARGO_PKG_VERSION").to_owned(),
        created: now,
        workspace: Some(workspace.into()),
        timezone: Some(timezone),
        files,
        counts: Some(record_counts),
    })?)?;
    writer.finish()?.sync_all()?;
    reader.commit()?;
    drop(tmp);
    let (_, mut result) = stage(root, temp.path(), Some(job), false)?;
    let name = format!("{now}-{kind}-{}.zip", uid());
    job.update("finalizing", 1, 1)?;
    temp.persist_noclobber(dir.join(&name))
        .map_err(|_| err("IO"))?;
    result["name"] = json!(name);
    Ok(result)
}

impl App {
    pub fn backups(&self) -> R<Vec<V>> {
        let mut result = vec![];
        for entry in fs::read_dir(self.root.join("backups"))? {
            let e = entry?;
            let name = e.file_name().to_string_lossy().to_string();
            if !owned_archive(&name) || !file_id(&name) || !e.file_type()?.is_file() {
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
        self.backup_at(kind, Utc::now().timestamp_millis())
    }
    fn backup_at(&self, kind: &str, now: i64) -> R<V> {
        let job = self.control.begin()?;
        create_archive(&self.db, &self.root, MIGRATIONS.len(), kind, now, &job)
    }
    pub fn verify(&self, name: &str) -> R<V> {
        Ok(stage(&self.root, &self.archive_path(name)?, None, true)?.1)
    }
    pub fn import_archive(&self, path: &Path) -> R<V> {
        checked_path(path)?;
        let length = path.metadata()?.len();
        check(length <= MAX, "LIMIT")?;
        space(&self.root, length)?;
        let mut temp = tempfile::NamedTempFile::new_in(self.root.join("backups"))?;
        let size = std::io::copy(&mut fs::File::open(path)?.take(MAX + 1), &mut temp)?;
        check(size <= MAX, "LIMIT")?;
        temp.as_file().sync_all()?;
        let (_, mut result) = stage(&self.root, temp.path(), None, true)?;
        check(
            result["workspace"].is_null()
                || result["workspace"] == if self.demo { "demo" } else { "production" },
            "WORKSPACE",
        )?;
        let name = format!("{}-import-{}.zip", Utc::now().timestamp_millis(), uid());
        temp.persist_noclobber(self.archive_path(&name)?)
            .map_err(|_| err("IO"))?;
        result["name"] = json!(name);
        Ok(result)
    }
    pub fn export_archive(&self, name: &str, to: &Path) -> R<()> {
        let info = self.verify(name)?;
        let parent = to.parent().ok_or(err("PATH"))?;
        application::files::checked_local(parent, true)?;
        space(parent, self.archive_path(name)?.metadata()?.len())?;
        let mut tmp = tempfile::NamedTempFile::new_in(to.parent().ok_or(err("PATH"))?)?;
        std::io::copy(&mut fs::File::open(self.archive_path(name)?)?, &mut tmp)?;
        tmp.as_file().sync_all()?;
        check(fingerprint(tmp.path())?.0 == info["archive_sha256"], "HASH")?;
        tmp.persist_noclobber(to).map_err(|_| err("EXISTS"))?;
        Ok(())
    }
    pub fn replace(&mut self, name: Option<&str>, confirm: &str, rev: i64) -> R<V> {
        self.replace_selected(name, confirm, rev, None)
    }
    pub(crate) fn replace_selected(
        &mut self,
        name: Option<&str>,
        confirm: &str,
        rev: i64,
        expected: Option<&str>,
    ) -> R<V> {
        check(!self.is_active()?, "ACTIVE")?;
        check(rev == revision(&self.db)?, "STALE")?;
        // Never retire user files accidentally placed alongside application files.
        for folder in ["attachments", "database"] {
            let path = self.root.join(folder);
            application::files::checked_local(&path, true)?;
            self.protect_external(&path)?;
            for file in fs::read_dir(path)? {
                let file = file?;
                let name = file.file_name().to_string_lossy().to_string();
                checked_path(&file.path())?;
                if folder == "database" {
                    check(
                        matches!(
                            name.as_str(),
                            "main.sqlite"
                                | "main.sqlite-wal"
                                | "main.sqlite-shm"
                                | "main.sqlite-journal"
                        ),
                        "UNOWNED",
                    )?;
                } else {
                    check(
                        allowed(&format!("attachments/{name}"))
                            && name.starts_with(&fingerprint(&file.path())?.0),
                        "UNOWNED",
                    )?;
                }
            }
        }
        let dir = match name {
            Some(name) => {
                check(confirm == "RESTORE", "CONFIRM")?;
                let (stage, info) = stage(&self.root, &self.archive_path(name)?, None, true)?;
                check(
                    expected.is_none_or(|digest| info["archive_sha256"] == digest),
                    "STALE",
                )?;
                check(
                    info["workspace"].is_null()
                        || info["workspace"] == if self.demo { "demo" } else { "production" },
                    "WORKSPACE",
                )?;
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
        check(revision(&self.db)? == rev, "STALE")?;
        let original_device: String = self
            .db
            .query_row("SELECT id FROM devices", [], |r| r.get(0))?;
        // Remember issued numbers outside the replaceable SQLite file, including
        // across a reset followed by restoration of an older device.
        let mut issued = self.status_marker("sequence")?;
        if issued.is_null() {
            issued = json!({});
        }
        check(issued.is_object(), "DEVICE")?;
        issued[&original_device] = json!(rev.max(n(&issued[&original_device])));
        self.write_marker("sequence", issued.clone())?;
        let busy = scalar(&self.db, "PRAGMA wal_checkpoint(TRUNCATE)")?;
        check(busy == 0, "BUSY")?;
        self.db = Db::open_in_memory()?;
        let prior = self.root.join("rollback");
        let swap = (|| -> R<(Db, V)> {
            fs::create_dir(&prior)?;
            for part in ["database", "attachments"] {
                move_directory(self.root.join(part), prior.join(part))?;
                move_directory(dir.path().join(part), self.root.join(part))?;
            }
            let mut db = Db::open(self.root.join(DB))?;
            migrate(&mut db, &self.root)?;
            health(&db)?;
            verify_managed(&db, &self.root)?;
            let tx = db.transaction()?;
            // An older snapshot must not reuse a sequence already issued on this device.
            let restored_device: String =
                tx.query_row("SELECT id FROM devices", [], |r| r.get(0))?;
            if let Some(high) = issued[&restored_device].as_i64() {
                tx.execute("INSERT INTO sqlite_sequence(name,seq) SELECT 'sync_events',? WHERE NOT EXISTS(SELECT 1 FROM sqlite_sequence WHERE name='sync_events')",[high])?;
                tx.execute(
                    "UPDATE sqlite_sequence SET seq=max(seq,?) WHERE name='sync_events'",
                    [high],
                )?;
            }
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
            let verified = health(&db)?;
            move_directory(&prior, dir.path().join("previous"))?;
            Ok((db, verified))
        })();
        match swap {
            Ok((db, verified)) => {
                self.db = db;
                self.clock = None;
                Ok(verified)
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
            application::files::checked_local(p, true)?;
            let d = fs::canonicalize(p)?;
            check(
                !d.starts_with(fs::canonicalize(self.root.parent().ok_or(err("PATH"))?)?),
                "PATH",
            )?;
            Some(p.to_owned())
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
        checked_path(&file)?;
        let configured: Option<std::path::PathBuf> = serde_json::from_slice(&fs::read(file)?)?;
        #[cfg(windows)]
        if let Some(p) = &configured {
            // Older builds persisted canonical verbatim drive paths.
            if let Some(local) = p.to_string_lossy().strip_prefix(r"\\?\") {
                let path = Path::new(local);
                check(
                    path.is_absolute()
                        && matches!(path.components().next(),Some(std::path::Component::Prefix(v)) if matches!(v.kind(),std::path::Prefix::Disk(_))),
                    "PATH",
                )?;
                return Ok(Some(path.to_owned()));
            }
        }
        Ok(configured)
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
        self.archive_path(name)?;
        let Some(dir) = self.mirror()? else {
            return Ok(());
        };
        let target = dir.join(name);
        application::files::checked_local(&dir, true)?;
        check(
            !fs::canonicalize(&dir)?
                .starts_with(fs::canonicalize(self.root.parent().ok_or(err("PATH"))?)?),
            "PATH",
        )?;
        let receipt = json!({"path":target,"bytes":self.archive_path(name)?.metadata()?.len(),"modified":target.metadata().ok().and_then(|m|m.modified().ok()).and_then(|t|t.duration_since(std::time::UNIX_EPOCH).ok()).map(|x|x.as_millis() as u64)});
        let marker = self.root.join("config/mirrored.json");
        if fs::read(marker)
            .ok()
            .and_then(|b| serde_json::from_slice::<V>(&b).ok())
            .as_ref()
            == Some(&receipt)
            && checked_path(&target).is_ok()
            && target
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && json!(m.len()) == receipt["bytes"])
        {
            return Ok(());
        }

        if target.try_exists()? {
            checked_path(&target)?;
            check(
                target.symlink_metadata()?.is_file()
                    && fingerprint(&target)? == fingerprint(&self.archive_path(name)?)?,
                "EXISTS",
            )?;
        } else {
            self.export_archive(name, &target)?;
        }
        let mut receipt = receipt;
        receipt["modified"] = json!(
            target
                .metadata()?
                .modified()?
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|_| err("DATE"))?
                .as_millis() as u64
        );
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
