# AXIOM 1.0.0 QA3 verification

**QA only.** Application, tests, installer configuration and installed resources are from `f8106e417dd4f3af555788c8e21a874b2ff2b73a`. The QA2 audit baseline was 7b0e7b20940e683faf2a546ecea3a5ede330bfd2. The previous MSVC installer was built from 9b2d58aba94b48eef0f9ad60e01ef471305c91e8. Documentation changes after the QA3 build are kept distinct in the source manifest.

## Recorded runs

Check | Result | Evidence under docs/evidence
---|---|---
ESLint, strict TypeScript, Vitest, production web build | Passed. 8 frontend cases. Vite reports a large chunk. | qa3-quality.txt
Rust formatting, locked Clippy with warnings denied, tests and IPC harness | 98 Rust tests passed. Existing migrations, rollback and crash tests retained. | qa3-rust.txt and the Windows job
Playwright, Chromium, Linux | 35 passed in 1.2 minutes against a fresh preview of the built UI, one worker | qa3-browser.txt
Windows Server 2025 hosted runner | 98 Rust tests, 8 Vitest cases and 35 Playwright workflows passed. Browser run 46.3 seconds. Offline NSIS installer built. | qa3-windows.txt and hosted job below
First failing regression inputs | Chronological output, duplicate cross-date allocation, indirect prerequisite and deferred notification assertions failed before their repairs. They pass in the final run. | qa3-reproductions.txt
Release workload | Three optimizer and volume runs. Separate production Chromium transition samples for both revisions. | qa3-benchmark.txt, qa2-release-baseline.txt and both ui-benchmark logs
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

## Hosted Windows scope

[Run 50194482299](https://github.com/arian237mf-commits/axiom/actions/runs/50194482299/job/154799859010) passed on Windows Server 2025. The unsigned per-user MSVC package installed on a fresh profile. The second instance closed. UI Automation confirmed distinct route transitions for Analytics, Knowledge and Dashboard. SQLite was checked read-only after first exit and after uninstall. Schema, foreign keys, non-unique exercise index and integrity checks passed. Plan versions, tasks, study sessions, assessments and mastery evidence remained empty. Reinstall and uninstall preserved the database hash at their respective boundaries. The runner was connected. Read SECURITY_REPORT.md for the six TCP snapshots and WINDOWS_QA.md for remaining client gates.

The earlier run at 6b29843 timed out in B1 and B2 before packaging. The current job serves the compiled assets for browser qualification. No assertions or deadlines were removed. The earlier package at 49bf60b and its client traffic observations remain in evidence. These historical results do not qualify the new build.

## Independent package check

- Actions artifact 17183210273 · 305493264 bytes · SHA-256 `458b452b07ea53cc117a0809bd82b02f3b5bb0d4b13071cb8d25c4fb2f802b0f`
- Installer · 305493100 bytes · SHA-256 `bb17d38d2ba7f2edd71e8f76e5fa90bc3d43ba0a3b0a27b948899fe8db6afedb`
- Installed axiom.exe · 21661184 bytes · SHA-256 `a4e39c1167041d20338b3e581540b4c28daeca145a80d46fa3a9b85e752ccd66`

Verified the received ZIP size and GitHub digest, extracted its sole installer and matched its hash to the Windows log. 7-Zip tested the NSIS archive. The extracted application matched the runner's installed executable. The installed guide, notes and two license files matched the build inputs. The self-extracting stub is PE32. The application target is x86_64-pc-windows-msvc. Neither the hash nor a runner pass replaces publisher signing.

## Reproduction

Use `python3 scripts/verify-qa.py path/to/download.zip` with Python 3.11 or newer to compare the Actions ZIP, contained installer, Windows log and regression totals. The script also accepts the extracted installer. Obtain a trusted copy of the expected digests before relying on them.

Use the locked toolchain in README.md. Build the harness before Playwright. Use scripts/verify.ps1 -BuildInstaller on Windows. Run python3 scripts/trace.py, python3 scripts/status.py and python3 scripts/check-evidence.py for the three ledgers and A–J citation checks. See SYSTEM_SCENARIOS.md for persisted inputs and negative cases. RELEASE_READINESS.md includes every unresolved identifier.
