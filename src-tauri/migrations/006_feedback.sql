CREATE INDEX history_entity ON sync_events(entity_type,entity_id,device_seq);
CREATE INDEX latest_observations ON sync_events(entity_type,device_seq);
CREATE INDEX live_recurring_tasks ON recurrence_rules(task_id) WHERE deleted_at_ms IS NULL;
CREATE INDEX live_experiment_dates ON experiment_results(observed_date,experiment_id) WHERE deleted_at_ms IS NULL;
CREATE INDEX live_evidence ON mastery_evidence(node_id,effective_date DESC,created_at_ms DESC) WHERE verified=1 AND deleted_at_ms IS NULL;
CREATE INDEX live_cards ON flashcards(front,back,language_id) WHERE deleted_at_ms IS NULL;
