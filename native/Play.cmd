@echo off
setlocal
where pwsh.exe >nul 2>&1
if errorlevel 1 (
    powershell.exe -NoProfile -STA -ExecutionPolicy Bypass -File "%~dp0Play.ps1" %*
) else (
    pwsh.exe -NoProfile -STA -ExecutionPolicy Bypass -File "%~dp0Play.ps1" %*
)
set "rc=%errorlevel%"
if not "%rc%"=="0" pause
exit /b %rc%
