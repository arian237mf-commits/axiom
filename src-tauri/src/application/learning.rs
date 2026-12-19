use super::*;
use engines::schedule::stamp;
const DEFAULTS: [i64; 8] = [1, 3, 7, 14, 30, 60, 90, 180];
pub(super) fn intervals(settings: &V) -> R<[i64; 8]> {
    if settings["review_days"].is_null() {
        return Ok(DEFAULTS);
    }
    let mut values = [0; 8];
    let mut parts = s(&settings["review_days"]).split([',', '،']);
    let mut prior = 0;
    for v in &mut values {
        *v = parts
            .next()
            .and_then(|p| p.trim().parse().ok())
            .ok_or(err("SETTINGS"))?;
        check(*v > prior && *v <= 3650, "SETTINGS")?;
        prior = *v;
    }
    check(parts.next().is_none(), "SETTINGS")?;
    Ok(values)
}
fn review(stage: usize, outcome: &str, days: [i64; 8]) -> R<(usize, i64)> {
    check(stage < 8, "STAGE")?;
    Ok(match outcome {
        "again" => (0, 1),
        "hard" => (stage.saturating_sub(1), days[stage.saturating_sub(1)]),
        "good" => ((stage + 1).min(7), days[stage]),
        "easy" => ((stage + 2).min(7), days[(stage + 1).min(7)]),
        _ => return Err(err("GRADE")),
    })
}
impl Service<'_> {
    pub(crate) fn grade(&self, p: &V) -> R<V> {
        let id = &p["id"];
        let item = self.get("review_items", id)?;
        check(
            item["active"] != 0 && date(&item["due_date"])? <= self.today,
            "NOT_DUE",
        )?;
        check(self.review_allowance(self.today)? > 0, "REVIEW_LIMIT")?;
        if !item["flashcard_id"].is_null() {
            let lang = &self.get("flashcards", &item["flashcard_id"])?["language_id"];
            if !lang.is_null() {
                check(self.get("languages", lang)?["active"] != 0, "NOT_DUE")?;
            }
            check(
                self.get("flashcards", &item["flashcard_id"])?["active"] != 0,
                "NOT_DUE",
            )?;
        }
        let policy = intervals(&self.settings)?;
        let (next, days) = review(n(&item["stage"]) as usize, s(&p["outcome"]), policy)?;
        let version = if policy == DEFAULTS {
            1
        } else {
            let serialized = json!(json!(policy).to_string());
            let sql = "SELECT rowid+1 version FROM review_policies WHERE days=?";
            if self.one(sql, std::slice::from_ref(&serialized))?.is_null() {
                self.put(
                    "review_policies",
                    &V::Null,
                    json!({"days":serialized}),
                    "ReviewPolicyRecorded",
                )?;
            }
            n(&self.one(sql, &[serialized])?["version"])
        };
        let due = self.today + Duration::days(days);
        self.put(
            "review_items",
            id,
            json!({"stage":next,"due_date":due,"policy_version":version}),
            "Rescheduled",
        )?;
        let card = self.one(
            "SELECT skill_id,language_id FROM flashcards WHERE id=?",
            std::slice::from_ref(&item["flashcard_id"]),
        )?;
        self.put("review_logs",&V::Null,json!({"skill_id":card["skill_id"],"language_id":card["language_id"],"review_item_id":id,"outcome":p["outcome"],"stage_before":item["stage"],"stage_after":next,"due_before":item["due_date"],"due_after":due,"reviewed_at_ms":self.now,"policy_json":json!(policy).to_string(),"local_date":self.today,"request_id":self.req,"session_id":p["session_id"]}),"ReviewSubmitted")
    }
    pub(crate) fn check_session(&self, start: i64, end: i64, id: &V) -> R<()> {
        check(start < end && end <= self.now, "FUTURE")?;
        check(self.one("SELECT id FROM study_sessions WHERE deleted_at_ms IS NULL AND start_at_ms<? AND end_at_ms>? AND id<>? LIMIT 1",&[json!(end),json!(start),json!(s(id))])?.is_null(),"OVERLAP")
    }
    pub(crate) fn learning(&self, t: &str, id: &V, d: &mut V, old: &V, event: &mut &str) -> R<()> {
        let mut r = old.clone();
        for (k, v) in d.as_object().unwrap() {
            r[k] = v.clone();
        }
        match t {
            "knowledge_nodes" | "knowledge_edges" => *event = "KnowledgeChanged",
            "language_records" => {
                check(date(&r["local_date"])? <= self.today, "FUTURE")?;
                if !r["skill_id"].is_null() {
                    check(
                        self.get("language_skills", &r["skill_id"])?["language_id"]
                            == r["language_id"],
                        "LANGUAGE",
                    )?;
                }
                *event = "LanguagePractice";
            }
            "language_skills" if !id.is_null() && old["language_id"] != r["language_id"] => {
                check(self.one("SELECT 1 found FROM language_records WHERE skill_id=?1 UNION ALL SELECT 1 FROM assessments WHERE language_skill_id=?1 LIMIT 1",std::slice::from_ref(id))?.is_null(),"LANGUAGE")?;
            }
            "resources" => {
                if !r["uri"].is_null() {
                    plans::valid_uri(&r["uri"])?
                }
            }
            "study_sessions" => {
                if !old["focus_session_id"].is_null() {
                    for k in ["local_date", "start", "duration_seconds", "timezone"] {
                        check(r[k] == old[k], "FOCUS_TIME")?;
                    }
                } else {
                    let tz = if r["timezone"].is_null() {
                        self.tz
                    } else {
                        zone(&r["timezone"])?
                    };
                    let start = stamp(tz, date(&r["local_date"])?, time(&r["start"])?)?;
                    let duration = n(&r["duration_seconds"]);
                    check((1..=86400).contains(&duration), "DURATION")?;
                    let end = start + duration * 1000;
                    self.check_session(start, end, id)?;
                    d["timezone"] = json!(tz.to_string());
                    d["start_at_ms"] = json!(start);
                    d["end_at_ms"] = json!(end);
                }
                if !r["resource_id"].is_null() && !r["bookmark"].is_null() {
                    self.put(
                        "resources",
                        &r["resource_id"],
                        json!({"bookmark":r["bookmark"]}),
                        "BookmarkUpdated",
                    )?;
                }
                *event = if id.is_null() {
                    "StudySessionFinished"
                } else {
                    "StudySessionCorrected"
                };
            }
            "assessments" => {
                check(
                    date(&r["assessed_date"])? <= self.today
                        && r["max_score"].is_null() == r["raw_score"].is_null(),
                    "ASSESSMENT",
                )?;
                if !id.is_null() {
                    check(self.one("SELECT id FROM mastery_evidence WHERE assessment_id=? AND verified=1 AND deleted_at_ms IS NULL AND (node_id IS NOT ? OR effective_date<?) LIMIT 1",&[id.clone(),r["node_id"].clone(),r["assessed_date"].clone()])?.is_null(),"EVIDENCE")?;
                }
                *event = "AssessmentRecorded";
            }
            "mastery_evidence" => {
                check(date(&r["effective_date"])? <= self.today, "FUTURE")?;
                if r["verified"] == 1 {
                    let assessment = self.get("assessments", &r["assessment_id"])?;
                    check(
                        assessment["node_id"] == r["node_id"]
                            && date(&assessment["assessed_date"])? <= date(&r["effective_date"])?,
                        "EVIDENCE",
                    )?;
                }
            }
            "review_items" if !id.is_null() => {
                check(old["flashcard_id"] == r["flashcard_id"], "CARD_LINK")?;
            }
            "review_items" if id.is_null() => {
                if r["flashcard_id"].is_string() {
                    check(self.one("SELECT id FROM review_items WHERE flashcard_id=? AND deleted_at_ms IS NULL",std::slice::from_ref(&r["flashcard_id"]))?.is_null(),"CARD_DUPLICATE")?;
                }
                d["stage"] = json!(0);
                d["policy_version"] = json!(1);
            }
            _ => {}
        }
        Ok(())
    }
    pub(crate) fn review_allowance(&self, day: Date) -> R<i64> {
        let cap = self.settings["review_limit"]
            .as_i64()
            .unwrap_or(20)
            .clamp(1, 200);
        let row = self.one(
            "SELECT count(*) n FROM review_logs WHERE local_date=?",
            &[json!(day)],
        )?;
        Ok((cap - n(&row["n"])).max(0))
    }
    pub(crate) fn due_count(&self) -> R<i64> {
        Ok(n(&self.one("SELECT count(*) total FROM review_items r LEFT JOIN flashcards f ON r.flashcard_id=f.id LEFT JOIN knowledge_nodes k ON r.node_id=k.id LEFT JOIN problem_records p ON r.problem_id=p.id LEFT JOIN languages l ON l.id=f.language_id
        WHERE r.deleted_at_ms IS NULL AND r.due_date<=? AND r.active IS NOT 0 AND f.deleted_at_ms IS NULL AND f.active IS NOT 0 AND l.deleted_at_ms IS NULL AND l.active IS NOT 0 AND k.deleted_at_ms IS NULL AND p.deleted_at_ms IS NULL",&[json!(self.today)])?["total"]))
    }
    pub(crate) fn queue(&self) -> R<Vec<V>> {
        self.query("SELECT r.*,coalesce(f.front,k.title,p.title,r.front) question,coalesce(f.back,k.description_md,p.solution_md,r.back) answer
 FROM review_items r LEFT JOIN flashcards f ON r.flashcard_id=f.id LEFT JOIN knowledge_nodes k ON r.node_id=k.id LEFT JOIN problem_records p ON r.problem_id=p.id
 WHERE r.deleted_at_ms IS NULL AND r.due_date<=? AND r.active IS NOT 0 AND f.deleted_at_ms IS NULL AND f.active IS NOT 0 AND (f.language_id IS NULL OR EXISTS(SELECT 1 FROM languages l WHERE l.id=f.language_id AND l.active IS NOT 0 AND l.deleted_at_ms IS NULL)) AND k.deleted_at_ms IS NULL AND p.deleted_at_ms IS NULL
 ORDER BY r.due_date,r.priority DESC,r.id LIMIT ?",&[json!(self.today),json!(self.review_allowance(self.today)?)])
    }
    pub(crate) fn path_for(&self, id: &V) -> R<V> {
        self.get("knowledge_nodes", id)?;
        let path=self.query("WITH RECURSIVE path(id,required) AS (
        SELECT from_node_id,coalesce(required_level,3) FROM knowledge_edges WHERE to_node_id=? AND edge_type='prerequisite' AND deleted_at_ms IS NULL
        UNION SELECT e.from_node_id,coalesce(e.required_level,3) FROM knowledge_edges e JOIN path p ON e.to_node_id=p.id WHERE e.edge_type='prerequisite' AND e.deleted_at_ms IS NULL)
        SELECT k.id,k.title,max(p.required) required,(SELECT m.claimed_level FROM mastery_evidence m JOIN assessments a ON a.id=m.assessment_id AND a.node_id=m.node_id AND a.deleted_at_ms IS NULL WHERE m.node_id=k.id AND m.verified=1 AND m.deleted_at_ms IS NULL ORDER BY m.effective_date DESC,m.created_at_ms DESC,m.rowid DESC LIMIT 1) level
        FROM path p JOIN knowledge_nodes k ON k.id=p.id AND k.deleted_at_ms IS NULL GROUP BY k.id ORDER BY k.title,k.id",std::slice::from_ref(id))?;
        let history=self.query("SELECT e.effective_date,e.claimed_level,e.verified,e.notes,a.title,a.result FROM mastery_evidence e LEFT JOIN assessments a ON a.id=e.assessment_id AND a.deleted_at_ms IS NULL WHERE e.node_id=? AND e.deleted_at_ms IS NULL ORDER BY e.effective_date DESC,e.created_at_ms DESC,e.id",std::slice::from_ref(id))?;
        let edges=self.query("WITH RECURSIVE upstream(id) AS (SELECT ? UNION SELECT e.from_node_id FROM knowledge_edges e JOIN upstream u ON u.id=e.to_node_id WHERE e.edge_type='prerequisite' AND e.deleted_at_ms IS NULL) SELECT e.id,e.from_node_id,e.to_node_id,e.hard,e.required_level,e.override_reason FROM knowledge_edges e WHERE e.deleted_at_ms IS NULL AND e.edge_type='prerequisite' AND e.to_node_id IN upstream ORDER BY e.id",std::slice::from_ref(id))?;
        let missing: HashSet<_> = path
            .iter()
            .filter(|r| r["level"].as_i64().unwrap_or(-1) < n(&r["required"]))
            .map(|r| s(&r["id"]))
            .collect();
        // Propagate every unresolved ancestor, including through a node
        // whose own assessment is sufficient. Branches can rejoin in a DAG.
        let mut degree: HashMap<_, usize> = path.iter().map(|r| (s(&r["id"]), 0)).collect();
        let mut children: HashMap<_, Vec<_>> = HashMap::new();
        let mut blocked = HashSet::new();
        for e in &edges {
            let a = s(&e["from_node_id"]);
            let b = s(&e["to_node_id"]);
            if !degree.contains_key(b) {
                continue;
            }
            if !degree.contains_key(a) {
                blocked.insert(b);
                continue;
            }
            children.entry(a).or_default().push(b);
            *degree.get_mut(b).unwrap() += 1;
        }
        let mut roots: std::collections::BTreeSet<_> = degree
            .iter()
            .filter_map(|(&k, &d)| (d == 0).then_some(k))
            .collect();
        let mut rank = HashMap::new();
        while let Some(a) = roots.pop_first() {
            rank.insert(a, rank.len());
            for &b in children.get(a).into_iter().flatten() {
                if blocked.contains(a) || missing.contains(a) {
                    blocked.insert(b);
                }
                let count = degree.get_mut(b).unwrap();
                *count -= 1;
                if *count == 0 {
                    roots.insert(b);
                }
            }
        }
        check(rank.len() == path.len(), "CYCLE_DETECTED")?;
        let mut ordered = path.iter().collect::<Vec<_>>();
        ordered.sort_by_key(|r| rank[s(&r["id"])]);
        let next = ordered
            .iter()
            .filter(|r| missing.contains(s(&r["id"])) && !blocked.contains(s(&r["id"])))
            .collect::<Vec<_>>();
        Ok(json!({"path":path,"ordered":ordered,"history":history,"edges":edges,"next":next}))
    }
    pub(crate) fn graph_export(&self, include_references: bool) -> R<V> {
        let mut nodes = self.query(
            "SELECT * FROM knowledge_nodes WHERE deleted_at_ms IS NULL ORDER BY id",
            &[],
        )?;
        let mut edges=self.query("SELECT e.* FROM knowledge_edges e JOIN knowledge_nodes a ON a.id=e.from_node_id JOIN knowledge_nodes b ON b.id=e.to_node_id WHERE e.deleted_at_ms IS NULL AND a.deleted_at_ms IS NULL AND b.deleted_at_ms IS NULL ORDER BY e.id",&[])?;
        let mut bindings = vec![];
        if include_references {
            // Never emit local resource IDs, paths, URIs, or attachment data.
            // Distinct objects may have identical titles, so group by identity
            // before assigning portable labels in the deterministic export order.
            for (field, table) in [("area_id", "life_areas"), ("resource_id", "resources")] {
                let titles = self.query(
                    &format!(
                        "SELECT id,title FROM {table} WHERE deleted_at_ms IS NULL ORDER BY id"
                    ),
                    &[],
                )?;
                let mut keys = std::collections::BTreeMap::<&str, Vec<&V>>::new();
                for node in &nodes {
                    if let Some(id) = node[field].as_str() {
                        keys.entry(id).or_default().push(&node["id"]);
                    }
                }
                for row in titles {
                    if let Some(ids) = keys.get(s(&row["id"])) {
                        bindings.push(json!({"field":field,"title":row["title"],"nodes":ids}));
                    }
                }
            }
        }

        for (table, items) in [
            ("knowledge_nodes", &mut nodes),
            ("knowledge_edges", &mut edges),
        ] {
            for r in items {
                if table == "knowledge_nodes" {
                    r["key"] = r["id"].clone();
                } else {
                    r["from"] = r["from_node_id"].clone();
                    r["to"] = r["to_node_id"].clone();
                }
                r.as_object_mut().unwrap().retain(|k, _| {
                    matches!(k.as_str(), "key" | "from" | "to")
                        || CATALOG[table]["fields"][k]["kind"]
                            .as_str()
                            .is_some_and(|kind| !kind.starts_with('@'))
                });
            }
        }
        let mut graph =
            json!({"schema_version":1,"kind":"axiom.graph","nodes":nodes,"edges":edges});
        if include_references {
            graph["bindings"] = json!(bindings);
        }
        Ok(graph)
    }
    pub(crate) fn atlas(&self, p: &V) -> R<V> {
        let offset = n(&p["offset"]).max(0);
        let query = json!(s(&p["q"]));
        let nodes=self.query("WITH previous AS MATERIALIZED (SELECT i.node_id,max(l.local_date) day FROM review_items i JOIN review_logs l ON l.review_item_id=i.id WHERE i.deleted_at_ms IS NULL AND i.node_id IS NOT NULL GROUP BY i.node_id), upcoming AS MATERIALIZED (SELECT node_id,min(due_date) due FROM review_items WHERE node_id IS NOT NULL AND active IS NOT 0 AND deleted_at_ms IS NULL GROUP BY node_id), evidence AS (SELECT e.*,row_number() OVER(PARTITION BY e.node_id ORDER BY effective_date DESC,e.created_at_ms DESC,e.rowid DESC) rn FROM mastery_evidence e JOIN assessments a ON a.id=e.assessment_id AND a.node_id=e.node_id WHERE e.verified=1 AND e.deleted_at_ms IS NULL AND a.deleted_at_ms IS NULL)
 SELECT k.*,e.claimed_level level,e.effective_date, (e.effective_date<?) stale,
 (SELECT count(*) FROM study_sessions ss WHERE ss.node_id=k.id AND ss.deleted_at_ms IS NULL) sessions,
 upcoming.due due,
 previous.day last_review,
 (trim(coalesce(k.studied_output,''))!='' OR EXISTS(SELECT 1 FROM study_sessions ss WHERE ss.node_id=k.id AND ss.deleted_at_ms IS NULL AND trim(coalesce(ss.outcome,''))!='')) studied
 FROM knowledge_nodes k LEFT JOIN previous ON previous.node_id=k.id LEFT JOIN upcoming ON upcoming.node_id=k.id LEFT JOIN evidence e ON e.node_id=k.id AND e.rn=1 WHERE k.deleted_at_ms IS NULL AND instr(normalize(k.title),normalize(?))>0 ORDER BY k.sort_order,k.id LIMIT 500 OFFSET ?",&[json!(self.today-Duration::days(self.settings["fresh_days"].as_i64().unwrap_or(90).clamp(1,3650))),query.clone(),json!(offset)])?;
        let edges = self.query(
            "WITH visible AS MATERIALIZED (SELECT id FROM knowledge_nodes WHERE deleted_at_ms IS NULL AND instr(normalize(title),normalize(?))>0 ORDER BY sort_order,id LIMIT 500 OFFSET ?) SELECT * FROM knowledge_edges WHERE deleted_at_ms IS NULL AND from_node_id IN visible AND to_node_id IN visible ORDER BY id",
            &[query.clone(),json!(offset)],
        )?;
        let exercises=self.one("SELECT count(distinct coalesce(nullif(trim(unique_problem_key),''),id)) unique_count,count(*) FILTER(WHERE independent=1) independent,count(*) FILTER(WHERE independent=0) assisted,count(*) FILTER(WHERE independent IS NULL) unclassified FROM problem_records WHERE deleted_at_ms IS NULL",&[])?;
        let mut courses: std::collections::BTreeMap<String, [i64; 4]> = Default::default();
        // Aggregate all topics independently of the rendering limit.
        let summaries=self.query("WITH latest AS (SELECT e.node_id,e.claimed_level,row_number() OVER(PARTITION BY e.node_id ORDER BY effective_date DESC,e.created_at_ms DESC,e.rowid DESC) ord FROM mastery_evidence e JOIN assessments a ON a.id=e.assessment_id AND a.node_id=e.node_id WHERE e.verified=1 AND e.deleted_at_ms IS NULL AND a.deleted_at_ms IS NULL)
 SELECT k.course_scope_key,k.chapter,count(*) total,min(k.sort_order) position,avg(latest.claimed_level) depth,
 sum((SELECT count(*) FROM study_sessions s WHERE s.node_id=k.id AND s.deleted_at_ms IS NULL)) sessions,
 sum(trim(coalesce(k.studied_output,''))!='' OR EXISTS(SELECT 1 FROM study_sessions ss WHERE ss.node_id=k.id AND ss.deleted_at_ms IS NULL AND trim(coalesce(ss.outcome,''))!='')) studied,
 count(latest.node_id) assessed,coalesce(sum(latest.claimed_level>=3),0) mastered
 FROM knowledge_nodes k LEFT JOIN latest ON latest.node_id=k.id AND latest.ord=1 WHERE k.deleted_at_ms IS NULL GROUP BY k.course_scope_key,k.chapter ORDER BY position,k.chapter",&[])?;
        let mut warnings = vec![];
        let mut imbalance = vec![];
        for key in s(&self.settings["confirmed_courses"])
            .split([',', '،'])
            .map(str::trim)
            .filter(|x| !x.is_empty())
            .collect::<std::collections::BTreeSet<_>>()
        {
            let rows: Vec<_> = summaries
                .iter()
                .filter(|k| k["course_scope_key"] == key)
                .collect();
            for (index, row) in rows.iter().enumerate() {
                if n(&row["sessions"]) >= 2 || n(&row["mastered"]) > 0 {
                    let neglected = rows
                        .iter()
                        .skip(index + 1)
                        .filter(|next| n(&next["studied"]) == 0 && n(&next["assessed"]) == 0)
                        .map(|r| &r["chapter"])
                        .collect::<Vec<_>>();
                    if !neglected.is_empty() {
                        imbalance.push(json!({"course":key,"chapter":row["chapter"],"sessions":row["sessions"],"depth":row["depth"],"neglected":neglected}));
                        break;
                    }
                }
            }
            let total: i64 = rows.iter().map(|k| n(&k["total"])).sum();
            let studied: i64 = rows.iter().map(|k| n(&k["studied"])).sum();
            if total == 0 || (total - studied) * 10 < 3 * total {
                continue;
            }
            let exam=self.one("SELECT e.title,e.start_date FROM calendar_events e WHERE e.deleted_at_ms IS NULL AND e.kind='exam' AND e.start_date BETWEEN ? AND ? AND EXISTS(SELECT 1 FROM knowledge_nodes k WHERE k.area_id=e.area_id AND k.course_scope_key=? AND k.deleted_at_ms IS NULL) ORDER BY e.start_date,e.id LIMIT 1",&[json!(self.today),json!(self.today+Duration::days(self.settings["exam_days"].as_i64().unwrap_or(21).clamp(1,365))),json!(key)])?;
            if !exam.is_null() {
                warnings.push(json!({"course":key,"total":total,"open":total-studied,"exam":exam}));
            }
        }
        for k in &summaries {
            let x = courses
                .entry(format!(
                    "{} / {}",
                    s(&k["course_scope_key"]),
                    s(&k["chapter"])
                ))
                .or_default();
            x[0] += n(&k["total"]);
            x[1] += n(&k["studied"]);
            x[2] += n(&k["assessed"]);
            x[3] += n(&k["mastered"]);
        }
        Ok(
            json!({"exercises":exercises,"chapters":summaries,"imbalance":imbalance,"warnings":warnings,"nodes":nodes,"edges":edges,"courses":courses,"offset":offset,"total":self.one("SELECT count(*) total FROM knowledge_nodes WHERE deleted_at_ms IS NULL AND instr(normalize(title),normalize(?))>0",&[query])?["total"]}),
        )
    }
}
