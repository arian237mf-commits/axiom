use super::*;
use std::collections::VecDeque;
#[derive(Default, Clone, Copy)]
struct Rollup {
    possible: f64,
    evaluated: f64,
    earned: f64,
}
impl Rollup {
    fn add(&mut self, weight: f64, value: Option<f64>, coverage: f64) {
        self.possible += weight;
        if let Some(value) = value {
            self.evaluated += weight * coverage;
            self.earned += weight * coverage * value.clamp(0., 1.);
        }
    }
    fn value(self) -> Option<f64> {
        (self.evaluated > 0.).then(|| self.earned / self.evaluated)
    }
    fn coverage(self) -> f64 {
        if self.possible > 0. {
            self.evaluated / self.possible
        } else {
            0.
        }
    }
}
impl Service<'_> {
    pub(crate) fn progress_tree(&self, as_of: Date) -> R<Vec<V>> {
        let goals=self.query("SELECT id,title,stable_id,parent_goal_id,weight,due_date,why FROM goals WHERE deleted_at_ms IS NULL ORDER BY sort_order,id",&[])?;
        let mut totals: HashMap<String, Rollup> = HashMap::new();
        let metrics=self.query("SELECT m.*,(SELECT value FROM metric_observations o WHERE o.metric_id=m.id AND o.deleted_at_ms IS NULL AND o.observed_date<=? ORDER BY o.observed_date DESC,o.created_at_ms DESC,o.rowid DESC LIMIT 1) current FROM goal_metrics m WHERE m.deleted_at_ms IS NULL ORDER BY m.id",&[json!(as_of)])?;
        for m in metrics {
            let owner = m["goal_id"].as_str().unwrap_or(s(&m["milestone_id"]));
            let value = m["current"].as_f64().and_then(|v| {
                if m["type"] == "checkpoint" {
                    return Some(v);
                }
                let base = m["baseline"].as_f64()?;
                let span = m["target"].as_f64()? - base;
                (span != 0.).then(|| (v - base) / span)
            });
            totals.entry(owner.to_string()).or_default().add(
                n(&m["weight"]).max(1) as f64,
                value,
                1.,
            );
        }
        let mut milestones: HashMap<String, Vec<V>> = HashMap::new();
        for mut m in self.query("SELECT id,title,goal_id,weight,due_date,evidence_required FROM milestones WHERE deleted_at_ms IS NULL ORDER BY due_date,id",&[])?{
   let x=totals.remove(s(&m["id"])).unwrap_or_default();
   let key=s(&m["goal_id"]).to_owned();
   totals.entry(key.clone()).or_default().add(n(&m["weight"]).max(1) as f64,x.value(),x.coverage());
   m["value"]=json!(x.value()); m["coverage"]=json!(x.coverage());
   milestones.entry(key).or_default().push(m);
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
                totals.entry(parent.into()).or_default().add(
                    n(&g["weight"]).max(1) as f64,
                    x.value(),
                    x.coverage(),
                );
                pending[p] -= 1;
                if pending[p] == 0 {
                    queue.push_back(p)
                }
            }
            scores[i] = json!({"goal":g,"value":x.value(),"coverage":x.coverage(),"milestones":milestones.remove(id).unwrap_or_default()});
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
        for section in [
            "goals",
            "milestones",
            "areas",
            "seasons",
            "goal_dependencies",
            "periods",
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
                        affected+=n(&self.one("SELECT count(*) c FROM tasks t JOIN goals g ON t.goal_id=g.id WHERE g.stable_id=? AND t.deleted_at_ms IS NULL AND t.status NOT IN ('done','cancelled')",&[json!(key)])?["c"]);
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
            json!({"changes":changed,"open_tasks_on_changed_goals":affected,"previous_minutes":previous["plan"]["weekly_minutes"],"proposed_minutes":next["plan"]["weekly_minutes"]}),
        )
    }
}
