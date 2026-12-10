@echo off
setlocal
title HyprPilot Installer for Windows
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0install-windows.ps1" -SourceDir "%~dp0"
if errorlevel 1 (
    echo.
    echo   [ERROR] Installation failed.
    pause
    exit /b 1
)
echo   Press any key to close...
pause >nul
