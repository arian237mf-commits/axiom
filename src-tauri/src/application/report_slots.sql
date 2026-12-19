INSERT INTO selected_items
WITH items AS (
 SELECT i.id,i.task_id,i.review_item_id,
 CASE WHEN i.attribution_json IS NULL THEN coalesce(t.area_id,n.area_id) ELSE json_extract(i.attribution_json,'$.area') END area,
 json_extract(i.attribution_json,'$.goal') goal, i.attribution_json
 FROM daily_plan_items i JOIN daily_plans d ON d.id=i.daily_plan_id LEFT JOIN tasks t ON t.id=i.task_id
 LEFT JOIN review_items r ON r.id=i.review_item_id LEFT JOIN knowledge_nodes n ON n.id=r.node_id CROSS JOIN report_filter f
 WHERE d.local_date BETWEEN f.first AND f.last AND i.planned_status IS NOT 'stretch'
)
SELECT i.id,i.area FROM items i CROSS JOIN report_filter f WHERE
 (f.area IS NULL OR i.area=f.area OR (i.area IS NULL AND (i.task_id IN selected_tasks OR i.review_item_id IN selected_reviews))) AND
 (f.goal IS NULL OR i.goal IN (SELECT id FROM selected_goals) OR (i.goal IS NULL AND i.task_id IN selected_tasks) OR i.review_item_id IN selected_reviews
 OR EXISTS(SELECT 1 FROM json_each(i.attribution_json,'$.goals') WHERE value IN (SELECT id FROM selected_goals)));
