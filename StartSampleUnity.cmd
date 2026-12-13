@echo off
setlocal
set "PSModulePath="
cd /d "%~dp0" || goto failed
powershell.exe -NoProfile -File "%~dp0scripts\sample.ps1"
if errorlevel 1 goto failed
exit /b 0
:failed
echo LitePlay sample could not start.
pause
exit /b 1
