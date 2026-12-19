use super::*;
use std::collections::BTreeMap;
pub(super) fn ratio(numerator: i64, denominator: i64) -> V {
    if denominator <= 0 {
        V::Null
    } else {
        json!(numerator as f64 / denominator as f64)
    }
}
impl Service<'_> {
    pub(super) fn scope_report(&self, args: &[V], summary: bool) -> R<()> {
        self.db.execute_batch("CREATE TEMP TABLE IF NOT EXISTS report_filter(first TEXT,last TEXT,area TEXT,goal TEXT,version TEXT); DELETE FROM report_filter;")?;
        let version = if args[2].is_string() || args[3].is_string() {
            self.version_on(date(&args[1])?)?
        } else {
            V::Null
        };
        self.db.execute(
            "INSERT INTO report_filter VALUES(?,?,?,?,?)",
            params![
                s(&args[0]),
                s(&args[1]),
                args[2].as_str(),
                args[3].as_str(),
                version["id"].as_str()
            ],
        )?;
        let details = !summary || args[2].is_string() || args[3].is_string();
        // Home summaries use confirmed time and schedule facts only.
        self.db.execute_batch(include_str!("report_tables.sql"))?;
        if details {
            self.db.execute_batch(include_str!("report_scope.sql"))?;
        }
        self.db.execute_batch(include_str!("report_facts.sql"))?;
        if details {
            self.db.execute_batch(include_str!("report_links.sql"))?;
        }
        self.db.execute_batch(include_str!("report_slots.sql"))?;
        Ok(())
    }
    pub(super) fn slot_attribution(&self, item: &V) -> R<V> {
        let mut r=self.one("SELECT coalesce(t.area_id,p.area_id,g.area_id) area,coalesce(t.goal_id,p.goal_id) goal,t.project_id project FROM tasks t LEFT JOIN projects p ON p.id=t.project_id LEFT JOIN goals g ON g.id=t.goal_id WHERE t.id=?",std::slice::from_ref(&item["task_id"]))?;
        if r.is_null() {
            r=self.one("SELECT n.area_id area,n.id node FROM review_items i JOIN knowledge_nodes n ON n.id=i.node_id WHERE i.id=?",std::slice::from_ref(&item["review_item_id"]))?;
        }
        let extra=self.query("SELECT DISTINCT g.goal_id FROM goal_knowledge_links g WHERE g.deleted_at_ms IS NULL AND (g.knowledge_node_id=?1 OR g.knowledge_node_id IN (SELECT node_id FROM task_knowledge_links WHERE task_id=?2 AND deleted_at_ms IS NULL)) ORDER BY g.goal_id",&[r["node"].clone(),item["task_id"].clone()])?;
        r["goals"] = json!(extra.iter().map(|v| &v["goal_id"]).collect::<Vec<_>>());
        Ok(r)
    }
    pub(super) fn chronology(&self, start: Date, end: Date) -> R<BTreeMap<Date, V>> {
        let mut history = vec![];
        for row in self.query("SELECT id,version_no,published_at_ms,effective_date,publication_timezone,snapshot_json FROM plan_versions ORDER BY version_no",&[])?{
        history.push((self.effective_day(&row)?,row["id"].clone(),parse(&row["snapshot_json"])?,row["publication_timezone"].clone()));
    }
        let mut out = BTreeMap::new();
        for i in 0..=(end - start).num_days() {
            let day = start + Duration::days(i);
            let reference = history.first().map(|v| &v.1);
            let Some((effective, id, doc, zone)) = history.iter().rev().find(|v| v.0 <= day) else {
                out.insert(
                    day,
                    json!({"state":"unpublished","reference_only":reference}),
                );
                continue;
            };
            let iso = json!(day);
            let season = list(&doc["seasons"])
                .iter()
                .find(|r| s(&r["start_date"]) <= s(&iso) && s(&r["end_date"]) >= s(&iso));
            let current = season.unwrap_or(&V::Null);
            let shares = |doc: &V| {
                list(&doc["areas"])
                    .iter()
                    .map(|a| (s(&a["key"]).to_owned(), a["allocation_bp"].clone()))
                    .collect::<BTreeMap<_, _>>()
            };
            let budget = |doc: &V| doc["plan"]["weekly_minutes"].as_i64();
            let applicable =
                s(&iso) >= s(&doc["plan"]["start_date"]) && s(&iso) <= s(&doc["plan"]["end_date"]);
            out.insert(day,json!({"state":if applicable{"published"}else{"outside_plan"},"original":reference,"approved":id,"effective":effective,"zone":zone,
        "original_shares_bp":history.first().map(|x|shares(&x.2)),"approved_shares_bp":shares(doc),
        "original_weekly_minutes":history.first().and_then(|x|budget(&x.2)),
        "weekly_minutes":if applicable{current["weekly_minutes"].as_i64().or_else(||budget(doc))}else{None},
        "season":current["kind"],"season_title":current["title"],"daily_cap_minutes":current["daily_cap_minutes"]}));
        }
        Ok(out)
    }
    pub(super) fn report_detail(&self, r: &mut V, range: &[V]) -> R<()> {
        let end = date(&range[1])?;
        let version = &r["version"];
        let mut scores = if version.is_string() {
            self.version_scores(version, end)?
        } else {
            vec![]
        };
        if r["filtered"] == true {
            let selected=self.query("SELECT id FROM selected_goals g CROSS JOIN report_filter f WHERE f.area IS NULL OR f.area=g.area_id",&[])?;
            let ids: HashSet<_> = selected.iter().map(|x| s(&x["id"])).collect();
            scores.retain(|v| ids.contains(s(&v["goal"]["id"])));
        }
        let mut stages = vec![];
        for score in &scores {
            for stage in list(&score["milestones"]) {
                let mut row = stage.clone();
                row["goal"] = score["goal"]["title"].clone();
                stages.push(row);
            }
        }
        stages.sort_by(|a, b| {
            s(&a["due_date"])
                .cmp(s(&b["due_date"]))
                .then_with(|| s(&a["id"]).cmp(s(&b["id"])))
        });
        r["milestones"] = json!(stages);
        r["goal_progress"] = json!(scores);
        let chapters=self.query("WITH learned AS (
 SELECT s.node_id,min(s.local_date) first_study,max(s.local_date) last_study,count(*) sessions,
 sum(s.local_date>=?1) in_range,sum(trim(coalesce(s.outcome,''))!='') outputs
 FROM study_sessions s JOIN selected_sessions x ON x.id=s.id WHERE s.node_id IS NOT NULL GROUP BY s.node_id),
 mastery AS (SELECT m.node_id,m.id,m.assessment_id,m.claimed_level,m.effective_date,row_number() OVER(PARTITION BY m.node_id ORDER BY m.effective_date DESC,m.created_at_ms DESC,m.rowid DESC) position
 FROM mastery_evidence m JOIN assessments a ON a.id=m.assessment_id AND a.node_id=m.node_id WHERE m.verified=1 AND m.deleted_at_ms IS NULL AND m.effective_date<=?2 AND a.id IN selected_exams)
 SELECT n.id,n.title,n.chapter,n.course_scope_key course,l.first_study,l.last_study,coalesce(l.sessions,0) sessions,coalesce(l.in_range,0) period_sessions,
 CASE WHEN l.outputs>0 OR m.id IS NOT NULL OR (trim(coalesce(n.studied_output,''))!='' AND ?2>=?3) THEN 1 ELSE 0 END covered,
 m.claimed_level level,m.id evidence_id,m.assessment_id,m.effective_date FROM knowledge_nodes n JOIN selected_nodes x ON x.id=n.id
 LEFT JOIN learned l ON l.node_id=n.id LEFT JOIN mastery m ON m.node_id=n.id AND m.position=1
 ORDER BY n.course_scope_key,n.sort_order IS NULL,n.sort_order,n.chapter,n.title,n.id",&[range[0].clone(),range[1].clone(),json!(self.today)])?;
        let covered = chapters.iter().map(|v| n(&v["covered"])).sum::<i64>();
        r["curriculum"] = json!({"covered":covered,"topics":chapters.len(),"ratio":ratio(covered,chapters.len() as i64),"assessed":chapters.iter().filter(|x|x["level"].is_number()).count()});
        r["chapters"] = json!(chapters);
        r["activity"]=json!(self.query("SELECT s.id,s.local_date,s.duration_seconds,x.area,s.goal_id,s.node_id,s.task_id,s.project_id,s.skill_id,s.focus_session_id,trim(coalesce(s.outcome,''))!='' output FROM study_sessions s JOIN selected_sessions x ON x.id=s.id WHERE s.local_date BETWEEN ? AND ? ORDER BY s.local_date,s.id",range)?);
        r["work"]=json!(self.query("SELECT t.id,t.title,t.due_date,t.status,t.goal_id,t.project_id,t.completed_at_ms,
      CASE WHEN t.status IN ('done','cancelled') THEN 0 ELSE t.estimated_minutes END remaining_minutes,
      EXISTS(SELECT 1 FROM daily_plan_items i JOIN selected_items x ON x.id=i.id JOIN daily_plans p ON p.id=i.daily_plan_id WHERE i.task_id=t.id AND p.revision_no=(SELECT max(revision_no) FROM daily_plans WHERE local_date=p.local_date)) committed
      FROM tasks t WHERE t.deleted_at_ms IS NULL AND ((t.id IN selected_tasks AND t.due_date BETWEEN ?1 AND ?2) OR committed) ORDER BY t.due_date,t.id",range)?);
        let tasks = list(&r["work"]);
        let due: Vec<_> = tasks
            .iter()
            .filter(|t| {
                t["committed"] == 1
                    && t["due_date"].is_string()
                    && s(&t["due_date"]) <= s(&range[1])
                    && s(&t["due_date"]) <= self.today.to_string().as_str()
            })
            .collect();
        let done = due.iter().filter(|x| x["status"] == "done").count() as i64;
        r["completion"] = json!({"due":due.len(),"done":done,"cancelled":due.iter().filter(|x|x["status"]=="cancelled").count(),"ratio":ratio(done,due.len() as i64),
        "remaining_minutes":tasks.iter().map(|t|n(&t["remaining_minutes"])).sum::<i64>(),"unknown_estimates":tasks.iter().filter(|t|t["remaining_minutes"].is_null()).count()});
        r["review_activity"]=json!(self.query("SELECT id,session_id,review_item_id,local_date,due_before,due_after,outcome,stage_before,stage_after,skill_id,policy_json FROM review_logs WHERE (review_item_id IN selected_reviews OR session_id IN (SELECT id FROM selected_sessions)) AND local_date BETWEEN ? AND ? ORDER BY local_date,id",range)?);
        r["review_count"] = json!(list(&r["review_activity"]).len());
        r["learning_outputs"]=json!(self.query("SELECT s.local_date day,'study' kind,s.id,s.node_id FROM study_sessions s JOIN selected_sessions x ON s.id=x.id WHERE s.local_date BETWEEN ?1 AND ?2 AND trim(coalesce(s.outcome,''))!=''
      UNION ALL SELECT s.local_date,'exercise',p.id,p.node_id FROM problem_records p JOIN study_sessions s ON s.id=p.session_id JOIN selected_sessions x ON x.id=s.id WHERE p.deleted_at_ms IS NULL AND p.independent=1 AND p.status='solved' AND s.local_date BETWEEN ?1 AND ?2
      UNION ALL SELECT l.local_date,l.kind,l.id,NULL FROM language_records l CROSS JOIN report_filter f WHERE l.deleted_at_ms IS NULL AND l.local_date BETWEEN ?1 AND ?2 AND ((f.goal IS NULL AND f.area IS NULL) OR l.session_id IN (SELECT id FROM selected_sessions) OR l.resource_id IN selected_resources)
      ORDER BY day,kind,id",range)?);
        Ok(())
    }
}
