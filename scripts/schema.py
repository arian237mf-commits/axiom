"""Compile the field catalogue into a numbered migration and shared form constraints.
Freeze existing migrations after distribution. Use a new migration for an upgrade.
"""
import json
from pathlib import Path
catalog={}
sql=[]
def table(name,spec,extra='',unique='',internal=False):
 fields={}
 columns=["id TEXT PRIMARY KEY","created_at_ms INTEGER NOT NULL","updated_at_ms INTEGER NOT NULL","revision INTEGER NOT NULL DEFAULT 1 CHECK(revision>0)","deleted_at_ms INTEGER"]
 for token in spec.split():
  field,_,kind=token.partition(':')
  req=field.endswith('!')
  f=field.rstrip('!')
  kind=kind or ('date' if f.endswith('_date') else 'int' if f.endswith('_ms') else 'text')
  typ='INTEGER' if kind in ('int','bool','positive','level','bp') else 'REAL' if kind=='number' else 'TEXT'
  rules={'bool':f'{f} IN (0,1)','positive':f'{f}>0','level':f'{f} BETWEEN 0 AND 5','bp':f'{f} BETWEEN 0 AND 10000','json':f'json_valid({f})'}
  if '|' in kind:rules[kind]=f"{f} IN ("+','.join(repr(x) for x in kind.split('|'))+")"
  check=' CHECK('+rules[kind]+')' if kind in rules else ''
  fk=f' REFERENCES {kind[1:]}(id) DEFERRABLE INITIALLY DEFERRED' if kind.startswith('@') else ''
  columns.append(f+' '+typ+(' NOT NULL' if req else '')+fk+check)
  fields[f]={'kind':kind,'required':req}
 catalog[name]={'fields':fields,'internal':internal}
 if extra:columns.append(extra)
 sql.append(f'CREATE TABLE {name} (\n  '+',\n  '.join(columns)+'\n) STRICT;')
 if unique:sql.append(f'CREATE UNIQUE INDEX {name}_key ON {name}({unique}) WHERE deleted_at_ms IS NULL;')
