# Runs taful.exe on a real Windows desktop and checks what Linux cannot
# show: the window comes back where it was left (also maximized, also after
# its screen is gone), a second start wakes the first one, and data that does
# not open shows a window instead of closing. CI only: it moves windows.
#
#   pwsh apps/desktop/window-check.ps1 -Exe target/release/taful.exe

param([Parameter(Mandatory)][string]$Exe)

$ErrorActionPreference = 'Stop'
if (-not $env:GITHUB_ACTIONS) { throw 'window-check.ps1 is for CI.' }
$Exe = (Resolve-Path $Exe).Path

Add-Type -AssemblyName System.Drawing, System.Windows.Forms
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Win {
  [StructLayout(LayoutKind.Sequential)] public struct Rect { public int L, T, R, B; }
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out Rect r);
  [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int t, bool paint);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
  [DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr h);
  [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
}
'@

$env:TAFUL_TOUR = '0'
$env:TAFUL_LEVEL_QUESTION = '0'
$env:TAFUL_UPDATE_URL = 'http://127.0.0.1:9/none'
$env:TAFUL_DATA_DIR = Join-Path $env:RUNNER_TEMP 'taful-window-check'

function Start-App {
  $p = Start-Process -FilePath $Exe -PassThru
  $deadline = (Get-Date).AddSeconds(40)
  do {
    Start-Sleep -Milliseconds 300
    $p.Refresh()
    if ($p.HasExited) { throw "taful.exe exited early (code $($p.ExitCode))" }
  } while ($p.MainWindowHandle -eq 0 -and (Get-Date) -lt $deadline)
  if ($p.MainWindowHandle -eq 0) { throw 'no window' }
  Start-Sleep -Seconds 3
  $p
}

function Close-App($p) {
  $p.Refresh()
  $p.CloseMainWindow() | Out-Null
  if (-not $p.WaitForExit(20000)) { $p.Kill(); throw 'the app did not close' }
}

function Rect-Of($p) {
  $r = New-Object Win+Rect
  [Win]::GetWindowRect($p.MainWindowHandle, [ref]$r) | Out-Null
  '{0},{1},{2},{3}' -f $r.L, $r.T, ($r.R - $r.L), ($r.B - $r.T)
}

function Assert-Equal($what, $got, $want) {
  if ("$got" -ne "$want") { throw "${what}: got $got, wanted $want" }
  Write-Host "ok: $what ($got)"
}

function Save-Screen($file) {
  $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
  [System.Drawing.Graphics]::FromImage($bmp).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
  $bmp.Save("$PWD\$file", [System.Drawing.Imaging.ImageFormat]::Png)
}

# Position and size.
$app = Start-App
[Win]::MoveWindow($app.MainWindowHandle, 30, 40, 970, 660, $true) | Out-Null
Start-Sleep -Seconds 1
$left = Rect-Of $app
Close-App $app
$app = Start-App
Assert-Equal 'the window is where it was left' (Rect-Of $app) $left

# A second start wakes the first, here minimized.
[Win]::ShowWindow($app.MainWindowHandle, 6) | Out-Null
Start-Sleep -Seconds 1
if (-not [Win]::IsIconic($app.MainWindowHandle)) { throw 'the window did not minimize' }
$second = Start-Process -FilePath $Exe -PassThru
if (-not $second.WaitForExit(20000)) { $second.Kill(); throw 'a second Taful stayed open' }
Start-Sleep -Seconds 1
Assert-Equal 'the second start ends' $second.ExitCode 0
Assert-Equal 'the first window is restored' ([Win]::IsIconic($app.MainWindowHandle)) $false
Assert-Equal 'the first window is in front' ([Win]::GetForegroundWindow()) $app.MainWindowHandle
Assert-Equal 'in the same place' (Rect-Of $app) $left

# Maximized, and closed while minimized: comes back maximized, over the same
# restored window.
[Win]::ShowWindow($app.MainWindowHandle, 3) | Out-Null
Start-Sleep -Seconds 1
[Win]::ShowWindow($app.MainWindowHandle, 6) | Out-Null
Start-Sleep -Seconds 1
Close-App $app
$app = Start-App
Assert-Equal 'the window is maximized again' ([Win]::IsZoomed($app.MainWindowHandle)) $true
[Win]::ShowWindow($app.MainWindowHandle, 9) | Out-Null
Start-Sleep -Seconds 1
Assert-Equal 'restored to its old place' (Rect-Of $app) $left

# Started again while it closes (it writes a backup then): one Taful is open
# in the end.
$app.CloseMainWindow() | Out-Null
$app = Start-App
Assert-Equal 'a start during the close ends up open' @(Get-Process taful).Count 1

# Left almost outside the screen: comes back whole.
[Win]::MoveWindow($app.MainWindowHandle, -600, 40, 970, 660, $true) | Out-Null
Start-Sleep -Seconds 1
Close-App $app
$app = Start-App
$x = [int](Rect-Of $app).Split(',')[0]
# The invisible resize border may stick out by a few pixels.
if ($x -lt -16) { throw "the window is still outside the screen (x = $x)" }
Write-Host "ok: a window outside the screen is moved back in (x = $x)"
Close-App $app

# Data that does not open.
$env:TAFUL_DATA_DIR = Join-Path $env:RUNNER_TEMP 'taful-broken-data'
New-Item -ItemType Directory -Force $env:TAFUL_DATA_DIR | Out-Null
Set-Content (Join-Path $env:TAFUL_DATA_DIR 'taful.sqlite') 'this is not a database, whatever its name says'
$app = Start-App
Save-Screen 'screenshot-broken-data.png'
$log = Get-Content (Join-Path $env:TAFUL_DATA_DIR 'logs\taful.log') -Raw
if ($log -notmatch 'cannot open the data') { throw "the log does not say why: $log" }
Close-App $app
Write-Host 'ok: broken data shows a window and is logged'
