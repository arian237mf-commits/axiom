# QA7.1 local data commands

- Read `state` for the settings route to obtain merged preferences and published allocation context. Write `reset_settings` with `keys` or with `all: true` and confirmation DEFAULTS. Preference document version 2 uses the existing schema 9 table.
- Read `storage`, `trash_list` and `audit` (offset in rows), and `dependencies` by table and ID. Purge requires DELETE, the current revision, a verified backup and explicit `detach_files` when eligible. From production only, `remove_demo` requires DELETE DEMO.
- Read `backup_status` outside the desktop writer lock. Send the current job ID to `cancel_backup` before finalization. Use `retry_mirror` to resend pending daily archives. The restore UI passes the exact preview's `archive_sha256` to `replace`.
- `diagnostics` returns application, SQLite and schema versions, integrity, OS and architecture. `portable_export` returns JSON text with catalog rows and plan keys. Use EXPORT or explicitly request journal inclusion with EXPORT PRIVATE. File bytes, command receipts and event logs require a full ZIP.
- On LEGACY_RECEIPT inspect the restored records before submitting an intentional new command with a fresh UUID. Never retry automatically or assign a historical payload digest by inference.

# QA7 feedback commands

- Read `report` or `review_summary` with inclusive ISO `from`, `to` and optional `area`, `goal` IDs. Read `review_snapshot` by ID. A null ratio means insufficient data or a missing denominator.
- Save `review_draft` by kind and dates. Confirm or skip with `record_review`. The UI binds the preview revision and sends the predecessor on correction. A linked follow-up survives correction.
- Read `preview_handoff` with `review_id`, `action` (week or change) and `input`. Send the same fields, `proposal.fingerprint` and `confirm=true` to `apply_handoff`. A change creates a pending request only.
- Write `day_observation` with date and zero, unlogged, holiday or unknown. Use `return_from_pause` by ID and `start` with `checkpoint_id` to continue.
- Read `search` by q and optional date, area, status and zero-based offset, 80 hits per page. Use `resolve_hit` with entity and ID, `rebuild_search` for reindexing and `journal` with optional q and date for explicit private browsing and export.

---

# QA6 additions

Read skill_report and assessment_history with inclusive ISO from/to. Use history with table/id. Write correct_duration with id, seconds and reason, session_review with id, and corrective_review with assessment id, title and minutes. A save may supply correction_reason outside data. Read card_export, preview cards with card_preview and confirm card_import using resolution keep or metadata.

Read project_report by id and idea_queue without arguments. Mutations include project_step, failure, defer_idea and resolve_resource. Read library by q, kind and offset. Read owner_files by owner table and id. Native resource commands accept picker selection only. They validate the record revision for changes. Both detach and collect_managed require confirm. External links are excluded from archive payloads.

---

# QA4 additions

Read calibration with an empty payload. corrective_review takes assessment id, title and minutes. dismiss_drift requires the current comparison period and accepts restore. change_tasks supports complete with confirm and reopen. Native archive_file accepts destination, mirror and unmirror. The native resource repair action requires attachment id and revision. Folder and file paths come from native selection.

---

# Webview boundary

The shell registers dispatch, companion, resource, archive_file and native. Each checks the window label. The widget receives a narrow view and can request main-window navigation. Only the main webview may dispatch business operations or use pickers. Capability files grant event subscription, main dialog messaging and full-screen control. No webview SQL, command-line execution, or arbitrary filesystem interface is provided.

## Request and response

The React client creates a UUID and sends a request through Tauri invoke. The outer Rust struct denies unrecognized fields. expected_revision is required for ordinary mutations. It is the workspace revision returned by state. On STALE refresh and ask the user to reconsider mutable input. Preserve the original UUID for a transport-level retry of an identical write. Check the current data before retrying file, workspace and restore operations. They use separate safety checks.

```json
{
  "op": "state",
  "request_id": "28b5d783-23d5-4c2d-8fd8-f64123528cff",
  "payload": {"route":"today","tables":["tasks"],"options":["life_areas"]}
}
```

A successful state includes route, today, now, revision, demo, settings, data, options and focus. The route adds dashboard, day, strategy, queue, atlas or report where needed. Lists have items, total and an optional next_cursor offset. Data pages default to 100 rows. Option lists cap at 500. For a mutation such as save, payload carries table, optional id and data containing allowed editable fields. Success normally returns the ID or operation-specific JSON. The error object carries code, message_key, details and retryable. Validation can include a field path. The UI refreshes snapshots after committed changes.

