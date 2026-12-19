# QA7.1 · settings, archives and local replay

One targeted pass on QA7 0bb9a90 plus the QA7.1 changes. [Distinct passes](evidence/qa71-data.txt) cover 43 release Rust tests, three selected Vitest cases and seven bundled Chromium workflows backed by disposable SQLite profiles. Four additional unit cases were outside the selection. TypeScript, Vite, ESLint, formatting, Clippy and the Windows x64 GNU compile check passed. Vite warned about chunks above 500 kB. No installer or native client execution.

Three repair groups were checked selectively. The ZIP fixture needed fallible entry-name handling. A nested selector label interfered with two existing accessible names. An independent uncommitted writer blocked an immediate transaction during backup. The corrected snapshot pins a reader and restores only committed content. Browser retries covered the two labels, the reset selector and typed restore. The Windows compile check and affected archive, upgrade and attachment cases were revalidated after the snapshot correction.

| Synthetic case | Observed result |
| --- | --- |
| A–C | Sparse year boundary, leap day, local midnight, pruning after verification, queued edit isolation and reconnect without a second primary archive passed. |
| D–E | Cancellation, interrupted directory replacement, low-space preflight, malformed structure, declared size, reparse flag, count and schema rejection preserved active data. |
| F–H | Two plan versions, partial work, evidence, reviews, journal and managed file survived replacement. Exported catalog and historical report compared equal. Demo deletion preserved production. Shared content and external files survived purge. |
| I–J | Sparse schema 3 settings and ambiguous receipt restored to schema 9. Legacy replay rejected, explicit fresh command accepted. Preference resets, diagnostic privacy, file codec, duplicate rejection, tombstones and device sequence continuity passed. |

Windows 10/11 still require native picker and cancel interaction, demo handle release, WebView2 download, NTFS reparse and full-volume write-failure tests. Portable free-space rejection used an impossible size request. No disk was filled. The simulated drive disconnect used a renamed directory.

# QA7 · analytics and feedback

One targeted run on QA6 ff12aac plus the QA7 changes. [Captured evidence](evidence/qa7-feedback.txt) covers 55 release Rust tests, five selected Vitest cases and 11 Chromium workflows with real IPC and disposable SQLite profiles. All passed. Migrations and archive restores covered schemas 1–8. TypeScript, ESLint, Prettier, rustfmt, Vite and the evidence ledger passed. Vite warned about a main chunk over 500 kB. Clippy flagged a single-item loop, then a test digit separator. Both were fixed. Two targeted Clippy retries, affected-file formatting and two reminder cases passed on the final code.

| Fixture | Observed invariant |
| --- | --- |
| A–C | 1,680 planned minutes, 82,800 confirmed seconds. Duration ratios 82.14% total, 33.33% analysis and 225% ML. One recorded plus one explicit zero gives 50% known-day activity. Missing, holiday and pause remained distinct. Shared time counted once. |
| D–E | Tehran publication day persisted across a Los Angeles timezone change and a later capacity change. Corrected weekly evidence created version 2 with one follow-up and a pending strategic request. |
| F–G | Fourteen expired occurrences retired on confirmation. The partial task retained 15 minutes and the fixed exam survived. Vacation return and relink preserved the prior bookmark. |
| H–J | Opt-out, linked private entries, edit, pagination, backup restore and filtered report parity passed. The academic chain retained the original review and accepted day through handoff, interruption and continuation. |

B17 exercises five periods. B51 types one next action, previews, checks follow-up and confirms, with additional save and resume steps for the draft. An unmodified current weekly range needs two buttons and no mandatory text. This is interaction evidence only. REV-01 still needs actual human timing. REV-03 needs Persian WebView2 print layout qualification on Windows. B54 covers manual return in Chromium, and G uses real local file moves and service-level relinking. No native picker test or installer build was run.

---

# QA6 · learning, projects and resources

One affected-systems pass from QA5.1 de50537. Initial Rust compilation stopped at E0624 before tests. After changing assessment history visibility to crate scope, only blocked Clippy, release tests and harness compilation were retried. TypeScript and the Vite build, ESLint, Prettier, Rust formatting, Clippy with warnings denied and the Windows GNU x64 desktop type check passed. No installer or benchmark.

[Captured cases](evidence/qa6-academic.txt) include 38 Rust passes, four selected Vitest passes and 13 Chromium passes. All A–J ran against isolated SQLite profiles. B46 checks automated quick finish in under ten seconds and deferred checklist editing. It does not measure human usability. B47–B50 cover correction, CSV replay, failure reporting and duplicate resolution. Upgrade fixtures span schemas 1–7. File tests exercised real local files and directories through the service. Windows 10/11 picker, opener and reparse checks remain pending.

---

# QA4 verification

