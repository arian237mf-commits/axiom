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
