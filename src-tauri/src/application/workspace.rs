use super::*;
use files::{checked_local, checked_path};
use std::collections::BTreeMap;

fn size(path: &Path) -> R<u64> {
    if !path.try_exists()? {
        return Ok(0);
    }
    checked_path(path)?;
    Ok(path.metadata()?.len())
}
fn tree(path: &Path) -> R<u64> {
    checked_local(path, true)?;
    let mut bytes = 0;
    for item in fs::read_dir(path)? {
        let item = item?;
        bytes += if item.file_type()?.is_dir() {
            tree(&item.path())?
        } else {
            size(&item.path())?
        };
    }
    Ok(bytes)
}
impl App {
    pub(crate) fn protect_external(&self, dir: &Path) -> R<()> {
        let base = dir.canonicalize()?;
        for row in rows(
            &self.db,
            "SELECT external_path FROM attachments WHERE managed=0",
            &[],
        )? {
            let path = Path::new(s(&row["external_path"]));
            check(
                !path.starts_with(dir)
                    && !(checked_local(path, false).is_ok()
                        && path.canonicalize()?.starts_with(&base)),
                "UNOWNED",
            )?;
        }
        Ok(())
    }
    pub(crate) fn storage(&self) -> R<V> {
        let db = self.root.join("database/main.sqlite");
        let database = size(&db)?;
        let mut auxiliary = 0;
        for name in ["main.sqlite-wal", "main.sqlite-shm", "main.sqlite-journal"] {
            auxiliary += size(&self.root.join("database").join(name))?;
        }
        let mut archives = 0;
        let mut temporary = 0;
        let mut managed = 0;
        let mut other = 0;
        for (folder, archive) in [("backups", true), ("attachments", false)] {
            let base = self.root.join(folder);
            checked_local(&base, true)?;
            for e in fs::read_dir(base)? {
                let e = e?;
                let name = e.file_name().to_string_lossy().into_owned();
                let bytes = if e.file_type()?.is_dir() {
                    tree(&e.path())?
                } else {
                    size(&e.path())?
                };
                if archive && backup::owned_archive(&name) {
                    archives += bytes;
                } else if !archive && backup::allowed(&format!("attachments/{name}")) {
                    managed += bytes;
                } else if name.starts_with("snapshot-")
                    || name.starts_with("packing-")
                    || name.starts_with(".tmp")
                {
                    temporary += bytes;
                } else {
                    other += bytes;
                }
            }
        }
        for e in fs::read_dir(&self.root)? {
            let e = e?;
            let name = e.file_name().to_string_lossy().into_owned();
            if e.file_type()?.is_dir()
                && ["interrupted-", "restore-", ".tmp"]
                    .iter()
                    .any(|prefix| name.starts_with(prefix))
            {
                temporary += tree(&e.path())?;
            }
        }
        let mut missing = vec![];
        let mut linked = 0;
        let mut refs = 0;
        let mut available = HashMap::new();
        for row in rows(
            &self.db,
            "SELECT id,managed,relative_path,external_path,size_bytes,original_name,resource_id,project_id,assessment_id,session_id,skill_id,language_record_id FROM attachments WHERE deleted_at_ms IS NULL ORDER BY id",
            &[],
        )? {
            let ok = if row["managed"] == 1 {
                refs += 1;
                let relative = format!("attachments/{}", s(&row["relative_path"]));
                *available.entry(relative.clone()).or_insert_with(|| {
                    let p = self.root.join(&relative);
                    backup::allowed(&relative)
                        && checked_path(&p).is_ok()
                        && p.metadata().is_ok_and(|m| row["size_bytes"] == m.len())
                })
            } else {
                linked += 1;
                let p = Path::new(s(&row["external_path"]));
                checked_local(p, false).is_ok() || checked_local(p, true).is_ok()
            };
            if !ok {
                let mut safe = row;
                safe.as_object_mut().unwrap().remove("external_path");
                missing.push(safe);
            }
        }
        Ok(
            json!({"location":self.root,"database":database,"auxiliary":auxiliary,"managed":managed,"managed_references":refs,"unique_managed":available.len(),"linked":linked,"archives":archives,"temporary":temporary,"other":other,"missing":missing,"total":database+auxiliary+managed+archives+temporary+other,"demo_exists":!self.demo&&self.root.parent().is_some_and(|r|r.join("demo/database/main.sqlite").is_file())}),
        )
    }
    pub(crate) fn remove_demo(&self, confirm: &str, rev: i64) -> R<V> {
        check(!self.demo && confirm == "DELETE DEMO", "CONFIRM")?;
        check(revision(&self.db)? == rev, "STALE")?;
        let parent = self.root.parent().ok_or(err("PATH"))?;
        let dir = parent.join("demo");
        checked_local(&dir, true)?;
        self.protect_external(&dir)?;
        let path = dir.join("database/main.sqlite");
        checked_path(&path)?;
        check(
            fs::canonicalize(&dir)? != fs::canonicalize(&self.root)?,
            "PATH",
        )?;
        let db = Db::open_with_flags(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON;")?;
        check(
            scalar(&db, "SELECT count(*) FROM devices")? == 1
                && scalar(&db, "SELECT count(*) FROM migrations")? == MIGRATIONS.len() as i64,
            "SCHEMA",
        )?;
        check(
            scalar(
                &db,
                "SELECT count(*) FROM focus_sessions WHERE state IN ('running','paused')",
            )? == 0,
            "ACTIVE",
        )?;
        drop(db);
        // Only the dedicated sibling is eligible. Never descend through a junction
        // or delete a user-supplied file mixed into an application directory.
        for e in fs::read_dir(&dir)? {
            let e = e?;
            let folder = e.file_name().to_string_lossy().into_owned();
            check(
                matches!(
                    folder.as_str(),
                    "database" | "attachments" | "backups" | "config" | "exports" | "logs"
                ),
                "UNOWNED",
            )?;
            checked_local(&e.path(), true)?;
            for f in fs::read_dir(e.path())? {
                let f = f?;
                checked_path(&f.path())?;
                let name = f.file_name().to_string_lossy().into_owned();
                let owned = match folder.as_str() {
                    "database" => matches!(
                        name.as_str(),
                        "main.sqlite"
                            | "main.sqlite-shm"
                            | "main.sqlite-wal"
                            | "main.sqlite-journal"
                    ),
                    "config" => matches!(
                        name.as_str(),
                        "sequence.json" | "mirror.json" | "mirrored.json" | "automatic.json"
                    ),
                    "attachments" => {
                        backup::allowed(&format!("attachments/{name}"))
                            && name.starts_with(&files::fingerprint(&f.path())?.0)
                    }
                    "backups" => backup::owned_archive(&name),
                    _ => false,
                };
                check(owned, "UNOWNED")?;
            }
        }
        let retired = parent.join(format!("retired-demo-{}", uid()));
        fs::rename(&dir, &retired)?;
        fs::remove_dir_all(retired)?;
        Ok(json!(true))
    }
}
impl Service<'_> {
    pub(crate) fn dependencies_for(&self, p: &V) -> R<V> {
        let t = s(&p["table"]);
        let id = &p["id"];
        check(CATALOG[t]["internal"] == false && id.is_string(), "TABLE")?;
        let mut references = vec![];
        for (table, spec) in CATALOG.as_object().unwrap() {
            for (col, f) in spec["fields"].as_object().unwrap() {
                if s(&f["kind"]) == format!("@{t}") {
                    for row in self.query(
                        &format!("SELECT id,deleted_at_ms FROM {table} WHERE {col}=? ORDER BY id"),
                        std::slice::from_ref(id),
                    )? {
                        let detachable=table=="attachments"&&col=="resource_id"&&self.one("SELECT id FROM attachments WHERE id=? AND project_id IS NULL AND assessment_id IS NULL AND session_id IS NULL AND skill_id IS NULL AND language_record_id IS NULL",std::slice::from_ref(&row["id"]))?.is_object();
                        references.push(json!({"table":table,"field":col,"id":row["id"],"trashed":row["deleted_at_ms"].is_number(),"detachable":detachable}));
                    }
                }
            }
        }
        let locked = self
            .one(
                "SELECT key FROM plan_keys WHERE row_id=?",
                std::slice::from_ref(id),
            )?
            .is_object();
        Ok(
            json!({"references":references,"locked":locked,"eligible":!locked&&references.iter().all(|v|v["detachable"]==true)}),
        )
    }
    pub(crate) fn portable(&self, p: &V) -> R<V> {
        let journal = p["journal"] == true;
        check(
            p["confirm"] == if journal { "EXPORT PRIVATE" } else { "EXPORT" },
            "CONFIRM",
        )?;
        let mut data = BTreeMap::new();
        for name in CATALOG.as_object().unwrap().keys() {
            if name == "journal_entries" && !journal {
                continue;
            }
            let entries = self.query(&format!("SELECT * FROM {name} ORDER BY id"), &[])?;
            data.insert(name.clone(), entries);
        }
        // Exclude command payloads, audit diffs and receipts from record exports.
        // They can contain private content and belong in verified archives only.
        let report = json!({"kind":"axiom.records","schema":MIGRATIONS.len(),"version":env!("CARGO_PKG_VERSION"),"generated_at_ms":self.now,"timezone":self.tz.to_string(),"journal_included":journal,"managed_bytes_included":false,"records":data,"plan_keys":self.query("SELECT key,kind,row_id FROM plan_keys ORDER BY key",&[])?});
        Ok(V::String(serde_json::to_string(&report)?))
    }
    pub(crate) fn trash_page(&self, p: &V) -> R<V> {
        let sql=CATALOG.as_object().unwrap().iter().filter(|(_,v)|v["internal"]==false).map(|(t,v)|{
 let label=if v["fields"]["title"].is_null()||t=="journal_entries"{"id"}else{"title"};
 format!("SELECT '{t}' entity,id,{label} title,deleted_at_ms FROM {t} WHERE deleted_at_ms IS NOT NULL")
 }).collect::<Vec<_>>().join(" UNION ALL ");
        Ok(json!(self.query(
            &format!("{sql} ORDER BY deleted_at_ms DESC,entity,id LIMIT 100 OFFSET ?"),
            &[json!(n(&p["offset"]).max(0))]
        )?))
    }
}
