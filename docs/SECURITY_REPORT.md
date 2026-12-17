# Privacy and security review · QA2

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

See evidence/qa2-pnpm-audit.txt and evidence/qa2-cargo-audit.txt. Recheck the advisory database at release, review direct date dependencies and trace target-specific transitive dependencies before updating the lock. Changes to date handling require DST, calendar conversion and review regressions.

## Open security gates

The QA executable and installer have no AXIOM publisher signature. Verify their digest with an independent trusted copy. Verify Microsoft runtime Authenticode on a trusted Windows workstation. Do not bypass signing or antimalware protections. Complete disconnected and monitored network tests on Windows 10 and 11, lock screen privacy checks, native WebView capability tests, file substitution and low-disk tests, backup fuzzing, dependency freshness review and signed upgrade verification. These findings do not amount to a penetration-test certificate.