| Operations | Principal payload and ownership |
| --- | --- |
| state, list, record, search, dashboard, report, audit, health, trash_list | Bounded table requests, optional q, area, goal, status, date or report period. State uses the shared Zod boundary. Domain rules and catalog restrictions are in Rust. |
| save, bulk, settings, trash, restore, purge | Generic fields are catalog-whitelisted. Bulk supports selected entity types and reference substitution inside one transaction. restore is row-level. purge requires DELETE and dependency checks. |
| validate_plan, draft, publish, request_change, decide, apply | Validated doc, optional publish validation, reason, evidence and impact, request id, decision and explicit override. See schemas/plan-import.schema.json. |
| proposal, accept, calendar, occurrence, complete, split | Date and wall-time inputs, identifiers, explicit completion, or an input and matching proposal fingerprint. The backend recomputes accepted blocks. |
| start, pause, resume, heartbeat, correct, finish, discard | Mode, optional linked rows and session ID. Correct takes confirmed seconds. Finish accepts outcome and optional task completion. The scheduler supplies checkpoints. |
| convert, grade, record_review, preview_recovery, recover | Idea ID and consent, review item and outcome, reporting range, or proposed changes and plan. Preview uses a rollback savepoint. |
| reconcile, snooze | Local scheduler and reminder ID with delay. Dispatch attempts are recorded separately from OS display. |
| backups, backup, verify, replace, workspace | Internal archive name, typed confirmation or demo selector. The backend resolves archive names inside the managed location. |
| resource, archive_file, native | Separate native commands. User-selected file copy or link, explicit resource open, archive import/export, enable/disable/status or quit. |
| companion | Summary or request to show capture, focus or dashboard in main. No journal body or arbitrary row query. |

Application writes append typed event names with lightweight metadata and a separate local change payload. See schemas/sync-envelope.schema.json. The v1 file codec checks UUIDs, version, operation, positive sequence and duplicate event/device-sequence identities. SyncTransport is an extension point. No connection, replay, pairing, conflict resolution or background network service ships in this build.

The payload layer includes dynamic JSON, shared field metadata and per-action Rust validators. Full generated static DTO coverage and independently validated schemas for each operation remain engineering work. Tests use the same Rust application with a temporary root over stdin. This test-only binary is behind the harness feature and excluded from the QA installer.

## QA2 extensions

| Request | Payload and effect |
|---|---|
| preview_week, accept_week | input contains date, mode and optional start, end, reserve minutes, weekly_cap and redistribute. Acceptance also takes the exact preview proposal and workspace revision. |
| path_for | A knowledge node id returns transitive prerequisites and evidence history. |
| history | A projects, ideas or experiments table and id return dated revisions and the local change payload. |
| archive_version | A superseded version id, reason and confirm flag append archive state. |
| detach | An attachment id and true confirm flag mark metadata detached. The original file is retained. |
| resource | The native relink operation requests a file from the OS picker, checks compatible type and expected revision, then updates an external link in place. |
| state | Review-enabled routes include review_due and bounded queue. Languages adds tracks, recovery adds overdue, and reports include recall, research, assessments, recovery_count and adjusted allocation when applicable. |

Changes in projects, assessments and resource links pass through service checks. Internal operation payloads remain JSON. See the Rust tests for invalid state, stale revision, cyclic, conflicting and duplicate requests.

## QA3 operations

Operation | Input and result | Write boundary
---|---|---
navigate | Optional input window, mode and limits. Returns active version, revision, current local date, missing data, reasons, proposed blocks, requirements and source IDs. | Read. Resolves existing calendar and evidence records at the time of the call.
proposal, preview_week | Strategy, dates and optional limits. A day may have one manual or stretch selection. Weeks expose day status, conditional reservations, trial tuples and an acceptance fingerprint. | Preview. A week rolls back speculative records.
accept, accept_week | Original input and returned proposal | Recompute on the server. A changed preview fails. Only explicit redistribution replaces accepted days.
path_for, atlas_page, graph_export | Node ID or offset and query. Path includes original rows, topological order, edges, next prerequisites and history. Export returns version 1 graph JSON. include_references=true adds optional bindings with field, title and source graph node keys. The import preview requires a local mapping or explicit omission for each binding. | Reads. Import uses validated bulk entries with temporary reference keys in one transaction.
version_scores | Version ID, with the historical target snapshot and source lineage in the result | Read. A later observation is excluded from a closed version.
change_tasks, undo_tasks | Selected task IDs and batch edit, then returned change event IDs for undo | One transaction. Reject obsolete revisions and ineligible rows.
review_summary, record_review | Period, optional dates, reflection, decisions, next action and explicit create_followup flag | Summary reads only. Saving a follow-up and the review snapshot is atomic.
preview_recovery, recover | Day input and selected edits. Confirmation supplies the original payload and returned proposal. | Preview is reversible. Confirmation checks the change list, stores the recovery event and accepts the day.

Native readiness events select from a small fixed set of public route names. The renderer cannot supply custom window titles or execute an arbitrary shell command through this interface.

### Read-only task and dashboard operations

The list operation for tasks accepts task_view with bucket, q and area in addition to offset. The allowed buckets are all, inbox, blocked, in_progress, done, cancelled, backlog, today, upcoming, overdue and deferred. A normalized literal substring search is combined with the area and bucket before the 100-row page is chosen. The result has items, total and next_cursor. The dashboard operation accepts period=month for the last 30 dates inclusive. The default is 7 dates. The record operation reads one underlying task by ID. No report selection creates an acceptance or alters a plan.

A retained day in preview_week includes retained_conflicts. Each conflict has id, title and reason. fits_windows is true only after all held commitments pass, false when any fails and null when capacity cannot be established. Historical minutes remain visible. A conditional reservation does not authorize start or completion of a blocked task.
