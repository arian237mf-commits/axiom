use super::*;
pub(crate) fn dag(pairs: &[(String, String)]) -> R<()> {
    let mut indegree = HashMap::new();
    let mut links = HashMap::<&str, Vec<&str>>::new();
    for (a, b) in pairs {
        links.entry(a).or_default().push(b);
        indegree.entry(a).or_insert(0);
        *indegree.entry(b).or_insert(0) += 1;
    }
    let mut ready: Vec<&str> = indegree
        .iter()
        .filter(|x| *x.1 == 0)
        .map(|x| x.0.as_str())
        .collect();
    while let Some(k) = ready.pop() {
        for child in links.get(k).into_iter().flatten() {
            let count = indegree.get_mut(&child.to_string()).unwrap();
            *count -= 1;
            if *count == 0 {
                ready.push(child)
            }
        }
    }
    if let Some((start, _)) = indegree.iter().find(|x| *x.1 > 0) {
        let mut path = vec![start.as_str()];
        let mut seen = HashMap::new();
        let mut cursor = start.as_str();
        loop {
            if let Some(i) = seen.insert(cursor, path.len() - 1) {
                path.reverse();
                return Err(detail("CYCLE_DETECTED", path[..path.len() - i].join(" → ")));
            }
            cursor = pairs
                .iter()
                .find(|(a, b)| b == cursor && indegree[a] > 0)
                .unwrap()
                .0
                .as_str();
            path.push(cursor);
        }
    }
    Ok(())
}
pub fn progress(values: &[(f64, Option<f64>)]) -> (Option<f64>, f64) {
    let mut total = 0.;
    let mut known = 0.;
    let mut score = 0.;
    for (w, p) in values {
        total += w;
        if let Some(v) = p {
            score += w * v.clamp(0., 1.);
            known += w
        }
    }
    (
        (known > 0.).then(|| score / known),
        if total > 0. { known / total } else { 0. },
    )
}
