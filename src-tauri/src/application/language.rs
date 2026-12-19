use super::*;
use unicode_normalization::UnicodeNormalization;

impl Service<'_> {
    // Compare canonical equivalents only. Never use the search normalizer,
    // which intentionally drops some Arabic marks.
    pub(super) fn card_duplicate(&self, r: &V, id: &V) -> R<V> {
        self.one("SELECT id FROM flashcards WHERE deleted_at_ms IS NULL AND language_id IS ?1 AND id IS NOT ?2 AND nfc(front)=nfc(?3) AND nfc(back)=nfc(?4) ORDER BY created_at_ms,id LIMIT 1",
            &[r["language_id"].clone(),id.clone(),r["front"].clone(),r["back"].clone()])
    }
    pub(crate) fn export_cards(&self) -> R<V> {
        Ok(json!(self.query("SELECT f.front,f.back,f.tags,f.language_id,l.code language_code,f.skill_id,s.title skill,f.resource_id,r.title resource,f.active FROM flashcards f LEFT JOIN languages l ON l.id=f.language_id LEFT JOIN language_skills s ON s.id=f.skill_id LEFT JOIN resources r ON r.id=f.resource_id WHERE f.deleted_at_ms IS NULL ORDER BY f.created_at_ms,f.id",&[])?))
    }
    pub(crate) fn card_import(&self, p: &V, commit: bool) -> R<V> {
        let entries = list(&p["cards"]);
        check(!entries.is_empty() && entries.len() <= 10000, "LIMIT")?;
        let mut keys = HashSet::new();
        let mut duplicates = Vec::new();
        let mut inserted = 0;
        let mut updated = 0;
        for (i, r) in entries.iter().enumerate() {
            let mut data =
                json!({"front":r["front"],"back":r["back"],"tags":r["tags"],"active":r["active"]});
            check(
                [&r["front"], &r["back"]]
                    .iter()
                    .all(|v| !s(v).trim().is_empty()),
                "REQUIRED",
            )?;
            for (field, table, label, name) in [
                ("language_id", "languages", "language_code", "code"),
                ("skill_id", "language_skills", "skill", "title"),
                ("resource_id", "resources", "resource", "title"),
            ] {
                let mut link = r[field].clone();
                if link.is_null() && r[label].is_null() {
                    continue;
                }
                let mut args = vec![link, r[label].clone()];
                let filter = if field == "skill_id" {
                    args.push(data["language_id"].clone());
                    " AND language_id=?3"
                } else {
                    ""
                };
                let matches=self.query(&format!("SELECT id FROM {table} WHERE deleted_at_ms IS NULL AND (id=?1 OR {name}=?2){filter} ORDER BY id=?1 DESC,id LIMIT 2"),&args)?;
                check(
                    !matches.is_empty() && (matches.len() == 1 || matches[0]["id"] == r[field]),
                    "CARD_LINK",
                )?;
                link = matches[0]["id"].clone();
                data[field] = link;
            }
            let key = (
                s(&data["language_id"]).to_owned(),
                s(&r["front"]).nfc().collect::<String>(),
                s(&r["back"]).nfc().collect::<String>(),
            );
            let repeated = !keys.insert(key);
            let existing = self.card_duplicate(&data, &V::Null)?;
            if repeated || existing.is_object() {
                duplicates.push(i + 1);
                if commit {
                    check(
                        matches!(s(&p["resolution"]), "keep" | "metadata"),
                        "CARD_DUPLICATE",
                    )?;
                    if !repeated && p["resolution"] == "metadata" {
                        let mut patch = json!({});
                        for key in ["skill_id", "tags", "active", "resource_id"] {
                            if !data[key].is_null() {
                                patch[key] = data[key].clone();
                            }
                        }
                        if patch != json!({}) {
                            self.save(
                                &json!({"table":"flashcards","id":existing["id"],"data":patch}),
                            )?;
                            updated += 1;
                        }
                    }
                }
            } else {
                if commit {
                    self.save(&json!({"table":"flashcards","data":data}))?;
                }
                inserted += 1;
            }
        }
        Ok(json!({"inserted":inserted,"updated":updated,"duplicates":duplicates}))
    }
    pub(crate) fn skills_report(&self, p: &V) -> R<V> {
        let (from, to) = (date(&p["from"])?, date(&p["to"])?);
        check(from <= to && (to - from).num_days() <= 3660, "RANGE")?;
        let range = [json!(from), json!(to)];
        // Aggregate independently before combining. A language record linked
        // to a study session is an output, never a second duration.
        let skills=self.query("SELECT s.id,s.title,s.target,s.self_reported_level,s.sample,s.resource_id,l.title language,l.id language_id
          FROM language_skills s JOIN languages l ON l.id=s.language_id
          WHERE s.deleted_at_ms IS NULL AND l.deleted_at_ms IS NULL ORDER BY l.title,s.title,s.id",&[])?;
        let series=self.query("WITH measures(skill,day,seconds,reviews,writing,speaking,vocabulary,practice) AS (
          SELECT skill_id,local_date,duration_seconds,0,0,0,0,0 FROM study_sessions WHERE deleted_at_ms IS NULL
          UNION ALL SELECT skill_id,local_date,NULL,0,kind='writing',kind='speaking',kind='vocabulary',1 FROM language_records WHERE deleted_at_ms IS NULL
          UNION ALL SELECT CASE WHEN g.language_id IS NULL THEN f.skill_id ELSE g.skill_id END,g.local_date,NULL,1,0,0,0,0
          FROM review_logs g JOIN review_items i ON i.id=g.review_item_id JOIN flashcards f ON f.id=i.flashcard_id)
          SELECT skill,day,sum(seconds) seconds,sum(reviews) reviews,sum(writing) writing,sum(speaking) speaking,sum(vocabulary) vocabulary,sum(practice) practice
          FROM measures WHERE skill IS NOT NULL AND day BETWEEN ?1 AND ?2 GROUP BY skill,day ORDER BY day,skill",&range)?;
        let assessments: Vec<V> = self
            .assessment_history(&range)?
            .into_iter()
            .filter(|x| x["language_skill_id"].is_string())
            .collect();
        let vocabulary=self.query("SELECT id,skill_id,language_id,front,back,tags,resource_id,active,created_at_ms FROM flashcards WHERE deleted_at_ms IS NULL AND created_at_ms>=? AND created_at_ms<? ORDER BY created_at_ms,id",&[json!(engines::schedule::stamp(self.tz,from,time(&json!("00:00"))?)?),json!(engines::schedule::stamp(self.tz,to+Duration::days(1),time(&json!("00:00"))?)?)])?;
        let records=self.query("SELECT id,skill_id,title,kind,local_date,outcome,session_id,resource_id FROM language_records WHERE skill_id IS NOT NULL AND deleted_at_ms IS NULL AND local_date BETWEEN ? AND ? ORDER BY local_date,id",&range)?;
        Ok(
            json!({"skills":skills,"cards":vocabulary,"series":series,"assessments":assessments,"records":records}),
        )
    }
    pub(crate) fn assessment_history(&self, range: &[V]) -> R<Vec<V>> {
        self.query("WITH observations AS (
         SELECT a.id,a.title,a.type,a.rubric,a.conditions,a.difficulty,a.scoring_system,a.exam_scope,a.node_id,a.area_id,a.language_skill_id,l.language_id,
         coalesce(a.exam_scope,n.title,l.title,b.title) scope,a.assessed_date,a.raw_score,a.max_score,a.raw_score*1.0/a.max_score fraction,a.created_at_ms,a.source,a.cefr,a.result,a.resource_id
         FROM assessments a LEFT JOIN knowledge_nodes n ON n.id=a.node_id LEFT JOIN language_skills l ON l.id=a.language_skill_id LEFT JOIN life_areas b ON b.id=a.area_id
         WHERE a.deleted_at_ms IS NULL AND a.assessed_date BETWEEN ?1 AND ?2)
         SELECT *,CASE WHEN fraction IS NOT NULL AND scope IS NOT NULL THEN lag(id) OVER comparable END previous_id,
         CASE WHEN fraction IS NOT NULL AND scope IS NOT NULL THEN lag(fraction) OVER comparable END previous
         FROM observations WINDOW comparable AS (PARTITION BY type,rubric,conditions,difficulty,scoring_system,exam_scope,node_id,area_id,language_skill_id,max_score ORDER BY assessed_date,created_at_ms,id) ORDER BY assessed_date,created_at_ms,id",range)
    }
}