def private(name,*args,**kw):table(name,*args,**kw,internal=True)
private('profiles','display_name locale timezone week_start:int active_plan_series_id:@plan_series')
private('settings','profile_id:@profiles key! value_json!:json schema_version:int',unique='key')
table('life_areas','title! color:color icon active:bool sort_order:int')
table('visions','title! why:long horizon_start:date horizon_end:date status:possible|confirmed|deferred scenario risk outputs next_action prerequisite:@visions goal_id:@goals notes:long')
private('plan_series','title! start_date end_date active_version_id:@plan_versions draft_json:json')
private('plan_versions','series_id!:@plan_series version_no!:positive snapshot_json!:json snapshot_hash! published_at_ms! parent_version_id:@plan_versions',unique='series_id,version_no')
private('change_requests','series_id!:@plan_series base_version_id!:@plan_versions patch_json!:json reason! evidence impact_json:json status!:pending|approved|rejected|cancelled|applied|draft effective_after_ms decision_at_ms applied_version_id:@plan_versions')
private('goals','stable_id series_id:@plan_series area_id:@life_areas parent_goal_id:@goals title! why due_date priority status sort_order:int weight:positive')
private('milestones','goal_id!:@goals title! due_date weight:positive status evidence_required')
private('goal_metrics','goal_id:@goals milestone_id:@milestones title! type direction baseline:number target:number unit weight:positive evidence_required','CHECK((goal_id IS NULL) != (milestone_id IS NULL))')
table('metric_observations','metric_id!:@goal_metrics value!:number evidence! source observed_date!:date correction_of:@metric_observations')
table('goal_knowledge_links','goal_id!:@goals knowledge_node_id!:@knowledge_nodes required_level:level required:bool',unique='goal_id,knowledge_node_id')
private('allocation_rules','plan_series_id:@plan_series area_id:@life_areas target_bp:bp start_date end_date override_reason')
table('capacity_profiles','weekday!:int start!:time end!:time daily_cap_minutes:int reserve_bp:bp start_date end_date','CHECK(weekday BETWEEN 0 AND 6 AND daily_cap_minutes>=0 AND start<end)')
private('daily_plans','local_date! timezone plan_version_id:@plan_versions revision_no:positive baseline_revision:@daily_plans mode capacity_minutes:int proposal_json:json accepted_at_ms',unique='local_date,revision_no')
private('daily_plan_items','daily_plan_id!:@daily_plans task_id:@tasks review_item_id:@review_items estimate_minutes:positive sort_order:int planned_status','CHECK((task_id IS NULL)!=(review_item_id IS NULL))')
table('projects','title! area_id:@life_areas goal_id:@goals problem:long why scope outputs success_criteria hypothesis milestone status!:draft|active|paused|completed|archived project_type!:research|university|personal next_action workflow_stage:literature|hypothesis|model|baseline|prototype|experiment|analysis|report reason budget_minutes:positive commit_ref resource_id:@resources')
table('tasks','title! area_id:@life_areas goal_id:@goals milestone_id:@milestones project_id:@projects parent_task_id:@tasks resource_id:@resources description:long next_action estimated_minutes:positive priority:normal|low|high|critical status!:inbox|todo|in_progress|blocked|done|cancelled due_date due_time:time snoozed_until:date fixed:bool sort_order:int reason occurrence_key completed_at_ms due_at_ms',unique='occurrence_key')
table('task_dependencies','prerequisite_task_id!:@tasks dependent_task_id!:@tasks hard:bool',unique='prerequisite_task_id,dependent_task_id')
table('task_knowledge_links','task_id!:@tasks node_id!:@knowledge_nodes required_level:level hard:bool override_reason',unique='task_id,node_id')
table('recurrence_rules','title! task_id:@tasks event_id:@calendar_events habit_id:@habits frequency!:daily|weekly|monthly|weekdays days start_date! end_date timezone paused:bool last_day:bool','CHECK((task_id IS NOT NULL)+(event_id IS NOT NULL)+(habit_id IS NOT NULL)=1)')
table('recurrence_exceptions','rule_id!:@recurrence_rules occurrence_date!:date exception_type!:skip|move replacement_date:date start:time end:time',unique='rule_id,occurrence_date')
table('calendar_events','title! area_id:@life_areas task_id:@tasks kind:event|exam|study|rest|class start_date! end_date start:time end:time all_day:bool blocks_capacity:bool fixed:bool timezone! external_uid start_at_ms end_at_ms',unique='external_uid')
table('habits','title! area_id:@life_areas minimum_quantity:number unit active:bool')
table('habit_logs','habit_id!:@habits local_date! status!:done|skipped|missed value:number',unique='habit_id,local_date')
table('knowledge_nodes','title! area_id:@life_areas description_md:long why mastery_rubric:long course_scope_key chapter exercises resource_id:@resources sort_order:int x:number y:number studied_output:long')
table('knowledge_edges','from_node_id!:@knowledge_nodes to_node_id!:@knowledge_nodes edge_type!:prerequisite|part_of|related|application|generalizes required_level:level hard:bool override_reason',unique='from_node_id,to_node_id,edge_type')
table('resources','title! kind!:book|paper|course|link|file|video author uri status reference_text bookmark notes_md:long doi tags')
table('resource_links','resource_id!:@resources goal_id:@goals node_id:@knowledge_nodes project_id:@projects','CHECK((goal_id IS NOT NULL)+(node_id IS NOT NULL)+(project_id IS NOT NULL)=1)')
private('attachments','resource_id!:@resources managed:bool original_name relative_path external_path sha256 size_bytes:int mime')
table('notes','title! body_md:long area_id:@life_areas node_id:@knowledge_nodes resource_id:@resources tags')
table('study_sessions','title! task_id:@tasks node_id:@knowledge_nodes area_id:@life_areas goal_id:@goals resource_id:@resources language_id:@languages focus_session_id:@focus_sessions local_date! start!:time duration_seconds!:positive outcome:long bookmark next_action checklist timezone start_at_ms end_at_ms',unique='focus_session_id')
table('problem_records','title! node_id:@knowledge_nodes resource_id:@resources reference_text attempt_md:long solution_md:long error_type independent:bool insight status:open|retry|solved unique_problem_key',unique='unique_problem_key')
table('assessments','title! area_id:@life_areas node_id:@knowledge_nodes language_skill_id:@language_skills type! assessed_date! raw_score:number max_score:number rubric!:long result!:pass|partial|fail conditions source! resource_id:@resources','CHECK(max_score>0 AND raw_score>=0 AND raw_score<=max_score)')
table('mastery_evidence','node_id!:@knowledge_nodes assessment_id:@assessments evidence_kind!:self|assessment claimed_level!:level verified:bool effective_date! notes:long resource_id:@resources','CHECK(verified IS NOT 1 OR (assessment_id IS NOT NULL AND evidence_kind=\'assessment\' AND length(trim(coalesce(notes,\'\')))>0))')
table('review_items','node_id:@knowledge_nodes flashcard_id:@flashcards problem_id:@problem_records front back stage:int due_date! policy_version:int active:bool priority:int','CHECK((node_id IS NOT NULL)+(flashcard_id IS NOT NULL)+(problem_id IS NOT NULL)+(front IS NOT NULL)=1 AND stage BETWEEN 0 AND 7)')
private('review_logs','review_item_id!:@review_items outcome! stage_before:int stage_after:int due_before:date due_after:date reviewed_at_ms local_date request_id! session_id:@study_sessions',unique='request_id')
table('languages','title! code! area_id:@life_areas active:bool target',unique='code')
table('language_skills','language_id!:@languages title! target self_reported_level sample:long resource_id:@resources')
table('flashcards','language_id:@languages front! back! tags resource_id:@resources active:bool')
private('focus_sessions','task_id:@tasks area_id:@life_areas node_id:@knowledge_nodes resource_id:@resources mode state!:running|paused|finished|discarded started_at_ms ended_at_ms confirmed_seconds:int heartbeat_at_ms unconfirmed_seconds:int start_request_id! limit_seconds:int',unique='start_request_id')
private('focus_segments','session_id!:@focus_sessions started_at_ms ended_at_ms confirmed_seconds:int state reason')
table('ideas','title! body_md:long tags area_id:@life_areas status!:inbox|incubating|research|candidate|converted|archived eligible_review_date:date relevance value cost prerequisite experiment converted_project_id:@projects',unique='converted_project_id')
table('experiments','project_id!:@projects title! hypothesis model_version dataset_ref parameters_json:json seed:int hardware baseline_ref status notes:long')
table('experiment_results','experiment_id!:@experiments metric_name! value:number unit! outcome!:positive|negative|inconclusive evidence_ref notes:long next_action resource_id:@resources observed_date!')
table('journal_entries','title! local_date! body_md:long tags goal_id:@goals idea_id:@ideas session_id:@study_sessions energy mood')
private('periodic_reviews','kind range_start:date range_end:date plan_version_id:@plan_versions snapshot_json:json notes decisions next_action next_date:date status reviewed_at_ms')
table('interruptions','start_date! end_date reason capacity_override:int excluded_from_consistency:bool status:pause|exception|closed')
private('recovery_runs','interruption_id:@interruptions input_snapshot_json:json proposal_json:json accepted_at_ms outcome_json:json')
private('reminders','kind target_ref due_at_ms timezone dedupe_key! status snooze_until_ms attempt_count:int dispatched_at_ms',unique='dedupe_key')
private('tags','label normalized_label',unique='normalized_label')
private('entity_tags','tag_id:@tags entity_type entity_id',unique='tag_id,entity_type,entity_id')
private('import_jobs','kind source_hash status preview_json:json committed_at_ms report_json:json')
sql+=["""CREATE TABLE devices(id TEXT PRIMARY KEY,created_at_ms INTEGER NOT NULL);
CREATE TABLE audit_log(id TEXT PRIMARY KEY,entity_type TEXT,entity_id TEXT,action TEXT,at_ms INTEGER,actor_device_id TEXT REFERENCES devices,revision_before INTEGER,revision_after INTEGER,diff_json TEXT);
CREATE TABLE domain_events(event_id TEXT PRIMARY KEY,event_type TEXT,entity_id TEXT,payload_json TEXT,occurred_at_ms INTEGER);
CREATE TABLE sync_events(device_seq INTEGER PRIMARY KEY AUTOINCREMENT,event_id TEXT UNIQUE,device_id TEXT REFERENCES devices,entity_type TEXT,entity_id TEXT,operation TEXT,base_revision INTEGER,payload_json TEXT,created_at_ms INTEGER,schema_version INTEGER);
CREATE TABLE receipts(request_id TEXT PRIMARY KEY,result TEXT NOT NULL);
CREATE UNIQUE INDEX one_timer ON focus_sessions((1)) WHERE state IN ('running','paused');
CREATE UNIQUE INDEX day_task ON daily_plan_items(daily_plan_id,task_id);
CREATE UNIQUE INDEX day_review ON daily_plan_items(daily_plan_id,review_item_id);"""]
for name in ['audit_log','domain_events','sync_events','plan_versions','review_logs','daily_plans','daily_plan_items','periodic_reviews','recovery_runs']:
 for action in ['UPDATE','DELETE']:
  sql.append(f"CREATE TRIGGER protect_{name}_{action} BEFORE {action} ON {name} BEGIN SELECT RAISE(ABORT,'IMMUTABLE'); END;")
