# AXIOM V1 implementation status

**Release blocked.** No requirement has been waived. The specification in SPEC.md governs each row. A tested row means the named scenario passed at the stated layer. It does not certify packaged Windows behavior. Implemented means code exists and targeted verification is pending. In progress identifies partial implementation or partial evidence. Blocked identifies the next native check. Unlisted subcases remain unverified. No completion percentage is inferred.

Feature names refer to src/features/*.tsx. App, styles, contracts and components are under src/. Rust services are in src-tauri/src/application/, with engines, persistence, desktop, sync and backup as siblings. For AT rows the code column identifies the owning feature. Shared forms and the IPC router also apply.

Test names resolve to functions in src-tauri/tests. B1 to B10 refer to tests/ui.spec.ts in file order, V1 to V6 to tests/core.test.tsx. B5 is navigation and layout evidence only. PE is the cross-link and import inspection. NSIS is compilation, archive test and payload comparison only. See TEST_REPORT.md and WINDOWS_QA.md for methods and pending checks.

Requirement | Status | Code | Test | Evidence | Blocker
---|---|---|---|---|---
| UI-01 | blocked | app/main.tsx, Home, styles/main.css | B5 | 17 routes at two viewport sizes | Windows DPI matrix and populated layouts |
| UI-02 | in_progress | app/main.tsx, Home, styles/main.css | B1, B5 | RTL to LTR and route sweep | Contrast, area palette and high contrast QA |
| UI-03 | in_progress | app/main.tsx, Home, styles/main.css | B6, V1 | Keyboard capture, search and named modal | Undo coverage, screen readers and keyboard audit |
| UI-04 | implemented | app/main.tsx, Home, styles/main.css | B3–5 | Navigation groups and dedicated execution pages | Verify distraction-free flows on Windows |
| UI-05 | in_progress | app/main.tsx, Home, styles/main.css | B6, search_dashboard | Normalized search plus route links | Saved views, full breadcrumb and deep links |
| DASH-01 | implemented | Home, dashboard.rs | B5, annual_to_backup | Draft CTA and three-priority query with a real committed task | Verify every mission, phase and one-click state |
| DASH-02 | implemented | Home, dashboard.rs | search_dashboard, annual_to_backup | Local report, calendar, area and queue summaries | Verify weekly output and deadline cases together |
| DASH-03 | in_progress | Home, dashboard.rs | B5 | Visibility preferences, reversal and report API | Period control, precise drill-down and latest backup indicator |
| DASH-04 | in_progress | Home, dashboard.rs | search_dashboard, specified_volume | Empty state gives unknown drift, 50000 due | Check action prompts on incomplete logging |
| MAP-01 | in_progress | Plans, execution.rs | B2, vision_scenarios | Dated axis, three scales and range guard | Populated multi-year navigation and dependency rendering |
| MAP-02 | implemented | Plans, execution.rs | vision_scenarios | Two scenarios and cycle rejection without creating a version | Verify switching and comparison interactions |
| MAP-03 | in_progress | Plans, execution.rs | B2 | Expandable details and Goals navigation | Direct selection of linked goal |
| GOAL-01 | in_progress | Plans, plans.rs, engines/graph.rs | locked_versions | Structured draft editor, keys and cycles | Drag reparent, tree ordering and milestone editing |
| GOAL-02 | in_progress | Plans, plans.rs, engines/graph.rs | B2, B9, B10 | Date and time zone, JSON preview, capacity and publishing | Complete multi-day calibration, seasonal and proficiency workflow |
| GOAL-03 | tested | Plans, plans.rs, engines/graph.rs | locked_versions, annual_to_backup | Immutable snapshots, active pointer, validated hash on restore | — |
| GOAL-04 | in_progress | Plans, plans.rs, engines/graph.rs | locked_versions | Direct edit rejected, override approved, applied and reissued | Impact calculation and field coverage |
| GOAL-05 | implemented | Plans, plans.rs, engines/graph.rs | locked_versions, B2 | Diff and version history, prior content republished | Verify full UI clone and reversion with resources |
| GOAL-06 | in_progress | Plans, plans.rs, engines/graph.rs | locked_versions, annual_to_backup | Known progress and separate evaluated weight | Milestone and ancestor roll-ups |
| KNOW-01 | in_progress | Atlas, Learning, learning.rs, engines/graph.rs | B8, specified_volume | Real node rendered by worker, capped projection | Expanded graph, keyboard, filter and large graph interaction |
| KNOW-02 | implemented | Atlas, Learning, learning.rs, engines/graph.rs | knowledge_and_dags | Prerequisite and containment cycle rejection with related cycles allowed | Verify every relation type through edit and import |
| KNOW-03 | in_progress | Atlas, Learning, learning.rs, engines/graph.rs | knowledge_and_dags | Graph validation, incomplete prerequisite view | Transitive paths, ordering and override coverage |
| KNOW-04 | in_progress | Atlas, Learning, learning.rs, engines/graph.rs | knowledge_and_dags | Self report stays unknown, assessment evidence counts | Age and last review display coverage |
| KNOW-05 | in_progress | Atlas, Learning, learning.rs, engines/graph.rs | B8, intervals_and_atomic_import | JSON reader and shared bulk transaction | Full graph round-trip, external links and rollback cases |
| STUDY-01 | in_progress | Learning, learning.rs, Records | knowledge_and_dags | Separate course coverage and evidence counts | Full-course counts beyond cap, imbalance suggestions |
| STUDY-02 | implemented | Learning, learning.rs, Records | manual_session, annual_to_backup | Manual overlap rejected, timed study persisted | Verify bookmark continuation across resources |
| STUDY-03 | in_progress | Learning, learning.rs, Records | annual_to_backup | Outcome and task completion from focus | Checklist flow and fast finish timing |
| STUDY-04 | in_progress | Learning, learning.rs, Records | B5 | Problem records with unique keys and outcomes | Unique versus independent analytics and retry flow |
| STUDY-05 | in_progress | Learning, learning.rs, Records | knowledge_and_dags | Assessment, rubric and explicit evidence | Attachments and comparability of test types |
| STUDY-06 | in_progress | Learning, learning.rs, Records | V2, search_dashboard | Sanitized math preview and normalized note search | Markdown round-trip and WebView2 export |
| DAY-01 | in_progress | Execution, execution.rs, engines/schedule.rs | B3, planner | Task editor and dependencies with completion | Full list and area filter coverage |
| DAY-02 | in_progress | Execution, execution.rs, engines/schedule.rs | planner, capacity, B9 | Bounded preview, accept and stale guard | Mode-specific override UX and slot edits |
| DAY-03 | implemented | Execution, execution.rs, engines/schedule.rs | planner, B3 | Done confirmed once after two calls, persistent reopen control | Verify all status transitions, defer and overdue boundaries |
| DAY-04 | in_progress | Execution, execution.rs, engines/schedule.rs | planner | Cycle rejection and explicit split implementation | Bulk actions, ordering and general undo |
| DAY-05 | in_progress | Execution, execution.rs, engines/schedule.rs | recurrence | Materialization by occurrence key | Habit pause, resume, exception and whole-series tests |
| DAY-06 | in_progress | Execution, execution.rs, engines/schedule.rs | capacity, planner | Fixed subtraction, reserve, conflicts and cap | Optional stretch blocks and explicit manual constraints |
| CAL-01 | in_progress | Execution, execution.rs, contracts/ics.ts | B5, V4 | Local date fields and day, 7, 31 and 90 day lists | Calendar-aligned month and week grids, all-day tests |
| CAL-02 | in_progress | Execution, execution.rs, contracts/ics.ts | recurrence, explicit_deadline_and_all_day | Occurrence move, all-day bounds and capacity | Pointer resize and conflict matrix |
| CAL-03 | in_progress | Execution, execution.rs, contracts/ics.ts | V3 | ICS parser, UID handling and basic rules | Series, exceptions and full recurrence round-trip |
| CAL-04 | blocked | Execution, execution.rs, contracts/ics.ts | recurrence, dst_fold_gap_and_month_end | DST interval and stable keys | Native sleep and countdown rollover |
| FOCUS-01 | implemented | Behavior, focus.rs, app/native.tsx | focus_unique_pause_and_capture, concurrent_start_and_approval, B4 | Single timer, quick action and pause/resume | Verify Pomodoro and breaks through native UI |
| FOCUS-02 | blocked | Behavior, focus.rs, app/native.tsx | B4, PE | Quick capture and full-screen command | Windows widget, resource launch and topmost behavior |
| FOCUS-03 | blocked | Behavior, focus.rs, app/native.tsx | interrupted | Reopen, gap and clock rollback require reconciliation | Native suspend, forced termination and clock changes |
| FOCUS-04 | implemented | Behavior, focus.rs, app/native.tsx | focus_unique_pause_and_capture, annual_to_backup | Retry-safe finish and one ledger entry | Verify timed rest and continue workflow |
| PROJ-01 | in_progress | Research, research.rs | conversion_archive | One active research project cap and explicit override | Full milestone and budget lifecycle |
| PROJ-02 | implemented | Research, research.rs | B5 | Workflow stage fields with reason guard | Verify jumps, reversal and history |
| PROJ-03 | in_progress | Research, research.rs | conversion_archive | Negative result retained after archive | Comparison, artifact and metadata workflow QA |
| PROJ-04 | in_progress | Research, research.rs | conversion_archive | Negative result requires lesson and next action | Decomposition prompts across every project state |
| PROJ-05 | in_progress | Research, research.rs | managed, PE | Resource link and restricted file selection | Folder links, Git metadata and Windows opening |
| LANG-01 | in_progress | Learning, learning.rs | B5 | Language records and editable templates | Initial activation, plan independence and templates QA |
| LANG-02 | in_progress | Learning, learning.rs | knowledge_and_dags | Shared assessment service | Language-specific samples and CEFR evidence controls |
| LANG-03 | in_progress | Learning, learning.rs | intervals_and_atomic_import, V6 | Arabic card persisted, grading and formula escaping | Two directions, CSV dedupe and round-trip testing |
| LANG-04 | in_progress | Learning, learning.rs | B5 | Language-linked session and skill records | Separate time, output, exam and review summaries |
| IDEA-01 | blocked | Research, Home, research.rs | B4, B6 | Keyboard capture and focus preservation | Windows tray and hotkey checks |
| IDEA-02 | in_progress | Research, Home, research.rs | conversion_archive | Eligibility date and explicit early override | Review prompts, scoring and goal linkage |
| IDEA-03 | implemented | Research, Home, research.rs | conversion_archive | Cap, override, link and duplicate protection | Verify archive, search and conversion through UI |
| RES-01 | in_progress | Learning, files.rs, desktop/mod.rs | B5 | Resource and relation forms | Duplicate detection and grouped browsing |
| RES-02 | in_progress | Learning, files.rs, desktop/mod.rs | managed, archive_roundtrip | Managed hash verified and linked file excluded | Missing-file recovery, relink and cleanup |
| RES-03 | blocked | Learning, files.rs, desktop/mod.rs | intervals_and_atomic_import, managed | Bad URL rejected and modified managed file blocked | Windows picker, reparse and browser checks |
| ANA-01 | in_progress | Home, Behavior, reports.rs | annual_to_backup, complete_weeks_require_evidence | Scoped session time and outputs, other totals labeled global | Full linked goal filtering and metric definitions |
| ANA-02 | in_progress | Home, Behavior, reports.rs | B5 | Cumulative SVG, heatmap, allocation bars and tables | Milestone, assessment and chapter series |
| ANA-03 | in_progress | Home, Behavior, reports.rs | drift, complete_weeks_require_evidence | Two completed windows, thresholds, exception suppression | Separate adjusted allocation and explanation for each exception |
| ANA-04 | implemented | Home, Behavior, reports.rs | annual_to_backup, interrupted | Actual seconds match ledger after restart, first vs latest day revision | Verify changes to strategic baseline across historical periods |
| REV-01 | in_progress | Behavior, reports.rs, contracts/review.ts | recovery, annual_to_backup | Weekly snapshot and five report kinds | Calendar periods, reminders and all cadences |
| REV-02 | in_progress | Behavior, reports.rs, contracts/review.ts | annual_to_backup | Saved weekly decision survives restore | Risk explanation, revisions and review lineage |
| REV-03 | in_progress | Behavior, reports.rs, contracts/review.ts | V5 | Escaped offline printable HTML, Markdown and skip action | Next-week proposal and native print test |
| REC-01 | in_progress | Behavior, reports.rs | recovery | Three missed planned days trigger, pause suppresses | Long gaps, missing-data prompt and non-study activity |
| REC-02 | in_progress | Behavior, reports.rs | recovery, explicit_deadline_and_all_day | Preview rolls back and fixed cancellation denied | Split and obsolete occurrence cases |
| REC-03 | in_progress | Behavior, reports.rs | recovery | Confirmed snapshot and day version persisted | Return to last resource and pause/resume lifecycle |
| JOUR-01 | in_progress | Research, dashboard.rs, persistence/mod.rs | B5, search_dashboard | Journal editor and search opt-in | Explicit mood toggle, links and export checks |
| JOUR-02 | blocked | Research, dashboard.rs, persistence/mod.rs | journal_privacy, search_dashboard | Dashboard, search and audit exclude private body by default | Windows lock-screen and notification checks |
| SET-01 | in_progress | Settings, Data, app/native.tsx | B1, B10 | Locale, local time zone and persisted preferences | All ranges, defaults, settings migration and reset QA |
| SET-02 | blocked | Settings, Data, app/native.tsx | B5, PE | Native toggles, snooze and category settings | Windows opt-in behavior and conflict recovery |
| SET-03 | in_progress | Settings, Data, app/native.tsx | archive_roundtrip, B7 | Preview, verify, replace and retention logic | External automatic destination, progress and cancellation |
| SET-04 | in_progress | Settings, Data, app/native.tsx | envelope_and_trash, deletion_gates | Trash, restore, purge guards and audit | Storage usage, missing file and dependency details |
| SET-05 | in_progress | Settings, Data, app/native.tsx | empty_isolated_restart, archive_roundtrip | Separate workspace directories, typed reset with safety backup | Independent demo removal and native switch test |
| SET-06 | implemented | Settings, Data, app/native.tsx | B5 | Offline Persian guide, notices, health and diagnostic download | Verify native export and resolve missing license files |
| SET-07 | implemented | Settings, Data, app/native.tsx | B1, B5 | User settings and future sync label | Verify all optional toggles |
| WIN-01 | blocked | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Single-instance plugin with foreground callback | Windows second-launch test |
| WIN-02 | blocked | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Open, Start/Resume, Capture, Quit and optional hide | Windows tray and timer continuity |
| WIN-03 | blocked | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Autolaunch status and controls | Windows registry and uninstall test |
| WIN-04 | blocked | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Resizable companion, monitor check and on-top toggle | Windows monitor removal, positioning and memory |
| WIN-05 | blocked | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Configurable shortcuts and conflict status | Windows collision and re-registration |
| WIN-06 | blocked | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE, silence_digest | Generic native digest and snooze service | Windows delivery, CTA and fallback |
| WIN-07 | blocked | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | interrupted, PE | Clock gap detection on checkpoint | Windows suspend and resume |
| WIN-08 | blocked | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Window state plugin and saved theme | Windows multi-monitor and DPI |
| WIN-09 | blocked | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE, NSIS | Per-user QA build with embedded Evergreen runtime | Windows clean install, upgrade and uninstall |
| WIN-10 | blocked | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | B5, B6 | Primary keyboard paths and font size | Windows keyboard, screen reader, scaling and motion |
| NOT-01 | in_progress | notifications.rs, focus.rs, desktop/mod.rs | silence_digest | Morning, task, review, calendar and timer paths | Recurring events, recovery and anomaly triggers |
| NOT-02 | in_progress | notifications.rs, focus.rs, desktop/mod.rs | silence_digest | Midnight quiet period and one digest | Caps, snooze and category changes with pending reminders |
| NOT-03 | in_progress | notifications.rs, focus.rs, desktop/mod.rs | PE, interrupted | Rust scheduler with wake on mutations and periodic check | Nearest-due scheduling and native resume |
| NOT-04 | blocked | notifications.rs, focus.rs, desktop/mod.rs | PE, journal_privacy | Generic message body containing no record text | Windows lock screen and detailed opt-in |
| ENG-01 | in_progress | application/, engines/ | locked_versions, atomic_invalid, concurrent_start_and_approval | Change guard and immutable history | Effective dates and review policies |
| ENG-02 | in_progress | application/, engines/ | capacity | 90 minus 30 minus 10 yields 50, rested day zero, 1000 overlap cases | Multiple zones, midnight and exception matrix |
| ENG-03 | in_progress | application/, engines/ | planner | Stable scored candidates and preview digest | Auto-split, stretch, manual constraints and explanation |
| ENG-04 | in_progress | application/, engines/ | knowledge_and_dags, planner | Independent DAG checks and hard blockers | Transitive readiness, soft overrides and fuzz tests |
| ENG-05 | in_progress | application/, engines/ | locked_versions, knowledge_and_dags | Evaluated weights, study output and evidence | Parent aggregation, coverage imbalance and missing data |
| ENG-06 | in_progress | application/, engines/ | intervals_and_atomic_import | Stage, due scheduling and retry idempotency | Capacity-limited queue and full outcome matrix |
| ENG-07 | in_progress | application/, engines/ | drift, complete_weeks_require_evidence | 15 percent example and exception-aware two-week trigger | Adjusted targets and imbalance rules |
| ENG-08 | in_progress | application/, engines/ | recovery | Preview savepoint, atomic defer with immutable day | Expired recurrence classification and interruption edges |
| ENG-09 | blocked | application/, engines/ | focus_unique_pause_and_capture, interrupted | Confirmed time ledger and uncertain reconciliation | Windows clock and real kill |
| ENG-10 | in_progress | application/, engines/ | search_dashboard, annual_to_backup | Normalized search and review snapshot | History scope, search indexing and all report fields |
| DATA-01 | blocked | persistence/mod.rs, backup/mod.rs | empty_isolated_restart, PE | App-local subdirectories and transactional persistence | Windows file locks, traffic and upgrade |
| DATA-02 | in_progress | persistence/mod.rs, backup/mod.rs | archive_roundtrip, interrupted_restore_and_auto | Consistent SQLite backup and one dirty daily archive | Retention boundaries, automatic external path, cancel and disk failure |
| DATA-03 | in_progress | persistence/mod.rs, backup/mod.rs | hostile_and_corrupt, archive_roundtrip | Staging, hashes, schema, rollback and attachment checks | Old backup migration, count and size fuzzing, Windows reparse cases |
| SEC-01 | blocked | capabilities/, desktop/mod.rs, Learning | V2, retry_stale_and_injection, hostile_and_corrupt | CSP, field validation, sanitized notes and archive guards | Native permission audit, paths and penetration-resistance review |
| SYNC-01 | implemented | sync/mod.rs, persistence/mod.rs | envelope_and_trash | Versioned local envelope, duplicate rejection and tombstones | Verify ordering under restore, purge and multi-device import boundary |
| NFR-01 | blocked | desktop/, tests/stress.rs, scripts/ | PE, NSIS | x64 GUI binary compiled and packaged | Windows 10 and 11 compatibility |
| NFR-02 | blocked | desktop/, tests/stress.rs, scripts/ | B1–10 | Local harness and bundled assets | Windows offline workflows and network trace |
| NFR-03 | blocked | desktop/, tests/stress.rs, scripts/ | specified_volume | Backend timings in TEST_REPORT | Windows cold, warm, CPU and working set |
| NFR-04 | blocked | desktop/, tests/stress.rs, scripts/ | specified_volume | Specified volumes, 500-node bound and query timing | Windows graph and dashboard interactivity |
| NFR-05 | blocked | desktop/, tests/stress.rs, scripts/ | interrupted, upgrade_then_corrupt_checksum, interrupted_restore_and_auto | Simulated failure paths | Windows low disk, OS kill and sleep |
| NFR-06 | blocked | desktop/, tests/stress.rs, scripts/ | PE | 60-second idle wake and timer deadlines | Windows idle profiling and listener lifetime |
| NFR-07 | blocked | desktop/, tests/stress.rs, scripts/ | B1, B5–6, V2, V4 | RTL, keyboard, mixed text and leap date | Windows 200 percent scaling, high contrast and keyboard audit |
| NFR-08 | in_progress | desktop/, tests/stress.rs, scripts/ | lint, Clippy, audit | Static checks pass, see audit report | Broader generative testing and maintenance warnings |
| NFR-09 | blocked | desktop/, tests/stress.rs, scripts/ | journal_privacy, PE | Local-only data service, generic notifications | Windows outbound trace and permissions |
| NFR-10 | in_progress | desktop/, tests/stress.rs, scripts/ | B4, B6 | Capture and finish exercised | Timed usability study and native navigation |
| AT-01 | in_progress | Home, dashboard.rs | empty_isolated_restart, B5, B10 | Empty Draft entry and time zone confirmation | Complete native onboarding |
| AT-02 | tested | Plans, plans.rs, engines/graph.rs | locked_versions, annual_to_backup | Reopen published plan and verify snapshot on restore | — |
| AT-03 | tested | Plans, plans.rs, engines/graph.rs | locked_versions | Direct change denied and versioned override succeeds | — |
| AT-04 | tested | Plans, plans.rs, engines/graph.rs | atomic_invalid | Missing area, goal cycle and unknown property leave no changes | — |
| AT-05 | in_progress | Plans, plans.rs, engines/graph.rs | B9, concurrent_start_and_approval | Canonical snapshot reimport to second database remains Draft | Browser download and reimport with all optional fields |
| AT-06 | tested | Execution, execution.rs, engines/schedule.rs | planner, B3 | One TaskCompleted after repeated calls and reopen | — |
| AT-07 | tested | Execution, execution.rs, engines/schedule.rs | planner | Three-task cycle rejected inside transaction | — |
| AT-08 | tested | Atlas, Learning, learning.rs, engines/graph.rs | knowledge_and_dags | Related cycle allowed, two DAG types protected | — |
| AT-09 | tested | Execution, execution.rs, engines/schedule.rs | capacity | 50 minutes after reserve, rest zero | — |
| AT-10 | tested | Execution, execution.rs, engines/schedule.rs | planner, explicit_deadline_and_all_day | Fixed cutoff conflicts and due dates retained after acceptance | — |
| AT-11 | tested | Execution, execution.rs, contracts/ics.ts | recurrence | Moved instance keeps original key after reopen | — |
| AT-12 | tested | Execution, execution.rs, contracts/ics.ts | recurrence, dst_fold_gap_and_month_end | DST gap, earlier fold, January skip, leap-month end and zone switch | — |
| AT-13 | tested | Behavior, focus.rs, app/native.tsx | focus_unique_pause_and_capture | Single study entry and no inferred evidence | — |
| AT-14 | tested | Atlas, Learning, learning.rs, engines/graph.rs | knowledge_and_dags | Unassessed to self-report to assessment evidence | — |
| AT-15 | tested | Plans, plans.rs, engines/graph.rs | locked_versions | Known 100 percent with evaluated weight 25 percent | — |
| AT-16 | tested | Learning, learning.rs, Records | intervals_and_atomic_import, review_calendar_outcomes | Retry leaves one log and all four outcomes use local days across DST | — |
| AT-17 | in_progress | Home, Behavior, reports.rs | drift, complete_weeks_require_evidence | 15 percent, no data, both-week recommendation and suppression | Adjusted allocation comparison |
| AT-18 | in_progress | Behavior, reports.rs | recovery | Three missed dates and an explicit pause, no preview mutation | Seven-day case and fixed-deadline disposition |
| AT-19 | tested | Behavior, focus.rs, app/native.tsx | focus_unique_pause_and_capture | 10 plus 12 confirmed seconds, 60 paused | — |
| AT-20 | blocked | Behavior, focus.rs, app/native.tsx | interrupted | Recovered session excludes uncertain time pending correction | Native kill, sleep and rollback |
| AT-21 | tested | Research, Home, research.rs | focus_unique_pause_and_capture, B4 | Idea saved without terminating focus | — |
| AT-22 | tested | Research, Home, research.rs | conversion_archive | Override permitted at cap with duplicate guard | — |
| AT-23 | in_progress | Research, research.rs | conversion_archive | Negative result remains after archive | Experiment report export and attachment verification |
| AT-24 | blocked | Learning, learning.rs, Records | V2 | Arabic text, math rendered, hostile HTML removed | Windows bidi layout and font verification |
| AT-25 | tested | app/main.tsx, Home, styles/main.css | search_dashboard, B6 | Arabic glyphs and digit variants match, title unchanged | — |
| AT-26 | in_progress | persistence/mod.rs, backup/mod.rs | archive_roundtrip | Point-in-time snapshot and linked exclusion | Concurrent changes while creating large backup |
| AT-27 | tested | persistence/mod.rs, backup/mod.rs | hostile_and_corrupt | Malformed paths, symlink, hash, schema and truncation rejected | — |
| AT-28 | tested | persistence/mod.rs, backup/mod.rs | archive_roundtrip | Fresh directory, managed content and database integrity verified | — |
| AT-29 | in_progress | persistence/mod.rs, backup/mod.rs | upgrade_then_corrupt_checksum | Simulated v1 upgraded to v3, checksum mismatch stops open | Mid-migration interruption and recovery UI |
| AT-30 | blocked | desktop/, tests/stress.rs, scripts/ | B1–10 | Local Rust transport exercised | Windows disconnected network and traffic checks |
| AT-31 | blocked | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Tray and single-instance compiled | Windows relaunch with timer and actual Quit |
| AT-32 | blocked | notifications.rs, focus.rs, desktop/mod.rs | silence_digest | Quiet hour, digest and duplicate suppression | Windows resume, DND and real delivery |
| AT-33 | blocked | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Hotkey, companion and autostart code linked | Windows registration and conflict cases |
| AT-34 | blocked | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | NSIS | Runtime payload matches standalone distribution | Windows offline install with WebView2 absent |
| AT-35 | in_progress | Settings, Data, app/native.tsx | empty_isolated_restart | Separate demo and production task lists | Cross-workspace analytics, exports and switches |
| AT-36 | blocked | capabilities/, desktop/mod.rs, Learning | retry_stale_and_injection, V2, hostile_and_corrupt | Column attack, HTML and archive paths rejected | Windows file and IPC permissions |
| AT-37 | blocked | desktop/, tests/stress.rs, scripts/ | specified_volume | Measured query timings and bounded graph projection | Windows startup, RAM, CPU, UI latency and graph interactions |
| AT-38 | tested | sync/mod.rs, persistence/mod.rs | envelope_and_trash | Codec round-trip and duplicate event rejection | — |
| AT-39 | in_progress | persistence/mod.rs, backup/mod.rs | deletion_gates, envelope_and_trash | Task restore, purge guard and history | Goal via strategic version and resource dependency scenarios |
| AT-40 | blocked | application/, engines/ | annual_to_backup | Draft through focus, assessment, review, backup, restore and restart with matching report | Windows complete user journey |
