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
function Get-AxiomSample([int]$Parent) {
    $all = @(Get-CimInstance Win32_Process -Property ProcessId,ParentProcessId,WorkingSetSize,UserModeTime,KernelModeTime)
    $seen = @{}
    $seen[$Parent] = $true
    do {
        $size = $seen.Count
        foreach ($entry in $all) {
            if ($seen.ContainsKey([int]$entry.ParentProcessId)) { $seen[[int]$entry.ProcessId] = $true }
        }
    } until ($seen.Count -eq $size)
    $ticks = 0.0
    $bytes = 0.0
    foreach ($entry in $all) {
        if ($seen.ContainsKey([int]$entry.ProcessId)) {
            $bytes += [double]$entry.WorkingSetSize
            $ticks += [double]$entry.UserModeTime + [double]$entry.KernelModeTime
        }
    }
    return [pscustomobject]@{Bytes=$bytes; Ticks=$ticks; Members=($seen.Keys | Sort-Object) -join ','}
}
Write-AxiomEvidence "Revision $env:GITHUB_SHA"
Write-AxiomEvidence "Windows $((Get-CimInstance Win32_OperatingSystem).Caption), processor $((Get-CimInstance Win32_Processor | Select-Object -First 1).Name), cores $env:NUMBER_OF_PROCESSORS"
Write-AxiomEvidence "Installer bytes $($installer[0].Length) SHA256 $((Get-FileHash $installer[0].FullName).Hash)"
Invoke-AxiomPackage $installer[0].FullName
if (!(Test-Path $exe)) { throw 'Missing executable' }
Write-AxiomEvidence "Executable bytes $((Get-Item $exe).Length) SHA256 $((Get-FileHash $exe).Hash)"
Write-AxiomEvidence "Installed file bytes $((Get-ChildItem $root -File -Recurse | Measure-Object Length -Sum).Sum)"
Open-AxiomTestWindow
$second = Start-Process -FilePath $exe -PassThru
if (!$second.WaitForExit(15000) -or $instance.HasExited) { throw 'Single instance check failed' }
Write-AxiomEvidence "Second launch closed while first remained running"
$sample = Get-AxiomSample $instance.Id
Write-AxiomEvidence "Relaunch process tree bytes $($sample.Bytes)"
Start-Sleep -Seconds 10
$initial = Get-AxiomSample $instance.Id
$clock = [Diagnostics.Stopwatch]::StartNew()
Start-Sleep -Seconds 60
$final = Get-AxiomSample $instance.Id
$clock.Stop()
Write-AxiomEvidence "Idle tree bytes $($initial.Bytes) then $($final.Bytes), members $($final.Members)"
if ($initial.Members -eq $final.Members -and $final.Ticks -ge $initial.Ticks) {
    $percent = ($final.Ticks - $initial.Ticks) / 100000 / $clock.Elapsed.TotalSeconds
    Write-AxiomEvidence "Idle CPU percent of one logical processor $percent over $($clock.Elapsed.TotalSeconds) s"
} else {
    Write-AxiomEvidence "Process membership changed. CPU data inconclusive."
}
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

