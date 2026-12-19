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
                    let mut tz = self.tz;
                    if let Some((rid, _)) = s(&r["occurrence_key"]).split_once(':') {
                        let rule = self.one(
                            "SELECT timezone FROM recurrence_rules WHERE id=?",
                            &[json!(rid)],
                        )?;
                        if rule["timezone"].is_string() {
                            tz = zone(&rule["timezone"])?;
                        }
                    }
                    d["due_at_ms"] =
                        json!(stamp(tz, date(&r["due_date"])?, time(&r["due_time"])?)?);
                }
            }
            "calendar_events" => {
                let (a, b) = event_bounds(&r, None, None)?;
                d["start_at_ms"] = json!(a);
                d["end_at_ms"] = json!(b);
                if self.calendar_conflict(&r, a, b, None)? {
                    *event = "CalendarConflictOverride";
                }
            }
            "recurrence_rules" => {
                if id.is_null() {
                    check(self.one("SELECT id FROM recurrence_rules WHERE deleted_at_ms IS NULL AND (event_id=?1 OR habit_id=?2 OR task_id=?3) AND start_date<=coalesce(?4,'9999-12-31') AND coalesce(end_date,'9999-12-31')>=?5 LIMIT 1",&[r["event_id"].clone(),r["habit_id"].clone(),r["task_id"].clone(),r["end_date"].clone(),r["start_date"].clone()])?.is_null(),"SERIES_OVERLAP")?;
                }
                if !r["span_days"].is_null() || !r["end_clock"].is_null() {
                    let event = event_segment(&self.get("calendar_events", &r["event_id"])?, &r);
                    event_bounds(&event, Some(date(&r["start_date"])?), None)?;
                }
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
                let mut rule = self.get("recurrence_rules", &r["rule_id"])?;
                rule["paused"] = json!(0);
                if !old.is_null() {
                    check(
                        old["rule_id"] == r["rule_id"]
                            && old["occurrence_date"] == r["occurrence_date"],
                        "OCCURRENCE",
                    )?;
                }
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
                let e = event_segment(&e, &r);
                let (a, b) = event_bounds(&e, day, x)?;
                if a < end && b > start {
                    let mut v = e.clone();
                    v["start_at_ms"] = json!(a);
                    v["end_at_ms"] = json!(b);
                    v["rule_id"] = r["id"].clone();
                    v["anchor"] = json!(day);
                    if let Some(x) = x {
                        v["exception_id"] = x["id"].clone();
                        for k in ["start", "end"] {
                            if !x[k].is_null() {
                                v[k] = x[k].clone();
                            }
                        }
                    }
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
                let span = if let Some(days) = rule["span_days"].as_i64() {
                    days
                } else if e["end_date"].is_null() {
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
        out.sort_by(|a, b| {
            n(&a["start_at_ms"])
                .cmp(&n(&b["start_at_ms"]))
                .then_with(|| s(&a["id"]).cmp(s(&b["id"])))
        });
        let mut latest: Option<usize> = None;
        for i in 0..out.len() {
            if out[i]["all_day"] == 1 && out[i]["blocks_capacity"] != 1 {
                continue;
            }
            if let Some(j) = latest
                && n(&out[j]["end_at_ms"]) > n(&out[i]["start_at_ms"])
            {
                out[i]["overlap"] = json!(true);
                out[j]["overlap"] = json!(true);
            }
            if latest.is_none_or(|j| n(&out[j]["end_at_ms"]) < n(&out[i]["end_at_ms"])) {
                latest = Some(i);
            }
        }
        if !out.is_empty() {
            let scheduled=self.query("SELECT json_extract(b.value,'$.title') title,json_extract(b.value,'$.start') start,json_extract(b.value,'$.end') end FROM daily_plans d,json_each(d.proposal_json,'$.blocks') b LEFT JOIN tasks t ON t.id=json_extract(b.value,'$.id') WHERE d.local_date BETWEEN ? AND ? AND d.revision_no=(SELECT max(v.revision_no) FROM daily_plans v WHERE v.local_date=d.local_date) AND t.deleted_at_ms IS NULL AND coalesce(t.status,'todo') NOT IN ('done','cancelled')",&[json!(from),json!(to)])?;
            for row in &mut out {
                let overlaps: Vec<_> = scheduled
                    .iter()
                    .filter(|r| {
                        n(&r["start"]) * 60000 < n(&row["end_at_ms"])
                            && n(&r["end"]) * 60000 > n(&row["start_at_ms"])
                    })
                    .map(|r| &r["title"])
                    .collect();
                if !overlaps.is_empty() && (row["all_day"] != 1 || row["blocks_capacity"] == 1) {
                    row["conflicting_work"] = json!(overlaps);
                }
            }
        }
        Ok(out)
    }
    pub(crate) fn proposal(&self, p: &V) -> R<Proposal> {
        let day = date(&p["date"])?;
        let reserved = self.reserved_outside(day, day)?;
        let mut plan = self.select_day(p, &reserved, &HashSet::new(), None, None)?;
        // An expressly accepted workday can continue a commitment without
        // reserving the same item, minutes or completion credit a second time.
        if day > self.today && plan.total == 0 && plan.capacity > 0 && !reserved.is_empty() {
            let prior = self.one("SELECT d.local_date FROM daily_plans d
                JOIN daily_plan_items i ON i.daily_plan_id=d.id
                JOIN tasks t ON t.id=i.task_id
                WHERE d.local_date>=?1 AND d.local_date<?2
                AND d.revision_no=(SELECT max(x.revision_no) FROM daily_plans x WHERE x.local_date=d.local_date)
                AND i.planned_status='committed' AND t.deleted_at_ms IS NULL
                AND t.status IN ('todo','in_progress') AND coalesce(t.snoozed_until,'')<=?2
                ORDER BY d.local_date DESC LIMIT 1",&[json!(self.today),json!(day)])?;
            plan.continuing_from = prior["local_date"].as_str().map(str::to_owned);
            plan.fingerprint = hash(serde_json::to_vec(&(&plan, p))?);
        }
        Ok(plan)
    }
    // A new revision only releases the dates it replaces. Past allocations
    // are historical, so missed work can be picked up during recovery.
    fn reserved_outside(&self, start: Date, end: Date) -> R<HashSet<String>> {
        let rows = self.query(
            "WITH current AS (
                SELECT id, row_number() OVER (PARTITION BY local_date ORDER BY revision_no DESC) rn
                FROM daily_plans WHERE local_date >= ?1 AND local_date NOT BETWEEN ?2 AND ?3
            )
            SELECT coalesce(i.task_id,i.review_item_id) item
            FROM current d JOIN daily_plan_items i ON d.id=i.daily_plan_id WHERE d.rn=1",
            &[json!(self.today), json!(start), json!(end)],
        )?;
        Ok(rows
            .into_iter()
            .filter_map(|v| v["item"].as_str().map(str::to_owned))
            .collect())
    }
    pub(super) fn requirements(&self) -> R<Vec<V>> {
        self.query("WITH RECURSIVE needs(task_id,node_id,required) AS (
 SELECT task_id,node_id,coalesce(required_level,3) FROM task_knowledge_links WHERE deleted_at_ms IS NULL AND hard=1 AND trim(coalesce(override_reason,''))=''
 UNION SELECT p.task_id,e.from_node_id,coalesce(e.required_level,3) FROM needs p JOIN knowledge_edges e ON e.to_node_id=p.node_id WHERE e.deleted_at_ms IS NULL AND e.edge_type='prerequisite' AND e.hard=1 AND trim(coalesce(e.override_reason,''))=''),
 evidence AS (SELECT m.*,row_number() OVER(PARTITION BY m.node_id ORDER BY m.effective_date DESC,m.created_at_ms DESC,m.rowid DESC) rn FROM mastery_evidence m JOIN assessments a ON a.id=m.assessment_id AND a.node_id=m.node_id AND a.deleted_at_ms IS NULL WHERE m.verified=1 AND m.deleted_at_ms IS NULL AND m.effective_date<=?)
 SELECT p.task_id,p.node_id,k.title,max(p.required) required,m.id evidence_id,m.assessment_id,m.effective_date,m.claimed_level level FROM needs p JOIN tasks t ON t.id=p.task_id AND t.status NOT IN ('cancelled','done') AND t.deleted_at_ms IS NULL LEFT JOIN knowledge_nodes k ON k.id=p.node_id AND k.deleted_at_ms IS NULL LEFT JOIN evidence m ON m.node_id=k.id AND m.rn=1 GROUP BY p.task_id,p.node_id ORDER BY p.task_id,p.node_id",&[json!(self.today)])
    }
    pub(super) fn dependencies(&self) -> R<Vec<V>> {
        self.query("WITH RECURSIVE needs(task_id,prerequisite) AS (
          SELECT dependent_task_id, prerequisite_task_id FROM task_dependencies WHERE deleted_at_ms IS NULL AND hard IS NOT 0
          UNION SELECT n.task_id,d.prerequisite_task_id FROM needs n JOIN task_dependencies d ON d.dependent_task_id=n.prerequisite WHERE d.deleted_at_ms IS NULL AND d.hard IS NOT 0)
          SELECT n.task_id,n.prerequisite,t.due_date,t.fixed FROM needs n JOIN tasks t ON t.id=n.task_id AND t.deleted_at_ms IS NULL AND t.status NOT IN ('done','cancelled') LEFT JOIN tasks pre ON pre.id=n.prerequisite AND pre.deleted_at_ms IS NULL WHERE coalesce(pre.status,'')!='done' ORDER BY n.task_id,EXISTS(SELECT 1 FROM task_dependencies direct WHERE direct.dependent_task_id=n.task_id AND direct.prerequisite_task_id=n.prerequisite AND direct.hard IS NOT 0 AND direct.deleted_at_ms IS NULL) DESC,n.prerequisite",&[])
    }
    pub(super) fn check_ready(&self, id: &V) -> R<()> {
        check(
            !self.dependencies()?.iter().any(|d| d["task_id"] == *id)
                && !self.requirements()?.iter().any(|d| {
                    d["task_id"] == *id && d["level"].as_i64().unwrap_or(-1) < n(&d["required"])
                }),
            "BLOCKED",
        )
    }
    pub(super) fn select_day(
        &self,
        p: &V,
        assigned: &HashSet<String>,
        prior: &HashSet<String>,
        replacing: Option<Date>,
        retained: Option<&V>,
    ) -> R<Proposal> {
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
        for k in ["reserve", "cap", "weekly_cap"] {
            check(
                p[k].is_null() || p[k].as_i64().is_some_and(|x| x >= 0),
                "CAPACITY",
            )?;
        }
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
        let interruption=self.one("SELECT CASE WHEN max(status='pause')=1 THEN 'pause' END status,min(capacity_override) capacity_override FROM interruptions WHERE deleted_at_ms IS NULL AND start_date<=?1 AND coalesce(end_date,?1)>=?1 AND status!='closed' ORDER BY updated_at_ms DESC,id LIMIT 1",&[json!(day)])?;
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
        let used=n(&self.one("SELECT (coalesce(sum(duration_seconds),0)+59)/60 used FROM study_sessions WHERE local_date=? AND deleted_at_ms IS NULL",&[json!(day)])?["used"]);
        let remaining = profiles
            .iter()
            .filter_map(|v| v["daily_cap_minutes"].as_i64())
            .chain(interruption["capacity_override"].as_i64())
            .chain(p["cap"].as_i64())
            .chain(self.settings["daily_capacity"].as_i64())
            .min()
            .map(|v| (v - used).max(0))
            .unwrap_or(max);
        let cap = cap
            .min(remaining)
            .min(protection)
            .min(hard)
            .min(if mode == "minimum" { 25 } else { max })
            .max(0);
        let week = day
            - Duration::days(
                (day.weekday().num_days_from_sunday() as i64
                    - self.settings["week_start"]
                        .as_i64()
                        .unwrap_or(6)
                        .clamp(0, 6))
                .rem_euclid(7),
            );
        let deps = self.dependencies()?;
        let mut conditional = vec![];
        let mut waiting = HashSet::new();
        let mut pressure = HashSet::new();
        for d in &deps {
            let parent = s(&d["prerequisite"]);
            if prior.contains(parent) {
                conditional.push((s(&d["task_id"]).to_owned(), parent.to_owned()));
            } else {
                waiting.insert(s(&d["task_id"]));
            }
            if d["fixed"] == 1 || date(&d["due_date"]).is_ok_and(|v| v <= day + Duration::days(6)) {
                pressure.insert(parent);
            }
        }
        let needs = self.requirements()?;
        let missing: HashSet<_> = needs
            .iter()
            .filter(|d| d["level"].as_i64().unwrap_or(-1) < n(&d["required"]))
            .map(|d| s(&d["task_id"]))
            .collect();
        let mut candidates = vec![];
        let tasks=self.query("SELECT t.id,t.title,t.status,t.next_action,t.area_id,t.priority,t.created_at_ms,t.due_date,t.due_at_ms,t.fixed,t.estimated_minutes,t.occurrence_key,t.goal_id,t.project_id,t.sort_order,a.active,g.priority goal_priority,ar.target_bp,
 g.deleted_at_ms closed_goal,g.status goal_status,CASE WHEN p.deleted_at_ms IS NOT NULL THEN 'archived' ELSE p.status END project_status
 FROM tasks t LEFT JOIN projects p ON p.id=t.project_id LEFT JOIN goals g ON g.id=t.goal_id LEFT JOIN life_areas a ON a.id=t.area_id LEFT JOIN allocation_rules ar ON ar.area_id=t.area_id AND ar.deleted_at_ms IS NULL
 WHERE t.status NOT IN ('done','cancelled','inbox') AND t.deleted_at_ms IS NULL AND (t.snoozed_until IS NULL OR t.snoozed_until<=?) AND NOT EXISTS(SELECT 1 FROM recurrence_rules rr WHERE rr.task_id=t.id AND rr.deleted_at_ms IS NULL)",&[json!(day)])?;
        let series = self.series()?;
        let adjustment=self.one("SELECT shares_json FROM allocation_exceptions WHERE start_date<=?1 AND end_date>=?1 AND deleted_at_ms IS NULL",&[json!(day)])?;
        let temporary = if adjustment.is_object() {
            parse(&adjustment["shares_json"])?
        } else {
            V::Null
        };
        let mut seasonal = V::Null;
        let budget = if series["active_version_id"].is_null() {
            None
        } else {
            let snapshot =
                parse(&self.get("plan_versions", &series["active_version_id"])?["snapshot_json"])?;
            let iso = day.to_string();
            if let Some(period) = list(&snapshot["seasons"])
                .iter()
                .find(|r| s(&r["start_date"]) <= iso.as_str() && iso.as_str() <= s(&r["end_date"]))
            {
                seasonal = period.clone();
            }
            seasonal["weekly_minutes"]
                .as_i64()
                .or(snapshot["plan"]["weekly_minutes"].as_i64())
        };
        let cap = if seasonal["kind"] == "rest" {
            0
        } else {
            seasonal["daily_cap_minutes"]
                .as_i64()
                .map_or(cap, |limit| cap.min((limit - used).max(0)))
        };
        let budget = budget
            .into_iter()
            .chain(self.settings["weekly_capacity"].as_i64())
            .min();
        let weekly = budget
            .into_iter()
            .chain(p["weekly_cap"].as_i64())
            .min()
            .unwrap_or_default();
        // Logs are actual time. Reservations are outstanding work, not a proxy for
        // logged time. Count each session once, ignore superseded and missed slots.
        let projected=self.query("WITH entries AS (
          SELECT area_id,duration_seconds seconds FROM study_sessions WHERE deleted_at_ms IS NULL AND local_date BETWEEN ?1 AND ?2
          UNION ALL
          SELECT t.area_id,60*min(i.estimate_minutes,coalesce(t.estimated_minutes,i.estimate_minutes))
          FROM daily_plans d JOIN daily_plan_items i ON d.id=i.daily_plan_id LEFT JOIN tasks t ON t.id=i.task_id
          WHERE d.local_date BETWEEN max(?1,?5) AND ?2 AND d.local_date<>?3 AND (?4 IS NULL OR d.local_date NOT BETWEEN ?3 AND ?4)
          AND d.revision_no=(SELECT max(v.revision_no) FROM daily_plans v WHERE v.local_date=d.local_date)
          AND ((i.task_id IS NULL AND EXISTS(SELECT 1 FROM review_items r WHERE r.id=i.review_item_id AND r.deleted_at_ms IS NULL AND r.active IS NOT 0 AND r.due_date<=d.local_date)) OR (t.deleted_at_ms IS NULL AND t.status NOT IN ('done','cancelled'))))
          SELECT area_id,sum(seconds)/60.0 minutes,sum(seconds) seconds FROM entries GROUP BY area_id ORDER BY area_id",
          &[json!(week),json!(week+Duration::days(6)),json!(day),json!(replacing),json!(self.today)])?;
        let allocated: HashMap<_, _> = projected
            .iter()
            .map(|v| (s(&v["area_id"]), v["minutes"].as_f64().unwrap_or_default()))
            .collect();
        let limit = match (budget, p["weekly_cap"].as_i64()) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        let cap = if let Some(limit) = limit {
            check(limit >= 0, "CAPACITY")?;
            let seconds: i64 = projected.iter().map(|v| n(&v["seconds"])).sum();
            cap.min((limit - (seconds + 59) / 60).max(0))
        } else {
            cap
        };
        // A retained day must be checked against the same fresh candidate rules
        // as a new proposal, even though it already owns these reservations.
        let held = retained.map(|original| {
            list(&original["blocks"])
                .iter()
                .map(|b| s(&b["id"]))
                .collect::<HashSet<_>>()
        });
        let exclude = |key: &str| match &held {
            Some(ids) => !ids.contains(key),
            None => assigned.contains(key),
        };
        for t in tasks {
            if exclude(s(&t["id"])) {
                continue;
            }
            let due = date(&t["due_date"]).ok();
            let days = due.map(|d| (d - day).num_days()).unwrap_or(999);
            let priority = match t["priority"].as_str().unwrap_or(s(&t["goal_priority"])) {
                "low" => 0.2,
                "high" => 0.8,
                "critical" => 1.,
                _ => 0.5,
            };
            let share = if temporary.is_object() {
                n(&temporary[s(&t["area_id"])])
            } else {
                n(&t["target_bp"])
            };
            let target = weekly as f64 * share as f64 / 10000.;
            let mut factors = [
                priority,
                if due.is_none() {
                    0.2
                } else {
                    (1. - days as f64 / 15.).clamp(0., 1.)
                },
                ((target - allocated.get(s(&t["area_id"])).copied().unwrap_or_default())
                    / target.max(1.))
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
            let key = s(&t["id"]);
            if p["strategy"] == "unlock" && pressure.contains(key) {
                factors[0] = 1.;
                factors[1] = 1.;
            }
            let blocked = if t["occurrence_key"].is_string() && days > 0 {
                Some("future_occurrence".into())
            } else if t["fixed"] == 1 && days < 0 {
                Some("missed".into())
            } else if t["occurrence_key"].is_string()
                && days < 0
                && t["fixed"] != 1
                && t["priority"] != "critical"
            {
                Some("expired".into())
            } else if matches!(
                s(&t["project_status"]),
                "archived" | "completed" | "paused" | "draft"
            ) {
                Some("obsolete".into())
            } else if missing.contains(key) {
                Some("prerequisite".into())
            } else if waiting.contains(key) || t["status"] == "blocked" {
                Some("blocked".into())
            } else if (t["closed_goal"].is_number()
                || matches!(s(&t["goal_status"]), "archived" | "completed" | "paused"))
                && t["fixed"] != 1
                && t["priority"] != "critical"
            {
                Some("obsolete".into())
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
        let review_limit = self.review_allowance(day)?;
        let fetch = assigned.len() as i64 + review_limit;
        let review_ids = retained
            .map(|original| json!(original["blocks"].to_string()))
            .unwrap_or(V::Null);
        for r in self.query("SELECT r.*,coalesce(f.front,k.title,pr.title,r.front) title FROM review_items r LEFT JOIN flashcards f ON f.id=r.flashcard_id LEFT JOIN knowledge_nodes k ON k.id=r.node_id LEFT JOIN problem_records pr ON pr.id=r.problem_id WHERE f.deleted_at_ms IS NULL AND f.active IS NOT 0 AND (f.language_id IS NULL OR EXISTS(SELECT 1 FROM languages l WHERE l.id=f.language_id AND l.active IS NOT 0 AND l.deleted_at_ms IS NULL)) AND k.deleted_at_ms IS NULL AND pr.deleted_at_ms IS NULL AND r.deleted_at_ms IS NULL AND r.active IS NOT 0 AND r.due_date<=?1 AND (?2 IS NULL OR r.id IN (SELECT json_extract(value,'$.id') FROM json_each(?2))) ORDER BY r.due_date,r.priority DESC,r.id LIMIT ?3",&[json!(day),review_ids,json!(fetch)])?{
 if exclude(s(&r["id"])){continue}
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
        let mut review_left = review_limit;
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
        if let Some(original) = retained {
            let mut result = Proposal {
                capacity: cap,
                windows: slots,
                ..Default::default()
            };
            let available: HashMap<_, _> =
                candidates.into_iter().map(|t| (t.id.clone(), t)).collect();
            let completed=self.query("SELECT id FROM tasks WHERE status='done' AND deleted_at_ms IS NULL AND id IN (SELECT json_extract(value,'$.id') FROM json_each(?))",&[json!(original["blocks"].to_string())])?;
            let done: HashSet<_> = completed.iter().map(|r| s(&r["id"])).collect();
            for block in list(&original["blocks"]) {
                let id = s(&block["id"]);
                if done.contains(id) {
                    continue;
                }
                let start = n(&block["start"]);
                let end = n(&block["end"]);
                let estimate = n(&block["estimate"]);
                result.total += estimate;
                let reason = match available.get(id) {
                    None => Some("unavailable"),
                    Some(t) if t.blocked.is_some() => t.blocked.as_deref(),
                    Some(t) if end > t.cutoff.unwrap_or(i64::MAX) => Some("deadline"),
                    Some(t)
                        if t.minutes.unwrap_or(if t.review { 3 } else { 25 }) != estimate
                            || end - start != estimate =>
                    {
                        Some("estimate_changed")
                    }
                    _ if !result.windows.iter().any(|(a, z)| *a <= start && end <= *z) => {
                        Some("window_changed")
                    }
                    _ if result.total > cap => Some("capacity"),
                    _ => None,
                };
                if let Some(reason) = reason {
                    result.rejected.push((id.to_owned(), reason.to_owned()));
                }
            }
            return Ok(result);
        }
        let solve = if p["strategy"] == "greedy" {
            propose
        } else {
            optimize
        };
        let stretch = if let Some(id) = p["stretch_task"].as_str() {
            let index = candidates
                .iter()
                .position(|t| t.id == id)
                .ok_or(err("TASK"))?;
            let x = candidates.remove(index);
            check(
                !x.fixed
                    && x.due.is_none()
                    && !x.review
                    && x.minutes.is_some()
                    && x.blocked.is_none()
                    && !deps.iter().any(|d| d["prerequisite"] == id),
                "TASK",
            )?;
            Some(x)
        } else {
            None
        };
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
            let mut remaining = solve(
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
            solve(day, slots, cap, weights, candidates)
        };
        result.committed_minutes = result.total;
        if let Some(task) = stretch {
            let gaps = free(
                result.windows.clone(),
                result.blocks.iter().map(|b| (b.start, b.end)).collect(),
            );
            let id = task.id.clone();
            let optional = propose(day, gaps, cap - result.total, weights, vec![task]);
            if optional.total > 0 {
                result.stretch = Some(id);
            }
            result.total += optional.total;
            result.blocks.extend(optional.blocks);
            result.blocks.sort_by_key(|b| b.start);
            result.unscheduled.extend(optional.unscheduled);
            result.rejected.extend(optional.rejected);
        }
        conditional.retain(|(id, _)| result.blocks.iter().any(|b| &b.id == id));
        result.conditional = conditional;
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
        let mut saved = json!(result);
        for key in ["start", "end", "mode", "reserve", "cap", "weekly_cap"] {
            saved["constraints"][key] = cfg[key].clone();
        }
        self.persist_day(cfg, saved, "PlanAccepted")
    }
    pub(super) fn persist_day(&self, cfg: &V, mut saved: V, event: &str) -> R<V> {
        let prev = self.query(
            "SELECT id FROM daily_plans WHERE local_date=? ORDER BY revision_no",
            &[cfg["date"].clone()],
        )?;
        if event != "PlanAccepted" {
            saved["fingerprint"] = V::Null;
            saved["revision"] = json!(self.rev);
        }
        let id=self.put("daily_plans",&V::Null,json!({"local_date":cfg["date"],"timezone":self.tz.to_string(),"plan_version_id":self.series()?["active_version_id"],"revision_no":prev.len()+1,"baseline_revision":prev.first().map(|x|&x["id"]),"mode":cfg["mode"],"capacity_minutes":saved["capacity"],"proposal_json":saved.to_string(),"accepted_at_ms":self.now}),event)?;
        for (i, b) in list(&saved["blocks"]).iter().enumerate() {
            let mut data = json!({"daily_plan_id":id,"estimate_minutes":b["estimate"],"sort_order":i,"planned_status":if saved["stretch"]==b["id"]{"stretch"}else{"committed"}});
            data[if b["review"] == true {
                "review_item_id"
            } else {
                "task_id"
            }] = b["id"].clone();
            data["attribution_json"] = json!(self.slot_attribution(&data)?.to_string());
            self.put("daily_plan_items", &V::Null, data, "Committed")?;
        }
        Ok(id)
    }
    pub(crate) fn week(&self, p: &V, commit: bool) -> R<V> {
        let input = &p["input"];
        let from = date(&input["date"])?;
        check(from >= self.today, "DATE")?;
        check(
            input["manual_task"].is_null() && input["stretch_task"].is_null(),
            "TASK",
        )?;
        let deadlines=self.query("SELECT id,fixed,due_date FROM tasks WHERE deleted_at_ms IS NULL AND status NOT IN ('cancelled','done') AND (fixed=1 OR due_date<=?)",&[json!(from+Duration::days(6))])?;
        let map: HashMap<_, _> = deadlines.iter().map(|r| (s(&r["id"]), r)).collect();
        let rank = |v: &V| {
            let mut score = (0, 0, 0i64, 0i64);
            for day in list(&v["days"]) {
                for block in list(&day["plan"]["blocks"]) {
                    if let Some(t) = map.get(s(&block["id"])) {
                        score.0 += i64::from(t["fixed"] == 1);
                        score.1 += i64::from(
                            t["due_date"].is_string() && s(&day["date"]) <= s(&t["due_date"]),
                        );
                    }
                    score.2 += 1;
                    score.3 += n(&block["estimate"]);
                }
            }
            score
        };
        let large = scalar(
            self.db,
            "SELECT count(*) FROM tasks WHERE deleted_at_ms IS NULL AND status NOT IN ('done','cancelled','inbox')",
        )? > 512;
        let mut winner = if large && input["strategy"] != "greedy" {
            "rolling"
        } else {
            "greedy"
        };
        let mut best = self.trajectory(input, from, winner, false)?;
        let mut trials = vec![json!({"strategy":winner,"result":rank(&best)})];
        if input["strategy"] != "greedy" && !large {
            for strategy in ["beam", "unlock"] {
                if strategy == "unlock" && self.dependencies()?.is_empty() {
                    continue;
                }
                let trial = self.trajectory(input, from, strategy, false)?;
                trials.push(json!({"strategy":strategy,"result":rank(&trial)}));
                if rank(&trial) > rank(&best) {
                    winner = strategy;
                    best = trial;
                }
            }
        }
        let fingerprint = hash(serde_json::to_vec(&(input, &best, self.rev, winner))?);
        if commit {
            check(p["proposal"]["fingerprint"] == fingerprint, "STALE")?;
            check(
                list(&best["days"])
                    .iter()
                    .any(|d| d["status"] == "proposed"),
                "UNKNOWN_CAPACITY",
            )?;
            let actual = self.trajectory(input, from, winner, true)?;
            check(actual == best, "STALE")?;
        }
        best["fingerprint"] = json!(fingerprint);
        best["strategy"] = json!(winner);
        best["trials"] = json!(trials);
        Ok(best)
    }
    fn trajectory(&self, input: &V, from: Date, strategy: &str, commit: bool) -> R<V> {
        let mut prior = HashSet::new();
        let mut seen = self.reserved_outside(from, from + Duration::days(6))?;
        let mut claimed = seen.clone();
        let mut retained_prior = HashSet::new();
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
            cfg["strategy"] = json!(strategy);
            let existing=self.one("SELECT revision_no,proposal_json FROM daily_plans WHERE local_date=? ORDER BY revision_no DESC LIMIT 1",&[json!(day)])?;
            if existing.is_object() && input["redistribute"] != true {
                let original = parse(&existing["proposal_json"])?;
                let mut verify = cfg.clone();
                if original["constraints"].is_object() {
                    for (k, v) in original["constraints"].as_object().unwrap() {
                        if verify[k].is_null() {
                            verify[k] = v.clone();
                        }
                    }
                }
                let remaining =
                    self.select_day(&verify, &seen, &retained_prior, None, Some(&original));
                let source_titles: HashMap<_, _> = list(&original["blocks"])
                    .iter()
                    .map(|b| (s(&b["id"]), s(&b["title"])))
                    .collect();
                let mut conflicts = vec![];
                let known = match remaining {
                    Err(e) if e.code == "UNKNOWN_CAPACITY" => false,
                    Err(e) => return Err(e),
                    Ok(checked) => {
                        for (id, reason) in checked.rejected {
                            conflicts.push(json!({"id":id,"reason":reason,"title":source_titles.get(id.as_str())}));
                        }
                        true
                    }
                };
                for block in list(&original["blocks"]) {
                    let id = s(&block["id"]).to_owned();
                    seen.insert(id.clone());
                    if !claimed.insert(id.clone()) {
                        conflicts.push(json!({"id":id,"reason":"duplicate_reservation","title":block["title"]}));
                    }
                }
                // Only a still-feasible commitment can unlock a later day.
                // The baseline never consumes conditional prerequisites.
                let validity = known.then_some(conflicts.is_empty());
                if validity == Some(true) {
                    for block in list(&original["blocks"]) {
                        if block["id"] != original["stretch"] && block["review"] != true {
                            let id = s(&block["id"]).to_owned();
                            retained_prior.insert(id.clone());
                            if strategy != "greedy" {
                                prior.insert(id);
                            }
                        }
                    }
                }
                plans.push(json!({"date":day,"status":"retained","fits_windows":validity,"retained_conflicts":conflicts,"minutes":original["total"]}));
                continue;
            }
            let result = match self.select_day(
                &cfg,
                &seen,
                &prior,
                (input["redistribute"] == true).then_some(from + Duration::days(6)),
                None,
            ) {
                Err(e) if e.code == "UNKNOWN_CAPACITY" => {
                    check(!existing.is_object(), "UNKNOWN_CAPACITY")?;
                    plans.push(json!({"date":day,"status":"unknown"}));
                    continue;
                }
                x => x?,
            };
            for block in &result.blocks {
                seen.insert(block.id.clone());
                claimed.insert(block.id.clone());
                retained_prior.insert(block.id.clone());
                if strategy != "greedy" {
                    prior.insert(block.id.clone());
                }
            }
            total += result.total;
            self.save_day(&cfg, &result)?;
            plans.push(json!({"date":day,"status":"proposed","plan":result,"previous":existing["revision_no"]}));
        }
        if !commit {
            self.db.execute_batch("ROLLBACK TO rolling_week")?;
        }
        self.db.execute_batch("RELEASE rolling_week")?;
        Ok(json!({"days":plans,"total":total}))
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
    pub(crate) fn change_tasks(&self, p: &V) -> R<V> {
        let ids = list(&p["ids"]);
        check(!ids.is_empty() && ids.len() <= 100, "LIMIT")?;
        let ranks = if p["action"] == "order" {
            self.order_slots(ids)?
        } else {
            vec![]
        };
        let mut unique = HashSet::new();
        let mut changed = vec![];
        for (i, id) in ids.iter().enumerate() {
            let t = self.get("tasks", id)?;
            check(
                unique.insert(s(id))
                    && (matches!(s(&t["status"]), "cancelled" | "done")
                        == (p["action"] == "reopen")),
                "TASK",
            )?;
            let patch = match s(&p["action"]) {
                "partial" => {
                    let done = n(&p["minutes"]);
                    let total = n(&t["estimated_minutes"]);
                    check(
                        done > 0 && done < total && t["status"] != "blocked",
                        "ESTIMATE",
                    )?;
                    self.check_ready(id)?;
                    json!({"estimated_minutes":total-done,"status":"in_progress"})
                }
                "complete" => {
                    check(p["confirm"] == true, "CONFIRM_DONE")?;
                    self.check_ready(id)?;
                    json!({"status":"done","completed_at_ms":self.now})
                }
                "reopen" => {
                    check(
                        t["reason"] != "SeriesSkipped" && t["reason"] != "SeriesSuspended",
                        "SERIES_EDIT",
                    )?;
                    json!({"status":"todo","completed_at_ms":null})
                }
                "cancel" => {
                    check(
                        p["confirm"] == true && t["fixed"] != 1 && t["priority"] != "critical",
                        "FIXED",
                    )?;
                    json!({"status":"cancelled","reason":p["reason"]})
                }
                "defer" => {
                    check(t["fixed"] != 1, "FIXED")?;
                    check(date(&p["date"])? > self.today, "DATE")?;
                    json!({"snoozed_until":p["date"]})
                }
                "order" => json!({"sort_order":ranks[i]}),
                "priority" => {
                    check(
                        matches!(s(&p["priority"]), "low" | "normal" | "high" | "critical"),
                        "TASK",
                    )?;
                    json!({"priority":p["priority"]})
                }
                _ => return Err(err("ACTION")),
            };
            if matches!(s(&p["action"]), "partial" | "cancel" | "defer") {
                let ctx = self.split_context(&t)?;
                self.put_context(
                    "tasks",
                    id,
                    patch,
                    "BatchEdited",
                    json!({"slots":ctx["slots"]}),
                )?;
                self.revise_slots(id, &V::Null, &V::Null)?;
            } else {
                self.put("tasks", id, patch, "BatchEdited")?;
            }
            changed.push(self.one("SELECT event_id FROM sync_events WHERE entity_type='tasks' AND entity_id=? ORDER BY device_seq DESC LIMIT 1",std::slice::from_ref(id))?["event_id"].clone());
        }
        Ok(json!(changed))
    }
    pub(crate) fn undo_tasks(&self, p: &V) -> R<V> {
        let events = list(&p["events"]);
        check(!events.is_empty() && events.len() <= 100, "LIMIT")?;
        for event in events {
            let r=self.one("SELECT e.entity_id,e.device_seq,e.payload_json,e.base_revision,a.diff_json FROM sync_events e JOIN audit_log a ON a.id=e.event_id WHERE e.event_id=? AND e.entity_type='tasks' AND a.action='BatchEdited'",std::slice::from_ref(event))?;
            let id = &r["entity_id"];
            let current = self.get("tasks", id)?;
            check(
                n(&current["revision"]) == n(&r["base_revision"]) + 1,
                "STALE",
            )?;
            let mut patch = parse(&r["payload_json"])?;
            let fields = patch.as_object_mut().ok_or(err("FIELDS"))?;
            fields.remove("revision");
            fields.remove("updated_at_ms");
            let context = parse(&r["diff_json"])?;
            let history = if context["before"].is_object() {
                vec![]
            } else {
                self.query("SELECT payload_json FROM sync_events WHERE entity_type='tasks' AND entity_id=? AND device_seq<? ORDER BY device_seq DESC",&[id.clone(),r["device_seq"].clone()])?
            };
            let values = history
                .iter()
                .map(|e| parse(&e["payload_json"]))
                .collect::<R<Vec<_>>>()?;
            for (k, v) in patch.as_object_mut().ok_or(err("FIELDS"))? {
                check(
                    matches!(
                        k.as_str(),
                        "status"
                            | "reason"
                            | "snoozed_until"
                            | "sort_order"
                            | "priority"
                            | "completed_at_ms"
                            | "estimated_minutes"
                    ),
                    "FIELD",
                )?;
                if let Some(previous) = context["before"].get(k) {
                    *v = previous.clone();
                    continue;
                }
                *v = values
                    .iter()
                    .find_map(|r| r.get(k))
                    .cloned()
                    .unwrap_or(V::Null);
            }
            if patch["status"] == "done" {
                self.check_ready(id)?;
            }
            self.put("tasks", id, patch, "BatchUndone")?;
            if context["slots"].is_array() {
                self.revise_slots(id, &V::Null, &context["slots"])?;
            }
        }
        Ok(json!(events.len()))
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
                self.check_ready(id)?;
                self.put(
                    "tasks",
                    id,
                    json!({"status":"done","completed_at_ms":self.now}),
                    "TaskCompleted",
                )
            }
            "split" => {
                check(!matches!(s(&t["status"]),"done"|"cancelled") && t["fixed"]!=1 && t["occurrence_key"].is_null() && !self.one("SELECT id FROM recurrence_rules WHERE task_id=? AND deleted_at_ms IS NULL",std::slice::from_ref(id))?.is_object(),"FIXED")?;
                let size = n(&p["minutes"]);
                check(!s(&p["title"]).trim().is_empty(), "TASK")?;
                check(size > 0 && size < n(&t["estimated_minutes"]), "ESTIMATE")?;
                let context = self.split_context(&t)?;
                self.put(
                    "tasks",
                    id,
                    json!({"estimated_minutes":n(&t["estimated_minutes"])-size}),
                    "Split",
                )?;
                let mut data =
                    json!({"parent_task_id":id,"title":p["title"],"estimated_minutes":size});
                for key in [
                    "area_id",
                    "goal_id",
                    "milestone_id",
                    "project_id",
                    "resource_id",
                    "priority",
                    "due_date",
                    "due_time",
                    "due_at_ms",
                    "snoozed_until",
                    "status",
                    "next_action",
                    "description",
                    "reason",
                    "sort_order",
                    "fixed",
                ] {
                    data[key] = t[key].clone();
                }
                let child = self.put_context("tasks", &V::Null, data, "Split", context)?;
                self.inherit_links(id, &child)?;
                self.revise_slots(id, &V::Null, &V::Null)?;
                Ok(child)
            }
            _ => Err(err("COMMAND")),
        }
    }
    fn inherit_links(&self, source: &V, target: &V) -> R<()> {
        for (table, field) in [
            ("task_dependencies", "dependent_task_id"),
            ("task_dependencies", "prerequisite_task_id"),
            ("task_knowledge_links", "task_id"),
        ] {
            for mut link in self.query(
                &format!("SELECT * FROM {table} WHERE {field}=? AND deleted_at_ms IS NULL"),
                std::slice::from_ref(source),
            )? {
                link.as_object_mut()
                    .unwrap()
                    .retain(|k, _| !CATALOG[table]["fields"][k].is_null());
                link[field] = target.clone();
                self.put(table, &V::Null, link, "LinkInherited")?;
            }
        }
        Ok(())
    }
    pub(crate) fn materialize(&self, p: &V) -> R<V> {
        let rule = self.get("recurrence_rules", &p["id"])?;
        let day = date(&p["date"])?;
        check(occurs(&rule, day)?, "OCCURRENCE")?;
        let exception=self.one("SELECT exception_type,replacement_date FROM recurrence_exceptions WHERE rule_id=? AND occurrence_date=? AND deleted_at_ms IS NULL",&[rule["id"].clone(),json!(day)])?;
        check(exception["exception_type"] != "skip", "SKIPPED")?;
        let key = json!(format!("{}:{day}", s(&rule["id"])));
        let old = self.one(
            "SELECT t.id FROM tasks t JOIN recurrence_rules r ON r.id=substr(t.occurrence_key,1,36) WHERE t.occurrence_key=?1 OR (r.task_id=?2 AND substr(t.occurrence_key,38)=?3 AND t.deleted_at_ms IS NULL) ORDER BY t.occurrence_key=?1 DESC LIMIT 1",
            &[key.clone(),rule["task_id"].clone(),json!(day)],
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
        let id = self.put("tasks", &V::Null, t, "OccurrenceCreated")?;
        self.inherit_links(&rule["task_id"], &id)?;
        Ok(id)
    }
}
pub(super) fn event_segment(master: &V, rule: &V) -> V {
    let mut e = master.clone();
    if !rule["end_clock"].is_null() {
        e["end"] = rule["end_clock"].clone();
    }
    e["span_days"] = rule["span_days"].clone();
    e
}
pub(super) fn event_bounds(e: &V, day: Option<Date>, x: Option<&V>) -> R<(i64, i64)> {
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
    let span = x["span_days"]
        .as_i64()
        .or(e["span_days"].as_i64())
        .unwrap_or((b - a).num_days());
    check((i64::from(all)..=366).contains(&span), "WINDOW")?;
    let end = stamp(tz, day + Duration::days(span), clock("end")?)?;
    check(end > start, "WINDOW")?;
    Ok((start, end))
}
