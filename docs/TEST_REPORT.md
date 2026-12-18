# AXIOM 1.0.0 QA3 verification

**QA only.** Application, tests, installer configuration and installed resources are from `49bf60b30303fadfc0bb7c56a1145a0cdb59de8c`. The QA2 audit baseline was 7b0e7b20940e683faf2a546ecea3a5ede330bfd2. The previous MSVC installer was built from 9b2d58aba94b48eef0f9ad60e01ef471305c91e8. Documentation changes after the QA3 build are kept distinct in the source manifest.

## Recorded runs

Check | Result | Evidence under docs/evidence
---|---|---
ESLint, strict TypeScript, Vitest, production web build | Passed. 8 frontend cases. Vite reports a large chunk. | qa3-quality.txt
Rust formatting, locked Clippy with warnings denied, tests and IPC harness | 90 Rust tests passed. Existing migrations, rollback and crash tests retained. | qa3-rust.txt and the Windows job
Playwright, Chromium, Linux | 19 passed in 1.4 minutes with a single worker, including 4 extended cases after B15 | qa3-browser.txt
Windows Server 2025 hosted runner | 90 Rust tests, 8 Vitest cases and 19 Playwright workflows passed. Browser run 36.5 seconds. Offline NSIS installer built. | qa3-windows.txt and hosted job below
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

## Hosted Windows scope

[Run 50172309224](https://github.com/arian237mf-commits/axiom/actions/runs/50172309224/job/154723281328) completed successfully. On a fresh hosted Server profile it installed the unsigned per-user package, observed the window and SQLite file, closed a second instance, reinstalled with the same database hash, launched again and uninstalled while retaining the database. Automatic input probes did not confirm analytics or knowledge route changes. The dashboard was already active. These probes do not establish interactivity. The runner was connected. Three WebView2 connections on port 443 appeared at idle. See SECURITY_REPORT.md, PERFORMANCE_REPORT.md and WINDOWS_QA.md.

A prior run at 1bb398f stopped during browser tests B7 and B9. Neither timeout proved a particular OS-level cause. The new controls, rename retry policy and delayed-response test are described in ADR 023. Earlier QA3 installers and their measurements are evidence only and are superseded by this build.

## Independent package check

- GitHub Actions artifact 17171554330 · 305661372 bytes · SHA-256 `69d3f2d6e5a4eb98dbc4982fb693037d7f190b8d6578e9c4aae3f704b88a5c65`
- Installer · 305661208 bytes · SHA-256 `dc6546a0b4a58593b49c6d49d202905fd3eeb3deda63356a3d20efc2f5eda9ee`
- Installed axiom.exe · 21593600 bytes · SHA-256 `48f3b5003c28979e9f2292881e67eb774836bd6119030299db0e27d19db9ab0a`

Verified the received ZIP size and GitHub digest, extracted its sole installer and matched its hash to the Windows log. 7-Zip tested the NSIS archive. The extracted application matched the runner's installed executable. The installed guide, notes and two license files matched the build inputs. The self-extracting stub is PE32. The application target is x86_64-pc-windows-msvc. Neither the hash nor a runner pass replaces publisher signing.

## Reproduction

Use the locked toolchain in README.md. Build the harness before Playwright. Use scripts/verify.ps1 -BuildInstaller on Windows. Run python3 scripts/trace.py, python3 scripts/status.py and python3 scripts/check-evidence.py for the three ledgers and A–J citation checks. See SYSTEM_SCENARIOS.md for persisted inputs and negative cases. RELEASE_READINESS.md includes every unresolved identifier.
