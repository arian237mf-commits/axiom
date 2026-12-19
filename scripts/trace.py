"""Validate per-ID evidence against SPEC.md and produce the review table."""
import re, json
from pathlib import Path
root=Path(__file__).resolve().parents[1]
doc=root/'docs'
spec=(doc/'SPEC.md').read_text()
ids=list(dict.fromkeys(re.findall(r'\b[A-Z]+-\d\d\b',spec)))
group={}
rows={}
def section(prefix,code,lines):
    group[prefix]=code
    for number,line in enumerate(lines.strip().splitlines(),1):
        test,evidence,gap=line.split('|')
        if prefix=='AT':
            area,test=test.split(':',1)
            code=group[area]
        key=f"{prefix}-{number:02d}"
        status='in_progress'
        if gap.startswith('Windows') or gap.startswith('Native'):
            status='blocked'
        elif gap=='-':
            status='tested'
        elif gap.startswith('Verify'):
            status='implemented'
        assert key in ids and key not in rows,key
        rows[key]=[status,code,test,evidence,'—' if gap=='-' else gap]
section('UI','app/main.tsx, Home, styles/main.css',"""
B5|17 routes at two viewport sizes|Windows DPI matrix and populated layouts
B1, B5|RTL to LTR and route sweep|Contrast, area palette and high contrast QA
B6, V1|Keyboard capture, search and named modal|Undo coverage, screen readers and keyboard audit
B3–5|Navigation groups and dedicated execution pages|Verify distraction-free flows on Windows
B6, search_dashboard|Normalized search plus route links|Saved views, full breadcrumb and deep links
""")
section('DASH','Home, dashboard.rs, navigation.rs',"""
B5, annual_to_backup|Draft CTA and three-priority query with a real committed task|Verify every mission, phase and one-click state
search_dashboard, annual_to_backup|Local report, calendar, area and queue summaries|Verify weekly output and deadline cases together
B5|Visibility preferences, reversal and report API|Period control, precise drill-down and latest backup indicator
search_dashboard, specified_volume|Empty state gives unknown drift, 50000 due|Check action prompts on incomplete logging
""")
section('MAP','Plans, execution.rs',"""
B2, vision_scenarios|Dated axis, three scales and range guard|Populated multi-year navigation and dependency rendering
vision_scenarios|Two scenarios and cycle rejection without creating a version|Verify switching and comparison interactions
B2|Expandable details and Goals navigation|Direct selection of linked goal
""")
section('GOAL','Plans, plans.rs, strategy.rs, engines/graph.rs',"""
locked_versions|Structured draft editor, keys and cycles|Drag reparent, tree ordering and milestone editing
B2, B9, B10|Date and time zone, JSON preview, capacity and publishing|Complete multi-day calibration, seasonal and proficiency workflow
locked_versions, annual_to_backup|Immutable snapshots, active pointer, validated hash on restore|-
locked_versions|Direct edit rejected, override approved, applied and reissued|Impact calculation and field coverage
locked_versions, B2|Diff and version history, prior content republished|Verify full UI clone and reversion with resources
locked_versions, annual_to_backup|Known progress and separate evaluated weight|Milestone and ancestor roll-ups
""")
section('KNOW','Atlas, ConceptGrid, GraphExchange, Learning, learning.rs, execution.rs, engines/graph.rs',"""
B8, specified_volume|Real node rendered by worker, capped projection|Expanded graph, keyboard, filter and large graph interaction
knowledge_and_dags|Prerequisite and containment cycle rejection with related cycles allowed|Verify every relation type through edit and import
knowledge_and_dags|Graph validation, incomplete prerequisite view|Transitive paths, ordering and override coverage
knowledge_and_dags|Self report stays unknown, assessment evidence counts|Age and last review display coverage
B8, intervals_and_atomic_import|JSON reader and shared bulk transaction|Full graph round-trip, external links and rollback cases
""")
section('STUDY','Learning, learning.rs, Records',"""
knowledge_and_dags|Separate course coverage and evidence counts|Full-course counts beyond cap, imbalance suggestions
manual_session, annual_to_backup|Manual overlap rejected, timed study persisted|Verify bookmark continuation across resources
annual_to_backup|Outcome and task completion from focus|Checklist flow and fast finish timing
B5|Problem records with unique keys and outcomes|Unique versus independent analytics and retry flow
knowledge_and_dags|Assessment, rubric and explicit evidence|Attachments and comparability of test types
V2, search_dashboard|Sanitized math preview and normalized note search|Markdown round-trip and WebView2 export
""")
section('DAY','Execution, execution.rs, engines/schedule.rs',"""
B3, planner|Task editor and dependencies with completion|Full list and area filter coverage
planner, capacity, B9|Bounded preview, accept and stale guard|Mode-specific override UX and slot edits
planner, B3|Done confirmed once after two calls, persistent reopen control|Verify all status transitions, defer and overdue boundaries
planner|Cycle rejection and explicit split implementation|Bulk actions, ordering and general undo
recurrence|Materialization by occurrence key|Habit pause, resume, exception and whole-series tests
capacity, planner|Fixed subtraction, reserve, conflicts and cap|Optional stretch blocks and explicit manual constraints
""")
section('CAL','Execution, execution.rs, contracts/ics.ts',"""
B5, V4|Local date fields and day, 7, 31 and 90 day lists|Calendar-aligned month and week grids, all-day tests
recurrence, explicit_deadline_and_all_day|Occurrence move, all-day bounds and capacity|Pointer resize and conflict matrix
V3|ICS parser, UID handling and basic rules|Series, exceptions and full recurrence round-trip
recurrence, dst_fold_gap_and_month_end|DST interval and stable keys|Native sleep and countdown rollover
""")
section('FOCUS','Behavior, focus.rs, app/native.tsx',"""
focus_unique_pause_and_capture, concurrent_start_and_approval, B4|Single timer, quick action and pause/resume|Verify Pomodoro and breaks through native UI
B4, PE|Quick capture and full-screen command|Windows widget, resource launch and topmost behavior
interrupted|Reopen, gap and clock rollback require reconciliation|Native suspend, forced termination and clock changes
focus_unique_pause_and_capture, annual_to_backup|Retry-safe finish and one ledger entry|Verify timed rest and continue workflow
""")
section('PROJ','Research, ExperimentComparison, research.rs',"""
conversion_archive|One active research project cap and explicit override|Full milestone and budget lifecycle
B5|Workflow stage fields with reason guard|Verify jumps, reversal and history
conversion_archive|Negative result retained after archive|Comparison, artifact and metadata workflow QA
conversion_archive|Negative result requires lesson and next action|Decomposition prompts across every project state
managed, PE|Resource link and restricted file selection|Folder links, Git metadata and Windows opening
""")
section('LANG','Learning, learning.rs',"""
B5|Language records and editable templates|Initial activation, plan independence and templates QA
knowledge_and_dags|Shared assessment service|Language-specific samples and CEFR evidence controls
intervals_and_atomic_import, V6|Arabic card persisted, grading and formula escaping|Two directions, CSV dedupe and round-trip testing
B5|Language-linked session and skill records|Separate time, output, exam and review summaries
""")
section('IDEA','Research, Home, research.rs',"""
B4, B6|Keyboard capture and focus preservation|Windows tray and hotkey checks
conversion_archive|Eligibility date and explicit early override|Review prompts, scoring and goal linkage
conversion_archive|Cap, override, link and duplicate protection|Verify archive, search and conversion through UI
""")
section('RES','Learning, files.rs, desktop/mod.rs',"""
B5|Resource and relation forms|Duplicate detection and grouped browsing
managed, archive_roundtrip|Managed hash verified and linked file excluded|Missing-file recovery, relink and cleanup
intervals_and_atomic_import, managed|Bad URL rejected and modified managed file blocked|Windows picker, reparse and browser checks
""")
section('ANA','Home, Behavior, reports.rs, allocation.rs',"""
annual_to_backup, complete_weeks_require_evidence|Scoped session time and outputs, other totals labeled global|Full linked goal filtering and metric definitions
B5|Cumulative SVG, heatmap, allocation bars and tables|Milestone, assessment and chapter series
drift, complete_weeks_require_evidence|Two completed windows, thresholds, exception suppression|Separate adjusted allocation and explanation for each exception
annual_to_backup, interrupted|Actual seconds match ledger after restart, first vs latest day revision|Verify changes to strategic baseline across historical periods
""")
section('REV','Behavior, Execution, reports.rs, strategy.rs, contracts/review.ts',"""
recovery, annual_to_backup|Weekly snapshot and five report kinds|Calendar periods, reminders and all cadences
annual_to_backup|Saved weekly decision survives restore|Risk explanation, revisions and review lineage
V5|Escaped offline printable HTML, Markdown and skip action|Next-week proposal and native print test
""")
section('REC','Behavior, Execution, reports.rs, navigation.rs',"""
recovery|Three missed planned days trigger, pause suppresses|Long gaps, missing-data prompt and non-study activity
recovery, explicit_deadline_and_all_day|Preview rolls back and fixed cancellation denied|Split and obsolete occurrence cases
recovery|Confirmed snapshot and day version persisted|Return to last resource and pause/resume lifecycle
""")
section('JOUR','Research, dashboard.rs, persistence/mod.rs',"""
B5, search_dashboard|Journal editor and search opt-in|Explicit mood toggle, links and export checks
journal_privacy, search_dashboard|Dashboard, search and audit exclude private body by default|Windows lock-screen and notification checks
""")
section('SET','Settings, Data, app/native.tsx',"""
B1, B10|Locale, local time zone and persisted preferences|All ranges, defaults, settings migration and reset QA
B5, PE|Native toggles, snooze and category settings|Windows opt-in behavior and conflict recovery
archive_roundtrip, B7|Preview, verify, replace and retention logic|External automatic destination, progress and cancellation
envelope_and_trash, deletion_gates|Trash, restore, purge guards and audit|Storage usage, missing file and dependency details
empty_isolated_restart, archive_roundtrip|Separate workspace directories, typed reset with safety backup|Independent demo removal and native switch test
B5|Offline Persian guide, notices, health and diagnostic download|Verify native export and resolve missing license files
B1, B5|User settings and future sync label|Verify all optional toggles
""")
section('WIN','desktop/mod.rs, app/native.tsx, tauri.conf.json, cleanup.nsh, windows-smoke.ps1',"""
PE|Single-instance plugin with foreground callback|Windows second-launch test
PE|Open, Start/Resume, Capture, Quit and optional hide|Windows tray and timer continuity
PE|Autolaunch status and controls|Windows registry and uninstall test
PE|Resizable companion, monitor check and on-top toggle|Windows monitor removal, positioning and memory
PE|Configurable shortcuts and conflict status|Windows collision and re-registration
PE, silence_digest|Generic native digest and snooze service|Windows delivery, CTA and fallback
interrupted, PE|Clock gap detection on checkpoint|Windows suspend and resume
PE|Window state plugin and saved theme|Windows multi-monitor and DPI
PE, NSIS|Per-user QA build with embedded Evergreen runtime|Windows clean install, upgrade and uninstall
B5, B6|Primary keyboard paths and font size|Windows keyboard, screen reader, scaling and motion
""")
section('NOT','notifications.rs, focus.rs, desktop/mod.rs',"""
silence_digest|Morning, task, review, calendar and timer paths|Recurring events, recovery and anomaly triggers
silence_digest|Midnight quiet period and one digest|Caps, snooze and category changes with pending reminders
PE, interrupted|Rust scheduler with wake on mutations and periodic check|Nearest-due scheduling and native resume
PE, journal_privacy|Generic message body containing no record text|Windows lock screen and detailed opt-in
""")
section('ENG','application/, engines/',"""
locked_versions, atomic_invalid, concurrent_start_and_approval|Change guard and immutable history|Effective dates and review policies
capacity|90 minus 30 minus 10 yields 50, rested day zero, 1000 overlap cases|Multiple zones, midnight and exception matrix
planner|Stable scored candidates and preview digest|Auto-split, stretch, manual constraints and explanation
knowledge_and_dags, planner|Independent DAG checks and hard blockers|Transitive readiness, soft overrides and fuzz tests
locked_versions, knowledge_and_dags|Evaluated weights, study output and evidence|Parent aggregation, coverage imbalance and missing data
intervals_and_atomic_import|Stage, due scheduling and retry idempotency|Capacity-limited queue and full outcome matrix
drift, complete_weeks_require_evidence|15 percent example and exception-aware two-week trigger|Adjusted targets and imbalance rules
recovery|Preview savepoint, atomic defer with immutable day|Expired recurrence classification and interruption edges
focus_unique_pause_and_capture, interrupted|Confirmed time ledger and uncertain reconciliation|Windows clock and real kill
search_dashboard, annual_to_backup|Normalized search and review snapshot|History scope, search indexing and all report fields
""")
section('DATA','persistence/mod.rs, backup/mod.rs',"""
empty_isolated_restart, PE|App-local subdirectories and transactional persistence|Windows file locks, traffic and upgrade
archive_roundtrip, interrupted_restore_and_auto|Consistent SQLite backup and one dirty daily archive|Retention boundaries, automatic external path, cancel and disk failure
hostile_and_corrupt, archive_roundtrip|Staging, hashes, schema, rollback and attachment checks|Old backup migration, count and size fuzzing, Windows reparse cases
""")
section('SEC','capabilities/, desktop/mod.rs, Learning',"""
V2, retry_stale_and_injection, hostile_and_corrupt|CSP, field validation, sanitized notes and archive guards|Native permission audit, paths and penetration-resistance review
""")
section('SYNC','sync/mod.rs, persistence/mod.rs',"""
envelope_and_trash|Versioned local envelope, duplicate rejection and tombstones|Verify ordering under restore, purge and multi-device import boundary
""")
section('NFR','desktop/, tests/stress.rs, scripts/',"""
PE, NSIS|x64 GUI binary compiled and packaged|Windows 10 and 11 compatibility
B1–10|Local harness and bundled assets|Windows offline workflows and network trace
specified_volume|Backend timings in TEST_REPORT|Windows cold, warm, CPU and working set
specified_volume|Specified volumes, 500-node bound and query timing|Windows graph and dashboard interactivity
interrupted, upgrade_then_corrupt_checksum, interrupted_restore_and_auto|Simulated failure paths|Windows low disk, OS kill and sleep
PE|60-second idle wake and timer deadlines|Windows idle profiling and listener lifetime
B1, B5–6, V2, V4|RTL, keyboard, mixed text and leap date|Windows 200 percent scaling, high contrast and keyboard audit
lint, Clippy, audit|Static checks pass, see audit report|Broader generative testing and maintenance warnings
journal_privacy, PE|Local-only data service, generic notifications|Windows outbound trace and permissions
B4, B6|Capture and finish exercised|Timed usability study and native navigation
""")
section('AT','',"""
DASH:empty_isolated_restart, B5, B10|Empty Draft entry and time zone confirmation|Complete native onboarding
GOAL:locked_versions, annual_to_backup|Reopen published plan and verify snapshot on restore|-
GOAL:locked_versions|Direct change denied and versioned override succeeds|-
GOAL:atomic_invalid|Missing area, goal cycle and unknown property leave no changes|-
GOAL:B9, concurrent_start_and_approval|Canonical snapshot reimport to second database remains Draft|Browser download and reimport with all optional fields
DAY:planner, B3|One TaskCompleted after repeated calls and reopen|-
DAY:planner|Three-task cycle rejected inside transaction|-
KNOW:knowledge_and_dags|Related cycle allowed, two DAG types protected|-
DAY:capacity|50 minutes after reserve, rest zero|-
DAY:planner, explicit_deadline_and_all_day|Fixed cutoff conflicts and due dates retained after acceptance|-
CAL:recurrence|Moved instance keeps original key after reopen|-
CAL:recurrence, dst_fold_gap_and_month_end|DST gap, earlier fold, January skip, leap-month end and zone switch|-
FOCUS:focus_unique_pause_and_capture|Single study entry and no inferred evidence|-
KNOW:knowledge_and_dags|Unassessed to self-report to assessment evidence|-
GOAL:locked_versions|Known 100 percent with evaluated weight 25 percent|-
STUDY:intervals_and_atomic_import, review_calendar_outcomes|Retry leaves one log and all four outcomes use local days across DST|-
ANA:drift, complete_weeks_require_evidence|15 percent, no data, both-week recommendation and suppression|Adjusted allocation comparison
REC:recovery|Three missed dates and an explicit pause, no preview mutation|Seven-day case and fixed-deadline disposition
FOCUS:focus_unique_pause_and_capture|10 plus 12 confirmed seconds, 60 paused|-
FOCUS:interrupted|Recovered session excludes uncertain time pending correction|Native kill, sleep and rollback
IDEA:focus_unique_pause_and_capture, B4|Idea saved without terminating focus|-
IDEA:conversion_archive|Override permitted at cap with duplicate guard|-
PROJ:conversion_archive|Negative result remains after archive|Experiment report export and attachment verification
STUDY:V2|Arabic text, math rendered, hostile HTML removed|Windows bidi layout and font verification
UI:search_dashboard, B6|Arabic glyphs and digit variants match, title unchanged|-
DATA:archive_roundtrip|Point-in-time snapshot and linked exclusion|Concurrent changes while creating large backup
DATA:hostile_and_corrupt|Malformed paths, symlink, hash, schema and truncation rejected|-
DATA:archive_roundtrip|Fresh directory, managed content and database integrity verified|-
DATA:upgrade_then_corrupt_checksum|Simulated v1 upgraded to v5, checksum mismatch stops open|Mid-migration interruption and recovery UI
NFR:B1–10|Local Rust transport exercised|Windows disconnected network and traffic checks
WIN:PE|Tray and single-instance compiled|Windows relaunch with timer and actual Quit
NOT:silence_digest|Quiet hour, digest and duplicate suppression|Windows resume, DND and real delivery
WIN:PE|Hotkey, companion and autostart code linked|Windows registration and conflict cases
WIN:NSIS|Runtime payload matches standalone distribution|Windows offline install with WebView2 absent
SET:empty_isolated_restart|Separate demo and production task lists|Cross-workspace analytics, exports and switches
SEC:retry_stale_and_injection, V2, hostile_and_corrupt|Column attack, HTML and archive paths rejected|Windows file and IPC permissions
NFR:specified_volume|Measured query timings and bounded graph projection|Windows startup, RAM, CPU, UI latency and graph interactions
SYNC:envelope_and_trash|Codec round-trip and duplicate event rejection|-
DATA:deletion_gates, envelope_and_trash|Task restore, purge guard and history|Goal via strategic version and resource dependency scenarios
ENG:annual_to_backup|Draft through focus, assessment, review, backup, restore and restart with matching report|Windows complete user journey
""")
assert set(ids)==rows.keys(), (set(ids)-rows.keys(),rows.keys()-set(ids))
for key,(classification,checks,observed,open_work) in json.loads((doc/'audit.json').read_text()).items():
    row=rows[key]
    row[0]={'COMPLETE_VERIFIED':'tested','COMPLETE_UNVERIFIED':'implemented','ENVIRONMENT_BLOCKED':'blocked'}.get(classification,'in_progress')
    row[2]+=', '+checks
    row[3]+=' · '+observed
    row[4]=open_work
