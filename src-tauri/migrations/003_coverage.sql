CREATE INDEX study_outputs_by_node ON study_sessions(node_id)
 WHERE deleted_at_ms IS NULL AND trim(coalesce(outcome,''))!='';
CREATE INDEX topic_window ON knowledge_nodes(sort_order,id) WHERE deleted_at_ms IS NULL;
CREATE INDEX topic_by_area ON knowledge_nodes(area_id,id) WHERE deleted_at_ms IS NULL;
CREATE INDEX pending_queue ON review_items(due_date,priority DESC,id) WHERE deleted_at_ms IS NULL AND active IS NOT 0;
CREATE INDEX upcoming_starts ON calendar_events(start_at_ms) WHERE deleted_at_ms IS NULL;
CREATE INDEX task_cutoffs ON tasks(due_at_ms) WHERE deleted_at_ms IS NULL;
CREATE INDEX session_by_node ON study_sessions(node_id) WHERE deleted_at_ms IS NULL;
CREATE INDEX active_goals ON goal_metrics(goal_id) WHERE deleted_at_ms IS NULL;
CREATE INDEX observation_by_metric ON metric_observations(metric_id,observed_date DESC,created_at_ms DESC,id) WHERE deleted_at_ms IS NULL;
