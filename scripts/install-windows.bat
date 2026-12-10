@echo off
setlocal EnableExtensions EnableDelayedExpansion

:: ============================================================================
::  HyprPilot — Animated Windows Installer
::  Installs self-contained HyprPilot (hyprpilot.exe GUI + TUI + Daemon + DLLs)
::  into %ProgramFiles%\HyprPilot (Admin) or %LOCALAPPDATA%\Programs\HyprPilot,
::  updates PATH, creates Start Menu shortcuts, and binds global hotkeys:
::    - GUI: Ctrl+Alt+Space (and Win+Space via optional AutoHotkey script)
::    - TUI: Alt+Space (via optional AutoHotkey script / Ctrl+Alt+T shortcut)
:: ============================================================================

title HyprPilot Installer for Windows
set "SRC_DIR=%~dp0"
if "%SRC_DIR:~-1%"=="\" set "SRC_DIR=%SRC_DIR:~0,-1%"

powershell -NoProfile -ExecutionPolicy Bypass -Command ^
  "$ErrorActionPreference = 'Stop'; " ^
  "$src = '%SRC_DIR%'; " ^
  "$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator); " ^
  "$installDir = if ($isAdmin) { Join-Path $env:ProgramFiles 'HyprPilot' } else { Join-Path $env:LOCALAPPDATA 'Programs\HyprPilot' }; " ^
  "Write-Host ''; " ^
  "Write-Host '  * HyprPilot Installer (Windows)' -ForegroundColor DarkYellow; " ^
  "Write-Host '  ----------------------------------------------' -ForegroundColor DarkGray; " ^
  "function Show-Step([int]$pct, [string]$msg, [scriptblock]$action) { " ^
  "  $w = 24; $f = [int]($pct * $w / 100); $bar = ('#' * $f) + ('-' * ($w - $f)); " ^
  "  Write-Host -NoNewline (\"`r  [$bar] {0,3}%%  {1}...\" -f $pct, $msg) -ForegroundColor Cyan; " ^
  "  & $action; " ^
  "  Write-Host (\"`r  [$bar] {0,3}%%  {1} [OK]\" -f $pct, $msg) -ForegroundColor Green; " ^
  "}; " ^
  "Show-Step 25 'Preparing install directory' { " ^
  "  New-Item -ItemType Directory -Force -Path $installDir | Out-Null; " ^
  "}; " ^
  "Show-Step 55 'Copying HyprPilot binaries & GTK4 runtime' { " ^
  "  Get-ChildItem -Path $src -Exclude 'install.bat' | ForEach-Object { " ^
  "    Copy-Item -Path $_.FullName -Destination $installDir -Recurse -Force; " ^
  "  }; " ^
  "}; " ^
  "Show-Step 75 'Adding HyprPilot to PATH' { " ^
  "  $scope = if ($isAdmin) { 'Machine' } else { 'User' }; " ^
  "  $cur = [Environment]::GetEnvironmentVariable('Path', $scope); " ^
  "  if (-not $cur) { $cur = '' }; " ^
  "  if (($cur -split ';') -notcontains $installDir) { " ^
  "    [Environment]::SetEnvironmentVariable('Path', ($cur.TrimEnd(';') + ';' + $installDir), $scope); " ^
  "  } " ^
  "}; " ^
  "Show-Step 100 'Creating Start Menu shortcuts & hotkeys' { " ^
  "  $startMenu = if ($isAdmin) { Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs\HyprPilot' } else { Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\HyprPilot' }; " ^
  "  New-Item -ItemType Directory -Force -Path $startMenu | Out-Null; " ^
  "  $ws = New-Object -ComObject WScript.Shell; " ^
  "  $sGui = $ws.CreateShortcut((Join-Path $startMenu 'HyprPilot.lnk')); " ^
  "  $sGui.TargetPath = Join-Path $installDir 'hyprpilot.exe'; " ^
  "  $sGui.WorkingDirectory = $installDir; " ^
  "  $sGui.Hotkey = 'CTRL+ALT+G'; " ^
  "  $sGui.Description = 'HyprPilot AI Assistant (GUI)'; " ^
  "  $sGui.Save(); " ^
  "  $sTui = $ws.CreateShortcut((Join-Path $startMenu 'HyprPilot TUI.lnk')); " ^
  "  $sTui.TargetPath = Join-Path $installDir 'hyprpilot-toggle.exe'; " ^
  "  $sTui.Arguments = '--tui'; " ^
  "  $sTui.WorkingDirectory = $installDir; " ^
  "  $sTui.Hotkey = 'CTRL+ALT+T'; " ^
  "  $sTui.Description = 'HyprPilot AI Assistant (TUI)'; " ^
  "  $sTui.Save(); " ^
  "  $ahkPath = Join-Path $installDir 'hyprpilot-hotkeys.ahk'; " ^
  "  @('; HyprPilot AutoHotkey v2 global shortcuts', '; Win+Space -> GUI, Alt+Space -> TUI', '#Requires AutoHotkey v2.0', '#Space::Run('\"' + (Join-Path $installDir 'hyprpilot-toggle.exe') + '\"')', '!Space::Run('\"' + (Join-Path $installDir 'hyprpilot-toggle.exe') + '\" --tui')') | Set-Content -Path $ahkPath -Encoding UTF8; " ^
  "}; " ^
  "Write-Host ''; " ^
  "Write-Host '  [OK] HyprPilot installed successfully!' -ForegroundColor Green; " ^
  "Write-Host ('  Location:   ' + $installDir) -ForegroundColor Gray; " ^
  "Write-Host '  Shortcuts:  Start Menu (Ctrl+Alt+G GUI, Ctrl+Alt+T TUI)' -ForegroundColor Gray; " ^
  "Write-Host ('  Win+Space / Alt+Space: run ' + (Join-Path $installDir 'hyprpilot-hotkeys.ahk') + ' with AutoHotkey v2') -ForegroundColor Yellow; " ^
  "Write-Host ''; "

if errorlevel 1 (
    echo.
    echo   [ERROR] Installation failed.
    pause
    exit /b 1
)

echo   Press any key to close...
pause >nul
