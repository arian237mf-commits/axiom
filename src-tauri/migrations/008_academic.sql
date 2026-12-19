ALTER TABLE study_sessions ADD COLUMN continuation TEXT CHECK(continuation IN ('continue','finished','paused'));
ALTER TABLE study_sessions ADD COLUMN project_id TEXT REFERENCES projects(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE study_sessions ADD COLUMN skill_id TEXT REFERENCES language_skills(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE focus_contexts ADD COLUMN skill_id TEXT REFERENCES language_skills(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE problem_records ADD COLUMN session_id TEXT REFERENCES study_sessions(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE assessments ADD COLUMN exam_scope TEXT;
ALTER TABLE assessments ADD COLUMN difficulty TEXT;
ALTER TABLE assessments ADD COLUMN scoring_system TEXT;
ALTER TABLE assessments ADD COLUMN cefr TEXT CHECK(cefr IN ('A1','A2','B1','B2','C1','C2'));
ALTER TABLE assessments ADD COLUMN session_id TEXT REFERENCES study_sessions(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE language_records ADD COLUMN session_id TEXT REFERENCES study_sessions(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE flashcards ADD COLUMN skill_id TEXT REFERENCES language_skills(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE review_logs ADD COLUMN skill_id TEXT REFERENCES language_skills(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE review_logs ADD COLUMN language_id TEXT REFERENCES languages(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE projects ADD COLUMN execution_state TEXT CHECK(execution_state IN ('actionable','needs_decomposition'));
ALTER TABLE ideas ADD COLUMN priority TEXT CHECK(priority IN ('low','normal','high','critical'));
ALTER TABLE experiments ADD COLUMN expected_outcome TEXT;
ALTER TABLE experiment_results ADD COLUMN stop_reason TEXT;
ALTER TABLE resources ADD COLUMN edition TEXT;
ALTER TABLE resources ADD COLUMN translation TEXT;
ALTER TABLE attachments ADD COLUMN project_id TEXT REFERENCES projects(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE attachments ADD COLUMN assessment_id TEXT REFERENCES assessments(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE attachments ADD COLUMN skill_id TEXT REFERENCES language_skills(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE attachments ADD COLUMN language_record_id TEXT REFERENCES language_records(id) DEFERRABLE INITIALLY DEFERRED;
ALTER TABLE attachments ADD COLUMN session_id TEXT REFERENCES study_sessions(id) DEFERRABLE INITIALLY DEFERRED;
CREATE TABLE remediations (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  assessment_id TEXT NOT NULL REFERENCES assessments(id) DEFERRABLE INITIALLY DEFERRED,
  task_id TEXT NOT NULL REFERENCES tasks(id) DEFERRABLE INITIALLY DEFERRED,
  review_item_id TEXT NOT NULL REFERENCES review_items(id) DEFERRABLE INITIALLY DEFERRED,
  owns_review INTEGER NOT NULL CHECK(owns_review IN (0,1))
) STRICT;
CREATE UNIQUE INDEX remediations_key ON remediations(assessment_id) WHERE deleted_at_ms IS NULL;
CREATE TABLE resource_merges (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  source_id TEXT NOT NULL REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  target_id TEXT NOT NULL REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  reason TEXT NOT NULL,
  CHECK(source_id<>target_id)
) STRICT;
CREATE UNIQUE INDEX resource_merges_key ON resource_merges(source_id) WHERE deleted_at_ms IS NULL;
CREATE TABLE resource_distinctions (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  first_id TEXT NOT NULL REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  second_id TEXT NOT NULL REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  CHECK(first_id<second_id)
) STRICT;
CREATE UNIQUE INDEX resource_distinctions_key ON resource_distinctions(first_id,second_id) WHERE deleted_at_ms IS NULL;
CREATE TABLE idea_goals (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  idea_id TEXT NOT NULL REFERENCES ideas(id) DEFERRABLE INITIALLY DEFERRED,
  goal_id TEXT NOT NULL REFERENCES goals(id) DEFERRABLE INITIALLY DEFERRED,
  reason TEXT
) STRICT;
CREATE UNIQUE INDEX idea_goals_key ON idea_goals(idea_id,goal_id) WHERE deleted_at_ms IS NULL;
UPDATE projects SET execution_state=CASE WHEN trim(coalesce(next_action,''))='' THEN 'needs_decomposition' ELSE 'actionable' END;
CREATE INDEX skill_sessions ON study_sessions(skill_id,local_date) WHERE deleted_at_ms IS NULL;
CREATE INDEX skill_activity ON language_records(skill_id,local_date) WHERE deleted_at_ms IS NULL;
CREATE INDEX attachment_references ON attachments(relative_path) WHERE deleted_at_ms IS NULL;
CREATE INDEX corrective_review_lookup ON remediations(review_item_id);
CREATE INDEX skill_assessments ON assessments(language_skill_id,assessed_date) WHERE deleted_at_ms IS NULL;
CREATE INDEX live_cards_by_language ON flashcards(language_id) WHERE deleted_at_ms IS NULL;
