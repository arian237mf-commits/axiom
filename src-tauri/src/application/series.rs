use super::execution::event_bounds;
use super::*;
use engines::schedule::{occurs, stamp};

fn writable(table: &str, mut row: V) -> V {
    row.as_object_mut().unwrap().retain(|key, _| {
        !CATALOG[table]["fields"][key].is_null() && !HIDDEN.contains(&key.as_str())
    });
    row
}
impl Service<'_> {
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
                entries.push(json!({"key":format!("${id}"),"table":table,"data":data}));
            }
        }
        Ok(json!({"kind":"axiom.calendar","version":1,"entries":entries}))
    }
    pub(crate) fn series_change(&self, p: &V) -> R<V> {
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
        if matches!(action, "skip" | "move") {
            let old=self.one("SELECT id FROM recurrence_exceptions WHERE rule_id=? AND occurrence_date=? AND deleted_at_ms IS NULL",&[id.clone(),json!(day)])?;
            return self.save(&json!({"table":"recurrence_exceptions","id":old["id"],"override":p["override"],"data":{"rule_id":id,"occurrence_date":day,"exception_type":action,"replacement_date":p["replacement_date"],"start":p["start"],"end":p["end"]}}));
        }
        check(
            matches!(action, "pause" | "resume" | "future" | "cancel"),
            "ACTION",
        )?;
        let mut next = writable("recurrence_rules", rule.clone());
        next["start_date"] = json!(day);
        if action == "future" {
            next["frequency"] = p["frequency"].clone();
            next["days"] = p["days"].clone();
        } else {
            next["paused"] = json!(i64::from(action != "resume"));
        }
        if action == "resume" && matches!(s(&rule["frequency"]), "weekly" | "monthly") {
            rule["paused"] = json!(0);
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
        let mut evt = "SeriesChanged";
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
        for x in self.query("SELECT * FROM recurrence_exceptions WHERE rule_id=? AND occurrence_date>=? AND deleted_at_ms IS NULL",&[id.clone(),json!(day)])?{
 let patch=if occurs(&active,date(&x["occurrence_date"])?)?{json!({"rule_id":new_id})}else{json!({"deleted_at_ms":self.now})};
 self.put("recurrence_exceptions",&x["id"],patch,"SeriesExceptionRebased")?;
 }
        for t in self.query("SELECT * FROM tasks WHERE substr(occurrence_key,1,37)=? AND substr(occurrence_key,38)>=? AND deleted_at_ms IS NULL",&[json!(format!("{}:",s(id))),json!(day)])?{
 let anchor=date(&json!(&s(&t["occurrence_key"])[37..]))?;
 let mut patch=json!({"occurrence_key":format!("{}:{anchor}",s(&new_id))});
 if t["status"]!="done"{
 if !occurs(&next,anchor)? && t["status"]!="cancelled"{
 check(t["status"]=="todo","IN_PROGRESS")?;
 patch["status"]=json!("cancelled");patch["reason"]=json!("SeriesSuspended");
 }else if occurs(&next,anchor)? && t["reason"]=="SeriesSuspended"{
 patch["status"]=json!("todo");patch["reason"]=V::Null;
 }
 }
 if t["status"]=="done" {check(!occurs(&next,anchor)?,"COMPLETED")?;continue;}
 self.put("tasks",&t["id"],patch,"SeriesTaskRebased")?;
 }
        Ok(new_id)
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
                    t["status"] == "todo" || t["reason"] == "SeriesSkipped",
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
            }
        }
        if rule["event_id"].is_string() && !skipped {
            let e = self.get("calendar_events", &rule["event_id"])?;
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
        for rule in self.query("SELECT r.*,h.title habit FROM recurrence_rules r JOIN habits h ON h.id=r.habit_id WHERE h.active IS NOT 0 AND h.deleted_at_ms IS NULL AND r.deleted_at_ms IS NULL ORDER BY h.title,r.id",&[])?{
 let x=self.one("SELECT * FROM recurrence_exceptions WHERE rule_id=?1 AND (occurrence_date=?2 OR replacement_date=?2) AND deleted_at_ms IS NULL ORDER BY replacement_date=?2 DESC LIMIT 1",&[rule["id"].clone(),json!(day)])?;
 let log=self.one("SELECT * FROM habit_logs WHERE habit_id=? AND local_date=? AND deleted_at_ms IS NULL",&[rule["habit_id"].clone(),json!(day)])?;
 if (occurs(&rule,day)? && (x.is_null()||x["exception_type"]=="skip"))||x["replacement_date"]==day.to_string(){
 result.push(json!({"rule":rule,"log":log,"skipped":x["exception_type"]=="skip"}));
 }
 }
        Ok(json!(result))
    }
}
