# QA3 decision flow

Application and bundle input revision `69529e9d4463f13dddb995627a3bf8ee7827c0ce`. The existing SQLite database, application service and Tauri boundary remain in place. There is no background agent making decisions or sending information elsewhere.

## One decision, two entry points

The dashboard and Recovery Center use the service in `src-tauri/src/application/navigation.rs`. The read operation `navigate` is also available to the desktop client and the integration harness. It takes an optional planning input and returns the local day, read revision, active plan version and accepted daily revision alongside the recommendation. An input explicitly supplied by the caller takes precedence. Otherwise today's accepted constraints can be reused in the matching zone, then the current capacity profiles apply. A missing window produces an unknown capacity flag.

```text
published snapshot ── goals, milestones, prerequisites ─┐
task graph ── calendar, due reviews, rest, actual time ─┤
assessments ── demonstrated levels, dates, evidence IDs ├── navigate
allocation history ── exceptions, planned days, pauses ─┘       │
                        ┌─────────────────────────────────────┘
                reasons, risks and feasible blocks
                        │ explicit acceptance or start
                execution revision and focus checkpoints
                        │ confirmed outcome and evidence
                report, review snapshot and optional follow-up
                        │ re-evaluate, preview recovery or request a change
                next decision at the new revision
```

Layer | Inputs and service | Decision rule and observable result
---|---|---
Strategy | `strategy.rs`, `plans.rs`, version ID and metric sources | A dependent goal is flagged until its prerequisite has full known coverage and completion. Dated goal and milestone risks include overdue items and a seven-day horizon. Goal links advise. Explicit hard task and knowledge links gate execution.
Readiness | `execution.rs`, `learning.rs`, task and edge IDs, levels and assessment IDs | Traverse hard non-overridden prerequisite links. Use the strongest required level per node and latest qualifying evidence. Unknown cannot pass. Age sets a separate reassessment flag. The Atlas presents a topological order and propagates missing ancestors through already assessed nodes.
Capacity | `execution.rs`, `engines/schedule.rs` | Deduct fixed intervals, rest, elapsed time, buffers, consumed minutes and reservations. A pause wins over other exceptions. See SCHEDULER_COMPARISON.md. The recommended action is the first chronological feasible block. Factors and reasons include deadline, objective, unlock, review, exam and research context where present.
Workload | Due cards, active project next actions, deadlines, calendar exams, saved study bookmark | Expose deferred reviews and competing work. Project scope is suggested for reconsideration when deadlines, exams or review pressure compete. An active timer prevents a second restart prompt. The five-minute restart step identifies a task and resource where known.
History | `reports.rs`, `allocation.rs`, review snapshots and exceptions | Compare planned shares, temporary shares and recorded minutes separately. No usable distribution leaves drift null. Confirmed course scope is required before raising chapter imbalance. Reviews can create an explicit follow-up. They cannot authorize a new strategic baseline.
Recovery | Latest effective planned days, interruptions and backlog | State precedence is pause, recovery, unknown capacity, conflict, idle, ready. A missed sequence can trigger a question even when the reporting chart starts later. A missing log cannot prove an absence. Return the latest study checkpoint independently.

## Mutation boundaries

- A preview leaves the workspace revision unchanged. The service recalculates day and week proposals and checks their fingerprints. Weekly trials use SQLite savepoints. The weekly preview retains prior days and rechecks their current constraints. A conflict names the original item, ID and reason. A day with any conflict or unknown capacity cannot unlock later dependents. Only explicit redistribution rewrites retained dates. Prior-day reservations are conditional. Focus start and task completion recheck actual prerequisites.
- The latest active reservation outside an edited date range removes the same task or review from that request. Historical dates release commitments for recovery. A separately accepted continuation can count as a workday while its original task is outstanding. It books zero duplicate minutes. Cancelling the original reservation removes that signal.
- Recovery classifies missed fixed dates before essential work, then expired recurring instances, obsolete work and split or defer candidates. The query has no 100-record cutoff. The UI pages the result. A preview binds the proposed edits. The accepted transaction records the before state, operational day and recovery event. Skipped occurrences remain auditable. A critical item cannot be skipped or cancelled. A fixed item can only be kept.
- A restored strategic snapshot is a new publication through a change request. Approval and application are separate. An emergency override is explicit. Open projected tasks follow changed goal links. The old version and historical observations remain available.
- Backup covers the database including planning, evidence, decisions written as events and reviews. The restore action validates staged data and requires explicit confirmation. Unsaved recommendations are recomputed.

## Scope boundaries

This service explains a recommendation at a particular read revision. Reproduction also depends on the date, current clock, time zone, settings and input availability. It does not store a permanent copy of each dashboard read. The graph interchange file covers structural data. Use a full backup for evidence and managed files. Equality of free-text descriptions does not establish shared evidence. Costs and trade-offs of the heuristic, controls still requiring UI verification and unsatisfied system requirements remain in the release ledger.

## From a decision to an observed outcome

The report selector requests a new 7 or 30 day window. The navigation service still evaluates the local operational day. Source details query the original task ID and current read revision. A recommended study action calls start with that task ID, and a due card opens the review queue. Recovery and pause states suppress the recommendation start button. Accepted work, measured focus, recorded attempts and confirmed mastery remain independent records.

An exercise attempt has its own ID. The optional exercise key groups repeated attempts, falling back to the initial ID. Neither selecting an example path nor recording independent work creates a verified assessment. Imported concepts are unassessed until evidence is recorded locally. The user controls every cross-workspace link in an import preview.

## Read-only decisions in the interface

The dashboard presents historical targets, temporary shares and logged proportions from the same report that supplies its totals. Switching period invalidates the scoped report on date or revision change. The roadmap passes a goal UUID to the active goal projection. An unavailable target is reported without substituting another goal. Research comparisons use the report engine's project, dataset, metric and unit keys. Side-by-side configuration and artifact inspection can include records with missing numeric evidence. These interactions do not create observations, edit the plan or affect project limits. See B36–B38.
