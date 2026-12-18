# QA3 system scenarios

Executed in `src-tauri/tests/system.rs` using the real application request dispatcher, synthetic clocks and isolated SQLite profiles. These cases exercise the service boundary. Native UI evidence is recorded separately. Reproduce with `cargo test --manifest-path src-tauri/Cargo.toml --locked --test system`. Match test names in [the regression log](evidence/qa3-rust.txt).

Case and test | Persisted input | Required decision and observable evidence | Failure excluded by assertions
---|---|---|---
A · a_exam_after_gap | Planned days followed by 21 days away, approaching exam, missing lemma and 10 minutes available | Recovery state, exam present, unmet requirement and 10-minute outline selected | Direct completion of the blocked assignment fails
B · b_deadline_review_research | Fixed hour due by 10, due card and 15-minute project experiment in a one-hour window | Only the submission fits. The review remains due, the project ID is preserved and the service suggests revisiting scope | No second activity packed into the same hour
C · c_chapter_imbalance | Three sessions in chapter 1, no work on chapter 2 of a two-chapter course | Confirmed scope identifies chapter 2 as neglected. Session count is three and depth is null | No warning before scope confirmation and no inferred mastery from time
D · d_ninety_day_triage | 90 days, two recurring series of 65 occurrences plus fixed, critical and obsolete tasks | 133 rows returned. Deadline remains visible as a conflict, essential restart first, archived project work classified. Confirming 130 skips leaves three rows and one recorded recovery | No preview writes, no 100-row cutoff and no changed payload accepted
E · e_new_evidence_unlocks | Proof task gated on a lemma with a hard foundation requirement | Lemma evidence alone leaves recommendation empty. A qualifying foundation assessment unlocks the proof and is traceable by ID | No readiness from a single downstream result
F · f_versioned_restoration | Published target of 10, change to 20, changed template reference, restoration and restart | Three saved versions. Task goal switches and switches back. Prior score remains 0.5 while current score is 0.8 | Direct publication, premature approval and unapproved application fail
G · g_shared_evidence | Two child metrics use one assessment and a third has independent zero evidence | Parent shows 0.5, known coverage 1.0 and two sources | Duplicate attribution cannot inflate the result to two thirds
H · h_uncertainty | Empty profile and no capacity input | No recommendation or numeric deviation. Missing indicators include assessment, capacity, activity and strategy | Reading the recommendation cannot create progress or advance revision
I · i_closed_loop_restore | Publish, accept, focus with ten heartbeats, finish, assess, weekly review with follow-up, gap, recover, back up, add extra work and restore | Restart recovers the original version, session, assessment, review and recovery records, exactly two tasks and a passing integrity check | Post-backup work is absent and missing history fails the test
J · j_temporary_exception | Active plan, temporary 10,000-basis-point allocation, 15-minute cap and new fixed 15-minute deadline | Selection fits the reduced budget. Adjusted distribution is present. Acceptance preserves the single version ID | No new strategic publication or change of mission

## Additional failure paths

- `horizons.rs` reproduces double booking across independent day and week requests, including redistribution outside the claimed dates. Releasing the original day makes work available again. It also covers stale continuation flags, deferred alerts and a satisfied intermediate node above a missing foundation.
- `loop_regressions.rs` exercises a graph larger than a page, a cyclic bulk import, conflicting task undo, incompatible measurements, alert wake-up, restart data, all five review periods and an explicit follow-up.
- `qualification3.rs` exercises 320 generated inputs, task status boundaries, all graph edge types, overrides, recovery edit authorization and optional work. `optimizer.rs` tests split dependencies and conditional reservations through real completion calls.
- AT-01 through AT-40 retain their own classifications in REQUIREMENTS_TRACEABILITY.md. These ten scenarios supplement that ledger. B16 follows a prerequisite outside the first graph page, B17 saves all five review periods with only one requested follow-up, B18 pages to record 126 without writing and B19 disables validation while the real draft response is held. They do not establish interactive Windows usability, offline runtime behavior or general mathematical optimality.

