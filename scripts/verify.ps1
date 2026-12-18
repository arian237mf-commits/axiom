# From a Windows x64 Developer PowerShell with MSVC + Windows SDK installed.
param([switch]$BuildInstaller,[switch]$PackageOnly)
$ErrorActionPreference = 'Stop'
Set-Location (Join-Path $PSScriptRoot '..')
function Invoke-AxiomCheck {
    param([scriptblock] $Check)
    Write-Host $Check.ToString()
    & $Check
    if ($LASTEXITCODE -ne 0) { throw "Failed with exit code $LASTEXITCODE" }
}
Invoke-AxiomCheck { pnpm install --frozen-lockfile }
if ($PackageOnly) {
    Invoke-AxiomCheck { pnpm exec vite build }
    Invoke-AxiomCheck { cargo clippy --locked --release --target x86_64-pc-windows-msvc --features custom-protocol --manifest-path src-tauri/Cargo.toml --bin axiom -- -D warnings }
} else {
Invoke-AxiomCheck { pnpm lint }
Invoke-AxiomCheck { pnpm test }
Invoke-AxiomCheck { pnpm build }
Invoke-AxiomCheck { cargo fmt --manifest-path src-tauri/Cargo.toml -- --check }
Invoke-AxiomCheck { cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings }
Invoke-AxiomCheck { cargo test --manifest-path src-tauri/Cargo.toml --locked }
Invoke-AxiomCheck { cargo build --manifest-path src-tauri/Cargo.toml --locked --features harness --bin harness }
if (!$env:CHROMIUM) { Invoke-AxiomCheck { pnpm exec playwright install chromium } }
# Qualify the distribution just built. Never reuse a server with stale assets.
$oldBundle = $env:AXIOM_E2E_BUNDLE
try {
    $env:AXIOM_E2E_BUNDLE = '1'
    Invoke-AxiomCheck { pnpm test:e2e }
} finally {
    $env:AXIOM_E2E_BUNDLE = $oldBundle
}
}
if ($BuildInstaller) {
    $override = Join-Path $PWD 'scripts/verified-assets.json'
    Invoke-AxiomCheck { pnpm tauri build --config $override --target x86_64-pc-windows-msvc --bundles nsis }
    $packages = Get-ChildItem 'src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/*.exe'
    if (!$packages) { throw 'NSIS installer missing' }
    $packages | Get-FileHash -Algorithm SHA256
    $packages | Get-AuthenticodeSignature
}
