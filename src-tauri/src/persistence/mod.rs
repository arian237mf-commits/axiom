use super::*;
pub(crate) static CATALOG: LazyLock<V> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../src/contracts/catalog.json")).unwrap()
});
pub(crate) const MIGRATIONS: [&str; 9] = [
    include_str!("../../migrations/001_base.sql"),
    include_str!("../../migrations/002_indexes.sql"),
    include_str!("../../migrations/003_coverage.sql"),
    include_str!("../../migrations/004_integrity.sql"),
    include_str!("../../migrations/005_problem_attempts.sql"),
    include_str!("../../migrations/006_feedback.sql"),
    include_str!("../../migrations/007_planning.sql"),
    include_str!("../../migrations/008_academic.sql"),
    include_str!("../../migrations/009_feedback_loop.sql"),
];
pub(crate) fn scalar(db: &Db, sql: &str) -> R<i64> {
    Ok(db.query_row(sql, [], |r| r.get(0))?)
}
pub(crate) fn revision(db: &Db) -> R<i64> {
    scalar(db, "SELECT coalesce(max(device_seq),0) FROM sync_events")
}
pub(crate) fn health(db: &Db) -> R<V> {
    check(
        db.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))? == "ok"
            && scalar(db, "SELECT count(*) FROM pragma_foreign_key_check")? == 0,
        "CORRUPT",
    )?;
    Ok(
        json!({"schema":scalar(db,"PRAGMA user_version")?,"integrity":"ok","revision":revision(db)?}),
    )
}
pub(crate) fn migrate(db: &mut Db, root: &Path) -> R<()> {
    migrate_inner(db, root, MIGRATIONS.len(), true)
}
pub(crate) fn upgrade_staged(db: &mut Db, root: &Path) -> R<()> {
    migrate_inner(db, root, MIGRATIONS.len(), false)
}
pub(crate) fn migrate_to(db: &mut Db, root: &Path, target: usize) -> R<()> {
    migrate_inner(db, root, target, false)
}
fn migrate_inner(db: &mut Db, root: &Path, target: usize, preserve: bool) -> R<()> {
    check((1..=MIGRATIONS.len()).contains(&target), "NEW_SCHEMA")?;
    db.create_scalar_function(
        "normalize",
        1,
        rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
        |ctx| Ok(application::dashboard::normalize(&ctx.get::<String>(0)?)),
    )?;
    db.create_scalar_function(
        "nfc",
        1,
        rusqlite::functions::FunctionFlags::SQLITE_DETERMINISTIC,
        |ctx| {
            use unicode_normalization::UnicodeNormalization;
            Ok(ctx.get::<String>(0)?.nfc().collect::<String>())
        },
    )?;
    db.busy_timeout(std::time::Duration::from_secs(5))?;
    db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA journal_mode=WAL; PRAGMA trusted_schema=OFF; PRAGMA synchronous=FULL;")?;
    let version = scalar(db, "PRAGMA user_version")? as usize;
    check(version <= target, "NEW_SCHEMA")?;
    if version > 0 {
        for (i, m) in MIGRATIONS.iter().take(version).enumerate() {
            check(
                db.query_row(
                    "select checksum from migrations where version=?",
                    [i as i64 + 1],
                    |r| r.get::<_, String>(0),
                )? == hash(m),
                "MIGRATION_CHECKSUM",
            )?;
        }
        if version < target && preserve {
            backup::preserve_before_upgrade(db, root, version)?;
        }
    } else {
        check(
            scalar(db, "select count(*) from sqlite_schema where type='table'")? == 0,
            "UNKNOWN_DB",
        )?;
    }
    let tx = db.transaction()?;
    if version == 0 {
        tx.execute_batch(
            "create table migrations(version integer primary key,checksum text not null);",
        )?;
    }
    for (i, m) in MIGRATIONS.iter().take(target).enumerate().skip(version) {
        tx.execute_batch(m)?;
        tx.execute(
            "insert into migrations values(?,?)",
            params![i as i64 + 1, hash(m)],
        )?;
        tx.pragma_update(None, "user_version", i as i64 + 1)?;
    }
    if version == 0 {
        tx.execute(
            "insert into devices values(?,?)",
            params![uid(), Utc::now().timestamp_millis()],
        )?;
    }
    if version < target {
        health(&tx)?;
    }
    tx.commit()?;
    Ok(())
}
fn sqlvalue(v: &V) -> rusqlite::types::Value {
    use rusqlite::types::Value::*;
    match v {
        V::Null => Null,
        V::Bool(b) => Integer(*b as i64),
        V::Number(i) => {
            if let Some(x) = i.as_i64() {
                Integer(x)
            } else {
                Real(i.as_f64().unwrap_or_default())
            }
        }
        V::String(t) => Text(t.clone()),
        _ => Text(v.to_string()),
    }
}
pub(crate) fn rows(db: &Db, sql: &str, values: &[V]) -> R<Vec<V>> {
    let mut stmt = db.prepare(sql)?;
    let cols: Vec<String> = stmt.column_names().map(String::from).collect();
    let data = stmt.query_map(
        rusqlite::params_from_iter(values.iter().map(sqlvalue)),
        |r| {
            let mut obj = json!({});
            for (i, k) in cols.iter().enumerate() {
                use rusqlite::types::ValueRef::*;
                obj[k] = match r.get_ref(i)? {
                    Integer(x) => json!(x),
                    Real(x) => json!(x),
                    Text(b) => json!(String::from_utf8_lossy(b)),
                    _ => V::Null,
                };
            }
            Ok(obj)
        },
    )?;
    Ok(data.collect::<Result<Vec<_>, _>>()?)
}
impl Service<'_> {
    pub(crate) fn query(&self, sql: &str, args: &[V]) -> R<Vec<V>> {
        rows(self.db, sql, args)
    }
    pub(crate) fn one(&self, sql: &str, args: &[V]) -> R<V> {
        Ok(self
            .query(sql, args)?
            .into_iter()
            .next()
            .unwrap_or_default())
    }
    pub(crate) fn get(&self, t: &str, id: &V) -> R<V> {
        check(!CATALOG[t].is_null(), "TABLE")?;
        let r = self.one(
            &format!("SELECT * FROM {t} WHERE id=? AND deleted_at_ms IS NULL"),
            std::slice::from_ref(id),
        )?;
        check(!r.is_null(), "MISSING")?;
        Ok(r)
    }
    pub(crate) fn put(&self, t: &str, id: &V, data: V, event: &str) -> R<V> {
        self.put_context(t, id, data, event, json!({}))
    }
    pub(crate) fn put_context(
        &self,
        t: &str,
        id: &V,
        mut data: V,
        event: &str,
        mut context: V,
    ) -> R<V> {
        let fields = &CATALOG[t]["fields"];
        check(fields.is_object(), "TABLE")?;
        let new = id.is_null();
        let key = if new { json!(uid()) } else { id.clone() };
        let mut base = 0;
        if !new {
            let old = self.one(
                &format!("SELECT revision FROM {t} WHERE id=?"),
                std::slice::from_ref(id),
            )?;
            base = n(&old["revision"]);
            check(base > 0, "MISSING")?;
        }
        if !new
            && matches!(
                t,
                "tasks"
                    | "metric_observations"
                    | "study_sessions"
                    | "assessments"
                    | "language_skills"
                    | "language_records"
                    | "projects"
                    | "ideas"
                    | "flashcards"
                    | "resources"
                    | "experiment_results"
            )
        {
            let before = self.one(
                &format!("SELECT * FROM {t} WHERE id=?"),
                std::slice::from_ref(id),
            )?;
            context["before"] = before;
        }
        let obj = data.as_object_mut().ok_or(err("FIELDS"))?;
        for (k, v) in obj.iter() {
            check(k == "deleted_at_ms" || !fields[k].is_null(), "FIELD")?;
            if fields[k]["required"] == true {
                check(
                    !v.is_null() && (!v.is_string() || !s(v).trim().is_empty()),
                    "REQUIRED",
                )?;
            }
            if v.is_null() {
                continue;
            }
            let kind = if k == "deleted_at_ms" {
                "int"
            } else {
                s(&fields[k]["kind"])
            };
            if let Some(target) = kind.strip_prefix('@') {
                self.get(target, v)?;
            } else {
                match kind {
                    "date" => {
                        let d = date(v)?;
                        check(
                            (1900..=2200).contains(&d.year()) && d.to_string() == s(v),
                            "DATE",
                        )?;
                    }
                    "time" => {
                        time(v)?;
                    }
                    "json" => {
                        parse(v)?;
                    }
                    "int" | "positive" | "level" | "bp" => check(
                        v.as_i64()
                            .is_some_and(|x| x.unsigned_abs() < 10_000_000_000_000),
                        "NUMBER",
                    )?,
                    "number" => check(v.is_number(), "NUMBER")?,
                    "bool" => check(*v == 0 || *v == 1, "BOOL")?,
                    _ => check(v.is_string() && s(v).len() <= 500_000, "TEXT")?,
                }
            }
        }
        obj.insert("revision".into(), json!(base + 1));
        obj.insert("updated_at_ms".into(), json!(self.now));
        let sql = if new {
            obj.insert("id".into(), key.clone());
            obj.insert("created_at_ms".into(), json!(self.now));
            format!(
                "INSERT INTO {t} ({}) VALUES ({})",
                obj.keys().cloned().collect::<Vec<_>>().join(","),
                vec!["?"; obj.len()].join(",")
            )
        } else {
            format!(
                "UPDATE {t} SET {} WHERE id=? AND revision={base}",
                obj.keys()
                    .map(|k| format!("{k}=?"))
                    .collect::<Vec<_>>()
                    .join(",")
            )
        };
        let mut vals: Vec<_> = obj.values().map(sqlvalue).collect();
        if !new {
            vals.push(sqlvalue(id));
        }
        check(
            self.db.execute(&sql, rusqlite::params_from_iter(vals))? == 1,
            "STALE",
        )?;
        let op = if new {
            "create"
        } else if !data["deleted_at_ms"].is_null() {
            "delete"
        } else {
            "update"
        };
        self.record_event(t, &key, op, base, event, (&data, &context))?;
        Ok(key)
    }
    pub(crate) fn log(&self, t: &str, id: &V, op: &str, base: i64, event: &str, data: &V) -> R<()> {
        self.record_event(t, id, op, base, event, (data, &json!({})))
    }
    fn record_event(
        &self,
        t: &str,
        id: &V,
        op: &str,
        base: i64,
        event: &str,
        (data, context): (&V, &V),
    ) -> R<()> {
        let device: String = self
            .db
            .query_row("SELECT id FROM devices LIMIT 1", [], |r| r.get(0))?;
        let e = uid();
        let k = s(id);
        self.db.execute(
            "INSERT INTO audit_log VALUES(?,?,?,?,?,?,?,?,?)",
            params![
                e,
                t,
                k,
                event,
                self.now,
                device,
                base,
                base + 1,
                context.to_string()
            ],
        )?;
        self.db.execute(
            "INSERT INTO domain_events VALUES(?,?,?,?,?)",
            params![
                e,
                event,
                k,
                json!({"table":t,"revision":base+1}).to_string(),
                self.now
            ],
        )?;
        self.db.execute("INSERT INTO sync_events(event_id,device_id,entity_type,entity_id,operation,base_revision,payload_json,created_at_ms,schema_version) VALUES(?,?,?,?,?,?,?,?,1)",params![e,device,t,k,op,base,data.to_string(),self.now])?;
        Ok(())
    }
}