for key, modules in {
    "SET-01": "Settings, Data, app/native.tsx, preferences.rs, execution.rs",
    "SET-03": "Settings, Data, app/native.tsx, Storage, backup/control.rs, backup/retention.rs",
    "SET-04": "Settings, Data, app/native.tsx, Storage, workspace.rs, files.rs",
    "SET-05": "Settings, Data, app/native.tsx, Storage, workspace.rs",
    "SET-06": "Settings, Data, app/native.tsx, workspace.rs, scripts/notices.py",
    "SET-07": "Settings, Data, app/native.tsx, preferences.rs",
    "DATA-02": "persistence/mod.rs, backup/mod.rs, backup/control.rs, backup/retention.rs",
    "DATA-03": "persistence/mod.rs, backup/mod.rs, workspace.rs, contracts/portable.ts, Storage",
    "SYNC-01": "sync/mod.rs, persistence/mod.rs, backup/mod.rs, lib.rs",
    "ANA-01": "Home, Behavior, reports.rs, allocation.rs, analytics.rs, report_scope.sql, Feedback",
    "ANA-02": "Home, Behavior, reports.rs, allocation.rs, Feedback, contracts/analytics.ts",
    "ANA-04": "Home, Behavior, reports.rs, allocation.rs, analytics.rs, report_slots.sql",
    "REV-01": "Behavior, Execution, reports.rs, strategy.rs, contracts/review.ts, feedback.rs, notifications.rs",
    "REV-02": "Behavior, Execution, reports.rs, strategy.rs, contracts/review.ts, Feedback, feedback.rs",
    "REV-03": "Behavior, Execution, reports.rs, strategy.rs, contracts/review.ts, Feedback, feedback.rs",
    "REC-03": "Behavior, Execution, reports.rs, navigation.rs, focus.rs, feedback.rs, Feedback",
    "JOUR-01": "Research, dashboard.rs, persistence/mod.rs, Settings, Records, search.rs",
    "ENG-10": "application/, engines/, search.rs, analytics.rs, feedback.rs, Home",
    "STUDY-03": "Learning, learning.rs, Records, Academic, academic.rs, focus.rs",
    "STUDY-05": "Learning, learning.rs, Records, Academic, academic.rs, language.rs",
    "PROJ-04": "Research, ExperimentComparison, research.rs, execution.rs",
    "PROJ-05": "Research, ExperimentComparison, research.rs, files.rs, desktop/mod.rs",
    "LANG-02": "Learning, learning.rs, Academic, academic.rs, files.rs",
    "LANG-03": "Learning, learning.rs, Academic, language.rs, contracts/cards.ts",
    "LANG-04": "Learning, learning.rs, Academic, language.rs",
    "IDEA-02": "Research, Home, research.rs",
    "RES-01": "Learning, files.rs, desktop/mod.rs, Academic, library.rs",
    "RES-02": "Learning, files.rs, desktop/mod.rs, Academic, backup/mod.rs"
}.items():
    rows[key][1]=modules
