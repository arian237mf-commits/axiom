use super::*;
use std::collections::BTreeMap;
pub fn drift(planned: &[i64], actual: &[i64]) -> Option<f64> {
    if planned.iter().any(|v| !(0..=10000).contains(v)) || actual.iter().any(|v| *v < 0) {
        return None;
    }
    let total = actual.iter().try_fold(0i64, |a, b| a.checked_add(*b))?;
    if total == 0 || planned.iter().sum::<i64>() != 10000 || planned.len() != actual.len() {
        return None;
    }
    Some(
        planned
            .iter()
            .zip(actual)
            .map(|(p, a)| (*p as f64 / 10000. - *a as f64 / total as f64).abs())
            .sum::<f64>()
            * 0.5,
    )
}
pub(crate) fn distribution(rows: Vec<V>, minutes: i64, days: i64, days_required: i64) -> V {
    let mut areas = BTreeMap::new();
    for r in rows {
        areas.insert(s(&r["id"]).to_string(), r);
    }
    let plan: Vec<_> = areas.values().map(|r| n(&r["target"])).collect();
    let actual: Vec<_> = areas.values().map(|r| n(&r["seconds"])).collect();
    let total: i64 = actual.iter().sum();
    let d = drift(&plan, &actual);
    json!({"areas":areas,"seconds":total,"days":days,"drift":d,"status":if d.is_none(){"unknown"}else if total<minutes*60||days<days_required{"insufficient"}else{"measured"}})
}