indexes=['tasks(status,due_date,area_id)','calendar_events(start_date,end_date)','study_sessions(local_date,area_id)','review_items(active,due_date)','knowledge_edges(to_node_id,from_node_id)','goals(series_id,parent_goal_id)','audit_log(entity_type,entity_id,at_ms)','reminders(status,due_at_ms)','sync_events(device_id,device_seq)','plan_series(active_version_id)','study_sessions(start_at_ms,end_at_ms)','mastery_evidence(node_id,effective_date)']
Path('src-tauri/migrations/001_base.sql').write_text('\n'.join(sql)+'CREATE TABLE plan_keys(key TEXT PRIMARY KEY,kind TEXT NOT NULL,row_id TEXT UNIQUE NOT NULL);\n')
Path('src-tauri/migrations/002_indexes.sql').write_text('\n'.join(f'CREATE INDEX idx_{i} ON {v};' for i,v in enumerate(indexes)))
# Additive upgrade. Earlier SQL and its checksums must remain byte-identical.
sql=[]
table('project_dependencies','prerequisite_id!:@projects project_id!:@projects reason', 'CHECK(prerequisite_id<>project_id)',unique='prerequisite_id,project_id')
table('idea_links','idea_id!:@ideas related_id!:@ideas reason', 'CHECK(idea_id<>related_id)',unique='idea_id,related_id')
table('language_records','language_id!:@languages skill_id:@language_skills kind!:grammar|reading|writing|listening|speaking|vocabulary local_date! title! outcome:long resource_id:@resources')
private('plan_archives','version_id!:@plan_versions reason!',unique='version_id')
private('review_policies','days!:json',unique='days')
private('focus_contexts','session_id!:@focus_sessions project_id:@projects language_id:@languages timezone!',unique='session_id')
table('allocation_exceptions','title! start_date! end_date! reason! shares_json!:json')
sql += ['CREATE TABLE receipt_digests(request_id TEXT PRIMARY KEY REFERENCES receipts(request_id), digest TEXT NOT NULL) STRICT;',
 'CREATE INDEX weekly_revisions ON daily_plans(local_date,revision_no DESC);',
 'CREATE INDEX review_by_day ON review_logs(local_date,review_item_id);',
 'CREATE INDEX experiment_outcomes ON experiment_results(experiment_id,observed_date);',
 'CREATE INDEX linked_experiments ON experiments(project_id);',
 'CREATE INDEX previous_events ON audit_log(entity_id,at_ms);',
 'CREATE INDEX calendar_rules ON recurrence_rules(event_id) WHERE deleted_at_ms IS NULL;',
 'CREATE INDEX study_area_day ON study_sessions(area_id,local_date) WHERE deleted_at_ms IS NULL;',
 'CREATE INDEX study_by_language ON study_sessions(language_id,local_date);',
 'CREATE INDEX prerequisite_state ON task_dependencies(dependent_task_id) WHERE deleted_at_ms IS NULL;',
 'CREATE INDEX session_calendar ON study_sessions(local_date,duration_seconds) WHERE deleted_at_ms IS NULL;',
 'CREATE INDEX task_node_state ON task_knowledge_links(task_id) WHERE deleted_at_ms IS NULL;']
