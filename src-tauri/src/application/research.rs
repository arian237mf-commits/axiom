use super::*;
impl Service<'_> {
    pub(crate) fn project_report(&self, id: &V) -> R<V> {
        let project = self.get("projects", id)?;
        let arg = std::slice::from_ref(id);
        Ok(json!({"project":project,
          "experiments":self.query("SELECT * FROM experiments WHERE project_id=? AND deleted_at_ms IS NULL ORDER BY created_at_ms,id",arg)?,
          "results":self.query("SELECT r.* FROM experiment_results r JOIN experiments e ON e.id=r.experiment_id WHERE e.project_id=? AND r.deleted_at_ms IS NULL ORDER BY observed_date,r.id",arg)?,
          "tasks":self.query("SELECT id,title,status,next_action,due_date,estimated_minutes FROM tasks WHERE project_id=? AND deleted_at_ms IS NULL ORDER BY sort_order,id",arg)?,
          "resources":self.query("SELECT DISTINCT r.id,r.title,r.reference_text,r.doi FROM resources r WHERE r.id IN (SELECT resource_id FROM resource_links WHERE project_id=?1 AND deleted_at_ms IS NULL UNION SELECT resource_id FROM projects WHERE id=?1 UNION SELECT resource_id FROM attachments WHERE project_id=?1 AND deleted_at_ms IS NULL)",arg)?,
          "files":self.query("SELECT id,original_name,mime,sha256,size_bytes,managed FROM attachments WHERE project_id=? AND deleted_at_ms IS NULL",arg)?}))
    }
    pub(super) fn project_step(&self, p: &V) -> R<V> {
        let project = self.get("projects", &p["id"])?;
        let step = s(&p["step"]).trim();
        check(
            project["status"] == "active"
                && !step.is_empty()
                && (1..=1440).contains(&n(&p["minutes"])),
            "PROJECT",
        )?;
        let old=self.one("SELECT id FROM tasks WHERE project_id=? AND title=? AND deleted_at_ms IS NULL AND status NOT IN ('done','cancelled') ORDER BY id LIMIT 1",&[p["id"].clone(),json!(step)])?;
        if project["next_action"] != step {
            self.put(
                "projects",
                &p["id"],
                json!({"next_action":step,"execution_state":"actionable"}),
                "ProjectDecomposed",
            )?;
        }
        if old.is_object() {
            return Ok(old["id"].clone());
        }
        self.save(&json!({"table":"tasks","data":{"project_id":p["id"],"title":step,"next_action":step,"estimated_minutes":p["minutes"],"status":"todo","goal_id":project["goal_id"],"area_id":project["area_id"],"resource_id":project["resource_id"],"due_date":p["due_date"]}}))
    }
    pub(super) fn failure(&self, p: &V) -> R<V> {
        let experiment = self.get("experiments", &p["id"])?;
        let id = &experiment["project_id"];
        let project = self.get("projects", id)?;
        let stop = !s(&p["stop_reason"]).trim().is_empty();
        check(
            ["hypothesis", "performed", "notes"]
                .iter()
                .all(|&k| !s(&p[k]).trim().is_empty())
                && stop == s(&p["next_action"]).trim().is_empty(),
            "LESSON",
        )?;
        check(
            !matches!(s(&project["status"]), "archived" | "completed")
                && date(&p["observed_date"])? <= self.today,
            "PROJECT",
        )?;
        self.put(
            "experiments",
            &p["id"],
            json!({"hypothesis":p["hypothesis"],"notes":p["performed"],"status":"failed"}),
            "FailureDocumented",
        )?;
        let result=self.save(&json!({"table":"experiment_results","data":{"experiment_id":p["id"],"outcome":"negative","observed_date":p["observed_date"],"metric_name":p["metric_name"],"unit":p["unit"],"value":p["value"],"evidence_ref":p["evidence_ref"],"notes":p["notes"],"next_action":p["next_action"],"stop_reason":p["stop_reason"]}}))?;
        if stop {
            self.save(&json!({"table":"projects","id":id,"data":{"status":"paused","reason":p["stop_reason"],"next_action":null}}))?;
        } else if p["schedule"] == true {
            self.project_step(&json!({"id":id,"step":p["next_action"],"minutes":p["minutes"]}))?;
        } else {
            self.save(
                &json!({"table":"projects","id":id,"data":{"next_action":p["next_action"]}}),
            )?;
        }
        Ok(result)
    }
    pub(super) fn suspend_project(&self, id: &V) -> R<()> {
        for row in self.query("SELECT id FROM tasks WHERE project_id=? AND deleted_at_ms IS NULL AND status NOT IN ('done','cancelled') ORDER BY id",std::slice::from_ref(id))?{
            self.revise_slots(&row["id"],&V::Null,&V::Null)?;
        }
        Ok(())
    }
    pub(crate) fn idea_queue(&self) -> R<V> {
        Ok(json!(self.query("SELECT i.*, (SELECT group_concat(g.title,' · ') FROM idea_goals x JOIN goals g ON g.id=x.goal_id WHERE x.idea_id=i.id AND x.deleted_at_ms IS NULL) goals FROM ideas i WHERE deleted_at_ms IS NULL AND status NOT IN ('archived','converted') AND converted_project_id IS NULL AND eligible_review_date<=? ORDER BY CASE priority WHEN 'critical' THEN 0 WHEN 'high' THEN 1 WHEN 'low' THEN 3 ELSE 2 END,eligible_review_date,id",&[json!(self.today)])?))
    }
    pub(super) fn defer_idea(&self, p: &V) -> R<V> {
        let idea = self.get("ideas", &p["id"])?;
        let day = date(&p["date"])?;
        check(
            day > self.today
                && idea["converted_project_id"].is_null()
                && idea["status"] != "archived",
            "DATE",
        )?;
        self.put(
            "ideas",
            &p["id"],
            json!({"status":"incubating","eligible_review_date":day}),
            "IdeaDeferred",
        )
    }
    fn project_limit(&self, override_cap: bool) -> R<()> {
        let cap = self.settings["project_cap"]
            .as_i64()
            .unwrap_or(1)
            .clamp(1, 100);
        check(
            override_cap
                || scalar(
                    self.db,
                    "SELECT count(*) FROM projects WHERE deleted_at_ms IS NULL AND project_type='research' AND status='active'",
                )? < cap,
            "PROJECT_CAP",
        )
    }
    pub(crate) fn research(&self, t: &str, p: &V, d: &mut V, old: &V, event: &mut &str) -> R<()> {
        match t {
            "ideas" => {
                if !old.is_null() && d.get("eligible_review_date").is_some_and(V::is_null) {
                    check(old["eligible_review_date"].is_null(), "DATE")?;
                }
                check(
                    d["status"] != "converted" || old["status"] == "converted",
                    "CONVERT",
                )?;
                if old.is_null() {
                    *event = "IdeaCaptured";
                    if d["eligible_review_date"].is_null() {
                        d["eligible_review_date"] = json!(
                            self.today
                                + Duration::days(
                                    self.settings["idea_days"]
                                        .as_i64()
                                        .unwrap_or(7)
                                        .clamp(0, 365)
                                )
                        );
                    }
                }
            }
            "projects" => {
                let mut r = old.clone();
                for (k, v) in d.as_object().unwrap() {
                    r[k] = v.clone();
                }
                d["execution_state"] = json!(if s(&r["next_action"]).trim().is_empty() {
                    "needs_decomposition"
                } else {
                    "actionable"
                });
                if !old.is_null() && r["status"] != old["status"] && r["status"] != "active" {
                    self.suspend_project(&old["id"])?;
                }
                if r["status"] == "active"
                    && r["project_type"] == "research"
                    && (old["status"] != "active" || old["project_type"] != "research")
                {
                    self.project_limit(p["override"] == true)?;
                    if p["override"] == true {
                        *event = "ProjectCapOverride";
                    }
                }
                if r["status"] == "archived" {
                    *event = "ProjectArchived";
                }
                let stages = [
                    "literature",
                    "hypothesis",
                    "model",
                    "baseline",
                    "prototype",
                    "experiment",
                    "analysis",
                    "report",
                ];
                let index = |v: &V| stages.iter().position(|&x| x == s(v)).unwrap_or(0);
                if r["workflow_stage"] != old["workflow_stage"]
                    && index(&r["workflow_stage"]) != index(&old["workflow_stage"]) + 1
                    && !(old.is_null() && index(&r["workflow_stage"]) == 0)
                {
                    check(!s(&d["reason"]).trim().is_empty(), "REASON")?;
                }
            }
            "experiment_results" => {
                let field = |k: &str| d.get(k).unwrap_or(&old[k]);
                if field("outcome") == "negative" {
                    check(
                        !s(field("notes")).trim().is_empty()
                            && (!s(field("next_action")).trim().is_empty()
                                || !s(field("stop_reason")).trim().is_empty()),
                        "LESSON",
                    )?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub(crate) fn convert(&self, p: &V) -> R<V> {
        let i = self.get("ideas", &p["id"])?;
        check(i["converted_project_id"].is_null(), "CONVERTED")?;
        check(p["confirm"] == true, "CONFIRM")?;
        check(i["status"] != "archived", "CONVERT")?;
        let early = date(&i["eligible_review_date"])? > self.today;
        check(!early || p["early"] == true, "WAIT")?;
        let status = if p["activate"] == true {
            "active"
        } else {
            "draft"
        };
        if status == "active" {
            self.project_limit(p["override"] == true)?;
        }
        let goals=self.query("SELECT goal_id FROM idea_goals x JOIN goals g ON g.id=x.goal_id WHERE x.idea_id=? AND x.deleted_at_ms IS NULL AND g.deleted_at_ms IS NULL ORDER BY goal_id",std::slice::from_ref(&p["id"]))?;
        let goal = if p["goal_id"].is_string() {
            check(goals.iter().any(|v| v["goal_id"] == p["goal_id"]), "GOAL")?;
            p["goal_id"].clone()
        } else if goals.len() == 1 {
            goals[0]["goal_id"].clone()
        } else {
            V::Null
        };
        let project=self.put("projects",&V::Null,json!({"goal_id":goal,"execution_state":if s(&i["experiment"]).trim().is_empty(){"needs_decomposition"}else{"actionable"},"title":i["title"],"problem":i["body_md"],"area_id":i["area_id"],"status":status,"project_type":"research","workflow_stage":"literature","next_action":i["experiment"]}),if p["override"]==true{"ProjectCapOverride"}else{"ProjectCreated"})?;
        self.put(
            "ideas",
            &p["id"],
            json!({"status":"converted","converted_project_id":project}),
            if early {
                "IdeaWaitOverridden"
            } else {
                "IdeaConverted"
            },
        )?;
        Ok(project)
    }
}
