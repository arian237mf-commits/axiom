# AXIOM 1.0.0 QA · verification report

**Release blocked.** The available host runs Debian GNU/Linux 13 x64. There was no Windows desktop, MSVC runner, WebView2 execution environment or code-signing identity. The available tools produced an unsigned x64 engineering installer. Nothing was installed on a Windows machine. Mandatory feature and verification work also remains. The test results cover specific cases and do not indicate a product completion percentage.

## Reproducible results

Run the commands in README.md from the repository root. See docs/evidence/ in the source archive for captured output with machine-specific directory prefixes shortened. Fixtures use disposable temporary SQLite databases. No personal plan or progress was inserted in the normal workspace.

| Layer | Result | Scope |
| --- | --- | --- |
| Frozen dependencies, lint, Prettier, TypeScript and Rust formatting | Passed | Node 24.22.3, pnpm 11.25.0, Rust 1.100.1 |
| Clippy with warnings denied | Passed | Linux host targets. Windows-only shell was cross-compiled separately. |
| Rust integration tests | 33 passed, 0 failed, 0 ignored | Real SQLite, injected clock cases, engine checks, competing writers, imports, backup and recovery, full service journey and stress. No separate in-crate unit cases. |
| Vitest | 6 passed | jsdom, React Testing Library, parsing and export |
| Playwright | 10 passed in 34.5 s | One Chromium worker, loopback Vite and a real temporary Rust subprocess per case. Tauri invoke was bridged to stdin. Native plugins are outside this test. |
| Frontend distribution | Passed with warning | 865.22 kB minified main JS, 265.39 kB gzip. Separate ELK worker 1593.71 kB. Bundle-size warning remains. |
| Windows GNU custom-protocol release link | Passed | 64-bit GUI PE, optimized at level 1. Imported libraries inspected with objdump. WebView2Loader.dll accompanies the executable. |
| Offline NSIS QA packaging | Passed static checks | NSIS 3.11 AMD64 Unicode. 7-Zip 25.01 archive test succeeded. Independent extraction/hash checks passed for all seven source payloads. |
| Native acceptance, MSVC and signing | Unexecuted | Follow WINDOWS_QA.md. Both native and functional gates remain open. |

B1 through B10 in the matrix are the browser cases in order. They check RTL to LTR and persistence, annual draft and Life Map navigation, persistent task completion, focus with quick capture, all 17 route headings and first sections at 1024×720 and 1366×768 with no page error or horizontal overflow, Persian keyboard capture and search, typed restore, ELK worker with a saved node, JSON draft through publication and accepted day after reload, and confirmed zone persistence. Browser reload keeps the Rust process. Rust integration tests independently reopen the database.

V1 through V6 check accessible dialog naming and links, sanitized mixed-language math, basic ICS round-trip and unsupported recurrence rejection, leap Nowruz conversion, escaped Persian printable HTML and spreadsheet formula neutralization. The screenshot comes from B5 and contains no demo activity.

The service journey confirmed a five-minute session, one task, one review, a quarter of a count metric and a retained periodic review after restore and restart. Additional tests opened competing connections and confirmed only one simultaneous start or approval succeeded. A stale recovery preview left task state and revision intact. A deliberately invalid acceptance rolled back. Calendar tests covered a nonexistent hour, an ambiguous hour, leap month end, time zone change, exclusive all-day end and a fixed cutoff. These tests do not cover all combinations or every control.

## Measurements

The host exposed AMD EPYC 9V74 hardware with a two-CPU cgroup quota and 8 GiB memory limit. These are virtual guest measurements in the Rust debug profile. The fixture creates 10,000 tasks, 5,000 topics, 15,000 links, 20,000 sessions, 50,000 review items and 50,000 review logs. The harness times each dashboard service request including its revision lookup. It records one reopen, one knowledge request and one search per run.

| Measurement | Run A | Run B |
| --- | ---: | ---: |
| Reopen existing populated database | 2.96 ms | 3.75 ms |
| Dashboard p50 of 40 | 22.11 ms | 22.51 ms |
| Dashboard p95 of 40 | 28.35 ms | 27.60 ms |
| Bounded knowledge response, 500 nodes | 85.24 ms | 89.64 ms |
| Normalized search | 59.17 ms | 69.47 ms |

An earlier run took 11.585 seconds for the knowledge response. Repeated study-output lookups lacked an appropriate index. Migration 003 added that partial index and related lookup indexes. Subsequent runs are recorded above. No conclusion about cold startup, Windows UI p95, rendering, idle CPU or total browser-process memory can be drawn from this test. No performance waiver was assumed.

## Dependency and package review

