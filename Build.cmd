@echo off
setlocal
set "PSModulePath="
cd /d "%~dp0" || goto failed
if exist "%USERPROFILE%\.cargo\bin\cargo.exe" set "PATH=%PATH%;%USERPROFILE%\.cargo\bin"
powershell.exe -NoProfile -File "%~dp0scripts\package.ps1"
if errorlevel 1 goto failed
echo Release ZIP and SHA-256 are in the artifacts folder.
pause
exit /b 0
:failed
echo LitePlay release build failed.
pause
exit /b 1
