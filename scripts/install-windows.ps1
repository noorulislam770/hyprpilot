# ==============================================================================
#  HyprPilot — Animated Windows Installer (PowerShell)
#  Installs self-contained HyprPilot (hyprpilot.exe GUI + TUI + Daemon + DLLs)
#  into %ProgramFiles%\HyprPilot (Admin) or %LOCALAPPDATA%\Programs\HyprPilot,
#  updates PATH, creates Start Menu shortcuts, and generates an AutoHotkey v2
#  script for Win+Space (GUI) and Alt+Space (TUI).
# ==============================================================================
param(
    [string]$SourceDir = $PSScriptRoot,
    [switch]$Uninstall
)

$ErrorActionPreference = 'Stop'
$src = $SourceDir.TrimEnd('\', '/')

$isAdmin = ([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
    [Security.Principal.WindowsBuiltInRole]::Administrator
)
$installDir = if ($isAdmin) {
    Join-Path $env:ProgramFiles 'HyprPilot'
} else {
    Join-Path $env:LOCALAPPDATA 'Programs\HyprPilot'
}
$startMenu = if ($isAdmin) {
    Join-Path $env:ProgramData 'Microsoft\Windows\Start Menu\Programs\HyprPilot'
} else {
    Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\HyprPilot'
}
$scope = if ($isAdmin) { 'Machine' } else { 'User' }
$script:pathUpdateWarning = $null

function Stop-HyprPilotProcesses {
    foreach ($proc in @('hyprpilot', 'hyprpilotd', 'hyprpilot-tui', 'hyprpilot-toggle')) {
        Get-Process -Name $proc -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    }
    Start-Sleep -Milliseconds 300
}

if ($Uninstall) {
    Write-Host ''
    Write-Host '  * HyprPilot Uninstaller (Windows)' -ForegroundColor DarkYellow
    Stop-HyprPilotProcesses
    $cur = [Environment]::GetEnvironmentVariable('Path', $scope)
    if ($cur) {
        $filtered = ($cur -split ';') | Where-Object { $_ -ne '' -and $_ -ne $installDir }
        [Environment]::SetEnvironmentVariable('Path', ($filtered -join ';'), $scope)
    }
    if (Test-Path $startMenu) {
        Remove-Item -Path $startMenu -Recurse -Force
    }
    if (Test-Path $installDir) {
        Remove-Item -Path $installDir -Recurse -Force
    }
    Write-Host ("  [OK] Removed HyprPilot from $installDir and Start Menu.") -ForegroundColor Green
    Write-Host ''
    exit 0
}

Write-Host ''
Write-Host '  * HyprPilot Installer (Windows)' -ForegroundColor DarkYellow
Write-Host '  ----------------------------------------------' -ForegroundColor DarkGray

function Invoke-InstallStep {
    param(
        [int]$Percent,
        [string]$Label,
        [scriptblock]$Action
    )
    $width = 24
    $filled = [int]($Percent * $width / 100)
    $bar = ('#' * $filled) + ('-' * ($width - $filled))
    Write-Host -NoNewline ("`r  [$bar] {0,3}%  {1}..." -f $Percent, $Label) -ForegroundColor Cyan
    $result = & $Action
    if ($result -eq $false) {
        Write-Host ("`r  [$bar] {0,3}%  {1} [WARNING]" -f $Percent, $Label) -ForegroundColor Yellow
    } else {
        Write-Host ("`r  [$bar] {0,3}%  {1} [OK]" -f $Percent, $Label) -ForegroundColor Green
    }
}

Invoke-InstallStep -Percent 25 -Label 'Stopping running processes & preparing directory' -Action {
    Stop-HyprPilotProcesses
    New-Item -ItemType Directory -Force -Path $installDir | Out-Null
}

Invoke-InstallStep -Percent 55 -Label 'Copying binaries & GTK4 runtime' -Action {
    Get-ChildItem -Path $src -Exclude 'install.bat', 'install-windows.ps1' | ForEach-Object {
        Copy-Item -Path $_.FullName -Destination $installDir -Recurse -Force
    }
}

Invoke-InstallStep -Percent 75 -Label 'Adding HyprPilot to PATH' -Action {
    $cur = [Environment]::GetEnvironmentVariable('Path', $scope)
    if (-not $cur) { $cur = '' }
    $parts = @($cur -split ';' | Where-Object { $_.Trim() -ne '' })
    $alreadyPresent = $parts | Where-Object {
        $_.Trim().TrimEnd('\') -ieq $installDir.TrimEnd('\')
    }
    if (-not $alreadyPresent) {
        $newPath = ($parts + $installDir) -join ';'
        if ($newPath.Length -ge 32767) {
            $script:pathUpdateWarning = 'The Windows PATH is at its size limit.'
            return $false
        } else {
            try {
                [Environment]::SetEnvironmentVariable('Path', $newPath, $scope)
            } catch {
                $script:pathUpdateWarning = $_.Exception.Message
                return $false
            }
        }
    }
    return $true
}

Invoke-InstallStep -Percent 100 -Label 'Creating shortcuts & hotkey helper' -Action {
    New-Item -ItemType Directory -Force -Path $startMenu | Out-Null

    $ws = New-Object -ComObject WScript.Shell

    $sGui = $ws.CreateShortcut((Join-Path $startMenu 'HyprPilot.lnk'))
    $sGui.TargetPath = Join-Path $installDir 'hyprpilot.exe'
    $sGui.WorkingDirectory = $installDir
    $sGui.Hotkey = 'CTRL+ALT+G'
    $sGui.Description = 'HyprPilot AI Assistant (GUI)'
    $sGui.Save()

    $sTui = $ws.CreateShortcut((Join-Path $startMenu 'HyprPilot TUI.lnk'))
    $sTui.TargetPath = Join-Path $installDir 'hyprpilot-toggle.exe'
    $sTui.Arguments = '--tui'
    $sTui.WorkingDirectory = $installDir
    $sTui.Hotkey = 'CTRL+ALT+T'
    $sTui.Description = 'HyprPilot AI Assistant (TUI)'
    $sTui.Save()

    $toggleExe = Join-Path $installDir 'hyprpilot-toggle.exe'
    $ahkLines = @(
        '; HyprPilot AutoHotkey v2 global shortcuts',
        '; Win+Space -> GUI, Alt+Space -> TUI',
        '#Requires AutoHotkey v2.0',
        ('#Space::Run("{0}")' -f $toggleExe),
        ('!Space::Run("{0} --tui")' -f $toggleExe)
    )
    $ahkPath = Join-Path $installDir 'hyprpilot-hotkeys.ahk'
    Set-Content -Path $ahkPath -Value $ahkLines -Encoding UTF8
}

Write-Host ''
Write-Host '  [OK] HyprPilot installed successfully!' -ForegroundColor Green
Write-Host ("  Location:   $installDir") -ForegroundColor Gray
Write-Host '  Shortcuts:  Start Menu (Ctrl+Alt+G GUI, Ctrl+Alt+T TUI)' -ForegroundColor Gray
Write-Host ("  Win+Space / Alt+Space: run $(Join-Path $installDir 'hyprpilot-hotkeys.ahk') with AutoHotkey v2") -ForegroundColor Yellow
if ($script:pathUpdateWarning) {
    Write-Warning "HyprPilot installed, but PATH could not be updated: $script:pathUpdateWarning"
    Write-Host "  Launch from the Start Menu or add this directory to PATH manually: $installDir" -ForegroundColor Yellow
}
Write-Host ''
