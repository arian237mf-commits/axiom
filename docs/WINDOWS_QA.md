# Windows release checklist

**No native result recorded. Every case below is pending.** The current QA package targets Windows x64. It was linked on Linux and has no publishing signature. The QA NSIS script and the standard Tauri MSVC bundle are separate installer paths. Execute the matrix for every candidate proposed for release. Passing the QA package does not qualify another binary.

## Prepare

Use isolated, disposable Windows accounts and VM snapshots. Preserve all existing user data. Prepare Windows 10 and 11 x64 machines with a standard user, and a supported test image without WebView2 where available. Keep a second image with WebView2 already installed. Record OS build and support status, processor, architecture, RAM, storage, installed runtime version, display scaling and locale. Do not disable signature enforcement or endpoint protections. Follow organization policy if a binary is blocked.

From a trusted Windows build environment with the documented tools run these commands. The script fails on unsuccessful checks. Build tools can require internet access. Use separate disconnected test machines for application verification.

```powershell
rustc -Vv
node --version
pnpm --version
pnpm tauri info
.\scripts\verify.ps1 -BuildInstaller
```

Before installing the delivered QA file, compare its digest with SHA256SUMS.txt obtained from the trusted source. Confirm the Microsoft payload's publisher using the redistributable on the build machine. Keep a log of prompts or runtime errors.

```powershell
Get-FileHash .\AXIOM_1.0.0_x64_QA-setup.exe -Algorithm SHA256
Get-AuthenticodeSignature .\AXIOM_1.0.0_x64_QA-setup.exe
Get-AuthenticodeSignature .\MicrosoftEdgeWebView2RuntimeInstallerX64.exe
```

## Run on each target

| Case | Procedure and required evidence |
| --- | --- |
| Install and offline operation · AT-01, 30, 34 | Disconnect network before install. Test missing and preinstalled runtimes. Check runtime detection, failure messaging, Start shortcut and standard-user first launch. Capture blocked and attempted network activity by process. Verify local fonts, math, graph worker and every core workflow offline. Separate WebView2 runtime traffic from AXIOM activity. |
| Version and persistence · AT-02 to 05 | Start empty. Confirm zone and settings. Import an invalid document, check unchanged revision. Save a valid draft, reopen, publish, export and reimport into a second clean profile. Verify hashes, reference identity, direct change denial, explicit override and history. |
| Task and calendar · AT-06 to 12 | Reproduce §15 fixtures, conflicts and idempotency after restart. Include midnight, month-end, DST, timezone switch, holidays, all-day exclusive end and ICS import warnings. Check keyboard and pointer paths. |
| Learning and reporting · AT-13 to 18 | Link a session, validate unknown mastery, add evidence and grade. Reproduce weighted coverage and drift fixtures. Try two completed weeks and a pause. Compare report counts to source rows, including filtered views. |
| Focus and capture · AT-19 to 21 | Run free, quick, break and Pomodoro modes. Capture an idea. Pause, resume, finish twice. Kill only the test process during an active session. Restart, reconcile, sleep, resume and change clock in the disposable VM. Confirm uncertain intervals require consent. |
| Research, language and content · AT-22 to 25 | Test project cap, negative experiment, archive, local attachments, mixed Arabic, Persian and English math, search variants and long text. Verify local CSV, Markdown, JSON and printable HTML exports. |
| Backup and migration · AT-26 to 29, 36, 39 | Back up during activity, copy to another disk and restore into a clean account. Compare counts, active hash, managed file digests, linked path warning and integrity. Exercise corrupt input, stale approval, locked files, low disk, interrupted migration and swap recovery using disposable copies. Verify Trash, purge dependencies and backup retention. |
| Native shell · AT-31 to 33 | Launch twice, use tray menu, quit, reopen, opt into widget and autostart, test a shortcut conflict and change it. Test screen lock, midnight quiet hours, DND, calendar and timer notices, snooze and wake dedupe. Check autostart after logout and removal on uninstall. |
| Isolation and local envelope · AT-35, 38 | Open demo, create unique data and switch back. Confirm no leakage in search, reports or archives. Verify codec round-trip and duplicate rejection in the Windows Rust suite. |
| Accessibility · UI-01 to 05 | Check both languages, themes, calendar modes, high contrast, reduced motion, keyboard-only workflows, Narrator, mixed scripts, 1024×720 and 1366×768 at 100, 125, 150 and 200 percent scaling. Move both windows across monitors and disconnect the secondary monitor. |
| Performance · AT-37 | Run the stress test. In a disposable profile load the §13 volumes using a reviewed test fixture. Measure cold launch to interactive screen, 40 warm user actions and p95, then 60 seconds of idle CPU. Include the app and its WebView2 processes, record working sets and private memory separately. Check graph navigation and search during background work. Record hardware, raw samples, definitions, clock and tools. Targets are §13, including 3 s startup, 200 ms p95, around 1 percent idle CPU and 200 MB ordinary dashboard working set. No owner waivers exist. |
| End-to-end and upgrade · AT-40 | Complete draft, publication, day, focus, assessment, review, backup, restore, restart. Compare the report with recorded time and observations. Reinstall, upgrade over the previous candidate with a backup, and uninstall. Check data directory preservation, shortcut and startup cleanup. Do not remove the shared runtime. |

For every check record case ID, package SHA-256, environment, preconditions, observed behavior, expected behavior, evidence file, pass/fail/blocked, defect and rerun result. Redact personal text and full paths. Re-run after fixes and update the tracker. Do not authorize a release while §17 is open. Owner plan calibration and publication occur separately after installation and approval.