One coordinated pass. Linux release service and Chromium results are in [Rust](evidence/qa4-rust.txt), [browser](evidence/qa4-browser.txt) and [performance](evidence/qa4-ui-benchmark.txt). These lists include the successful targeted repair. The Windows job builds its own assets from the same source and exercises the native installer. Prior QA3 records below are historical.

- Rust 104 first-pass successes and one failure. The mirror test exposed Path prefix normalization of double slash to root. String prefix validation fixed it. Only mirror_failure_preserves_primary_and_retries was repeated and passed. Total 105, including A–J, migration, restore, transaction, scheduler, integrity and import cases.
- Clippy rejected a cloned single-item slice in plans.rs. Replaced it with std::slice::from_ref and the affected Clippy check passed. Two targeted reruns in total. The browser harness does not expose native folder selection.
- Prettier, ESLint, rustfmt, TypeScript and Vite passed. Eight Vitest cases and 42 Playwright workflows passed. pnpm audit --prod reported no known vulnerabilities. No new Rust advisory clearance.
- The drift test covers persisted dismissal, stale-window rejection, reset and manual restoration. CAL-01 awaits full visual and timezone verification. No additional original acceptance scenario is claimed. See [Windows QA](WINDOWS_QA.md) for the native stage.

---

# AXIOM 1.0.0 QA3 verification

**QA only.** Application, package-time tests, installer configuration and installed resources are from `69529e9d4463f13dddb995627a3bf8ee7827c0ce`. The QA2 audit baseline was 7b0e7b20940e683faf2a546ecea3a5ede330bfd2. The QA2 MSVC installer was built from 9b2d58aba94b48eef0f9ad60e01ef471305c91e8. Supplementary tests, documentation and verification tooling follow the build. Application code and bundled resources match the package checkout. The expanded portable test revision is 0b78bb09ca5dc8c488e82fa113bd51f2cd296866.

## Recorded runs

Check | Result | Evidence under docs/evidence
---|---|---
ESLint, strict TypeScript, Vitest, production web build | Passed. 8 frontend cases. Vite reports a large chunk. | qa3-quality.txt
Rust formatting, locked Clippy with warnings denied, tests and IPC harness | 98 Rust tests passed. Existing migrations, rollback and crash tests retained. | qa3-rust.txt and the Windows job
Playwright, Chromium, Linux | 38 passed in 1.3 minutes against a fresh preview of the built UI, one worker | qa3-browser.txt
Windows Server 2025 hosted runner | 98 Rust tests, 8 Vitest cases and 38 Playwright workflows passed. Browser time 54.8s. Offline NSIS installer built. | qa3-windows.txt and hosted job below
First failing regression inputs | Chronological output, duplicate cross-date allocation, indirect prerequisite and deferred notification assertions failed before their repairs. They pass in the final run. | qa3-reproductions.txt
Expanded portable suite | 101 release Rust cases, 8 frontend cases and 42 Chromium workflows in the respective suites. These counts include the package-time tests. Lint, strict type checking, formatting and release Clippy passed. | qa3-expanded-rust.txt and qa3-expanded-browser.txt
Release workload | Three optimizer and volume runs on identical service sources at f8106e4. Separate production Chromium transition samples for both revisions. | qa3-benchmark.txt, qa2-release-baseline.txt and both ui-benchmark logs
Dependencies | No known production npm advisory reported. Five unmaintained Rust notices in the local database. | qa3-pnpm-audit.txt and qa3-cargo-audit.txt

The browser harness launches a Rust executable for an isolated temporary workspace. All persisted requests use the application service. The browser tests replace the Tauri IPC transport. They do not certify native dialogs, notifications, the installed WebView or real hardware. No owner data was used. B numbers follow tests/ui.spec.ts in file order. V1 through V6 are in tests/core.test.tsx and two other frontend tests are in tests/period.test.ts.

## Browser checks

1. Foundations test RTL, English switching and persistence.
2. Annual draft and roadmap navigation.
3. Task completion and reopen state after reload.
4. Focus with idea capture.
5. Empty dashboard and 17 route layouts, with limited evidence of deeper controls.
6. Keyboard capture and Persian search.
7. Typed restore confirmation.
8. Graph worker with a stored node.
9. JSON import, publication and accepted day across reload.
10. Timezone confirmation.
11. Seven-day preview, acceptance, reload and seven retained days.
12. Annual JSON download and reimport in an independent profile with linked child goal, metric, goal dependency and quarterly period. The reopened draft matched and remained unpublished.
13. Negative result exported from an archived research project with its resource reference and measured value.
14. Fresh workspace shows missing data. Keyboard navigation switches analytics, knowledge and dashboard.
15. Batch priority edits and undo in the task workspace.
16. Cross-page Atlas search and a missing prerequisite outside the current 500-node window.
17. Five review periods preview, save and reopen. Exactly the requested weekly follow-up is created.
18. All 126 overdue rows are reachable. Paging leaves the revision unchanged.
19. While a real draft response is held, publication validation remains disabled. It becomes available on delivery.

