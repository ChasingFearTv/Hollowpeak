@echo off
pwsh -NoProfile -STA -File "%~dp0Play.ps1"
if errorlevel 1 pause
