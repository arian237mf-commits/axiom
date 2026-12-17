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
