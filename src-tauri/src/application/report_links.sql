-- A session can be linked directly to a goal without a curriculum mapping.
INSERT OR IGNORE INTO selected_nodes SELECT s.node_id FROM study_sessions s JOIN selected_sessions x ON x.id=s.id
 JOIN knowledge_nodes n ON n.id=s.node_id WHERE n.deleted_at_ms IS NULL;
INSERT INTO selected_exams SELECT a.id FROM assessments a CROSS JOIN report_filter f
WHERE a.deleted_at_ms IS NULL AND a.assessed_date<=f.last AND (f.area IS NULL OR a.area_id=f.area OR
 (a.area_id IS NULL AND (a.node_id IN selected_nodes OR a.session_id IN (SELECT id FROM selected_sessions) OR a.resource_id IN selected_resources)))
 AND (f.goal IS NULL OR a.node_id IN selected_nodes OR a.session_id IN (SELECT id FROM selected_sessions) OR a.resource_id IN selected_resources
 OR 'assessment:'||a.id IN (SELECT o.source FROM metric_observations o JOIN goal_metrics m ON m.id=o.metric_id WHERE o.deleted_at_ms IS NULL AND o.observed_date<=f.last AND m.goal_id IN (SELECT id FROM selected_goals) AND NOT EXISTS(SELECT 1 FROM metric_observations c WHERE c.correction_of=o.id AND c.deleted_at_ms IS NULL AND c.observed_date<=f.last)));
INSERT INTO selected_reviews SELECT r.id FROM review_items r CROSS JOIN report_filter f
LEFT JOIN flashcards c ON c.id=r.flashcard_id LEFT JOIN problem_records x ON x.id=r.problem_id
WHERE (f.goal IS NULL AND f.area IS NULL) OR r.node_id IN selected_nodes OR x.node_id IN selected_nodes OR x.session_id IN (SELECT id FROM selected_sessions)
OR c.resource_id IN selected_resources OR x.resource_id IN selected_resources;
