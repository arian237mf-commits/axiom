# Disposable GitHub-hosted standard Windows runner only. Never target a personal profile.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true' -or $env:RUNNER_ENVIRONMENT -ne 'github-hosted' -or $env:RUNNER_OS -ne 'Windows') {
    throw 'Run this script on a fresh GitHub-hosted Windows runner.'
}
Set-Location (Join-Path $PSScriptRoot '..')
$installer = @(Get-ChildItem 'src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/*.exe')
if ($installer.Count -ne 1) { throw 'Expected one NSIS package' }
$root = Join-Path $env:LOCALAPPDATA 'AXIOM'
$exe = Join-Path $root 'axiom.exe'
$profile = Join-Path $env:LOCALAPPDATA 'app.axiom.navigator'
$db = Join-Path $profile 'production\database\main.sqlite'
if ((Test-Path $root) -or (Test-Path $profile)) { throw 'Nonempty runner' }
New-Item -ItemType Directory -Path artifacts -Force | Out-Null
function Write-AxiomEvidence([string]$Entry) {
    $Entry | Tee-Object -FilePath artifacts/windows.txt -Append
}
function Invoke-AxiomPackage([string]$Path) {
    $p = Start-Process -FilePath $Path -ArgumentList '/S' -PassThru -Wait
    if ($p.ExitCode -ne 0) { throw "NSIS exited $($p.ExitCode)" }
}
function Open-AxiomTestWindow {
    $sw = [Diagnostics.Stopwatch]::StartNew()
    $app = Start-Process -FilePath $exe -PassThru
    do {
        Start-Sleep -Milliseconds 100
        $app.Refresh()
        if ($app.HasExited) { throw "Application exited $($app.ExitCode)" }
    } until (($app.MainWindowHandle -ne 0 -and (Test-Path $db)) -or $sw.Elapsed.TotalSeconds -gt 40)
    if ($app.MainWindowHandle -eq 0 -or !(Test-Path $db)) { throw 'Window or database missing' }
    Write-AxiomEvidence "Window and database present after $($sw.ElapsedMilliseconds) ms. Interactive readiness unmeasured."
    $script:instance = $app
    $before = $app.TotalProcessorTime
    Start-Sleep -Seconds 5
    $app.Refresh()
    $cpu = ($app.TotalProcessorTime - $before).TotalMilliseconds / 50
    Write-AxiomEvidence "Main process working set $($app.WorkingSet64) bytes, first five seconds CPU $cpu percent of one core, WebView children excluded."
}
Write-AxiomEvidence "Revision $env:GITHUB_SHA"
Write-AxiomEvidence "Installer bytes $($installer[0].Length) SHA256 $((Get-FileHash $installer[0].FullName).Hash)"
Invoke-AxiomPackage $installer[0].FullName
if (!(Test-Path $exe)) { throw 'Missing executable' }
Write-AxiomEvidence "Installed file bytes $((Get-ChildItem $root -File -Recurse | Measure-Object Length -Sum).Sum)"
Open-AxiomTestWindow
$second = Start-Process -FilePath $exe -PassThru
if (!$second.WaitForExit(15000) -or $instance.HasExited) { throw 'Single instance check failed' }
Write-AxiomEvidence "Second launch closed while first remained running"
if (!$instance.CloseMainWindow() -or !$instance.WaitForExit(15000)) { throw 'Window close failed' }
$digest = (Get-FileHash $db).Hash
Invoke-AxiomPackage $installer[0].FullName
if ((Get-FileHash $db).Hash -ne $digest) { throw 'Reinstall changed DB' }
Open-AxiomTestWindow
if (!$instance.CloseMainWindow() -or !$instance.WaitForExit(15000)) { throw 'Quit failed' }
$digest = (Get-FileHash $db).Hash
Invoke-AxiomPackage (Join-Path $root 'uninstall.exe')
if ((Test-Path $exe) -or (Get-FileHash $db).Hash -ne $digest) { throw 'Uninstall preservation failed' }
Write-AxiomEvidence 'Reinstall, second open, uninstall and database preservation passed'

