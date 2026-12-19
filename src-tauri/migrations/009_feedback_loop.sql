ALTER TABLE periodic_reviews ADD COLUMN previous_id TEXT REFERENCES periodic_reviews(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE periodic_reviews ADD COLUMN version_no INTEGER CHECK(version_no>0);
ALTER TABLE periodic_reviews ADD COLUMN obstacles TEXT;
ALTER TABLE periodic_reviews ADD COLUMN followup_id TEXT REFERENCES tasks(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE daily_plan_items ADD COLUMN attribution_json TEXT CHECK(json_valid(attribution_json));
ALTER TABLE interruptions ADD COLUMN returned_on TEXT;
ALTER TABLE focus_contexts ADD COLUMN resumed_from TEXT REFERENCES study_sessions(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE journal_entries ADD COLUMN entry_kind TEXT CHECK(entry_kind IN ('daily','independent'));
CREATE TABLE day_observations (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  local_date TEXT NOT NULL,
  state TEXT NOT NULL CHECK(state IN ('zero','holiday','unlogged','unknown'))
) STRICT;
CREATE UNIQUE INDEX day_observations_key ON day_observations(local_date) WHERE deleted_at_ms IS NULL;
CREATE TABLE review_drafts (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  kind TEXT NOT NULL,
  range_start TEXT NOT NULL,
  range_end TEXT NOT NULL,
  data_json TEXT NOT NULL CHECK(json_valid(data_json))
) STRICT;
CREATE UNIQUE INDEX review_drafts_key ON review_drafts(kind,range_start,range_end) WHERE deleted_at_ms IS NULL;
CREATE TABLE review_actions (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  review_id TEXT NOT NULL REFERENCES periodic_reviews(id) DEFERRABLE INITIALLY DEFERRED,
  kind TEXT NOT NULL CHECK(kind IN ('week','change')),
  target TEXT NOT NULL,
  result_json TEXT NOT NULL CHECK(json_valid(result_json))
) STRICT;
CREATE UNIQUE INDEX review_actions_key ON review_actions(review_id,kind) WHERE deleted_at_ms IS NULL;
CREATE UNIQUE INDEX review_successor ON periodic_reviews(previous_id) WHERE previous_id IS NOT NULL;
CREATE INDEX review_period ON periodic_reviews(kind,range_start,range_end,reviewed_at_ms);
CREATE INDEX study_goal_range ON study_sessions(goal_id,local_date) WHERE deleted_at_ms IS NULL;
CREATE INDEX report_commitments ON daily_plan_items(daily_plan_id,planned_status);
CREATE INDEX assessment_period ON assessments(assessed_date,node_id);
CREATE INDEX search_changes ON sync_events(entity_type,device_seq,entity_id);
