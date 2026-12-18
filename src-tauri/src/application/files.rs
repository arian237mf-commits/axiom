use super::*;
use std::io::{Read, Write};
pub(crate) fn checked_path(path: &Path) -> R<()> {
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
    check(path.is_file(), "FILE")
}
pub(crate) fn fingerprint(path: &Path) -> R<(String, u64)> {
    let mut f = fs::File::open(path)?;
    let mut h = Sha256::new();
    let len = std::io::copy(&mut f, &mut h)?;
    Ok((format!("{:x}", h.finalize()), len))
}
impl App {
    /// Only callable with a path returned by the native file picker.
    pub fn attach(&mut self, id: &str, path: &Path, managed: bool, rev: i64) -> R<V> {
        self.store_file(id, path, managed, rev, false)
    }
    pub fn repair_copy(&mut self, id: &str, path: &Path, rev: i64) -> R<V> {
        self.store_file(id, path, true, rev, true)
    }
    pub fn relink(&mut self, id: &str, path: &Path, rev: i64) -> R<V> {
        self.store_file(id, path, false, rev, true)
    }
    fn store_file(&mut self, id: &str, path: &Path, managed: bool, rev: i64, relink: bool) -> R<V> {
        check(revision(&self.db)? == rev, "STALE")?;
        let old = if relink {
            let row=rows(&self.db,"SELECT id,resource_id,managed,mime,sha256,relative_path FROM attachments WHERE id=? AND deleted_at_ms IS NULL",&[json!(id)])?.pop().ok_or(err("MISSING"))?;
            check(row["managed"] == json!(i64::from(managed)), "FILE")?;
            row
        } else {
            V::Null
        };
        let resource = if relink { s(&old["resource_id"]) } else { id };
        check(
            !rows(
                &self.db,
                "SELECT id FROM resources WHERE id=? AND deleted_at_ms IS NULL",
                &[json!(resource)],
            )?
            .is_empty(),
            "MISSING",
        )?;
        checked_path(path)?;
        let filename = path
            .file_name()
            .and_then(|x| x.to_str())
            .ok_or(err("FILE"))?;
        let ext = path
            .extension()
            .and_then(|x| x.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let mime = match ext.as_str() {
            "pdf" => "application/pdf",
            "jpg" | "jpeg" => "image/jpeg",
            "png" => "image/png",
            "txt" => "text/plain",
            "mp3" => "audio/mpeg",
            "mp4" => "video/mp4",
            "wav" => "audio/wav",
            _ => return Err(err("FILE_TYPE")),
        };
        check(!relink || old["mime"] == mime, "FILE_TYPE")?;
        check(path.to_str().is_some(), "PATH")?;
        let dir = self.root.join("attachments");
        let (digest, len, relative) = if managed {
            let mut tmp = tempfile::NamedTempFile::new_in(&dir)?;
            let len = std::io::copy(&mut fs::File::open(path)?.take(536870913), &mut tmp)?;
            check(len <= 536870912, "LIMIT")?;
            tmp.flush()?;
            tmp.as_file().sync_all()?;
            let sha = fingerprint(tmp.path())?.0;
            let name = format!("{sha}.{ext}");
            if relink {
                check(old["sha256"] == sha && old["relative_path"] == name, "HASH")?;
            }
            let dest = dir.join(&name);
            if dest.exists() {
                check(fingerprint(&dest)?.0 == sha, "HASH")?;
            } else {
                tmp.persist_noclobber(dest).map_err(|_| err("IO"))?;
            }
            (Some(sha), len, Some(name))
        } else {
            (None, path.metadata()?.len(), None)
        };
        let tx = self.db.transaction()?;
        check(revision(&tx)? == rev, "STALE")?;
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
        let saved=a.put("attachments",&old["id"],json!({"resource_id":resource,"original_name":filename,"managed":managed as i64,"mime":mime,"size_bytes":len,"relative_path":relative,"sha256":digest,"external_path":if managed{None}else{path.to_str()}}),if relink{"AttachmentRelinked"}else{"AttachmentAdded"})?;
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
