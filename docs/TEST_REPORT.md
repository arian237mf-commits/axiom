# Verification log
Run from repository root. The milestone suites in src-tauri/tests run with cargo test --manifest-path src-tauri/Cargo.toml. UI checks use pnpm typecheck, pnpm test and pnpm test:e2e. Native checks require the separate Windows matrix. Failures and gaps stay open until rerun.
M1 • 3 integration tests, one RTL/LTR browser flow and one component test passed. Initial jsdom showModal gap corrected with native open fallback. Windows startup pending.
M2 • 5 Rust tests cumulative and 2 browser workflows passed. Snapshot projection timestamp typing fixed after a republish failure. Import and history field coverage still need full QA.
