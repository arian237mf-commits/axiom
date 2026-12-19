use super::*;
impl Service<'_> {
    pub(super) fn backlog(&self) -> R<Vec<V>> {
        self.query("SELECT t.id,t.title,t.fixed,t.status,t.priority,t.goal_id,t.project_id,t.due_date,t.estimated_minutes,t.occurrence_key,
        CASE WHEN t.fixed=1 THEN 'missed_fixed' WHEN t.priority='critical' THEN 'essential'
        WHEN t.occurrence_key IS NOT NULL THEN 'expired'
        WHEN p.status IN ('completed','archived') OR g.deleted_at_ms IS NOT NULL THEN 'obsolete'
        WHEN t.estimated_minutes>15 THEN 'split' ELSE 'defer' END triage
        FROM tasks t LEFT JOIN projects p ON p.id=t.project_id LEFT JOIN goals g ON g.id=t.goal_id
        WHERE t.deleted_at_ms IS NULL AND (t.due_date<?1 OR t.due_at_ms<?2) AND t.status NOT IN ('cancelled','done')
        AND (coalesce(t.snoozed_until,'')<=?1 OR t.fixed=1) AND NOT EXISTS (SELECT 1 FROM recurrence_rules rr WHERE rr.task_id=t.id AND rr.deleted_at_ms IS NULL)
        ORDER BY t.fixed IS 1 DESC,t.priority IS 'critical' DESC,t.due_date,t.id",&[json!(self.today),json!(self.now)])
    }
    pub(crate) fn navigation(&self, p: &V, report: &V) -> R<V> {
        let accepted=self.one("SELECT id,timezone,plan_version_id,revision_no,json_extract(proposal_json,'$.constraints') constraints_json FROM daily_plans WHERE local_date=? ORDER BY revision_no DESC LIMIT 1",&[json!(self.today)])?;
        let mut cfg = p["input"].clone();
        if cfg.is_null()
            && accepted["constraints_json"].is_string()
            && accepted["timezone"] == self.tz.to_string()
        {
            cfg = parse(&accepted["constraints_json"])?;
        }
        if cfg.is_null() {
            cfg = json!({});
        }
        check(cfg.is_object(), "FIELDS")?;
        cfg["date"] = json!(self.today);
        let recovery = report["recover"] == true;
        if cfg["mode"].is_null() {
            cfg["mode"] = json!(if recovery { "minimum" } else { "standard" });
        }
        let mut unknown = vec![];
        let plan = match self.proposal(&cfg) {
            Err(e) if e.code == "UNKNOWN_CAPACITY" => {
                unknown.push("capacity");
                V::Null
            }
            r => json!(r?),
        };
        let active = self.series()?["active_version_id"].clone();
        let goals = self.progress_tree(self.today)?;
        let mut goal_blockers = vec![];
        let mut goal_risks = vec![];
        if active.is_string() {
            let doc = parse(&self.get("plan_versions", &active)?["snapshot_json"])?;
            let by_key: HashMap<_, _> = goals
                .iter()
                .map(|g| (s(&g["goal"]["stable_id"]), g))
                .collect();
            for dep in list(&doc["goal_dependencies"]) {
                let Some(pre) = by_key.get(s(&dep["prerequisite_key"])) else {
                    continue;
                };
                if pre["value"].as_f64() != Some(1.) || pre["coverage"].as_f64() != Some(1.) {
                    goal_blockers.push(json!({"goal_key":dep["goal_key"],"prerequisite_key":dep["prerequisite_key"],"title":pre["goal"]["title"],"level":pre["value"],"coverage":pre["coverage"]}));
                }
            }
            for goal in &goals {
                for part in std::iter::once(goal).chain(list(&goal["milestones"])) {
                    let data = if part["goal"].is_object() {
                        &part["goal"]
                    } else {
                        part
                    };
                    if date(&data["due_date"]).is_ok_and(|d| d <= self.today + Duration::days(7))
                        && (part["value"].as_f64() != Some(1.)
                            || part["coverage"].as_f64() != Some(1.))
                    {
                        goal_risks.push(json!({"id":data["id"],"title":data["title"],"due_date":data["due_date"],"value":part["value"],"coverage":part["coverage"]}));
                    }
                }
            }
        }
        if active.is_null() {
            unknown.push("strategy");
        }
        let alignment = &report["distribution"];
        if alignment["drift"].is_null() {
            unknown.push("alignment");
        }
        let last=self.one("SELECT s.id,s.title,s.local_date,s.next_action,s.bookmark,s.task_id,s.resource_id,k.id node_id,s.project_id,l.id language_id,CASE WHEN l.id IS NOT NULL THEN sk.id END skill_id,s.continuation,
 CASE WHEN p.deleted_at_ms IS NOT NULL OR p.status IN ('archived','completed','paused') THEN 1 ELSE 0 END project_closed,
 CASE WHEN r.deleted_at_ms IS NOT NULL THEN 1 ELSE 0 END resource_missing,
 EXISTS(SELECT 1 FROM tasks t WHERE t.id=s.task_id AND t.deleted_at_ms IS NULL AND t.status IN ('todo','in_progress') AND (p.id IS NULL OR p.status='active') AND p.deleted_at_ms IS NULL) can_resume_task FROM study_sessions s LEFT JOIN knowledge_nodes k ON k.id=s.node_id AND k.deleted_at_ms IS NULL LEFT JOIN languages l ON l.id=s.language_id AND l.deleted_at_ms IS NULL LEFT JOIN language_skills sk ON sk.id=s.skill_id AND sk.deleted_at_ms IS NULL LEFT JOIN projects p ON p.id=s.project_id LEFT JOIN resources r ON r.id=s.resource_id WHERE s.deleted_at_ms IS NULL AND coalesce(s.continuation,'')<>'finished' ORDER BY s.end_at_ms DESC,s.id LIMIT 1",&[])?;
        if !list(&report["series"]).iter().any(|d| n(&d["seconds"]) > 0) {
            unknown.push("activity");
        }
        let cutoff = self.today
            - Duration::days(
                self.settings["fresh_days"]
                    .as_i64()
                    .unwrap_or(90)
                    .clamp(1, 3650),
            );
        if self.one("SELECT id FROM assessments WHERE deleted_at_ms IS NULL AND assessed_date BETWEEN ? AND ? LIMIT 1",&[json!(cutoff),json!(self.today)])?.is_null(){unknown.push("assessment");}
        let mut needs = self.requirements()?;
        for row in &mut needs {
            row["stale"] = json!(date(&row["effective_date"]).ok().map(|d| d < cutoff));
            row["ready"] = json!(row["level"].as_i64().unwrap_or(-1) >= n(&row["required"]));
        }
        let deps = self.dependencies()?;
        let exams: Vec<_> = self
            .calendar(
                self.today,
                self.today
                    + Duration::days(
                        self.settings["exam_days"]
                            .as_i64()
                            .unwrap_or(21)
                            .clamp(1, 93),
                    ),
            )?
            .into_iter()
            .filter(|e| e["kind"] == "exam" && n(&e["end_at_ms"]) > self.now)
            .collect();
        let projects=self.query("SELECT id,title,goal_id,next_action,budget_minutes FROM projects WHERE deleted_at_ms IS NULL AND status='active' ORDER BY id",&[])?;
        let horizon = self.today + Duration::days(7);
        let risks=self.query("SELECT id,title,due_date,due_time,fixed,goal_id,project_id,milestone_id FROM tasks WHERE due_date<=? AND status NOT IN ('done','cancelled') AND deleted_at_ms IS NULL AND NOT EXISTS(SELECT 1 FROM recurrence_rules r WHERE r.task_id=tasks.id AND r.deleted_at_ms IS NULL) ORDER BY due_date,due_time,id",&[json!(horizon)])?;
        let mut actions = vec![];
        for b in list(&plan["blocks"]) {
            let mut action = b.clone();
            let mut why = vec![];
            if b["review"] == true {
                why.push("review_due");
            } else {
                let t = self.get("tasks", &b["id"])?;
                if t["fixed"] == 1 {
                    why.push("fixed");
                }
                if t["goal_id"].is_string() {
                    why.push("goal");
                }
                if t["project_id"].is_string() {
                    why.push("project");
                }
                if t["due_date"].is_string() {
                    why.push("deadline");
                }
                if needs.iter().any(|d| d["task_id"] == b["id"]) {
                    why.push("prerequisite");
                }
                if deps.iter().any(|d| d["prerequisite"] == b["id"]) {
                    why.push("unlock");
                }
                if exams
                    .iter()
                    .any(|e| e["area_id"].is_string() && e["area_id"] == t["area_id"])
                {
                    why.push("exam");
                }
                for key in [
                    "goal_id",
                    "milestone_id",
                    "area_id",
                    "project_id",
                    "resource_id",
                    "next_action",
                    "due_date",
                ] {
                    action[key] = t[key].clone();
                }
            }
            why.push("fits");
            action["reasons"] = json!(why);
            action["restart_minutes"] = json!(n(&b["estimate"]).min(15));
            actions.push(action);
        }
        let due = self.due_count()?;
        let active_focus = self.active()?;
        let mut restart = V::Null;
        if cfg["mode"] != "rest"
            && active_focus.is_null()
            && let Some(action) = actions
                .iter()
                .find(|a| a["review"] != true && n(&a["estimate"]) >= 5)
        {
            restart = json!({"task_id":action["id"],"title":action["title"],"start":action["start"],"minutes":5,"resource_id":action["resource_id"]});
        }
        let deferred = (due - actions.iter().filter(|r| r["review"] == true).count() as i64).max(0);
        let paused=self.one("SELECT id FROM interruptions WHERE status='pause' AND deleted_at_ms IS NULL AND start_date<=?1 AND coalesce(end_date,?1)>=?1 LIMIT 1",&[json!(self.today)])?;
        let mut adjust = vec![];
        if deferred > 0 {
            adjust.push("review_queue");
        }
        if !list(&plan["conflicts"]).is_empty() {
            adjust.push("replan");
        }
        if needs.iter().any(|r| r["ready"] == false) {
            adjust.push("prerequisite");
        }
        if needs.iter().any(|r| r["stale"] == true) {
            adjust.push("reassess");
        }
        if !projects.is_empty() && (deferred > 0 || !exams.is_empty() || !risks.is_empty()) {
            adjust.push("research_scope");
        }
        if report["comparison"]["recommend"] == true {
            adjust.push("review_alignment");
        }
        if recovery {
            adjust.push("recovery");
        }
        let state = if paused.is_object() {
            "pause"
        } else if recovery {
            "recovery"
        } else if plan.is_null() {
            "unknown"
        } else if !list(&plan["conflicts"]).is_empty() {
            "conflict"
        } else if actions.is_empty() {
            "idle"
        } else {
            "ready"
        };
        let backlog = if recovery { self.backlog()? } else { vec![] };
        Ok(
            json!({"state":state,"accepted":accepted,"goal_prerequisites":goal_blockers,"goal_risks":goal_risks,"focus":active_focus,"restart_step":restart,"revision":self.rev,"date":self.today,"version":active,"goals":goals,"deadlines":risks,"exams":exams,"dependencies":deps,"requirements":needs,"due":due,"deferred_reviews":deferred,"projects":projects,"exceptions":report["exceptions"],"alignment":alignment,"restart":report["restart"],"previous":last,"backlog":backlog,"adjustments":adjust,"missing":unknown,"recommended":actions.first(),"actions":actions,"capacity":plan["capacity"],"conflicts":plan["rejected"],"proposal":plan,"input":cfg}),
        )
    }
}