## Additional browser regressions on the packaged application sources

- B20 and B21 exercise a filtered task beyond the first hundred, a real dashboard deadline, and a report period change with an unchanged revision.
- B22 through B25 verify a 32-step path, mixed RTL and LTR notes, replacement evidence and a solved exercise with repeated attempts and separate error records.
- B26 starts with an editable concept sequence. Cancellation leaves the revision unchanged. Confirmation creates three unknown concepts with two prerequisite links. B27 transfers graph JSON between independent workspaces. Confirmation stays disabled while references remain unresolved. Destination IDs are local and sensitive resource notes stay out of the file. B28 navigates 500 concepts with a bounded DOM, opens the last path and leaves the revision unchanged.

- B29 and B30 verify the selected roadmap source, scenario switch with unchanged revision, dashboard widget order and last backup metadata after reload.
- B31 and B32 verify cancellation before idea conversion, subsequent draft creation and JSON export, plus a custom policy and a review cap that leaves an overdue item available later.
- B33 publishes only inside a disposable fixture. The operational recommendation, accepted task, running timer and version match. B34 tests minimap, keyboard zoom, collapse and a drag with a persisted position.
- B35 moves a deadline earlier than an accepted block. The weekly preview shows the conflict with the task title and ID, while leaving the revision unchanged. The four tests in commitments.rs also cover a changed estimate, a hard knowledge link, a disabled card, a time-zone change, explicit redistribution and a nine-task dependency chain across seven dates.

## Additional cross-module checks

The expanded suite uses the same runtime sources as 69529e9. Test-only changes through 0b78bb0 are covered by [the portable Rust run](evidence/qa3-expanded-rust.txt) and [the built web bundle run](evidence/qa3-expanded-browser.txt).

Case | Inputs and expected decisions | Failure excluded and observed evidence
---|---|---
K · midnight_offsets_dst_and_capacity_overrides | New York 00:00–04:00 across spring and fall. Los Angeles prior-date exam and overlapping UTC exam and London rest. Reserve 15. | Spring capacity 165 → 145 → 115 → 100 minutes, then 40 with a temporary limit, 25 minimum and 0 rest. Nonexistent start rejected. Fall gives 285, then 225 in UTC. Probes leave revision unchanged.
L · two_calendar_windows_keep_strategy_and_distinct_exception_targets | Two weeks around the Persian new year, 240 recorded minutes, two versions, a two-day override and a three-day override crossing a weekly boundary. | Two complete high-deviation windows initially suggest review. Baseline deviation stays 25% across the combined period. Separate adjusted deviations are 71.43% and 35.71%. Both exceptions prevent escalation. Gregorian and Persian displays and a restart retain the measurements.
M · restore_and_replay_linked_grades_across_policy_changes | Five linked recall records with outcomes good, easy, hard, again and good. Switch from default to two custom schedules, then reuse the earlier schedules. | A sixth grade after backup disappears on confirmed restore. Replaying the original five schedule events reproduces due dates and policy versions 1, 2, 3, 2, 1. There is no mastery evidence from recall alone.
N · B36 | A published synthetic plan, appointment, concept evidence, weekly and monthly activity, one review and temporary shares. | The area reads 60% baseline, 80% temporary and 75% recorded. Thirty-day recorded share becomes 60%. Opening the second goal from the roadmap and reloading preserves focus, version and database revision.
O · B37–38 | Matching and incompatible experiments plus a 101-result history. | Only comparable numbers share a chart. Reference IDs match the chosen source records across the page boundary. Reading results never increments the revision.
P · B39–42 | Task series, three language tracks, independently ordered courses and an archived project with a reversed stage. | A repeated occurrence creates no extra task. No automatic language assessment or plan appears. Only the near exam triggers a coverage warning. Stage skips require reasons. Research limits respect the academic exception and explicit override.
