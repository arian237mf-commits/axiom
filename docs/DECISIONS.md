# Architecture decision records
## 001 • One local writer
Use the Windows Tauri 2 shell and a platform-neutral Rust library. A mutex serializes work off the webview thread. Use rusqlite with bundled SQLite in place of SQLx. Its synchronous Connection, backup API and user functions allow a single lock across an immediate transaction, clock transitions and a consistent archive. This trades away compile-time query validation. Exercise the statements on real temporary databases. UUID v4, UTC ms, calendar-local ISO dates and IANA zones are canonical.
## 002 • Boundaries
React/strict TS, CSS tokens and native HTML controls with accessible dialogs. Route state and invalidated read snapshots are transient. Browser tests inject a Playwright binding talking over stdio to the same Rust service. No HTTP data service, development listener in production or direct SQL API. Use light SVG and table views where charts are simple to minimize dependencies. Preserve user authored content verbatim in storage. Use an independent workspace directory for demonstration.
## 003 • Delivery
The selected host is Linux. Build the portable library and UI here. Keep Windows dependencies scoped to that target. Do not mark Windows gates green based on browser tests or cross compilation. No signing key supplied. See SPEC §§14–17 for acceptance and release conditions.

## 004 • Annual strategy
One personal series, multiple immutable versions. The draft remains editable in parallel with the published projection. A change request carries the entire schema-whitelisted candidate and expected base. Reverting clones history to a draft and follows the same approval path. The end date is inclusive, one calendar year after the start minus one day (clamp leap day to month end before subtracting). Stable import keys map to UUIDs. Operational seeds are added once on first publication of that key. Plan JSON is canonical in the snapshot and projections support FK navigation. The active pointer determines status without editing history.

## 005 • Execution
Daily proposals use UTC minute windows derived from selected-zone wall time. Subtract the union of fixed blocks and elapsed minutes, reserve after subtraction, then cap. Clock gaps produce DST_GAP, ambiguous times select earlier UTC. Monthly recurrences skip missing days unless last_day is set. Occurrence keys retain original anchors when moved. Generate recurring tasks explicitly on demand to avoid automatic debt. Weekdays use Sunday 0 to Saturday 6. Recheck the complete proposal in the acceptance transaction.

## 006 • Learning and focus
Confirmed study_sessions are the only time ledger. Only assessments backed by a note of evidence and explicit verification establish levels. A flashcard creates a stage-zero item on the chosen local day. Grade uses calendar dates, not elapsed hours. Standalone cards and linked problems or nodes remain separate. Reject overlapping session intervals, including pauses in a focus envelope. The backend checkpoints at 30 seconds, rejects ambiguous intervals after process replacement, clock divergence or a gap over 45 seconds. The timer never infers completion. Local reminders record attempts before dispatch.

## 007 • Representation and UI dependencies

Use React state and a route-wide revision-invalidated snapshot. There is no independently writable frontend cache. This reduces stale derived state and carries the cost of larger re-reads. A shared catalog describes forms in two languages. Commands use Serde with action-specific validation and an outer Zod state check. The UI currently has dynamic JSON fields, so contract tests are essential. CSS variables and native dialog semantics replace a CSS utility toolkit and component library. Use local SVG charts with tabular equivalents, local date helpers and an agenda-style calendar. These choices save dependencies and leave extra work for calendar grids, resizing and accessibility. React Flow with an ELK worker remains the graph renderer.

## 008 • Data protection and local extension

Store a consistent SQLite snapshot and SHA-256 managed files in a stored ZIP under the application lock. Trade archive size for bounded extraction and simpler validation. Check the actual database schema against a fresh migration and reject unsupported versions. A rollback directory protects two directory renames across interruption. Pre-migration copies use the SQLite backup API. They require engineering recovery. Backups and the device outbox contain sensitive content. Ordinary local OS protection is the current trust boundary. Optional archive encryption has not been added. Avoiding a live sync process keeps local-only operation explicit.

## 009 • Reporting and performance

Keep two distinct totals for the first and latest accepted daily revisions. Suppress distribution drift for a filtered subset. Two consecutive completed rolling seven-day periods with sufficient samples can recommend a review. A recorded exception suppresses the recommendation. Shares currently come from the current projection. Historical allocations and adjusted exceptions still require additional work. Use ISO date indexes and a partial index for study outputs. The §13 fixture exposed a correlated scan across topics and sessions. Migration 003 cut the observed service time substantially. Bound the interactive graph projection to 500 nodes and 3000 edges. Normalized parameterized substring queries preserve original text and avoid FTS query syntax. Large, exhaustive search remains a performance risk.

## 010 • Windows engineering delivery

