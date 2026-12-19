use super::*;
use engines::schedule::stamp;
pub fn quiet(now: u32, from: u32, to: u32) -> bool {
    if from > to {
        now >= from || now < to
    } else {
        now >= from && now < to
    }
}
impl Service<'_> {
    pub(crate) fn reminder(&self, kind: &str, target: &str, due: i64) -> R<()> {
        if self.settings["notifications"] == 0
            || self.settings["disabled"]
                .as_str()
                .unwrap_or("")
                .split(',')
                .any(|k| k.trim() == kind)
        {
            return Ok(());
        }
        let key = if kind == "task" && target != "tasks" {
            json!(format!("{kind}/{target}/{due}"))
        } else {
            json!(format!("{kind}/{target}/{}", self.today))
        };
        if !self
            .one(
                "SELECT id FROM reminders WHERE dedupe_key=?",
                std::slice::from_ref(&key),
            )?
            .is_null()
        {
            return Ok(());
        }
        self.put("reminders",&V::Null,json!({"kind":kind,"target_ref":target,"due_at_ms":due,"dedupe_key":key,"timezone":self.tz.to_string(),"status":"pending","attempt_count":0}),"ReminderChanged")?;
        Ok(())
    }
    pub(crate) fn reconcile(&self) -> R<V> {
        if self.settings["notifications"] == 0 {
            return Ok(json!({}));
        }
        let start = stamp(self.tz, self.today, Time::MIN)?;
        let clock = |key: &str, default: u32| {
            time(&self.settings[key])
                .map(|t| t.num_seconds_from_midnight())
                .unwrap_or(default)
        };
        let now = self
            .tz
            .timestamp_millis_opt(self.now)
            .unwrap()
            .num_seconds_from_midnight();
        let silent = quiet(now, clock("quiet_start", 79200), clock("quiet_end", 28800));
        let mut wake = 60;
        let morning = clock("morning", 32400);
        if now < morning {
            wake = wake.min((morning - now) as i64);
        }
        if now >= morning {
            // Active records are the evidence for these prompts. Never infer
            // inactivity from the computer's idle time.
            if self
                .one("SELECT id FROM daily_plans LIMIT 1", &[])?
                .is_object()
            {
                let summary = self.report(&json!({"summary_only":true}))?;
                if summary["recover"] == true {
                    self.reminder("recovery", "recovery", self.now)?;
                }
                if summary["comparison"]["recommend"] == true {
                    self.reminder("anomaly", "analytics", self.now)?;
                }
            }
            self.reminder("morning", "dashboard", self.now)?;
            if self.review_allowance(self.today)? > 0 && !self.queue()?.is_empty() {
                self.reminder("review", "review_items", self.now)?;
            }
            if !self.pending_reviews()?.is_empty() {
                self.reminder("checkin", "periodic_reviews", self.now)?;
            }
            if self.one("SELECT id FROM tasks WHERE deleted_at_ms IS NULL AND status NOT IN ('done','cancelled') AND due_date=?1 AND due_at_ms IS NULL AND coalesce(snoozed_until,'')<=?1 AND NOT EXISTS(SELECT 1 FROM recurrence_rules r WHERE r.task_id=tasks.id AND r.deleted_at_ms IS NULL) LIMIT 1",&[json!(self.today)])?.is_object(){
                self.reminder("task","tasks",self.now)?;
            }
        }
        let mut next = self.now + 60000;
        for e in self.calendar(self.today, self.today + Duration::days(1))? {
            let due = n(&e["start_at_ms"]);
            if due > self.now {
                next = next.min(due);
            } else if due >= self.now - 3600000
                || (e["all_day"] == 1 && now >= morning && n(&e["end_at_ms"]) > self.now)
            {
                self.reminder(
                    if e["kind"] == "exam" {
                        "exam"
                    } else {
                        "calendar"
                    },
                    s(&e["occurrence_key"]),
                    due.max(start),
                )?;
            }
        }
        for t in self.query("SELECT id,due_at_ms FROM tasks WHERE deleted_at_ms IS NULL AND status NOT IN ('done','cancelled') AND due_at_ms BETWEEN ? AND ? AND coalesce(snoozed_until,'')<=? AND NOT EXISTS(SELECT 1 FROM recurrence_rules r WHERE r.deleted_at_ms IS NULL AND r.task_id=tasks.id) ORDER BY due_at_ms,id",&[json!(self.now-3600000),json!(next),json!(self.today)])?{
            let due=n(&t["due_at_ms"]);
            if due>self.now{next=next.min(due);}else{self.reminder("task",s(&t["id"]),due)?;}
        }
        if let Some(at)=self.one("SELECT min(snooze_until_ms) at_ms FROM reminders WHERE status='snoozed' AND snooze_until_ms>?",&[json!(self.now)])?["at_ms"].as_i64(){
            next=next.min(at);
        }
        wake = wake.min((next - self.now + 999) / 1000).max(1);
        let sent=n(&self.one("SELECT count(distinct dispatched_at_ms) c FROM reminders WHERE dispatched_at_ms>=? AND kind!='timer' AND status!='expired'",&[json!(start)])?["c"]);
        let mut digest = vec![];
        for row in self.query("SELECT * FROM reminders WHERE status IN ('pending','snoozed') AND coalesce(snooze_until_ms,due_at_ms)<=? ORDER BY kind='timer' DESC,coalesce(snooze_until_ms,due_at_ms),id LIMIT 200",&[json!(self.now)])?{
 if row["kind"]=="checkin" && self.pending_reviews()?.is_empty(){self.put("reminders",&row["id"],json!({"status":"cancelled"}),"CheckinResolved")?;continue;}
 if row["kind"]=="task" && row["target_ref"]!="tasks" && self.one("SELECT id FROM tasks WHERE id=? AND due_at_ms=? AND deleted_at_ms IS NULL AND status NOT IN ('done','cancelled') AND coalesce(snoozed_until,'')<=?", &[row["target_ref"].clone(),row["due_at_ms"].clone(),json!(self.today)])?.is_null(){
 self.put("reminders",&row["id"],json!({"status":"cancelled"}),"TaskReminderCancelled")?;
 continue;
 }
 let disabled=s(&self.settings["disabled"]).split(',').any(|k|k.trim()==s(&row["kind"]));
 if disabled {self.put("reminders",&row["id"],json!({"status":"cancelled"}),"CategoryDisabled")?;continue}
 let stale=row["snooze_until_ms"].as_i64().unwrap_or(n(&row["due_at_ms"]))<self.now-86400000;
 if !stale&&row["kind"]!="timer"&&(silent||sent>=self.settings["daily_limit"].as_i64().unwrap_or(5)){continue}
 if !stale{digest.push(row["kind"].clone())}
 let change=if stale {json!({"status":"expired"})}else{json!({"status":"attempted","dispatched_at_ms":self.now,"attempt_count":n(&row["attempt_count"])+1})};
 self.put("reminders",&row["id"],change,"ReminderChanged")?;}
        Ok(json!({"digest":digest,"wake":wake}))
    }
    pub(crate) fn snooze(&self, p: &V) -> R<V> {
        let minutes = n(&p["minutes"]);
        check((0..=1440).contains(&minutes), "TIME")?;
        self.get("reminders", &p["id"])?;
        self.put("reminders",&p["id"],json!({"status":if minutes==0{"cancelled"}else{"snoozed"},"snooze_until_ms":self.now+minutes*60000}),"ReminderChanged")
    }
}
