use super::*;
impl Service<'_> {
    pub(crate) fn report(&self, p: &V) -> R<V> {
        let end = if p["to"].is_null() {
            self.today
        } else {
            date(&p["to"])?
        };
        let start = if p["from"].is_null() {
            end - Duration::days(6)
        } else {
            date(&p["from"])?
        };
        check(
            (0..=730).contains(&(end - start).num_days())
                && start.year() >= 1900
                && end.year() <= 2200,
            "RANGE",
        )?;
        let range = [json!(start), json!(end)];
        let args = [
            range[0].clone(),
            range[1].clone(),
            p["area"].clone(),
            p["goal"].clone(),
        ];
        let cond = "deleted_at_ms IS NULL AND local_date BETWEEN ?1 AND ?2 AND (?3 IS NULL OR area_id=?3) AND (?4 IS NULL OR goal_id=?4)";
        let daily=self.query(&format!("SELECT local_date day,sum(duration_seconds) seconds,sum(trim(coalesce(outcome,''))!='') outputs FROM study_sessions WHERE {cond} GROUP BY local_date ORDER BY local_date"),&args)?;
        let areas=self.query(&format!("WITH totals AS (SELECT coalesce(area_id,'') id,sum(duration_seconds) seconds FROM study_sessions WHERE {cond} GROUP BY area_id)
 SELECT a.id,a.title,coalesce(ar.target_bp,0) target,coalesce(t.seconds,0) seconds FROM life_areas a LEFT JOIN allocation_rules ar ON ar.area_id=a.id AND ar.deleted_at_ms IS NULL LEFT JOIN totals t ON t.id=a.id WHERE (a.deleted_at_ms IS NULL AND ar.id IS NOT NULL) OR t.id IS NOT NULL UNION ALL SELECT '',NULL,0,seconds FROM totals WHERE id=''"),&args)?;
        let mut distribution = self.allocation(start, end, areas, daily.len() as i64)?;
        // A selected goal or area is not the complete allocation denominator.
        let filtered = p["area"].is_string() || p["goal"].is_string();
        if filtered {
            distribution["drift"] = V::Null;
            distribution["status"] = json!("unknown");
            distribution["adjusted"] = V::Null;
        }
        let comparison = if filtered || p["compare"] == false || end > self.today {
            V::Null
        } else {
            self.drift_windows(end.min(self.today - Duration::days(1)), &distribution)?
        };
        let plans=self.query("SELECT local_date day,mode,revision_no,coalesce(json_extract(proposal_json,'$.committed_minutes'),json_extract(proposal_json,'$.total')) minutes,
 EXISTS(SELECT 1 FROM interruptions i WHERE i.deleted_at_ms IS NULL AND i.start_date<=d.local_date AND (i.end_date IS NULL OR i.end_date>=d.local_date) AND (i.status='pause' OR excluded_from_consistency=1)) paused
 FROM daily_plans d WHERE local_date BETWEEN ? AND ? ORDER BY day,revision_no",&range)?;
        let mut series = vec![];
        let (mut count, mut met, mut missed, mut actual, mut baseline, mut adjusted) =
            (0, 0, 0, 0, 0, 0);
        for i in 0..=(end - start).num_days() {
            let d = start + Duration::days(i);
            let day = json!(d);
            let mut matches = plans.iter().filter(|v| v["day"] == day);
            let first = matches.next();
            let last = matches.next_back().or(first);
            let logged = daily.iter().find(|v| v["day"] == day);
            actual += logged.map(|x| n(&x["seconds"])).unwrap_or(0);
            baseline += first.map(|x| n(&x["minutes"])).unwrap_or(0);
            adjusted += last.map(|x| n(&x["minutes"])).unwrap_or(0);
            if d < self.today
                && last.is_some_and(|x| {
                    x["mode"] != "rest" && x["paused"] == 0 && n(&x["minutes"]) > 0
                })
            {
                count += 1;
                if logged.is_some() {
                    met += 1;
                    missed = 0
                } else {
                    missed += 1
                }
            }
            series.push(json!({"day":day,"seconds":logged.map(|x|&x["seconds"]),"outputs":logged.map(|x|&x["outputs"]),"base":first.map(|x|&x["minutes"]),"adjusted":last.map(|x|&x["minutes"]),"cumulative":[baseline,adjusted,actual as f64/60.]}));
        }
        let restart=self.one("WITH committed AS (
 SELECT p.local_date FROM daily_plans p WHERE p.local_date<?1 AND p.revision_no=(SELECT max(revision_no) FROM daily_plans q WHERE q.local_date=p.local_date)
 AND p.mode<>'rest' AND (coalesce(json_extract(p.proposal_json,'$.committed_minutes'),json_extract(p.proposal_json,'$.total'))>0
 OR EXISTS(SELECT 1 FROM daily_plans d JOIN daily_plan_items it ON it.daily_plan_id=d.id JOIN tasks t ON t.id=it.task_id
 WHERE d.local_date=json_extract(p.proposal_json,'$.continuing_from') AND d.revision_no=(SELECT max(x.revision_no) FROM daily_plans x WHERE x.local_date=d.local_date)
 AND it.planned_status='committed' AND t.deleted_at_ms IS NULL AND t.status IN ('todo','in_progress') AND coalesce(t.snoozed_until,'')<=p.local_date)) AND NOT EXISTS(SELECT 1 FROM interruptions i WHERE i.deleted_at_ms IS NULL AND p.local_date BETWEEN i.start_date AND coalesce(i.end_date,p.local_date) AND (i.status='pause' OR i.excluded_from_consistency=1)))
 SELECT count(*) missed,max(local_date) last FROM committed WHERE local_date>coalesce((SELECT max(local_date) FROM study_sessions WHERE deleted_at_ms IS NULL AND local_date<=?1),'')
 AND local_date>coalesce((SELECT max(p.local_date) FROM daily_plans p JOIN daily_plan_items i ON i.daily_plan_id=p.id JOIN tasks t ON i.task_id=t.id WHERE t.status='done' AND t.deleted_at_ms IS NULL AND p.local_date<?1),'')
 AND local_date>coalesce((SELECT max(json_extract(proposal_json,'$.input.date')) FROM recovery_runs),'')",&[json!(self.today)])?;
        let paused=self.one("SELECT 1 paused FROM interruptions WHERE status='pause' AND deleted_at_ms IS NULL AND start_date<=?1 AND coalesce(end_date,?1)>=?1 LIMIT 1",&[json!(self.today)])?.is_object();
        if p["summary_only"] == true {
            return Ok(
                json!({"from":start,"to":end,"version":self.series()?["active_version_id"],"series":series,"distribution":distribution,"comparison":comparison,"outputs":daily.iter().map(|x|n(&x["outputs"])).sum::<i64>(),"restart":restart,"recover":!paused && n(&restart["missed"])>=self.settings["recovery_days"].as_i64().unwrap_or(3).max(1),"exceptions":self.query("SELECT start_date,end_date,status,capacity_override FROM interruptions WHERE deleted_at_ms IS NULL AND start_date<=?2 AND coalesce(end_date,?2)>=?1",&range)?}),
            );
        }
        let completion=self.one("WITH committed AS (SELECT DISTINCT i.task_id FROM daily_plan_items i JOIN daily_plans d ON d.id=i.daily_plan_id WHERE i.planned_status IS NOT 'stretch' AND d.local_date BETWEEN ?1 AND ?2 AND d.revision_no=(SELECT max(revision_no) FROM daily_plans WHERE local_date=d.local_date))
 SELECT count(*) due, sum(status='done') done,sum(status='cancelled') cancelled FROM tasks WHERE id IN committed AND due_date<=min(?2,?3) AND deleted_at_ms IS NULL",&[range[0].clone(),range[1].clone(),json!(self.today)])?;
        let reviews = self.one(
            "SELECT count(*) count FROM review_logs WHERE local_date BETWEEN ? AND ?",
            &range,
        )?;
        let outcomes=self.query("SELECT p.id,p.title,r.outcome,count(*) observations FROM experiment_results r JOIN experiments e ON e.id=r.experiment_id JOIN projects p ON p.id=e.project_id WHERE r.deleted_at_ms IS NULL AND e.deleted_at_ms IS NULL AND p.deleted_at_ms IS NULL AND r.observed_date BETWEEN ? AND ? GROUP BY p.id,r.outcome ORDER BY p.title,p.id,r.outcome",&range)?;
        let recall=self.query("SELECT outcome,count(*) attempts,sum(due_before<local_date) late FROM review_logs WHERE local_date BETWEEN ? AND ? GROUP BY outcome ORDER BY outcome",&range)?;
        let assessment=self.query("SELECT a.type,a.rubric,a.node_id,a.language_skill_id,a.area_id,coalesce(n.title,l.title,b.title) scope,a.assessed_date,a.result,count(*) observations FROM assessments a LEFT JOIN knowledge_nodes n ON n.id=a.node_id LEFT JOIN language_skills l ON l.id=a.language_skill_id LEFT JOIN life_areas b ON b.id=a.area_id WHERE a.deleted_at_ms IS NULL AND a.assessed_date BETWEEN ? AND ? GROUP BY a.type,a.rubric,a.node_id,a.language_skill_id,a.area_id,a.assessed_date,a.result ORDER BY a.assessed_date,a.type,a.rubric,a.node_id,a.language_skill_id,a.area_id,a.result",&range)?;
        let trends=self.query("WITH observations AS (SELECT a.id,a.type,a.rubric,a.conditions,a.node_id,a.area_id,a.language_skill_id,l.language_id,coalesce(n.title,l.title,b.title) scope,a.assessed_date,a.raw_score,a.max_score,a.raw_score*1.0/a.max_score fraction,a.created_at_ms
        FROM assessments a LEFT JOIN knowledge_nodes n ON n.id=a.node_id LEFT JOIN language_skills l ON l.id=a.language_skill_id LEFT JOIN life_areas b ON b.id=a.area_id
        WHERE a.deleted_at_ms IS NULL AND a.assessed_date BETWEEN ? AND ? AND a.max_score>0 AND a.raw_score IS NOT NULL AND trim(coalesce(a.rubric,''))!='' AND coalesce(a.node_id,a.area_id,a.language_skill_id) IS NOT NULL)
        SELECT *,lag(id) OVER comparable previous_id,lag(fraction) OVER comparable previous FROM observations WINDOW comparable AS (PARTITION BY type,rubric,conditions,node_id,area_id,language_skill_id,max_score ORDER BY assessed_date,created_at_ms,id) ORDER BY assessed_date,created_at_ms,id",&range)?;
        let results=self.query("WITH measurements AS (SELECT p.id project_id,p.title,e.id experiment_id,e.title experiment,e.dataset_ref,e.model_version,e.parameters_json,e.baseline_ref,e.seed,r.id,r.metric_name,r.unit,r.value,r.observed_date,r.outcome,r.evidence_ref,r.resource_id,r.created_at_ms
        FROM experiment_results r JOIN experiments e ON e.id=r.experiment_id JOIN projects p ON p.id=e.project_id WHERE e.deleted_at_ms IS NULL AND p.deleted_at_ms IS NULL AND r.deleted_at_ms IS NULL AND r.observed_date BETWEEN ? AND ? AND r.value IS NOT NULL AND trim(coalesce(r.unit,''))!='' AND trim(coalesce(e.dataset_ref,''))!='')
        SELECT *,lag(id) OVER comparable previous_id,lag(value) OVER comparable previous FROM measurements WINDOW comparable AS (PARTITION BY project_id,metric_name,unit,dataset_ref ORDER BY observed_date,created_at_ms,id) ORDER BY observed_date,created_at_ms,id",&range)?;
        let restarts=self.one("SELECT count(*) runs FROM recovery_runs WHERE json_extract(proposal_json,'$.input.date') BETWEEN ? AND ?",&range)?;
        let exceptions=self.query("SELECT start_date,end_date,status,capacity_override FROM interruptions WHERE deleted_at_ms IS NULL AND start_date<=?2 AND coalesce(end_date,?2)>=?1",&range)?;
        let deadlines=self.query("SELECT title,due_date FROM tasks WHERE due_date BETWEEN ? AND ? AND status NOT IN ('done','cancelled') AND deleted_at_ms IS NULL ORDER BY due_date LIMIT 50",&range)?;
        Ok(
            json!({"trends":trends,"measurements":results,"research":outcomes,"recall":recall,"assessments":assessment,"recovery_count":restarts["runs"],"filtered":filtered,"comparison":comparison,"from":start,"to":end,"generated_at_ms":self.now,"version":self.series()?["active_version_id"],"series":series,"distribution":distribution,"outputs":daily.iter().map(|x|n(&x["outputs"])).sum::<i64>(),"consistency":{"met":met,"planned":count,"unknown":count-met},"completion":completion,"review_count":reviews["count"],"missed":missed,"restart":restart,"recover":!paused && n(&restart["missed"])>=self.settings["recovery_days"].as_i64().unwrap_or(3).max(1),"exceptions":exceptions,"deadlines":deadlines}),
        )
    }
    // Compare consecutive, completed local weeks. Only an explicit review can change the plan.
    fn drift_windows(&self, end: Date, baseline: &V) -> R<V> {
        let mut windows = Vec::new();
        let mut high = 0;
        let threshold = self.settings["drift_review"].as_i64().unwrap_or(25);
        let info = self.settings["drift_info"].as_i64().unwrap_or(15);
        let width = self.settings["window_days"]
            .as_i64()
            .unwrap_or(7)
            .clamp(1, 90);
        for offset in [width, 0] {
            let to = end - Duration::days(offset);
            let from = to - Duration::days(width - 1);
            let range = [json!(from), json!(to)];
            let mut rows = baseline["areas"].as_object().cloned().unwrap_or_default();
            for area in rows.values_mut() {
                area["seconds"] = json!(0);
            }
            let totals=self.query("SELECT coalesce(area_id,'') id, sum(duration_seconds) seconds FROM study_sessions WHERE deleted_at_ms IS NULL AND local_date BETWEEN ? AND ? GROUP BY area_id",&range)?;
            for total in totals {
                let id = s(&total["id"]);
                rows.entry(id.to_string())
                    .or_insert_with(|| json!({"id":id,"target":0}))["seconds"] =
                    total["seconds"].clone();
            }
            let days=n(&self.one("SELECT count(distinct local_date) days FROM study_sessions WHERE deleted_at_ms IS NULL AND local_date BETWEEN ? AND ?",&range)?["days"]);
            let exception=self.one("SELECT id FROM interruptions WHERE deleted_at_ms IS NULL AND status in ('pause','exception') AND start_date<=?2 AND coalesce(end_date,?2)>=?1 LIMIT 1",&range)?.is_object();
            let data = self.allocation(from, to, rows.into_values().collect(), days)?;
            let exception = exception || !data["adjustments"].is_null();
            let pct = data["drift"].as_f64().unwrap_or(0.) * 100.;
            let measured = data["status"] == "measured" && !exception;
            if measured && pct + 1e-9 >= threshold as f64 {
                high += 1;
            }
            windows.push(json!({"from":from,"to":to,"days":days,"seconds":data["seconds"],"drift":data["drift"],"adjusted":data["adjusted"]["drift"],"status":data["status"],"exception":exception,"info":measured && pct+1e-9>=info as f64}));
        }
        let period = format!("{end}/{width}/{threshold}");
        let dismissed = self.settings["dismissed_drift"] == period;
        Ok(
            json!({"windows":windows,"recommend":high==2 && !dismissed,"dismissed":dismissed && high==2,"period":period,"threshold":threshold}),
        )
    }
    pub(crate) fn review_summary(&self, p: &V) -> R<V> {
        let mut r = self.report(p)?;
        let end = date(&r["to"])?;
        let day_end = engines::schedule::stamp(self.tz, end + Duration::days(1), Time::MIN)?;
        let anchor=self.one("SELECT plan_version_id id FROM daily_plans WHERE local_date=? ORDER BY revision_no LIMIT 1",&[r["to"].clone()])?;
        let version = if anchor.is_object() {
            anchor
        } else {
            self.one("SELECT id FROM plan_versions WHERE published_at_ms<? ORDER BY version_no DESC LIMIT 1",&[json!(day_end)])?
        };
        r["version"] = version["id"].clone();
        let scores = if version["id"].is_string() {
            self.version_scores(&version["id"], end)?
        } else {
            vec![]
        };
        let horizon = end + Duration::days(7);
        r["risks"]=json!(scores.iter().filter(|g|date(&g["goal"]["due_date"]).is_ok_and(|d|d<=horizon) && (g["coverage"].as_f64()!=Some(1.) || g["value"].as_f64()!=Some(1.))).map(|g|json!({"id":g["goal"]["id"],"title":g["goal"]["title"],"due_date":g["goal"]["due_date"],"coverage":g["coverage"],"value":g["value"]})).collect::<Vec<_>>());
        r["goal_progress"] = json!(scores);
        r["unresolved"]=json!(self.query("SELECT DISTINCT t.id,t.title,t.due_date,t.goal_id FROM daily_plans d JOIN daily_plan_items i ON i.daily_plan_id=d.id JOIN tasks t ON t.id=i.task_id WHERE i.planned_status IS NOT 'stretch' AND d.local_date BETWEEN ? AND ? AND d.revision_no=(SELECT max(revision_no) FROM daily_plans x WHERE x.local_date=d.local_date) AND t.status NOT IN ('done','cancelled') AND t.deleted_at_ms IS NULL ORDER BY t.due_date,t.id",&[r["from"].clone(),r["to"].clone()])?);
        Ok(r)
    }
    pub(crate) fn review_report(&self, p: &V) -> R<V> {
        let r = self.review_summary(p)?;
        check(
            matches!(
                s(&p["kind"]),
                "daily" | "weekly" | "monthly" | "quarterly" | "annual"
            ),
            "PERIOD",
        )?;
        let review=self.put("periodic_reviews",&V::Null,json!({"kind":p["kind"],"range_start":r["from"],"range_end":r["to"],"plan_version_id":r["version"],"snapshot_json":r.to_string(),"notes":p["notes"],"decisions":p["decisions"],"next_date":p["next_date"],"next_action":p["next_action"],"status":if p["skip"]==true{"skipped"}else{"confirmed"},"reviewed_at_ms":self.now}),"ReviewRecorded")?;
        if p["create_followup"] == true && p["skip"] != true {
            check(!s(&p["next_action"]).trim().is_empty(), "REQUIRED")?;
            self.save(&json!({"table":"tasks","data":{"title":p["next_action"],"due_date":p["next_date"],"status":"todo","description":format!("review:{}",s(&review))}}))?;
        }
        Ok(review)
    }
    pub(crate) fn recovery_changes(&self, p: &V) -> R<Vec<V>> {
        let mut before = vec![];
        let mut seen = HashSet::new();
        for change in list(&p["changes"]) {
            let t = self.get("tasks", &change["id"])?;
            check(
                seen.insert(s(&change["id"])) && !matches!(s(&t["status"]), "done" | "cancelled"),
                "TASK",
            )?;
            check(t["fixed"] != 1 || change["action"] == "keep", "FIXED")?;
            check(
                t["priority"] != "critical" || !matches!(s(&change["action"]), "cancel" | "skip"),
                "FIXED",
            )?;
            match s(&change["action"]) {
                "skip" => {
                    check(
                        t["occurrence_key"].is_string() && date(&t["due_date"])? < self.today,
                        "OCCURRENCE",
                    )?;
                    self.put(
                        "tasks",
                        &t["id"],
                        json!({"status":"cancelled","reason":"expired"}),
                        "ExpiredOccurrenceSkipped",
                    )?;
                }
                "keep" => {}
                "split" => {
                    let child = self.task_action("split", change)?;
                    self.put(
                        "tasks",
                        &child,
                        json!({"snoozed_until":date(&p["input"]["date"])?+Duration::days(1)}),
                        "RemainderDeferred",
                    )?;
                }
                "cancel" | "defer" => {
                    if change["action"] == "defer" {
                        check(date(&change["date"])? > date(&p["input"]["date"])?, "DATE")?;
                    }
                    let patch = if change["action"] == "cancel" {
                        json!({"status":"cancelled","reason":change["reason"]})
                    } else {
                        json!({"snoozed_until":change["date"]})
                    };
                    self.save(&json!({"table":"tasks","id":t["id"],"data":patch}))?;
                }
                _ => return Err(err("ACTION")),
            }
            before.push(t);
        }
        Ok(before)
    }
    pub(crate) fn recovery_proposal(&self, p: &V) -> R<V> {
        let mut proposal = json!(self.proposal(&p["input"])?);
        proposal["fingerprint"] = json!(hash(serde_json::to_vec(&(
            &proposal["fingerprint"],
            &p["changes"]
        ))?));
        Ok(proposal)
    }
    pub(crate) fn recover(&self, p: &V) -> R<V> {
        let before = self.recovery_changes(p)?;
        let proposal = self.recovery_proposal(p)?;
        check(
            proposal["fingerprint"] == p["proposal"]["fingerprint"],
            "STALE",
        )?;
        let mut verified = p.clone();
        verified["proposal"] = json!(self.proposal(&p["input"])?);
        let day = self.accept(&verified)?;
        self.put("recovery_runs",&V::Null,json!({"input_snapshot_json":json!(before).to_string(),"proposal_json":p.to_string(),"accepted_at_ms":self.now,"outcome_json":json!({"day":day}).to_string()}),"RecoveryAccepted")
    }
}
