use super::*;
use engines::graph::dag;
static SCHEMA: LazyLock<jsonschema::Validator> = LazyLock::new(|| {
    jsonschema::validator_for(
        &serde_json::from_str(include_str!("../../../schemas/plan-import.schema.json")).unwrap(),
    )
    .unwrap()
});
const TABLES: [(&str, &str); 9] = [
    ("areas", "life_areas"),
    ("goals", "goals"),
    ("milestones", "milestones"),
    ("resources", "resources"),
    ("knowledge_nodes", "knowledge_nodes"),
    ("knowledge_edges", "knowledge_edges"),
    ("task_templates", "tasks"),
    ("capacity_profiles", "capacity_profiles"),
    ("calendar_events", "calendar_events"),
];
pub(crate) fn validate(doc: &V, publish: bool) -> R<()> {
    if doc["schema_version"] != 1 {
        return Err(detail("VERSION", "$.schema_version"));
    }
    if let Err(e) = SCHEMA.validate(doc) {
        return Err(detail("SCHEMA", format!("{} · {}", e.instance_path(), e)));
    }
    let mut keys = HashMap::new();
    for (k, _) in
        TABLES
            .into_iter()
            .chain([("seasons", ""), ("goal_dependencies", ""), ("periods", "")])
    {
        for (i, r) in list(&doc[k]).iter().enumerate() {
            for item in std::iter::once(r).chain(list(&r["metrics"])) {
                let kind = if std::ptr::eq(item, r) {
                    k
                } else {
                    "goal_metrics"
                };
                if keys.insert(s(&item["key"]), kind).is_some() {
                    return Err(detail("DUPLICATE", format!("$.{k}[{i}].key")));
                }
                for (f, v) in item.as_object().unwrap() {
                    if f.ends_with("_date") && !v.is_null() {
                        date(v).map_err(|_| detail("DATE", format!("$.{k}[{i}].{f}")))?;
                    }
                }
            }
            if matches!(k, "goals" | "milestones") {
                for m in list(&r["metrics"]) {
                    if m["type"] != "checkpoint"
                        && (!m["baseline"].is_number()
                            || !m["target"].is_number()
                            || m["baseline"].as_f64() == m["target"].as_f64())
                    {
                        return Err(detail("METRIC", format!("$.{k}[{i}].metrics")));
                    }
                }
            }
            if k == "capacity_profiles" {
                check(
                    n(&r["weekday"]) < 7 && time(&r["start"])? < time(&r["end"])?,
                    "CAPACITY",
                )?;
            }
            if k == "capacity_profiles" && r["start_date"].is_string() && r["end_date"].is_string()
            {
                check(date(&r["start_date"])? <= date(&r["end_date"])?, "RANGE")?;
            }
            if k == "task_templates" && r["due_time"].is_string() {
                date(&r["due_date"])?;
                time(&r["due_time"])?;
            }
            if k == "calendar_events" {
                super::execution::event_bounds(r, None, None)?;
                zone(&r["timezone"])?;
                time(&r["start"])?;
                time(&r["end"])?;
            }
            if k == "resources" && !r["uri"].is_null() {
                valid_uri(&r["uri"])?;
            }
        }
    }
    for (k, _) in TABLES
        .into_iter()
        .chain([("goal_dependencies", ""), ("periods", "")])
    {
        for (i, r) in list(&doc[k]).iter().enumerate() {
            for (f, target) in [
                ("area_key", "areas"),
                ("goal_key", "goals"),
                ("resource_key", "resources"),
                ("milestone_key", "milestones"),
                ("parent_key", "goals"),
                ("prerequisite_key", "goals"),
                ("from_key", "knowledge_nodes"),
                ("to_key", "knowledge_nodes"),
            ] {
                if !r[f].is_null() && keys.get(s(&r[f])) != Some(&target) {
                    return Err(detail("REFERENCE", format!("$.{k}[{i}].{f}")));
                }
            }
        }
    }
    dag(&list(&doc["goals"])
        .iter()
        .filter(|x| !x["parent_key"].is_null())
        .map(|x| (s(&x["parent_key"]).into(), s(&x["key"]).into()))
        .collect::<Vec<_>>())
    .map_err(|e| detail(&e.code, format!("$.goals · {}", e.details)))?;
    let mut pairs = HashSet::new();
    let mut dependencies = vec![];
    for r in list(&doc["goal_dependencies"]) {
        let pair = (
            s(&r["prerequisite_key"]).to_string(),
            s(&r["goal_key"]).to_string(),
        );
        check(pairs.insert(pair.clone()), "DUPLICATE")?;
        dependencies.push(pair);
    }
    dag(&dependencies)
        .map_err(|e| detail(&e.code, format!("$.goal_dependencies · {}", e.details)))?;
    let mut intervals: HashMap<_, Vec<_>> = HashMap::new();
    for period in list(&doc["periods"]) {
        intervals
            .entry((s(&period["kind"]), s(&period["goal_key"])))
            .or_default()
            .push((date(&period["start_date"])?, date(&period["end_date"])?));
        let days = (date(&period["end_date"])? - date(&period["start_date"])?).num_days() + 1;
        check(
            (1..=match s(&period["kind"]) {
                "weekly" => 7,
                "monthly" => 31,
                _ => 93,
            })
                .contains(&days),
            "RANGE",
        )?;
    }
    for ranges in intervals.values_mut() {
        ranges.sort_unstable();
        check(ranges.windows(2).all(|w| w[0].1 < w[1].0), "OVERLAP")?;
    }
    let mut seen = HashSet::new();
    for r in list(&doc["knowledge_edges"]) {
        check(
            r["from_key"] != r["to_key"]
                && seen.insert((s(&r["from_key"]), s(&r["to_key"]), s(&r["edge_type"]))),
            "EDGE",
        )?;
    }
    for ty in ["part_of", "prerequisite"] {
        dag(&list(&doc["knowledge_edges"])
            .iter()
            .filter(|r| r["edge_type"] == ty)
            .map(|r| (s(&r["from_key"]).into(), s(&r["to_key"]).into()))
            .collect::<Vec<_>>())?;
    }
    let plan = &doc["plan"];
    for f in ["start_date", "end_date"] {
        if !plan[f].is_null() {
            date(&plan[f])?;
        }
    }
    let mut seasons = list(&doc["seasons"]).to_vec();
    seasons.sort_by_key(|r| s(&r["start_date"]).to_owned());
    let mut last = None;
    for r in seasons {
        let start = date(&r["start_date"])?;
        let end = date(&r["end_date"])?;
        check(start <= end && last.is_none_or(|d| d < start), "OVERLAP")?;
        last = Some(end);
    }
    if publish {
        let start = date(&plan["start_date"])?;
        let end = date(&plan["end_date"])?;
        check(
            start
                .checked_add_months(chrono::Months::new(12))
                .and_then(|x| x.pred_opt())
                == Some(end),
            "YEAR",
        )?;
        for period in list(&doc["periods"]).iter().chain(list(&doc["seasons"])) {
            check(
                date(&period["start_date"])? >= start && date(&period["end_date"])? <= end,
                "RANGE",
            )?;
        }
        check(!list(&doc["goals"]).is_empty(), "GOAL")?;
        check(
            list(&doc["areas"])
                .iter()
                .map(|r| n(&r["allocation_bp"]))
                .sum::<i64>()
                == 10000,
            "ALLOCATION",
        )?;
    }
    Ok(())
}
pub(crate) fn valid_uri(v: &V) -> R<()> {
    check(
        url::Url::parse(s(v)).is_ok_and(|u| {
            matches!(u.scheme(), "https" | "http")
                && u.host().is_some()
                && u.username().is_empty()
                && u.password().is_none()
        }),
        "URL",
    )
}
impl Service<'_> {
    pub(crate) fn series(&self) -> R<V> {
        self.one("SELECT * FROM plan_series LIMIT 1", &[])
    }
    pub(crate) fn strategy(&self) -> R<V> {
        let series = self.series()?;
        let active = &series["active_version_id"];
        let versions = self.query(
            "SELECT v.*,a.reason archive_reason FROM plan_versions v LEFT JOIN plan_archives a ON a.version_id=v.id AND a.deleted_at_ms IS NULL ORDER BY version_no DESC",
            &[],
        )?;
        let mut changes = self.query(
            "SELECT * FROM change_requests ORDER BY created_at_ms DESC, rowid DESC",
            &[],
        )?;
        let guard = if changes
            .iter()
            .any(|c| matches!(s(&c["status"]), "pending" | "approved"))
        {
            self.impact_guard()?
        } else {
            String::new()
        };
        for c in &mut changes {
            if matches!(s(&c["status"]), "pending" | "approved") {
                c["stale"] = json!(
                    c["base_version_id"] != *active || parse(&c["impact_json"])?["guard"] != guard
                );
            }
        }
        let scores = self.progress_tree(self.today)?;
        Ok(
            json!({"draft":if series.is_null(){V::Null}else{parse(&series["draft_json"])?},"active":active,"versions":versions,"changes":changes,"scores":scores}),
        )
    }
    // Bind a change to the affected operational records, independent of unrelated journal writes.
    fn impact_guard(&self) -> R<String> {
        let rows=self.query("SELECT k.kind,k.key,k.row_id,
          (SELECT max(device_seq) FROM sync_events e WHERE e.entity_type=k.kind AND e.entity_id=k.row_id) seq
          FROM plan_keys k ORDER BY k.key",&[])?;
        let operations=self.one("WITH related AS (
          SELECT id FROM tasks WHERE goal_id IN (SELECT row_id FROM plan_keys) OR id IN (SELECT row_id FROM plan_keys)
        ), watched AS (
          SELECT id FROM related UNION SELECT project_id FROM tasks WHERE id IN related
          UNION SELECT resource_id FROM tasks WHERE id IN related
          UNION SELECT id FROM projects WHERE goal_id IN (SELECT row_id FROM plan_keys)
          UNION SELECT id FROM task_dependencies WHERE dependent_task_id IN related OR prerequisite_task_id IN related
          UNION SELECT id FROM task_knowledge_links WHERE task_id IN related
          UNION SELECT id FROM goal_knowledge_links WHERE goal_id IN (SELECT row_id FROM plan_keys)
          UNION SELECT daily_plan_id FROM daily_plan_items WHERE task_id IN related
        ) SELECT max(device_seq) seq FROM sync_events WHERE entity_id IN watched OR entity_type IN ('recurrence_rules','recurrence_exceptions','allocation_exceptions','calendar_events','capacity_profiles')",&[])?;
        let elapsed=self.query("SELECT e.id FROM calendar_events e JOIN plan_keys k ON k.row_id=e.id WHERE k.kind='calendar_events' AND e.start_at_ms<=? AND e.deleted_at_ms IS NULL ORDER BY e.id",&[json!(self.now)])?;
        Ok(hash(serde_json::to_vec(&(
            rows,
            operations,
            elapsed,
            self.tz.to_string(),
        ))?))
    }
    fn fresh_change(&self, c: &V) -> R<bool> {
        Ok(parse(&c["impact_json"])?["guard"] == self.impact_guard()?)
    }
    fn change_preview(&self, doc: &V, series: &V) -> R<Vec<V>> {
        self.db.execute_batch("SAVEPOINT change_preview")?;
        let result = (|| {
            self.project(doc, series)?;
            // Use logical plan keys instead of the temporary row IDs from a preview.
            self.query("SELECT k.kind,k.key,a.action FROM sync_events e JOIN audit_log a ON a.id=e.event_id JOIN plan_keys k ON k.row_id=e.entity_id WHERE e.device_seq>? AND k.kind IN ('tasks','calendar_events','resources','capacity_profiles') ORDER BY k.kind,k.key,e.device_seq",&[json!(self.rev)])
        })();
        self.db
            .execute_batch("ROLLBACK TO change_preview; RELEASE change_preview")?;
        result
    }
    fn project(&self, doc: &V, series: &V) -> R<()> {
        let base = self.series()?["active_version_id"].clone();
        let previous = if base.is_string() {
            parse(&self.get("plan_versions", &base)?["snapshot_json"])?
        } else {
            V::Null
        };
        let mut map = json!({});
        for (k, table) in TABLES {
            for r in list(&doc[k]) {
                for (item, t) in std::iter::once((r, table))
                    .chain(list(&r["metrics"]).iter().map(|m| (m, "goal_metrics")))
                {
                    let key = s(&item["key"]);
                    let found = self.one("SELECT * FROM plan_keys WHERE key=?", &[json!(key)])?;
                    if !found.is_null() {
                        check(found["kind"] == t, "KEY_TYPE")?;
                        map[key] = found["row_id"].clone();
                    }
                }
            }
        }
        // Supersede only plan-owned windows and future events. Preserve elapsed events and external records.
        for table in ["capacity_profiles", "calendar_events"] {
            for row in self.query(&format!("SELECT p.key,t.id FROM {table} t JOIN plan_keys p ON p.row_id=t.id WHERE p.kind=? AND t.deleted_at_ms IS NULL"),&[json!(table)])?{
            if map[s(&row["key"])].is_null() && self.one("SELECT action FROM audit_log WHERE entity_id=? ORDER BY rowid DESC LIMIT 1",std::slice::from_ref(&row["id"]))?["action"]=="Projected" && (table=="capacity_profiles" || n(&self.get(table,&row["id"])?["start_at_ms"])>self.now){
             self.put(table,&row["id"],json!({"deleted_at_ms":self.now}),"ProjectionClosed")?;
            }
          }
        }
        for t in ["goal_metrics", "milestones", "goals", "allocation_rules"] {
            for r in self.query(
                &format!("SELECT id FROM {t} WHERE deleted_at_ms IS NULL"),
                &[],
            )? {
                self.put(
                    t,
                    &r["id"],
                    json!({"deleted_at_ms":self.now}),
                    "ProjectionClosed",
                )?;
            }
        }
        for (k, t) in TABLES {
            for (i, r) in list(&doc[k]).iter().enumerate() {
                for (item, table) in std::iter::once((r, t))
                    .chain(list(&r["metrics"]).iter().map(|m| (m, "goal_metrics")))
                {
                    let key = s(&item["key"]);
                    let id = map[key].clone();
                    if !id.is_null()
                        && !matches!(
                            table,
                            "goals"
                                | "milestones"
                                | "goal_metrics"
                                | "life_areas"
                                | "calendar_events"
                                | "capacity_profiles"
                        )
                    {
                        if table == "resources" {
                            let old = self.one(
                                "SELECT * FROM resources WHERE id=?",
                                std::slice::from_ref(&id),
                            )?;
                            if old["deleted_at_ms"].is_number() {
                                if self.one("SELECT action FROM audit_log WHERE entity_id=? ORDER BY rowid DESC LIMIT 1",std::slice::from_ref(&id))?["action"]=="ProjectionClosed" {
                                    self.put(
                                        table,
                                        &id,
                                        json!({"deleted_at_ms":null}),
                                        "PlanResourceRestored",
                                    )?;
                                } else {
                                    map[key] = V::Null;
                                }
                            } else if let Some(prior) =
                                list(&previous[k]).iter().find(|v| v["key"] == item["key"])
                            {
                                let mut patch = json!({});
                                for field in ["title", "kind", "author", "uri", "doi", "bookmark"] {
                                    if prior[field] != item[field] && prior[field] == old[field] {
                                        patch[field] = item[field].clone();
                                    }
                                }
                                if patch != json!({}) {
                                    self.put(table, &id, patch, "ResourceProjectionUpdated")?;
                                }
                            }
                        }
                        if table == "tasks" {
                            let task = self.one(
                                "SELECT * FROM tasks WHERE id=? AND deleted_at_ms IS NULL",
                                std::slice::from_ref(&id),
                            )?;
                            if task.is_null() {
                                continue;
                            }
                            let frozen=task["project_id"].is_string()&&self.one("SELECT id FROM projects WHERE id=? AND (deleted_at_ms IS NOT NULL OR status IN ('archived','completed','abandoned','closed'))",std::slice::from_ref(&task["project_id"]))?.is_object();
                            if !frozen && !matches!(s(&task["status"]), "done" | "cancelled") {
                                let mut links = json!({});
                                for (src, dst) in [
                                    ("area_key", "area_id"),
                                    ("goal_key", "goal_id"),
                                    ("resource_key", "resource_id"),
                                    ("milestone_key", "milestone_id"),
                                ] {
                                    let prior =
                                        list(&previous[k]).iter().find(|v| v["key"] == item["key"]);
                                    let previous_key = prior.map(|v| s(&v[src])).unwrap_or("");
                                    let previous_id = self.one(
                                        "SELECT row_id FROM plan_keys WHERE key=?",
                                        &[json!(previous_key)],
                                    )?["row_id"]
                                        .clone();
                                    let next_id = map[s(&item[src])].clone();
                                    if next_id != task[dst]
                                        && task[dst] == previous_id
                                        && (item[src].is_string() || !previous_key.is_empty())
                                    {
                                        links[dst] = next_id;
                                    }
                                }
                                if let Some(prior) =
                                    list(&previous[k]).iter().find(|v| v["key"] == item["key"])
                                {
                                    for field in [
                                        "title",
                                        "priority",
                                        "estimated_minutes",
                                        "next_action",
                                        "fixed",
                                        "due_date",
                                        "due_time",
                                    ] {
                                        if item[field] != prior[field]
                                            && task[field] == prior[field]
                                        {
                                            links[field] = item[field].clone();
                                        }
                                    }
                                }
                                if links != json!({}) {
                                    let mut event = "OperationalLinksUpdated";
                                    self.validate_execution(
                                        table, &id, &mut links, &task, &mut event,
                                    )?;
                                    let timing = links.get("estimated_minutes").is_some()
                                        || links.get("due_date").is_some()
                                        || links.get("due_time").is_some();
                                    self.put(table, &id, links, "OperationalLinksUpdated")?;
                                    if timing {
                                        self.revise_slots(&id, &V::Null, &V::Null)?;
                                    }
                                }
                            }
                        }
                        continue;
                    }
                    if matches!(table, "calendar_events" | "capacity_profiles") && !id.is_null() {
                        let latest=self.one("SELECT action FROM audit_log WHERE entity_type=? AND entity_id=? ORDER BY rowid DESC LIMIT 1",&[json!(table),id.clone()])?;
                        if !matches!(s(&latest["action"]), "Projected" | "ProjectionClosed") {
                            continue;
                        }
                    }
                    if table == "calendar_events" && !id.is_null() {
                        let old = self.one(
                            "SELECT start_at_ms FROM calendar_events WHERE id=?",
                            std::slice::from_ref(&id),
                        )?;
                        if n(&old["start_at_ms"]) <= self.now || list(&previous[k]).contains(item) {
                            continue;
                        }
                    }
                    let mut d = json!({"deleted_at_ms":null});
                    if matches!(table, "goals" | "milestones") {
                        d["status"] = item["status"].clone();
                    }
                    if table == "milestones" {
                        for field in ["due_date", "weight", "evidence_required"] {
                            d[field] = item[field].clone();
                        }
                    }
                    if table == "capacity_profiles" {
                        for field in ["daily_cap_minutes", "reserve_bp", "start_date", "end_date"] {
                            d[field] = item[field].clone();
                        }
                        for field in ["start_date", "end_date"] {
                            if item[field].is_null() {
                                d[field] = doc["plan"][field].clone();
                            }
                        }
                    }
                    if table == "calendar_events" {
                        for field in ["end_date", "fixed", "blocks_capacity", "kind", "area_id"] {
                            d[field] = V::Null;
                        }
                    }
                    for (f, v) in item.as_object().unwrap() {
                        if !CATALOG[table]["fields"][f].is_null() {
                            d[f] = v.clone();
                        }
                    }
                    for (src, dst) in [
                        ("area_key", "area_id"),
                        ("goal_key", "goal_id"),
                        ("resource_key", "resource_id"),
                        ("milestone_key", "milestone_id"),
                        ("from_key", "from_node_id"),
                        ("to_key", "to_node_id"),
                    ] {
                        if !item[src].is_null() {
                            d[dst] = map[s(&item[src])].clone();
                        }
                    }
                    match table {
                        "goals" => {
                            d["stable_id"] = item["key"].clone();
                            d["series_id"] = series.clone();
                            d["parent_goal_id"] = V::Null;
                            d["sort_order"] = json!(i);
                            for f in ["why", "due_date", "priority", "weight"] {
                                d[f] = item[f].clone();
                            }
                        }
                        "goal_metrics" => {
                            d["goal_id"] = V::Null;
                            d["milestone_id"] = V::Null;
                            d[if t == "milestones" {
                                "milestone_id"
                            } else {
                                "goal_id"
                            }] = map[s(&r["key"])].clone();
                            for f in ["unit", "baseline", "target", "evidence_required"] {
                                d[f] = item[f].clone();
                            }
                            d["weight"] = json!(n(&item["weight"]).max(1));
                        }
                        "tasks" => d["status"] = json!("todo"),
                        "life_areas" => d["active"] = json!(1),
                        _ => {}
                    }
                    if matches!(table, "calendar_events" | "knowledge_edges" | "tasks") {
                        let mut evt = "Projected";
                        self.validate_execution(table, &id, &mut d, &V::Null, &mut evt)?;
                    }
                    let row = self.put(table, &id, d, "Projected")?;
                    if id.is_null() {
                        self.db.execute(
                            "insert into plan_keys values(?,?,?)",
                            params![key, table, s(&row)],
                        )?;
                    }
                    if table == "life_areas" {
                        self.put("allocation_rules",&V::Null,json!({"area_id":row,"plan_series_id":series,"target_bp":item["allocation_bp"]}),"Allocated")?;
                    }
                    map[key] = row;
                }
            }
        }
        for g in list(&doc["goals"]) {
            if !g["parent_key"].is_null() {
                self.put(
                    "goals",
                    &map[s(&g["key"])],
                    json!({"parent_goal_id":map[s(&g["parent_key"])]}),
                    "Linked",
                )?;
            }
        }
        Ok(())
    }
    pub(crate) fn plan(&self, op: &str, p: &V) -> R<V> {
        let a = self.series()?;
        let base = &a["active_version_id"];
        let id = &a["id"];
        if op == "draft" {
            validate(&p["doc"], false)?;
            let mut d = json!({"draft_json":p["doc"].to_string()});
            if id.is_null() {
                d["title"] = p["doc"]["plan"]["title"].clone();
            }
            return self.put("plan_series", id, d, "DraftSaved");
        }
        check(!id.is_null(), "DRAFT")?;
        let mut doc = parse(&a["draft_json"])?;
        let rid = &p["id"];
        match op {
            "publish" => check(base.is_null(), "CHANGE_REQUEST_REQUIRED")?,
            "request_change" => {
                if p["review_doc"].is_object() {
                    doc = p["review_doc"].clone();
                }
                check(
                    !base.is_null() && !s(&p["reason"]).trim().is_empty(),
                    "REASON",
                )?;
                validate(&doc, true)?;
                let hours = self.settings["delay_hours"]
                    .as_i64()
                    .unwrap_or(72)
                    .clamp(0, 720);
                return self.put("change_requests",&V::Null,json!({"base_version_id":base,"series_id":id,"status":"pending","patch_json":doc.to_string(),"reason":p["reason"],"evidence":p["evidence"],"impact_json":json!({"impact":p["impact"],"analysis":self.impacts(base,&doc)?,"guard":self.impact_guard()?,"operations":self.change_preview(&doc,id)?}).to_string(),"effective_after_ms":self.now+hours*3600000}),"ChangeRequested");
            }
            "decide" => {
                let c = self.get("change_requests", rid)?;
                check(c["status"] == "pending", "DECIDED")?;
                let decision = s(&p["decision"]);
                check(
                    ["approved", "rejected", "cancelled"].contains(&decision),
                    "DECISION",
                )?;
                if decision == "approved" {
                    check(
                        c["base_version_id"] == *base && self.fresh_change(&c)?,
                        "REBASE",
                    )?;
                    check(
                        self.now >= n(&c["effective_after_ms"]) || p["override"] == true,
                        "WAIT",
                    )?;
                }
                return self.put(
                    "change_requests",
                    rid,
                    json!({"status":decision,"decision_at_ms":self.now}),
                    if p["override"] == true {
                        "StrategicOverride"
                    } else {
                        "Decision"
                    },
                );
            }
            "apply" => {
                let c = self.get("change_requests", rid)?;
                check(
                    c["status"] == "approved" && c["base_version_id"] == *base,
                    "REBASE",
                )?;
                check(self.fresh_change(&c)?, "REBASE")?;
                doc = parse(&c["patch_json"])?;
                check(
                    parse(&c["impact_json"])?["operations"]
                        == json!(self.change_preview(&doc, id)?),
                    "REBASE",
                )?;
            }
            _ => return Err(err("COMMAND")),
        }
        validate(&doc, true)?;
        let snapshot = doc.to_string();
        self.project(&doc, id)?;
        // Changing to a zone west of the date line must not predate the
        // preceding version or cause it to become current again tomorrow.
        let effective = if base.is_string() {
            self.today
                .max(self.effective_day(&self.get("plan_versions", base)?)?)
        } else {
            self.today
        };
        let version=self.put("plan_versions",&V::Null,json!({"series_id":id,"version_no":scalar(self.db,"SELECT count(*)+1 FROM plan_versions")?,"parent_version_id":base,"snapshot_hash":hash(&snapshot),"snapshot_json":snapshot,"published_at_ms":self.now,"effective_date":effective,"publication_timezone":self.tz.to_string()}),"PlanPublished")?;
        self.put("plan_series",id,json!({"active_version_id":version,"title":doc["plan"]["title"],"start_date":doc["plan"]["start_date"],"end_date":doc["plan"]["end_date"],"draft_json":snapshot}),"PlanActivated")?;
        if op == "apply" {
            self.put(
                "change_requests",
                rid,
                json!({"status":"applied","applied_version_id":version}),
                "PlanChangeApplied",
            )?;
        }
        Ok(version)
    }
}
