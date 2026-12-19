use super::*;
use chrono::NaiveDate;
use std::collections::BTreeSet;

fn daily_stamp(name: &str) -> Option<i64> {
    let (stamp, id) = name.strip_suffix(".zip")?.split_once("-daily-")?;
    let uuid = Uuid::parse_str(id).ok()?;
    if uuid.to_string() != id {
        return None;
    }
    stamp.parse().ok()
}
// Each tier chooses the newest available representative independently.
// An archive can cover all three tiers, even across an ISO year boundary.
fn expired(
    mut archives: Vec<(i64, String, NaiveDate)>,
    caps: [usize; 3],
    newest: &str,
) -> Vec<String> {
    archives.sort_by(|a, b| b.cmp(a));
    let mut days = BTreeSet::new();
    let mut weeks = BTreeSet::new();
    let mut months = BTreeSet::new();
    archives
        .into_iter()
        .filter_map(|(_, name, date)| {
            let day = days.len() < caps[0] && days.insert(date);
            let week = weeks.len() < caps[1] && weeks.insert(date.iso_week());
            let month = months.len() < caps[2] && months.insert((date.year(), date.month()));
            (!day && !week && !month && name != newest).then_some(name)
        })
        .collect()
}
impl App {
    pub(super) fn status_marker(&self, key: &str) -> R<V> {
        let file = self.root.join("config").join(format!("{key}.json"));
        if !file.try_exists()? {
            return Ok(V::Null);
        }
        checked_path(&file)?;
        Ok(serde_json::from_slice(&fs::read(file)?)?)
    }
    fn copy_pending(&self, status: &mut V) -> R<()> {
        if self.mirror()?.is_none() {
            return Ok(());
        }
        let name = s(&status["name"]).to_owned();
        self.copy_daily(&name)?;
        if !status["pending"].is_null() {
            let pending = list(&status["pending"]).to_vec();
            for previous in &pending {
                if previous != &name {
                    self.copy_daily(s(previous))?;
                }
            }
            if !pending.is_empty() {
                status["pending"] = json!([]);
                self.write_marker("automatic", status.clone())?;
            }
        }
        Ok(())
    }
    pub fn retry_mirror(&self) -> R<V> {
        let mut marker = self.status_marker("automatic")?;
        check(
            marker["name"].is_string() && self.mirror()?.is_some(),
            "MISSING",
        )?;
        self.verify(s(&marker["name"]))?;
        self.copy_pending(&mut marker)?;
        Ok(marker["name"].clone())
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
        let tz = zone(&prefs["timezone"]).unwrap_or(chrono_tz::UTC);
        let local = tz
            .timestamp_millis_opt(now)
            .single()
            .ok_or(err("DATE"))?
            .date_naive();
        let device: String = self
            .db
            .query_row("SELECT id FROM devices", [], |r| r.get(0))?;
        let mut status = self.status_marker("automatic").unwrap_or_default();
        if status["name"].is_string()
            && status["device"] == device
            && (status["date"] == local.to_string() || status["revision"] == rev)
        {
            let file = self.archive_path(s(&status["name"]))?;
            if checked_path(&file).is_ok()
                && status["bytes"] == file.metadata()?.len()
                && status["modified"] == modified(&file)?
            {
                return self.copy_pending(&mut status);
            }
        }
        let archive = self.backup_at("daily", now)?;
        let name = s(&archive["name"]);
        let file = self.archive_path(name)?;
        let mut pending = vec![];
        if self.mirror()?.is_some() {
            pending.extend(
                list(&status["pending"])
                    .iter()
                    .filter(|n| self.archive_path(s(n)).is_ok_and(|f| f.is_file()))
                    .cloned(),
            );
            pending.push(json!(name));
        }
        let mut known = status["verified"].as_object().cloned().unwrap_or_default();
        known.insert(
            name.into(),
            json!({"date":local,"sha256":archive["archive_sha256"]}),
        );
        let mut marker = json!({"date":local,"device":device,"revision":archive["revision"],"name":name,"bytes":file.metadata()?.len(),"modified":modified(&file)?,"pending":pending,"verified":known});
        self.write_marker("automatic", marker.clone())?;
        // Pending secondary copies survive drive disconnection and retention.
        let secondary = self.copy_pending(&mut marker);
        let cap = |k: &str, d: i64| prefs[k].as_i64().unwrap_or(d).clamp(1, 365) as usize;
        let caps = [
            cap("keep_days", 7),
            cap("keep_weeks", 4),
            cap("keep_months", 3),
        ];
        let mut archives = Vec::new();
        for f in self.backups()? {
            let file = s(&f["name"]);
            let Some(t) = daily_stamp(file) else { continue };
            let Some(d) = marker["verified"][file]["date"]
                .as_str()
                .and_then(|v| v.parse::<NaiveDate>().ok())
            else {
                continue;
            };
            archives.push((t, file.to_owned(), d));
        }
        for candidate in expired(archives, caps, name) {
            if list(&marker["pending"]).iter().any(|x| x == &candidate) {
                continue;
            }
            let path = self.archive_path(&candidate)?;
            if checked_path(&path).is_ok()
                && marker["verified"][&candidate]["sha256"] == fingerprint(&path)?.0
            {
                fs::remove_file(path)?;
                marker["verified"]
                    .as_object_mut()
                    .unwrap()
                    .remove(&candidate);
            }
        }
        self.write_marker("automatic", marker)?;
        secondary
    }
    pub fn destination(&self) -> R<V> {
        let path = self.mirror()?;
        let online = path
            .as_deref()
            .is_some_and(|p| application::files::checked_local(p, true).is_ok());
        let same = if online {
            path.as_deref().and_then(|p| same_volume(p, &self.root))
        } else {
            None
        };
        let m = self.status_marker("automatic")?;
        Ok(
            json!({"path":path,"same_volume":same,"online":online,"last_daily":m["name"],"pending":list(&m["pending"]).len()}),
        )
    }
}
fn modified(file: &Path) -> R<V> {
    Ok(json!(
        file.metadata()?
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| err("DATE"))?
            .as_nanos()
            .to_string()
    ))
}
#[cfg(unix)]
fn same_volume(a: &Path, b: &Path) -> Option<bool> {
    use std::os::unix::fs::MetadataExt;
    Some(a.metadata().ok()?.dev() == b.metadata().ok()?.dev())
}
#[cfg(windows)]
fn same_volume(a: &Path, b: &Path) -> Option<bool> {
    let drive = |p: &Path| {
        fs::canonicalize(p)
            .ok()?
            .components()
            .next()
            .map(|v| v.as_os_str().to_string_lossy().to_ascii_lowercase())
    };
    Some(drive(a)? == drive(b)?)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn qa71_a_sparse_retention() {
        let start = Date::from_ymd_opt(2023, 11, 1).unwrap();
        let mut files = vec![];
        for i in 0..=120 {
            let d = start + Duration::days(i);
            if d.day() == 28 || d.day() == 27 {
                continue;
            }
            files.push((i, d.to_string(), d));
        }
        let e = expired(files.clone(), [7, 4, 3], "2024-02-29");
        let kept: Vec<_> = files
            .iter()
            .filter(|(_, name, _)| !e.contains(name))
            .map(|(_, name, _)| name.as_str())
            .collect();
        assert_eq!(
            kept,
            vec![
                "2023-12-31",
                "2024-01-31",
                "2024-02-11",
                "2024-02-18",
                "2024-02-21",
                "2024-02-22",
                "2024-02-23",
                "2024-02-24",
                "2024-02-25",
                "2024-02-26",
                "2024-02-29"
            ]
        );
        assert!(!expired(files, [1, 1, 1], "2023-11-02").contains(&"2023-11-02".into()));
    }
}

