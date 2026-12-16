CREATE TABLE profiles (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  display_name TEXT,
  locale TEXT,
  timezone TEXT,
  week_start INTEGER,
  active_plan_series_id TEXT REFERENCES plan_series(id) DEFERRABLE INITIALLY DEFERRED
) STRICT;
CREATE TABLE settings (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  profile_id TEXT REFERENCES profiles(id) DEFERRABLE INITIALLY DEFERRED,
  key TEXT NOT NULL,
  value_json TEXT NOT NULL CHECK(json_valid(value_json)),
  schema_version INTEGER
) STRICT;
CREATE UNIQUE INDEX settings_key ON settings(key) WHERE deleted_at_ms IS NULL;
CREATE TABLE life_areas (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  color TEXT,
  icon TEXT,
  active INTEGER CHECK(active IN (0,1)),
  sort_order INTEGER
) STRICT;
CREATE TABLE visions (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  why TEXT,
  horizon_start TEXT,
  horizon_end TEXT,
  status TEXT CHECK(status IN ('possible','confirmed','deferred')),
  scenario TEXT,
  risk TEXT,
  outputs TEXT,
  next_action TEXT,
  prerequisite TEXT REFERENCES visions(id) DEFERRABLE INITIALLY DEFERRED,
  goal_id TEXT REFERENCES goals(id) DEFERRABLE INITIALLY DEFERRED,
  notes TEXT
) STRICT;
CREATE TABLE plan_series (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  start_date TEXT,
  end_date TEXT,
  active_version_id TEXT REFERENCES plan_versions(id) DEFERRABLE INITIALLY DEFERRED,
  draft_json TEXT CHECK(json_valid(draft_json))
) STRICT;
CREATE TABLE plan_versions (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  series_id TEXT NOT NULL REFERENCES plan_series(id) DEFERRABLE INITIALLY DEFERRED,
  version_no INTEGER NOT NULL CHECK(version_no>0),
  snapshot_json TEXT NOT NULL CHECK(json_valid(snapshot_json)),
  snapshot_hash TEXT NOT NULL,
  published_at_ms INTEGER NOT NULL,
  parent_version_id TEXT REFERENCES plan_versions(id) DEFERRABLE INITIALLY DEFERRED
) STRICT;
CREATE UNIQUE INDEX plan_versions_key ON plan_versions(series_id,version_no) WHERE deleted_at_ms IS NULL;
CREATE TABLE change_requests (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  series_id TEXT NOT NULL REFERENCES plan_series(id) DEFERRABLE INITIALLY DEFERRED,
  base_version_id TEXT NOT NULL REFERENCES plan_versions(id) DEFERRABLE INITIALLY DEFERRED,
  patch_json TEXT NOT NULL CHECK(json_valid(patch_json)),
  reason TEXT NOT NULL,
  evidence TEXT,
  impact_json TEXT CHECK(json_valid(impact_json)),
  status TEXT NOT NULL CHECK(status IN ('pending','approved','rejected','cancelled','applied','draft')),
  effective_after_ms INTEGER,
  decision_at_ms INTEGER,
  applied_version_id TEXT REFERENCES plan_versions(id) DEFERRABLE INITIALLY DEFERRED
) STRICT;
CREATE TABLE goals (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  stable_id TEXT,
  series_id TEXT REFERENCES plan_series(id) DEFERRABLE INITIALLY DEFERRED,
  area_id TEXT REFERENCES life_areas(id) DEFERRABLE INITIALLY DEFERRED,
  parent_goal_id TEXT REFERENCES goals(id) DEFERRABLE INITIALLY DEFERRED,
  title TEXT NOT NULL,
  why TEXT,
  due_date TEXT,
  priority TEXT,
  status TEXT,
  sort_order INTEGER,
  weight INTEGER CHECK(weight>0)
) STRICT;
CREATE TABLE milestones (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  goal_id TEXT NOT NULL REFERENCES goals(id) DEFERRABLE INITIALLY DEFERRED,
  title TEXT NOT NULL,
  due_date TEXT,
  weight INTEGER CHECK(weight>0),
  status TEXT,
  evidence_required TEXT
) STRICT;
CREATE TABLE goal_metrics (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  goal_id TEXT REFERENCES goals(id) DEFERRABLE INITIALLY DEFERRED,
  milestone_id TEXT REFERENCES milestones(id) DEFERRABLE INITIALLY DEFERRED,
  title TEXT NOT NULL,
  type TEXT,
  direction TEXT,
  baseline REAL,
  target REAL,
  unit TEXT,
  weight INTEGER CHECK(weight>0),
  evidence_required TEXT,
  CHECK((goal_id IS NULL) != (milestone_id IS NULL))
) STRICT;
CREATE TABLE metric_observations (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  metric_id TEXT NOT NULL REFERENCES goal_metrics(id) DEFERRABLE INITIALLY DEFERRED,
  value REAL NOT NULL,
  evidence TEXT NOT NULL,
  source TEXT,
  observed_date TEXT NOT NULL,
  correction_of TEXT REFERENCES metric_observations(id) DEFERRABLE INITIALLY DEFERRED
) STRICT;
CREATE TABLE goal_knowledge_links (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  goal_id TEXT NOT NULL REFERENCES goals(id) DEFERRABLE INITIALLY DEFERRED,
  knowledge_node_id TEXT NOT NULL REFERENCES knowledge_nodes(id) DEFERRABLE INITIALLY DEFERRED,
  required_level INTEGER CHECK(required_level BETWEEN 0 AND 5),
  required INTEGER CHECK(required IN (0,1))
) STRICT;
CREATE UNIQUE INDEX goal_knowledge_links_key ON goal_knowledge_links(goal_id,knowledge_node_id) WHERE deleted_at_ms IS NULL;
CREATE TABLE allocation_rules (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  plan_series_id TEXT REFERENCES plan_series(id) DEFERRABLE INITIALLY DEFERRED,
  area_id TEXT REFERENCES life_areas(id) DEFERRABLE INITIALLY DEFERRED,
  target_bp INTEGER CHECK(target_bp BETWEEN 0 AND 10000),
  start_date TEXT,
  end_date TEXT,
  override_reason TEXT
) STRICT;
CREATE TABLE capacity_profiles (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  weekday INTEGER NOT NULL,
  start TEXT NOT NULL,
  end TEXT NOT NULL,
  daily_cap_minutes INTEGER,
  reserve_bp INTEGER CHECK(reserve_bp BETWEEN 0 AND 10000),
  start_date TEXT,
  end_date TEXT,
  CHECK(weekday BETWEEN 0 AND 6 AND daily_cap_minutes>=0 AND start<end)
) STRICT;
CREATE TABLE daily_plans (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  local_date TEXT NOT NULL,
  timezone TEXT,
  plan_version_id TEXT REFERENCES plan_versions(id) DEFERRABLE INITIALLY DEFERRED,
  revision_no INTEGER CHECK(revision_no>0),
  baseline_revision TEXT REFERENCES daily_plans(id) DEFERRABLE INITIALLY DEFERRED,
  mode TEXT,
  capacity_minutes INTEGER,
  proposal_json TEXT CHECK(json_valid(proposal_json)),
  accepted_at_ms INTEGER
) STRICT;
CREATE UNIQUE INDEX daily_plans_key ON daily_plans(local_date,revision_no) WHERE deleted_at_ms IS NULL;
CREATE TABLE daily_plan_items (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  daily_plan_id TEXT NOT NULL REFERENCES daily_plans(id) DEFERRABLE INITIALLY DEFERRED,
  task_id TEXT REFERENCES tasks(id) DEFERRABLE INITIALLY DEFERRED,
  review_item_id TEXT REFERENCES review_items(id) DEFERRABLE INITIALLY DEFERRED,
  estimate_minutes INTEGER CHECK(estimate_minutes>0),
  sort_order INTEGER,
  planned_status TEXT,
  CHECK((task_id IS NULL)!=(review_item_id IS NULL))
) STRICT;
CREATE TABLE projects (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  area_id TEXT REFERENCES life_areas(id) DEFERRABLE INITIALLY DEFERRED,
  goal_id TEXT REFERENCES goals(id) DEFERRABLE INITIALLY DEFERRED,
  problem TEXT,
  why TEXT,
  scope TEXT,
  outputs TEXT,
  success_criteria TEXT,
  hypothesis TEXT,
  milestone TEXT,
  status TEXT NOT NULL CHECK(status IN ('draft','active','paused','completed','archived')),
  project_type TEXT NOT NULL CHECK(project_type IN ('research','university','personal')),
  next_action TEXT,
  workflow_stage TEXT CHECK(workflow_stage IN ('literature','hypothesis','model','baseline','prototype','experiment','analysis','report')),
  reason TEXT,
  budget_minutes INTEGER CHECK(budget_minutes>0),
  commit_ref TEXT,
  resource_id TEXT REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED
) STRICT;
CREATE TABLE tasks (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  area_id TEXT REFERENCES life_areas(id) DEFERRABLE INITIALLY DEFERRED,
  goal_id TEXT REFERENCES goals(id) DEFERRABLE INITIALLY DEFERRED,
  milestone_id TEXT REFERENCES milestones(id) DEFERRABLE INITIALLY DEFERRED,
  project_id TEXT REFERENCES projects(id) DEFERRABLE INITIALLY DEFERRED,
  parent_task_id TEXT REFERENCES tasks(id) DEFERRABLE INITIALLY DEFERRED,
  resource_id TEXT REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  description TEXT,
  next_action TEXT,
  estimated_minutes INTEGER CHECK(estimated_minutes>0),
  priority TEXT CHECK(priority IN ('normal','low','high','critical')),
  status TEXT NOT NULL CHECK(status IN ('inbox','todo','in_progress','blocked','done','cancelled')),
  due_date TEXT,
  due_time TEXT,
  snoozed_until TEXT,
  fixed INTEGER CHECK(fixed IN (0,1)),
  sort_order INTEGER,
  reason TEXT,
  occurrence_key TEXT,
  completed_at_ms INTEGER,
  due_at_ms INTEGER
) STRICT;
CREATE UNIQUE INDEX tasks_key ON tasks(occurrence_key) WHERE deleted_at_ms IS NULL;
CREATE TABLE task_dependencies (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  prerequisite_task_id TEXT NOT NULL REFERENCES tasks(id) DEFERRABLE INITIALLY DEFERRED,
  dependent_task_id TEXT NOT NULL REFERENCES tasks(id) DEFERRABLE INITIALLY DEFERRED,
  hard INTEGER CHECK(hard IN (0,1))
) STRICT;
CREATE UNIQUE INDEX task_dependencies_key ON task_dependencies(prerequisite_task_id,dependent_task_id) WHERE deleted_at_ms IS NULL;
CREATE TABLE task_knowledge_links (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  task_id TEXT NOT NULL REFERENCES tasks(id) DEFERRABLE INITIALLY DEFERRED,
  node_id TEXT NOT NULL REFERENCES knowledge_nodes(id) DEFERRABLE INITIALLY DEFERRED,
  required_level INTEGER CHECK(required_level BETWEEN 0 AND 5),
  hard INTEGER CHECK(hard IN (0,1)),
  override_reason TEXT
) STRICT;
CREATE UNIQUE INDEX task_knowledge_links_key ON task_knowledge_links(task_id,node_id) WHERE deleted_at_ms IS NULL;
CREATE TABLE recurrence_rules (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  task_id TEXT REFERENCES tasks(id) DEFERRABLE INITIALLY DEFERRED,
  event_id TEXT REFERENCES calendar_events(id) DEFERRABLE INITIALLY DEFERRED,
  habit_id TEXT REFERENCES habits(id) DEFERRABLE INITIALLY DEFERRED,
  frequency TEXT NOT NULL CHECK(frequency IN ('daily','weekly','monthly','weekdays')),
  days TEXT,
  start_date TEXT NOT NULL,
  end_date TEXT,
  timezone TEXT,
  paused INTEGER CHECK(paused IN (0,1)),
  last_day INTEGER CHECK(last_day IN (0,1)),
  CHECK((task_id IS NOT NULL)+(event_id IS NOT NULL)+(habit_id IS NOT NULL)=1)
) STRICT;
CREATE TABLE recurrence_exceptions (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  rule_id TEXT NOT NULL REFERENCES recurrence_rules(id) DEFERRABLE INITIALLY DEFERRED,
  occurrence_date TEXT NOT NULL,
  exception_type TEXT NOT NULL CHECK(exception_type IN ('skip','move')),
  replacement_date TEXT,
  start TEXT,
  end TEXT
) STRICT;
CREATE UNIQUE INDEX recurrence_exceptions_key ON recurrence_exceptions(rule_id,occurrence_date) WHERE deleted_at_ms IS NULL;
CREATE TABLE calendar_events (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  area_id TEXT REFERENCES life_areas(id) DEFERRABLE INITIALLY DEFERRED,
  task_id TEXT REFERENCES tasks(id) DEFERRABLE INITIALLY DEFERRED,
  kind TEXT CHECK(kind IN ('event','exam','study','rest','class')),
  start_date TEXT NOT NULL,
  end_date TEXT,
  start TEXT,
  end TEXT,
  all_day INTEGER CHECK(all_day IN (0,1)),
  blocks_capacity INTEGER CHECK(blocks_capacity IN (0,1)),
  fixed INTEGER CHECK(fixed IN (0,1)),
  timezone TEXT NOT NULL,
  external_uid TEXT,
  start_at_ms INTEGER,
  end_at_ms INTEGER
) STRICT;
CREATE UNIQUE INDEX calendar_events_key ON calendar_events(external_uid) WHERE deleted_at_ms IS NULL;
CREATE TABLE habits (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  area_id TEXT REFERENCES life_areas(id) DEFERRABLE INITIALLY DEFERRED,
  minimum_quantity REAL,
  unit TEXT,
  active INTEGER CHECK(active IN (0,1))
) STRICT;
CREATE TABLE habit_logs (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  habit_id TEXT NOT NULL REFERENCES habits(id) DEFERRABLE INITIALLY DEFERRED,
  local_date TEXT NOT NULL,
  status TEXT NOT NULL CHECK(status IN ('done','skipped','missed')),
  value REAL
) STRICT;
CREATE UNIQUE INDEX habit_logs_key ON habit_logs(habit_id,local_date) WHERE deleted_at_ms IS NULL;
CREATE TABLE knowledge_nodes (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  area_id TEXT REFERENCES life_areas(id) DEFERRABLE INITIALLY DEFERRED,
  description_md TEXT,
  why TEXT,
  mastery_rubric TEXT,
  course_scope_key TEXT,
  chapter TEXT,
  exercises TEXT,
  resource_id TEXT REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  sort_order INTEGER,
  x REAL,
  y REAL,
  studied_output TEXT
) STRICT;
CREATE TABLE knowledge_edges (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  from_node_id TEXT NOT NULL REFERENCES knowledge_nodes(id) DEFERRABLE INITIALLY DEFERRED,
  to_node_id TEXT NOT NULL REFERENCES knowledge_nodes(id) DEFERRABLE INITIALLY DEFERRED,
  edge_type TEXT NOT NULL CHECK(edge_type IN ('prerequisite','part_of','related','application','generalizes')),
  required_level INTEGER CHECK(required_level BETWEEN 0 AND 5),
  hard INTEGER CHECK(hard IN (0,1)),
  override_reason TEXT
) STRICT;
CREATE UNIQUE INDEX knowledge_edges_key ON knowledge_edges(from_node_id,to_node_id,edge_type) WHERE deleted_at_ms IS NULL;
CREATE TABLE resources (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  kind TEXT NOT NULL CHECK(kind IN ('book','paper','course','link','file','video')),
  author TEXT,
  uri TEXT,
  status TEXT,
  reference_text TEXT,
  bookmark TEXT,
  notes_md TEXT,
  doi TEXT,
  tags TEXT
) STRICT;
CREATE TABLE resource_links (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  resource_id TEXT NOT NULL REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  goal_id TEXT REFERENCES goals(id) DEFERRABLE INITIALLY DEFERRED,
  node_id TEXT REFERENCES knowledge_nodes(id) DEFERRABLE INITIALLY DEFERRED,
  project_id TEXT REFERENCES projects(id) DEFERRABLE INITIALLY DEFERRED,
  CHECK((goal_id IS NOT NULL)+(node_id IS NOT NULL)+(project_id IS NOT NULL)=1)
) STRICT;
CREATE TABLE attachments (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  resource_id TEXT NOT NULL REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  managed INTEGER CHECK(managed IN (0,1)),
  original_name TEXT,
  relative_path TEXT,
  external_path TEXT,
  sha256 TEXT,
  size_bytes INTEGER,
  mime TEXT
) STRICT;
CREATE TABLE notes (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  body_md TEXT,
  area_id TEXT REFERENCES life_areas(id) DEFERRABLE INITIALLY DEFERRED,
  node_id TEXT REFERENCES knowledge_nodes(id) DEFERRABLE INITIALLY DEFERRED,
  resource_id TEXT REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  tags TEXT
) STRICT;
CREATE TABLE study_sessions (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  task_id TEXT REFERENCES tasks(id) DEFERRABLE INITIALLY DEFERRED,
  node_id TEXT REFERENCES knowledge_nodes(id) DEFERRABLE INITIALLY DEFERRED,
  area_id TEXT REFERENCES life_areas(id) DEFERRABLE INITIALLY DEFERRED,
  goal_id TEXT REFERENCES goals(id) DEFERRABLE INITIALLY DEFERRED,
  resource_id TEXT REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  language_id TEXT REFERENCES languages(id) DEFERRABLE INITIALLY DEFERRED,
  focus_session_id TEXT REFERENCES focus_sessions(id) DEFERRABLE INITIALLY DEFERRED,
  local_date TEXT NOT NULL,
  start TEXT NOT NULL,
  duration_seconds INTEGER NOT NULL CHECK(duration_seconds>0),
  outcome TEXT,
  bookmark TEXT,
  next_action TEXT,
  checklist TEXT,
  timezone TEXT,
  start_at_ms INTEGER,
  end_at_ms INTEGER
) STRICT;
CREATE UNIQUE INDEX study_sessions_key ON study_sessions(focus_session_id) WHERE deleted_at_ms IS NULL;
CREATE TABLE problem_records (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  node_id TEXT REFERENCES knowledge_nodes(id) DEFERRABLE INITIALLY DEFERRED,
  resource_id TEXT REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  reference_text TEXT,
  attempt_md TEXT,
  solution_md TEXT,
  error_type TEXT,
  independent INTEGER CHECK(independent IN (0,1)),
  insight TEXT,
  status TEXT CHECK(status IN ('open','retry','solved')),
  unique_problem_key TEXT
) STRICT;
CREATE UNIQUE INDEX problem_records_key ON problem_records(unique_problem_key) WHERE deleted_at_ms IS NULL;
CREATE TABLE assessments (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  area_id TEXT REFERENCES life_areas(id) DEFERRABLE INITIALLY DEFERRED,
  node_id TEXT REFERENCES knowledge_nodes(id) DEFERRABLE INITIALLY DEFERRED,
  language_skill_id TEXT REFERENCES language_skills(id) DEFERRABLE INITIALLY DEFERRED,
  type TEXT NOT NULL,
  assessed_date TEXT NOT NULL,
  raw_score REAL,
  max_score REAL,
  rubric TEXT NOT NULL,
  result TEXT NOT NULL CHECK(result IN ('pass','partial','fail')),
  conditions TEXT,
  source TEXT NOT NULL,
  resource_id TEXT REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  CHECK(max_score>0 AND raw_score>=0 AND raw_score<=max_score)
) STRICT;
CREATE TABLE mastery_evidence (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  node_id TEXT NOT NULL REFERENCES knowledge_nodes(id) DEFERRABLE INITIALLY DEFERRED,
  assessment_id TEXT REFERENCES assessments(id) DEFERRABLE INITIALLY DEFERRED,
  evidence_kind TEXT NOT NULL CHECK(evidence_kind IN ('self','assessment')),
  claimed_level INTEGER NOT NULL CHECK(claimed_level BETWEEN 0 AND 5),
  verified INTEGER CHECK(verified IN (0,1)),
  effective_date TEXT NOT NULL,
  notes TEXT,
  resource_id TEXT REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  CHECK(verified IS NOT 1 OR (assessment_id IS NOT NULL AND evidence_kind='assessment' AND length(trim(coalesce(notes,'')))>0))
) STRICT;
CREATE TABLE review_items (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  node_id TEXT REFERENCES knowledge_nodes(id) DEFERRABLE INITIALLY DEFERRED,
  flashcard_id TEXT REFERENCES flashcards(id) DEFERRABLE INITIALLY DEFERRED,
  problem_id TEXT REFERENCES problem_records(id) DEFERRABLE INITIALLY DEFERRED,
  front TEXT,
  back TEXT,
  stage INTEGER,
  due_date TEXT NOT NULL,
  policy_version INTEGER,
  active INTEGER CHECK(active IN (0,1)),
  priority INTEGER,
  CHECK((node_id IS NOT NULL)+(flashcard_id IS NOT NULL)+(problem_id IS NOT NULL)+(front IS NOT NULL)=1 AND stage BETWEEN 0 AND 7)
) STRICT;
CREATE TABLE review_logs (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  review_item_id TEXT NOT NULL REFERENCES review_items(id) DEFERRABLE INITIALLY DEFERRED,
  outcome TEXT NOT NULL,
  stage_before INTEGER,
  stage_after INTEGER,
  due_before TEXT,
  due_after TEXT,
  reviewed_at_ms INTEGER,
  local_date TEXT,
  request_id TEXT NOT NULL,
  session_id TEXT REFERENCES study_sessions(id) DEFERRABLE INITIALLY DEFERRED
) STRICT;
CREATE UNIQUE INDEX review_logs_key ON review_logs(request_id) WHERE deleted_at_ms IS NULL;
CREATE TABLE languages (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  code TEXT NOT NULL,
  area_id TEXT REFERENCES life_areas(id) DEFERRABLE INITIALLY DEFERRED,
  active INTEGER CHECK(active IN (0,1)),
  target TEXT
) STRICT;
CREATE UNIQUE INDEX languages_key ON languages(code) WHERE deleted_at_ms IS NULL;
CREATE TABLE language_skills (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  language_id TEXT NOT NULL REFERENCES languages(id) DEFERRABLE INITIALLY DEFERRED,
  title TEXT NOT NULL,
  target TEXT,
  self_reported_level TEXT,
  sample TEXT,
  resource_id TEXT REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED
) STRICT;
CREATE TABLE flashcards (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  language_id TEXT REFERENCES languages(id) DEFERRABLE INITIALLY DEFERRED,
  front TEXT NOT NULL,
  back TEXT NOT NULL,
  tags TEXT,
  resource_id TEXT REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  active INTEGER CHECK(active IN (0,1))
) STRICT;
CREATE TABLE focus_sessions (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  task_id TEXT REFERENCES tasks(id) DEFERRABLE INITIALLY DEFERRED,
  area_id TEXT REFERENCES life_areas(id) DEFERRABLE INITIALLY DEFERRED,
  node_id TEXT REFERENCES knowledge_nodes(id) DEFERRABLE INITIALLY DEFERRED,
  resource_id TEXT REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  mode TEXT,
  state TEXT NOT NULL CHECK(state IN ('running','paused','finished','discarded')),
  started_at_ms INTEGER,
  ended_at_ms INTEGER,
  confirmed_seconds INTEGER,
  heartbeat_at_ms INTEGER,
  unconfirmed_seconds INTEGER,
  start_request_id TEXT NOT NULL,
  limit_seconds INTEGER
) STRICT;
CREATE UNIQUE INDEX focus_sessions_key ON focus_sessions(start_request_id) WHERE deleted_at_ms IS NULL;
CREATE TABLE focus_segments (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  session_id TEXT NOT NULL REFERENCES focus_sessions(id) DEFERRABLE INITIALLY DEFERRED,
  started_at_ms INTEGER,
  ended_at_ms INTEGER,
  confirmed_seconds INTEGER,
  state TEXT,
  reason TEXT
) STRICT;
CREATE TABLE ideas (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  body_md TEXT,
  tags TEXT,
  area_id TEXT REFERENCES life_areas(id) DEFERRABLE INITIALLY DEFERRED,
  status TEXT NOT NULL CHECK(status IN ('inbox','incubating','research','candidate','converted','archived')),
  eligible_review_date TEXT,
  relevance TEXT,
  value TEXT,
  cost TEXT,
  prerequisite TEXT,
  experiment TEXT,
  converted_project_id TEXT REFERENCES projects(id) DEFERRABLE INITIALLY DEFERRED
) STRICT;
CREATE UNIQUE INDEX ideas_key ON ideas(converted_project_id) WHERE deleted_at_ms IS NULL;
CREATE TABLE experiments (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  project_id TEXT NOT NULL REFERENCES projects(id) DEFERRABLE INITIALLY DEFERRED,
  title TEXT NOT NULL,
  hypothesis TEXT,
  model_version TEXT,
  dataset_ref TEXT,
  parameters_json TEXT CHECK(json_valid(parameters_json)),
  seed INTEGER,
  hardware TEXT,
  baseline_ref TEXT,
  status TEXT,
  notes TEXT
) STRICT;
CREATE TABLE experiment_results (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  experiment_id TEXT NOT NULL REFERENCES experiments(id) DEFERRABLE INITIALLY DEFERRED,
  metric_name TEXT NOT NULL,
  value REAL,
  unit TEXT NOT NULL,
  outcome TEXT NOT NULL CHECK(outcome IN ('positive','negative','inconclusive')),
  evidence_ref TEXT,
  notes TEXT,
  next_action TEXT,
  resource_id TEXT REFERENCES resources(id) DEFERRABLE INITIALLY DEFERRED,
  observed_date TEXT NOT NULL
) STRICT;
CREATE TABLE journal_entries (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  title TEXT NOT NULL,
  local_date TEXT NOT NULL,
  body_md TEXT,
  tags TEXT,
  goal_id TEXT REFERENCES goals(id) DEFERRABLE INITIALLY DEFERRED,
  idea_id TEXT REFERENCES ideas(id) DEFERRABLE INITIALLY DEFERRED,
  session_id TEXT REFERENCES study_sessions(id) DEFERRABLE INITIALLY DEFERRED,
  energy TEXT,
  mood TEXT
) STRICT;
CREATE TABLE periodic_reviews (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  kind TEXT,
  range_start TEXT,
  range_end TEXT,
  plan_version_id TEXT REFERENCES plan_versions(id) DEFERRABLE INITIALLY DEFERRED,
  snapshot_json TEXT CHECK(json_valid(snapshot_json)),
  notes TEXT,
  decisions TEXT,
  next_action TEXT,
  next_date TEXT,
  status TEXT,
  reviewed_at_ms INTEGER
) STRICT;
CREATE TABLE interruptions (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  start_date TEXT NOT NULL,
  end_date TEXT,
  reason TEXT,
  capacity_override INTEGER,
  excluded_from_consistency INTEGER CHECK(excluded_from_consistency IN (0,1)),
  status TEXT CHECK(status IN ('pause','exception','closed'))
) STRICT;
CREATE TABLE recovery_runs (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  interruption_id TEXT REFERENCES interruptions(id) DEFERRABLE INITIALLY DEFERRED,
  input_snapshot_json TEXT CHECK(json_valid(input_snapshot_json)),
  proposal_json TEXT CHECK(json_valid(proposal_json)),
  accepted_at_ms INTEGER,
  outcome_json TEXT CHECK(json_valid(outcome_json))
) STRICT;
CREATE TABLE reminders (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  kind TEXT,
  target_ref TEXT,
  due_at_ms INTEGER,
  timezone TEXT,
  dedupe_key TEXT NOT NULL,
  status TEXT,
  snooze_until_ms INTEGER,
  attempt_count INTEGER,
  dispatched_at_ms INTEGER
) STRICT;
CREATE UNIQUE INDEX reminders_key ON reminders(dedupe_key) WHERE deleted_at_ms IS NULL;
CREATE TABLE tags (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  label TEXT,
  normalized_label TEXT
) STRICT;
CREATE UNIQUE INDEX tags_key ON tags(normalized_label) WHERE deleted_at_ms IS NULL;
CREATE TABLE entity_tags (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  tag_id TEXT REFERENCES tags(id) DEFERRABLE INITIALLY DEFERRED,
  entity_type TEXT,
  entity_id TEXT
) STRICT;
CREATE UNIQUE INDEX entity_tags_key ON entity_tags(tag_id,entity_type,entity_id) WHERE deleted_at_ms IS NULL;
CREATE TABLE import_jobs (
  id TEXT PRIMARY KEY,
  created_at_ms INTEGER NOT NULL,
  updated_at_ms INTEGER NOT NULL,
  revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0),
  deleted_at_ms INTEGER,
  kind TEXT,
  source_hash TEXT,
  status TEXT,
  preview_json TEXT CHECK(json_valid(preview_json)),
  committed_at_ms INTEGER,
  report_json TEXT CHECK(json_valid(report_json))
) STRICT;
CREATE TABLE devices(id TEXT PRIMARY KEY,created_at_ms INTEGER NOT NULL);
CREATE TABLE audit_log(id TEXT PRIMARY KEY,entity_type TEXT,entity_id TEXT,action TEXT,at_ms INTEGER,actor_device_id TEXT REFERENCES devices,revision_before INTEGER,revision_after INTEGER,diff_json TEXT);
CREATE TABLE domain_events(event_id TEXT PRIMARY KEY,event_type TEXT,entity_id TEXT,payload_json TEXT,occurred_at_ms INTEGER);
CREATE TABLE sync_events(device_seq INTEGER PRIMARY KEY AUTOINCREMENT,event_id TEXT UNIQUE,device_id TEXT REFERENCES devices,entity_type TEXT,entity_id TEXT,operation TEXT,base_revision INTEGER,payload_json TEXT,created_at_ms INTEGER,schema_version INTEGER);
CREATE TABLE receipts(request_id TEXT PRIMARY KEY,result TEXT NOT NULL);
CREATE UNIQUE INDEX one_timer ON focus_sessions((1)) WHERE state IN ('running','paused');
CREATE UNIQUE INDEX day_task ON daily_plan_items(daily_plan_id,task_id);
CREATE UNIQUE INDEX day_review ON daily_plan_items(daily_plan_id,review_item_id);
CREATE TRIGGER protect_audit_log_UPDATE BEFORE UPDATE ON audit_log BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_audit_log_DELETE BEFORE DELETE ON audit_log BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_domain_events_UPDATE BEFORE UPDATE ON domain_events BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_domain_events_DELETE BEFORE DELETE ON domain_events BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_sync_events_UPDATE BEFORE UPDATE ON sync_events BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_sync_events_DELETE BEFORE DELETE ON sync_events BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_plan_versions_UPDATE BEFORE UPDATE ON plan_versions BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_plan_versions_DELETE BEFORE DELETE ON plan_versions BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_review_logs_UPDATE BEFORE UPDATE ON review_logs BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_review_logs_DELETE BEFORE DELETE ON review_logs BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_daily_plans_UPDATE BEFORE UPDATE ON daily_plans BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_daily_plans_DELETE BEFORE DELETE ON daily_plans BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_daily_plan_items_UPDATE BEFORE UPDATE ON daily_plan_items BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_daily_plan_items_DELETE BEFORE DELETE ON daily_plan_items BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_periodic_reviews_UPDATE BEFORE UPDATE ON periodic_reviews BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_periodic_reviews_DELETE BEFORE DELETE ON periodic_reviews BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_recovery_runs_UPDATE BEFORE UPDATE ON recovery_runs BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;
CREATE TRIGGER protect_recovery_runs_DELETE BEFORE DELETE ON recovery_runs BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;CREATE TABLE plan_keys(key TEXT PRIMARY KEY,kind TEXT NOT NULL,row_id TEXT UNIQUE NOT NULL);
