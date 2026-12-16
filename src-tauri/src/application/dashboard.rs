use super::*;
use unicode_normalization::UnicodeNormalization;
pub fn normalize(q: &str) -> String {
    q.nfc()
        .filter(|c| !matches!(*c, '\u{064b}'..='\u{065f}' | '\u{0670}' | '\u{0640}'))
        .map(|c| match c {
            'ي' | 'ى' => 'ی',
            'ك' => 'ک',
            '۰'..='۹' => char::from_u32(c as u32 - '۰' as u32 + 48).unwrap(),
            '٠'..='٩' => char::from_u32(c as u32 - '٠' as u32 + 48).unwrap(),
            '\u{200c}' => ' ',
            _ => c,
        })
        .collect::<String>()
        .to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
impl Service<'_> {
    pub(crate) fn search(&self, p: &V) -> R<V> {
        let q = normalize(s(&p["q"]));
        check(!q.is_empty() && q.len() < 512, "QUERY")?;
        let mut hits = vec![];
        for (t, route, field, body) in [
            ("tasks", "today", "title", "description"),
            ("goals", "goals", "title", "why"),
            ("ideas", "ideas", "title", "body_md"),
            ("notes", "study", "title", "body_md"),
            ("knowledge_nodes", "knowledge", "title", "description_md"),
            ("journal_entries", "journal", "title", "body_md"),
            ("resources", "resources", "title", "author"),
            ("projects", "projects", "title", "problem"),
            ("flashcards", "languages", "front", "back"),
            ("calendar_events", "calendar", "title", "kind"),
            ("experiments", "projects", "title", "hypothesis"),
            ("visions", "roadmap", "title", "why"),
            ("problem_records", "study", "title", "attempt_md"),
        ] {
            if t == "journal_entries" && self.settings["journal_search"] != 1 {
                continue;
            }
            let mut sql = format!(
                "SELECT id,{field} title,'{route}' route,'{t}' AS entity FROM {t} WHERE deleted_at_ms IS NULL AND instr(normalize({field}||' '||coalesce({body},'')),?)>0"
            );
            let mut args = vec![json!(q)];
            for (key, col) in [
                ("area", "area_id"),
                ("status", "status"),
                ("date", "due_date"),
            ] {
                if !p[key].is_null() && !s(&p[key]).is_empty() {
                    if CATALOG[t]["fields"][col].is_null() {
                        sql.push_str(" AND 0");
                    } else {
                        sql.push_str(&format!(" AND {col}=?"));
                        args.push(p[key].clone());
                    }
                }
            }
            sql.push_str(" ORDER BY updated_at_ms DESC,id LIMIT 20");
            hits.extend(self.query(&sql, &args)?);
        }
        hits.truncate(80);
        Ok(json!(hits))
    }
    pub(crate) fn dashboard(&self, p: &V) -> R<V> {
        let series = self.series()?;
        let active = &series["active_version_id"];
        let doc = if active.is_null() {
            V::Null
        } else {
            parse(&self.get("plan_versions", active)?["snapshot_json"])?
        };
        let phase = list(&doc["seasons"]).iter().find(|r| {
            date(&r["start_date"]).is_ok_and(|d| d <= self.today)
                && date(&r["end_date"]).is_ok_and(|d| d >= self.today)
        });
        let plan = self.one(
            "SELECT * FROM daily_plans WHERE local_date=? ORDER BY revision_no DESC LIMIT 1",
            &[json!(self.today)],
        )?;
        let tasks=self.query("SELECT t.id,t.title,t.next_action,t.estimated_minutes,g.title goal,g.why,t.resource_id FROM daily_plan_items i JOIN tasks t ON t.id=i.task_id LEFT JOIN goals g ON g.id=t.goal_id WHERE i.daily_plan_id=? AND t.deleted_at_ms IS NULL AND t.status IN ('todo','in_progress') AND coalesce(t.snoozed_until,'')<=? ORDER BY i.sort_order LIMIT 3",&[plan["id"].clone(),json!(self.today)])?;
        let deadlines=self.query("SELECT id,title,due_date FROM tasks WHERE deleted_at_ms IS NULL AND status NOT IN ('cancelled','done') AND due_date IS NOT NULL ORDER BY due_date,id LIMIT 5",&[])?;
        let upcoming = self
            .calendar(self.today, self.today + Duration::days(6))?
            .into_iter()
            .filter(|x| n(&x["end_at_ms"]) > self.now)
            .take(4)
            .collect::<Vec<_>>();
        let due = scalar(
            self.db,
            &format!(
                "SELECT count(*) FROM review_items WHERE deleted_at_ms IS NULL AND active IS NOT 0 AND due_date<='{}'",
                self.today
            ),
        )?;
        let from = self.today - Duration::days(if p["period"] == "month" { 29 } else { 6 });
        let report = self.report(&json!({"from":from}))?;
        let domains=self.query("SELECT a.id,a.title,a.color, (SELECT count(*) FROM knowledge_nodes k WHERE k.area_id=a.id AND k.deleted_at_ms IS NULL) topics,
 (SELECT count(*) FROM knowledge_nodes k WHERE k.area_id=a.id AND k.deleted_at_ms IS NULL AND (trim(coalesce(k.studied_output,''))!='' OR EXISTS(SELECT 1 FROM study_sessions ss WHERE ss.node_id=k.id AND ss.deleted_at_ms IS NULL AND trim(coalesce(ss.outcome,''))!=''))) studied,
 (SELECT count(DISTINCT k.id) FROM knowledge_nodes k JOIN mastery_evidence e ON k.id=e.node_id JOIN assessments aa ON e.assessment_id=aa.id WHERE k.area_id=a.id AND e.verified=1 AND k.deleted_at_ms IS NULL AND aa.deleted_at_ms IS NULL AND e.deleted_at_ms IS NULL) verified
 FROM life_areas a WHERE a.deleted_at_ms IS NULL AND a.active IS NOT 0 ORDER BY a.sort_order,a.title LIMIT 20",&[])?;
        let next=self.one("SELECT g.id,g.title,g.why,m.title milestone,m.due_date FROM goals g LEFT JOIN milestones m ON m.goal_id=g.id AND m.deleted_at_ms IS NULL WHERE g.deleted_at_ms IS NULL ORDER BY m.due_date IS NULL,m.due_date,g.sort_order LIMIT 1",&[])?;
        Ok(
            json!({"mission":doc["plan"],"draft":!series.is_null()&&active.is_null(),"phase":phase,"next":next,"plan":plan,"tasks":tasks,"deadlines":deadlines,"events":upcoming,"due":due,"report":report,"areas":domains}),
        )
    }
}
