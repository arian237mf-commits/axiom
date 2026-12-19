use super::*;

impl Service<'_> {
    pub(super) fn validate_skill(&self, skill: &V, language: &V) -> R<()> {
        if skill.is_string() {
            let row = self.get("language_skills", skill)?;
            check(row["language_id"] == *language, "LANGUAGE")?;
            self.get("languages", language)?;
        }
        Ok(())
    }
    pub(super) fn academic_fields(&self, t: &str, id: &V, d: &mut V, old: &V) -> R<()> {
        let mut r = old.clone();
        for (k, v) in d.as_object().unwrap() {
            r[k] = v.clone();
        }
        match t {
            "study_sessions" | "flashcards" | "language_records" => {
                if r["skill_id"].is_string() && r["language_id"].is_null() {
                    let skill = self.get("language_skills", &r["skill_id"])?;
                    d["language_id"] = skill["language_id"].clone();
                    r["language_id"] = skill["language_id"].clone();
                }
                self.validate_skill(&r["skill_id"], &r["language_id"])?;
                if t == "language_records" {
                    check(date(&r["local_date"])? <= self.today, "FUTURE")?;
                    if r["session_id"].is_string() {
                        let session = self.get("study_sessions", &r["session_id"])?;
                        check(
                            session["language_id"] == r["language_id"]
                                && (session["skill_id"].is_null()
                                    || session["skill_id"] == r["skill_id"]),
                            "LANGUAGE",
                        )?;
                    }
                }
                if t == "study_sessions" {
                    if id.is_string() {
                        check(self.one("SELECT 1 FROM assessments WHERE session_id=?1 AND deleted_at_ms IS NULL AND ((?2 IS NOT NULL AND node_id IS NOT NULL AND node_id<>?2) OR (?3 IS NOT NULL AND language_skill_id IS NOT NULL AND language_skill_id<>?3))
                        UNION ALL SELECT 1 FROM problem_records WHERE session_id=?1 AND deleted_at_ms IS NULL AND ?2 IS NOT NULL AND node_id IS NOT NULL AND node_id<>?2 LIMIT 1",&[id.clone(),r["node_id"].clone(),r["skill_id"].clone()])?.is_null(),"EVIDENCE")?;
                        check(self.one("SELECT 1 FROM language_records WHERE session_id=?1 AND deleted_at_ms IS NULL AND (language_id IS NOT ?2 OR (?3 IS NOT NULL AND skill_id IS NOT ?3)) LIMIT 1",&[id.clone(),r["language_id"].clone(),r["skill_id"].clone()])?.is_null(),"LANGUAGE")?;
                    }
                    if r["task_id"].is_string()
                        && (old.is_null()
                            || old["task_id"] != r["task_id"]
                            || old["project_id"] != r["project_id"])
                    {
                        let task = self.get("tasks", &r["task_id"])?;
                        check(
                            task["project_id"].is_null()
                                || r["project_id"].is_null()
                                || task["project_id"] == r["project_id"],
                            "PROJECT",
                        )?;
                        for f in ["goal_id", "project_id", "area_id", "resource_id"] {
                            if r[f].is_null() && task[f].is_string() {
                                d[f] = task[f].clone();
                            }
                        }
                    }
                }
                if t == "flashcards" {
                    check(self.card_duplicate(&r, id)?.is_null(), "CARD_DUPLICATE")?;
                }
            }
            "language_skills" if !old.is_null() && r["language_id"] != old["language_id"] => {
                check(self.one("SELECT id FROM study_sessions WHERE skill_id=?1 UNION ALL SELECT id FROM flashcards WHERE skill_id=?1 UNION ALL SELECT id FROM focus_contexts WHERE skill_id=?1 LIMIT 1",std::slice::from_ref(id))?.is_null(),"LANGUAGE")?;
            }
            "assessments" => {
                if r["session_id"].is_string() {
                    let session = self.get("study_sessions", &r["session_id"])?;
                    check(
                        r["node_id"].is_null()
                            || session["node_id"].is_null()
                            || session["node_id"] == r["node_id"],
                        "EVIDENCE",
                    )?;
                    check(
                        r["language_skill_id"].is_null()
                            || session["skill_id"].is_null()
                            || session["skill_id"] == r["language_skill_id"],
                        "LANGUAGE",
                    )?;
                }
                if r["cefr"].is_string() {
                    check(
                        r["language_skill_id"].is_string()
                            && !s(&r["source"]).trim().is_empty()
                            && !s(&r["rubric"]).trim().is_empty()
                            && !matches!(s(&r["type"]), "self" | "self_report"),
                        "ASSESSMENT",
                    )?;
                }
                if id.is_string() && old["node_id"] != r["node_id"] {
                    check(
                        self.one(
                            "SELECT id FROM remediations WHERE assessment_id=?",
                            std::slice::from_ref(id),
                        )?
                        .is_null(),
                        "ASSESSMENT_LINK",
                    )?;
                }
            }
            "problem_records" if r["session_id"].is_string() => {
                let session = self.get("study_sessions", &r["session_id"])?;
                check(
                    r["node_id"].is_null()
                        || session["node_id"].is_null()
                        || r["node_id"] == session["node_id"],
                    "EVIDENCE",
                )?;
            }
            _ => {}
        }
        Ok(())
    }
    pub(super) fn correct_duration(&self, p: &V) -> R<V> {
        let id = &p["id"];
        let session = self.get("study_sessions", id)?;
        let seconds = n(&p["seconds"]);
        check(!s(&p["reason"]).trim().is_empty(), "REASON")?;
        check((1..=86400).contains(&seconds), "DURATION")?;
        let mut patch = json!({"duration_seconds":seconds});
        if session["focus_session_id"].is_string() {
            // Never add unverified time or rearrange the timer's original interval.
            let timer = self.get("focus_sessions", &session["focus_session_id"])?;
            check(
                timer["state"] == "finished" && seconds <= n(&timer["confirmed_seconds"]),
                "FOCUS_TIME",
            )?;
        } else {
            let start = n(&session["start_at_ms"]);
            let end = start + seconds * 1000;
            self.check_session(start, end, id)?;
            patch["end_at_ms"] = json!(end);
        }
        self.put_context(
            "study_sessions",
            id,
            patch,
            "StudyDurationCorrected",
            json!({"reason":p["reason"]}),
        )
    }
    pub(super) fn topic_review(&self, node: &V) -> R<(V, bool)> {
        self.get("knowledge_nodes", node)?;
        let old=self.one("SELECT id FROM review_items WHERE node_id=? AND deleted_at_ms IS NULL AND active IS NOT 0 ORDER BY due_date,id LIMIT 1",std::slice::from_ref(node))?;
        if old.is_object() {
            return Ok((old["id"].clone(), false));
        }
        Ok((self.save(&json!({"table":"review_items","data":{"node_id":node,"due_date":self.today,"active":1}}))?,true))
    }
    pub(super) fn corrective_review(&self, p: &V) -> R<V> {
        let exam = self.get("assessments", &p["id"])?;
        let node = &exam["node_id"];
        check(
            node.is_string() && !s(&p["title"]).trim().is_empty(),
            "ASSESSMENT",
        )?;
        check((1..=1440).contains(&n(&p["minutes"])), "ESTIMATE")?;
        let old = self.one(
            "SELECT * FROM remediations WHERE assessment_id=? AND deleted_at_ms IS NULL",
            std::slice::from_ref(&p["id"]),
        )?;
        if old.is_object() {
            let task = self.get("tasks", &old["task_id"])?;
            if task["status"] == "cancelled"
                && task["reason"] == "AssessmentWithdrawn"
                && exam["result"] != "pass"
            {
                self.put(
                    "tasks",
                    &task["id"],
                    json!({"status":"todo","reason":null}),
                    "RemediationResumed",
                )?;
            }
            let review=self.one("SELECT id FROM review_items WHERE id=? AND active IS NOT 0 AND deleted_at_ms IS NULL",std::slice::from_ref(&old["review_item_id"]))?;
            if review.is_null() && exam["result"] != "pass" {
                if self.one("SELECT id FROM review_items WHERE id=?1 AND deleted_at_ms IS NULL AND active=0 AND EXISTS(SELECT 1 FROM audit_log WHERE entity_id=?1 AND action='CorrectiveReviewWithdrawn' AND revision_after=review_items.revision) AND NOT EXISTS(SELECT 1 FROM review_items WHERE node_id=?2 AND active IS NOT 0 AND deleted_at_ms IS NULL)",&[old["review_item_id"].clone(),node.clone()])?.is_object(){
                    self.put("review_items",&old["review_item_id"],json!({"active":1,"due_date":self.today}),"RemediationResumed")?;
                    return Ok(task["id"].clone());
                }
                let (id, own) = self.topic_review(node)?;
                self.put(
                    "remediations",
                    &old["id"],
                    json!({"review_item_id":id,"owns_review":i64::from(own)}),
                    "ReviewReplaced",
                )?;
            }
            return Ok(task["id"].clone());
        }
        check(exam["result"] != "pass", "ASSESSMENT")?;
        let (review, own) = self.topic_review(node)?;
        let session=self.one("SELECT s.goal_id,s.area_id,s.resource_id,p.id project_id FROM study_sessions s LEFT JOIN projects p ON p.id=s.project_id AND p.status='active' AND p.deleted_at_ms IS NULL WHERE s.id=? AND s.deleted_at_ms IS NULL",std::slice::from_ref(&exam["session_id"]))?;
        let linked = |k: &str| {
            if exam[k].is_string() {
                exam[k].clone()
            } else {
                session[k].clone()
            }
        };
        let task=self.save(&json!({"table":"tasks","data":{"title":p["title"],"status":"todo","next_action":p["title"],"project_id":session["project_id"],"goal_id":session["goal_id"],"area_id":linked("area_id"),"resource_id":linked("resource_id"),"estimated_minutes":p["minutes"],"description":format!("{} · {}",s(&exam["title"]),s(&exam["id"]))}}))?;
        self.save(&json!({"table":"task_knowledge_links","data":{"task_id":task,"node_id":node,"hard":0}}))?;
        self.put("remediations",&V::Null,json!({"assessment_id":exam["id"],"task_id":task,"review_item_id":review,"owns_review":i64::from(own)}),"RemediationRequested")?;
        Ok(task)
    }
    pub(super) fn withdraw_remediation(&self, id: &V) -> R<()> {
        let link = self.one(
            "SELECT * FROM remediations WHERE assessment_id=?",
            std::slice::from_ref(id),
        )?;
        if link.is_null() {
            return Ok(());
        }
        let task = &link["task_id"];
        // Never retract user-edited, started or historically completed work.
        if self.one("SELECT id FROM tasks WHERE id=?1 AND status='todo' AND (revision=1 OR EXISTS(SELECT 1 FROM audit_log WHERE entity_id=?1 AND action='RemediationResumed' AND revision_after=tasks.revision)) AND deleted_at_ms IS NULL
            AND NOT EXISTS(SELECT 1 FROM focus_sessions WHERE task_id=?1)
            AND NOT EXISTS(SELECT 1 FROM study_sessions WHERE task_id=?1)
            AND NOT EXISTS(SELECT 1 FROM task_dependencies WHERE prerequisite_task_id=?1 AND deleted_at_ms IS NULL)",std::slice::from_ref(task))?.is_object(){
            self.put("tasks",task,json!({"status":"cancelled","reason":"AssessmentWithdrawn"}),"CorrectiveTaskWithdrawn")?;
            self.revise_slots(task,&V::Null,&V::Null)?;
        }
        let review = &link["review_item_id"];
        if self.one("SELECT id FROM review_items WHERE id=?1 AND (revision=1 OR EXISTS(SELECT 1 FROM audit_log WHERE entity_id=?1 AND action='RemediationResumed' AND revision_after=review_items.revision)) AND deleted_at_ms IS NULL
            AND EXISTS(SELECT 1 FROM remediations WHERE review_item_id=?1 AND owns_review=1)
            AND NOT EXISTS(SELECT 1 FROM remediations m JOIN assessments a ON a.id=m.assessment_id WHERE m.review_item_id=?1 AND m.assessment_id<>?2 AND a.deleted_at_ms IS NULL AND a.result<>'pass')
            AND NOT EXISTS(SELECT 1 FROM review_logs WHERE review_item_id=?1)",&[review.clone(),id.clone()])?.is_object(){
            self.put("review_items",review,json!({"active":0}),"CorrectiveReviewWithdrawn")?;
        }
        Ok(())
    }
    pub(crate) fn record_history(&self, p: &V) -> R<V> {
        let table = s(&p["table"]);
        check(
            matches!(
                table,
                "projects"
                    | "ideas"
                    | "experiments"
                    | "experiment_results"
                    | "assessments"
                    | "study_sessions"
                    | "language_skills"
                    | "language_records"
                    | "flashcards"
                    | "resources"
            ),
            "TABLE",
        )?;
        self.get(table, &p["id"])?;
        Ok(json!(self.query("SELECT a.action,a.at_ms,a.revision_after,json_object('prior',json_extract(a.diff_json,'$.before'),'changes',json(e.payload_json)) diff_json,json_extract(a.diff_json,'$.reason') reason FROM audit_log a LEFT JOIN sync_events e ON e.event_id=a.id WHERE a.entity_type=? AND a.entity_id=? ORDER BY a.revision_after DESC,a.at_ms DESC,a.id",&[p["table"].clone(),p["id"].clone()])?))
    }
}
