# AXIOM 1.0.0 · Windows engineering build

**Release blocked. Use disposable test data in an isolated Windows account.** The application is a local, Persian-first study planner with an English interface. All 17 routes run against a Rust/SQLite service. Some mandatory workflows are incomplete. A Windows Server runner tests the MSVC package. Interactive and disconnected Windows 10 and 11 qualification remains open. No personal plan has been published. See [the requirement matrix](docs/REQUIREMENTS_TRACEABILITY.md) and [test report](docs/TEST_REPORT.md) before evaluating.

- [راهنمای فارسی، نصب، برنامه سالانه، کار روزانه و پشتیبان‌گیری](docs/USER_GUIDE_FA.md)
- [Release notes](docs/RELEASE_NOTES.md) and [Windows verification](docs/WINDOWS_QA.md)
- [Public technical specification](docs/SPEC.md), [routes](docs/ROUTES.md) and [architecture decisions](docs/DECISIONS.md)
- [Data model](docs/DATA_MODEL.md) and [IPC](docs/IPC_CONTRACTS.md)
- [Dependency inventory](THIRD_PARTY_NOTICES.md) and [collected license files](LICENSES.txt)
- [Plan schema](schemas/plan-import.schema.json) and [editable draft template](schemas/plan-template.json)

- [Decision flow](docs/CLOSED_LOOP_ARCHITECTURE.md), [scenarios A through J](docs/SYSTEM_SCENARIOS.md) and [scheduling comparison](docs/SCHEDULER_COMPARISON.md)
- [Functional and verification gaps](docs/FUNCTIONAL_BLOCKERS.md) and [environment-only checks](docs/ENVIRONMENT_BLOCKERS.md)

## Evaluate the unsigned installer

[QA4 installer and checksums](docs/QA4_ARTIFACTS.md) · [Release gates](docs/RELEASE_READINESS.md)

Compare the downloaded file to SHA256SUMS.txt before any test. A checksum alone cannot authenticate an unsigned publisher. Respect OS and organization security controls. The **QA4 MSVC** build uses NSIS, installs per user under %LOCALAPPDATA%\AXIOM and includes the x64 Microsoft Evergreen offline installer. It attempts local runtime setup if the runtime is absent. Use the Start menu entry AXIOM. The installer and app use different directories. A later release with the same application identifier may open the same data.

The Dashboard suggests a local zone. Confirm it, or use Settings. Verify the Persian or Gregorian calendar, first weekday and preferences. Create or import an annual draft in Goals. Editing and importing alone do not publish anything. Schedule a day, confirm a proposal, start Focus and explicitly finish. Periodic reviews are snapshots of recorded data. The optional demo workspace has separate storage. **Do not test restore or reset with personal data.** Archives are unencrypted and include journal entries and history. Linked files stay outside backups. Backup safety and local retention are described in docs/DATA_MODEL.md.

## Toolchain and tests

Working portable environment was Debian 13 x64, Node 24.22.3, pnpm 11.25.0, Rust 1.100.1, Tauri CLI 2.13.1, Playwright 1.66.0 and Chromium 156.0.8078.79. The lockfiles pin all package resolutions. Use a trusted development machine with dependencies or package caches available. Development tools need downloads during first setup. Release-mode UI assets including fonts and the graph worker are local.