preamble="""# AXIOM V1 implementation status

QA7.1 retains schema 9 and migrates sparse user preferences on save. REQUIREMENTS_TRACEABILITY.md maps these rows to the requested audit classes and dependencies. RELEASE_READINESS.md lists every open item. Run python3 scripts/trace.py and python3 scripts/status.py after updating docs/audit.json.

**Release blocked.** No requirement has been waived. The specification in SPEC.md governs each row. A tested row means the named scenario passed at the stated layer. It does not certify packaged Windows behavior. Implemented means code exists and targeted verification is pending. In progress identifies partial implementation or partial evidence. Blocked identifies the next native check. Unlisted subcases remain unverified. No completion percentage is inferred.

Feature names refer to src/features/*.tsx. App, styles, contracts and components are under src/. Rust services are in src-tauri/src/application/, with engines, persistence, desktop, sync and backup as siblings. For AT rows the code column identifies the owning feature. Shared forms and the IPC router also apply.

Test names resolve to functions in src-tauri/tests. B1 to B57 refer to tests/ui.spec.ts in file order, V1 to V6 to tests/core.test.tsx. B5 is navigation and layout evidence only. PE and NSIS refer to the original cross-build. The hosted Windows check installs the MSVC package on Windows Server. It verifies process and database lifecycle. Its scope excludes desktop interaction on Windows 10 and 11. See TEST_REPORT.md and WINDOWS_QA.md for methods and pending checks.

Requirement | Status | Code | Test | Evidence | Blocker
---|---|---|---|---|---
"""
(doc/'IMPLEMENTATION_STATUS.md').write_text(preamble+"".join('| '+' | '.join([i]+rows[i])+' |\n' for i in ids))
print('Specification IDs accounted for:',len(ids))