Path('src-tauri/migrations/004_integrity.sql').write_text('\n'.join(sql)+'\n')
Path('src-tauri/migrations/005_problem_attempts.sql').write_text(
    '-- Attempts have unique row IDs. The shared problem key groups their history.\n'
    'DROP INDEX problem_records_key;\n'
    'CREATE INDEX problem_attempts_by_key ON problem_records(unique_problem_key) WHERE deleted_at_ms IS NULL;\n'
)
# Migration 007 extends the runtime catalog without rewriting the v1 schema.
for table_name, additions in {'recurrence_rules': {'span_days': 'int', 'end_clock': 'time', 'paused_anchor': 'date'}, 'recurrence_exceptions': {'span_days': 'int'}, 'plan_versions': {'effective_date': 'date', 'publication_timezone': 'text'}, 'review_logs': {'policy_json': 'json'}}.items():
    for field, kind in additions.items():
        catalog[table_name]['fields'][field] = {'kind': kind, 'required': False}
# Migration 008 is additive. Legacy rows stay unclassified until edited.
sql=[]
for owner, extras in {
 'study_sessions':'continuation:continue|finished|paused project_id:@projects skill_id:@language_skills',
 'focus_contexts':'skill_id:@language_skills',
 'problem_records':'session_id:@study_sessions',
 'assessments':'exam_scope difficulty scoring_system cefr:A1|A2|B1|B2|C1|C2 session_id:@study_sessions',
 'language_records':'session_id:@study_sessions',
 'flashcards':'skill_id:@language_skills',
 'review_logs':'skill_id:@language_skills language_id:@languages',
 'projects':'execution_state:actionable|needs_decomposition',
 'ideas':'priority:low|normal|high|critical',
 'experiments':'expected_outcome:long',
 'experiment_results':'stop_reason:long',
 'resources':'edition translation',
 'attachments':'project_id:@projects assessment_id:@assessments skill_id:@language_skills language_record_id:@language_records session_id:@study_sessions',
}.items():
 # Reuse the same field type and foreign key rules as the original tables.
 private('_columns',extras)
 columns=sql.pop().splitlines()[6:-1]
 catalog[owner]['fields'].update(catalog.pop('_columns')['fields'])
 for column in columns:sql.append(f"ALTER TABLE {owner} ADD COLUMN {column.strip().rstrip(',')};")
