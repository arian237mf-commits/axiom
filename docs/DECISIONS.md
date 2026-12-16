# Architecture decision records
## 001 • One local writer
Use the Windows Tauri 2 shell and a platform-neutral Rust library. A mutex serializes work off the webview thread. Use rusqlite with bundled SQLite in place of SQLx. Its synchronous Connection, backup API and user functions allow a single lock across an immediate transaction, clock transitions and a consistent archive. This trades away compile-time query validation. Exercise the statements on real temporary databases. UUID v4, UTC ms, calendar-local ISO dates and IANA zones are canonical.
## 002 • Boundaries
React/strict TS, CSS tokens and native HTML controls with accessible dialogs. Route state and invalidated read snapshots are transient. Browser tests inject a Playwright binding talking over stdio to the same Rust service. No HTTP data service, development listener in production or direct SQL API. Use light SVG and table views where charts are simple to minimize dependencies. Preserve user authored content verbatim in storage. Use an independent workspace directory for demonstration.
## 003 • Delivery
The selected host is Linux. Build the portable library and UI here. Keep Windows dependencies scoped to that target. Do not mark Windows gates green based on browser tests or cross compilation. No signing key supplied. See SPEC §§14–17 for acceptance and release conditions.
