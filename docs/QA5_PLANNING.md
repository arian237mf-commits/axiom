# QA5.1 planning and execution

Schema 7 adds nullable fields for publication date and zone, review policy, recurring durations and paused anchors. Historical rows are unchanged. No installer. [Scoped evidence](evidence/qa51-planning.txt) includes 66 distinct Rust cases, seven frontend cases and 13 Chromium workflows with the SQLite harness. QA5.1 cases A–J use synthetic profiles. B44 exercises keyboard ordering, drag reparenting and stale proposals. B45 resizes a recurring event across midnight. Windows 10 and 11 WebView2 pointer capture and conflict confirmation remain unqualified.

- Original minutes come from task creation history or the first recorded estimate. Partial progress reduces remaining work only. Direct study sessions supply actual seconds, including focus exactly once. The task details offer **Undo split** for new splits with sufficient history. Changed links, evidence, edited children and unsafe restored slots block reversal. Accepted plans retain their original revision.
- **Manage recurrence** keeps completed records and requires a decision on affected started tasks. Cancelling a segment also stops its successors. Inactive exceptions are retained for internal transfer. Calendar import lists duplicate UIDs and requires a mapping or explicit unlink for missing references. ICS supports separate date spans for moved occurrences. Paused rules, inactive exceptions and month-end fallback require internal JSON.
- Approvals are bound to linked state and a transactional projection preview. Effective days use the publication zone and never move behind the preceding version. First accepted days remain anchored. Legacy dates use recorded settings or the original UTC default. Earlier days without a plan are identified as comparisons against the first publication. They have no assigned historical version.
- Each shared observation contributes the mean of its path weights, with the same adjustment to known and total weight. Only explicit assessment, study, result or milestone references coalesce. Unknown measurements stay distinct from zero.

One targeted pass. Two Rust borrow errors stopped compilation before test execution. After correction, only affected stages ran again for segmented cancellation, large-tree interaction, recurring resize and the same-day reference fix. Prior evidence below is historical.

## QA5 baseline

Intermediate source milestone on QA4 schema 6. No installer or schema migration. Synthetic fixtures only. The [case list](evidence/qa5-planning.txt) records 43 Rust cases, six frontend cases and eleven browser workflows. Existing QA4 evidence for other areas remains historical.

Workflow | Observable result | Evidence
---|---|---
A, B | Annual draft survives restart. Exam season caps an accepted week at 60 minutes with 30 per day. | abhi_seasonal_plan_to_week_and_versioned_restoration, B11
C, J | An exam invalidates the prior preview. A fixed deadline yields an empty proposal with reason. Shortening the exam allows a new day revision. | cj_exam_displaces_work_without_double_booking
D, E | Reopening a prerequisite blocks a descendant. Partial work changes remaining minutes without creating a time record. Split keeps links, order and deadline. Stale undo fails. | de_task_remainder_dependency_chain_and_undo, split_preserves_dependencies, lifecycle_undo_keeps_completion_clock
F | Missing, zero, skip and paused dates remain distinct. Future weekdays survive reopening. | f_habit_zero_skip_pause_resume_and_future
G | Browser imports and exports a recurring appointment with a skip and move. Duplicate UID adds no rows. JSON transfer preserves overnight times, time zone and exception anchors. | B43, g_recurrence_export_reimport_exceptions
H, I | Approval changes projected windows and task links. Republishing old content restores them while original accepted days and completed work retain their history. | abhi_seasonal_plan_to_week_and_versioned_restoration, f_versioned_restoration

## Decisions and limits

Periods for the same goal and granularity cannot overlap. Seasonal limits apply on dates in the season using consumption in the configured week. Operational edits to template fields take precedence when they diverge from the previous template. The calendar identifies conflicts with accepted work and offers replanning. A user must accept a replacement. Future recurrence edits segment the rule. In-progress instances that would be invalidated block the change.

ICS supports daily, weekly, selected weekdays and monthly at interval one, date-based or supported end-of-day limits, matching EXDATE and moved instances of the same date span. Unsupported patterns such as COUNT are rejected. Use internal JSON for paused and month-end fallback rules. External workspace links need corresponding local records. See [remaining work](FUNCTIONAL_BLOCKERS.md).

## Verification

One scoped Linux pass with real SQLite and Chromium. The first pass flagged browser test formatting, a nullable resize state and indirect dependencies appearing before direct ones. After repairs, formatting and the affected lint, build, four dependency cases and harness were checked. Browser tests ran once on the repaired bundle. Clippy, rustfmt and the ledger check passed. No client Windows or native pointer qualification was performed.
