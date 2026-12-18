<#
.SYNOPSIS
  Start, pause, stop or inspect the postflop library build on Windows
  without anyone else's help (no Claude session needed).

.DESCRIPTION
  Start (default): stops any running taful-library-build, deletes <Out>\PAUSE
  and starts a hidden runner that builds one flop per process (a long-lived
  build slows down solve after solve) and
    - kills the build if it uses more than -KillGb of memory, and
    - creates <Out>\PAUSE at -PauseAt: the flop in progress finishes, then
      the runner stops (nothing is lost).
  It runs detached, so closing this window or the Claude app does not stop
  it. Finished flops are never redone: the build skips existing files.

  -Status  shows whether it is running or paused and how many flops are done.
  -Pause   creates PAUSE now (finishes the current flop, then stops).
  -Stop    kills the build and the runner now (loses only the current flop).

.EXAMPLE
  # From C:\Users\ferna\source\repos\taful
  powershell -ExecutionPolicy Bypass -File tools\library-build\night-run.ps1 -PauseAt 06:45
  powershell -ExecutionPolicy Bypass -File tools\library-build\night-run.ps1 -Out ..\taful-library-out-v6 -Flops 100 -PauseAt 06:45
  powershell -ExecutionPolicy Bypass -File tools\library-build\night-run.ps1 -Status
  powershell -ExecutionPolicy Bypass -File tools\library-build\night-run.ps1 -Pause
  powershell -ExecutionPolicy Bypass -File tools\library-build\night-run.ps1 -Stop
#>
param(
    # Output folder of the build (the one with build-log.jsonl).
    [string]$Out = "",
    # When to pause: "06:45" (next 06:45 from now) or "2026-12-03 06:45".
    [string]$PauseAt = "06:45",
    # Kill the build above this much private memory, in GB.
    [double]$KillGb = 58,
    [int]$Threads = 32,
    # Skip flops estimated above this (0 = no limit).
    [double]$MaxMemGb = 0,
    # Flops per spot to build (0 = the manifest's flop_count, 49). Growing
    # past it keeps the files already built: e.g. -Flops 100.
    [int]$Flops = 0,
    [string]$Manifest = "",
    [switch]$Status,
    [switch]$Pause,
    [switch]$Stop,
    # Internal: the runner loop, started hidden by -Start.
    [switch]$Watch
)

$ErrorActionPreference = "Stop"
$repo = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
if ($Out -eq "") { $Out = Join-Path (Split-Path $repo -Parent) "taful-library-out-v6" }
if ($Manifest -eq "") { $Manifest = Join-Path $repo "tools\library-build\manifests\postflop-6max-100bb.toml" }
$exe = Join-Path $repo "target\release\taful-library-build.exe"
$pauseFile = Join-Path $Out "PAUSE"
$watchLog = Join-Path $Out "watchdog.log"
$procName = "taful-library-build"

function Log([string]$msg) {
    $line = "{0:yyyy-MM-dd HH:mm:ss} {1}" -f (Get-Date), $msg
    Add-Content -Path $watchLog -Value $line
}

function Get-Watchdogs {
    Get-CimInstance Win32_Process -Filter "Name = 'powershell.exe' OR Name = 'pwsh.exe'" |
        Where-Object {
            $_.ProcessId -ne $PID -and (
                ($_.CommandLine -like "*night-run.ps1*" -and $_.CommandLine -like "*-Watch*") -or
                # Older hand-made launchers in the output folder.
                $_.CommandLine -like "*night-watchdog.ps1*" -or $_.CommandLine -like "*night-launcher.ps1*")
        }
}

function Parse-PauseAt([string]$s) {
    $t = [datetime]::Parse($s)
    if ($s -notmatch "\d{4}-\d{2}-\d{2}") {
        # Time only: the next occurrence from now.
        $t = (Get-Date).Date.Add($t.TimeOfDay)
        if ($t -le (Get-Date)) { $t = $t.AddDays(1) }
    }
    return $t
}

function Count-Flops {
    @(Get-ChildItem -Path (Join-Path $Out "v1") -Recurse -Filter *.tafl -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -notlike "preflop*" }).Count
}

