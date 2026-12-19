use super::*;
const PERIODS: [&str; 5] = ["daily", "weekly", "monthly", "quarterly", "annual"];
impl Service<'_> {
    pub(crate) fn review_summary(&self, p: &V) -> R<V> {
        let mut r =
            self.report(&json!({"from":p["from"],"to":p["to"],"area":p["area"],"goal":p["goal"]}))?;
        let end = date(&r["to"])?;
        let start = date(&r["from"])?;
        let horizon = end + Duration::days(7);
        r["review_policies"]=json!(self.query("SELECT local_date,policy_json,count(*) attempts FROM review_logs WHERE (review_item_id IN selected_reviews OR session_id IN (SELECT id FROM selected_sessions)) AND local_date BETWEEN ? AND ? GROUP BY local_date,policy_json ORDER BY local_date,policy_json",&[r["from"].clone(),r["to"].clone()])?);
        r["unresolved"] = json!(
            list(&r["work"])
                .iter()
                .filter(|v| (v["committed"] == 1 || v["due_date"].is_string())
                    && !matches!(s(&v["status"]), "done" | "cancelled"))
                .collect::<Vec<_>>()
        );
        r["upcoming"]=json!(self.query("SELECT id,title,goal_id,due_date,due_time,fixed FROM tasks WHERE id IN selected_tasks AND deleted_at_ms IS NULL AND status NOT IN ('done','cancelled') AND due_date>? AND due_date<=? ORDER BY due_date,due_time,id",&[json!(end),json!(horizon)])?);
        r["outstanding"]=json!(self.query("SELECT i.id,i.due_date,coalesce(n.title,f.front,x.title,i.front) title FROM review_items i LEFT JOIN knowledge_nodes n ON n.id=i.node_id LEFT JOIN flashcards f ON f.id=i.flashcard_id LEFT JOIN languages l ON l.id=f.language_id LEFT JOIN problem_records x ON x.id=i.problem_id WHERE i.id IN selected_reviews AND i.due_date<=? AND i.active IS NOT 0 AND i.deleted_at_ms IS NULL AND n.deleted_at_ms IS NULL AND x.deleted_at_ms IS NULL AND f.deleted_at_ms IS NULL AND f.active IS NOT 0 AND l.deleted_at_ms IS NULL AND l.active IS NOT 0 ORDER BY i.due_date,i.id",&[json!(end)])?);
        let mut risks = vec![];
        for g in list(&r["goal_progress"]) {
            let goal = &g["goal"];
            let mut reasons = vec![];
            if date(&goal["due_date"]).is_ok_and(|d| d <= horizon) {
                if g["coverage"].as_f64() != Some(1.) {
                    reasons.push("missing_evidence");
                } else if g["value"].as_f64() != Some(1.) {
                    reasons.push("target_outstanding");
                }
            }
            let open: Vec<_> = list(&r["unresolved"])
                .iter()
                .filter(|v| {
                    v["goal_id"] == goal["id"] && date(&v["due_date"]).is_ok_and(|d| d <= end)
                })
                .map(|v| &v["id"])
                .collect();
            if !open.is_empty() {
                reasons.push("overdue_commitment");
            }
            if !reasons.is_empty() {
                risks.push(json!({"id":goal["id"],"title":goal["title"],"due_date":goal["due_date"],"coverage":g["coverage"],"value":g["value"],"reasons":reasons,"task_ids":open}));
            }
        }
        r["risks"] = json!(risks);
        let mut missing = vec![];
        if r["totals"]["actual_seconds"].is_null() {
            missing.push("no_activity_records");
        }
        if n(&r["consistency"]["unknown"]) > 0 {
            missing.push("unlogged");
        }
        if r["assessments"] == json!([]) {
            missing.push("no_assessment");
        }
        if r["distribution"]["status"] != "measured" {
            missing.push("insufficient_allocation");
        }
        if r["version"].is_null() {
            missing.push("unpublished");
        }
        r["missing"] = json!(missing);
        let prior_start = start - (end - start) - Duration::days(1);
        if prior_start.year() >= 1900 {
            let prev=self.report(&json!({"from":prior_start,"to":start-Duration::days(1),"area":p["area"],"goal":p["goal"],"compare":false,"summary_only":true}))?;
            r["prior"] = json!({"from":prev["from"],"to":prev["to"],"version":prev["version"],"totals":prev["totals"],"outputs":prev["outputs"],"consistency":prev["consistency"]});
        }
        r["source_revision"] = json!(self.rev);
        Ok(r)
    }
    pub(super) fn pending_reviews(&self) -> R<Vec<V>> {
        self.query("SELECT r.id,r.kind,r.range_end,r.next_date,r.next_action FROM periodic_reviews r WHERE r.next_date<=? AND r.status='confirmed'
    AND NOT EXISTS(SELECT 1 FROM periodic_reviews v WHERE v.previous_id=r.id)
    AND NOT EXISTS(SELECT 1 FROM periodic_reviews x WHERE x.kind=r.kind AND x.range_end>=r.next_date AND x.id<>r.id AND x.rowid>r.rowid)
    ORDER BY r.next_date,r.kind,r.id",&[json!(self.today)])
    }
    pub(super) fn review_draft(&self, p: &V) -> R<V> {
        check(
            PERIODS.contains(&s(&p["kind"])) && date(&p["from"])? <= date(&p["to"])?,
            "PERIOD",
        )?;
        let old=self.one("SELECT id FROM review_drafts WHERE kind=? AND range_start=? AND range_end=? AND deleted_at_ms IS NULL",&[p["kind"].clone(),p["from"].clone(),p["to"].clone()])?;
        self.put("review_drafts",&old["id"],json!({"kind":p["kind"],"range_start":p["from"],"range_end":p["to"],"data_json":p.to_string()}),"ReviewDraftSaved")
    }
    pub(crate) fn review_report(&self, p: &V) -> R<V> {
        check(PERIODS.contains(&s(&p["kind"])), "PERIOD")?;
        if let Some(rev) = p["source_revision"].as_i64() {
            check(rev == self.rev, "STALE")?;
        }
        if !p["next_date"].is_null() && !p["to"].is_null() {
            check(date(&p["next_date"])? > date(&p["to"])?, "DATE")?;
        }
        let r = self.review_summary(p)?;
        let args = [p["kind"].clone(), r["from"].clone(), r["to"].clone()];
        let mut scope = args.to_vec();
        scope.extend([p["area"].clone(), p["goal"].clone()]);
        let last=self.one("SELECT * FROM periodic_reviews WHERE kind=? AND range_start=? AND range_end=? AND json_extract(snapshot_json,'$.filters.area') IS ? AND json_extract(snapshot_json,'$.filters.goal') IS ? ORDER BY rowid DESC LIMIT 1",&scope)?;
        check(
            p["previous_id"].is_null() || p["previous_id"] == last["id"],
            "STALE",
        )?;
        let version = if last.is_null() {
            1
        } else {
            n(&last["version_no"]).max(1) + 1
        };
        let mut follow = last["followup_id"].clone();
        if follow.is_null() && !last.is_null() {
            follow = self.one(
                "SELECT id FROM tasks WHERE description=? ORDER BY rowid LIMIT 1",
                &[json!(format!("review:{}", s(&last["id"])))],
            )?["id"]
                .clone();
        }
        if p["create_followup"] == true && p["skip"] != true {
            check(!s(&p["next_action"]).trim().is_empty(), "REQUIRED")?;
            if follow.is_null() {
                follow=self.save(&json!({"table":"tasks","data":{"title":p["next_action"],"due_date":p["next_date"],"status":"todo","goal_id":p["goal"],"area_id":p["area"],"estimated_minutes":p["minutes"]}}))?;
            }
        }
        let review=self.put("periodic_reviews",&V::Null,json!({"kind":p["kind"],"range_start":r["from"],"range_end":r["to"],"plan_version_id":r["version"],"snapshot_json":r.to_string(),"notes":p["notes"],"obstacles":p["obstacles"],"decisions":p["decisions"],"next_date":p["next_date"],"next_action":p["next_action"],"status":if p["skip"]==true{"skipped"}else{"confirmed"},"reviewed_at_ms":self.now,"version_no":version,"previous_id":last["id"],"followup_id":follow}),if version>1{"ReviewCorrected"}else{"ReviewRecorded"})?;
        if follow.is_string()
            && last["followup_id"].is_null()
            && p["create_followup"] == true
            && p["skip"] != true
        {
            let task = self.one(
                "SELECT description FROM tasks WHERE id=? AND deleted_at_ms IS NULL",
                std::slice::from_ref(&follow),
            )?;
            if task.is_object() && task["description"].is_null() {
                self.put(
                    "tasks",
                    &follow,
                    json!({"description":format!("review:{}",s(&review))}),
                    "FollowupLinked",
                )?;
            }
        }
        for draft in self.query("SELECT id FROM review_drafts WHERE kind=? AND range_start=? AND range_end=? AND deleted_at_ms IS NULL",&args)?{
        self.put("review_drafts",&draft["id"],json!({"deleted_at_ms":self.now}),"DraftClosed")?;
    }
        Ok(review)
    }
    pub(crate) fn handoff(&self, p: &V, commit: bool) -> R<V> {
        let id = &p["review_id"];
        let review = self.get("periodic_reviews", id)?;
        check(review["status"] == "confirmed", "PERIOD")?;
        let action = s(&p["action"]);
        check(matches!(action, "week" | "change"), "ACTION")?;
        let previous=self.one("WITH RECURSIVE chain(id) AS (SELECT ?1 UNION SELECT r.previous_id FROM periodic_reviews r JOIN chain x ON r.id=x.id WHERE r.previous_id IS NOT NULL) SELECT target,result_json FROM review_actions WHERE review_id IN chain AND kind=?2",&[id.clone(),json!(action)])?;
        if previous.is_object() {
            let existing = parse(&previous["result_json"])?;
            if commit {
                check(
                    p["confirm"] == true
                        && p["proposal"]["fingerprint"] == existing["fingerprint"]
                        && existing["input"] == p["input"],
                    "STALE",
                )?;
            }
            return Ok(existing);
        }
        check(
            self.one(
                "SELECT id FROM periodic_reviews WHERE previous_id=?",
                std::slice::from_ref(id),
            )?
            .is_null(),
            "STALE",
        )?;
        let input = &p["input"];
        let mut preview = if action == "week" {
            let day = date(&input["date"])?;
            check(
                day > date(&review["range_end"])?
                    && day >= self.today
                    && input["redistribute"] != true,
                "DATE",
            )?;
            self.week(&json!({"input":input}), false)?
        } else {
            let series = self.series()?;
            let active = self.get("plan_versions", &series["active_version_id"])?;
            let mut doc = parse(&active["snapshot_json"])?;
            let minutes = n(&input["weekly_minutes"]);
            check(
                (1..=10080).contains(&minutes)
                    && !s(&input["reason"]).trim().is_empty()
                    && n(&doc["plan"]["weekly_minutes"]) != minutes,
                "REASON",
            )?;
            let old = doc["plan"]["weekly_minutes"].clone();
            doc["plan"]["weekly_minutes"] = json!(minutes);
            plans::validate(&doc, true)?;
            json!({"base":active["id"],"old":old,"minutes":minutes,"reason":input["reason"],"doc":doc,"impact":self.impacts(&active["id"],&doc)?})
        };
        let inner = preview["fingerprint"].clone();
        preview["fingerprint"] = json!(hash(serde_json::to_vec(&(
            id, action, self.rev, input, &preview
        ))?));
        if !commit {
            return Ok(preview);
        }
        check(p["confirm"] == true, "CONFIRM")?;
        check(
            p["proposal"]["fingerprint"] == preview["fingerprint"],
            "STALE",
        )?;
        let target = if action == "week" {
            self.week(
                &json!({"input":input,"proposal":{"fingerprint":inner}}),
                true,
            )?;
            input["date"].clone()
        } else {
            self.plan("request_change",&json!({"review_doc":preview["doc"],"reason":input["reason"],"impact":"Weekly capacity","evidence":format!("review:{}",s(id))}))?
        };
        let result = json!({"applied":true,"input":input,"target":target,"fingerprint":preview["fingerprint"]});
        self.put(
            "review_actions",
            &V::Null,
            json!({"review_id":id,"kind":action,"target":target,"result_json":result.to_string()}),
            "ReviewHandoff",
        )?;
        Ok(result)
    }
    pub(super) fn day_observation(&self, p: &V) -> R<V> {
        let day = date(&p["date"])?;
        check(day <= self.today, "FUTURE")?;
        let id = self.one(
            "SELECT id FROM day_observations WHERE local_date=? AND deleted_at_ms IS NULL",
            std::slice::from_ref(&p["date"]),
        )?;
        if p["state"] == "zero" {
            check(self.one("SELECT id FROM study_sessions WHERE local_date=? AND deleted_at_ms IS NULL LIMIT 1",std::slice::from_ref(&p["date"]))?.is_null(),"OVERLAP")?;
        }
        self.put(
            "day_observations",
            &id["id"],
            json!({"state":p["state"],"local_date":day}),
            "DayClarified",
        )
    }
    pub(super) fn return_from_pause(&self, id: &V) -> R<V> {
        let old = self.get("interruptions", id)?;
        check(
            old["status"] == "pause"
                && date(&old["start_date"])? <= self.today
                && (old["end_date"].is_null() || date(&old["end_date"])? >= self.today),
            "DATE",
        )?;
        let same = old["start_date"] == json!(self.today);
        self.put_context("interruptions",id,json!({"returned_on":self.today,"status":if same{"closed"}else{"pause"},"end_date":if same{self.today}else{self.today-Duration::days(1)},"excluded_from_consistency":if same{json!(0)}else{old["excluded_from_consistency"].clone()}}),"ReturnedFromPause",json!({"before":old}))
    }
}
