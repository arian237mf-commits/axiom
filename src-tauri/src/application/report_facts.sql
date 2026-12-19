INSERT INTO selected_sessions
WITH attributed AS (
 SELECT s.id,coalesce(s.area_id,t.area_id,p.area_id,n.area_id,g.area_id) area,s.goal_id,s.task_id,s.project_id,s.resource_id,s.node_id
 FROM study_sessions s LEFT JOIN tasks t ON t.id=s.task_id LEFT JOIN projects p ON p.id=coalesce(s.project_id,t.project_id)
 LEFT JOIN knowledge_nodes n ON n.id=s.node_id LEFT JOIN goals g ON g.id=coalesce(s.goal_id,t.goal_id,p.goal_id) CROSS JOIN report_filter f
 WHERE s.deleted_at_ms IS NULL AND s.local_date<=f.last AND (s.focus_session_id IS NULL OR EXISTS(
 SELECT 1 FROM focus_sessions z WHERE z.id=s.focus_session_id AND z.state='finished' AND z.deleted_at_ms IS NULL AND coalesce(z.unconfirmed_seconds,0)=0 AND s.duration_seconds<=z.confirmed_seconds))
), shared AS (
 SELECT substr(o.source,7) id FROM metric_observations o JOIN goal_metrics m ON m.id=o.metric_id LEFT JOIN milestones h ON h.id=m.milestone_id
 CROSS JOIN report_filter f WHERE o.deleted_at_ms IS NULL AND o.observed_date<=f.last AND o.source LIKE 'study:%'
 AND coalesce(m.goal_id,h.goal_id) IN (SELECT id FROM selected_goals) AND NOT EXISTS(SELECT 1 FROM metric_observations c WHERE c.correction_of=o.id AND c.deleted_at_ms IS NULL AND c.observed_date<=f.last)
)
SELECT s.id,s.area FROM attributed s CROSS JOIN report_filter f WHERE
(f.area IS NULL OR s.area=f.area) AND (f.goal IS NULL OR s.goal_id IN (SELECT id FROM selected_goals) OR s.task_id IN selected_tasks OR s.node_id IN selected_nodes
OR s.project_id IN selected_projects OR s.resource_id IN selected_resources OR s.id IN shared);