Use a target-specific Tauri shell, LLVM-MinGW and Rust Windows GNU target to produce a real x64 GUI binary on the available Linux host. A separate NSIS per-user QA script embeds Evergreen x64 and the loader. Release optimization level 1 reduced cross-link cost. Static PE inspection, archive test and byte comparisons validate the package contents. They cannot establish Windows behavior. The intended production build remains a Windows x64 MSVC Tauri NSIS build. No release identity, certificate or CI deployment was assumed. The current installer is labeled QA in its filename, welcome page and Start entry. The same app identifier keeps data compatibility possible and requires a separate test account to protect live data.

## 011 • Schema compatibility and command replay

Keep migrations 001–003 byte-for-byte stable. Migration 004 adds tables and indexes without rewriting existing records. Historical archives are compared to the exact schema their manifests name and upgraded only inside staging. A mismatched or previously unbound mutation receipt is rejected. This avoids returning a successful response for a different command. See tests/upgrade.rs, tests/regression.rs and DATABASE_INTEGRITY_REPORT.md.

## 012 • Goal weights and publication

A metric contributes only once to its parent. Child goals and milestones forward their evaluated fraction to the parent. A dependency link describes ordering and never adds a second contribution. Draft periods and goal dependencies use stable plan keys. A superseded plan can be marked archived in a separate table. The immutable version body and evidence survive archive and later changes. Impact counts cover matching open tasks and document differences. The editor does not promise predictive workload estimates.

## 013 • Time and scheduling

Use the configured local week boundary, default Saturday. A seven-day preview can span two such weeks. Use the tighter explicit and strategic weekly limits, subtract the greater of accepted and logged minutes per day, preserve retained assignments and recompute within the write transaction. Mode and manual limits stay within free windows and hard capacity. When redistributing, earlier days can be conservative until later revisions are replaced. The planner never authorizes a strategy change. Persist focus timezone, language and project in a companion row. Legacy sessions with no row use the active timezone. Credit the confirmed duration to the starting day. Avoid duplicate study rows for the same timer.

## 014 • Reviews and evidence

Use the latest dated verified level. A stale flag defaults to 90 days without reducing the level. Preserve date-only review intervals in local time. A custom policy requires eight strictly increasing positive whole days, at most 3,650. Default intervals are 1, 3, 7, 14, 30, 60, 90 and 180. For zero-based stage s, Good schedules interval s and increments by one, Easy schedules interval s+1 and advances by two, Hard decrements by one and uses the reduced stage interval, and Again restarts at zero tomorrow. Clamp stages and indexes to 0–7. Schedule from the grading day even after an absence. The default allowance of 20 attempts per day is adjustable from 1 through 200. A missed item stays due. Review logs preserve actual due dates and transitions independently of future policy edits. Course alerts require explicit scope keys, an exam in the same area and at least 30 percent without documented work.

## 015 • Historical comparisons and missing records

Compare equally weighted calendar days. Prefer the first accepted daily plan version, then the version published by the selected day in the current display zone. Label days without dated targets when current shares are used as a comparison. Average integer basis points using largest remainder and stable ID order to keep 10,000. Temporary allocations never overlap, are kept separate and suppress recommendations during exceptions. Recovery looks beyond the default chart period. An accepted recovery, a later study session or completion of a planned task can end the missed sequence.

## 016 • Windows QA

Supersedes the Linux-only delivery assumption in ADR 010. Use the official Tauri MSVC offline NSIS bundle for the candidate. Validate through a public repository workflow with read-only contents permission, pinned actions, disposable runner and synthetic test profiles. Keep installer artifacts separate from Git history. The build job does not sign the binary or certify client OS, shell accessibility, offline use or interactive readiness.

## 017 • Decisions at a read revision

Use the existing Rust application service as the coordinator. A single read can return the strategy, readiness, ranked feasible blocks, risk reasons, uncertainty and source IDs. Reuse calendar, assessment, allocation and planning queries. Keep forecasts out of execution history until accepted. A route can refresh after the next mutation without maintaining duplicate state.

## 018 • Search budget and reservations

Keep first-fit as the daily incumbent. Bound the frontier and compare weekly trajectories over an isolated savepoint. See SCHEDULER_COMPARISON.md for bounds and observed trade-offs. Stable ordering and an operation limit make acceptance reproducible. A wall clock timeout could choose a different candidate under load. Recheck hard gates at execution time. Preserve existing work outside edited dates. A positive-capacity continuation of an already reserved open task counts only toward inactivity detection and books no new minutes.

## 019 • Identifying shared evidence

Use a validated assessment reference in the existing source field. Merge the normalized weighted contributions associated with that reference once per ancestor, preserving the known fraction independently. Equal notes are insufficient proof of identity. Recover superseded scores from the snapshot and observation events before the next publication sequence. This reuses the device event log and does not change the SQLite schema. See METRICS.md for the rule.