- The JavaScript audit reported no known vulnerabilities after upgrading KaTeX. Earlier RustSec findings affecting SQLite bindings and ZIP processing led to rusqlite 0.44.0, libsqlite3-sys 0.41.0 and zip 9.9.0 with default features disabled. The bundled archive format uses stored entries.
- cargo-audit 0.23.0 checked 527 dependencies against a local snapshot of 1,651 advisories. No known vulnerabilities were reported in that scan. It flagged five unmaintained packages, chrono 0.4.46, chrono-tz 0.10.4, zbus_names 4.3.5, zvariant 5.15.1 and zvariant_derive 5.15.1. Resolve maintenance risk, refresh the database and re-run both audits before release. Inventory entries labeled Check upstream require license review, as do the runtime redistributable and toolchain components.
- 7-Zip labeled the NSIS subtype with BadCmd=13 while reporting a successful archive test. The extracted payload hashes matched. The static reader cannot validate installer control flow, registry, repair, runtime detection or uninstall behavior.
- QA installer size is 309,498,170 bytes. Verify using the separate SHA256SUMS.txt. No publisher signature is claimed.

| Payload | SHA-256 |
| --- | --- |
| AXIOM_1.0.0_x64_QA-setup.exe | 5ce69a313cdc9b36c4441403fa8c3e9abbce46a5b335a31c8dda59ee44bcd089 |
| axiom.exe | c8cd8f6239755919c13a8885b93bfafcd61c81b18898bbca29235dfa94f7b276 |
| WebView2Loader.dll | 86545b66cdb0603bc26b626fb9ad610cb6e71f28d468f5ea66df23b03dda96d5 |
| Microsoft x64 standalone runtime installer | 00e9d4b9a1fc262393234092f4aa5ec565479caed2801d2df01634a7429674eb |

## Work remaining for release

The [implementation matrix](IMPLEMENTATION_STATUS.md) maps all 156 identifiers, including 40 acceptance cases. Each non-tested row retains the specific limitation. Functional gaps include full calibration, strategic hierarchy editing and roll-ups, flexible planning and complete recurrence interchange, transitive readiness, study and language analytics, artifact management, adjusted allocation, next-week suggestions, complete recovery decisions, category reminders, accessible navigation and storage maintenance controls. Some graphs and lists use bounded projections. Filters have explicit scope. Some labels, forms and error cases still need localization and screen-reader review.

Finish those features and their tests in dependency order. Expand randomized, interruption and migration tests. Re-run the complete portable suite, rebuild on Windows, complete the native matrix, resolve security and license risks and recheck §17. Code signing depends on an approved identity. Automated access to a Windows runner and a publisher identity were unavailable. No owner setup or approval has occurred.

## Milestone record

M0 established the repository, original specification, route map, ADRs and initial tracker. The following entries preserve the incremental test record. A passing slice was used to exercise subsequent integrations while open cases stayed outstanding. Several phase gates are still incomplete. The entries describe the state at each stage. Later work added limited simple ICS recurrence, further validation and the final regression above.

- M1 • 3 integration tests, one RTL/LTR browser flow and one component test passed. Initial jsdom showModal gap corrected with native open fallback. Windows startup pending.
- M2 • 5 Rust tests cumulative and 2 browser workflows passed. Snapshot projection timestamp typing fixed after a republish failure. Import and history field coverage still need full QA.
- M3 • 8 Rust tests and 3 Playwright workflows passed on serialized rerun. Concurrent Vite runs initially collided. Recurring ICS unsupported. DST gap rejects, folds use earliest UTC.
- M4 • 12 Rust tests and 3 Vitest cases passed. Browser distribution and file picker still require verification.
- M5 • 14 Rust tests passed. Project limit and override, negative result after archive, journal privacy in state and audit tested. Type check passed.
- M6 • 5 behavior tests plus 4 Chromium workflows passed. Windows GNU target cargo check passed on initial shell after switching C compiler from Zig to LLVM MinGW. No native execution.
- M7 • 20 Rust tests cumulative. 6 browser cases including 17 routes at 1366×768 and 1024×720, Ctrl+N and Ctrl+K passed. Persian dictionary expanded after sweep. No Windows DPI equivalent claimed.
- M8 • Windows GNU check succeeded with Tauri tray, autostart, file picker and reminder shell. pnpm build passed with a bundle size warning. Native gates remain blocked on Windows execution.
- M9 • 26 Rust tests passed including annual_to_backup, fresh restore, rollback, duplicate envelope, hostile inputs and purge dependency guard. KaTeX updated. pnpm audit reported no known vulnerabilities. 3 Vitest cases passed.
- M10 • Regression and cross-built QA package recorded above. Production release blocked.
- M11 • Deferred to the owner after a verified installation and explicit personal plan approval.
