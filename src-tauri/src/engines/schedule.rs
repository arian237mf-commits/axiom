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
    pub strategy: &'static str,
    pub expansions: usize,
    pub conditional: Vec<(String, String)>,
    pub rejected: Vec<(String, String)>,
    pub stretch: Option<String>,
    pub committed_minutes: i64,
    pub continuing_from: Option<String>,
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
        strategy: "first-fit",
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
        if slot.is_none()
            || t.blocked.is_some()
            || m <= 0
            || (t.fixed && t.due.is_some_and(|d| d < day))
        {
            p.rejected.push((
                t.id.clone(),
                t.blocked.clone().unwrap_or_else(|| {
                    if t.fixed
                        || t.cutoff.is_some()
                            && windows.iter().all(|(a, b)| a + m > (*b).min(deadline))
                    {
                        "deadline".into()
                    } else {
                        "capacity".into()
                    }
                }),
            ));
            if t.fixed || t.due.is_some_and(|x| x <= day) {
                p.conflicts.push(t.title.clone())
            }
            p.unscheduled.push((
                t.title,
                t.blocked.unwrap_or_else(|| {
                    if t.fixed || t.cutoff.is_some() {
                        "deadline".into()
                    } else if cap == 0 {
                        "capacity".into()
                    } else {
                        "split".into()
                    }
                }),
            ));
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
    // First-fit may fill an earlier gap after reserving a later block.
    // Execution and recommendation order must follow the actual clock.
    p.blocks.sort_by_key(|b| b.start);
    p
}

// Integer tie breakers keep identical input stable across platforms. No clock
// deadline or randomized hash iteration can change a preview during acceptance.
#[derive(Default, Clone)]
struct State {
    free: Vec<Window>,
    selected: Vec<(usize, usize)>,
    rank: (usize, usize, i64, i64),
}
fn benefit(task: &Candidate, day: Date, weights: [f64; 5]) -> (usize, usize, i64) {
    let points = task
        .factors
        .iter()
        .zip(weights)
        .map(|(x, y)| x * y)
        .sum::<f64>();
    (
        usize::from(task.fixed),
        usize::from(task.due.is_some_and(|d| d <= day) && !task.review),
        (points * 10000.).round() as i64,
    )
}
/// Explore skip and placement in each gap. Retain a bounded frontier,
/// compare the result to the incumbent and leave the tail to first-fit.
pub fn optimize(
    day: Date,
    windows: Vec<Window>,
    cap: i64,
    weights: [f64; 5],
    mut jobs: Vec<Candidate>,
) -> Proposal {
    if jobs.len() > 512 || cap == 0 || windows.len() > 16 {
        let mut p = propose(day, windows, cap, weights, jobs);
        p.strategy = "bounded-fallback";
        return p;
    }
    let mut base = propose(day, windows.clone(), cap, weights, jobs.clone());
    jobs.sort_by_key(|c| {
        (
            !c.fixed,
            c.cutoff.unwrap_or(i64::MAX),
            c.due.unwrap_or(Date::MAX),
            std::cmp::Reverse(benefit(c, day, weights).2),
            c.created,
            c.id.clone(),
        )
    });
    let mut frontier = vec![State {
        free: windows.clone(),
        ..State::default()
    }];
    let mut visits = 0;
    for (i, t) in jobs.iter().enumerate().take(24) {
        if t.blocked.is_some() || t.fixed && t.due.is_some_and(|d| d < day) {
            continue;
        }
        let m = t.minutes.unwrap_or(if t.review { 3 } else { 25 });
        if m <= 0 {
            continue;
        }
        let (fixed, due, score) = benefit(t, day, weights);
        let mut next = vec![];
        for state in frontier {
            for (j, &(start, end)) in state.free.iter().enumerate() {
                visits += 1;
                if start + m > end.min(t.cutoff.unwrap_or(i64::MAX)) || state.rank.3 + m > cap {
                    continue;
                }
                let mut branch = state.clone();
                branch.rank.0 += fixed;
                branch.rank.1 += due;
                branch.rank.2 += score;
                branch.rank.3 += m;
                branch.free[j].0 += m;
                branch.selected.push((i, j));
                next.push(branch);
            }
            next.push(state);
        }
        next.sort_by_key(|x| std::cmp::Reverse(x.rank));
        next.dedup_by(|a, b| a.free == b.free && a.rank == b.rank);
        next.truncate(24);
        frontier = next;
    }
    let best = &frontier[0];
    let mut gaps = windows.clone();
    let mut chosen = vec![];
    for &(i, j) in &best.selected {
        let mut block = propose(day, vec![gaps[j]], cap, weights, vec![jobs[i].clone()]);
        gaps[j].0 += block.total;
        chosen.append(&mut block.blocks);
    }
    let selected: std::collections::HashSet<_> = chosen.iter().map(|b| b.id.as_str()).collect();
    let mut alternative = propose(
        day,
        gaps,
        cap - best.rank.3,
        weights,
        jobs.iter()
            .filter(|t| !selected.contains(t.id.as_str()))
            .cloned()
            .collect(),
    );
    alternative.blocks.extend(chosen);
    alternative.blocks.sort_by_key(|b| b.start);
    alternative.windows = windows;
    alternative.capacity = cap;
    alternative.total += best.rank.3;
    let value = |p: &Proposal| {
        let ids: std::collections::HashSet<_> = p.blocks.iter().map(|b| b.id.as_str()).collect();
        jobs.iter()
            .filter(|t| ids.contains(t.id.as_str()))
            .map(|t| benefit(t, day, weights))
            .fold((0, 0, 0, p.total), |(a, b, c, m), (x, y, z)| {
                (a + x, b + y, c + z, m)
            })
    };
    let p = if value(&alternative) > value(&base) {
        alternative.strategy = "beam";
        &mut alternative
    } else {
        base.strategy = "incumbent";
        &mut base
    };
    p.expansions = visits;
    std::mem::take(p)
}
