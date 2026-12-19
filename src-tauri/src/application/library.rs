use super::*;

impl Service<'_> {
    pub(crate) fn library(&self, p: &V) -> R<V> {
        let args = [
            json!(dashboard::normalize(s(&p["q"]))),
            json!(s(&p["kind"])),
            json!(n(&p["offset"]).max(0)),
        ];
        let rows=self.query("WITH library AS (
          SELECT r.*,CASE WHEN trim(coalesce(doi,''))!='' THEN 'doi:'||replace(replace(lower(trim(doi)),'https://doi.org/',''),'doi:','')
          WHEN trim(coalesce(uri,''))!='' THEN 'uri:'||trim(uri)
          ELSE 'title:'||normalize(title||'/'||coalesce(author,'')) END signature,
          EXISTS(SELECT 1 FROM plan_keys WHERE row_id=r.id) strategic
          FROM resources r WHERE r.deleted_at_ms IS NULL)
          SELECT a.*,count(*) OVER() total,
          (SELECT count(*) FROM study_sessions WHERE resource_id=a.id AND deleted_at_ms IS NULL) sessions,
          (SELECT count(*) FROM resource_links WHERE resource_id=a.id AND deleted_at_ms IS NULL) links,
          (SELECT json_group_array(json_object('id',b.id,'title',b.title,'author',b.author,'edition',b.edition,'translation',b.translation,'strategic',b.strategic,'reference',b.reference_text))
            FROM library b WHERE b.signature=a.signature AND b.id<>a.id AND NOT EXISTS(SELECT 1 FROM resource_distinctions d WHERE d.first_id=min(a.id,b.id) AND d.second_id=max(a.id,b.id) AND d.deleted_at_ms IS NULL)) suggestions
          FROM library a WHERE (?2='' OR a.kind=?2) AND instr(normalize(a.title||' '||coalesce(a.author,'')||' '||coalesce(a.tags,'')||' '||coalesce(a.doi,'')||' '||coalesce(a.uri,'')||' '||coalesce(a.reference_text,'')||' '||coalesce(a.edition,'')||' '||coalesce(a.translation,'')),?1)>0
          ORDER BY a.kind,a.title,a.id LIMIT 50 OFFSET ?3",&args)?;
        Ok(json!(rows))
    }
    pub(super) fn resolve_resource(&self, p: &V) -> R<V> {
        let source = &p["source"];
        let target = &p["target"];
        check(source != target && p["confirm"] == true, "CONFIRM")?;
        let original = self.get("resources", source)?;
        let kept = self.get("resources", target)?;
        if p["action"] == "distinct" {
            let (a, b) = if s(source) < s(target) {
                (source, target)
            } else {
                (target, source)
            };
            return self.put(
                "resource_distinctions",
                &V::Null,
                json!({"first_id":a,"second_id":b}),
                "EditionsDistinguished",
            );
        }
        check(
            p["action"] == "merge" && !s(&p["reason"]).trim().is_empty(),
            "REASON",
        )?;
        // Plan-owned IDs are part of immutable snapshots. They may be the survivor.
        check(
            self.one(
                "SELECT key FROM plan_keys WHERE row_id=?",
                std::slice::from_ref(source),
            )?
            .is_null(),
            "STRATEGIC",
        )?;
        check(self.active()?["resource_id"] != *source, "ACTIVE")?;
        let mut patch = json!({});
        for key in [
            "author",
            "doi",
            "uri",
            "edition",
            "translation",
            "reference_text",
            "bookmark",
            "notes_md",
            "tags",
            "status",
        ] {
            if kept[key].is_null() && !original[key].is_null() {
                patch[key] = original[key].clone();
            }
        }
        if patch != json!({})
            && self
                .one(
                    "SELECT key FROM plan_keys WHERE row_id=?",
                    std::slice::from_ref(target),
                )?
                .is_null()
        {
            self.put("resources", target, patch, "ResourceMetadataCompleted")?;
        }
        for table in [
            "projects",
            "tasks",
            "knowledge_nodes",
            "resource_links",
            "attachments",
            "notes",
            "study_sessions",
            "problem_records",
            "assessments",
            "mastery_evidence",
            "language_skills",
            "flashcards",
            "experiment_results",
            "language_records",
        ] {
            for row in self.query(
                &format!("SELECT id FROM {table} WHERE resource_id=? ORDER BY id"),
                std::slice::from_ref(source),
            )? {
                self.put_context(
                    table,
                    &row["id"],
                    json!({"resource_id":target}),
                    "ResourceRelinked",
                    json!({"previous_resource_id":source}),
                )?;
            }
        }
        self.put(
            "resource_merges",
            &V::Null,
            json!({"source_id":source,"target_id":target,"reason":p["reason"]}),
            "ResourceMerged",
        )?;
        self.put(
            "resources",
            source,
            json!({"deleted_at_ms":self.now}),
            "DuplicateArchived",
        )?;
        Ok(target.clone())
    }
}
