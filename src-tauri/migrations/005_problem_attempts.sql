-- Attempts have unique row IDs. The shared problem key groups their history.
DROP INDEX problem_records_key;
CREATE INDEX problem_attempts_by_key ON problem_records(unique_problem_key) WHERE deleted_at_ms IS NULL;
