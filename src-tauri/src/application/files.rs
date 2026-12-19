use super::*;
use std::io::{Read, Write};
fn owner_column(owner: &str) -> R<&'static str> {
    match owner {
        "resources" => Ok("resource_id"),
        "projects" => Ok("project_id"),
        "assessments" => Ok("assessment_id"),
        "language_skills" => Ok("skill_id"),
        "language_records" => Ok("language_record_id"),
        "study_sessions" => Ok("session_id"),
        _ => Err(err("TABLE")),
    }
}
pub(crate) fn checked_path(path: &Path) -> R<()> {
    checked_local(path, false)
}
pub(crate) fn checked_local(path: &Path, folder: bool) -> R<()> {
    check(
        path.is_absolute() && !path.to_string_lossy().starts_with("\\\\"),
        "PATH",
    )?;
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        check(
            matches!(path.components().next(),Some(Component::Prefix(v)) if matches!(v.kind(),Prefix::Disk(_)))
                && !path.components().any(
                    |p| matches!(p,Component::Normal(name) if name.to_string_lossy().contains(':')),
                ),
            "PATH",
        )?;
    }
    for p in path.ancestors() {
        let m = p.symlink_metadata()?;
        check(!m.is_symlink(), "PATH")?;
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            check(m.file_attributes() & 1024 == 0, "PATH")?;
        }
    }
    check(
        if folder {
            path.is_dir()
        } else {
            path.is_file()
        },
        "FILE",
    )
}
pub(crate) fn fingerprint(path: &Path) -> R<(String, u64)> {
    let mut f = fs::File::open(path)?;
    let mut h = Sha256::new();
    let len = std::io::copy(&mut f, &mut h)?;
    Ok((format!("{:x}", h.finalize()), len))
}
impl App {
    pub fn owner_files(&self, owner: &str, id: &str) -> R<V> {
        let column = owner_column(owner)?;
        let mut list = rows(
            &self.db,
            &format!(
                "SELECT id,original_name,managed,mime,size_bytes,sha256 FROM attachments WHERE {column}=? AND deleted_at_ms IS NULL ORDER BY created_at_ms,id"
            ),
            &[json!(id)],
        )?;
        for item in &mut list {
            item["available"] = json!(self.resource_target(s(&item["id"]), true).is_ok());
        }
        Ok(json!(list))
    }
    pub fn collect_managed(&mut self, rev: i64, confirm: bool) -> R<V> {
        check(confirm, "CONFIRM")?;
        let tx = self
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        check(revision(&tx)? == rev, "STALE")?;
        let dir = self.root.join("attachments");
        checked_local(&dir, true)?;
        let mut removed = 0;
        for item in fs::read_dir(&dir)? {
            let entry = item?;
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            if !crate::backup::allowed(&format!("attachments/{name}")) {
                continue;
            }
            let path = entry.path();
            checked_path(&path)?;
            // Only collect detached copies AXIOM owns, never unknown or linked files.
            let eligible:bool=tx.query_row("SELECT (EXISTS(SELECT 1 FROM attachments WHERE managed=1 AND relative_path=?1 AND deleted_at_ms IS NOT NULL) OR EXISTS(SELECT 1 FROM sync_events WHERE entity_type='attachments' AND operation='delete' AND json_extract(payload_json,'$.managed_blob')=?1)) AND NOT EXISTS(SELECT 1 FROM attachments WHERE (relative_path=?1 AND deleted_at_ms IS NULL) OR external_path=?2 COLLATE NOCASE)",rusqlite::params![name,path.to_str().ok_or(err("PATH"))?],|r|r.get(0))?;
            if eligible && name.starts_with(&fingerprint(&path)?.0) {
                fs::remove_file(path)?;
                removed += 1;
            }
        }
        tx.commit()?;
        Ok(json!({"removed":removed}))
    }
    /// Only callable with a path returned by the native file picker.
    pub fn attach(&mut self, id: &str, path: &Path, managed: bool, rev: i64) -> R<V> {
        self.attach_to("resources", id, path, managed, rev)
    }
    pub fn attach_to(
        &mut self,
        owner: &str,
        id: &str,
        path: &Path,
        managed: bool,
        rev: i64,
    ) -> R<V> {
        self.store_file(owner, id, path, managed, rev, false)
    }
    pub fn repair_copy(&mut self, id: &str, path: &Path, rev: i64) -> R<V> {
        self.store_file("resources", id, path, true, rev, true)
    }
    pub fn relink(&mut self, id: &str, path: &Path, rev: i64) -> R<V> {
        self.store_file("resources", id, path, false, rev, true)
    }
    fn store_file(
        &mut self,
        owner: &str,
        id: &str,
        path: &Path,
        managed: bool,
        rev: i64,
        relink: bool,
    ) -> R<V> {
        check(revision(&self.db)? == rev, "STALE")?;
        let old = if relink {
            let row=rows(&self.db,"SELECT id,resource_id,managed,mime,sha256,relative_path FROM attachments WHERE id=? AND deleted_at_ms IS NULL",&[json!(id)])?.pop().ok_or(err("MISSING"))?;
            check(row["managed"] == json!(i64::from(managed)), "FILE")?;
            row
        } else {
            V::Null
        };
        let col = owner_column(owner)?;
        let folder = if relink {
            old["mime"] == "inode/directory"
        } else {
            owner == "projects" && path.is_dir()
        };
        check(!folder || !managed, "FILE_TYPE")?;
        checked_local(path, folder)?;
        let tx = self
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        check(revision(&tx)? == rev, "STALE")?;
        let owner_id = if relink {
            &old["resource_id"]
        } else {
            &json!(id)
        };
        check(
            !rows(
                &tx,
                &format!("SELECT id FROM {owner} WHERE id=? AND deleted_at_ms IS NULL"),
                std::slice::from_ref(owner_id),
            )?
            .is_empty(),
            "MISSING",
        )?;
        let filename = path
            .file_name()
            .and_then(|x| x.to_str())
            .ok_or(err("FILE"))?;
        let ext = path
            .extension()
            .and_then(|x| x.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        check(
            !filename.chars().any(char::is_control) && !filename.contains(['/', '\\', ':']),
            "PATH",
        )?;
        let mime = if folder {
            "inode/directory"
        } else {
            match ext.as_str() {
                "pdf" => "application/pdf",
                "jpg" | "jpeg" => "image/jpeg",
                "png" => "image/png",
                "txt" => "text/plain",
                "mp3" => "audio/mpeg",
                "mp4" => "video/mp4",
                "wav" => "audio/wav",
                _ => return Err(err("FILE_TYPE")),
            }
        };
        check(!relink || old["mime"] == mime, "FILE_TYPE")?;
        check(path.to_str().is_some(), "PATH")?;
        let dir = self.root.join("attachments");
        checked_local(&dir, true)?;
        check(
            managed || {
                let canonical = path.canonicalize()?;
                let parent = self.root.parent().ok_or(err("PATH"))?.canonicalize()?;
                !["production", "demo"]
                    .iter()
                    .any(|workspace| canonical.starts_with(parent.join(workspace)))
            },
            "PATH",
        )?;
        let mut staged = None;
        let (digest, len, relative) = if managed {
            let mut tmp = tempfile::NamedTempFile::new_in(&dir)?;
            let len = std::io::copy(&mut fs::File::open(path)?.take(536870913), &mut tmp)?;
            check(len <= 536870912, "LIMIT")?;
            tmp.flush()?;
            tmp.as_file().sync_all()?;
            let sha = fingerprint(tmp.path())?.0;
            check(fingerprint(path)? == (sha.clone(), len), "HASH")?;
            let name = format!("{sha}.{ext}");
            if relink {
                check(old["sha256"] == sha && old["relative_path"] == name, "HASH")?;
            }
            let dest = dir.join(&name);
            if dest.exists() {
                checked_path(&dest)?;
                if fingerprint(&dest)?.0 != sha {
                    check(relink, "HASH")?;
                    staged = Some((tmp, dest, true));
                }
            } else {
                staged = Some((tmp, dest, false));
            }
            (Some(sha), len, Some(name))
        } else {
            (None, if folder { 0 } else { path.metadata()?.len() }, None)
        };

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
        let resource = if !relink && owner != "resources" {
            a.put(
                "resources",
                &V::Null,
                json!({"title":filename,"kind":"file"}),
                "AttachmentResource",
            )?
        } else {
            owner_id.clone()
        };
        let mut data = json!({"resource_id":resource,"original_name":filename,"managed":managed as i64,"mime":mime,"size_bytes":len,"relative_path":relative,"sha256":digest,"external_path":if managed{None}else{path.to_str()}});
        if !relink {
            data[col] = json!(id);
        }
        let saved = a.put(
            "attachments",
            &old["id"],
            data,
            if relink {
                "AttachmentRelinked"
            } else {
                "AttachmentAdded"
            },
        )?;
        // All DB writes have passed. A failed publication rolls that transaction back.
        if let Some((tmp, dest, repair)) = staged {
            if repair {
                tmp.persist(dest).map_err(|_| err("IO"))?;
            } else {
                tmp.persist_noclobber(dest).map_err(|_| err("IO"))?;
            }
        }
        tx.commit()?;
        Ok(saved)
    }
    pub fn resource_target(&self, id: &str, attachment: bool) -> R<String> {
        if !attachment {
            let uri = self.db.query_row(
                "select uri from resources where id=? and deleted_at_ms IS NULL",
                [id],
                |r| r.get::<_, String>(0),
            )?;
            plans::valid_uri(&json!(uri))?;
            return Ok(uri);
        }
        let row = rows(
            &self.db,
            "SELECT * FROM attachments WHERE id=? AND deleted_at_ms IS NULL",
            &[json!(id)],
        )?
        .pop()
        .ok_or(err("MISSING"))?;
        let path = if row["managed"] == 1 {
            let name = s(&row["relative_path"]);
            check(
                name.len() >= 67
                    && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.')
                    && name.starts_with(s(&row["sha256"])),
                "PATH",
            )?;
            let file = self.root.join("attachments").join(name);
            checked_path(&file)?;
            check(fingerprint(&file)?.0 == row["sha256"], "HASH")?;
            file
        } else {
            PathBuf::from(s(&row["external_path"]))
        };
        if row["mime"] == "inode/directory" {
            check(row["managed"] == 0 && row["project_id"].is_string(), "PATH")?;
            checked_local(&path, true)?;
            return Ok(path.to_string_lossy().into_owned());
        }
        checked_path(&path)?;
        check(
            matches!(
                path.extension()
                    .and_then(|x| x.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase()
                    .as_str(),
                "pdf" | "txt" | "png" | "jpg" | "jpeg" | "mp3" | "wav" | "mp4"
            ),
            "FILE_TYPE",
        )?;
        Ok(path.to_string_lossy().into_owned())
    }
}
