use super::*;
use dashboard::normalize;

// All SQL identifiers come from this list or the compiled catalog. Search never
// indexes snapshots, attachments, reminder bodies or serialized event payloads.
const SOURCES: &[(&str, &str, &str, &str)] = &[
    ("tasks", "today", "title", "description next_action"),
    ("goals", "goals", "title", "why"),
    ("milestones", "goals", "title", "status"),
    ("ideas", "ideas", "title", "body_md tags experiment"),
    ("notes", "study", "title", "body_md tags"),
    (
        "study_sessions",
        "study",
        "title",
        "outcome bookmark next_action",
    ),
    (
        "knowledge_nodes",
        "knowledge",
        "title",
        "description_md chapter course_scope_key studied_output",
    ),
    ("journal_entries", "journal", "title", "body_md tags"),
    (
        "resources",
        "resources",
        "title",
        "author tags doi reference_text edition translation uri",
    ),
    (
        "projects",
        "projects",
        "title",
        "problem next_action hypothesis commit_ref",
    ),
    ("flashcards", "languages", "front", "back tags"),
    ("language_records", "languages", "title", "outcome"),
    ("language_skills", "languages", "title", "target sample"),
    ("calendar_events", "calendar", "title", "kind"),
    (
        "experiments",
        "projects",
        "title",
        "hypothesis expected_outcome notes",
    ),
    (
        "experiment_results",
        "projects",
        "metric_name",
        "notes next_action evidence_ref",
    ),
    ("visions", "roadmap", "title", "why"),
    ("problem_records", "study", "title", "attempt_md insight"),
    (
        "assessments",
        "study",
        "title",
        "exam_scope rubric conditions source",
    ),
    (
        "periodic_reviews",
        "reviews",
        "kind",
        "notes decisions obstacles next_action range_start range_end",
    ),
];

