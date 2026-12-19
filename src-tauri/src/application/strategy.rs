use super::*;
use std::collections::{BTreeMap, VecDeque};
// Each assessed leaf carries its normalized contribution through the tree.
// Only explicit record references coalesce observations, never shared free text.
#[derive(Default)]
struct Rollup {
    possible: f64,
    evaluated: f64,
    contributions: BTreeMap<String, (f64, f64, usize)>,
}
impl Rollup {
    fn merge(&mut self, weight: f64, child: &Self) {
        self.possible += weight;

        if child.possible == 0. {
            return;
        }
        self.evaluated += weight * child.evaluated / child.possible;
        for (key, (w, earned, count)) in &child.contributions {
            let dest = self.contributions.entry(key.clone()).or_default();
            dest.0 += weight * w / child.possible;
            dest.1 += weight * earned / child.possible;
            dest.2 += count;
        }
    }
    fn value(&self) -> Option<f64> {
        let mut weight = 0.;
        let mut earned = 0.;
        for (w, e, k) in self.contributions.values() {
            weight += w / (*k as f64);
            earned += e / (*k as f64);
        }
        (weight > 0.).then(|| earned / weight)
    }
    fn coverage(&self) -> f64 {
        if self.possible > 0. {
            {
                let duplicate: f64 = self
                    .contributions
                    .values()
                    .map(|(w, _, n)| w - w / (*n as f64))
                    .sum();
                ((self.evaluated - duplicate) / (self.possible - duplicate)).clamp(0., 1.)
            }
        } else {
            0.
        }
    }
}
impl Service<'_> {
    pub(super) fn effective_day(&self, v: &V) -> R<Date> {
        if !v["effective_date"].is_null() {
            return date(&v["effective_date"]);
        }
        // Earlier versions may have a recorded settings event before publication.
        let old=self.one("SELECT json_extract(payload_json,'$.value_json') prefs FROM sync_events WHERE entity_type='settings' AND device_seq<(SELECT min(device_seq) FROM sync_events WHERE entity_type='plan_versions' AND entity_id=?) ORDER BY device_seq DESC LIMIT 1",std::slice::from_ref(&v["id"]))?;
        let tz = parse(&old["prefs"])
            .ok()
            .and_then(|p| zone(&p["timezone"]).ok())
            .unwrap_or(chrono_tz::UTC);
        Ok(tz
            .timestamp_millis_opt(n(&v["published_at_ms"]))
            .single()
            .ok_or(err("DATE"))?
            .date_naive())
    }
    pub(super) fn version_on(&self, day: Date) -> R<V> {
        let anchor=self.one("SELECT plan_version_id id FROM daily_plans WHERE local_date=? ORDER BY revision_no LIMIT 1",&[json!(day)])?;
        if anchor.is_object() {
            return Ok(anchor);
        }
        for v in self.query(
            "SELECT id,published_at_ms,effective_date FROM plan_versions ORDER BY version_no DESC",
            &[],
        )? {
            if self.effective_day(&v)? <= day {
                return Ok(v);
            }
        }
        Ok(V::Null)
    }
    pub(crate) fn progress_tree(&self, as_of: Date) -> R<Vec<V>> {
        let id = &self.series()?["active_version_id"];
        if id.is_null() {
            return Ok(vec![]);
        }
        self.version_scores(id, as_of)
    }
    pub(crate) fn version_scores(&self, id: &V, as_of: Date) -> R<Vec<V>> {
        let version = self.get("plan_versions", id)?;
        let doc = parse(&version["snapshot_json"])?;
        let keys = self.query("SELECT key,row_id FROM plan_keys", &[])?;
        let lookup: HashMap<_, _> = keys.iter().map(|v| (s(&v["key"]), &v["row_id"])).collect();
        let key = |v: &V| lookup.get(s(v)).map(|v| (*v).clone()).unwrap_or(V::Null);
        let mut goals = list(&doc["goals"]).to_vec();
        let mut stages = list(&doc["milestones"]).to_vec();
        let mut metrics = vec![];
        for section in [&mut goals, &mut stages] {
            for g in section {
                g["id"] = key(&g["key"]);
                g["stable_id"] = g["key"].clone();
                g["parent_goal_id"] = key(&g["parent_key"]);
                g["goal_id"] = key(&g["goal_key"]);
                for m in list(&g["metrics"]) {
                    metrics.push((g["id"].clone(), key(&m["key"]), m.clone()));
                }
                g.as_object_mut().unwrap().remove("metrics");
            }
        }
        // Replay partial updates in device sequence order to disambiguate same-ms
        // publications. Later corrections cannot change a superseded version.
        let boundary=self.one("SELECT min(e.device_seq) seq FROM sync_events e JOIN plan_versions v ON v.id=e.entity_id WHERE e.entity_type='plan_versions' AND v.version_no>?",&[version["version_no"].clone()])?;
        let mut history: BTreeMap<String, V> = BTreeMap::new();
        // Seed pre-event observations only when known to predate the boundary.
        // If a later edit exists, use its immutable before image, never today's value.
        let cutoff=self.one("SELECT published_at_ms FROM plan_versions WHERE version_no>? ORDER BY version_no LIMIT 1",std::slice::from_ref(&version["version_no"]))?;
        for row in self.query("SELECT m.*,e.base_revision AS first_base,a.diff_json FROM metric_observations m LEFT JOIN sync_events e ON e.device_seq=(SELECT min(device_seq) FROM sync_events WHERE entity_type='metric_observations' AND entity_id=m.id) LEFT JOIN audit_log a ON a.id=e.event_id WHERE e.base_revision IS NULL OR e.base_revision>0 ORDER BY m.created_at_ms,m.id",&[])?{
            let before=parse(&row["diff_json"]).unwrap_or_default();
            let initial=if before["before"].is_object(){&before["before"]}else{&row};
            if cutoff["published_at_ms"].as_i64().is_none_or(|ms|n(&initial["updated_at_ms"])<ms){
                history.insert(s(&row["id"]).to_owned(),initial.clone());
            }
        }
        for r in self.query("SELECT entity_id,payload_json,device_seq FROM sync_events WHERE entity_type='metric_observations' AND device_seq<coalesce(?,9223372036854775807) ORDER BY device_seq",&[boundary["seq"].clone()])?{
            let v=history.entry(s(&r["entity_id"]).to_owned()).or_insert(json!({}));
            for (k,val) in parse(&r["payload_json"])?.as_object().ok_or(err("FIELDS"))?{v[k]=val.clone();}
            v["id"]=r["entity_id"].clone();v["seq"]=r["device_seq"].clone();
        }
        let superseded: HashSet<_> = history
            .values()
            .filter(|v| {
                v["deleted_at_ms"].is_null() && s(&v["observed_date"]) <= as_of.to_string().as_str()
            })
            .filter_map(|v| v["correction_of"].as_str())
            .collect();
        let mut latest: HashMap<&str, &V> = HashMap::new();
        for v in history.values() {
            if !v["observed_date"].is_string()
                || !v["metric_id"].is_string()
                || superseded.contains(s(&v["id"]))
                || !v["deleted_at_ms"].is_null()
                || date(&v["observed_date"])? > as_of
            {
                continue;
            }
            let slot = latest.entry(s(&v["metric_id"])).or_insert(v);
            if (s(&v["observed_date"]), n(&v["updated_at_ms"]), n(&v["seq"]))
                > (
                    s(&slot["observed_date"]),
                    n(&slot["updated_at_ms"]),
                    n(&slot["seq"]),
                )
            {
                *slot = v;
            }
        }
        let mut totals: HashMap<String, Rollup> = HashMap::new();
        for (owner, id, m) in metrics {
            let obs = latest.get(s(&id)).copied().unwrap_or(&V::Null);
            let weight = n(&m["weight"]).max(1) as f64;
            let rollup = totals.entry(s(&owner).to_owned()).or_default();
            rollup.possible += weight;
            let value = obs["value"].as_f64().and_then(|v| {
                if m["type"] == "checkpoint" {
                    return Some(v);
                }
                let base = m["baseline"].as_f64()?;
                let span = m["target"].as_f64()? - base;
                (span != 0.).then(|| (v - base) / span)
            });
            if let Some(value) = value {
                let source = s(&obs["source"]);
                let identity = if ["assessment:", "study:", "result:", "milestone:"]
                    .iter()
                    .any(|p| source.starts_with(p))
                {
                    source
                } else {
                    s(&obs["id"])
                };
                let contribution = rollup.contributions.entry(identity.to_owned()).or_default();
                contribution.0 += weight;
                contribution.1 += weight * value.clamp(0., 1.);
                contribution.2 += 1;
                rollup.evaluated += weight;
            }
        }
        let mut milestones: HashMap<String, Vec<V>> = HashMap::new();
        for mut m in stages {
            let x = totals.remove(s(&m["id"])).unwrap_or_default();
            let parent = s(&m["goal_id"]).to_owned();
            totals
                .entry(parent.clone())
                .or_default()
                .merge(n(&m["weight"]).max(1) as f64, &x);
            m["value"] = json!(x.value());
            m["coverage"] = json!(x.coverage());
            milestones.entry(parent).or_default().push(m);
        }

        // Dependencies affect readiness only. The ownership tree alone contributes weight.
        let index: HashMap<_, _> = goals
            .iter()
            .enumerate()
            .map(|(i, g)| (s(&g["id"]), i))
            .collect();
        let mut pending = vec![0; goals.len()];
        for g in &goals {
            if let Some(i) = index.get(s(&g["parent_goal_id"])) {
                pending[*i] += 1
            }
        }
        let mut queue: VecDeque<_> = (0..goals.len()).filter(|&i| pending[i] == 0).collect();
        let mut scores = vec![V::Null; goals.len()];
        let mut processed = 0;
        while let Some(i) = queue.pop_front() {
            processed += 1;
            let g = &goals[i];
            let id = s(&g["id"]);
            let x = totals.remove(id).unwrap_or_default();
            let parent = s(&g["parent_goal_id"]);
            if let Some(&p) = index.get(parent) {
                totals
                    .entry(parent.into())
                    .or_default()
                    .merge(n(&g["weight"]).max(1) as f64, &x);
                pending[p] -= 1;
                if pending[p] == 0 {
                    queue.push_back(p)
                }
            }
            scores[i] = json!({"goal":g,"sources":x.contributions.keys().collect::<Vec<_>>(),"value":x.value(),"coverage":x.coverage(),"milestones":milestones.remove(id).unwrap_or_default()});
        }
        check(processed == goals.len(), "CYCLE_DETECTED")?;
        Ok(scores)
    }
    pub(crate) fn archive_version(&self, p: &V) -> R<V> {
        let v = self.get("plan_versions", &p["id"])?;
        let series = self.series()?;
        check(
            p["confirm"] == true && !s(&p["reason"]).trim().is_empty(),
            "CONFIRM",
        )?;
        check(
            series["active_version_id"] != v["id"],
            "CHANGE_REQUEST_REQUIRED",
        )?;
        self.put(
            "plan_archives",
            &V::Null,
            json!({"version_id":v["id"],"reason":p["reason"]}),
            "PlanArchived",
        )
    }
    pub(crate) fn impacts(&self, base: &V, next: &V) -> R<V> {
        let previous = parse(&self.get("plan_versions", base)?["snapshot_json"])?;
        let mut changed = vec![];
        let mut affected = 0;
        let mut projects = vec![];
        let mut affected_dates = vec![];
        if previous["plan"] != next["plan"] {
            changed.push(json!({"section":"plan","change":"modified","before":previous["plan"],"after":next["plan"]}));
        }
        for section in [
            "goals",
            "milestones",
            "areas",
            "seasons",
            "goal_dependencies",
            "periods",
            "resources",
            "knowledge_nodes",
            "knowledge_edges",
            "calendar_events",
            "task_templates",
            "capacity_profiles",
        ] {
            let lookup: HashMap<_, _> = list(&next[section])
                .iter()
                .map(|r| (s(&r["key"]), r))
                .collect();
            let mut old_keys = HashSet::new();
            for item in list(&previous[section]) {
                let key = s(&item["key"]);
                old_keys.insert(key);
                if lookup.get(key).copied() != Some(item) {
                    if section == "goals" {
                        projects.extend(self.query("SELECT p.id,p.title,p.status FROM projects p JOIN goals g ON p.goal_id=g.id WHERE g.stable_id=? AND p.deleted_at_ms IS NULL ORDER BY p.id",&[json!(key)])?);
                        affected+=n(&self.one("SELECT count(*) c FROM tasks t JOIN goals g ON t.goal_id=g.id WHERE g.stable_id=? AND t.deleted_at_ms IS NULL AND t.status NOT IN ('done','cancelled')",&[json!(key)])?["c"]);
                    }
                    if matches!(
                        section,
                        "calendar_events" | "capacity_profiles" | "seasons" | "periods"
                    ) {
                        affected_dates.push(json!({"section":section,"key":key,"before":item,"after":lookup.get(key)}));
                    }
                    changed.push(json!({"section":section,"key":key,"change":if lookup.contains_key(key){"modified"}else{"removed"}}));
                }
            }
            for item in list(&next[section]) {
                if !old_keys.contains(s(&item["key"])) {
                    changed.push(json!({"section":section,"key":item["key"],"change":"added"}));
                }
            }
        }
        Ok(
            json!({"changes":changed,"linked_projects":projects,"affected_dates":affected_dates,"open_tasks_on_changed_goals":affected,"previous_minutes":previous["plan"]["weekly_minutes"],"proposed_minutes":next["plan"]["weekly_minutes"]}),
        )
    }
}
