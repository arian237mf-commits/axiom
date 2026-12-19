use super::execution::{event_bounds, event_segment};
use super::*;
use engines::schedule::{occurs, stamp};

fn writable(table: &str, mut row: V) -> V {
    row.as_object_mut().unwrap().retain(|key, _| {
        !CATALOG[table]["fields"][key].is_null() && !HIDDEN.contains(&key.as_str())
    });
    row
}
impl Service<'_> {
    pub(super) fn calendar_duplicate(&self, uid: &V) -> R<bool> {
        if !uid.is_string() {
            return Ok(false);
        }
        if self.one("SELECT id FROM calendar_events WHERE (external_uid=?1 OR id=?1) AND deleted_at_ms IS NULL",std::slice::from_ref(uid))?.is_object(){return Ok(true);}
        if let Some((root, day)) = s(uid).rsplit_once("-axiom-segment-") {
            return Ok(self.one("SELECT r.id FROM calendar_events e JOIN recurrence_rules r ON r.event_id=e.id WHERE coalesce(e.external_uid,e.id)=? AND r.start_date=? AND r.deleted_at_ms IS NULL AND e.deleted_at_ms IS NULL",&[json!(root),json!(day)])?.is_object());
        }
        Ok(false)
    }
    pub(crate) fn calendar_preview(&self, p: &V) -> R<V> {
        check(list(&p["entries"]).len() <= 30000, "LIMIT")?;
        let mut missing = vec![];
        let mut duplicates = vec![];
        let mut seen = HashSet::new();
        for item in list(&p["entries"])
            .iter()
            .filter(|v| v["table"] == "calendar_events")
        {
            let data = &item["data"];
            let uid = &data["external_uid"];
            if self.calendar_duplicate(uid)? || uid.is_string() && !seen.insert(s(uid)) {
                duplicates.push(uid);
                continue;
            }
            for (key, table) in [("area_id", "life_areas"), ("task_id", "tasks")] {
                let id = &data[key];
                if id.is_string()
                    && self
                        .one(
                            &format!("SELECT id FROM {table} WHERE id=? AND deleted_at_ms IS NULL"),
                            std::slice::from_ref(id),
                        )?
                        .is_null()
                {
                    let title = &item["links"][key];
                    let matches = self.query(
                        &format!(
                            "SELECT id FROM {table} WHERE title=? AND deleted_at_ms IS NULL LIMIT 2"
                        ),
                        std::slice::from_ref(title),
                    )?;
                    missing.push(json!({"uid":uid,"field":key,"id":id,"title":title,"match":if matches.len()==1{matches[0]["id"].clone()}else{V::Null}}));
                }
            }
        }
        Ok(json!({"missing":missing,"duplicates":duplicates}))
    }
    pub(crate) fn calendar_archive(&self) -> R<V> {
        let mut entries = vec![];
        for (table, sql) in [
            (
                "calendar_events",
                "SELECT * FROM calendar_events WHERE deleted_at_ms IS NULL ORDER BY id",
            ),
            (
                "recurrence_rules",
                "SELECT r.* FROM recurrence_rules r JOIN calendar_events e ON e.id=r.event_id WHERE e.deleted_at_ms IS NULL AND r.deleted_at_ms IS NULL ORDER BY r.start_date,r.id",
            ),
            (
                "recurrence_exceptions",
                "SELECT x.* FROM recurrence_exceptions x JOIN recurrence_rules r ON r.id=x.rule_id JOIN calendar_events e ON e.id=r.event_id WHERE x.deleted_at_ms IS NULL AND r.deleted_at_ms IS NULL AND e.deleted_at_ms IS NULL ORDER BY x.occurrence_date,x.id",
            ),
        ] {
            for row in self.query(sql, &[])? {
                let id = s(&row["id"]).to_owned();
                let mut data = writable(table, row);
                if table == "calendar_events" && data["external_uid"].is_null() {
                    data["external_uid"] = json!(id);
                }
                for k in ["event_id", "rule_id"] {
                    if data[k].is_string() {
                        data[k] = json!(format!("${}", s(&data[k])));
                    }
                }
                let mut entry = json!({"key":format!("${id}"),"table":table,"data":data});
                if table == "calendar_events" {
                    for (field, target) in [("area_id", "life_areas"), ("task_id", "tasks")] {
                        if data[field].is_string() {
                            entry["links"][field] = self.one(
                                &format!("SELECT title FROM {target} WHERE id=?"),
                                std::slice::from_ref(&data[field]),
                            )?["title"]
                                .clone();
                        }
                    }
                } else if table == "recurrence_exceptions" {
                    let mut rule = self.get(
                        "recurrence_rules",
                        &json!(s(&data["rule_id"]).trim_start_matches('$')),
                    )?;
                    rule["paused"] = json!(0);
                    if !occurs(&rule, date(&data["occurrence_date"])?)? {
                        entry["dormant"] = json!(true);
                    }
                }
                entries.push(entry);
            }
        }
        Ok(json!({"kind":"axiom.calendar","version":1,"entries":entries}))
    }
    pub(crate) fn series_change(&self, p: &V) -> R<V> {
        let changed = self.change_segment(p)?;
        if p["action"] == "cancel" {
            // A cut on an older segment must also stop all already-split
            // successors. A conflict on any segment rolls the entire cut back.
            let r = self.get("recurrence_rules", &changed)?;
            for later in self.query(
              "SELECT id,start_date FROM recurrence_rules r WHERE (task_id=?1 OR habit_id=?2 OR event_id=?3)
               AND start_date>?4 AND deleted_at_ms IS NULL
               AND NOT EXISTS(SELECT 1 FROM audit_log a WHERE a.entity_id=r.id AND a.action='SeriesCancelled')
               ORDER BY start_date,id",
              &[r["task_id"].clone(),r["habit_id"].clone(),r["event_id"].clone(),p["date"].clone()])?{
                self.change_segment(&json!({"action":"cancel","date":later["start_date"],"id":later["id"],"keep_started":p["keep_started"]}))?;
            }
        }
        Ok(changed)
    }
    fn change_segment(&self, p: &V) -> R<V> {
        let id = &p["id"];
        let mut rule = self.get("recurrence_rules", id)?;
        let day = date(&p["date"])?;
        let start = date(&rule["start_date"])?;
        check(
            day >= self.today
                && day >= start
                && (rule["end_date"].is_null() || day <= date(&rule["end_date"])?),
            "DATE",
        )?;
        let action = s(&p["action"]);
        check(
            self.one(
                "SELECT action FROM audit_log WHERE entity_id=? ORDER BY rowid DESC LIMIT 1",
                std::slice::from_ref(id),
            )?["action"]
                != "SeriesCancelled",
            "SERIES_CLOSED",
        )?;
        if p["revision"].is_number() {
            check(rule["revision"] == p["revision"], "STALE")?;
        }
        if matches!(action, "skip" | "move") {
            let old=self.one("SELECT id FROM recurrence_exceptions WHERE rule_id=? AND occurrence_date=? AND deleted_at_ms IS NULL",&[id.clone(),json!(day)])?;
            return self.save(&json!({"table":"recurrence_exceptions","id":old["id"],"override":p["override"],"data":{"rule_id":id,"occurrence_date":day,"exception_type":action,"replacement_date":p["replacement_date"],"start":p["start"],"end":p["end"],"span_days":p["span_days"]}}));
        }
        check(
            matches!(action, "pause" | "resume" | "future" | "cancel"),
            "ACTION",
        )?;
        let mut next = writable("recurrence_rules", rule.clone());
        if action == "future" {
            check(rule["paused"] != 1, "ACTION")?;
        }
        next["start_date"] = json!(day);
        if action == "future" {
            for field in [
                "start_date",
                "end_date",
                "days",
                "frequency",
                "span_days",
                "end_clock",
                "last_day",
            ] {
                if let Some(v) = p.get(field) {
                    next[field] = v.clone();
                }
            }
            check(date(&next["start_date"])? >= day, "DATE")?;
            if next["frequency"] != "monthly" {
                next["last_day"] = V::Null;
            }
            if next["frequency"] != "weekdays" {
                next["days"] = V::Null;
            }
            if rule["frequency"] == next["frequency"]
                && matches!(s(&next["frequency"]), "weekly" | "monthly")
                && next["start_date"] == day.to_string()
                && !occurs(&rule, day)?
            {
                return Err(err("OCCURRENCE"));
            }
        } else {
            next["paused"] = json!(i64::from(action != "resume"));
        }
        if action == "pause" {
            check(rule["paused"] != 1, "ACTION")?;
            next["paused_anchor"] = rule["start_date"].clone();
        }
        if action == "resume" {
            check(rule["paused"] == 1, "ACTION")?;
            next["paused_anchor"] = V::Null;
        }
        if action == "resume" && matches!(s(&rule["frequency"]), "weekly" | "monthly") {
            rule["paused"] = json!(0);
            if rule["paused_anchor"].is_string() {
                rule["start_date"] = rule["paused_anchor"].clone();
            }
            let mut anchor = day;
            while !occurs(&rule, anchor)? {
                anchor += Duration::days(1);
                check((anchor - day).num_days() <= 62, "OCCURRENCE")?;
            }
            next["start_date"] = json!(anchor);
        }
        if action == "cancel" {
            next["end_date"] = json!(day);
        }
        let mut evt = if action == "cancel" {
            "SeriesCancelled"
        } else {
            "SeriesChanged"
        };
        check(self.one("SELECT id FROM recurrence_rules WHERE id<>?1 AND deleted_at_ms IS NULL AND (event_id=?2 OR habit_id=?3 OR task_id=?4) AND start_date<=coalesce(?5,'9999-12-31') AND coalesce(end_date,'9999-12-31')>=?6 LIMIT 1",&[id.clone(),rule["event_id"].clone(),rule["habit_id"].clone(),rule["task_id"].clone(),next["end_date"].clone(),next["start_date"].clone()])?.is_null(),"SERIES_OVERLAP")?;
        self.validate_execution("recurrence_rules", id, &mut next, &rule, &mut evt)?;
        let new_id = if day == start {
            self.put("recurrence_rules", id, next.clone(), evt)?
        } else {
            self.put(
                "recurrence_rules",
                id,
                json!({"end_date":day-Duration::days(1)}),
                "SeriesClosed",
            )?;
            self.put("recurrence_rules", &V::Null, next.clone(), evt)?
        };
        let mut active = next.clone();
        active["paused"] = json!(0);
        // Keep inactive exceptions attached to the segment. They can become
        // relevant again after a later pattern edit. Never erase a moved instance.
        for x in self.query("SELECT * FROM recurrence_exceptions WHERE rule_id=? AND occurrence_date>=? AND deleted_at_ms IS NULL",&[id.clone(),json!(day)])?{
            if !occurs(&active,date(&x["occurrence_date"])?)? && x["exception_type"]=="move" && action=="future"{
                check(p["keep_started"]==true,"SERIES_CONFLICT")?;
            }
            if new_id!=*id{self.put("recurrence_exceptions",&x["id"],json!({"rule_id":new_id}),"SeriesExceptionRebased")?;}
        }
        for t in self.query("SELECT * FROM tasks WHERE substr(occurrence_key,1,37)=? AND substr(occurrence_key,38)>=? AND deleted_at_ms IS NULL",&[json!(format!("{}:",s(id))),json!(day)])?{
            let anchor=date(&json!(&s(&t["occurrence_key"])[37..]))?;
            let eligible=occurs(&next,anchor)?;
            // Finished records retain even their original occurrence key. The
            // materializer resolves historical keys via the same template.
            if t["status"]=="done"{continue;}
            let mut patch=json!({"occurrence_key":format!("{}:{anchor}",s(&new_id))});
            if !eligible && t["status"]!="cancelled"{
                let started=t["status"]!="todo"||self.task_activity(&t["id"])?;
                if started{check(p["keep_started"]==true,"SERIES_CONFLICT")?;}
                else{
                    patch["status"]=json!("cancelled");
                    patch["reason"]=json!("SeriesSuspended");
                    self.revise_slots(&t["id"],&V::Null,&V::Null)?;
                }
            }else if eligible && t["status"]=="cancelled" && t["reason"]=="SeriesSuspended"{
                let suspended=self.one("SELECT diff_json FROM audit_log WHERE entity_id=? AND action='SeriesSuspended' ORDER BY rowid DESC LIMIT 1",std::slice::from_ref(&t["id"]))?;
                patch["status"]=json!("todo");
                patch["reason"]=parse(&suspended["diff_json"]).unwrap_or_default()["before"]["reason"].clone();
            }
            if new_id!=*id||patch["status"].is_string(){
                let event=if patch["reason"]=="SeriesSuspended"{"SeriesSuspended"}else{"SeriesTaskRebased"};
                self.put("tasks",&t["id"],patch,event)?;
            }
        }
        if next["event_id"].is_string() && next["paused"] != 1 && p["override"] != true {
            // Check the visible quarter plus every accepted future work date.
            let first = date(&next["start_date"])?;
            let mut ranges = vec![(first - Duration::days(1), first + Duration::days(92))];
            for row in self.query("SELECT DISTINCT local_date FROM daily_plans WHERE local_date>? ORDER BY local_date",&[json!(ranges[0].1)])?{
                let d=date(&row["local_date"])?;ranges.push((d,d));
            }
            for (from, to) in ranges {
                check(
                    !self.calendar(from, to)?.iter().any(|e| {
                        e["rule_id"] == new_id
                            && (e["overlap"] == true || e["conflicting_work"].is_array())
                    }),
                    "CONFLICT",
                )?;
            }
        }
        Ok(new_id)
    }
    fn task_activity(&self, id: &V) -> R<bool> {
        Ok(self.one("SELECT id FROM study_sessions WHERE task_id=?1 UNION ALL SELECT id FROM focus_sessions WHERE task_id=?1 LIMIT 1",std::slice::from_ref(id))?.is_object())
    }
    pub(super) fn apply_exception(&self, x: &V, override_conflict: bool) -> R<()> {
        let rule = self.get("recurrence_rules", &x["rule_id"])?;
        let day = date(&x["occurrence_date"])?;
        let skipped = x["exception_type"] == "skip";
        let moved = if skipped {
            day
        } else {
            date(&x["replacement_date"])?
        };
        if rule["habit_id"].is_string() {
            let prior=self.one("SELECT * FROM habit_logs WHERE habit_id=? AND local_date=? AND deleted_at_ms IS NULL",&[rule["habit_id"].clone(),json!(day)])?;
            check(prior.is_null() || prior["status"] == "skipped", "COMPLETED")?;
            if skipped {
                self.put("habit_logs",&prior["id"],json!({"habit_id":rule["habit_id"],"local_date":day,"status":"skipped","value":null}),"HabitSkipped")?;
            } else if prior.is_object() {
                self.put(
                    "habit_logs",
                    &prior["id"],
                    json!({"deleted_at_ms":self.now}),
                    "HabitMoved",
                )?;
            }
        }
        if rule["task_id"].is_string() {
            let key = format!("{}:{day}", s(&rule["id"]));
            let t = self.one(
                "SELECT * FROM tasks WHERE occurrence_key=? AND deleted_at_ms IS NULL",
                &[json!(key)],
            )?;
            if t.is_object() {
                check(
                    (t["status"] == "todo" || t["reason"] == "SeriesSkipped")
                        && !self.task_activity(&t["id"])?,
                    "COMPLETED",
                )?;
                let tz = if rule["timezone"].is_null() {
                    self.tz
                } else {
                    zone(&rule["timezone"])?
                };
                let due = if t["due_time"].is_null() {
                    None
                } else {
                    Some(stamp(tz, moved, time(&t["due_time"])?)?)
                };
                let patch = if skipped {
                    json!({"status":"cancelled","reason":"SeriesSkipped"})
                } else {
                    json!({"status":"todo","reason":null,"due_date":moved,"due_at_ms":due})
                };
                self.put("tasks", &t["id"], patch, "OccurrenceAdjusted")?;
                self.revise_slots(&t["id"], &V::Null, &V::Null)?;
            }
        }
        if rule["event_id"].is_string() && !skipped {
            let e = event_segment(&self.get("calendar_events", &rule["event_id"])?, &rule);
            let (a, b) = event_bounds(&e, Some(day), Some(x))?;
            if !override_conflict && self.calendar_conflict(&e, a, b, Some((&rule["id"], day)))? {
                return Err(err("CONFLICT"));
            }
        }
        Ok(())
    }
    pub(super) fn calendar_conflict(
        &self,
        e: &V,
        a: i64,
        b: i64,
        anchor: Option<(&V, Date)>,
    ) -> R<bool> {
        let local = |t| {
            self.tz
                .timestamp_millis_opt(t)
                .single()
                .map(|d| d.date_naive())
                .ok_or(err("DATE"))
        };
        if anchor.is_some() && (e["all_day"]!=1 || e["blocks_capacity"]==1) && self.one(
            "SELECT 1 FROM daily_plans d,json_each(d.proposal_json,'$.blocks') b LEFT JOIN tasks t ON t.id=json_extract(b.value,'$.id')
             WHERE d.local_date BETWEEN ?1 AND ?2 AND d.revision_no=(SELECT max(revision_no) FROM daily_plans v WHERE v.local_date=d.local_date)
             AND t.deleted_at_ms IS NULL AND coalesce(t.status,'todo') NOT IN ('done','cancelled')
             AND json_extract(b.value,'$.start')*60000<?3 AND json_extract(b.value,'$.end')*60000>?4 LIMIT 1",
            &[json!(local(a)?),json!(local(b-1)?),json!(b),json!(a)])?.is_object(){
            return Ok(true);
        }
        let mut start = local(a)?;
        let last = local(b - 1)?;
        check((last - start).num_days() <= 366, "RANGE")?;
        while start <= last {
            let end = last.min(start + Duration::days(90));
            for other in self.calendar(start, end)? {
                let same = match anchor {
                    Some((id, d)) => other["rule_id"] == *id && other["anchor"] == d.to_string(),
                    None => other["id"] == e["id"],
                };
                if !same
                    && n(&other["start_at_ms"]) < b
                    && n(&other["end_at_ms"]) > a
                    && (other["all_day"] != 1 || other["blocks_capacity"] == 1)
                    && (e["all_day"] != 1 || e["blocks_capacity"] == 1)
                {
                    return Ok(true);
                }
            }
            start = end + Duration::days(1);
        }
        Ok(false)
    }
    pub(crate) fn habit_day(&self, day: Date) -> R<V> {
        let mut result = vec![];
        for rule in self.query("SELECT r.*,h.title habit FROM recurrence_rules r JOIN habits h ON h.id=r.habit_id WHERE h.active IS NOT 0 AND h.deleted_at_ms IS NULL AND r.deleted_at_ms IS NULL ORDER BY h.title,(r.start_date<=?1 AND coalesce(r.end_date,?1)>=?1) DESC,r.id",&[json!(day)])?{
 let x=self.one("SELECT * FROM recurrence_exceptions WHERE rule_id=?1 AND (occurrence_date=?2 OR replacement_date=?2) AND deleted_at_ms IS NULL ORDER BY replacement_date=?2 DESC LIMIT 1",&[rule["id"].clone(),json!(day)])?;
 let log=self.one("SELECT * FROM habit_logs WHERE habit_id=? AND local_date=? AND deleted_at_ms IS NULL",&[rule["habit_id"].clone(),json!(day)])?;
 if log.is_object() || (occurs(&rule,day)? && (x.is_null()||x["exception_type"]=="skip")) || (x["replacement_date"]==day.to_string() && occurs(&rule,date(&x["occurrence_date"])?)?){
 if result.iter().any(|v:&V|v["rule"]["habit_id"]==rule["habit_id"]){continue;}
 result.push(json!({"rule":rule,"log":log,"skipped":x["exception_type"]=="skip"}));
 }
 }
        Ok(json!(result))
    }
}
