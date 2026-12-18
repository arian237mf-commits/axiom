# QA4 scope

The production npm dependency audit found no known issues. The local Chromium interaction benchmark observed no external HTTP(S) requests. These checks do not qualify all WebView2 traffic. The secondary archive is plaintext and outside automatic pruning. The desktop picker configures its destination independently of restored data. Use a trusted local disk. Windows mapped drives, reparse points and replacement media still require qualification. Earlier Rust maintenance findings remain open.

---

# Privacy and security review · QA3

## Boundary and findings

- The release UI loads bundled assets. In src and src-tauri/src, searches for fetch, XMLHttpRequest, WebSocket, sendBeacon, literal remote URLs and child-process invocation found no application backend, telemetry client or updater. The two external opening operations are in desktop/mod.rs. The webview CSP restricts connections to self and Tauri IPC. The dev server and browser test loopback exist only during development. Static inspection cannot establish what the Windows runtime or OS contacts.
- The main webview capability allows event subscription, dialogs and fullscreen. The widget capability permits event subscription only. Main dispatch checks the window label. The shell resolves file destinations after a native picker or an existing identifier. No unrestricted shell or webview filesystem capability was added. A compromised main renderer could still use permitted commands. Authorization should be rechecked per operation before release.
- Resource URLs require HTTP or HTTPS, a host and no embedded user credentials. An explicit external link can cause the default browser to contact another site. Local attachment paths must be absolute, use approved extensions, and avoid symbolic links. Windows checks additionally reject non-disk prefixes, alternate data streams and reparse metadata. Managed content is checked against its recorded SHA-256. File replacement after validation remains a possible race. External viewers and file contents are outside the sandbox.
- Dynamic SQL table and column identifiers come from the catalog or fixed application lists. User values are bound parameters. Tests cover invalid fields, hostile strings and replay of a UUID with a different body. Restore checks staging, a strict filename policy, archive limits, SQLite schema, migration hashes, FKs, selected domain invariants and integrity before replacement. See DATABASE_INTEGRITY_REPORT.md. Hashes detect changes but cannot authenticate an archive supplied by another person.
- Markdown uses an explicit DOMPurify tag allowlist without HTML attributes. KaTeX runs with trust disabled. Review HTML escapes user strings. CSV export uses spreadsheet formula defenses. See tests/core.test.tsx, journal_privacy, retry_stale_and_injection, hostile_and_corrupt and relocated_external_files_and_detach.
- SQLite, managed files, pre-migration copies, exports and ZIP backups are **unencrypted**. Sync payloads contain change values including private records. The separate audit table stores metadata. Removing a visible record cannot guarantee removal from event history or old copies. Protect the OS account and disks. Keep private backups off shared storage. No mobile transport, automatic external upload, AI API or credential is required.
- The public repository contains technical material, isolated fixtures and no user database or private annual plan. The public specification omits owner-specific background. Test evidence has shortened local paths. The application cannot provide privacy against local administrators or malware running as the user.

## Dependency evidence

The JavaScript lock audit returned no known vulnerabilities. Cargo Audit 0.23.0 loaded a local snapshot containing 1,651 RustSec advisories and checked 527 locked dependencies. It reported five unmaintained notices and no vulnerability requiring an available upgrade. The local snapshot does not establish global freshness. These notices remain open for maintenance review.

| Crate | Advisory |
|---|---|
| chrono | RUSTSEC-2026-0543 |
| chrono-tz | RUSTSEC-2026-0555 |
| zbus_names | RUSTSEC-2026-0371 |
| zvariant | RUSTSEC-2026-0370 |
| zvariant_derive | RUSTSEC-2026-0372 |

See evidence/qa3-pnpm-audit.txt and evidence/qa3-cargo-audit.txt. Recheck the advisory database at release, review direct date dependencies and trace target-specific transitive dependencies before updating the lock. Changes to date handling require DST, calendar conversion and review regressions.

## QA3 controls and evidence

The browser suite aborts external HTTP(S) requests and checks the captured origin list after each case. All 38 package-time workflows passed on both hosts. The expanded 42-case suite also passed on Linux. This harness uses loopback IPC and does not observe a packaged WebView2 process. The Rust and web production directories use local assets. The dynamic routing test and the independent Rust service tests cannot exclude networking by Windows components.

Three preliminary Server builds at b7697e1, 7cc9b52 and ff77ff6 each observed one non-loopback TCP connection in the app-owned process tree at an idle snapshot. The probes then in use did not identify the owner, destination, contents or direction of initiation. The runner used only synthetic inputs. No inference about disclosure of user information follows from these snapshots. See evidence/qa3-preliminary-windows.txt.

Beginning with 1bb398f, AXIOM explicitly asks both main and companion WebView2 instances to limit background networking and disable sync and first-run behavior. This replaces Wry's default argument list, which includes disabling SmartScreen. AXIOM does not request that security opt-out. These flags provide no network isolation guarantee. The new probe records owner category, remote port and state without recording remote addresses. See evidence/qa3-windows.txt for the build actually delivered. DNS, short-lived and UDP connections are outside these samples.

Graph import uses reference substitution and an acyclicity pass before writing. Batch undo verifies action type and current revision. Recovery confirmation replays edits and compares the preview fingerprint. These are consistency checks within a local trust boundary. They do not authenticate another user or encrypt a backup.

## Network observations and remaining qualification · NFR-09

The earlier build 49bf60b showed three established non-loopback TCP connections owned by WebView2 on port 443 in one idle sample. One connection was present in each dashboard-only sample, including after 60 seconds. The app's main process owned none of the observed connections. See evidence/qa3-49bf60b-windows.txt. Background flags alone did not eliminate those connections. The snapshots establish neither the contents nor whether the connections were initiated by client or peer. There was no owner data on the runner. Keep real records out of this build.

Both WebView2 entry points now request local-only host resolution with loopback and Tauri host exceptions. On 69529e9 the connected Windows Server run found zero established or connecting non-loopback TCP sockets in all six snapshots across Analytics, Knowledge, Dashboard, idle, relaunch and the steady dashboard. Earlier samples remain available for comparison. Different hosted runners and runtime versions preclude attributing the change solely to the resolver rule. These snapshots cannot exclude DNS, UDP, literal-IP traffic, OS services or short-lived connections. NFR-09 and AT-30 still require monitored and disconnected client runs.

B23 verifies that hostile HTML does not execute in the rendered note. The downloaded Markdown preserves the original source including HTML. Treat a raw export as untrusted input to other viewers. B27 verifies explicit cross-workspace mapping without copying a resource's notes or local ID. Graph descriptions and free text may contain user-supplied sensitive content.

## Open security gates

The QA executable and installer have no AXIOM publisher signature. Verify their digest with an independent trusted copy. Verify Microsoft runtime Authenticode on a trusted Windows workstation. Do not bypass signing or antimalware protections. Complete disconnected and monitored network tests on Windows 10 and 11, lock screen privacy checks, native WebView capability tests, file substitution and low-disk tests, backup fuzzing, dependency freshness review and signed upgrade verification. These findings do not amount to a penetration-test certificate.

The build checks all four installed resources against checkout hashes after install and reinstall. The verifier permits an optional inspection with an explicitly supplied local 7-Zip binary after digest verification. It checks the member list, application PE architecture, executable and runtime hashes and the four document payloads. This detects a mismatch with a trusted receipt. It does not authenticate the publisher. Earlier observations at f8106e4 are in evidence/qa3-f8106e4-windows.txt.
