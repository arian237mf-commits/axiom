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
        let key = json!(format!("{kind}/{target}/{}", self.today));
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
        if now >= clock("morning", 32400) {
            self.reminder("morning", "dashboard", self.now)?;
            if self.review_allowance(self.today)? > 0 && !self.queue()?.is_empty() {
                self.reminder("review", "review_items", self.now)?;
            }
            for (table, kind, clause) in [
                (
                    "tasks",
                    "task",
                    "status NOT IN ('done','cancelled') AND due_date=? AND due_at_ms IS NULL",
                ),
                ("periodic_reviews", "checkin", "next_date=?"),
            ] {
                if self.one(&format!("SELECT id FROM {table} WHERE deleted_at_ms IS NULL AND {clause} LIMIT 1"),&[json!(self.today)])?.is_object(){self.reminder(kind,table,self.now)?;}
            }
        }
        for (table, kind, field) in [
            ("calendar_events", "calendar", "start_at_ms"),
            ("tasks", "task", "due_at_ms"),
        ] {
            for r in self.query(&format!("SELECT id,{field} AS due FROM {table} WHERE deleted_at_ms IS NULL AND {field} BETWEEN ? AND ? LIMIT 50"),&[json!(self.now-3600000),json!(self.now)])?{self.reminder(kind,s(&r["id"]),n(&r["due"]))?;}
        }
        let sent=n(&self.one("SELECT count(distinct dispatched_at_ms) c FROM reminders WHERE dispatched_at_ms>=? AND kind!='timer'",&[json!(start)])?["c"]);
        let mut digest = vec![];
        for row in self.query("SELECT * FROM reminders WHERE status IN ('pending','snoozed') AND coalesce(snooze_until_ms,due_at_ms)<=? ORDER BY due_at_ms LIMIT 200",&[json!(self.now)])?{
 let stale=n(&row["due_at_ms"])<self.now-86400000&&row["status"]!="snoozed";
 if !stale&&row["kind"]!="timer"&&(silent||sent>=self.settings["daily_limit"].as_i64().unwrap_or(5)){continue}
 if !stale{digest.push(row["kind"].clone())}
 self.put("reminders",&row["id"],json!({"status":if stale{"expired"}else{"attempted"},"dispatched_at_ms":self.now,"attempt_count":n(&row["attempt_count"])+1}),"ReminderChanged")?;}
        Ok(json!({"digest":digest}))
    }
    pub(crate) fn snooze(&self, p: &V) -> R<V> {
        let minutes = n(&p["minutes"]);
        check((0..=1440).contains(&minutes), "TIME")?;
        self.get("reminders", &p["id"])?;
        self.put("reminders",&p["id"],json!({"status":if minutes==0{"cancelled"}else{"snoozed"},"snooze_until_ms":self.now+minutes*60000}),"ReminderChanged")
    }
}
