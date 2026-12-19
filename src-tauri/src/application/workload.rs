use super::*;

fn fields(mut row: V) -> V {
    if let Some(m) = row.as_object_mut() {
        for k in ["revision", "updated_at_ms", "created_at_ms"] {
            m.remove(k);
        }
    }
    row
}
impl Service<'_> {
    pub(crate) fn workload(&self, id: &V) -> R<V> {
        let task = self.get("tasks", id)?;
        let first=self.one("SELECT e.base_revision,e.payload_json,a.action,a.diff_json FROM sync_events e JOIN audit_log a ON a.id=e.event_id WHERE e.entity_type='tasks' AND e.entity_id=? ORDER BY e.device_seq LIMIT 1",std::slice::from_ref(id))?;
        let original = if first["base_revision"] == 0 {
            let estimate=self.one("SELECT json_extract(payload_json,'$.estimated_minutes') estimate FROM sync_events WHERE entity_type='tasks' AND entity_id=? AND json_type(payload_json,'$.estimated_minutes')='integer' ORDER BY device_seq LIMIT 1",std::slice::from_ref(id))?;
            estimate["estimate"].clone()
        } else {
            V::Null
        };
        let actual=self.one("SELECT count(*) records,sum(duration_seconds) seconds FROM study_sessions WHERE task_id=? AND deleted_at_ms IS NULL",std::slice::from_ref(id))?;
        let split = first["action"] == "Split" && parse(&first["diff_json"])?["parent"].is_object();
        Ok(
            json!({"original":original,"remaining":if task["status"]=="done"{json!(0)}else{task["estimated_minutes"].clone()},"actual":actual,"split":split,"status":task["status"]}),
        )
    }
    // Selected tasks exchange only the slots they already occupy, including across pages.
    pub(super) fn order_slots(&self, ids: &[V]) -> R<Vec<i64>> {
        let rows=self.query("SELECT id,sort_order FROM tasks WHERE deleted_at_ms IS NULL ORDER BY sort_order IS NULL,sort_order,created_at_ms DESC,rowid,id",&[])?;
        let normalize = rows.iter().any(|r| !r["sort_order"].is_number())
            || rows
                .windows(2)
                .any(|w| w[0]["sort_order"] == w[1]["sort_order"]);
        let selected: HashSet<_> = ids.iter().map(s).collect();
        let mut ranks = vec![];
        for (i, row) in rows.iter().enumerate() {
            let pos = if normalize {
                i as i64
            } else {
                n(&row["sort_order"])
            };
            if row["sort_order"] != pos {
                self.put(
                    "tasks",
                    &row["id"],
                    json!({"sort_order":pos}),
                    "OrderNormalized",
                )?;
            }
            if selected.contains(s(&row["id"])) {
                ranks.push(pos);
            }
        }
        check(ranks.len() == ids.len(), "TASK")?;
        Ok(ranks)
    }
    fn links(&self, id: &V) -> R<Vec<V>> {
        self.query("SELECT 'task_dependencies' AS tbl,id,revision,dependent_task_id,prerequisite_task_id,NULL AS task_id FROM task_dependencies WHERE deleted_at_ms IS NULL AND (dependent_task_id=?1 OR prerequisite_task_id=?1) UNION ALL SELECT 'task_knowledge_links',id,revision,NULL,NULL,task_id FROM task_knowledge_links WHERE deleted_at_ms IS NULL AND task_id=?1 ORDER BY 1,2",std::slice::from_ref(id))
    }
    fn bookings(&self, id: &V, child: &V) -> R<Vec<V>> {
        self.query("SELECT d.* FROM daily_plans d WHERE d.local_date>=?1 AND d.revision_no=(SELECT max(v.revision_no) FROM daily_plans v WHERE v.local_date=d.local_date) AND EXISTS(SELECT 1 FROM daily_plan_items i WHERE i.daily_plan_id=d.id AND i.task_id IN (?2,?3)) ORDER BY d.local_date",&[json!(self.today),id.clone(),child.clone()])
    }
    pub(super) fn split_context(&self, t: &V) -> R<V> {
        let id = &t["id"];
        let mut slots = vec![];
        for d in self.bookings(id, &V::Null)? {
            let proposal = parse(&d["proposal_json"])?;
            if let Some(block) = list(&proposal["blocks"]).iter().find(|b| b["id"] == *id) {
                slots.push(json!({"day":d["local_date"],"block":block,"stretch":proposal["stretch"]==*id,"mode":d["mode"]}));
            }
        }
        Ok(json!({"parent":t,"links":self.links(id)?,"slots":slots}))
    }
    // Append operational revisions. Never rewrite the accepted baseline or move other work.
    pub(super) fn revise_slots(&self, id: &V, child: &V, restore: &V) -> R<()> {
        let mut days = std::collections::BTreeMap::new();
        for d in self.bookings(id, child)? {
            days.insert(s(&d["local_date"]).to_owned(), d);
        }
        for slot in list(restore) {
            let day = s(&slot["day"]);
            if day >= self.today.to_string().as_str() && !days.contains_key(day) {
                let d=self.one("SELECT * FROM daily_plans WHERE local_date=? ORDER BY revision_no DESC LIMIT 1",&[json!(day)])?;
                check(d.is_object(), "SPLIT_SCHEDULE")?;
                days.insert(day.to_owned(), d);
            }
        }
        // Free displaced reservations first so they cannot consume the
        // weekly allowance while validating the slot being restored.
        let mut ordered: Vec<_> = days.into_iter().collect();
        ordered.sort_by_key(|(day, _)| list(restore).iter().any(|x| x["day"] == day.as_str()));
        for (day, d) in ordered {
            let mut saved = parse(&d["proposal_json"])?;
            let mut cfg = saved["constraints"].clone();
            cfg["date"] = json!(day);
            cfg["mode"] = d["mode"].clone();
            let affected = |v: &V| v == id || (child.is_string() && v == child);
            let mut blocks = list(&saved["blocks"]).to_vec();
            blocks.retain(|b| !affected(&b["id"]));
            if affected(&saved["stretch"]) {
                saved["stretch"] = V::Null;
            }
            if let Some(slot) = list(restore).iter().find(|x| x["day"] == day) {
                let b = &slot["block"];
                check(
                    !blocks
                        .iter()
                        .any(|v| n(&b["start"]) < n(&v["end"]) && n(&b["end"]) > n(&v["start"])),
                    "SPLIT_SCHEDULE",
                )?;
                if slot["stretch"] == true {
                    check(saved["stretch"].is_null(), "SPLIT_SCHEDULE")?;
                    saved["stretch"] = id.clone();
                }
                blocks.push(b.clone());
                blocks.sort_by_key(|v| n(&v["start"]));
                saved["blocks"] = json!(blocks);
                let fit =
                    self.select_day(&cfg, &HashSet::new(), &HashSet::new(), None, Some(&saved))?;
                check(
                    fit.rejected.is_empty() && fit.total <= fit.capacity,
                    "SPLIT_SCHEDULE",
                )?;
                saved["capacity"] = json!(fit.capacity);
                saved["windows"] = json!(fit.windows);
            }
            let total: i64 = blocks.iter().map(|b| n(&b["estimate"])).sum();
            saved["total"] = json!(total);
            saved["committed_minutes"] = json!(
                blocks
                    .iter()
                    .filter(|b| b["id"] != saved["stretch"])
                    .map(|b| n(&b["estimate"]))
                    .sum::<i64>()
            );
            saved["blocks"] = json!(blocks);
            if let Some(edges) = saved["conditional"].as_array_mut() {
                edges.retain(|pair| !affected(&pair[0]));
            }
            self.persist_day(&cfg, saved, "ReservationsRevised")?;
        }
        Ok(())
    }
    pub(crate) fn undo_split(&self, p: &V) -> R<V> {
        let child = &p["id"];
        let current = self.get("tasks", child)?;
        let origin=self.one("SELECT e.payload_json,a.diff_json,e.device_seq FROM sync_events e JOIN audit_log a ON a.id=e.event_id WHERE e.entity_id=? AND e.entity_type='tasks' AND a.action='Split' AND e.base_revision=0",std::slice::from_ref(child))?;
        check(origin.is_object(), "SPLIT_HISTORY")?;
        let ctx = parse(&origin["diff_json"])?;
        let original = &ctx["parent"];
        let id = &original["id"];
        check(
            id.is_string() && current["parent_task_id"] == *id,
            "SPLIT_HISTORY",
        )?;
        let parent = self.get("tasks", id)?;
        let activity=self.one("SELECT 1 FROM study_sessions WHERE task_id IN (?1,?2) AND (task_id=?1 OR created_at_ms>?3) UNION ALL SELECT 1 FROM focus_sessions WHERE task_id IN (?1,?2) AND (task_id=?1 OR created_at_ms>?3 OR state IN ('running','paused')) UNION ALL SELECT 1 FROM tasks WHERE parent_task_id=?1 AND deleted_at_ms IS NULL UNION ALL SELECT 1 FROM recurrence_rules WHERE task_id=?1 UNION ALL SELECT 1 FROM calendar_events WHERE task_id=?1 LIMIT 1",&[child.clone(),id.clone(),current["created_at_ms"].clone()])?;
        check(activity.is_null(), "SPLIT_EVIDENCE")?;
        let unsafe_change=self.one("SELECT 1 FROM sync_events e JOIN audit_log a ON a.id=e.event_id WHERE e.device_seq>?1 AND ((e.entity_type='tasks' AND e.entity_id IN (?2,?3) AND a.action NOT IN ('Split','SplitRecombined')) OR (e.entity_type IN ('study_sessions','focus_sessions') AND json_extract(e.payload_json,'$.task_id') IN (?2,?3))) LIMIT 1",&[origin["device_seq"].clone(),child.clone(),id.clone()])?;
        check(unsafe_change.is_null(), "SPLIT_CHANGED")?;
        let created = parse(&origin["payload_json"])?;
        let mut expected = original.clone();
        expected["estimated_minutes"] =
            json!(n(&original["estimated_minutes"]) - n(&created["estimated_minutes"]));
        check(
            fields(parent) == fields(expected)
                && created.as_object().unwrap().iter().all(|(k, v)| {
                    matches!(k.as_str(), "revision" | "updated_at_ms") || current[k] == *v
                }),
            "SPLIT_CHANGED",
        )?;
        check(json!(self.links(id)?) == ctx["links"], "SPLIT_LINKS")?;
        let links = self.links(child)?;
        check(links.len() == list(&ctx["links"]).len(), "SPLIT_LINKS")?;
        for link in links {
            let table = s(&link["tbl"]);
            check(
                link["revision"] == 1
                    && self
                        .one(
                            "SELECT id FROM audit_log WHERE entity_id=? AND action='LinkInherited'",
                            &[link["id"].clone()],
                        )?
                        .is_object(),
                "SPLIT_LINKS",
            )?;
            self.put(
                table,
                &link["id"],
                json!({"deleted_at_ms":self.now}),
                "SplitLinkReversed",
            )?;
        }
        self.put(
            "tasks",
            child,
            json!({"deleted_at_ms":self.now}),
            "SplitReversed",
        )?;
        self.put(
            "tasks",
            id,
            json!({"estimated_minutes":original["estimated_minutes"]}),
            "SplitRecombined",
        )?;
        self.revise_slots(id, child, &ctx["slots"])?;
        Ok(id.clone())
    }
}
