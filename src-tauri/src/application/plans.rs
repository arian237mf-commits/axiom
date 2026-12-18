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
            if k == "calendar_events" {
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
    for period in list(&doc["periods"]) {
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
        let changes = self.query(
            "SELECT * FROM change_requests ORDER BY created_at_ms DESC, rowid DESC",
            &[],
        )?;
        let scores = self.progress_tree(self.today)?;
        Ok(
            json!({"draft":if series.is_null(){V::Null}else{parse(&series["draft_json"])?},"active":active,"versions":versions,"changes":changes,"scores":scores}),
        )
    }
    fn project(&self, doc: &V, series: &V) -> R<()> {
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
                            "goals" | "milestones" | "goal_metrics" | "life_areas"
                        )
                    {
                        if table == "tasks" {
                            let task = self.one(
                                "SELECT * FROM tasks WHERE id=? AND deleted_at_ms IS NULL",
                                std::slice::from_ref(&id),
                            )?;
                            if task.is_null() {
                                continue;
                            }
                            if !matches!(s(&task["status"]), "done" | "cancelled") {
                                let mut links = json!({});
                                for (src, dst) in [("area_key", "area_id"), ("goal_key", "goal_id")]
                                {
                                    let removed= item[src].is_null() && task[dst].is_string() && !self.one("SELECT key FROM plan_keys WHERE row_id=? AND kind=?", &[task[dst].clone(),json!(if dst=="goal_id" {"goals"}else{"life_areas"})])?.is_null() && !map.as_object().unwrap().values().any(|v|v==&task[dst]);
                                    if removed
                                        || (item[src].is_string()
                                            && map[s(&item[src])] != task[dst])
                                    {
                                        links[dst] = map[s(&item[src])].clone();
                                    }
                                }
                                if links != json!({}) {
                                    self.put(table, &id, links, "OperationalLinksUpdated")?;
                                }
                            }
                        }
                        continue;
                    }
                    let mut d = json!({"deleted_at_ms":null});
                    for (f, v) in item.as_object().unwrap() {
                        if !CATALOG[table]["fields"][f].is_null() {
                            d[f] = v.clone();
                        }
                    }
                    for (src, dst) in [
                        ("area_key", "area_id"),
                        ("goal_key", "goal_id"),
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
                    if table == "calendar_events" || table == "knowledge_edges" {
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
                check(
                    !base.is_null() && !s(&p["reason"]).trim().is_empty(),
                    "REASON",
                )?;
                validate(&doc, true)?;
                let hours = self.settings["delay_hours"]
                    .as_i64()
                    .unwrap_or(72)
                    .clamp(0, 720);
                return self.put("change_requests",&V::Null,json!({"base_version_id":base,"series_id":id,"status":"pending","patch_json":doc.to_string(),"reason":p["reason"],"evidence":p["evidence"],"impact_json":json!({"impact":p["impact"],"analysis":self.impacts(base,&doc)?}).to_string(),"effective_after_ms":self.now+hours*3600000}),"ChangeRequested");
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
                    check(c["base_version_id"] == *base, "REBASE")?;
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
                doc = parse(&c["patch_json"])?;
            }
            _ => return Err(err("COMMAND")),
        }
        validate(&doc, true)?;
        let snapshot = doc.to_string();
        self.project(&doc, id)?;
        let version=self.put("plan_versions",&V::Null,json!({"series_id":id,"version_no":scalar(self.db,"SELECT count(*)+1 FROM plan_versions")?,"parent_version_id":base,"snapshot_hash":hash(&snapshot),"snapshot_json":snapshot,"published_at_ms":self.now}),"PlanPublished")?;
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