#[cfg(test)]
#[test]
fn qa71_a_verified_pruning_and_local_midnight() {
    let root = tempfile::tempdir().unwrap();
    let mut app = App::open(root.path(), false).unwrap();
    let mut now = Utc
        .with_ymd_and_hms(2024, 2, 29, 20, 29, 0)
        .single()
        .unwrap()
        .timestamp_millis();
    let update = |app: &mut App, now: i64| {
        app.at(Request{op:"settings".into(),payload:json!({"timezone":"Asia/Tehran","locale":"fa","keep_days":1,"keep_months":1,"keep_weeks":1,"display_name":now.to_string()}),request_id:Uuid::new_v4(),expected_revision:Some(revision(&app.db).unwrap())},now).unwrap();
    };
    update(&mut app, now);
    app.auto_backup(now).unwrap();
    let first = app.backups().unwrap();
    assert_eq!(first.len(), 1);
    assert_eq!(
        app.status_marker("automatic").unwrap()["date"],
        "2024-02-29"
    );
    now += 120000;
    app.auto_backup(now).unwrap();
    assert_eq!(app.backups().unwrap(), first);
    update(&mut app, now);
    app.auto_backup(now).unwrap();
    let latest = app.backups().unwrap();
    assert_ne!(latest, first);
    assert_eq!(latest.len(), 1);
    assert_eq!(
        app.status_marker("automatic").unwrap()["date"],
        "2024-03-01"
    );
    app.verify(s(&latest[0]["name"])).unwrap();
}
