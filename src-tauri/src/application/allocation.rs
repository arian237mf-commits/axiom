use super::*;
use std::collections::BTreeMap;
type Shares = BTreeMap<String, i64>;

fn mean(mut sums: Shares, days: i64) -> Shares {
    if sums.values().sum::<i64>() != days * 10000 {
        return Shares::new();
    }
    let mut remainder = Vec::new();
    for (key, value) in &mut sums {
        remainder.push((std::cmp::Reverse(*value % days), key.clone()));
        *value /= days;
    }
    remainder.sort();
    let missing = 10000 - sums.values().sum::<i64>();
    for (_, k) in remainder.into_iter().take(missing as usize) {
        *sums.entry(k).or_default() += 1;
    }
    sums
}
impl Service<'_> {
    pub(super) fn check_shares(&self, id: &V, data: &V) -> R<()> {
        let map: Shares = serde_json::from_value(parse(&data["shares_json"])?)?;
        check(
            map.values().all(|x| (0..=10000).contains(x)) && map.values().sum::<i64>() == 10000,
            "WEIGHTS",
        )?;
        for key in map.keys() {
            self.get("life_areas", &json!(key))?;
        }
        check(self.one("SELECT id FROM allocation_exceptions WHERE id<>? AND deleted_at_ms IS NULL AND start_date<=? AND end_date>=? LIMIT 1",&[json!(s(id)),data["end_date"].clone(),data["start_date"].clone()])?.is_null(),"OVERLAP")
    }
    // The first accepted plan anchors a day, even if a later edit replaces its workload.
    pub(super) fn allocation(&self, start: Date, end: Date, rows: Vec<V>, days: i64) -> R<V> {
        let range = [json!(start), json!(end)];
        let mut areas: BTreeMap<String, V> =
            rows.into_iter().map(|r| (s(&r["id"]).into(), r)).collect();
        let changes=self.query("SELECT title,reason,start_date,end_date,shares_json FROM allocation_exceptions WHERE deleted_at_ms IS NULL AND start_date<=?2 AND end_date>=?1 ORDER BY start_date",&range)?;
        let mut overrides = Vec::new();
        for v in &changes {
            overrides.push((
                date(&v["start_date"])?,
                date(&v["end_date"])?,
                serde_json::from_value::<Shares>(parse(&v["shares_json"])?)?,
            ));
        }
        let pinned=self.query("SELECT local_date,plan_version_id FROM daily_plans WHERE local_date BETWEEN ? AND ? AND revision_no=1",&range)?;
        let anchors: BTreeMap<_, _> = pinned
            .iter()
            .map(|r| (s(&r["local_date"]), s(&r["plan_version_id"])))
            .collect();
        let mut history: BTreeMap<String, Shares> = BTreeMap::new();
        let mut published = BTreeMap::new();
        // Older observations can be compared to an explicitly labelled
        // reference. A second publication on the first day must not move it.
        let mut reference = None;
        for r in self.query("SELECT v.id,v.published_at_ms,v.effective_date,k.row_id area,json_extract(j.value,'$.allocation_bp') bp FROM plan_versions v JOIN json_each(v.snapshot_json,'$.areas') j JOIN plan_keys k ON k.key=json_extract(j.value,'$.key') AND k.kind='life_areas' ORDER BY v.version_no",&[])?{
       let ver=s(&r["id"]).to_owned();
       reference.get_or_insert_with(||ver.clone());
       let d=self.effective_day(&r)?;
       published.insert(d,ver.clone());
       history.entry(ver).or_default().insert(s(&r["area"]).into(),n(&r["bp"]));
    }
        let targets: Shares = areas
            .iter()
            .map(|(k, v)| (k.clone(), n(&v["target"])))
            .collect();
        let mut sums = [Shares::new(), Shares::new()];
        let count = (end - start).num_days() + 1;
        let mut fallback = 0;
        for i in 0..count {
            let day = start + Duration::days(i);
            let version = anchors
                .get(day.to_string().as_str())
                .copied()
                .or_else(|| published.range(..=day).next_back().map(|(_, k)| k.as_str()));
            let base = version.and_then(|v| history.get(v)).unwrap_or_else(|| {
                fallback += 1;
                reference
                    .as_ref()
                    .and_then(|v| history.get(v))
                    .unwrap_or(&targets)
            });
            let adjusted = overrides
                .iter()
                .find(|(a, b, _)| *a <= day && day <= *b)
                .map(|(_, _, v)| v)
                .unwrap_or(base);
            for (dest, source) in sums.iter_mut().zip([base, adjusted]) {
                for (key, value) in source {
                    *dest.entry(key.clone()).or_default() += value;
                }
            }
        }
        let [base, adjusted] = sums.map(|v| mean(v, count));
        for k in base.keys().chain(adjusted.keys()) {
            if !areas.contains_key(k) {
                let row = self.one(
                    "SELECT id,title,0 seconds FROM life_areas WHERE id=?",
                    &[json!(k)],
                )?;
                if row.is_object() {
                    areas.insert(k.clone(), row);
                }
            }
        }
        let distribution = |target: &Shares| {
            let rows = areas
                .iter()
                .map(|(key, row)| {
                    let mut r = row.clone();
                    r["target"] = json!(target.get(key).copied().unwrap_or(0));
                    r
                })
                .collect();
            engines::metrics::distribution(
                rows,
                self.settings["sample_minutes"]
                    .as_i64()
                    .unwrap_or(120)
                    .clamp(0, 100000),
                days,
                self.settings["sample_days"].as_i64().unwrap_or(3),
            )
        };
        let mut result = distribution(&base);
        result["reference_days"] = json!(fallback);
        if fallback > 0 {
            result["reference_version"] = json!(reference);
        }
        if !changes.is_empty() {
            result["adjusted"] = distribution(&adjusted);
            result["adjustments"] = json!(changes);
        }
        Ok(result)
    }
}
