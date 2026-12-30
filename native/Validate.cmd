@echo off
powershell.exe -NoProfile -ExecutionPolicy Bypass -File "%~dp0tools\verify_browser_cp35.ps1" %*
set "rc=%errorlevel%"
pause
exit /b %rc%
