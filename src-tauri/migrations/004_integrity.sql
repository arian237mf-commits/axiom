CREATE TABLE project_dependencies (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  prerequisite_id TEXT NOT NULL REFERENCES projects(id) DEFERRABLE INITIALLY DEFERRED,
  project_id TEXT NOT NULL REFERENCES projects(id) DEFERRABLE INITIALLY DEFERRED,
  reason TEXT,
  CHECK(prerequisite_id<>project_id)
) STRICT;
CREATE UNIQUE INDEX project_dependencies_key ON project_dependencies(prerequisite_id,project_id) WHERE deleted_at_ms IS NULL;
CREATE TABLE idea_links (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  idea_id TEXT NOT NULL REFERENCES ideas(id) DEFERRABLE INITIALLY DEFERRED,
  related_id TEXT NOT NULL REFERENCES ideas(id) DEFERRABLE INITIALLY DEFERRED,
  reason TEXT,
  CHECK(idea_id<>related_id)
) STRICT;
CREATE UNIQUE INDEX idea_links_key ON idea_links(idea_id,related_id) WHERE deleted_at_ms IS NULL;
CREATE TABLE language_records (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  language_id TEXT NOT NULL REFERENCES languages(id) DEFERRABLE INITIALLY DEFERRED,
  skill_id TEXT REFERENCES language_skills(id) DEFERRABLE INITIALLY DEFERRED,
  kind TEXT NOT NULL CHECK(kind IN ('grammar','reading','writing','listening','speaking','vocabulary')),
  local_date TEXT NOT NULL,
  title TEXT NOT NULL,
  outcome TEXT,
  resource_id TEXT REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED
) STRICT;
CREATE TABLE plan_archives (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  version_id TEXT NOT NULL REFERENCES plan_versions(id) DEFERRABLE INITIALLY DEFERRED,
  reason TEXT NOT NULL
) STRICT;
CREATE UNIQUE INDEX plan_archives_key ON plan_archives(version_id) WHERE deleted_at_ms IS NULL;
CREATE TABLE review_policies (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  days TEXT NOT NULL CHECK(json_valid(days))
) STRICT;
CREATE UNIQUE INDEX review_policies_key ON review_policies(days) WHERE deleted_at_ms IS NULL;
CREATE TABLE focus_contexts (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  session_id TEXT NOT NULL REFERENCES focus_sessions(id) DEFERRABLE INITIALLY DEFERRED,
  project_id TEXT REFERENCES projects(id) DEFERRABLE INITIALLY DEFERRED,
  language_id TEXT REFERENCES languages(id) DEFERRABLE INITIALLY DEFERRED,
  timezone TEXT NOT NULL
) STRICT;
CREATE UNIQUE INDEX focus_contexts_key ON focus_contexts(session_id) WHERE deleted_at_ms IS NULL;
CREATE TABLE allocation_exceptions (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  start_date TEXT NOT NULL,
  end_date TEXT NOT NULL,
  reason TEXT NOT NULL,
  shares_json TEXT NOT NULL CHECK(json_valid(shares_json))
) STRICT;
CREATE TABLE receipt_digests(request_id TEXT PRIMARY KEY REFERENCES receipts(request_id), digest TEXT NOT NULL) STRICT;
CREATE INDEX weekly_revisions ON daily_plans(local_date,revision_no DESC);
CREATE INDEX review_by_day ON review_logs(local_date,review_item_id);
CREATE INDEX experiment_outcomes ON experiment_results(experiment_id,observed_date);
CREATE INDEX linked_experiments ON experiments(project_id);
CREATE INDEX previous_events ON audit_log(entity_id,at_ms);
CREATE INDEX calendar_rules ON recurrence_rules(event_id) WHERE deleted_at_ms IS NULL;
CREATE INDEX study_area_day ON study_sessions(area_id,local_date) WHERE deleted_at_ms IS NULL;
CREATE INDEX study_by_language ON study_sessions(language_id,local_date);
CREATE INDEX prerequisite_state ON task_dependencies(dependent_task_id) WHERE deleted_at_ms IS NULL;
CREATE INDEX session_calendar ON study_sessions(local_date,duration_seconds) WHERE deleted_at_ms IS NULL;
CREATE INDEX task_node_state ON task_knowledge_links(task_id) WHERE deleted_at_ms IS NULL;