## 020 • Human approval and long absences

Read the complete outstanding set, paginate the view and bind an explicit edit list to a preview. A saved recovery does not delete history. Missed fixed deadlines remain visible. Recurrences can be skipped together. Batch task editing uses the existing change events and base revisions for atomic undo. A changed row invalidates the undo.

## 021 • Separating structure, mastery and comparisons

Keep the original path response order for consumers. Add a stable topological projection and propagate missing ancestors even through previously assessed descendants. Transfer graph structure through versioned JSON and retain personal evidence in backups. Compare assessment series by recorded measurement context and experiments by project, dataset, metric and unit. A missing comparator stays unknown.

## 022 • Windows diagnostics and private data

Separate window presence, post-render title, input-driven title transition, CPU and resident memory. Never count an already active route as proof of interaction. Explicitly configure both WebView2 entry points to limit background activity and avoid inheriting a framework default that disables SmartScreen. Runtime support for browser flags is version dependent. Record owner category, state and port for network observations without recording destinations, command lines, titles supplied by the user or payloads. Keep the offline installer. A smaller entry chunk cannot by itself meet a process-tree budget.

## 023 • Prevent premature acceptance and handle short directory locks

After two browser timeouts on the preliminary Windows run, disable validation while a draft command is pending and require a ready confirmation control before a restore. A delayed-response test holds a real draft reply to exercise the guard. A Windows scanner may briefly prevent directory renaming, so retry only the affected move on specific system errors, preserving the original staging and rollback semantics. The original timeouts did not identify the operating-system cause. The repeated Windows run passed both workflows without removing any assertions.

## 024 • Keep operational decisions independent of report controls

Apply date bucket, area and normalized literal search to the task query before counting and paging. Combine filters with bound values and deterministic ordering. Selecting seven or thirty days changes only the dashboard comparison. A source record opens read-only by ID. Starting a recommended task requires an explicit command. Review items use the study queue. Changing the report period cannot issue a day acceptance or a plan revision.

## 025 • Bounded Atlas views and portable reference choices

Keep ELK in its worker and cache one topology with node coordinates. A cached entry contains no labels, text, progress or assessment values. Re-read those from the current revision. Render only the visible rows and a small margin in the table, with Home, End and arrow-key navigation. Detailed ancestry, history and the card alternative use 25-item windows. The full path is computed on the service side before filtering. These techniques bound visible elements while leaving full traversal costs proportional to data size.

Graph JSON version 1 remains readable. An opt-in bindings array groups source node keys by referenced area or resource and includes its title. Duplicate titles keep separate entries. The destination must explicitly choose a local record or no association. Never trust an external workspace ID. Keep the same bulk DAG check and rollback boundary. Editable concept examples exist only in the preview until confirmation. Text entered by the user may be sensitive, even in a structural export.

## 026 • Repeated attempts and the meaning of independence

A schema 4 reproduction stored two attempts and rejected the next one with CONSTRAINT. A unique index on the grouping key conflated the exercise with an individual attempt. Migration 005 replaces only that index. The record primary key, immutable event identity and request receipt stay unique. Use the original key or first attempt ID for subsequent attempts. Preserve previous classifications. New attempts begin unclassified and can explicitly be marked independent or assisted. Old programs must use a separate pre-upgrade backup. They reject newer schemas.

## 027 • Qualify the distribution and inspect the retained profile

Run Playwright against the built web assets on a fresh loopback listener during Windows qualification. Keep the development server option for iteration. The Windows run at 6b29843 timed out in two browser checks. A timeout alone does not identify the cause. Keep their assertions, timeouts and one-worker execution. After uninstall on the disposable runner, open the retained database read-only and verify version, references, integrity, exercise index and absence of plan versions, assessments, evidence, sessions and tasks.

Use application-scoped WebView2 resolver rules for remote hostnames while retaining loopback and Tauri IPC. This is defense in depth and cannot guarantee network isolation. Attempt native route invocation through UI Automation scoped to the application window. Count a transition only when the destination title changes after the input. Keep the network observations from earlier packages for comparison.

## 028 • Validate existing reservations independently of new allocation

An accepted time interval can still fit the calendar after an edit that makes its task infeasible. In the failing fixture, the deadline was moved from 10:00 to 08:30, leaving a 09:00 reservation that previously unlocked a later paper. The weekly preview now passes held items through the current task and review eligibility rules, compares estimate, cutoff and window against the original block, and reports any conflicts by source ID. Completed tasks are excluded from pending time. If any retained block fails, no conditional prerequisite credit comes from that day. This conservative choice may leave otherwise useful time unassigned. The user can redistribute explicitly. The regression fixture binds the change to the same revision checks as a new plan.

