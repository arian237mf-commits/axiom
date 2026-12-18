# QA4 Windows Server 2025

[Run 50355173353](https://github.com/arian237mf-commits/axiom/actions/runs/50355173353) built once, installed, launched, rejected a second instance, relaunched, uninstalled, reinstalled and preserved the empty synthetic profile. Schema 6, references, integrity and installed resource hashes passed. The installer includes the offline runtime payload. Five TCP snapshots showed no remote sockets. The Analytics interaction was unconfirmed. [Captured readings](evidence/qa4-windows.txt).

For client qualification use the QA4 artifact and schema 6 in the procedures below. Repeat on disconnected Windows 10 and 11 with WebView2 absent, then with an existing runtime. Test upgrades on a disposable populated schema 5 profile, the secondary folder picker across disk removal and return, and managed file repair with wrong and correct bytes. Retain continuous traffic capture and UI timings. Previous results below refer to their respective builds.

---

# Windows release checklist

**Production release blocked.** Use MSVC build 69529e9d4463f13dddb995627a3bf8ee7827c0ce for this matrix. Its [hosted Windows Server job](https://github.com/arian237mf-commits/axiom/actions/runs/50289681814) has a separate scope from Windows 10 and 11. TEST_REPORT.md records observed results. The previous QA2 package came from 9b2d58aba94b48eef0f9ad60e01ef471305c91e8. Earlier references to 8dba2c8 did not identify the package tested by that job.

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
Get-FileHash .\AXIOM_1.0.0_x64_QA3-setup.exe -Algorithm SHA256
Get-AuthenticodeSignature .\AXIOM_1.0.0_x64_QA3-setup.exe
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

## Client verification procedure

1. Snapshot a fresh standard-user Windows 10 or 11 x64 VM. Use one image with a supported WebView2 runtime and another where the runtime is already absent. Do not remove a system component to construct the test. Record winver, display scale, free storage, preferred calendar and input languages. Disconnect the guest network through the VM host, then check the installer digest against the delivered manifest.
2. Start the installer normally. Record prompts, setup log and runtime result. Launch AXIOM. Confirm that a new production profile has an empty task list, no mastery values, no plan activation and no invented progress. Open the Persian guide in the installation directory. Repeat with the other image.
3. With synthetic records, time 30 launches from process start to a responsive first control. Record cold and warm values separately. After ten quiet seconds sample process-tree CPU and working set over 60 seconds, including WebView2. Use Task Manager or Performance Monitor with the AXIOM process and its descendants selected. Repeat for an active report and populated graph. Record 30 user actions and sort latencies to obtain the nearest-rank p95. Capture date, image, VM resources and sample size.
4. Enable tray behavior. Start a focus session, wait for a checkpoint, close the main window and reopen by tray and by second launch. Verify exactly one AXIOM process and one active timer. Test all tray commands, explicit quit, autostart disabled and enabled through sign-out, a colliding shortcut, successful remapping, widget restoration, 100/150/200 percent DPI and monitor removal.
5. Suspend for at least two minutes during a session. After wake, resolve uncertain time and verify the session total, no overlap and one study record. Repeat with a forced test-process exit after a checkpoint. Test an OS time-zone change and date rollover. Check quiet hours, snooze and reminder deduplication. Confirm that the lock screen, widget and notification contain no journal content.
6. On an isolated test network with monitoring, observe traffic attributable to AXIOM, its WebView2 children and the OS runtime separately. Exercise normal routes, imports, backups, local documents and an idle period without opening external URLs. Investigate any traffic before accepting the privacy gate. Preserve only sanitized captures. Test explicit link opening separately.
7. Create a plan version, task, linked file, managed document and study record. Export a backup and verify it on a fresh profile. Record database counts and file digests. Upgrade from the previous installed version using a disposable profile copy. Recheck plan and managed file hashes, then uninstall and verify the data folder still exists. Repeat interrupted install, low space and locked-file cases on restored VM snapshots. Verify an unsuccessful restore leaves the previous profile readable.
8. Record each AT case as pass, fail or blocked with the exact build SHA-256, the test input, observed result and a redacted log or capture. Keep unresolved failures in RELEASE_READINESS.md. A successful lifecycle script alone does not qualify this matrix.

## QA3 additions for each client

1. Use the QA3 executable hash from TEST_REPORT.md. Record cold start, dashboard paint and the first successful response to Ctrl+Shift+3, then Ctrl+Shift+2 and Ctrl+Shift+1. Count a response only if a distinct route loads and displays its real controls. Run the sequence with 30 warm transitions per route. Compare p95 and report slow cases. Repeat after creating the §13 dataset in a disposable profile. Keep the dashboard alone for 60 seconds, then the graph and analytics in turn. Record process tree working sets and private counters separately.
2. On an isolated monitored network, collect process-attributed DNS, IPv4, IPv6, UDP and TCP events from before first launch through two idle minutes, timer, notifications, search, reports, restore, tray and quit. Record WebView2 and OS processes separately. Avoid following external links. Repeat on a clean image with the network disconnected before installation. A connection snapshot alone cannot clear NFR-09. Keep raw traffic logs private.
3. Confirm opt-in creates the correct HKCU Run value. Test startup on sign-in and verify disabling removes only AXIOM. Re-enable and upgrade over a backed-up QA2 test profile. Verify a current app registration survives upgrade. Test ordinary uninstall with the matching value, then separately a deliberately different synthetic AXIOM value in an isolated VM. The uninstaller should remove only the matching installed path, and both profiles should retain data. Do not edit a real account's registry for testing.
4. Start a timer, enable and disable the widget repeatedly and inspect process membership. Verify one shortcut registration and clean release under simulated conflicts. Reopen by tray while a different display is disconnected. Exercise hardware sleep, clock shifts and manual time correction, ensuring uncertain gaps are excluded.
5. With a recurring exam, a due task and a review, check nearest wake, quiet hours across midnight, snooze and category disable. A deferred task must not emit today's undated-time prompt. Verify no journal or private activity details are visible on the lock screen.
6. Run the input sequences in SYSTEM_SCENARIOS.md through the installed interface and compare record IDs through an export. Keep the reference service test results separate from client outcomes. Capture unexpected differences and rerun after each fix.

7. Use a synthetic QA2 profile with one solved problem and a retry sharing its exercise identifier. Save the pre-upgrade backup outside the installed directory. After upgrade, add two more attempts, one independent and one assisted. Confirm all four records, one unique exercise and the two chosen attempt categories. Restart, back up, restore and check again. Older programs must use a separate copy of the old profile.
8. Import a graph twice into two independent, empty profiles. Use the resource-title option in one transfer and match the local resource deliberately. Inspect the preview and cancel once, then confirm. Verify the intended association, no attached files and no assessment claims. Use the virtual table, arrow keys, End, Home, Page Down and Enter to check the last concept and its full path across graph pages.

## Linked evidence checks on Windows clients

Open the installed Persian guide from the program directory and compare all four installed document digests against the build record. Repeat after reinstall. Run B36 with a synthetic plan at 125% and 200% scale. Use only the keyboard to move between the roadmap point and its selected goal. Repeat B37 and B38 with a long Persian file title, a zero, a negative value and one unmeasured result. Inspect the scrollable table with Narrator. Record focus order, clipped text, application version and any unexpected write. No service-only or Chromium result certifies these client behaviors.
