INSERT INTO selected_goals
WITH RECURSIVE hierarchy(id,parent,area_id) AS MATERIALIZED (
 SELECT g.id,g.parent_goal_id,g.area_id FROM goals g CROSS JOIN report_filter f WHERE f.version IS NULL
 UNION ALL
 SELECT k.row_id,pk.row_id,ak.row_id
 FROM report_filter f JOIN plan_versions v ON v.id=f.version
 JOIN json_each(v.snapshot_json,'$.goals') j
 JOIN plan_keys k ON k.key=json_extract(j.value,'$.key')
 LEFT JOIN plan_keys pk ON pk.key=json_extract(j.value,'$.parent_key')
 LEFT JOIN plan_keys ak ON ak.key=json_extract(j.value,'$.area_key')
), tree(id,area_id) AS (
 SELECT id,area_id FROM hierarchy,report_filter WHERE goal IS NULL OR id=goal
 UNION SELECT g.id,g.area_id FROM hierarchy g JOIN tree t ON g.parent=t.id
) SELECT id,area_id FROM tree;
INSERT INTO selected_projects SELECT p.id FROM projects p CROSS JOIN report_filter f
LEFT JOIN goals g ON g.id=p.goal_id
WHERE (f.area IS NULL OR coalesce(p.area_id,g.area_id)=f.area)
AND (f.goal IS NULL OR p.goal_id IN (SELECT id FROM selected_goals));
INSERT INTO selected_resources
SELECT DISTINCT r.resource_id FROM resource_links r CROSS JOIN report_filter f
LEFT JOIN goals g ON g.id=r.goal_id WHERE r.deleted_at_ms IS NULL AND
((r.goal_id IN (SELECT id FROM selected_goals) AND (f.area IS NULL OR g.area_id=f.area)) OR r.project_id IN selected_projects);
INSERT INTO selected_nodes
WITH RECURSIVE scope(id) AS (
 SELECT n.id FROM knowledge_nodes n CROSS JOIN report_filter f WHERE n.deleted_at_ms IS NULL AND
 (f.area IS NULL OR n.area_id=f.area OR (n.area_id IS NULL AND EXISTS(SELECT 1 FROM goal_knowledge_links l JOIN goals g ON g.id=l.goal_id WHERE l.knowledge_node_id=n.id AND l.deleted_at_ms IS NULL AND g.area_id=f.area)))
 AND (f.goal IS NULL OR n.id IN (SELECT knowledge_node_id FROM goal_knowledge_links WHERE goal_id IN (SELECT id FROM selected_goals) AND deleted_at_ms IS NULL)
 OR n.resource_id IN selected_resources)
 UNION SELECT e.from_node_id FROM knowledge_edges e JOIN scope s ON s.id=e.to_node_id
 JOIN knowledge_nodes n ON n.id=e.from_node_id CROSS JOIN report_filter f
 WHERE e.edge_type='part_of' AND e.deleted_at_ms IS NULL AND n.deleted_at_ms IS NULL AND (f.area IS NULL OR n.area_id IS NULL OR n.area_id=f.area)
) SELECT id FROM scope;
INSERT OR IGNORE INTO selected_resources SELECT resource_id FROM resource_links WHERE node_id IN selected_nodes AND deleted_at_ms IS NULL;
INSERT INTO selected_tasks
SELECT t.id FROM tasks t CROSS JOIN report_filter f LEFT JOIN projects p ON p.id=t.project_id LEFT JOIN goals g ON g.id=t.goal_id
WHERE (f.area IS NULL OR coalesce(t.area_id,p.area_id,g.area_id)=f.area OR
 (coalesce(t.area_id,p.area_id,g.area_id) IS NULL AND t.id IN (SELECT task_id FROM task_knowledge_links WHERE deleted_at_ms IS NULL AND node_id IN selected_nodes)))
AND (f.goal IS NULL OR t.goal_id IN (SELECT id FROM selected_goals) OR t.project_id IN selected_projects OR t.resource_id IN selected_resources OR
 t.id IN (SELECT task_id FROM task_knowledge_links WHERE deleted_at_ms IS NULL AND node_id IN selected_nodes));
