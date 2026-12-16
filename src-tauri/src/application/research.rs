use super::*;
impl Service<'_> {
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
            "experiment_results" if d["outcome"] == "negative" => {
                check(
                    !s(&d["notes"]).trim().is_empty() && !s(&d["next_action"]).trim().is_empty(),
                    "LESSON",
                )?;
            }
            _ => {}
        }
        Ok(())
    }
    pub(crate) fn convert(&self, p: &V) -> R<V> {
        let i = self.get("ideas", &p["id"])?;
        check(i["converted_project_id"].is_null(), "CONVERTED")?;
        check(p["confirm"] == true, "CONFIRM")?;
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
        let project=self.put("projects",&V::Null,json!({"title":i["title"],"problem":i["body_md"],"area_id":i["area_id"],"status":status,"project_type":"research","workflow_stage":"literature","next_action":i["experiment"]}),if p["override"]==true{"ProjectCapOverride"}else{"ProjectCreated"})?;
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
