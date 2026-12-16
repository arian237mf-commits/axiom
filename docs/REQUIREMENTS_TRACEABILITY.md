# V1 traceability

A verified case applies to the named layer and inputs. A route sweep proves navigation only. A compiled shell alone provides no native execution evidence. B and V references resolve in TEST_REPORT.md. IMPLEMENTATION_STATUS.md retains the original development vocabulary. The audit classifications here take precedence for release decisions.

Requirement | Audit class | Dependencies | Module | Evidence source | Observed scope | Defect or next check
---|---|---|---|---|---|---
| UI-01 | ENVIRONMENT_BLOCKED | DATA-01 | app/main.tsx, Home, styles/main.css | B5 | 17 routes at two viewport sizes | Windows DPI matrix and populated layouts |
| UI-02 | PARTIAL | DATA-01 | app/main.tsx, Home, styles/main.css | B1, B5 | RTL to LTR and route sweep | Contrast, area palette and high contrast QA |
| UI-03 | PARTIAL | DATA-01 | app/main.tsx, Home, styles/main.css | B6, V1 | Keyboard capture, search and named modal | Undo coverage, screen readers and keyboard audit |
| UI-04 | COMPLETE_UNVERIFIED | DATA-01 | app/main.tsx, Home, styles/main.css | B3–5 | Navigation groups and dedicated execution pages | Verify distraction-free flows on Windows |
| UI-05 | PARTIAL | DATA-01 | app/main.tsx, Home, styles/main.css | B6, search_dashboard | Normalized search plus route links | Saved views, full breadcrumb and deep links |
| DASH-01 | COMPLETE_UNVERIFIED | DAY-02, ENG-05, ENG-07 | Home, dashboard.rs | B5, annual_to_backup | Draft CTA and three-priority query with a real committed task | Verify every mission, phase and one-click state |
| DASH-02 | COMPLETE_UNVERIFIED | DAY-02, ENG-05, ENG-07 | Home, dashboard.rs | search_dashboard, annual_to_backup | Local report, calendar, area and queue summaries | Verify weekly output and deadline cases together |
| DASH-03 | PARTIAL | DAY-02, ENG-05, ENG-07 | Home, dashboard.rs | B5 | Visibility preferences, reversal and report API | Period control, precise drill-down and latest backup indicator |
| DASH-04 | PARTIAL | DAY-02, ENG-05, ENG-07 | Home, dashboard.rs | search_dashboard, specified_volume | Empty state gives unknown drift, 50000 due | Check action prompts on incomplete logging |
| MAP-01 | PARTIAL | GOAL-01 | Plans, execution.rs | B2, vision_scenarios | Dated axis, three scales and range guard | Populated multi-year navigation and dependency rendering |
| MAP-02 | COMPLETE_UNVERIFIED | GOAL-01 | Plans, execution.rs | vision_scenarios | Two scenarios and cycle rejection without creating a version | Verify switching and comparison interactions |
| MAP-03 | PARTIAL | GOAL-01 | Plans, execution.rs | B2 | Expandable details and Goals navigation | Direct selection of linked goal |
| GOAL-01 | PARTIAL | ENG-01, ENG-05 | Plans, plans.rs, engines/graph.rs | locked_versions | Structured draft editor, keys and cycles | Drag reparent, tree ordering and milestone editing |
| GOAL-02 | PARTIAL | ENG-01, ENG-05 | Plans, plans.rs, engines/graph.rs | B2, B9, B10 | Date and time zone, JSON preview, capacity and publishing | Complete multi-day calibration, seasonal and proficiency workflow |
| GOAL-03 | COMPLETE_VERIFIED | ENG-01, ENG-05 | Plans, plans.rs, engines/graph.rs | locked_versions, annual_to_backup | Immutable snapshots, active pointer, validated hash on restore | — |
| GOAL-04 | PARTIAL | ENG-01, ENG-05 | Plans, plans.rs, engines/graph.rs | locked_versions | Direct edit rejected, override approved, applied and reissued | Impact calculation and field coverage |
| GOAL-05 | COMPLETE_UNVERIFIED | ENG-01, ENG-05 | Plans, plans.rs, engines/graph.rs | locked_versions, B2 | Diff and version history, prior content republished | Verify full UI clone and reversion with resources |
| GOAL-06 | PARTIAL | ENG-01, ENG-05 | Plans, plans.rs, engines/graph.rs | locked_versions, annual_to_backup | Known progress and separate evaluated weight | Milestone and ancestor roll-ups |
| KNOW-01 | PARTIAL | ENG-04 | Atlas, Learning, learning.rs, engines/graph.rs | B8, specified_volume | Real node rendered by worker, capped projection | Expanded graph, keyboard, filter and large graph interaction |
| KNOW-02 | COMPLETE_UNVERIFIED | ENG-04 | Atlas, Learning, learning.rs, engines/graph.rs | knowledge_and_dags | Prerequisite and containment cycle rejection with related cycles allowed | Verify every relation type through edit and import |
| KNOW-03 | PARTIAL | ENG-04 | Atlas, Learning, learning.rs, engines/graph.rs | knowledge_and_dags | Graph validation, incomplete prerequisite view | Transitive paths, ordering and override coverage |
| KNOW-04 | PARTIAL | ENG-04 | Atlas, Learning, learning.rs, engines/graph.rs | knowledge_and_dags | Self report stays unknown, assessment evidence counts | Age and last review display coverage |
| KNOW-05 | PARTIAL | ENG-04 | Atlas, Learning, learning.rs, engines/graph.rs | B8, intervals_and_atomic_import | JSON reader and shared bulk transaction | Full graph round-trip, external links and rollback cases |
| STUDY-01 | PARTIAL | KNOW-04, ENG-06 | Learning, learning.rs, Records | knowledge_and_dags, coverage_includes_offscreen_topics | Separate course coverage and evidence counts · Fixed and retested — Only rendered topics counted | Coverage alerts and course map QA pending |
| STUDY-02 | COMPLETE_UNVERIFIED | KNOW-04, ENG-06 | Learning, learning.rs, Records | manual_session, annual_to_backup | Manual overlap rejected, timed study persisted | Verify bookmark continuation across resources |
| STUDY-03 | PARTIAL | KNOW-04, ENG-06 | Learning, learning.rs, Records | annual_to_backup | Outcome and task completion from focus | Checklist flow and fast finish timing |
| STUDY-04 | PARTIAL | KNOW-04, ENG-06 | Learning, learning.rs, Records | B5 | Problem records with unique keys and outcomes | Unique versus independent analytics and retry flow |
| STUDY-05 | PARTIAL | KNOW-04, ENG-06 | Learning, learning.rs, Records | knowledge_and_dags | Assessment, rubric and explicit evidence | Attachments and comparability of test types |
| STUDY-06 | PARTIAL | KNOW-04, ENG-06 | Learning, learning.rs, Records | V2, search_dashboard | Sanitized math preview and normalized note search | Markdown round-trip and WebView2 export |
| DAY-01 | PARTIAL | ENG-02, ENG-03 | Execution, execution.rs, engines/schedule.rs | B3, planner | Task editor and dependencies with completion | Full list and area filter coverage |
| DAY-02 | PARTIAL | ENG-02, ENG-03 | Execution, execution.rs, engines/schedule.rs | planner, capacity, B9 | Bounded preview, accept and stale guard | Mode-specific override UX and slot edits |
| DAY-03 | COMPLETE_UNVERIFIED | ENG-02, ENG-03 | Execution, execution.rs, engines/schedule.rs | planner, B3 | Done confirmed once after two calls, persistent reopen control | Verify all status transitions, defer and overdue boundaries |
| DAY-04 | PARTIAL | ENG-02, ENG-03 | Execution, execution.rs, engines/schedule.rs | planner | Cycle rejection and explicit split implementation | Bulk actions, ordering and general undo |
| DAY-05 | PARTIAL | ENG-02, ENG-03 | Execution, execution.rs, engines/schedule.rs | recurrence, inherited_deadline_and_cancelled_state | Materialization by occurrence key · Fixed and retested — Generated tasks lose timed deadline | Habit and series controls still need full interaction tests |
| DAY-06 | PARTIAL | ENG-02, ENG-03 | Execution, execution.rs, engines/schedule.rs | capacity, planner | Fixed subtraction, reserve, conflicts and cap | Optional stretch blocks and explicit manual constraints |
| CAL-01 | PARTIAL | ENG-02 | Execution, execution.rs, contracts/ics.ts | B5, V4 | Local date fields and day, 7, 31 and 90 day lists | Calendar-aligned month and week grids, all-day tests |
| CAL-02 | PARTIAL | ENG-02 | Execution, execution.rs, contracts/ics.ts | recurrence, explicit_deadline_and_all_day | Occurrence move, all-day bounds and capacity | Pointer resize and conflict matrix |
| CAL-03 | PARTIAL | ENG-02 | Execution, execution.rs, contracts/ics.ts | V3 | ICS parser, UID handling and basic rules | Series, exceptions and full recurrence round-trip |
| CAL-04 | ENVIRONMENT_BLOCKED | ENG-02 | Execution, execution.rs, contracts/ics.ts | recurrence, dst_fold_gap_and_month_end | DST interval and stable keys | Native sleep and countdown rollover |
| FOCUS-01 | COMPLETE_UNVERIFIED | ENG-09 | Behavior, focus.rs, app/native.tsx | focus_unique_pause_and_capture, concurrent_start_and_approval, B4 | Single timer, quick action and pause/resume | Verify Pomodoro and breaks through native UI |
| FOCUS-02 | ENVIRONMENT_BLOCKED | ENG-09 | Behavior, focus.rs, app/native.tsx | B4, PE | Quick capture and full-screen command | Windows widget, resource launch and topmost behavior |
| FOCUS-03 | ENVIRONMENT_BLOCKED | ENG-09 | Behavior, focus.rs, app/native.tsx | interrupted | Reopen, gap and clock rollback require reconciliation | Native suspend, forced termination and clock changes |
| FOCUS-04 | COMPLETE_UNVERIFIED | ENG-09 | Behavior, focus.rs, app/native.tsx | focus_unique_pause_and_capture, annual_to_backup | Retry-safe finish and one ledger entry | Verify timed rest and continue workflow |
| PROJ-01 | PARTIAL | DATA-01 | Research, research.rs | conversion_archive | One active research project cap and explicit override | Full milestone and budget lifecycle |
| PROJ-02 | COMPLETE_UNVERIFIED | DATA-01 | Research, research.rs | B5 | Workflow stage fields with reason guard | Verify jumps, reversal and history |
| PROJ-03 | PARTIAL | DATA-01 | Research, research.rs | conversion_archive | Negative result retained after archive | Comparison, artifact and metadata workflow QA |
| PROJ-04 | PARTIAL | DATA-01 | Research, research.rs | conversion_archive | Negative result requires lesson and next action | Decomposition prompts across every project state |
| PROJ-05 | PARTIAL | DATA-01 | Research, research.rs | managed, PE | Resource link and restricted file selection | Folder links, Git metadata and Windows opening |
| LANG-01 | PARTIAL | STUDY-05, ENG-06 | Learning, learning.rs | B5 | Language records and editable templates | Initial activation, plan independence and templates QA |
| LANG-02 | PARTIAL | STUDY-05, ENG-06 | Learning, learning.rs | knowledge_and_dags | Shared assessment service | Language-specific samples and CEFR evidence controls |
| LANG-03 | PARTIAL | STUDY-05, ENG-06 | Learning, learning.rs | intervals_and_atomic_import, V6 | Arabic card persisted, grading and formula escaping | Two directions, CSV dedupe and round-trip testing |
| LANG-04 | PARTIAL | STUDY-05, ENG-06 | Learning, learning.rs | B5 | Language-linked session and skill records | Separate time, output, exam and review summaries |
| IDEA-01 | ENVIRONMENT_BLOCKED | PROJ-01 | Research, Home, research.rs | B4, B6 | Keyboard capture and focus preservation | Windows tray and hotkey checks |
| IDEA-02 | PARTIAL | PROJ-01 | Research, Home, research.rs | conversion_archive | Eligibility date and explicit early override | Review prompts, scoring and goal linkage |
| IDEA-03 | COMPLETE_UNVERIFIED | PROJ-01 | Research, Home, research.rs | conversion_archive | Cap, override, link and duplicate protection | Verify archive, search and conversion through UI |
| RES-01 | PARTIAL | DATA-01, SEC-01 | Learning, files.rs, desktop/mod.rs | B5 | Resource and relation forms | Duplicate detection and grouped browsing |
| RES-02 | PARTIAL | DATA-01, SEC-01 | Learning, files.rs, desktop/mod.rs | managed, archive_roundtrip | Managed hash verified and linked file excluded | Missing-file recovery, relink and cleanup |
| RES-03 | ENVIRONMENT_BLOCKED | DATA-01, SEC-01 | Learning, files.rs, desktop/mod.rs | intervals_and_atomic_import, managed | Bad URL rejected and modified managed file blocked | Windows picker, reparse and browser checks |
| ANA-01 | PARTIAL | ENG-05, ENG-07 | Home, Behavior, reports.rs | annual_to_backup, complete_weeks_require_evidence | Scoped session time and outputs, other totals labeled global | Full linked goal filtering and metric definitions |
| ANA-02 | PARTIAL | ENG-05, ENG-07 | Home, Behavior, reports.rs | B5 | Cumulative SVG, heatmap, allocation bars and tables | Milestone, assessment and chapter series |
| ANA-03 | PARTIAL | ENG-05, ENG-07 | Home, Behavior, reports.rs | drift, complete_weeks_require_evidence | Two completed windows, thresholds, exception suppression | Separate adjusted allocation and explanation for each exception |
| ANA-04 | COMPLETE_UNVERIFIED | ENG-05, ENG-07 | Home, Behavior, reports.rs | annual_to_backup, interrupted | Actual seconds match ledger after restart, first vs latest day revision | Verify changes to strategic baseline across historical periods |
| REV-01 | PARTIAL | ANA-01, ENG-10 | Behavior, reports.rs, contracts/review.ts | recovery, annual_to_backup | Weekly snapshot and five report kinds | Calendar periods, reminders and all cadences |
| REV-02 | PARTIAL | ANA-01, ENG-10 | Behavior, reports.rs, contracts/review.ts | annual_to_backup | Saved weekly decision survives restore | Risk explanation, revisions and review lineage |
| REV-03 | PARTIAL | ANA-01, ENG-10 | Behavior, reports.rs, contracts/review.ts | V5 | Escaped offline printable HTML, Markdown and skip action | Next-week proposal and native print test |
| REC-01 | PARTIAL | DAY-02, ENG-08 | Behavior, reports.rs | recovery | Three missed planned days trigger, pause suppresses | Long gaps, missing-data prompt and non-study activity |
| REC-02 | PARTIAL | DAY-02, ENG-08 | Behavior, reports.rs | recovery, explicit_deadline_and_all_day | Preview rolls back and fixed cancellation denied | Split and obsolete occurrence cases |
| REC-03 | PARTIAL | DAY-02, ENG-08 | Behavior, reports.rs | recovery | Confirmed snapshot and day version persisted | Return to last resource and pause/resume lifecycle |
| JOUR-01 | PARTIAL | SEC-01 | Research, dashboard.rs, persistence/mod.rs | B5, search_dashboard | Journal editor and search opt-in | Explicit mood toggle, links and export checks |
| JOUR-02 | ENVIRONMENT_BLOCKED | SEC-01 | Research, dashboard.rs, persistence/mod.rs | journal_privacy, search_dashboard | Dashboard, search and audit exclude private body by default | Windows lock-screen and notification checks |
| SET-01 | PARTIAL | DATA-01 | Settings, Data, app/native.tsx | B1, B10 | Locale, local time zone and persisted preferences | All ranges, defaults, settings migration and reset QA |
| SET-02 | ENVIRONMENT_BLOCKED | DATA-01 | Settings, Data, app/native.tsx | B5, PE | Native toggles, snooze and category settings | Windows opt-in behavior and conflict recovery |
| SET-03 | PARTIAL | DATA-01 | Settings, Data, app/native.tsx | archive_roundtrip, B7 | Preview, verify, replace and retention logic | External automatic destination, progress and cancellation |
| SET-04 | PARTIAL | DATA-01 | Settings, Data, app/native.tsx | envelope_and_trash, deletion_gates | Trash, restore, purge guards and audit | Storage usage, missing file and dependency details |
| SET-05 | PARTIAL | DATA-01 | Settings, Data, app/native.tsx | empty_isolated_restart, archive_roundtrip | Separate workspace directories, typed reset with safety backup | Independent demo removal and native switch test |
| SET-06 | COMPLETE_UNVERIFIED | DATA-01 | Settings, Data, app/native.tsx | B5 | Offline Persian guide, notices, health and diagnostic download | Verify native export and resolve missing license files |
| SET-07 | COMPLETE_UNVERIFIED | DATA-01 | Settings, Data, app/native.tsx | B1, B5 | User settings and future sync label | Verify all optional toggles |
| WIN-01 | ENVIRONMENT_BLOCKED | UI-01, Windows x64 | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Single-instance plugin with foreground callback | Windows second-launch test |
| WIN-02 | ENVIRONMENT_BLOCKED | UI-01, Windows x64 | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Open, Start/Resume, Capture, Quit and optional hide | Windows tray and timer continuity |
| WIN-03 | ENVIRONMENT_BLOCKED | UI-01, Windows x64 | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Autolaunch status and controls | Windows registry and uninstall test |
| WIN-04 | ENVIRONMENT_BLOCKED | UI-01, Windows x64 | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Resizable companion, monitor check and on-top toggle | Windows monitor removal, positioning and memory |
| WIN-05 | ENVIRONMENT_BLOCKED | UI-01, Windows x64 | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Configurable shortcuts and conflict status | Windows collision and re-registration |
| WIN-06 | ENVIRONMENT_BLOCKED | UI-01, Windows x64 | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE, silence_digest | Generic native digest and snooze service | Windows delivery, CTA and fallback |
| WIN-07 | ENVIRONMENT_BLOCKED | UI-01, Windows x64 | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | interrupted, PE | Clock gap detection on checkpoint | Windows suspend and resume |
| WIN-08 | ENVIRONMENT_BLOCKED | UI-01, Windows x64 | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Window state plugin and saved theme | Windows multi-monitor and DPI |
| WIN-09 | ENVIRONMENT_BLOCKED | UI-01, Windows x64 | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE, NSIS | Per-user QA build with embedded Evergreen runtime | Windows clean install, upgrade and uninstall |
| WIN-10 | ENVIRONMENT_BLOCKED | UI-01, Windows x64 | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | B5, B6 | Primary keyboard paths and font size | Windows keyboard, screen reader, scaling and motion |
| NOT-01 | PARTIAL | DATA-01, WIN-06 | notifications.rs, focus.rs, desktop/mod.rs | silence_digest | Morning, task, review, calendar and timer paths | Recurring events, recovery and anomaly triggers |
| NOT-02 | PARTIAL | DATA-01, WIN-06 | notifications.rs, focus.rs, desktop/mod.rs | silence_digest | Midnight quiet period and one digest | Caps, snooze and category changes with pending reminders |
| NOT-03 | PARTIAL | DATA-01, WIN-06 | notifications.rs, focus.rs, desktop/mod.rs | PE, interrupted | Rust scheduler with wake on mutations and periodic check | Nearest-due scheduling and native resume |
| NOT-04 | ENVIRONMENT_BLOCKED | DATA-01, WIN-06 | notifications.rs, focus.rs, desktop/mod.rs | PE, journal_privacy | Generic message body containing no record text | Windows lock screen and detailed opt-in |
| ENG-01 | PARTIAL | DATA-01, validated inputs | application/, engines/ | locked_versions, atomic_invalid, concurrent_start_and_approval | Change guard and immutable history | Effective dates and review policies |
| ENG-02 | PARTIAL | DATA-01, validated inputs | application/, engines/ | capacity | 90 minus 30 minus 10 yields 50, rested day zero, 1000 overlap cases | Multiple zones, midnight and exception matrix |
| ENG-03 | PARTIAL | DATA-01, validated inputs | application/, engines/ | planner | Stable scored candidates and preview digest | Auto-split, stretch, manual constraints and explanation |
| ENG-04 | PARTIAL | DATA-01, validated inputs | application/, engines/ | knowledge_and_dags, planner | Independent DAG checks and hard blockers | Transitive readiness, soft overrides and fuzz tests |
| ENG-05 | PARTIAL | DATA-01, validated inputs | application/, engines/ | locked_versions, knowledge_and_dags | Evaluated weights, study output and evidence | Parent aggregation, coverage imbalance and missing data |
| ENG-06 | PARTIAL | DATA-01, validated inputs | application/, engines/ | intervals_and_atomic_import | Stage, due scheduling and retry idempotency | Capacity-limited queue and full outcome matrix |
| ENG-07 | PARTIAL | DATA-01, validated inputs | application/, engines/ | drift, complete_weeks_require_evidence, invalid_distribution_is_unknown | 15 percent example and exception-aware two-week trigger · Fixed and retested — Negative durations and targets accepted by drift helper | Historical and exception-adjusted targets pending |
| ENG-08 | PARTIAL | DATA-01, validated inputs | application/, engines/ | recovery | Preview savepoint, atomic defer with immutable day | Expired recurrence classification and interruption edges |
| ENG-09 | PARTIAL | DATA-01, validated inputs | application/, engines/ | focus_unique_pause_and_capture, interrupted, invalid_duration_and_overstatement | Confirmed time ledger and uncertain reconciliation · Fixed and retested — Time correction exceeds session span | Native clock and resume matrix pending |
| ENG-10 | PARTIAL | DATA-01, validated inputs | application/, engines/ | search_dashboard, annual_to_backup | Normalized search and review snapshot | History scope, search indexing and all report fields |
| DATA-01 | ENVIRONMENT_BLOCKED | SQLite, local filesystem | persistence/mod.rs, backup/mod.rs | empty_isolated_restart, PE | App-local subdirectories and transactional persistence | Windows file locks, traffic and upgrade |
| DATA-02 | PARTIAL | SQLite, local filesystem | persistence/mod.rs, backup/mod.rs | archive_roundtrip, interrupted_restore_and_auto | Consistent SQLite backup and one dirty daily archive | Retention boundaries, automatic external path, cancel and disk failure |
| DATA-03 | PARTIAL | SQLite, local filesystem | persistence/mod.rs, backup/mod.rs | hostile_and_corrupt, archive_roundtrip, previous_releases_and_archives | Staging, hashes, schema, rollback and attachment checks · Validated source schema then staged and verified migration | Windows file locking, reparse testing and size fuzz |
| SEC-01 | ENVIRONMENT_BLOCKED | IPC, capabilities | capabilities/, desktop/mod.rs, Learning | V2, retry_stale_and_injection, hostile_and_corrupt | CSP, field validation, sanitized notes and archive guards | Native permission audit, paths and penetration-resistance review |
| SYNC-01 | PARTIAL | DATA-01, audit | sync/mod.rs, persistence/mod.rs | envelope_and_trash, receipt_binds_payload | Versioned local envelope, duplicate rejection and tombstones · Fixed and retested — Receipt not tied to command or body | Older receipts cannot prove payload identity. They fail closed. |
| NFR-01 | ENVIRONMENT_BLOCKED | Production build, §13 | desktop/, tests/stress.rs, scripts/ | PE, NSIS | x64 GUI binary compiled and packaged | Windows 10 and 11 compatibility |
| NFR-02 | ENVIRONMENT_BLOCKED | Production build, §13 | desktop/, tests/stress.rs, scripts/ | B1–10 | Local harness and bundled assets | Windows offline workflows and network trace |
| NFR-03 | ENVIRONMENT_BLOCKED | Production build, §13 | desktop/, tests/stress.rs, scripts/ | specified_volume | Backend timings in TEST_REPORT | Windows cold, warm, CPU and working set |
| NFR-04 | ENVIRONMENT_BLOCKED | Production build, §13 | desktop/, tests/stress.rs, scripts/ | specified_volume | Specified volumes, 500-node bound and query timing | Windows graph and dashboard interactivity |
| NFR-05 | ENVIRONMENT_BLOCKED | Production build, §13 | desktop/, tests/stress.rs, scripts/ | interrupted, upgrade_then_corrupt_checksum, interrupted_restore_and_auto | Simulated failure paths | Windows low disk, OS kill and sleep |
| NFR-06 | ENVIRONMENT_BLOCKED | Production build, §13 | desktop/, tests/stress.rs, scripts/ | PE | 60-second idle wake and timer deadlines | Windows idle profiling and listener lifetime |
| NFR-07 | ENVIRONMENT_BLOCKED | Production build, §13 | desktop/, tests/stress.rs, scripts/ | B1, B5–6, V2, V4 | RTL, keyboard, mixed text and leap date | Windows 200 percent scaling, high contrast and keyboard audit |
| NFR-08 | PARTIAL | Production build, §13 | desktop/, tests/stress.rs, scripts/ | lint, Clippy, audit | Static checks pass, see audit report | Broader generative testing and maintenance warnings |
| NFR-09 | ENVIRONMENT_BLOCKED | Production build, §13 | desktop/, tests/stress.rs, scripts/ | journal_privacy, PE | Local-only data service, generic notifications | Windows outbound trace and permissions |
| NFR-10 | PARTIAL | Production build, §13 | desktop/, tests/stress.rs, scripts/ | B4, B6 | Capture and finish exercised | Timed usability study and native navigation |
| AT-01 | PARTIAL | DASH-01 | Home, dashboard.rs | empty_isolated_restart, B5, B10 | Empty Draft entry and time zone confirmation | Complete native onboarding |
| AT-02 | COMPLETE_VERIFIED | GOAL-01 | Plans, plans.rs, engines/graph.rs | locked_versions, annual_to_backup | Reopen published plan and verify snapshot on restore | — |
| AT-03 | COMPLETE_VERIFIED | GOAL-01 | Plans, plans.rs, engines/graph.rs | locked_versions | Direct change denied and versioned override succeeds | — |
| AT-04 | COMPLETE_VERIFIED | GOAL-01 | Plans, plans.rs, engines/graph.rs | atomic_invalid, metrics_are_not_goal_keys | Missing area, goal cycle and unknown property leave no changes · Fixed and retested — Draft can reference metric as goal | — |
| AT-05 | PARTIAL | GOAL-01 | Plans, plans.rs, engines/graph.rs | B9, concurrent_start_and_approval | Canonical snapshot reimport to second database remains Draft | Browser download and reimport with all optional fields |
| AT-06 | COMPLETE_VERIFIED | DAY-01 | Execution, execution.rs, engines/schedule.rs | planner, B3 | One TaskCompleted after repeated calls and reopen | — |
| AT-07 | COMPLETE_VERIFIED | DAY-01 | Execution, execution.rs, engines/schedule.rs | planner | Three-task cycle rejected inside transaction | — |
| AT-08 | COMPLETE_VERIFIED | KNOW-01 | Atlas, Learning, learning.rs, engines/graph.rs | knowledge_and_dags | Related cycle allowed, two DAG types protected | — |
| AT-09 | COMPLETE_VERIFIED | DAY-01 | Execution, execution.rs, engines/schedule.rs | capacity | 50 minutes after reserve, rest zero | — |
| AT-10 | COMPLETE_VERIFIED | DAY-01 | Execution, execution.rs, engines/schedule.rs | planner, explicit_deadline_and_all_day | Fixed cutoff conflicts and due dates retained after acceptance | — |
| AT-11 | COMPLETE_VERIFIED | CAL-01 | Execution, execution.rs, contracts/ics.ts | recurrence | Moved instance keeps original key after reopen | — |
| AT-12 | COMPLETE_VERIFIED | CAL-01 | Execution, execution.rs, contracts/ics.ts | recurrence, dst_fold_gap_and_month_end | DST gap, earlier fold, January skip, leap-month end and zone switch | — |
| AT-13 | COMPLETE_VERIFIED | FOCUS-01 | Behavior, focus.rs, app/native.tsx | focus_unique_pause_and_capture | Single study entry and no inferred evidence | — |
| AT-14 | COMPLETE_VERIFIED | KNOW-01 | Atlas, Learning, learning.rs, engines/graph.rs | knowledge_and_dags | Unassessed to self-report to assessment evidence | — |
| AT-15 | COMPLETE_VERIFIED | GOAL-01 | Plans, plans.rs, engines/graph.rs | locked_versions | Known 100 percent with evaluated weight 25 percent | — |
| AT-16 | COMPLETE_VERIFIED | STUDY-01 | Learning, learning.rs, Records | intervals_and_atomic_import, review_calendar_outcomes | Retry leaves one log and all four outcomes use local days across DST | — |
| AT-17 | PARTIAL | ANA-01 | Home, Behavior, reports.rs | drift, complete_weeks_require_evidence | 15 percent, no data, both-week recommendation and suppression | Adjusted allocation comparison |
| AT-18 | PARTIAL | REC-01 | Behavior, reports.rs | recovery | Three missed dates and an explicit pause, no preview mutation | Seven-day case and fixed-deadline disposition |
| AT-19 | COMPLETE_VERIFIED | FOCUS-01 | Behavior, focus.rs, app/native.tsx | focus_unique_pause_and_capture | 10 plus 12 confirmed seconds, 60 paused | — |
| AT-20 | ENVIRONMENT_BLOCKED | FOCUS-01 | Behavior, focus.rs, app/native.tsx | interrupted | Recovered session excludes uncertain time pending correction | Native kill, sleep and rollback |
| AT-21 | COMPLETE_VERIFIED | IDEA-01 | Research, Home, research.rs | focus_unique_pause_and_capture, B4 | Idea saved without terminating focus | — |
| AT-22 | COMPLETE_VERIFIED | IDEA-01 | Research, Home, research.rs | conversion_archive | Override permitted at cap with duplicate guard | — |
| AT-23 | PARTIAL | PROJ-01 | Research, research.rs | conversion_archive | Negative result remains after archive | Experiment report export and attachment verification |
| AT-24 | ENVIRONMENT_BLOCKED | STUDY-01 | Learning, learning.rs, Records | V2 | Arabic text, math rendered, hostile HTML removed | Windows bidi layout and font verification |
| AT-25 | COMPLETE_VERIFIED | UI-01 | app/main.tsx, Home, styles/main.css | search_dashboard, B6 | Arabic glyphs and digit variants match, title unchanged | — |
| AT-26 | PARTIAL | DATA-01 | persistence/mod.rs, backup/mod.rs | archive_roundtrip | Point-in-time snapshot and linked exclusion | Concurrent changes while creating large backup |
| AT-27 | COMPLETE_VERIFIED | DATA-01 | persistence/mod.rs, backup/mod.rs | hostile_and_corrupt | Malformed paths, symlink, hash, schema and truncation rejected | — |
| AT-28 | COMPLETE_VERIFIED | DATA-01 | persistence/mod.rs, backup/mod.rs | archive_roundtrip | Fresh directory, managed content and database integrity verified | — |
| AT-29 | PARTIAL | DATA-01 | persistence/mod.rs, backup/mod.rs | upgrade_then_corrupt_checksum, previous_releases_and_archives, migration_fails_atomically | Simulated v1 upgraded to v3, checksum mismatch stops open · Versions 1 to 3 and ZIP staging upgraded to 4, failed DDL rolled back | Native recovery UI and package upgrade |
| AT-30 | ENVIRONMENT_BLOCKED | NFR-01 | desktop/, tests/stress.rs, scripts/ | B1–10 | Local Rust transport exercised | Windows disconnected network and traffic checks |
| AT-31 | ENVIRONMENT_BLOCKED | WIN-01 | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Tray and single-instance compiled | Windows relaunch with timer and actual Quit |
| AT-32 | ENVIRONMENT_BLOCKED | NOT-01 | notifications.rs, focus.rs, desktop/mod.rs | silence_digest | Quiet hour, digest and duplicate suppression | Windows resume, DND and real delivery |
| AT-33 | ENVIRONMENT_BLOCKED | WIN-01 | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | PE | Hotkey, companion and autostart code linked | Windows registration and conflict cases |
| AT-34 | ENVIRONMENT_BLOCKED | WIN-01 | desktop/mod.rs, app/native.tsx, scripts/qa.nsi | NSIS | Runtime payload matches standalone distribution | Windows offline install with WebView2 absent |
| AT-35 | PARTIAL | SET-01 | Settings, Data, app/native.tsx | empty_isolated_restart | Separate demo and production task lists | Cross-workspace analytics, exports and switches |
| AT-36 | ENVIRONMENT_BLOCKED | SEC-01 | capabilities/, desktop/mod.rs, Learning | retry_stale_and_injection, V2, hostile_and_corrupt | Column attack, HTML and archive paths rejected | Windows file and IPC permissions |
| AT-37 | ENVIRONMENT_BLOCKED | NFR-01 | desktop/, tests/stress.rs, scripts/ | specified_volume | Measured query timings and bounded graph projection | Windows startup, RAM, CPU, UI latency and graph interactions |
| AT-38 | COMPLETE_VERIFIED | SYNC-01 | sync/mod.rs, persistence/mod.rs | envelope_and_trash | Codec round-trip and duplicate event rejection | — |
| AT-39 | PARTIAL | DATA-01 | persistence/mod.rs, backup/mod.rs | deletion_gates, envelope_and_trash | Task restore, purge guard and history | Goal via strategic version and resource dependency scenarios |
| AT-40 | ENVIRONMENT_BLOCKED | ENG-01 | application/, engines/ | annual_to_backup | Draft through focus, assessment, review, backup, restore and restart with matching report | Windows complete user journey |