Run from the repository root. On Windows use a matching Rust stable MSVC host, Microsoft C++ Build Tools with Desktop development with C++ and Windows SDK, and WebView2. See [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) and [installer guide](https://v2.tauri.app/distribute/windows-installer/). The Windows script scripts/verify.ps1 automates the checks below on the hosted runner. See docs/TEST_REPORT.md for the tested revision.

```powershell
pnpm install --frozen-lockfile
pnpm lint
pnpm exec prettier --check src tests
pnpm typecheck
pnpm test
pnpm build
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets --locked -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
cargo test --locked --manifest-path src-tauri/Cargo.toml --test stress -- --nocapture
cargo build --manifest-path src-tauri/Cargo.toml --locked --features harness --bin harness
pnpm exec playwright install chromium
pnpm test:e2e
```

Set CHROMIUM to an installed Chromium executable to use it instead of downloading Playwright Chromium. Leave port 5173 available. Browser tests start the test harness on a temporary database. For a release check, run pnpm build and set AXIOM_E2E_BUNDLE=1 before pnpm test:e2e. This mode serves compiled assets from a fresh loopback listener. The default uses the development UI. Opening the Vite dev URL alone cannot operate the backend. Stop the test process before starting a Tauri dev session.

```powershell
pnpm tauri dev
# Exit the app before building.
pnpm tauri build --target x86_64-pc-windows-msvc --bundles nsis
```

The Tauri MSVC installer is produced under src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis. Tauri is configured for offlineInstaller and currentUser. It needs a Windows runner and the full manual matrix. Repackage notices and documentation with that candidate and check offline runtime installation again. No certificate was provided.

## Alternative cross-build on Linux x64

The checked-in QA scripts build a Windows GNU target. This procedure requires the reviewed Microsoft WebView2 x64 offline redistributable, a current rustup installation with the GNU target, LLVM-MinGW, GNU binutils, NSIS 3.11 with AMD64 Unicode stubs and 7-Zip 25.01 with NSIS support. No key or signer is needed to reproduce the unsigned QA build. Recheck Microsoft redistribution terms, authenticity and license notices before distribution. The runtime build downloaded from [Microsoft](https://go.microsoft.com/fwlink/?linkid=2124701) can change. Its recorded hash is in TEST_REPORT.md.

The build used [llvm-mingw-20261215-ucrt-ubuntu-22.04-x86_64.tar.xz](https://github.com/mstorsjo/llvm-mingw/releases/tag/20261215) with SHA-256 7f4e94c4c3a22644d55d161c15c3c0cb4aae2373a83af87e460bb8c0af7058be. Use a private extracted prefix. Rust's GNU target requests libgcc names, supplied by the compiler runtime and unwind archives in this prefix. The commands below assume an unused local tools directory containing those inputs.

```bash
rustup target add x86_64-pc-windows-gnu
export LLVM_MINGW="$PWD/tools/llvm"
lib="$LLVM_MINGW/x86_64-w64-mingw32/lib"
test -f "$lib/libgcc.a" || ln -s "$LLVM_MINGW/lib/clang/23/lib/windows/libclang_rt.builtins-x86_64.a" "$lib/libgcc.a"
test -f "$lib/libgcc_eh.a" || ln -s "$lib/libunwind.a" "$lib/libgcc_eh.a"
export WEBVIEW="$PWD/tools/MicrosoftEdgeWebView2RuntimeInstallerX64.exe"
export OUTDIR="$PWD/artifacts"
pnpm install --frozen-lockfile
pnpm build
bash scripts/qa-cross.sh
bash scripts/qa-package.sh
```

For extracted distributions set NSISDIR, MAKENSIS and SEVENZIP to the NSIS data directory and full paths of the two executables. The packaging script tests the archive and compares the seven input payload hashes. Build timestamps, runtime revisions and tools can change the final hash. No bit-identical build guarantee is implied.

## Historical QA3 release controls

[Release status](docs/RELEASE_READINESS.md) lists each open row. See [changes](docs/CHANGELOG.md), [database checks](docs/DATABASE_INTEGRITY_REPORT.md), [measurements](docs/PERFORMANCE_REPORT.md), [security review](docs/SECURITY_REPORT.md) and [open limitations](docs/KNOWN_LIMITATIONS.md). The tracker is rebuilt with `python3 scripts/trace.py` followed by `python3 scripts/status.py`. The Windows QA workflow runs on manual dispatch or changes to the workflow or smoke script. Only an isolated GitHub-hosted runner may execute the installer smoke script. The workflow retains a passing binary for seven days.

## Maintenance

Use pnpm audit and cargo audit -f src-tauri/Cargo.lock with an up-to-date RustSec database. Regenerate the inventory with python3 scripts/notices.py after resolving dependencies for Windows and before rebuilding the UI. Run python3 scripts/trace.py after changing per-ID evidence in that file. The tracker checks IDs against the public technical specification. Its test outcomes are a human-reviewed record. The script does not run tests. Migrations already used by a workspace are immutable. Add a numbered migration and update the Rust migration list, fixtures and schema compatibility. Keep test fixtures out of the production workspace.