impl Service<'_> {
    fn index(&self, rebuild: bool) -> R<bool> {
        let private = i64::from(self.settings["journal_search"] == 1);
        let fts = scalar(self.db, "SELECT sqlite_compileoption_used('ENABLE_FTS5')")? == 1;
        self.db.execute_batch("CREATE TEMP TABLE IF NOT EXISTS search_cursor(seq INTEGER,private INTEGER);
      CREATE TEMP TABLE IF NOT EXISTS search_records(entity TEXT,id TEXT,route TEXT,title TEXT,area TEXT,status TEXT,day TEXT,modified INTEGER,body TEXT,PRIMARY KEY(entity,id));")?;
        if fts {
            self.db.execute_batch("CREATE VIRTUAL TABLE IF NOT EXISTS temp.search_fts USING fts5(body,tokenize='trigram')")?;
        }
        let old = self.one("SELECT seq,private FROM search_cursor", &[])?;
        let seq = n(&old["seq"]);
        let full = rebuild || old["private"] != private || seq > self.rev;
        if !full && seq == self.rev {
            return Ok(fts);
        }
        if full {
            self.db.execute_batch("DELETE FROM search_records")?;
            if fts {
                self.db.execute_batch("DELETE FROM search_fts")?;
            }
        } else {
            self.db.execute_batch("CREATE TEMP TABLE IF NOT EXISTS search_dirty(entity TEXT,id TEXT,PRIMARY KEY(entity,id)); DELETE FROM search_dirty")?;
            self.db.execute("INSERT OR IGNORE INTO search_dirty SELECT entity_type,entity_id FROM sync_events WHERE device_seq>?",[seq])?;
            if fts {
                self.db.execute_batch("DELETE FROM search_fts WHERE rowid IN (SELECT r.rowid FROM search_records r JOIN search_dirty d USING(entity,id))")?;
            }
            self.db.execute_batch("DELETE FROM search_records WHERE (entity,id) IN (SELECT entity,id FROM search_dirty)")?;
        }
        for &(t, route, title, extras) in SOURCES {
            if t == "journal_entries" && private == 0 {
                continue;
            }
            let col = |c: &str| {
                if CATALOG[t]["fields"][c].is_object() {
                    format!("x.{c}")
                } else {
                    "NULL".into()
                }
            };
            let day = [
                "local_date",
                "assessed_date",
                "observed_date",
                "due_date",
                "start_date",
                "range_start",
            ]
            .into_iter()
            .map(col)
            .find(|s| s != "NULL")
            .unwrap_or("NULL".into());
            let body = std::iter::once(title)
                .chain(extras.split_whitespace())
                .map(|c| format!("coalesce({},'')", col(c)))
                .collect::<Vec<_>>()
                .join("||' '||");
            let cond = if full {
                String::new()
            } else {
                format!(" AND x.id IN (SELECT id FROM search_dirty WHERE entity='{t}')")
            };
            self.db.execute_batch(&format!("INSERT INTO search_records SELECT '{t}',x.id,'{route}',x.{title},{},{},{day},x.updated_at_ms,normalize({body}) FROM {t} x WHERE x.deleted_at_ms IS NULL {cond}",col("area_id"),col("status")))?;
        }
        if fts {
            let changed = if full {
                ""
            } else {
                "JOIN search_dirty d USING(entity,id)"
            };
            self.db.execute_batch(&format!("INSERT INTO search_fts(rowid,body) SELECT r.rowid,r.body FROM search_records r {changed}"))?;
        }
        self.db.execute_batch("DELETE FROM search_cursor")?;
        self.db
            .execute("INSERT INTO search_cursor VALUES(?,?)", [self.rev, private])?;
        Ok(fts)
    }
    pub(crate) fn rebuild_search(&self) -> R<V> {
        Ok(
            json!({"fts5":self.index(true)?,"records":scalar(self.db,"SELECT count(*) FROM search_records")?}),
        )
    }
    pub(crate) fn search(&self, p: &V) -> R<V> {
        let q = normalize(s(&p["q"]));
        check(!q.is_empty() && q.len() < 512 && !q.contains('\0'), "QUERY")?;
        let fts = self.index(false)? && q.chars().count() >= 3;
        let (clause, value) = if fts {
            (
                "rowid IN (SELECT rowid FROM search_fts WHERE search_fts MATCH ?1)",
                format!("\"{}\"", q.replace('"', "\"\"")),
            )
        } else {
            (
                "body LIKE ?1 ESCAPE '!'",
                format!(
                    "%{}%",
                    q.replace('!', "!!").replace('%', "!%").replace('_', "!_")
                ),
            )
        };
        let args = [
            json!(value),
            json!(s(&p["area"])),
            json!(s(&p["status"])),
            json!(s(&p["date"])),
            json!(n(&p["offset"]).max(0)),
        ];
        Ok(json!(self.query(&format!("SELECT id,entity,route,title,status,day FROM search_records WHERE {clause} AND (?2='' OR area=?2) AND (?3='' OR status=?3) AND (?4='' OR day=?4) ORDER BY modified DESC,entity,id LIMIT 80 OFFSET ?5"),&args)?))
    }
    pub(crate) fn resolve_hit(&self, p: &V) -> R<V> {
        let entity = s(&p["entity"]);
        check(
            SOURCES.iter().any(|x| x.0 == entity)
                && (entity != "journal_entries" || self.settings["journal_search"] == 1),
            "TABLE",
        )?;
        let row = self.get(entity, &p["id"])?;
        let mut links = vec![];
        for (k, field) in CATALOG[entity]["fields"].as_object().unwrap() {
            if let Some(t) = s(&field["kind"]).strip_prefix('@')
                && row[k].is_string()
                && SOURCES.iter().any(|x| x.0 == t)
            {
                let target = self.one(
                    &format!("SELECT * FROM {t} WHERE id=? AND deleted_at_ms IS NULL"),
                    std::slice::from_ref(&row[k]),
                )?;
                links.push(json!({"entity":t,"id":row[k],"title":target["title"],"available":target.is_object()}));
            }
        }
        Ok(
            json!({"record":row,"links":links,"route":SOURCES.iter().find(|x|x.0==entity).map(|x|x.1)}),
        )
    }
    pub(crate) fn journal(&self, p: &V) -> R<V> {
        let q = normalize(s(&p["q"]));
        check(q.len() < 512, "QUERY")?;
        Ok(json!(self.query("SELECT * FROM journal_entries WHERE deleted_at_ms IS NULL AND (?1='' OR instr(normalize(title||' '||coalesce(body_md,'')||' '||coalesce(tags,'')),?1)>0) AND (?2='' OR local_date=?2) ORDER BY local_date DESC,created_at_ms DESC,id",&[json!(q),json!(s(&p["date"]))])?))
    }
}