The local browser runner also ignores stale Vite process markers left by a terminated preview. Strict port binding and a fresh listener remain mandatory for the built-asset suite. A live process occupying the port still fails the run.

## 029 • Operational comparisons and source navigation

The dashboard uses the report's daily baseline and exception-adjusted targets, both in basis points. Display a target only when all shares together account for 10,000 basis points. Actual shares use recorded seconds across the full period including unassigned time. An empty time ledger has unknown shares. The toggle for seven and thirty days changes outputs and recorded time. The coverage counts are lifetime measures.

A roadmap record passes a goal identifier in the local hash route. Match only against the active snapshot, focus the matching score on load and show an unavailable message for a stale reference. Opening the target never changes the draft. This is independent of linked tasks and the strategic lock.

## 030 • Experiment comparison

Allow a deliberate selection of up to four results across list pages. Resolve missing experiment rows by ID through the read-only record operation. Reset the comparison on revision changes. Include parameters, evidence links, baselines and signed values in a scrollable table. Require identical project ID, dataset reference, metric and unit for a chart, in agreement with reports.rs. Preserve zero. A missing value or dataset permits side-by-side reading but prevents a joint numeric chart. The initial overview labels its first-page scope. A progress bar represents absolute magnitude and the adjacent cell carries the sign.

## 031 • Test profiles and package evidence

On an isolated temporary directory a forced process kill left one synthetic database. End-of-input returned status zero and left none. Close the browser service pipe on page close so the Rust harness can finish its cleanup. This change affects tests only. The installed application keeps its profile after uninstall.

Preserve separate regression logs for the exact installer checkout and the supplemental test-only changes. Match named tests to source lines in the expanded suite. Check the published download digest, then the embedded application, Microsoft runtime, guide and notices with an explicitly selected local 7-Zip executable. The inspection path reads member bytes from a pipe and never launches an installer.

## 032 • QA4 planning and history

Draft calibration uses only logged dates in the preceding 14 complete local days. Seven or more dates enable a user-initiated transfer of 7 × mean daily minutes. This selection can bias the estimate upward. No assessment level is inferred. Weekly scoring uses the larger of recorded and reserved minutes for each day and area to avoid counting overlapping work twice. It may understate disjoint work. Hard capacity checks remain separate. New plans leave completed template tasks untouched.

## 033 • Copies and restart

Commit a local archive and marker first. Keep the secondary path outside the restorable database, separately per profile. Copy the latest eligible snapshot without overwriting another file. Record successful delivery locally. A disconnected disk can miss older snapshots if a newer day supersedes them. Retention is manual on that disk. Dashboard reads omit analytics-only aggregations and defer the settings and plan editors.

## 034 • QA6 evidence, ownership and corrections

Study corrections retain the timer interval and cap actual study seconds at confirmed focus time. They leave workload and mastery independent. Reassess corrected exams before counting their evidence again. A remediation link records task and review ownership. Passing or removing an assessment withdraws only untouched work and preserves recorded attempts.

Store original card sides and compare NFC pairs within one language. Snapshot skill and language at grading. CSV imports preserve existing schedules. A managed copy can have several references. Detach a reference first, then explicitly collect only known detached content with no surviving reference. A folder is always an external link. Project Git references are inert text.

## 035 • QA7 analytical scope and review history

Select sets of source IDs before aggregation. Use the period-end hierarchy for goal membership. Retain the first accepted schedule for baseline, latest revision for adjusted work and confirmed session seconds for execution. Exclude stretch items. A day without a schedule has no accepted target. Prior to publication, the first published allocation can be a labelled comparison reference only. Unknown activity remains null. Count explicit zero in the known-day denominator. Show current remaining work for the selected commitments separately from dated evidence.

Freeze each confirmed report with range, filters, timezone, applicable plan, generation time and source records. Corrections append successors. Follow-up and handoff identity follow that chain. Apply an operational proposal only against matching input and revision. The strategic path reuses the existing approval process. Keep normalized search state disposable, use FTS5 trigram when available and bound escaped LIKE for short or unsupported queries. Journal indexing is opt-in.

## 036 • QA7.1 snapshot and replay boundaries

Use one pinned SQLite read transaction for counts, file selection and the backup API under the application coordinator. A second connection's uncommitted WAL changes must remain invisible. Only verified, locally catalogued daily archives with unchanged hashes qualify for pruning. Take the union of newest distinct local dates, ISO weeks and calendar months, keeping the new archive and pending secondary copies. Same-volume detection cannot identify every partition of a physical disk.

Keep per-device sequence high-water marks in workspace-local config across replacement. Preserve old receipt ambiguity. Settings defaults are projected from one document without creating history on open. Reset writes preferences only. Data ZIPs are unencrypted. Linked files retain metadata only.
