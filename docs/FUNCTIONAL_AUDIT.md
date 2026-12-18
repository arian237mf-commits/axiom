# QA3 functional audit

Baseline 7b0e7b20940e683faf2a546ecea3a5ede330bfd2 had 29 verified rows including 28 acceptance cases. The current release ledger covers all 156 identifiers. The source snapshot, installer inputs and verification revisions are documented in TEST_REPORT.md. The six classifications describe evidence at the named layer. An open gate can mean missing behavior, a defect, or a specific test still needed. Absence of a MISSING classification does not establish feature completeness.

## Reconciliation

Concern | QA2 risk | QA3 change and direct evidence | Residual risk
---|---|---|---
Operational coherence | Independent suggestions and missing inputs | Dashboard and recovery consume the navigation service. Cases A, B, E, H and J assert admissible decisions with real input IDs. | Client screens and the full effect of every manual conflict require verification.
Planning | First-fit stranded time and dependent deadlines | Fragmented fixture fits 70 versus 30 minutes. Academic fixture meets the fixed deadline. Source reservations outside the window are respected. | Bounded search may miss a better combination. See SCHEDULER_COMPARISON.md.
History | Current projections could misstate superseded outcomes | Cases F and G verify reference rebinding, three versions and shared evidence. | Verify all resource, project and calendar relationships after multiple restores.
Learning | Off-page prerequisites, incomparable scores and uneven chapter depth | B16, the 521-node import, compatible_measurement_series and case C verify the key data paths. | B22 and B24 check filtered paths and replacement evidence. B26 through B28 cover template confirmation, reference choice and 500-node keyboard traversal. Unusual assessment contexts and complex targets still need qualification.
Interruption | 100-row truncation and expired repeat debt | Case D processes 133 records. B18 reaches row 126. Tampered and stale recovery edits fail. | Whole-set memory scales with backlog. Client pause and attachment opening need testing.
Periodic review | Unconfirmed effects on workload | B17 saves five periods with one requested follow-up. Case I restores a confirmed recovery and its prior review. | Check print layout, timing and proposed strategic changes on client systems.
Native shell | Readiness proxy, aggregate memory, unknown outbound behavior | Server diagnostics distinguish render and interaction, browser descendants and network snapshots. | The dashboard tree exceeded 200 MB. Six TCP snapshots were clear on the current package. Full traffic capture and client qualification remain pending.

## Regression findings

A third attempt on one exercise reproduced a schema 4 constraint failure both in the service and in the editor. The correction and two rollback tests are recorded in DATABASE_INTEGRITY_REPORT.md. Two tests in commitments.rs failed before revalidation. A moved deadline incorrectly allowed a dependent and a longer estimate did not invalidate a pinned slot. Both were fixed and retested. The initial generated planner run failed chronological output, independent requests duplicated 18 minutes of reservations, the Atlas suggested two next nodes despite a missing ancestor and an undated-time alert ignored deferral. See evidence/qa3-reproductions.txt. The corrections preserve the legacy path field and add a topological projection. The recovery trigger keeps an explicitly accepted continuation separate from booked time. The final regression run checks both new and existing assertions.

## How to review open work

Use FUNCTIONAL_BLOCKERS.md for implementation and evidence gaps, ENVIRONMENT_BLOCKERS.md for environment-only checks, and REQUIREMENTS_TRACEABILITY.md for component ownership, dependencies and evidence. Each of the 40 original acceptance rows remains separately addressable. The audit at the QA2 revision preserves the earlier findings.
