<#
.SYNOPSIS
  Start, pause, stop or inspect the postflop library build on Windows
  without anyone else's help (no Claude session needed).

.DESCRIPTION
  Start (default): stops any running taful-library-build, deletes <Out>\PAUSE,
  starts the build in the background and a hidden watchdog that
    - kills the build if it uses more than -KillGb of memory, and
    - creates <Out>\PAUSE at -PauseAt (the build finishes the flop it is on,
      then the watchdog ends it; nothing is lost).
  Both run detached, so closing this window or the Claude app does not stop
  them. Finished flops are never redone: the build skips existing files.

  -Status  shows whether it is running or paused and how many flops are done.
  -Pause   creates PAUSE now (finishes the current flop, then the watchdog
           ends the build).
  -Stop    kills the build and the watchdog now (loses only the current flop).

.EXAMPLE
  # From C:\Users\ferna\source\repos\taful
  powershell -ExecutionPolicy Bypass -File tools\library-build\night-run.ps1 -PauseAt 06:45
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
    [string]$Manifest = "",
    [switch]$Status,
    [switch]$Pause,
    [switch]$Stop,
    # Internal: the watchdog loop, started hidden by -Start.
    [switch]$Watch
)

$ErrorActionPreference = "Stop"
$repo = (Resolve-Path (Join-Path $PSScriptRoot "..\..")).Path
if ($Out -eq "") { $Out = Join-Path (Split-Path $repo -Parent) "taful-library-out-v5" }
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

if ($Watch) {
    $at = [datetime]::Parse($PauseAt)
    $paused = $false
    Log "watchdog: kill above $KillGb GB, PAUSE at $($at.ToString('yyyy-MM-dd HH:mm'))"
    $peak = 0.0
    while ($true) {
        $p = Get-Process -Name $procName -ErrorAction SilentlyContinue | Select-Object -First 1
        if (-not $p) { Log "watchdog: build not running, exiting (peak $([math]::Round($peak, 2)) GB)"; break }
        $gb = $p.PrivateMemorySize64 / 1GB
        if ($gb -gt $peak) { $peak = $gb }
        if ($gb -gt $KillGb) {
            Log ("MEMORY {0:N2} GB > {1} GB, killing" -f $gb, $KillGb)
            Stop-Process -Id $p.Id -Force
            break
        }
        if (-not $paused -and (Get-Date) -ge $at) {
            New-Item -ItemType File -Path $pauseFile -Force | Out-Null
            Log "PAUSE created (the build finishes the current flop, then stops)"
            $paused = $true
        }
        # A manual -Pause counts too.
        if (-not $paused -and (Test-Path $pauseFile)) { Log "PAUSE found (manual pause)"; $paused = $true }
        # Once paused and idle (finished its flop), end the build: it would
        # otherwise sit waiting for PAUSE to go away, possibly for days.
        # Nothing is lost; the next start resumes from the files on disk.
        if ($paused -and $gb -lt 2) {
            Stop-Process -Id $p.Id -Force
            Log "watchdog: build paused and idle, stopped it (peak $([math]::Round($peak, 2)) GB)"
            break
        }
        Start-Sleep -Seconds 30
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
    "Watchdog: " + $(if ($w.Count -gt 0) { "running" } else { "not running" })
    $files = @(Get-ChildItem -Path (Join-Path $Out "v1") -Recurse -Filter *.tafl -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -notlike "preflop*" })
    ""
    "Flops done: $($files.Count) of 245"
    $files | Group-Object { $_.Directory.Name } | Sort-Object Name |
        ForEach-Object { "  {0,-12} {1}" -f $_.Name, $_.Count }
    $log = Join-Path $Out "build-log.jsonl"
    if (Test-Path $log) {
        $last = Get-Content $log -Tail 1 | ConvertFrom-Json
        ""
        "Last solve: " + (($last.PSObject.Properties | Where-Object { $_.Name -in @("spot", "flop", "exploitability_pct", "solve_secs") } |
            ForEach-Object { "$($_.Name)=$($_.Value)" }) -join "  ")
    }
    if (Test-Path $watchLog) { ""; "Watchdog log:"; Get-Content $watchLog -Tail 5 }
    exit 0
}

if ($Pause) {
    New-Item -ItemType File -Path $pauseFile -Force | Out-Null
    "PAUSE created: the build finishes the current flop, then the watchdog ends it."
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

$stamp = Get-Date -Format "yyyyMMdd-HHmm"
$buildArgs = @("postflop", "`"$Manifest`"", "`"$Out`"", "--threads", "$Threads")
if ($MaxMemGb -gt 0) { $buildArgs += @("--max-mem-gb", "$MaxMemGb") }
$build = Start-Process -FilePath $exe -ArgumentList $buildArgs -WorkingDirectory $repo -WindowStyle Hidden -PassThru `
    -RedirectStandardOutput (Join-Path $Out "run-$stamp.out.log") `
    -RedirectStandardError (Join-Path $Out "run-$stamp.err.log")
Log "started build pid $($build.Id): $($buildArgs -join ' ')"

$self = $PSCommandPath
$wargs = @("-NoProfile", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File", "`"$self`"", "-Watch",
    "-Out", "`"$Out`"", "-PauseAt", "`"$($at.ToString('yyyy-MM-dd HH:mm'))`"", "-KillGb", "$KillGb")
$wd = Start-Process -FilePath "powershell.exe" -ArgumentList $wargs -WindowStyle Hidden -PassThru

"Build started (pid $($build.Id)), watchdog pid $($wd.Id)."
"Pauses at $($at.ToString('yyyy-MM-dd HH:mm')); kills above $KillGb GB."
"Logs: $Out\run-$stamp.err.log and $watchLog"
"Check later with: -Status"
