ALTER TABLE recurrence_rules ADD COLUMN span_days INTEGER CHECK(span_days BETWEEN 0 AND 366);
ALTER TABLE recurrence_rules ADD COLUMN end_clock TEXT;
ALTER TABLE recurrence_exceptions ADD COLUMN span_days INTEGER CHECK(span_days BETWEEN 0 AND 366);
ALTER TABLE plan_versions ADD COLUMN effective_date TEXT;
ALTER TABLE plan_versions ADD COLUMN publication_timezone TEXT;
ALTER TABLE review_logs ADD COLUMN policy_json TEXT CHECK(policy_json IS NULL OR json_valid(policy_json));
ALTER TABLE recurrence_rules ADD COLUMN paused_anchor TEXT;