private('remediations','assessment_id!:@assessments task_id!:@tasks review_item_id!:@review_items owns_review!:bool',unique='assessment_id')
private('resource_merges','source_id!:@resources target_id!:@resources reason!', 'CHECK(source_id<>target_id)',unique='source_id')
private('resource_distinctions','first_id!:@resources second_id!:@resources', 'CHECK(first_id<second_id)',unique='first_id,second_id')
table('idea_goals','idea_id!:@ideas goal_id!:@goals reason',unique='idea_id,goal_id')
sql.extend([
 "UPDATE projects SET execution_state=CASE WHEN trim(coalesce(next_action,''))='' THEN 'needs_decomposition' ELSE 'actionable' END;",
 "CREATE INDEX skill_sessions ON study_sessions(skill_id,local_date) WHERE deleted_at_ms IS NULL;",
 "CREATE INDEX skill_activity ON language_records(skill_id,local_date) WHERE deleted_at_ms IS NULL;",
 "CREATE INDEX attachment_references ON attachments(relative_path) WHERE deleted_at_ms IS NULL;",
 "CREATE INDEX corrective_review_lookup ON remediations(review_item_id);",
 "CREATE INDEX skill_assessments ON assessments(language_skill_id,assessed_date) WHERE deleted_at_ms IS NULL;",
 "CREATE INDEX live_cards_by_language ON flashcards(language_id) WHERE deleted_at_ms IS NULL;"
])
Path('src-tauri/migrations/008_academic.sql').write_text('\n'.join(sql)+'\n')
# Append-only confirmed feedback, mutable drafts and explicit day observations.
sql=[]
for owner, extras in {
 'periodic_reviews':'previous_id:@periodic_reviews version_no:positive obstacles followup_id:@tasks',
 'daily_plan_items':'attribution_json:json',
 'interruptions':'returned_on:date',
 'focus_contexts':'resumed_from:@study_sessions',
 'journal_entries':'entry_kind:daily|independent',
}.items():
 private('_columns',extras)
 columns=sql.pop().splitlines()[6:-1]
 catalog[owner]['fields'].update(catalog.pop('_columns')['fields'])
 for column in columns:sql.append(f"ALTER TABLE {owner} ADD COLUMN {column.strip().rstrip(',')};")
private('day_observations','local_date!:date state!:zero|holiday|unlogged|unknown',unique='local_date')
private('review_drafts','kind! range_start!:date range_end!:date data_json!:json',unique='kind,range_start,range_end')
private('review_actions','review_id!:@periodic_reviews kind!:week|change target! result_json!:json',unique='review_id,kind')
sql += [
 'CREATE UNIQUE INDEX review_successor ON periodic_reviews(previous_id) WHERE previous_id IS NOT NULL;',
 'CREATE INDEX review_period ON periodic_reviews(kind,range_start,range_end,reviewed_at_ms);',
 'CREATE INDEX study_goal_range ON study_sessions(goal_id,local_date) WHERE deleted_at_ms IS NULL;',
 'CREATE INDEX report_commitments ON daily_plan_items(daily_plan_id,planned_status);',
 'CREATE INDEX assessment_period ON assessments(assessed_date,node_id);',
 'CREATE INDEX search_changes ON sync_events(entity_type,device_seq,entity_id);']
Path('src-tauri/migrations/009_feedback_loop.sql').write_text('\n'.join(sql)+'\n')
Path('src/contracts/catalog.json').write_text(json.dumps(catalog,indent=2)+'\n')
