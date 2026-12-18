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
function Test-AxiomInstalledResources {
    foreach ($source in @('docs/USER_GUIDE_FA.md', 'docs/RELEASE_NOTES.md', 'LICENSES.txt', 'THIRD_PARTY_NOTICES.md')) {
        $name = Split-Path -Leaf $source
        $dest = Join-Path $root $name
        if (!(Test-Path -LiteralPath $dest -PathType Leaf)) { throw "Missing installed resource $name" }
        $digest = (Get-FileHash -Algorithm SHA256 -LiteralPath $dest).Hash
        if ($digest -ne (Get-FileHash -Algorithm SHA256 -LiteralPath $source).Hash) {
            throw "Installed resource differs from checkout $name"
        }
        Write-AxiomEvidence "Installed resource $name SHA256 $digest"
    }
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
    Write-AxiomEvidence "Window and database present after $($sw.ElapsedMilliseconds) ms."
    do {
        $app.Refresh()
        if ($app.MainWindowTitle -eq 'AXIOM | Dashboard') { break }
        Start-Sleep -Milliseconds 25
    } while ($sw.Elapsed.TotalSeconds -lt 45)
    if ($app.MainWindowTitle -eq 'AXIOM | Dashboard') {
        Write-AxiomEvidence "Dashboard painted after $($sw.ElapsedMilliseconds) ms"
    } else {
        Write-AxiomEvidence 'Dashboard paint marker unavailable'
    }
    $script:launchClock = $sw
    $script:instance = $app
    if (!$script:probeSent) {
        $script:probeSent = $true
        Test-AxiomInteraction '3' 'Analytics'
        Test-AxiomInteraction '2' 'Knowledge'
        Test-AxiomInteraction '1' 'Dashboard'
    }
    $before = $app.TotalProcessorTime
    Start-Sleep -Seconds 5
    $app.Refresh()
    $cpu = ($app.TotalProcessorTime - $before).TotalMilliseconds / 50
    Write-AxiomEvidence "Main process working set $($app.WorkingSet64) bytes, first five seconds CPU $cpu percent of one core, WebView children excluded."
}
function Get-AxiomSample([int]$Parent) {
    $all = @(Get-CimInstance Win32_Process -Property Name,ProcessId,ParentProcessId,WorkingSetSize,UserModeTime,KernelModeTime)
    $seen = @{}
    $seen[$Parent] = $true
    do {
        $size = $seen.Count
        foreach ($entry in $all) {
            if ($seen.ContainsKey([int]$entry.ParentProcessId)) { $seen[[int]$entry.ProcessId] = $true }
        }
    } until ($seen.Count -eq $size)
    $mainBytes = 0.0
    $webBytes = 0.0
    $ticks = 0.0
    $bytes = 0.0
    foreach ($entry in $all) {
        if ($seen.ContainsKey([int]$entry.ProcessId)) {
            if ($entry.ProcessId -eq $Parent) { $mainBytes = [double]$entry.WorkingSetSize }
            if ($entry.Name -eq 'msedgewebview2.exe') { $webBytes += [double]$entry.WorkingSetSize }
            $bytes += [double]$entry.WorkingSetSize
            $ticks += [double]$entry.UserModeTime + [double]$entry.KernelModeTime
        }
    }
    return [pscustomobject]@{Main=$mainBytes; WebView=$webBytes; Bytes=$bytes; Ticks=$ticks; Members=($seen.Keys | Sort-Object) -join ','}
}
function Measure-AxiomTree([string]$Phase) {
    $tree = Get-AxiomSample $instance.Id
    $ids = @($tree.Members.Split(',') | ForEach-Object { [int]$_ })
    Write-AxiomEvidence "Memory $Phase main $($tree.Main) WebView2 $($tree.WebView) tree $($tree.Bytes) bytes"
    try {
        $perf = @(Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Property IDProcess,WorkingSet,WorkingSetPrivate | Where-Object { $ids -contains [int]$_.IDProcess })
        if ($perf.Count -eq $ids.Count) {
            $privateBytes = ($perf | Measure-Object WorkingSetPrivate -Sum).Sum
            $sharedBytes = ($perf | Measure-Object WorkingSet -Sum).Sum - $privateBytes
            Write-AxiomEvidence "Resident $Phase private $privateBytes shareable $sharedBytes bytes"
        } else { Write-AxiomEvidence "Resident $Phase membership changed" }
    } catch { Write-AxiomEvidence "Resident $Phase counter unavailable" }
    try {
        $connections = @(Get-NetTCPConnection -ErrorAction Stop | Where-Object { ($ids -contains $_.OwningProcess) -and ($_.State -in 'Established','SynSent') -and (![Net.IPAddress]::IsLoopback([Net.IPAddress]$_.RemoteAddress)) })
        Write-AxiomEvidence "Network $Phase non-loopback TCP snapshot $($connections.Count)"
        foreach ($connection in $connections) {
            $owner = Get-Process -Id $connection.OwningProcess -ErrorAction SilentlyContinue
            $role = if (!$owner) { 'exited' } elseif ($owner.Id -eq $instance.Id) { 'main' } elseif ($owner.ProcessName -eq 'msedgewebview2') { 'WebView2' } else { 'other' }
            Write-AxiomEvidence "Network $Phase owner $role port $($connection.RemotePort) state $($connection.State)"
        }
    } catch { Write-AxiomEvidence "Network $Phase TCP snapshot unavailable" }
}
function Invoke-AxiomRoute([string]$Target) {
    # Scope the accessibility lookup to the installed test application's main window.
    try {
        Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
        $labels = @{Analytics='تحلیل عملکرد'; Knowledge='اطلس دانش'; Dashboard='مرکز فرمان'}
        $window = [System.Windows.Automation.AutomationElement]::FromHandle($instance.MainWindowHandle)
        $byName = [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty,$labels[$Target])
        $byRole = [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::ControlTypeProperty,[System.Windows.Automation.ControlType]::Hyperlink)
        $link = $window.FindFirst([System.Windows.Automation.TreeScope]::Descendants,[System.Windows.Automation.AndCondition]::new($byName,$byRole))
        if (!$link) { return $false }
        $pattern = $link.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern)
        $instance.Refresh()
        if ($instance.MainWindowTitle -eq "AXIOM | $Target") { return $false }
        $timer = [Diagnostics.Stopwatch]::StartNew()
        $pattern.Invoke()
        do {
            Start-Sleep -Milliseconds 20
            $instance.Refresh()
            if ($instance.MainWindowTitle -eq "AXIOM | $Target") {
                Write-AxiomEvidence "Interaction $Target UIA invoke to paint $($timer.ElapsedMilliseconds) ms launch to response $($launchClock.ElapsedMilliseconds) ms" | Out-Host
                Start-Sleep -Seconds 1
                Measure-AxiomTree $Target | Out-Host
                return $true
            }
        } while ($timer.Elapsed.TotalSeconds -lt 5)
    } catch { Write-AxiomEvidence "Interaction $Target accessibility invocation unavailable" | Out-Host }
    return $false
}
function Test-AxiomInteraction([string]$Key,[string]$Target) {
    if (Invoke-AxiomRoute $Target) { return }
    try {
        $shell = New-Object -ComObject WScript.Shell
        if (!$shell.AppActivate($instance.Id)) { Write-AxiomEvidence "Interaction $Target foreground unavailable"; return }
        Start-Sleep -Milliseconds 75
        $instance.Refresh()
        if ($instance.MainWindowTitle -eq "AXIOM | $Target") { Write-AxiomEvidence "Interaction $Target already active, no measurement"; return }
        $timer = [Diagnostics.Stopwatch]::StartNew()
        $shell.SendKeys("^+($Key)")
        do {
            Start-Sleep -Milliseconds 20
            $instance.Refresh()
            if ($instance.MainWindowTitle -eq "AXIOM | $Target") {
                Write-AxiomEvidence "Interaction $Target input to paint $($timer.ElapsedMilliseconds) ms launch to response $($launchClock.ElapsedMilliseconds) ms"
                Start-Sleep -Seconds 1
                Measure-AxiomTree $Target
                return
            }
        } while ($timer.Elapsed.TotalSeconds -lt 5)
        Write-AxiomEvidence "Interaction $Target response unconfirmed"
        if ($Target -ne 'Dashboard') {
            # A repeat via the alternate native SendKeys implementation still
            # requires a real foreground and a transition to a new route.
            Add-Type -AssemblyName System.Windows.Forms
            $timer.Restart()
            [System.Windows.Forms.SendKeys]::SendWait("^+$Key")
            do {
                Start-Sleep -Milliseconds 25
                $instance.Refresh()
                if ($instance.MainWindowTitle -eq "AXIOM | $Target") {
                    Write-AxiomEvidence "Interaction $Target retry to paint $($timer.ElapsedMilliseconds) ms launch to response $($launchClock.ElapsedMilliseconds) ms"
                    Measure-AxiomTree $Target
                    return
                }
            } while ($timer.Elapsed.TotalSeconds -lt 3)
        }
    } catch { Write-AxiomEvidence "Interaction $Target automation unavailable" }
}
Write-AxiomEvidence "Revision $env:GITHUB_SHA"
Write-AxiomEvidence "Qualification QA4 client bundle, hosted Server scope"
Write-AxiomEvidence "Windows $((Get-CimInstance Win32_OperatingSystem).Caption), processor $((Get-CimInstance Win32_Processor | Select-Object -First 1).Name), cores $env:NUMBER_OF_PROCESSORS"
Write-AxiomEvidence "Installer bytes $($installer[0].Length) SHA256 $((Get-FileHash $installer[0].FullName).Hash)"
Invoke-AxiomPackage $installer[0].FullName
Test-AxiomInstalledResources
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
Measure-AxiomTree 'Idle'
if (!$instance.CloseMainWindow() -or !$instance.WaitForExit(15000)) { throw 'Window close failed' }
python scripts/check-profile.py $db
if ($LASTEXITCODE -ne 0) { throw 'Initial database validation failed' }
Write-AxiomEvidence 'Database after first launch passed schema, index, integrity and empty workspace checks'
$digest = (Get-FileHash $db).Hash
Invoke-AxiomPackage $installer[0].FullName
Test-AxiomInstalledResources
if ((Get-FileHash $db).Hash -ne $digest) { throw 'Reinstall changed DB' }
Open-AxiomTestWindow
Measure-AxiomTree 'DashboardOnly'
$dashboardBefore = Get-AxiomSample $instance.Id
$steady = [Diagnostics.Stopwatch]::StartNew()
Start-Sleep -Seconds 60
$dashboardAfter = Get-AxiomSample $instance.Id
$steady.Stop()
if ($dashboardBefore.Members -eq $dashboardAfter.Members -and $dashboardAfter.Ticks -ge $dashboardBefore.Ticks) {
    $ordinary = ($dashboardAfter.Ticks - $dashboardBefore.Ticks) / 100000 / $steady.Elapsed.TotalSeconds
    Write-AxiomEvidence "Dashboard CPU percent of one logical processor $ordinary over $($steady.Elapsed.TotalSeconds) s"
} else { Write-AxiomEvidence "Dashboard CPU membership changed" }
Measure-AxiomTree 'DashboardSteady'
if (!$instance.CloseMainWindow() -or !$instance.WaitForExit(15000)) { throw 'Quit failed' }
$digest = (Get-FileHash $db).Hash
Invoke-AxiomPackage (Join-Path $root 'uninstall.exe')
if ((Test-Path $exe) -or (Get-FileHash $db).Hash -ne $digest) { throw 'Uninstall preservation failed' }
Write-AxiomEvidence 'Reinstall, second open, uninstall and database preservation passed'
python scripts/check-profile.py $db
if ($LASTEXITCODE -ne 0) { throw 'Preserved database validation failed' }
Write-AxiomEvidence 'Database schema 6, integrity, references, attempt index and empty plan, task, study and evidence tables passed'

