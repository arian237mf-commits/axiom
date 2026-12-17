use super::*;
use engines::{graph::dag, schedule::*};
impl Service<'_> {
    pub(crate) fn validate_execution(
        &self,
        t: &str,
        id: &V,
        d: &mut V,
        old: &V,
        event: &mut &str,
    ) -> R<()> {
        let mut r = old.clone();
        for (k, v) in d.as_object().unwrap() {
            r[k] = v.clone()
        }
        for (table, a, b) in [
            (
                "task_dependencies",
                "prerequisite_task_id",
                "dependent_task_id",
            ),
            ("project_dependencies", "prerequisite_id", "project_id"),
            ("tasks", "id", "parent_task_id"),
            ("visions", "id", "prerequisite"),
            ("knowledge_edges", "from_node_id", "to_node_id"),
        ] {
            if t != table || r[b].is_null() {
                continue;
            }
            check(r[a] != r[b], "SELF_EDGE")?;
            let mut clause = String::new();
            let mut args = vec![json!(s(id))];
            if t == "knowledge_edges" {
                if !matches!(s(&r["edge_type"]), "part_of" | "prerequisite") {
                    continue;
                }
                clause = " and edge_type=?".into();
                args.push(r["edge_type"].clone())
            }
            let mut pairs:Vec<_>=self.query(&format!("SELECT {a} a,{b} b FROM {t} WHERE id<>? AND deleted_at_ms IS NULL AND {b} IS NOT NULL {clause}"),&args)?.iter().map(|x|(s(&x["a"]).to_string(),s(&x["b"]).to_string())).collect();
            pairs.push((s(&r[a]).into(), s(&r[b]).into()));
            dag(&pairs)?;
        }
        if !r["end_date"].is_null() && !r["start_date"].is_null() {
            check(date(&r["end_date"])? >= date(&r["start_date"])?, "DATE")?;
        }
        match t {
            "allocation_exceptions" => self.check_shares(id, &r)?,
            "visions" if !r["horizon_start"].is_null() && !r["horizon_end"].is_null() => {
                check(
                    date(&r["horizon_start"])? <= date(&r["horizon_end"])?,
                    "DATE",
                )?;
            }
            "tasks" => {
                if r["status"] == "done" && old["status"] != "done" {
                    return Err(err("CONFIRM_DONE"));
                }
                if old["status"] == "done" && r["status"] != "done" {
                    d["completed_at_ms"] = V::Null;
                    *event = "TaskReopened";
                }
                if r["due_time"].is_null() {
                    d["due_at_ms"] = V::Null
                } else {
                    d["due_at_ms"] = json!(stamp(
                        self.tz,
                        date(&r["due_date"])?,
                        time(&r["due_time"])?
                    )?);
                }
            }
            "calendar_events" => {
                let (a, b) = event_bounds(&r, None, None)?;
                d["start_at_ms"] = json!(a);
                d["end_at_ms"] = json!(b);
                if r["fixed"]==1&&r["all_day"]!=1&&self.one("select id from calendar_events where fixed=1 and all_day IS NOT 1 and deleted_at_ms is null and id<>? and start_at_ms<? and end_at_ms>?",&[json!(s(id)),json!(b),json!(a)])?.is_object(){*event="CalendarConflictOverride";}
            }
            "recurrence_rules" => {
                if !r["timezone"].is_null() {
                    zone(&r["timezone"])?;
                }
                if r["frequency"] == "weekdays" {
                    check(
                        s(&r["days"])
                            .split(',')
                            .all(|s| s.trim().parse::<u8>().is_ok_and(|x| x < 7)),
                        "WEEKDAY",
                    )?;
                }
            }
            "recurrence_exceptions" => {
                let rule = self.get("recurrence_rules", &r["rule_id"])?;
                check(occurs(&rule, date(&r["occurrence_date"])?)?, "OCCURRENCE")?;
                if r["exception_type"] == "move" {
                    date(&r["replacement_date"])?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub(crate) fn calendar(&self, from: Date, to: Date) -> R<Vec<V>> {
        check((0..=93).contains(&(to - from).num_days()), "RANGE")?;
        let start = stamp(self.tz, from, Time::MIN)?;
        let end = stamp(self.tz, to.succ_opt().ok_or(err("DATE"))?, Time::MIN)?;
        let mut out = vec![];
        let rules = self.query(
            "SELECT * FROM recurrence_rules WHERE deleted_at_ms IS NULL",
            &[],
        )?;
        let xs = self.query(
            "SELECT * FROM recurrence_exceptions WHERE deleted_at_ms IS NULL",
            &[],
        )?;
        for e in self.query(
            "SELECT * FROM calendar_events WHERE deleted_at_ms IS NULL",
            &[],
        )? {
            let matching: Vec<_> = rules.iter().filter(|r| r["event_id"] == e["id"]).collect();
            let mut emit = |r: V, day: Option<Date>, x: Option<&V>| -> R<()> {
                let (a, b) = event_bounds(&e, day, x)?;
                if a < end && b > start {
                    let mut v = e.clone();
                    v["start_at_ms"] = json!(a);
                    v["end_at_ms"] = json!(b);
                    v["rule_id"] = r["id"].clone();
                    v["anchor"] = json!(day);
                    v["occurrence_key"] = json!(format!(
                        "{}:{}",
                        s(&r["id"]),
                        day.unwrap_or(date(&e["start_date"])?)
                    ));
                    out.push(v)
                }
                Ok(())
            };
            if matching.is_empty() {
                emit(V::Null, None, None)?;
            }
            for rule in matching {
                let span = if e["end_date"].is_null() {
                    1
                } else {
                    (date(&e["end_date"])? - date(&e["start_date"])?)
                        .num_days()
                        .clamp(1, 366)
                };
                let mut days: Vec<_> = (-span - 1..=(to - from).num_days() + 1)
                    .map(|n| from + Duration::days(n))
                    .collect();
                for x in &xs {
                    if x["rule_id"] == rule["id"] && x["exception_type"] == "move" {
                        days.push(date(&x["occurrence_date"])?);
                    }
                }
                days.sort();
                days.dedup();
                for day in days {
                    if !occurs(rule, day)? {
                        continue;
                    }
                    let x = xs.iter().find(|x| {
                        x["rule_id"] == rule["id"] && x["occurrence_date"] == day.to_string()
                    });
                    if x.is_some_and(|v| v["exception_type"] == "skip") {
                        continue;
                    }
                    emit(rule.clone(), Some(day), x)?;
                }
            }
        }
        out.sort_by_key(|x| n(&x["start_at_ms"]));
        Ok(out)
    }
    pub(crate) fn proposal(&self, p: &V) -> R<Proposal> {
        self.select_day(p, &HashSet::new())
    }
    fn select_day(&self, p: &V, assigned: &HashSet<String>) -> R<Proposal> {
        let day = date(&p["date"])?;
        let mode = s(&p["mode"]);
        check(
            ["minimum", "standard", "deep", "rest"].contains(&mode),
            "MODE",
        )?;
        let profiles=self.query("SELECT * FROM capacity_profiles WHERE weekday=? AND deleted_at_ms IS NULL AND (start_date IS NULL OR start_date<=?) AND (end_date IS NULL OR end_date>=?) ORDER BY updated_at_ms DESC,id",&[json!(day.weekday().num_days_from_sunday()),json!(day),json!(day)])?;
        let first = profiles.first().unwrap_or(&V::Null);
        let mut windows = vec![];
        check(p["start"].is_null() == p["end"].is_null(), "WINDOW")?;
        let custom = !p["start"].is_null() && !p["end"].is_null();
        for w in if custom {
            std::slice::from_ref(p)
        } else {
            &profiles
        } {
            let x = stamp(self.tz, day, time(&w["start"])?)? / 60000;
            let y = stamp(self.tz, day, time(&w["end"])?)? / 60000;
            check(x < y, "WINDOW")?;
            windows.push((x, y));
        }
        check(!windows.is_empty() || mode == "rest", "UNKNOWN_CAPACITY")?;
        let events = self.calendar(day, day)?;
        let mut fixed: Vec<_> = events
            .iter()
            .filter(|e| {
                (e["fixed"] == 1 || e["kind"] == "rest" || e["blocks_capacity"] == 1)
                    && (e["all_day"] != 1 || e["blocks_capacity"] == 1)
            })
            .map(|e| (n(&e["start_at_ms"]) / 60000, n(&e["end_at_ms"]) / 60000))
            .collect();
        if day == self.today {
            fixed.push((0, (self.now + 59999) / 60000));
        }
        let slots = free(windows, fixed);
        let minutes = slots.iter().map(|(a, b)| b - a).sum::<i64>();
        let bp = first["reserve_bp"]
            .as_i64()
            .or(self.settings["reserve_bp"].as_i64())
            .unwrap_or(1500)
            .clamp(0, 10000);
        let reserve = p["reserve"]
            .as_i64()
            .unwrap_or((minutes * bp + 9999) / 10000)
            .clamp(0, minutes);
        let max = minutes - reserve;
        let cap = match mode {
            "rest" => 0,
            "minimum" => 25,
            "deep" => max,
            _ => first["daily_cap_minutes"].as_i64().unwrap_or(max),
        };
        let interruption=self.one("SELECT status,capacity_override FROM interruptions WHERE deleted_at_ms IS NULL AND start_date<=?1 AND coalesce(end_date,?1)>=?1 AND status!='closed' ORDER BY updated_at_ms DESC,id LIMIT 1",&[json!(day)])?;
        let cap = interruption["capacity_override"].as_i64().unwrap_or(
            if interruption["status"] == "pause" {
                0
            } else {
                cap
            },
        );
        let cap = if mode == "rest" {
            0
        } else {
            p["cap"].as_i64().unwrap_or(cap).clamp(0, max)
        };
        let hard = profiles
            .iter()
            .filter_map(|r| r["daily_cap_minutes"].as_i64())
            .min()
            .unwrap_or(max);
        let protection = if interruption["status"] == "pause" {
            0
        } else {
            interruption["capacity_override"].as_i64().unwrap_or(max)
        };
        let cap = cap.min(protection).min(hard).max(0);
        let week = day
            - Duration::days(
                (day.weekday().num_days_from_sunday() as i64
                    - self.settings["week_start"]
                        .as_i64()
                        .unwrap_or(6)
                        .clamp(0, 6))
                .rem_euclid(7),
            );
        let mut candidates = vec![];
        let tasks=self.query("SELECT t.*,a.active,g.priority goal_priority,ar.target_bp,
 EXISTS(SELECT 1 FROM task_dependencies d JOIN tasks pre ON pre.id=d.prerequisite_task_id WHERE d.dependent_task_id=t.id AND d.deleted_at_ms IS NULL AND d.hard IS NOT 0 AND pre.status!='done') blocked,
 EXISTS(SELECT 1 FROM task_knowledge_links k WHERE k.task_id=t.id AND k.deleted_at_ms IS NULL AND k.hard=1 AND trim(coalesce(k.override_reason,''))='' AND coalesce((SELECT claimed_level FROM mastery_evidence m JOIN assessments ax ON ax.id=m.assessment_id AND ax.deleted_at_ms IS NULL WHERE m.node_id=k.node_id AND verified=1 AND m.deleted_at_ms IS NULL ORDER BY effective_date DESC,m.created_at_ms DESC LIMIT 1),-1)<coalesce(k.required_level,3)) prerequisite,
 (SELECT sum(duration_seconds)/60.0 FROM study_sessions ss WHERE ss.deleted_at_ms IS NULL AND ss.area_id=t.area_id AND ss.local_date BETWEEN ? AND ?) actual
 FROM tasks t LEFT JOIN goals g ON g.id=t.goal_id AND g.deleted_at_ms IS NULL LEFT JOIN life_areas a ON a.id=t.area_id LEFT JOIN allocation_rules ar ON ar.area_id=t.area_id AND ar.deleted_at_ms IS NULL
 WHERE t.status NOT IN ('done','cancelled','inbox') AND t.deleted_at_ms IS NULL AND (t.snoozed_until IS NULL OR t.snoozed_until<=?) AND NOT EXISTS(SELECT 1 FROM recurrence_rules rr WHERE rr.task_id=t.id AND rr.deleted_at_ms IS NULL)",&[json!(week),json!(week+Duration::days(6)),json!(day)])?;
        let series = self.series()?;
        let weekly = if series["active_version_id"].is_null() {
            0
        } else {
            let active = self.get("plan_versions", &series["active_version_id"])?;
            n(&parse(&active["snapshot_json"])?["plan"]["weekly_minutes"])
        };
        let budget = if series["active_version_id"].is_null() {
            None
        } else {
            let snapshot =
                parse(&self.get("plan_versions", &series["active_version_id"])?["snapshot_json"])?;
            snapshot["plan"]["weekly_minutes"].as_i64()
        };
        let limit = match (budget, p["weekly_cap"].as_i64()) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        let cap = if let Some(limit) = limit {
            check(limit >= 0, "CAPACITY")?;
            let spent=self.one("WITH effective AS (SELECT local_date,json_extract(proposal_json,'$.total') minutes,row_number() OVER(PARTITION BY local_date ORDER BY revision_no DESC) rn FROM daily_plans WHERE local_date BETWEEN ?1 AND ?2 AND local_date<>?3),
            used AS (SELECT local_date,minutes FROM effective WHERE rn=1 UNION ALL SELECT local_date,(sum(duration_seconds)+59)/60 FROM study_sessions WHERE local_date BETWEEN ?1 AND ?2 AND deleted_at_ms IS NULL GROUP BY local_date)
            SELECT coalesce(sum(m),0) minutes FROM (SELECT max(minutes) m FROM used GROUP BY local_date)",&[json!(week),json!(week+Duration::days(6)),json!(day)])?;
            cap.min((limit - n(&spent["minutes"])).max(0))
        } else {
            cap
        };
        for t in tasks {
            if assigned.contains(s(&t["id"])) {
                continue;
            }
            let due = date(&t["due_date"]).ok();
            let days = due.map(|d| (d - day).num_days()).unwrap_or(999);
            let priority = match t["goal_priority"].as_str().unwrap_or(s(&t["priority"])) {
                "low" => 0.2,
                "high" => 0.8,
                "critical" => 1.,
                _ => 0.5,
            };
            let target = weekly as f64 * n(&t["target_bp"]) as f64 / 10000.;
            let factors = [
                priority,
                if days == 999 {
                    0.2
                } else {
                    (1. - days as f64 / 15.).clamp(0., 1.)
                },
                ((target - t["actual"].as_f64().unwrap_or_default()) / target.max(1.))
                    .clamp(0., 1.),
                if s(&t["next_action"]).is_empty() {
                    0.5
                } else {
                    1.
                },
                if t["status"] == "in_progress" {
                    1.
                } else {
                    0.2
                },
            ];
            let blocked = if t["blocked"] == 1 || t["prerequisite"] == 1 || t["status"] == "blocked"
            {
                Some("blocked".into())
            } else if t["active"] == 0 && t["fixed"] != 1 {
                Some("inactive".into())
            } else {
                None
            };
            candidates.push(Candidate {
                id: s(&t["id"]).into(),
                title: s(&t["title"]).into(),
                review: false,
                minutes: t["estimated_minutes"].as_i64(),
                due,
                cutoff: t["due_at_ms"].as_i64().map(|x| x / 60000),
                fixed: t["fixed"] == 1,
                created: n(&t["created_at_ms"]),
                factors,
                blocked,
            });
        }
        for r in self.query("SELECT r.*,coalesce(f.front,k.title,pr.title,r.front) title FROM review_items r LEFT JOIN flashcards f ON f.id=r.flashcard_id LEFT JOIN knowledge_nodes k ON k.id=r.node_id LEFT JOIN problem_records pr ON pr.id=r.problem_id WHERE f.deleted_at_ms IS NULL AND f.active IS NOT 0 AND (f.language_id IS NULL OR EXISTS(SELECT 1 FROM languages l WHERE l.id=f.language_id AND l.active IS NOT 0 AND l.deleted_at_ms IS NULL)) AND k.deleted_at_ms IS NULL AND pr.deleted_at_ms IS NULL AND r.deleted_at_ms IS NULL AND r.active IS NOT 0 AND r.due_date<=? ORDER BY r.due_date,r.priority DESC,r.id LIMIT 500",&[json!(day)])?{
 if assigned.contains(s(&r["id"])){continue}
 candidates.push(Candidate{id:s(&r["id"]).into(),title:s(&r["title"]).into(),review:true,minutes:None,due:date(&r["due_date"]).ok(),cutoff:None,fixed:false,created:n(&r["created_at_ms"]),factors:[0.5,1.,0.,1.,1.],blocked:None});}
        let weights = if self.settings["weights"].is_array() {
            serde_json::from_value(self.settings["weights"].clone())?
        } else {
            [0.30, 0.25, 0.20, 0.15, 0.10]
        };
        check(
            weights.iter().all(|x| *x >= 0.) && (weights.iter().sum::<f64>() - 1.).abs() < 1e-6,
            "WEIGHTS",
        )?;
        let mut review_left = self.review_allowance(day)?;
        candidates.retain(|t| {
            if !t.review {
                return true;
            }
            if review_left <= 0 {
                return false;
            }
            review_left -= 1;
            true
        });
        let mut result = if let Some(pin) = p["manual_task"].as_str() {
            let pos = candidates
                .iter()
                .position(|c| c.id == pin && !c.review)
                .ok_or(err("TASK"))?;
            let pinned = candidates.remove(pos);
            let start = stamp(self.tz, day, time(&p["manual_start"])?)? / 60000;
            let end = start + pinned.minutes.unwrap_or(25);
            check(
                slots.iter().any(|(a, b)| *a <= start && *b >= end)
                    && pinned.blocked.is_none()
                    && end <= pinned.cutoff.unwrap_or(i64::MAX)
                    && end - start <= cap,
                "CAPACITY",
            )?;
            let selected = propose(day, vec![(start, end)], cap, weights, vec![pinned]);
            let mut remaining = propose(
                day,
                free(slots.clone(), vec![(start, end)]),
                cap - selected.total,
                weights,
                candidates,
            );
            remaining.capacity = cap;
            remaining.windows = slots;
            remaining.total += selected.total;
            remaining.blocks.extend(selected.blocks);
            remaining.blocks.sort_by_key(|b| b.start);
            remaining
        } else {
            propose(day, slots, cap, weights, candidates)
        };
        result.revision = self.rev;
        result.fingerprint = hash(serde_json::to_vec(&(&result, p))?);
        Ok(result)
    }
    pub(crate) fn accept(&self, p: &V) -> R<V> {
        let cfg = &p["input"];
        let result = self.proposal(cfg)?;
        // The webview may change 1.0 into 1 in JSON. Compare a server-generated
        // digest, then commit the newly calculated blocks only.
        check(p["proposal"]["fingerprint"] == result.fingerprint, "STALE")?;
        self.save_day(cfg, &result)
    }
    fn save_day(&self, cfg: &V, result: &Proposal) -> R<V> {
        let prev = self.query(
            "SELECT id FROM daily_plans WHERE local_date=? ORDER BY revision_no",
            &[cfg["date"].clone()],
        )?;
        let id=self.put("daily_plans",&V::Null,json!({"local_date":cfg["date"],"timezone":self.tz.to_string(),"plan_version_id":self.series()?["active_version_id"],"revision_no":prev.len()+1,"baseline_revision":prev.first().map(|x|&x["id"]),"mode":cfg["mode"],"capacity_minutes":result.capacity,"proposal_json":json!(result).to_string(),"accepted_at_ms":self.now}),"PlanAccepted")?;
        for (i, b) in result.blocks.iter().enumerate() {
            let mut data = json!({"daily_plan_id":id,"estimate_minutes":b.estimate,"sort_order":i,"planned_status":"committed"});
            data[if b.review {
                "review_item_id"
            } else {
                "task_id"
            }] = json!(b.id);
            self.put("daily_plan_items", &V::Null, data, "Committed")?;
        }
        Ok(id)
    }
    pub(crate) fn week(&self, p: &V, commit: bool) -> R<V> {
        let input = &p["input"];
        let from = date(&input["date"])?;
        check(from >= self.today, "DATE")?;
        let mut seen = HashSet::new();
        if input["redistribute"] != true {
            for row in self.query("SELECT coalesce(i.task_id,i.review_item_id) item FROM daily_plan_items i JOIN daily_plans d ON i.daily_plan_id=d.id WHERE d.local_date BETWEEN ?1 AND ?2 AND d.revision_no=(SELECT MAX(revision_no) FROM daily_plans x WHERE x.local_date=d.local_date)",&[json!(from),json!(from+Duration::days(6))])?{
            seen.insert(s(&row["item"]).to_owned());
          }
        }
        let mut plans = vec![];
        let mut total = 0;
        // Savepoint lets the next day's quota see the preceding day, without
        // leaking a speculative record or receipt into the live workspace.
        self.db.execute_batch("SAVEPOINT rolling_week")?;
        for offset in 0..7 {
            let day = from + Duration::days(offset);
            let mut cfg = input.clone();
            cfg["date"] = json!(day);
            let existing=self.one("SELECT revision_no,proposal_json FROM daily_plans WHERE local_date=? ORDER BY revision_no DESC LIMIT 1",&[json!(day)])?;
            if existing.is_object() && input["redistribute"] != true {
                let original = parse(&existing["proposal_json"])?;
                for block in list(&original["blocks"]) {
                    seen.insert(s(&block["id"]).to_owned());
                }
                plans.push(json!({"date":day,"status":"retained","minutes":original["total"]}));
                continue;
            }
            let result = match self.select_day(&cfg, &seen) {
                Err(e) if e.code == "UNKNOWN_CAPACITY" => {
                    plans.push(json!({"date":day,"status":"unknown"}));
                    continue;
                }
                x => x?,
            };
            for block in &result.blocks {
                seen.insert(block.id.clone());
            }
            total += result.total;
            self.save_day(&cfg, &result)?;
            plans.push(json!({"date":day,"status":"proposed","plan":result,"previous":existing["revision_no"]}));
        }
        let fingerprint = hash(serde_json::to_vec(&(input, &plans, self.rev))?);
        if commit {
            check(p["proposal"]["fingerprint"] == fingerprint, "STALE")?;
            check(
                plans.iter().any(|day| day["status"] == "proposed"),
                "UNKNOWN_CAPACITY",
            )?;
        } else {
            self.db.execute_batch("ROLLBACK TO rolling_week")?;
        }
        self.db.execute_batch("RELEASE rolling_week")?;
        Ok(json!({"days":plans,"total":total,"fingerprint":fingerprint}))
    }
    pub(crate) fn next_occurrences(&self, p: &V) -> R<V> {
        let rule = self.get("recurrence_rules", &p["id"])?;
        check(rule["task_id"].is_string(), "TASK")?;
        let mut generated = vec![];
        for i in 0..7 {
            let day = self.today + Duration::days(i);
            if occurs(&rule, day)? {
                match self.materialize(&json!({"id":rule["id"],"date":day})) {
                    Err(e) if e.code == "SKIPPED" => continue,
                    id => generated.push(id?),
                }
            }
        }
        Ok(json!(generated))
    }
    pub(crate) fn task_action(&self, op: &str, p: &V) -> R<V> {
        let id = &p["id"];
        let t = self.get("tasks", id)?;
        match op {
            "complete" => {
                if t["status"] == "done" {
                    return Ok(id.clone());
                }
                check(t["status"] != "cancelled", "TASK")?;
                check(p["confirm"] == true, "CONFIRM_DONE")?;
                self.put(
                    "tasks",
                    id,
                    json!({"status":"done","completed_at_ms":self.now}),
                    "TaskCompleted",
                )
            }
            "split" => {
                let size = n(&p["minutes"]);
                check(size > 0 && size < n(&t["estimated_minutes"]), "ESTIMATE")?;
                self.put(
                    "tasks",
                    id,
                    json!({"estimated_minutes":n(&t["estimated_minutes"])-size}),
                    "Split",
                )?;
                self.put("tasks",&V::Null,json!({"parent_task_id":id,"title":p["title"],"area_id":t["area_id"],"goal_id":t["goal_id"],"due_date":t["due_date"],"estimated_minutes":size,"status":"todo"}),"Split")
            }
            _ => Err(err("COMMAND")),
        }
    }
    pub(crate) fn materialize(&self, p: &V) -> R<V> {
        let rule = self.get("recurrence_rules", &p["id"])?;
        let day = date(&p["date"])?;
        check(occurs(&rule, day)?, "OCCURRENCE")?;
        let exception=self.one("SELECT exception_type,replacement_date FROM recurrence_exceptions WHERE rule_id=? AND occurrence_date=? AND deleted_at_ms IS NULL",&[rule["id"].clone(),json!(day)])?;
        check(exception["exception_type"] != "skip", "SKIPPED")?;
        let key = json!(format!("{}:{day}", s(&rule["id"])));
        let old = self.one(
            "SELECT id FROM tasks WHERE occurrence_key=?",
            std::slice::from_ref(&key),
        )?;
        if old.is_object() {
            return Ok(old["id"].clone());
        }
        let mut t = self.get("tasks", &rule["task_id"])?;
        t.as_object_mut()
            .unwrap()
            .retain(|k, _| !CATALOG["tasks"]["fields"][k].is_null());
        t["due_date"] = json!(date(&exception["replacement_date"]).unwrap_or(day));
        t["due_at_ms"] = if t["due_time"].is_null() {
            V::Null
        } else {
            json!(stamp(
                if rule["timezone"].is_null() {
                    self.tz
                } else {
                    zone(&rule["timezone"])?
                },
                date(&t["due_date"])?,
                time(&t["due_time"])?
            )?)
        };
        t["completed_at_ms"] = V::Null;
        t["status"] = json!("todo");
        t["occurrence_key"] = key;
        self.put("tasks", &V::Null, t, "OccurrenceCreated")
    }
}
fn event_bounds(e: &V, day: Option<Date>, x: Option<&V>) -> R<(i64, i64)> {
    let tz = zone(&e["timezone"])?;
    let all = e["all_day"] == 1;
    let a = date(&e["start_date"])?;
    let b = if e["end_date"].is_null() {
        a + Duration::days(i64::from(all))
    } else {
        date(&e["end_date"])?
    };
    let x = x.unwrap_or(&V::Null);
    let day = date(&x["replacement_date"]).ok().or(day).unwrap_or(a);
    let clock = |k: &str| {
        if all {
            Ok(Time::MIN)
        } else {
            time(if x[k].is_null() { &e[k] } else { &x[k] })
        }
    };
    let start = stamp(tz, day, clock("start")?)?;
    let end = stamp(tz, day + (b - a), clock("end")?)?;
    check(end > start, "WINDOW")?;
    Ok((start, end))
}
