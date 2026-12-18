# QA4 · migration 006_feedback

Six indexes cover entity event lookup, event history by type, recurring templates, experiment dates, verified concept evidence and active-record flashcard matching. No table rewrites. The release-profile previous_releases_and_archives test opened schema 1–5 fixtures, verified ZIP imports and restored the preserved task at schema 6. mirror_failure_preserves_primary_and_retries verified a disconnected destination and same-day recovery. The test uses a renamed temporary directory. It does not simulate disk exhaustion or Windows reparse points.

---

# Database integrity and recovery

## Stored data

Schema 5 uses a checksummed migrations ledger. There are 60 entries in the record catalog, plus infrastructure such as the event log, device identity and plan key map. The authoritative DDL is in src-tauri/migrations. The writer uses SQLite WAL, synchronous FULL, foreign keys, an immediate transaction for normal command processing and revision checks under the application lock. A per-request UUID protects replay. QA2 binds the original operation and payload to its receipt. Previously recorded receipts lacking a digest cannot prove identity and fail closed.

Migration 004 adds project_dependencies, idea_links, language_records, plan_archives, review_policies, focus_contexts, allocation_exceptions, receipt_digests and workload indexes. Prior DDL remains unchanged. User data stays in the Tauri local profile outside the installation folder. Demo and production have separate databases and backup roots.

## Reproduced evidence

| Test | Observed result |
|---|---|
| previous_releases_and_archives | Each prior release schema was generated directly from its actual shipped migration SQL and checksum rows. Direct open and separate ZIP restore retained a seeded task after promotion from schema versions 1 through 4 to version 5. No owner database was used. |
| qa2_problem_attempts_survive_schema_five | A schema 4 exercise with an explicit key rejected a second attempt before migration. Three more attempts with that key were then saved and reopened. Four attempts, one exercise, one assisted and three independent. The original remained revision 1. |
| fifth_migration_rolls_back_its_index_swap | Forced name collision during CREATE INDEX restored the old unique index and left both migration ledger and user_version at 4. |
| B25 | A previously solved exercise was attempted twice more. All three records and both mistake categories survived reload. New attempts defaulted to unclassified. |
| migration_fails_atomically, upgrade_then_corrupt_checksum | Injected conflicting DDL rolled back to v3 with its row still readable. Bad migration checksums were rejected. |
| interrupted_sqlite_writer, concurrent_start_and_approval | A subprocess terminated with an open transaction. Its uncommitted change was absent. Competing command pairs had one winning writer and one stale result. |
| backup_while_writing | Captured the committed note while a second connection held an update. The second connection later committed. Restore reopened the earlier text and passed integrity checks. |
| archive_roundtrip, hostile_and_corrupt | Fresh-profile managed content round trip and external link exclusion. Truncation, bad digest, invalid schema version, symlink, traversal and absolute destination were rejected. |
| failed_second_swap_restores_database_and_files | A deliberately absent staged attachment directory forced failure after the database moved. The original device ID, attachment marker and health check survived. |
| interrupted_restore_and_auto | Restart recovered a partially moved workspace. The earlier Windows fixture failure was caused by an open SQLite handle. The corrected fixture closes it before simulating the interrupted disk state. |
| closed_and_restored_goal_resource_history | Stable goal identity survived removal and reinstatement through three plan versions. Dependency-gated resource purge failed and managed bytes stayed readable after restoration. |
| specified_volume | Reopened verified archive with exact counts for tasks, sessions, review logs and research outcomes. See PERFORMANCE_REPORT.md for cost. |

ZIP import validates the manifest and hashes, compares the schema and migration ledger to a clean database, checks SQLite integrity and FKs, validated plan hashes, managed references, graph acyclicity and selected semantic relationships. Existing data is protected by a pre-restore archive and the rollback directory. Detached managed content is retained, including in archives. This is not secure erasure.

## QA3 application invariants

Migrations 001 through 004 remain byte-identical to 7b0e7b2. Version 5 swaps the unique exercise grouping index for a non-unique partial index inside the existing transaction. Each attempt retains its primary key, original payload, revision and timestamps. The pre-migration copy is local and unencrypted. An older executable must use its matching pre-upgrade backup. The new fields in saved proposal JSON are optional on historical days. Older data falls back to total minutes when committed minutes are absent. Decisions are derived from existing task, graph, plan, observation, assessment and event records.

- `independent_reservations_and_release` restarts after accepting a future day. Another day and a disjoint weekly redistribution cannot claim its task or card. A rest revision releases both. Continuation of a reservation creates no duplicate time.
- `batch_undo_is_atomic_and_stale_safe` and `recovery_edit_authorization_and_replay` verify event-based undo and stale payload rejection. A recovery preview does not change the revision. Case D commits 130 skips while retaining the original records.
- `graph_paging_roundtrip_rollback` imports 521 nodes and 520 edges. A cycle in a bulk payload fails with no revision change. Case F reopens historical scores using device event order rather than timestamp ties.
- `review_periods_and_atomic_followup` exercises the follow-up write inside a review transaction. Case I verifies database integrity, version and row counts after staged restoration and restart. The earlier migration failure, interrupted writer, concurrent request and failed second swap tests remain active.
- No new physical foreign keys are claimed for JSON snapshots, free-form source fields or graph interchange keys. These references require application validation. See the limitations on cross-version references in RELEASE_READINESS.md.

## Bounded Windows rename retries

The staged database and attachments use separate atomic renames with an existing rollback directory. On Windows a single failed move can be retried after 10, 25, 50, 100, 200 and 400 ms for access denied, sharing violation or lock violation. Other errors propagate immediately. The application never retries the entire mutation or bypasses permissions. The regression test transient_directory_locks_and_permanent_failure injects these return codes. It checks the seven-attempt upper bound, immediate handling of other errors and prompt success when the simulated lock clears. No real Windows handle contention was forced in the hosted test.

## Remaining risks

The tests exercise synthetic databases. Independently created historical archives, full retention boundaries, low disk at each operation, reparse points, power loss during every individual rename, concurrent non-AXIOM changes to attachment files and restore over a locked Windows profile still need coverage. Keep offline copies before upgrading. A crafted, structurally valid database can contain untrusted text. Neither ZIP nor SQLite content is encrypted or signed.

## Review history across restoration

The release-profile test `restore_and_replay_linked_grades_across_policy_changes` creates five graded reviews linked to distinct study sessions under three scheduling policies, takes a snapshot, grades again and restores. The original five log IDs, session links, prior and subsequent due dates, stages and outcomes survive. Each log follows the corresponding rescheduling event inside its transaction. The test resolves the policy in that event and reproduces all five due dates, including one late grade. This evidence covers the present local event format. A future change to event sequencing or policy identifiers must preserve a mapping for these records.