if ($Watch) {
    # The runner: one build process per flop (--limit 1). A long-lived build
    # gets slower solve after solve (heavy SRP flops went from ~2.8 to ~14
    # s/iteration over a night, 2026-12); a fresh process per flop keeps the
    # first-solve speed. Each run also obeys the memory kill and the pause.
    $at = [datetime]::Parse($PauseAt)
    $runs = Join-Path $Out "runs"
    New-Item -ItemType Directory -Path $runs -Force | Out-Null
    Log "runner: one process per flop, kill above $KillGb GB, PAUSE at $($at.ToString('yyyy-MM-dd HH:mm'))"
    $peak = 0.0
    $n = 0
    while ($true) {
        if (-not (Test-Path $pauseFile) -and (Get-Date) -ge $at) {
            New-Item -ItemType File -Path $pauseFile -Force | Out-Null
            Log "PAUSE created"
        }
        if (Test-Path $pauseFile) { Log "runner: paused, exiting (peak $([math]::Round($peak, 2)) GB)"; break }
        $before = Count-Flops
        $n++
        $stamp = Get-Date -Format "yyyyMMdd-HHmmss"
        $buildArgs = @("postflop", "`"$Manifest`"", "`"$Out`"", "--threads", "$Threads", "--limit", "1")
        if ($MaxMemGb -gt 0) { $buildArgs += @("--max-mem-gb", "$MaxMemGb") }
        if ($Flops -gt 0) { $buildArgs += @("--flops", "$Flops") }
        $b = Start-Process -FilePath $exe -ArgumentList $buildArgs -WorkingDirectory $repo -WindowStyle Hidden -PassThru `
            -RedirectStandardOutput (Join-Path $runs "$stamp.out.log") `
            -RedirectStandardError (Join-Path $runs "$stamp.err.log")
        Log "run $n started (pid $($b.Id)), $before flops done"
        $killed = $false
        while (-not $b.HasExited) {
            Start-Sleep -Seconds 30
            try { $b.Refresh(); $gb = $b.PrivateMemorySize64 / 1GB } catch { break }
            if ($b.HasExited) { break }
            if ($gb -gt $peak) { $peak = $gb }
            if ($gb -gt $KillGb) {
                Log ("MEMORY {0:N2} GB > {1} GB, killing" -f $gb, $KillGb)
                Stop-Process -Id $b.Id -Force
                $killed = $true
                break
            }
            if (-not (Test-Path $pauseFile) -and (Get-Date) -ge $at) {
                New-Item -ItemType File -Path $pauseFile -Force | Out-Null
                Log "PAUSE created (the current flop finishes, then the runner stops)"
            }
        }
        if ($killed) { break }
        $after = Count-Flops
        if ($after -le $before) {
            Log "runner: run $n added no flop (all done, or an error: see runs\$stamp.err.log), exiting (peak $([math]::Round($peak, 2)) GB)"
            break
        }
    }
    exit 0
}

if (-not (Test-Path $Out)) { throw "Output folder not found: $Out" }

if ($Status) {
    $p = Get-Process -Name $procName -ErrorAction SilentlyContinue | Select-Object -First 1
    if ($p) {
        "Build: running (pid $($p.Id), {0:N1} GB)" -f ($p.PrivateMemorySize64 / 1GB)
    } else { "Build: not running" }
    if (Test-Path $pauseFile) { "PAUSE: present (paused, or will pause after the current flop)" } else { "PAUSE: absent" }
    $w = @(Get-Watchdogs)
    "Runner: " + $(if ($w.Count -gt 0) { "running" } else { "not running" })
    $files = @(Get-ChildItem -Path (Join-Path $Out "v1") -Recurse -Filter *.tafl -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -notlike "preflop*" })
    ""
    $per = if ($Flops -gt 0) { $Flops } else { 49 }
    "Flops done: $($files.Count) of $($per * 5) (pass -Flops when growing past 49 per spot)"
    $files | Group-Object { $_.Directory.Name } | Sort-Object Name |
        ForEach-Object { "  {0,-12} {1}" -f $_.Name, $_.Count }
    $log = Join-Path $Out "build-log.jsonl"
    if (Test-Path $log) {
        $last = Get-Content $log -Tail 1 | ConvertFrom-Json
        ""
        "Last solve: " + (($last.PSObject.Properties | Where-Object { $_.Name -in @("spot", "flop", "exploitability_pct", "solve_secs") } |
            ForEach-Object { "$($_.Name)=$($_.Value)" }) -join "  ")
    }
    if (Test-Path $watchLog) { ""; "Runner log:"; Get-Content $watchLog -Tail 5 }
    exit 0
}

if ($Pause) {
    New-Item -ItemType File -Path $pauseFile -Force | Out-Null
    "PAUSE created: the current flop finishes, then the runner stops."
    exit 0
}

if ($Stop) {
    Get-Watchdogs | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }
    Get-Process -Name $procName -ErrorAction SilentlyContinue | Stop-Process -Force
    "Stopped (only the flop in progress is lost)."
    exit 0
}

# Start.
if (-not (Test-Path $exe)) {
    throw "Build binary missing: $exe`nRun once: cargo build --release -p taful-library-build"
}
$at = Parse-PauseAt $PauseAt
Get-Watchdogs | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }
$old = Get-Process -Name $procName -ErrorAction SilentlyContinue
if ($old) { "Stopping the previous build (pid $($old.Id -join ', '))"; $old | Stop-Process -Force; Start-Sleep -Seconds 2 }
Remove-Item -Path $pauseFile -Force -ErrorAction SilentlyContinue

$self = $PSCommandPath
$wargs = @("-NoProfile", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File", "`"$self`"", "-Watch",
    "-Out", "`"$Out`"", "-PauseAt", "`"$($at.ToString('yyyy-MM-dd HH:mm'))`"", "-KillGb", "$KillGb",
    "-Threads", "$Threads", "-MaxMemGb", "$MaxMemGb", "-Flops", "$Flops", "-Manifest", "`"$Manifest`"")
$wd = Start-Process -FilePath "powershell.exe" -ArgumentList $wargs -WindowStyle Hidden -PassThru

"Runner started (pid $($wd.Id)): one build process per flop."
"Pauses at $($at.ToString('yyyy-MM-dd HH:mm')); kills above $KillGb GB."
"Logs: $Out\runs\ and $watchLog"
"Check later with: -Status"
