# AXIOM 1.0.0 QA2 · verification

**Production gate remains open.** Package inputs come from 9b2d58a. Later qualification tests and reports do not alter the executable or its installed resources. No owner data was used. The full identifier and scenario matrices are REQUIREMENTS_TRACEABILITY.md and RELEASE_READINESS.md.

## Local testing

| Run | Actual outcome | Raw evidence under docs/evidence |
|---|---|---|
| Public baseline 0aa2d9c | 33 Rust, 6 frontend, 10 browser cases reproduced. Six new negative tests exposed failures. | baseline-defects.txt |
| Formatting, ESLint, TypeScript, Vitest, Vite, rustfmt, Clippy with warnings denied | Passed. Vite still flags large chunks. | qa2-quality.txt |
| Rust, locked dependencies | 60 passed, zero failures or ignored. Includes one in-crate forced restore failure, integration tests and a subprocess termination. | qa2-rust.txt |
| Frontend | 8 passed, including 24 years of calendar round trips. | qa2-quality.txt |
| Playwright with host Chromium | 13 passed with one worker in 36.7 seconds. | qa2-browser.txt |
| Volume and recovery | Full dataset measured, backup verified, restored row counts and database integrity checked. | qa2-benchmark.txt |
| Dependency checks | JavaScript audit clean, five Rust maintenance warnings outstanding. | qa2-pnpm-audit.txt, qa2-cargo-audit.txt |

All tests use temporary directories or synthetic in-memory input. Browser tests use the actual Rust service through a line-based test executable and isolated SQLite databases. Browser tests exclude the native Tauri boundary. B1–B13 in the tracker correspond to the ordered cases in tests/ui.spec.ts. V1–V6 identify tests/core.test.tsx. The remaining two frontend cases are in tests/period.test.ts. Older unprefixed logs describe the earlier build.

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

## Debugging evidence

- The original dashboard coverage logic excluded topics outside the graph viewport. The 510-topic regression now passes. The other five defect reproductions in tests/regression.rs cover replay payload mismatch, invalid targets and times, metric reference typing and generated deadlines or cancelled tasks.
- The first Windows run [49929746064](https://github.com/arian237mf-commits/axiom/actions/runs/49929746064) failed with access denied at the rename in interrupted_restore_and_auto. The test now releases the process database handle before constructing the post-crash disk layout. The live replace path already released it. The next Windows run [49931002289](https://github.com/arian237mf-commits/axiom/actions/runs/49931002289) completed test, build and lifecycle checks.
- The extended volume fixture initially requested a 1,000-minute reserve inside a 120-minute window. The engine correctly assigned zero minutes. The test now asks for a 12-minute reserve and still requires a positive allocation no greater than 108 minutes. Its first run also exposed a repeated review lookup. The fix and measured difference appear in PERFORMANCE_REPORT.md. The failing diagnostic is kept as qa2-slow-atlas.txt.
- A first browser round-trip fixture lacked a metric baseline and correctly failed validation. The successful case specifies both baseline and target. No valid test was disabled.

## Repetition

From the checkout follow README.md using pinned lockfiles. Run `bash scripts/check --locked` for Rust and the test harness on Linux, `pnpm test` and `CHROMIUM=/usr/bin/chromium pnpm test:e2e`. Run `cargo test --manifest-path src-tauri/Cargo.toml --locked --test stress -- --nocapture` separately for timings. The Windows workflow uses scripts/verify.ps1 and scripts/windows-smoke.ps1. The isolated runner refuses an existing AXIOM installation or profile. Interactive acceptance remains governed by WINDOWS_QA.md.

## Hosted Windows candidate

[Run 50052977234](https://github.com/arian237mf-commits/axiom/actions/runs/50052977234) completed successfully for commit 9b2d58aba94b48eef0f9ad60e01ef471305c91e8. The workflow tested 55 Rust cases and 11 browser cases present in that commit, ran the frontend checks, built one MSVC offline package and performed the installation checks on Windows Server 2025. Five additional Rust cases and two browser cases were subsequently run on Linux. The later commits contain only test, verification and documentation work. See evidence/qa2-windows.txt for selected job output.

The fresh runner opened a main window and created a database. The second process closed while the original remained running. The app was closed, reinstalled without changing the database digest, opened again and uninstalled. The executable disappeared and the database digest matched. This verifies the specified checks on the hosted machine. The local service process, WebView2 navigation and installed end-to-end workflows still need the client procedures in WINDOWS_QA.md.

The GitHub Actions artifact ZIP SHA-256 was 88142cce46d230a530dee2ea847a6d0fbe528b556950591d5aef9ccda3a422a3. The file inside it was renamed AXIOM_1.0.0_x64_QA2-setup.exe without changing its bytes. The installer digest 4d01e83ca7704700b03e879d302513c65bd7f4bf53c7a619da58f19c37f10e94 matches the file used by the Windows script. After independent extraction, the application digest c806fe71b3128a5c5fc312eaa644e4b0bc3f9a4668145e3843336878a7361e94 matches the installed file. The runtime also matches the independently obtained Microsoft x64 standalone redistributable. 7-Zip reports a BadCmd=13 subtype marker when reading NSIS. Static extraction cannot certify script execution. The Windows run supplies separate behavioral evidence.

Regenerate both status files from the ledger and run `python3 scripts/check-evidence.py` to cross-check all verified test names. For a Git-produced archive use `python3 scripts/verify-source.py PATH_TO_ZIP --revision COMMIT`. It checks entries, ZIP CRCs, file contents against Git objects and the archive comment. A source checksum is independent of the Windows build. The project does not claim byte-for-byte reproducibility of independently rebuilt installers.
