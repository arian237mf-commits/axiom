# Schema 9

009_feedback_loop.sql adds nullable attribution to accepted items, reminder and follow-up continuity through versioned periodic reviews, checkpoint provenance, an interruption return day and an optional journal entry kind. Existing records remain valid. A unique successor prevents two corrections to the same version. A review action stores its confirmation fingerprint and target. Drafts and day observations have unique live period and date keys. No historical durations, observations or allocations are backfilled.

Search and report sets use connection-local temporary tables. Reopening a restored database rebuilds the index on demand. A legacy schedule lacking saved attribution uses surviving links. Original daily estimates remain available independently of those links.

---

# Schema 8

008_academic.sql adds optional session, language, exam, project and attachment fields. Only project action state is backfilled, from existing next-action text. Older study and proficiency fields remain unknown. The database enforces one live remediation per exam, one active idea-to-goal edge per pair and an ordered pair for distinct resource editions. Resource merges keep source metadata and move operational links in one transaction. Backups include each live managed file once.

---

# Schema 6

006_feedback.sql is additive. Six secondary indexes support history, recurrence, experiment, evidence and card lookup. Mirror configuration and delivery receipts stay in the profile config directory. They are excluded from restored databases.

---

# Storage and recovery

App::open resolves the Tauri app-local directory. Typical Windows path is %LOCALAPPDATA%\app.axiom.navigator. It contains production and demo roots. The normal startup opens production. Each root contains database/main.sqlite, attachments/, backups/, config/, logs/ and exports/. Config holds the automatic archive marker. Some folders are reserved for future exports and diagnostics. The application has no cloud database or outbound sync. Do not put a live SQLite directory in a shared drive or a sync folder.

## Authority and identity

- Nine numbered migrations and a checksummed ledger define schema 9. A problem has any number of attempts with separate primary keys. The shared grouping key is indexed and may repeat. The catalog declares 67 record types. See src/contracts/catalog.json for every field, kind, required flag and internal status. Additional tables provide device identity, immutable audit and domain events, an outbox, request receipts and plan key mapping. The SQL files are authoritative for keys, defaults, partial indexes, constraints and triggers.
- UUIDs identify records. Imported plan keys map to stable row IDs. Date-only values use ISO local calendar days. Instants use UTC milliseconds. IANA zone IDs retain wall-time interpretation. Basis points represent shares. Session durations are confirmed seconds. Scheduling, estimates and capacities are minutes.
- The connection uses WAL, synchronous FULL, foreign keys, disabled trusted schema and a five-second busy timeout. Checksum mismatch, unknown populated databases and newer schema versions are errors. A recognized older database gets a verified pre-migration ZIP with its managed files. Schema changes and ledger writes share a transaction. No automatic destructive schema fallback is used.
- Ordinary domain writes check the workspace revision before mutation. Each saved row has a revision. A write records audit metadata, a domain event and a device-sequenced change inside the transaction. Replayed commands return a committed result only for a matching payload digest. Missing legacy digests fail explicitly. Device events can contain full user payloads. The reduced audit view omits these bodies. The local database, attached documents, history, exported data and backups are sensitive.

## Principal relations

| Domain | Stored state and invariants |
| --- | --- |
| Strategy | A plan_series row owns draft_json and an active version pointer. A version holds immutable canonical JSON, SHA-256, ordinal and parent. Change requests use a base version, candidate, impact, evidence, delay and decision. Goals and milestones are projections. Observations belong to metrics. |
| Execution | Task parents and dependencies are acyclic. Calendar and habit ownership is explicit. Recurrence rules have one owner. Exceptions and generated tasks retain occurrence identities. Daily plans and ordered items retain every accepted revision and the initial baseline. |
| Study | Knowledge prerequisites and containment have separate DAG checks. Assessments can support evidence. A study session can reference a task, topic, area, goal, language and resource. A unique focus link prevents duplicate time. A unique partial index allows only one running or paused timer. |
| Practice | Flashcards, topics, problems and standalone prompts feed review items. Review logs contain stages and dates before and after the grade, local day, request and policy-related state. |
| Research | Converted ideas retain a project reference. Experiments belong to projects. Results preserve measurements, units, lessons and next actions. Archiving does not delete the experiment ledger. |
| Review | Confirmed and skipped periodic reviews store frozen report JSON. Recovery runs store original task data and accepted proposals. Interruption records adjust planning and consistency. |
| Files | Attachment metadata distinguishes copied content from external links. Copied content uses a SHA-256 filename and permitted extension. The app verifies managed content before opening. Linked files can disappear independently. |

The normal delete path marks a tombstone. Restore clears it when allowed. Purge requires the item already be in trash, explicit confirmation, an automatic backup, no plan key and no remaining referenced dependency. Purging a record does not remove its history from the outbox or older archives. A reset also preserves backups. Neither operation provides a secure erase guarantee.

## Archive workflow

1. The writer serializes mutations while the SQLite backup API captures main.sqlite. The archive includes managed files referenced by the database and a manifest with app, schema, creation time, size and digest. Linked content stays external. The database retains the external path.
2. A temporary ZIP with stored entries is staged, read back and verified before publication. The daily job uses a local date/revision marker while running, outside active timer checkpoints. Default retention is seven distinct days, four weeks and three months. Manual, imported and safety archives are separate. The application cannot back up when closed. Use manual export with a new name on another disk. Keep independent copies.
3. The archive reader accepts the current format with no ZIP comments, up to 2 GiB and 10,002 entries including metadata. It rejects duplicate paths, arbitrary destinations, symbolic links, unrecognized filenames, unsupported schema, digest or size errors. SQLite schema, migration ledger, foreign keys, integrity, managed metadata, and published snapshots are checked in staging. A matching digest alone does not establish trust in the creator.
4. Replacement requires RESTORE or RESET, a current revision and no active focus session. After a verified safety archive the app checkpoints and closes the old connection. It swaps database and attachment directories using rollback/ as a recovery marker, reopens and checks integrity before finishing. On failure the previous directories are recovered. On startup an unfinished swap is inspected before normal opening.
5. On unexpected errors preserve the entire closed workspace, including WAL, rollback, interrupted directories, attachments and backups. Work on a copy in an isolated test account. Retain the original until health, record counts, timestamps and managed document digests agree. A legacy pre-migration .sqlite snapshot is a database-only engineering recovery artifact. It cannot be selected through ZIP restore.

ZIP archives from compatible schema versions 1 through 9 can be staged. Exact source schema and checksum comparisons precede any schema upgrade. See DATABASE_INTEGRITY_REPORT.md for fixture provenance. Disk exhaustion, Windows file locking and loss of power at every swap point remain release checks. See WINDOWS_QA.md.
