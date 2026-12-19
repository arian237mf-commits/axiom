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
        self.scope_report(&args, p["summary_only"] == true)?;
        let filtered = p["area"].is_string() || p["goal"].is_string();
        let daily=self.query("SELECT local_date day,sum(duration_seconds) seconds,sum(trim(coalesce(outcome,''))!='') outputs FROM study_sessions s JOIN selected_sessions x ON x.id=s.id WHERE local_date BETWEEN ? AND ? GROUP BY local_date ORDER BY local_date",&range)?;
        let areas=self.query("WITH totals AS (SELECT coalesce(x.area,'') id,sum(s.duration_seconds) seconds FROM study_sessions s JOIN selected_sessions x ON x.id=s.id WHERE local_date BETWEEN ? AND ? GROUP BY x.area)
 SELECT a.id,a.title,coalesce(ar.target_bp,0) target,coalesce(t.seconds,0) seconds FROM life_areas a LEFT JOIN allocation_rules ar ON ar.area_id=a.id AND ar.deleted_at_ms IS NULL LEFT JOIN totals t ON t.id=a.id WHERE (a.deleted_at_ms IS NULL AND ar.id IS NOT NULL) OR t.id IS NOT NULL UNION ALL SELECT '',NULL,0,seconds FROM totals WHERE id=''",&range)?;
        let mut distribution = self.allocation(start, end, areas, daily.len() as i64)?;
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
        let plans=self.query("SELECT d.id,d.local_date day,d.mode,d.revision_no,d.timezone,d.plan_version_id,d.accepted_at_ms,coalesce(sum(i.estimate_minutes) FILTER(WHERE x.id IS NOT NULL),0) minutes
          FROM daily_plans d LEFT JOIN daily_plan_items i ON i.daily_plan_id=d.id LEFT JOIN selected_items x ON x.id=i.id
          WHERE d.local_date BETWEEN ? AND ? GROUP BY d.id ORDER BY d.local_date,d.revision_no",&range)?;
        let slots=self.query("SELECT d.local_date day,d.id schedule_id,d.revision_no,i.id,i.task_id,i.review_item_id,i.estimate_minutes,x.area FROM selected_items x JOIN daily_plan_items i ON i.id=x.id JOIN daily_plans d ON d.id=i.daily_plan_id ORDER BY d.local_date,d.revision_no,i.sort_order,i.id",&[])?;
        let interruptions=self.query("SELECT id,start_date,end_date,status,capacity_override,excluded_from_consistency,returned_on FROM interruptions WHERE deleted_at_ms IS NULL AND start_date<=?2 AND coalesce(end_date,?2)>=?1 ORDER BY start_date,id",&range)?;
        let observations=self.query("SELECT id,local_date,state FROM day_observations WHERE deleted_at_ms IS NULL AND local_date BETWEEN ? AND ? ORDER BY local_date",&range)?;
        let mut timelines = self.chronology(start, end)?;
        let mut series = vec![];
        let (mut count, mut met, mut missed, mut actual, mut baseline, mut adjusted, mut zeros) =
            (0, 0, 0, 0, 0, 0, 0);
        let mut periods = std::collections::BTreeMap::<String, (i64, i64)>::new();
        for i in 0..=(end - start).num_days() {
            let d = start + Duration::days(i);
            let day = json!(d);
            let mut strategy = timelines.remove(&d).unwrap_or_default();
            let mut matches = plans.iter().filter(|p| p["day"] == day);
            let first = matches.next();
            let last = matches.next_back().or(first);
            if let Some(x) = first {
                strategy["anchor"] = x["plan_version_id"].clone();
            }
            let logged = daily.iter().find(|v| v["day"] == day);
            let obs = observations.iter().find(|v| v["local_date"] == day);
            let observation = obs.map(|x| s(&x["state"])).unwrap_or("unknown");
            let mut paused = false;
            let mut exception = false;
            let mut excluded = false;
            for v in interruptions.iter().filter(|v| {
                s(&v["start_date"]) <= s(&day)
                    && (v["end_date"].is_null() || s(&v["end_date"]) >= s(&day))
            }) {
                paused |= v["status"] == "pause";
                exception |= v["status"] == "exception";
                excluded |= v["excluded_from_consistency"] == 1;
            }
            let rest = last.is_some_and(|v| v["mode"] == "rest")
                || strategy["season"] == "rest"
                || observation == "holiday";
            let zero = logged.is_none() && observation == "zero";
            let seconds = logged.map(|v| v["seconds"].clone()).unwrap_or(if zero {
                json!(0)
            } else {
                V::Null
            });
            let state = if logged.is_some() {
                "recorded"
            } else if paused {
                "pause"
            } else if rest {
                "rest"
            } else if zero {
                "zero"
            } else if exception {
                "exception"
            } else if observation == "unlogged" {
                "unlogged"
            } else {
                "missing"
            };
            actual += n(&seconds);
            baseline += first.map(|x| n(&x["minutes"])).unwrap_or(0);
            adjusted += last.map(|x| n(&x["minutes"])).unwrap_or(0);
            let eligible = d < self.today
                && !paused
                && !rest
                && !excluded
                && last.is_some_and(|x| n(&x["minutes"]) > 0);
            if eligible {
                count += 1;
                if logged.is_some() {
                    met += 1;
                    missed = 0;
                } else {
                    missed += 1;
                    zeros += i64::from(zero);
                }
            }
            if let (Some(a), Some(b)) = (first, last) {
                periods.insert(d.to_string(), (n(&a["revision_no"]), n(&b["revision_no"])));
            }
            series.push(json!({"day":day,"state":state,"observation_id":obs.map(|x|&x["id"]),"rest":rest,"pause":paused,"exception":exception,"eligible":eligible,"seconds":seconds,"outputs":logged.map(|x|&x["outputs"]),"base":first.map(|x|&x["minutes"]),"adjusted":last.map(|x|&x["minutes"]),"strategy":strategy,"cumulative":[baseline,adjusted,actual as f64/60.]}));
        }
        let mut area_plan = std::collections::BTreeMap::<String, (i64, i64)>::new();
        for slot in &slots {
            if let Some((first, last)) = periods.get(s(&slot["day"])) {
                let plan = area_plan.entry(s(&slot["area"]).to_owned()).or_default();
                if n(&slot["revision_no"]) == *first {
                    plan.0 += n(&slot["estimate_minutes"]);
                }
                if n(&slot["revision_no"]) == *last {
                    plan.1 += n(&slot["estimate_minutes"]);
                }
            }
        }
        for (id, title) in self
            .query("SELECT id,title FROM life_areas ORDER BY id", &[])?
            .into_iter()
            .map(|a| (s(&a["id"]).to_string(), a["title"].clone()))
            .chain([("".to_owned(), V::Null)])
        {
            if area_plan.contains_key(&id) && distribution["areas"][&id].is_null() {
                distribution["areas"][&id] = json!({"title":title,"id":id,"seconds":0,"target":0});
            }
        }
        let mut durations = vec![];
        if let Some(areas) = distribution["areas"].as_object_mut() {
            if filtered {
                areas.retain(|id, v| {
                    (p["area"].is_null() || p["area"] == *id)
                        && (n(&v["seconds"]) > 0 || area_plan.contains_key(id) || p["area"] == *id)
                });
            }
            for (id, area) in areas.iter_mut() {
                if filtered {
                    area["target"] = V::Null;
                }
                let (base, plan) = area_plan.get(id).copied().unwrap_or_default();
                let observed = n(&area["seconds"]) > 0
                    || (!series.is_empty() && series.iter().all(|v| v["seconds"].is_number()));
                durations.push(json!({"id":id,"title":area["title"],"base_minutes":base,"adjusted_minutes":plan,"actual_seconds":if observed{area["seconds"].clone()}else{V::Null},"ratio":if observed{analytics::ratio(n(&area["seconds"]),60*plan)}else{V::Null},"target_bp":area["target"],"adjusted_bp":V::Null}));
            }
        }
        for row in &mut durations {
            let id = s(&row["id"]).to_owned();
            row["adjusted_bp"] = distribution["adjusted"]["areas"][&id]["target"].clone();
            row["actual_share"] = if row["actual_seconds"].is_null() {
                V::Null
            } else {
                analytics::ratio(n(&row["actual_seconds"]), actual)
            };
        }
        let restart=self.one("WITH committed AS (
 SELECT p.local_date FROM daily_plans p WHERE p.local_date<?1 AND p.revision_no=(SELECT max(revision_no) FROM daily_plans q WHERE q.local_date=p.local_date)
 AND p.mode<>'rest' AND NOT EXISTS(SELECT 1 FROM day_observations x WHERE x.local_date=p.local_date AND x.deleted_at_ms IS NULL AND x.state IN ('holiday','unlogged')) AND (coalesce(json_extract(p.proposal_json,'$.committed_minutes'),json_extract(p.proposal_json,'$.total'))>0
 OR EXISTS(SELECT 1 FROM daily_plans d JOIN daily_plan_items it ON it.daily_plan_id=d.id JOIN tasks t ON t.id=it.task_id
 WHERE d.local_date=json_extract(p.proposal_json,'$.continuing_from') AND d.revision_no=(SELECT max(x.revision_no) FROM daily_plans x WHERE x.local_date=d.local_date)
 AND it.planned_status='committed' AND t.deleted_at_ms IS NULL AND t.status IN ('todo','in_progress') AND coalesce(t.snoozed_until,'')<=p.local_date)) AND NOT EXISTS(SELECT 1 FROM interruptions i WHERE i.deleted_at_ms IS NULL AND p.local_date BETWEEN i.start_date AND coalesce(i.end_date,p.local_date) AND (i.status='pause' OR i.excluded_from_consistency=1)))
 SELECT count(*) missed,max(local_date) last FROM committed WHERE local_date>coalesce((SELECT max(local_date) FROM study_sessions WHERE deleted_at_ms IS NULL AND local_date<=?1),'')
 AND local_date>coalesce((SELECT max(p.local_date) FROM daily_plans p JOIN daily_plan_items i ON i.daily_plan_id=p.id JOIN tasks t ON i.task_id=t.id WHERE t.status='done' AND t.deleted_at_ms IS NULL AND p.local_date<?1),'')
 AND local_date>coalesce((SELECT max(json_extract(proposal_json,'$.input.date')) FROM recovery_runs),'')",&[json!(self.today)])?;
        let paused=self.one("SELECT 1 paused FROM interruptions WHERE status='pause' AND deleted_at_ms IS NULL AND start_date<=?1 AND coalesce(end_date,?1)>=?1 LIMIT 1",&[json!(self.today)])?.is_object();
        let observed = series.iter().any(|v| v["seconds"].is_number());
        let totals = json!({"baseline_minutes":baseline,"adjusted_minutes":adjusted,"actual_seconds":if observed{json!(actual)}else{V::Null},"ratio":if observed{analytics::ratio(actual,60*adjusted)}else{V::Null}});
        let mut r = json!({"from":start,"to":end,"timezone":self.tz.to_string(),"filters":{"area":p["area"],"goal":p["goal"]},"filtered":filtered,"totals":totals,"allocation":durations,"generated_at_ms":self.now,"version":self.version_on(end)?["id"],"series":series,"distribution":distribution,"outputs":daily.iter().map(|x|n(&x["outputs"])).sum::<i64>(),"consistency":{"met":met,"planned":count,"unknown":count-met-zeros,"zero":zeros,"ratio":analytics::ratio(met,met+zeros)},"comparison":comparison,"exceptions":interruptions,"missed":missed,"restart":restart,"recover":!filtered&&!paused && n(&restart["missed"])>=self.settings["recovery_days"].as_i64().unwrap_or(3).max(1)});
        if p["summary_only"] == true {
            return Ok(r);
        }
        r["schedules"] = json!(plans);
        r["slots"] = json!(slots);
        self.report_detail(&mut r, &range)?;
        let outcomes=self.query("SELECT p.id,p.title,r.outcome,count(*) observations FROM experiment_results r JOIN experiments e ON e.id=r.experiment_id JOIN projects p ON p.id=e.project_id WHERE r.deleted_at_ms IS NULL AND e.deleted_at_ms IS NULL AND p.deleted_at_ms IS NULL AND p.id IN selected_projects AND r.observed_date BETWEEN ? AND ? GROUP BY p.id,r.outcome ORDER BY p.title,p.id,r.outcome",&range)?;
        let recall=self.query("SELECT outcome,count(*) attempts,sum(due_before<local_date) late FROM review_logs WHERE (review_item_id IN selected_reviews OR session_id IN (SELECT id FROM selected_sessions)) AND local_date BETWEEN ? AND ? GROUP BY outcome ORDER BY outcome",&range)?;
        let mut assessment = self.assessment_history(&range)?;
        if filtered {
            let chosen = self.query("SELECT id FROM selected_exams", &[])?;
            let ids: HashSet<_> = chosen.iter().map(|v| s(&v["id"])).collect();
            let mut previous = HashMap::new();
            assessment.retain(|x| ids.contains(s(&x["id"])));
            for row in &mut assessment {
                if !row["fraction"].is_number() || row["scope"].is_null() {
                    row["previous_id"] = V::Null;
                    row["previous"] = V::Null;
                    continue;
                }
                let key = serde_json::to_string(
                    &[
                        "type",
                        "rubric",
                        "conditions",
                        "difficulty",
                        "scoring_system",
                        "exam_scope",
                        "node_id",
                        "area_id",
                        "language_skill_id",
                        "max_score",
                    ]
                    .map(|k| &row[k]),
                )?;
                let (id, value) = previous
                    .insert(key, (row["id"].clone(), row["fraction"].clone()))
                    .unwrap_or_default();
                row["previous_id"] = id;
                row["previous"] = value;
            }
        }
        let trends: Vec<_> = assessment
            .iter()
            .filter(|a| a["fraction"].is_number() && !a["scope"].is_null())
            .collect();
        let results=self.query("WITH measurements AS (SELECT p.id project_id,p.title,e.id experiment_id,e.title experiment,e.dataset_ref,e.model_version,e.parameters_json,e.baseline_ref,e.seed,r.id,r.metric_name,r.unit,r.value,r.observed_date,r.outcome,r.evidence_ref,r.resource_id,r.created_at_ms
        FROM experiment_results r JOIN experiments e ON e.id=r.experiment_id JOIN projects p ON p.id=e.project_id WHERE e.deleted_at_ms IS NULL AND p.deleted_at_ms IS NULL AND p.id IN selected_projects AND r.deleted_at_ms IS NULL AND r.observed_date BETWEEN ? AND ? AND r.value IS NOT NULL AND trim(coalesce(r.unit,''))!='' AND trim(coalesce(e.dataset_ref,''))!='')
        SELECT *,lag(id) OVER comparable previous_id,lag(value) OVER comparable previous FROM measurements WINDOW comparable AS (PARTITION BY project_id,metric_name,unit,dataset_ref ORDER BY observed_date,created_at_ms,id) ORDER BY observed_date,created_at_ms,id",&range)?;
        let restarts=self.one("SELECT count(*) runs FROM recovery_runs WHERE json_extract(proposal_json,'$.input.date') BETWEEN ? AND ?",&range)?;
        let deadlines=self.query("SELECT id,title,due_date,goal_id,fixed FROM tasks WHERE due_date BETWEEN ? AND ? AND status NOT IN ('done','cancelled') AND deleted_at_ms IS NULL AND id IN selected_tasks ORDER BY due_date,id",&range)?;
        r["deadlines"] = json!(deadlines);
        r["trends"] = json!(trends);
        r["research"] = json!(outcomes);
        r["recall"] = json!(recall);
        r["measurements"] = json!(results);
        r["assessments"] = json!(assessment);
        r["recovery_count"] = if filtered {
            V::Null
        } else {
            restarts["runs"].clone()
        };
        Ok(r)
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
            let totals=self.query("SELECT coalesce(x.area,'') id,sum(s.duration_seconds) seconds FROM study_sessions s JOIN selected_sessions x ON x.id=s.id WHERE s.local_date BETWEEN ? AND ? GROUP BY x.area",&range)?;
            for total in totals {
                let id = s(&total["id"]);
                rows.entry(id.to_string())
                    .or_insert_with(|| json!({"id":id,"target":0}))["seconds"] =
                    total["seconds"].clone();
            }
            let days=n(&self.one("SELECT count(distinct local_date) days FROM study_sessions WHERE id IN (SELECT id FROM selected_sessions) AND local_date BETWEEN ? AND ?",&range)?["days"]);
            let exception=self.one("SELECT id FROM interruptions WHERE deleted_at_ms IS NULL AND status in ('pause','exception') AND start_date<=?2 AND coalesce(end_date,?2)>=?1 LIMIT 1",&range)?.is_object();
            let data = self.allocation(from, to, rows.into_values().collect(), days)?;
            let seasons = self.chronology(from, to)?;
            let exam = seasons.values().any(|v| v["season"] == "exam");
            let exception = exception || exam || !data["adjustments"].is_null();
            let pct = data["drift"].as_f64().unwrap_or(0.) * 100.;
            let measured = data["status"] == "measured" && !exception;
            if measured && pct + 1e-9 >= threshold as f64 {
                high += 1;
            }
            windows.push(json!({"from":from,"to":to,"days":days,"seconds":data["seconds"],"drift":data["drift"],"adjusted":data["adjusted"]["drift"],"status":data["status"],"exception":exception,"exam":exam,"reference_days":data["reference_days"],"reason":if exception{"exception"}else if !measured{"insufficient"}else if pct+1e-9>=threshold as f64{"threshold"}else{"below_threshold"},"info":measured && pct+1e-9>=info as f64}));
        }
        let period = format!("{end}/{width}/{threshold}");
        let dismissed = self.settings["dismissed_drift"] == period;
        Ok(
            json!({"windows":windows,"recommend":high==2 && !dismissed,"dismissed":dismissed && high==2,"period":period,"threshold":threshold}),
        )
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