20. Normalized task query beyond the first hundred records.
21. Date range and read-only drill-down to the original task.
22. Paged 32-step prerequisite path filtered by text and unmet status.
23. Mixed Persian and Arabic note, LTR KaTeX, hostile HTML and exact Markdown export.
24. Self-report, replacement assessment and last review date.
25. Two retries of a solved problem with independent error histories.
26. Editable Atlas template preview, cancel and confirm.
27. Graph download and explicit reference mapping in a separate workspace.
28. Virtual table keyboard navigation, 500 concepts, unchanged revision.
29. Three roadmap scales, two scenarios and linked details.
30. Persisted dashboard visibility, order and real backup timestamp.
31. Archived idea search, cancelled conversion, draft project and linked export.
32. Eight intervals, a daily limit of one and an overdue card after reload.
33. Synthetic published mission through accepted recommendation to focus.
34. Atlas zoom, minimap, collapse and persisted drag position.
35. Changed deadline shown by title, ID and cause on a retained day.
36. Compare allocation and activity across periods, then open the corresponding goal from a roadmap point.
37. Compare experiment settings and evidence without plotting incompatible groups or missing numbers.
38. Select results across two pages of 101 records.

### Additional portable browser checks

39. Create a child task, link a resource, add a prerequisite, create a series and generate an occurrence twice.
40. Add the two language templates, edit independent objectives and filter samples. Defer a third language without adding a plan.
41. Compare course coverage and evidence with nonalphabetical chapter order and two exam dates.
42. Verify project fields, rejected unauthorized jumps, recorded stage reasons, activation limits and post-archive history.

The supplemental Rust tests are in navigation_boundaries.rs. K–P in SYSTEM_SCENARIOS.md detail inputs and expected results. The first teardown experiment left one synthetic database after forced termination and zero after closing stdin. The rerun used a dedicated temporary directory and found zero remaining main.sqlite files after all 42 checks. Test cleanup does not modify the installed application.

## Hosted Windows scope

[Run 50289681814](https://github.com/arian237mf-commits/axiom/actions/runs/50289681814/job/155116398208) passed on Windows Server 2025. The unsigned per-user MSVC package installed on a fresh profile. The second instance closed. UI Automation confirmed distinct route transitions for Analytics, Knowledge and Dashboard. SQLite was checked read-only after first exit and after uninstall. Schema, foreign keys, non-unique exercise index and integrity checks passed. Plan versions, tasks, study sessions, assessments and mastery evidence remained empty. Reinstall and uninstall preserved the database hash at their respective boundaries. Installed hashes for both license files, release notes and the Persian guide matched the checkout on both installations. The runner was connected. Read SECURITY_REPORT.md for the six TCP snapshots and WINDOWS_QA.md for remaining client gates.

The earlier run at 6b29843 timed out in B1 and B2 before packaging. The current job serves the compiled assets for browser qualification. No assertions or deadlines were removed. The earlier package at 49bf60b and its client traffic observations remain in evidence. These historical results do not qualify the new build.

## Independent package check

- Actions artifact 17224769259 · 305491209 bytes · SHA-256 `1a6b19aa84bf8eab688f5fcf2c32ef90db8bef653b958cbc63afbb342a3c4160`
- Installer · 305491045 bytes · SHA-256 `3d3db4bfedfe60950d7396caa0414386c29d07e2f3638754f931aa2fe708f9c7`
- Installed axiom.exe · 21663232 bytes · SHA-256 `f8411735d2ec51ae9e339e3048e6fa61bbf605236bfa7798c098ec270c214293`

Verified the received ZIP size and GitHub digest, extracted its sole installer and matched its hash to the Windows log. 7-Zip tested the NSIS archive. The extracted application matched the runner's installed executable. The installed guide, notes and two license files matched the build inputs. The self-extracting stub is PE32. The extracted application header identifies AMD64. The application target is x86_64-pc-windows-msvc. Neither the hash nor a runner pass replaces publisher signing.

## Reproduction

Use `python3 scripts/verify-qa.py path/to/download.zip` with Python 3.11 or newer to compare the Actions ZIP, contained installer, Windows log and regression totals. The script also accepts the extracted installer. With a trusted local 7-Zip binary use `python3 scripts/verify-qa.py --inspect-with 7zz AXIOM_1.0.0_x64_QA3-setup.exe` to repeat member checks. Obtain a trusted copy of the expected digests before relying on them.

Use the locked toolchain in README.md. Build the harness before Playwright. Use scripts/verify.ps1 -BuildInstaller on Windows. Run python3 scripts/trace.py, python3 scripts/status.py and python3 scripts/check-evidence.py for the three ledgers and A–J citation checks. See SYSTEM_SCENARIOS.md for persisted inputs and negative cases. RELEASE_READINESS.md includes every unresolved identifier.
