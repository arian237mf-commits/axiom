pub(crate) mod files;
use super::*;
mod academic;
mod allocation;
mod analytics;
pub(crate) mod dashboard;
mod execution;
mod feedback;
mod focus;
mod language;
mod learning;
mod library;
mod navigation;
mod notifications;
pub(crate) mod plans;
mod reports;
mod research;
mod search;
mod series;
mod strategy;
mod workload;
const HIDDEN: &[&str] = &[
    "returned_on",
    "execution_state",
    "due_at_ms",
    "completed_at_ms",
    "occurrence_key",
    "start_at_ms",
    "end_at_ms",
    "focus_session_id",
    "converted_project_id",
    "stage",
    "policy_version",
    "deleted_at_ms",
];
impl Service<'_> {
    pub(crate) fn page(&self, p: &V) -> R<V> {
        let t = s(&p["table"]);
        check(
            CATALOG[t].is_object() && !matches!(t, "settings" | "attachments"),
            "TABLE",
        )?;
        let offset = n(&p["offset"]).max(0);
        let filter = if p["trash"] == true {
            "deleted_at_ms IS NOT NULL"
        } else {
            "deleted_at_ms IS NULL"
        };
        if t == "tasks" && p["task_view"].is_object() {
            let view = &p["task_view"];
            let mut condition = filter.to_owned();
            let mut args = Vec::new();
            match s(&view["bucket"]) {
                "" | "all" => (),
                "inbox" | "blocked" | "in_progress" | "done" | "cancelled" => {
                    condition.push_str(" AND status=?");
                    args.push(view["bucket"].clone());
                }
                "backlog" => condition.push_str(" AND due_date IS NULL AND status='todo'"),
                "today" | "upcoming" => {
                    condition.push_str(if view["bucket"] == "today" {
                        " AND due_date=?"
                    } else {
                        " AND due_date>?"
                    });
                    args.push(json!(self.today));
                }
                "overdue" => {
                    condition.push_str(
                        " AND status NOT IN ('cancelled','done') AND (due_date<? OR due_at_ms<?)",
                    );
                    args.extend([json!(self.today), json!(self.now)]);
                }
                "deferred" => {
                    condition
                        .push_str(" AND status NOT IN ('cancelled','done') AND snoozed_until>?");
                    args.push(json!(self.today));
                }
                _ => return Err(err("QUERY")),
            }
            if !s(&view["area"]).is_empty() {
                condition.push_str(" AND area_id=?");
                args.push(view["area"].clone());
            }
            let query = dashboard::normalize(s(&view["q"]));
            check(query.len() < 512, "QUERY")?;
            if !query.is_empty() {
                condition.push_str(" AND instr(normalize(title||' '||coalesce(description,'')||' '||coalesce(next_action,'')||' '||status||' '||coalesce(due_date,'')||' '||coalesce(priority,'')||' '||id),?)>0");
                args.push(json!(query));
            }
            let total = n(&self.one(
                &format!("SELECT count(*) count FROM tasks WHERE {condition}"),
                &args,
            )?["count"]);
            args.push(json!(offset));
            let items=self.query(&format!("SELECT * FROM tasks WHERE {condition} ORDER BY sort_order IS NULL,sort_order,created_at_ms DESC,rowid,id LIMIT 100 OFFSET ?"),&args)?;
            return Ok(
                json!({"items":items,"total":total,"next_cursor":(offset.saturating_add(100)<total).then_some(offset.saturating_add(100))}),
            );
        }
        let order = if t == "tasks" {
            "sort_order IS NULL,sort_order,created_at_ms DESC,rowid,id"
        } else {
            "updated_at_ms DESC,id"
        };
        let select = if t == "recurrence_rules" {
            "*,EXISTS(SELECT 1 FROM audit_log a WHERE a.entity_id=recurrence_rules.id AND a.action='SeriesCancelled') AS ended"
        } else {
            "*"
        };
        let items = self.query(
            &format!("SELECT {select} FROM {t} WHERE {filter} ORDER BY {order} LIMIT 100 OFFSET ?"),
            &[json!(offset)],
        )?;
        let total = scalar(self.db, &format!("SELECT count(*) FROM {t} WHERE {filter}"))?;
        Ok(
            json!({"items":items,"total":total,"next_cursor":(offset.saturating_add(100)<total).then_some(offset.saturating_add(100))}),
        )
    }
    pub(crate) fn state(&self, p: &V, demo: bool) -> R<V> {
        let mut result = json!({"route":p["route"],"today":self.today,"now":self.now,"revision":self.rev,"settings":self.settings,"demo":demo,"data":{},"options":{}});
        for t in list(&p["tables"]) {
            result["data"][s(t)] =
                self.page(&json!({"table":t,"offset":p["offset"],"trash":p["trash"]}))?;
        }
        for t in list(&p["options"]) {
            let name = s(t);
            let fields = &CATALOG[name]["fields"];
            check(fields.is_object(), "TABLE")?;
            let label = ["title", "front", "metric_name", "local_date", "kind"]
                .into_iter()
                .find(|&x| !fields[x].is_null())
                .unwrap_or("id");
            if name == "language_skills" {
                result["options"][name]=json!(self.query("SELECT s.id,l.title||' · '||s.title AS title FROM language_skills s JOIN languages l ON l.id=s.language_id WHERE s.deleted_at_ms IS NULL AND l.deleted_at_ms IS NULL ORDER BY l.title,s.title,s.id LIMIT 500",&[])?);
                continue;
            }
            result["options"][name]=json!(self.query(&format!("SELECT id,{label} AS title FROM {name} WHERE deleted_at_ms IS NULL ORDER BY updated_at_ms DESC,id LIMIT 500"),&[])?);
        }
        if p["route"] == "goals" {
            result["strategy"] = self.strategy()?;
        }
        if p["route"] == "today" {
            result["day"] = self.one(
                "SELECT * FROM daily_plans WHERE local_date=? ORDER BY revision_no DESC LIMIT 1",
                &[json!(self.today)],
            )?;
        }
        if matches!(s(&p["route"]), "resources" | "focus") {
            result["files"]=json!(self.query("SELECT id,resource_id,managed,original_name,size_bytes FROM attachments WHERE deleted_at_ms IS NULL ORDER BY created_at_ms DESC LIMIT 500",&[])?);
        }
        if matches!(s(&p["route"]), "knowledge" | "study" | "languages") {
            result["queue"] = json!(self.queue()?);
            result["review_due"] = json!(self.due_count()?);
            result["atlas"] = self.atlas(&V::Null)?;
        }

        if matches!(s(&p["route"]), "reviews" | "dashboard") {
            result["pending_reviews"] = json!(self.pending_reviews()?);
        }
        if p["route"] == "reviews" {
            result["review_drafts"]=json!(self.query("SELECT id,data_json FROM review_drafts WHERE deleted_at_ms IS NULL ORDER BY updated_at_ms DESC,id",&[])?);
            result["can_propose"] = json!(self.series()?["active_version_id"].is_string());
        }
        if p["route"] == "recovery" {
            result["pause"]=self.one("SELECT id,start_date,end_date,reason FROM interruptions WHERE status='pause' AND deleted_at_ms IS NULL AND start_date<=?1 AND coalesce(end_date,?1)>=?1 ORDER BY start_date DESC,id LIMIT 1",&[json!(self.today)])?;
            result["overdue"] = json!(self.backlog()?);
            result["recoveries"]=json!(self.query("SELECT r.id,r.accepted_at_ms,json_extract(r.proposal_json,'$.input.date') day,json_array_length(r.input_snapshot_json) changes,count(i.id) committed,sum(t.status='done') completed FROM recovery_runs r LEFT JOIN daily_plan_items i ON i.daily_plan_id=json_extract(r.outcome_json,'$.day') AND i.task_id IS NOT NULL LEFT JOIN tasks t ON t.id=i.task_id GROUP BY r.id ORDER BY r.accepted_at_ms DESC,r.rowid DESC",&[])?);
        }
        if p["route"] == "ideas" {
            result["idea_queue"] = self.idea_queue()?;
        }
        if p["route"] == "resources" {
            result["duplicates"]=json!(self.query("WITH entries AS (SELECT id,title,CASE WHEN trim(coalesce(doi,''))!='' THEN lower(trim(doi)) WHEN trim(coalesce(uri,''))!='' THEN trim(uri) ELSE normalize(trim(title)||'/'||trim(coalesce(author,''))) END signature FROM resources WHERE deleted_at_ms IS NULL) SELECT signature,group_concat(title,' · ') titles,count(*) copies FROM entries GROUP BY signature HAVING count(*)>1 ORDER BY copies DESC,signature LIMIT 100",&[])?);
        }
        if p["route"] == "languages" {
            result["skills"]=json!(self.query("SELECT s.id,s.title,l.title language,s.target,count(a.id) assessments,max(a.assessed_date) latest,(SELECT count(*) FROM language_records r WHERE r.skill_id=s.id AND r.deleted_at_ms IS NULL) practice FROM language_skills s JOIN languages l ON l.id=s.language_id LEFT JOIN assessments a ON a.language_skill_id=s.id AND a.deleted_at_ms IS NULL WHERE s.deleted_at_ms IS NULL AND l.deleted_at_ms IS NULL GROUP BY s.id ORDER BY l.title,s.title,s.id",&[])?);
            result["tracks"]=json!(self.query("SELECT l.id,l.title,l.active,
          (SELECT sum(s.duration_seconds) FROM study_sessions s WHERE s.language_id=l.id AND s.deleted_at_ms IS NULL) seconds,
          (SELECT count(*) FROM language_records r WHERE r.language_id=l.id AND r.deleted_at_ms IS NULL) practice,
          (SELECT count(*) FROM review_logs r JOIN review_items i ON i.id=r.review_item_id JOIN flashcards f ON f.id=i.flashcard_id WHERE coalesce(r.language_id,f.language_id)=l.id) reviews,
          (SELECT count(*) FROM assessments a JOIN language_skills s ON s.id=a.language_skill_id WHERE s.language_id=l.id AND a.deleted_at_ms IS NULL) assessed
          FROM languages l WHERE l.deleted_at_ms IS NULL ORDER BY l.title,l.id",&[])?);
        }
        result["focus"] = self.active()?;
        if p["route"] == "dashboard" {
            result["dashboard"] = self.dashboard(p)?;
        }
        if matches!(s(&p["route"]), "analytics" | "reviews" | "recovery") {
            result["report"] = self.report(&V::Null)?;
            if p["route"] == "recovery" {
                result["navigation"] = self.navigation(&V::Null, &result["report"])?;
            }
        }
        Ok(result)
    }
    pub(crate) fn save(&self, p: &V) -> R<V> {
        let t = s(&p["table"]);
        let id = &p["id"];
        check(CATALOG[t]["internal"] == false, "CHANGE_REQUEST_REQUIRED")?;
        let mut d = p["data"].clone();
        let object = d.as_object().ok_or(err("FIELDS"))?;
        check(
            !object.is_empty()
                && object
                    .keys()
                    .all(|k| !HIDDEN.contains(&k.as_str()) && !CATALOG[t]["fields"][k].is_null()),
            "FIELD",
        )?;
        let old = if id.is_null() {
            V::Null
        } else {
            self.get(t, id)?
        };
        if t == "journal_entries" {
            for k in ["energy", "mood"] {
                if self.settings[format!("journal_{k}")] == 0 {
                    check(d[k].is_null() || d[k] == old[k], "DISABLED")?;
                    d.as_object_mut().unwrap().remove(k);
                }
            }
        }
        let mut event = "RecordSaved";
        if t == "life_areas"
            && !id.is_null()
            && self.one(
                "SELECT id FROM allocation_rules WHERE area_id=? AND deleted_at_ms IS NULL",
                std::slice::from_ref(id),
            )? != V::Null
        {
            return Err(err("CHANGE_REQUEST_REQUIRED"));
        }
        if t == "tasks" && id.is_string() && d["status"].is_string() && d["status"] != old["status"]
        {
            check(
                old["reason"] != "SeriesSuspended" && old["reason"] != "SeriesSkipped",
                "SERIES_EDIT",
            )?;
        }
        if t == "recurrence_rules" && id.is_string() {
            check(
                d.as_object()
                    .unwrap()
                    .iter()
                    .all(|(k, v)| k == "title" || old[k] == *v),
                "SERIES_EDIT",
            )?;
            check(
                self.one(
                    "SELECT id FROM audit_log WHERE entity_id=? AND action='SeriesCancelled'",
                    std::slice::from_ref(id),
                )?
                .is_null(),
                "SERIES_CLOSED",
            )?;
        }
        if t == "metric_observations" {
            let m = self.get("goal_metrics", &d["metric_id"])?;
            for (prefix, table, field) in [
                ("assessment:", "assessments", "assessed_date"),
                ("study:", "study_sessions", "local_date"),
                ("result:", "experiment_results", "observed_date"),
                ("milestone:", "milestones", ""),
            ] {
                if let Some(source) = s(&d["source"]).strip_prefix(prefix) {
                    let row = self.get(table, &json!(source))?;
                    check(
                        field.is_empty() || date(&row[field])? <= date(&d["observed_date"])?,
                        "EVIDENCE",
                    )?;
                }
            }
            if d["correction_of"].is_string() {
                let mut cur = d["correction_of"].clone();
                let mut seen = HashSet::from([id.clone()]);
                while cur.is_string() {
                    check(seen.insert(cur.clone()), "CYCLE_DETECTED")?;
                    let previous = self.get("metric_observations", &cur)?;
                    check(
                        previous["metric_id"] == d["metric_id"]
                            && date(&previous["observed_date"])? <= date(&d["observed_date"])?,
                        "EVIDENCE",
                    )?;
                    cur = previous["correction_of"].clone();
                }
            }
            check(
                m["type"] != "checkpoint" || d["value"] == 0 || d["value"] == 1,
                "METRIC",
            )?;
        }
        self.validate_execution(t, id, &mut d, &old, &mut event)?;
        if event == "CalendarConflictOverride" && p["override"] != true {
            return Err(err("CONFLICT"));
        }
        if matches!(
            t,
            "study_sessions"
                | "problem_records"
                | "language_records"
                | "assessments"
                | "flashcards"
                | "language_skills"
        ) {
            self.academic_fields(t, id, &mut d, &old)?;
        }
        self.learning(t, id, &mut d, &old, &mut event)?;
        self.research(t, p, &mut d, &old, &mut event)?;

        // domain validation
        if t == "recurrence_exceptions" {
            let mut merged = old.clone();
            for (k, v) in d.as_object().unwrap() {
                merged[k] = v.clone();
            }
            self.apply_exception(&merged, p["override"] == true)?;
        }
        let active = d.get("active").unwrap_or(&old["active"]) != 0;
        let corrected = t == "assessments"
            && !old.is_null()
            && [
                "raw_score",
                "max_score",
                "exam_scope",
                "difficulty",
                "scoring_system",
                "conditions",
                "rubric",
                "node_id",
                "result",
                "assessed_date",
                "language_skill_id",
                "cefr",
                "type",
            ]
            .iter()
            .any(|&k| {
                d.get(k).is_some_and(|v| {
                    v != &old[k] && !(v.is_number() && v.as_f64() == old[k].as_f64())
                })
            });
        if corrected {
            event = "AssessmentCorrected";
            if d["result"] == "pass" && old["result"] != "pass" {
                self.withdraw_remediation(id)?;
            }
            for evidence in self.query("SELECT id FROM mastery_evidence WHERE assessment_id=? AND verified=1 AND deleted_at_ms IS NULL",std::slice::from_ref(id))?{
                self.put("mastery_evidence",&evidence["id"],json!({"verified":0}),"ReverificationRequired")?;
            }
        }
        let saved = self.put_context(t, id, d, event, json!({"reason":p["correction_reason"]}))?;
        if !id.is_null() && t == "flashcards" && active && old["active"] == 0 {
            for r in self.query("SELECT id FROM review_items WHERE flashcard_id=? AND active=0 AND deleted_at_ms IS NULL",std::slice::from_ref(id))?{
                self.put("review_items",&r["id"],json!({"active":1}),"ReviewReactivated")?;
            }
        }
        if id.is_null() && t == "flashcards" {
            self.put("review_items",&V::Null,json!({"flashcard_id":saved,"stage":0,"policy_version":1,"active":active as i64,"due_date":self.today}),"ReviewScheduled")?;
        }
        Ok(saved)
    }
    pub(crate) fn mutate(&self, op: &str, p: &V) -> R<V> {
        match op {
            "settings" => {
                zone(&p["timezone"])?;
                learning::intervals(p)?;
                check(
                    s(&p["confirmed_courses"]).split([',', '،']).count() <= 100,
                    "SETTINGS",
                )?;
                check(
                    p["calendar"].is_null() || matches!(s(&p["calendar"]), "gregory" | "persian"),
                    "SETTINGS",
                )?;
                check(
                    p["theme"].is_null() || matches!(s(&p["theme"]), "dark" | "light"),
                    "SETTINGS",
                )?;
                for (k, min, max) in [
                    ("journal_mood", 0, 1),
                    ("journal_energy", 0, 1),
                    ("journal_search", 0, 1),
                    ("review_limit", 1, 200),
                    ("fresh_days", 1, 3650),
                    ("exam_days", 1, 365),
                    ("window_days", 1, 90),
                    ("week_start", 0, 6),
                    ("reserve_bp", 0, 10000),
                    ("font_size", 13, 24),
                    ("daily_limit", 0, 100),
                    ("recovery_days", 1, 365),
                    ("sample_days", 1, 365),
                    ("sample_minutes", 0, 100000),
                    ("delay_hours", 0, 720),
                    ("break_minutes", 1, 60),
                    ("idea_days", 0, 365),
                    ("keep_days", 1, 365),
                    ("keep_weeks", 1, 365),
                    ("keep_months", 1, 365),
                    ("drift_info", 1, 100),
                    ("drift_review", 1, 100),
                    ("project_cap", 1, 100),
                    ("pomodoro", 1, 180),
                ] {
                    if !p[k].is_null() {
                        check(
                            p[k].as_i64().is_some_and(|x| (min..=max).contains(&x)),
                            "SETTINGS",
                        )?;
                    }
                }
                for k in ["morning", "quiet_start", "quiet_end"] {
                    if !p[k].is_null() {
                        time(&p[k])?;
                    }
                }
                if !p["weights"].is_null() {
                    let weights: [f64; 5] = serde_json::from_value(p["weights"].clone())?;
                    check(
                        weights.iter().all(|w| *w >= 0.)
                            && (weights.iter().sum::<f64>() - 1.).abs() < 1e-6,
                        "WEIGHTS",
                    )?;
                }
                check(
                    matches!(s(&p["locale"]), "fa" | "en") && p.to_string().len() < 32000,
                    "SETTINGS",
                )?;
                let old = self.one("select id from settings where key='user'", &[])?;
                self.put(
                    "settings",
                    &old["id"],
                    json!({"key":"user","value_json":p.to_string(),"schema_version":1}),
                    "SettingsChanged",
                )
            }
            "dismiss_drift" => {
                let current = self.report(&json!({"summary_only":true}))?;
                check(
                    current["comparison"]["period"] == p["period"]
                        && (current["comparison"]["recommend"] == true
                            || current["comparison"]["dismissed"] == true),
                    "STALE",
                )?;
                let mut settings = self.settings.clone();
                if settings.is_null() {
                    settings = json!({});
                }
                settings["dismissed_drift"] = if p["restore"] == true {
                    V::Null
                } else {
                    p["period"].clone()
                };
                let old = self.one("SELECT id FROM settings WHERE key='user'", &[])?;
                self.put(
                    "settings",
                    &old["id"],
                    json!({"key":"user","value_json":settings.to_string(),"schema_version":1}),
                    "AlignmentDecision",
                )
            }
            "corrective_review" => self.corrective_review(p),
            "correct_duration" => self.correct_duration(p),
            "session_review" => {
                let session = self.get("study_sessions", &p["id"])?;
                Ok(self.topic_review(&session["node_id"])?.0)
            }
            "card_import" => self.card_import(p, true),
            "resolve_resource" => self.resolve_resource(p),
            "project_step" => self.project_step(p),
            "failure" => self.failure(p),
            "defer_idea" => self.defer_idea(p),
            "detach" => {
                check(p["confirm"] == true, "CONFIRM")?;
                self.get("attachments", &p["id"])?;
                self.put(
                    "attachments",
                    &p["id"],
                    json!({"deleted_at_ms":self.now}),
                    "AttachmentDetached",
                )
            }
            "save" => self.save(p),
            "purge" => {
                let t = s(&p["table"]);
                let id = &p["id"];
                check(
                    CATALOG[t]["internal"] == false && p["confirm"] == "DELETE",
                    "CONFIRM",
                )?;
                check(
                    self.one(
                        &format!("SELECT id FROM {t} WHERE id=? AND deleted_at_ms IS NOT NULL"),
                        std::slice::from_ref(id),
                    )?
                    .is_object(),
                    "MISSING",
                )?;
                check(
                    self.one(
                        "SELECT key FROM plan_keys WHERE row_id=?",
                        std::slice::from_ref(id),
                    )?
                    .is_null(),
                    "STRATEGIC",
                )?;
                for (table, spec) in CATALOG.as_object().unwrap() {
                    for (col, f) in spec["fields"].as_object().unwrap() {
                        if s(&f["kind"]) == format!("@{t}") {
                            check(
                                self.one(
                                    &format!("SELECT id FROM {table} WHERE {col}=? LIMIT 1"),
                                    std::slice::from_ref(id),
                                )?
                                .is_null(),
                                "DEPENDENCIES",
                            )?;
                        }
                    }
                }
                let prev = self.one(
                    &format!("SELECT revision FROM {t} WHERE id=?"),
                    std::slice::from_ref(id),
                )?;
                self.db.execute(
                    &format!("DELETE FROM {t} WHERE id=? AND deleted_at_ms IS NOT NULL"),
                    [s(id)],
                )?;
                self.log(
                    t,
                    id,
                    "delete",
                    n(&prev["revision"]),
                    "Purged",
                    &json!({"tombstone":true}),
                )?;
                Ok(json!(true))
            }
            "archive_version" => self.archive_version(p),
            "record_review" => self.review_report(p),
            "review_draft" => self.review_draft(p),
            "apply_handoff" => self.handoff(p, true),
            "day_observation" => self.day_observation(p),
            "return_from_pause" => self.return_from_pause(&p["id"]),
            "recover" => self.recover(p),
            "reconcile" => self.reconcile(),
            "snooze" => self.snooze(p),
            "convert" => self.convert(p),
            "grade" => self.grade(p),
            "bulk" => {
                let entries = list(&p["entries"]);
                check(!entries.is_empty() && entries.len() <= 30000, "LIMIT")?;
                // Graph-only imports are disjoint from existing nodes. Check the
                // whole DAG once before applying individual validated writes.
                let graph = entries
                    .iter()
                    .all(|e| matches!(s(&e["table"]), "knowledge_nodes" | "knowledge_edges"));
                if graph {
                    let mut keys = HashSet::new();
                    let mut pairs = [vec![], vec![]];
                    for e in entries {
                        if e["table"] == "knowledge_nodes" {
                            if e["key"].is_string() {
                                check(
                                    s(&e["key"]).starts_with('$') && keys.insert(s(&e["key"])),
                                    "REFERENCE",
                                )?;
                            }
                        } else {
                            let d = &e["data"];
                            let a = s(&d["from_node_id"]);
                            let b = s(&d["to_node_id"]);
                            check(a != b, "SELF_EDGE")?;
                            check(keys.contains(a) && keys.contains(b), "REFERENCE")?;
                            for (i, k) in ["part_of", "prerequisite"].iter().enumerate() {
                                if d["edge_type"] == *k {
                                    pairs[i].push((a.to_string(), b.to_string()));
                                }
                            }
                        }
                    }
                    for edges in pairs {
                        engines::graph::dag(&edges)?;
                    }
                }
                let mut ids = json!({});
                let mut skipped = HashSet::new();
                let mut count = 0;
                for item in entries {
                    let mut data = item["data"].clone();
                    let t = s(&item["table"]);
                    check(
                        matches!(
                            t,
                            "calendar_events"
                                | "recurrence_rules"
                                | "recurrence_exceptions"
                                | "resources"
                                | "flashcards"
                                | "knowledge_nodes"
                                | "knowledge_edges"
                                | "languages"
                                | "language_skills"
                                | "visions"
                                | "tasks"
                        ),
                        "TABLE",
                    )?;
                    let duplicate =
                        t == "calendar_events" && self.calendar_duplicate(&data["external_uid"])?;
                    if t == "calendar_events" && !duplicate {
                        for (key, table) in [("task_id", "tasks"), ("area_id", "life_areas")] {
                            let source = &data[key];
                            if source.is_string() && !s(source).starts_with('$') && self.one(&format!("SELECT id FROM {table} WHERE id=? AND deleted_at_ms IS NULL"),std::slice::from_ref(source))?.is_null(){
                                let mapped=p["link_map"].get(s(source)).ok_or(err("CALENDAR_LINK"))?.clone();
                                if !mapped.is_null(){ self.get(table,&mapped)?; }
                                data[key]=mapped;
                            }
                        }
                    }
                    if duplicate
                        || (t == "recurrence_rules" && skipped.contains(s(&data["event_id"])))
                        || (t == "recurrence_exceptions" && skipped.contains(s(&data["rule_id"])))
                    {
                        if item["key"].is_string() {
                            skipped.insert(s(&item["key"]).to_owned());
                        }
                        continue;
                    }
                    if t == "recurrence_exceptions" {
                        check(s(&data["rule_id"]).starts_with('$'), "REFERENCE")?;
                    }
                    for (f, v) in data.as_object_mut().ok_or(err("FIELDS"))? {
                        if s(&CATALOG[t]["fields"][f]["kind"]).starts_with('@')
                            && s(v).starts_with('$')
                        {
                            *v = ids[s(v)].clone();
                            check(!v.is_null(), "REFERENCE")?;
                        }
                    }
                    if t == "flashcards" && self.card_duplicate(&data, &V::Null)?.is_object() {
                        continue;
                    }
                    let id = if t == "recurrence_exceptions" && item["dormant"] == true {
                        let mut rule = self.get("recurrence_rules", &data["rule_id"])?;
                        check(rule["event_id"].is_string(), "OCCURRENCE")?;
                        rule["paused"] = json!(0);
                        check(
                            !engines::schedule::occurs(&rule, date(&data["occurrence_date"])?)?,
                            "OCCURRENCE",
                        )?;
                        check(
                            data.as_object().unwrap().keys().all(|k| {
                                !CATALOG[t]["fields"][k].is_null() && !HIDDEN.contains(&k.as_str())
                            }),
                            "FIELD",
                        )?;
                        if data["exception_type"] == "move" {
                            let event = execution::event_segment(
                                &self.get("calendar_events", &rule["event_id"])?,
                                &rule,
                            );
                            execution::event_bounds(
                                &event,
                                Some(date(&data["replacement_date"])?),
                                Some(&data),
                            )?;
                        }
                        self.put(t, &V::Null, data, "DormantExceptionImported")?
                    } else if graph && t == "knowledge_edges" {
                        check(
                            data.as_object()
                                .unwrap()
                                .keys()
                                .all(|f| !CATALOG[t]["fields"][f].is_null()),
                            "FIELD",
                        )?;
                        self.put(t, &V::Null, data, "KnowledgeChanged")?
                    } else {
                        self.save(&json!({"table":t,"data":data,"override":p["override"]}))?
                    };
                    if item["key"].is_string() {
                        check(
                            ids[s(&item["key"])].is_null() && !skipped.contains(s(&item["key"])),
                            "DUPLICATE",
                        )?;
                        ids[s(&item["key"])] = id;
                    }
                    count += 1;
                }
                Ok(json!({"count":count}))
            }
            "series_change" => self.series_change(p),
            "change_tasks" => self.change_tasks(p),
            "undo_split" => self.undo_split(p),
            "undo_tasks" => self.undo_tasks(p),
            "complete" | "split" => self.task_action(op, p),
            "accept" => self.accept(p),
            "accept_week" => self.week(p, true),
            "next_occurrences" => self.next_occurrences(p),
            "occurrence" => self.materialize(p),
            "draft" | "publish" | "request_change" | "decide" | "apply" => self.plan(op, p),
            "trash" | "restore" => {
                let t = s(&p["table"]);
                check(CATALOG[t]["internal"] == false, "CHANGE_REQUEST_REQUIRED")?;
                let id = &p["id"];
                let old = self.one(
                    &format!("SELECT * FROM {t} WHERE id=?"),
                    std::slice::from_ref(id),
                )?;
                check(
                    !old.is_null() && old["deleted_at_ms"].is_null() == (op == "trash"),
                    "MISSING",
                )?;
                if t == "life_areas" {
                    check(self.one("SELECT id FROM allocation_rules WHERE deleted_at_ms IS NULL AND area_id=?",std::slice::from_ref(id))?.is_null(),"CHANGE_REQUEST_REQUIRED")?;
                }
                if op == "trash"
                    && matches!(t, "tasks" | "knowledge_nodes" | "life_areas" | "resources")
                {
                    for col in ["task_id", "node_id", "area_id", "resource_id"] {
                        check(self.active()?[col] != *id, "ACTIVE")?;
                    }
                }
                if op == "trash" && t == "language_skills" {
                    check(self.one("SELECT 1 FROM focus_contexts c JOIN focus_sessions f ON f.id=c.session_id WHERE c.skill_id=? AND f.state IN ('running','paused')",std::slice::from_ref(id))?.is_null(),"ACTIVE")?;
                }
                if op == "trash" && t == "projects" {
                    self.suspend_project(id)?;
                }
                if op == "trash" && matches!(t, "projects" | "languages") {
                    let linked=self.one("SELECT c.project_id,c.language_id FROM focus_contexts c JOIN focus_sessions f ON f.id=c.session_id WHERE f.state IN ('paused','running') LIMIT 1",&[])?;
                    check(
                        linked[if t == "projects" {
                            "project_id"
                        } else {
                            "language_id"
                        }] != *id,
                        "ACTIVE",
                    )?;
                }
                if t == "recurrence_rules" && op == "trash" {
                    check(self.one("SELECT 1 FROM tasks WHERE substr(occurrence_key,1,36)=?1 UNION ALL SELECT 1 FROM recurrence_exceptions WHERE rule_id=?1 UNION ALL SELECT 1 FROM recurrence_rules WHERE event_id=?2 AND id<>?1 AND deleted_at_ms IS NULL LIMIT 1",&[id.clone(),old["event_id"].clone()])?.is_null(),"SERIES_EDIT")?;
                }
                if op == "trash" && t == "assessments" {
                    self.withdraw_remediation(id)?;
                }
                if op == "restore" && t == "flashcards" {
                    check(self.card_duplicate(&old, id)?.is_null(), "CARD_DUPLICATE")?;
                }
                if op == "restore" && t == "resources" {
                    check(
                        self.one(
                            "SELECT id FROM resource_merges WHERE source_id=?",
                            std::slice::from_ref(id),
                        )?
                        .is_null(),
                        "MERGED",
                    )?;
                }
                if op == "restore" && t == "tasks" {
                    check(self.one("SELECT id FROM audit_log WHERE entity_type='tasks' AND entity_id=? AND action='SplitReversed' LIMIT 1",std::slice::from_ref(id))?.is_null(),"SPLIT_REVERSED")?;
                }
                if op == "restore" {
                    for (k, f) in CATALOG[t]["fields"].as_object().unwrap() {
                        if let Some(target) = s(&f["kind"]).strip_prefix('@')
                            && !old[k].is_null()
                        {
                            self.get(target, &old[k])?;
                        }
                    }
                    let mut event = "";
                    self.validate_execution(t, id, &mut json!({}), &old, &mut event)?;
                    if matches!(
                        t,
                        "language_records" | "assessments" | "study_sessions" | "problem_records"
                    ) {
                        self.academic_fields(t, id, &mut json!({}), &old)?;
                    }
                    if matches!(t, "language_records" | "mastery_evidence" | "assessments") {
                        self.learning(t, id, &mut json!({}), &old, &mut event)?;
                    }
                    if t == "study_sessions" {
                        self.check_session(n(&old["start_at_ms"]), n(&old["end_at_ms"]), id)?;
                    }
                    if t == "projects" {
                        self.research(t, p, &mut old.clone(), &V::Null, &mut event)?;
                    }
                }
                let x = if op == "trash" {
                    json!(self.now)
                } else {
                    V::Null
                };
                self.put(
                    t,
                    &p["id"],
                    json!({"deleted_at_ms":x}),
                    if op == "trash" {
                        "Archived"
                    } else {
                        "Restored"
                    },
                )
            }
            _ => Err(err("COMMAND")),
        }
    }
}
