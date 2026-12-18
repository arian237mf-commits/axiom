# QA4 · schema 6

Draft calibration and ordering, expanded impact preview, removed projection link handling, weekly reservation scoring, split metadata, task undo, calendar alignment, corrective review, reverse cards, skill summaries, project tasks, resource duplicate groups, drift dismissal, deadline revalidation, optional second local copies and managed repair. Six indexes. See RELEASE_READINESS.md for open gates.

---

# AXIOM 1.0.0 QA3

Compared with the QA2 source at 7b0e7b20940e683faf2a546ecea3a5ede330bfd2. The application identifier is unchanged. A local backup precedes the schema 5 upgrade. Retain a separate older backup for rollback to QA2.

- Added target, temporary and recorded shares to the dashboard and active goal selection from the roadmap.
- Added cross-page experiment comparison with artifact identifiers, configuration and compatible metric charts. The earlier chart could mix projects and datasets.
- Verified cross-calendar recovery of policy and allocation evidence. The browser suite closes the temporary service by ending its input stream.
- Fixed the schema 4 constraint that blocked subsequent attempts at a problem. Independence is now an explicit choice. No older attempts are reclassified.
- The task view filters across all pages. Dashboard date controls and read-only source details preserve the accepted daily plan. The graph supports a virtual keyboard table, filtered ancestry, cached layout, editable concept sequences and opt-in reference mapping.
- Dashboard and recovery read the same decision service with source IDs, uncertainty, goal risks, prerequisites, previous checkpoint and capacity.
- The weekly planner compares bounded alternatives, respects earlier reservations and guards against double booking across date ranges. The task workspace supports limited batch edits, guarded undo, split dependencies and optional stretch work.
- Retained days are rechecked against current deadlines, estimates, review status, prerequisites and local time windows. Stale commitments no longer qualify a later dependent.
- Recovery processes the complete overdue set and previews auditable changes. Hard commitments and incomplete evidence cannot be silently discarded.
- Historical goals use event cutoffs. Repeated assessment references are normalized. Atlas search spans pages and structure can round-trip. Trends use compatible comparison groups.
- Review follow-up is opt-in. Timer outcomes can retain a checklist and a resource bookmark. Deferred alerts are suppressed. The companion is destroyed on disable. The installer has a guarded uninstall hook.
- The engineering suite adds persisted scenarios A through J, browser workflows, release-profile comparisons and separate Server measurements. See TEST_REPORT.md for verification and RELEASE_READINESS.md for all open gates.

# AXIOM 1.0.0 QA2

Development baseline 0aa2d9c. Windows package source 9b2d58a. Additional qualification tests and documentation follow that build without changing application code.

| Area | Changes and evidence |
|---|---|
| Storage | Migration 004, payload-bound receipts and staged upgrades from schemas 1–3. Six baseline failures are retained in evidence/baseline-defects.txt. |
| Plans | Weighted descendants and milestone scoring, planning periods, dependency validation, change impact and archive records. See planning.rs. |
| Scheduling | Seven-day preview, acceptance and redistribution, hard rest handling, manual slots and recurring deadline repairs. Browser test B11 exercises reload. |
| Learning | Custom intervals and caps, topic freshness and history, recursive prerequisites, course-scope checks and full coverage independent of display limit. |
| Research and language | Separate practice records, project dependencies, history, idea relationships, deferred cards, track summaries and linked focus sessions. |
| Measurement | Version-aware target shares and temporary exceptions, recall and assessment summaries, research output and recovery counts, period starts in both calendars. |
| Continuity | Recovery beyond the visible reporting range, frozen focus zone and protected fixed commitments. Linked files can be relocated and detached. |
| Windows | MSVC build, offline runtime, installed guides and notices, isolated runner lifecycle and sampling script. |
| Verification | 60 Rust, 8 frontend and 13 Playwright cases in the final local run. Server and desktop qualification are tracked separately. |

See RELEASE_READINESS.md for unresolved items. The QA channel is unsigned. No automated update or cloud service was added.
