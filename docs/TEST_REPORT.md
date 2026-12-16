# Verification log
Run from repository root. The milestone suites in src-tauri/tests run with cargo test --manifest-path src-tauri/Cargo.toml. UI checks use pnpm typecheck, pnpm test and pnpm test:e2e. Native checks require the separate Windows matrix. Failures and gaps stay open until rerun.
M1 • 3 integration tests, one RTL/LTR browser flow and one component test passed. Initial jsdom showModal gap corrected with native open fallback. Windows startup pending.
M2 • 5 Rust tests cumulative and 2 browser workflows passed. Snapshot projection timestamp typing fixed after a republish failure. Import and history field coverage still need full QA.
M3 • 8 Rust tests and 3 Playwright workflows passed on serialized rerun. Concurrent Vite runs initially collided. Recurring ICS unsupported. DST gap rejects, folds use earliest UTC.
M4 • 12 Rust tests and 3 Vitest cases passed. Browser distribution and file picker still require verification.
M5 • 14 Rust tests passed. Project limit and override, negative result after archive, journal privacy in state and audit tested. Type check passed.
M6 • 5 behavior tests plus 4 Chromium workflows passed. Windows GNU target cargo check passed on initial shell after switching C compiler from Zig to LLVM MinGW. No native execution.
M7 • 20 Rust tests cumulative. 6 browser cases including 17 routes at 1366×768 and 1024×720, Ctrl+N and Ctrl+K passed. Persian dictionary expanded after sweep. No Windows DPI equivalent claimed.
M8 • Windows GNU check succeeded with Tauri tray, autostart, file picker and reminder shell. pnpm build passed with a bundle size warning. Native gates remain blocked on Windows execution.
M9 • 26 Rust tests passed including annual_to_backup, fresh restore, rollback, duplicate envelope, hostile inputs and purge dependency guard. KaTeX updated. pnpm audit reported no known vulnerabilities. 3 Vitest cases passed.
