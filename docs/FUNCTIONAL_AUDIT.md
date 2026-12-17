# Functional audit

The public milestone baseline is 0aa2d9c. It contains the same source, tests, locks, migrations and packaging as the earlier QA build. Its specification removes personal background and generalizes two roadmap examples. All identifiers and technical sections were reconciled with the private original. The public repository contains no owner database, personal annual plan, access keys or installer binary.

The baseline reproduced 33 Rust integration tests, six frontend cases and ten browser workflows. Six new negative cases failed on that same code. See evidence/baseline-defects.txt and tests/regression.rs. The pre-existing suite exercised happy paths and some invalid operations, while leaving cross-entity references, duration correction limits, request collisions, calendar cutoffs, knowledge pagination and numeric bounds uncovered. The report classifies each case in REQUIREMENTS_TRACEABILITY.md. The detailed checks remaining for release are generated in RELEASE_READINESS.md.

## Review by dependency

1. Persistence and integrity. The first three migrations had checksums and FK enforcement. The previous upgrade test reconstructed v1 by removing indexes. Exercise actual historical schemas, malicious imports, transaction interruption and request binding. Correction and late writes must not alter locked snapshots.
2. Strategy. Direct metric scoring ignored descendants. Projection reused keys without type-safe references. Nested milestone metrics and archival state needed a separate representation. Resolve without rewriting old versions.
3. Execution. Single-day review and task scoring worked. Week caps, repeated commitments, generated time cutoffs, long breaks and deterministic redistribution required separate checks.
4. Learning. Evidence and self reports differed, but global coverage inherited the viewport cap. Review stages were fixed and recent evidence age absent. An active card and its review were separate objects.
5. Research, languages and analytics. Records and notes were present. Cross-project links, track summaries, exception-adjusted allocation, historical comparisons and long inactivity remained open. Report totals were partly global despite filters.
6. Native and data management. ZIP validation was tied to the exact current schema. Install and tray behavior were known only from inspection and linking. The original 309,498,170 byte QA package is the installer cost baseline. No production qualification follows from it.

The chapter list records findings at intake. See CHANGELOG.md for repairs and the per-ID matrix for current disposition.

## Reconciliation after QA2

There are 116 functional, architectural and nonfunctional IDs plus 40 acceptance cases. Each appears once in REQUIREMENTS_TRACEABILITY.md. Of the acceptance cases, 28 have a verified test at the stated layer, three remain partial and nine await target environment checks. The additional export test B13 and five tests in qualification.rs ran locally after the Windows build inputs were fixed. See TEST_REPORT.md. No package behavior is inferred from the 17-route sweep.

The six negative baseline cases now pass. Windows fixture repair, demo isolation, fixed deadline preservation, archived evidence retention, failed rollback steps and the performance regression each have a reproducible check. NFR-03 remains defective because the measured working set and first-window proxy exceed the targets. The original status vocabulary is retained in IMPLEMENTATION_STATUS.md. Remaining gaps are itemized in RELEASE_READINESS.md. MISSING and DEFECTIVE are reserved for a wholly absent requirement or a recorded failure against a specified target or acceptance behavior. A partly built feature, a scope narrower than specified or incomplete interaction evidence stays partial. A complete-unverified classification means source is present but targeted evidence is missing.
