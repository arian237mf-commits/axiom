use super::*;
use chrono::{LocalResult, NaiveDateTime};
pub(crate) fn stamp(tz: Tz, d: Date, t: Time) -> R<i64> {
    match tz.from_local_datetime(&NaiveDateTime::new(d, t)) {
        LocalResult::Single(dt) | LocalResult::Ambiguous(dt, _) => Ok(dt.timestamp_millis()),
        LocalResult::None => Err(err("DST_GAP")),
    }
}
pub(crate) fn occurs(r: &V, day: Date) -> R<bool> {
    let a = date(&r["start_date"])?;
    if day < a || r["paused"] == 1 || (!r["end_date"].is_null() && day > date(&r["end_date"])?) {
        return Ok(false);
    }
    Ok(match s(&r["frequency"]) {
        "daily" => true,
        "weekly" => day.weekday() == a.weekday(),
        "weekdays" => s(&r["days"])
            .split(',')
            .any(|x| x.trim().parse::<u32>().ok() == Some(day.weekday().num_days_from_sunday())),
        "monthly" => {
            day.day() == a.day()
                || (r["last_day"] == 1
                    && day.day() < a.day()
                    && day.succ_opt().is_some_and(|d| d.day() == 1))
        }
        _ => false,
    })
}
pub type Window = (i64, i64);
fn union(mut xs: Vec<Window>) -> Vec<Window> {
    xs.sort();
    let mut out: Vec<Window> = vec![];
    for (a, b) in xs {
        if a >= b {
            continue;
        }
        if let Some(last) = out.last_mut().filter(|p| p.1 >= a) {
            last.1 = last.1.max(b)
        } else {
            out.push((a, b))
        }
    }
    out
}
pub fn free(windows: Vec<Window>, fixed: Vec<Window>) -> Vec<Window> {
    let mut w = union(windows);
    for (x, y) in union(fixed) {
        w = w
            .into_iter()
            .flat_map(|(a, b)| [(a, b.min(x)), (a.max(y), b)])
            .filter(|(a, b)| b > a)
            .collect()
    }
    w
}
#[derive(Clone, Debug)]
pub struct Candidate {
    pub id: String,
    pub title: String,
    pub review: bool,
    pub minutes: Option<i64>,
    pub due: Option<Date>,
    pub cutoff: Option<i64>,
    pub fixed: bool,
    pub created: i64,
    pub factors: [f64; 5],
    pub blocked: Option<String>,
}
#[derive(serde::Serialize, Debug)]
pub struct Block {
    pub id: String,
    pub title: String,
    pub review: bool,
    pub estimate: i64,
    pub start: i64,
    pub end: i64,
    pub score: f64,
    pub factors: [f64; 5],
    pub uncertain: bool,
}
#[derive(Default, serde::Serialize, Debug)]
pub struct Proposal {
    pub fingerprint: String,
    pub blocks: Vec<Block>,
    pub conflicts: Vec<String>,
    pub unscheduled: Vec<(String, String)>,
    pub total: i64,
    pub capacity: i64,
    pub windows: Vec<Window>,
    pub revision: i64,
}
pub fn propose(
    day: Date,
    mut windows: Vec<Window>,
    cap: i64,
    weights: [f64; 5],
    mut tasks: Vec<Candidate>,
) -> Proposal {
    let score = |c: &Candidate| {
        c.factors
            .iter()
            .zip(weights)
            .map(|(v, w)| v * w)
            .sum::<f64>()
    };
    tasks.sort_by(|a, b| {
        b.fixed
            .cmp(&a.fixed)
            .then(score(b).total_cmp(&score(a)))
            .then(a.due.unwrap_or(Date::MAX).cmp(&b.due.unwrap_or(Date::MAX)))
            .then(a.created.cmp(&b.created))
            .then(a.id.cmp(&b.id))
    });
    let mut p = Proposal {
        capacity: cap,
        windows: windows.clone(),
        ..Default::default()
    };
    for t in tasks {
        let m = t.minutes.unwrap_or(if t.review { 3 } else { 25 });
        let deadline = t.cutoff.unwrap_or(i64::MAX);
        let slot = windows
            .iter_mut()
            .find(|(a, b)| *a + m <= (*b).min(deadline) && m + p.total <= cap);
        if slot.is_none() || t.blocked.is_some() {
            if t.fixed || t.due.is_some_and(|x| x <= day) {
                p.conflicts.push(t.title.clone())
            }
            p.unscheduled
                .push((t.title, t.blocked.unwrap_or("split".into())));
            continue;
        }
        let w = slot.unwrap();
        let start = w.0;
        w.0 += m;
        p.total += m;
        let points = score(&t);
        p.blocks.push(Block {
            id: t.id,
            title: t.title,
            review: t.review,
            estimate: m,
            start,
            end: w.0,
            score: points,
            factors: t.factors,
            uncertain: t.minutes.is_none() && !t.review,
        });
    }
    p
}
