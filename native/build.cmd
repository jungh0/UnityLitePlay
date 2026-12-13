@echo off
setlocal
rem Rebuild the Unity plugin from an x64 Visual Studio Developer Command Prompt.
rem Close any Unity editor using the package before replacing it.
pushd "%~dp0"
if not exist obj mkdir obj
cl /nologo /Brepro /std:c++17 /O2 /MT /EHsc /LD Feed.cpp /Fo:obj\Feed.obj /Fe:..\unity-package\Runtime\LitePlayFeed.dll /link /Brepro /IMPLIB:obj\LitePlayFeed.lib
set result=%errorlevel%
popd
exit /b %result%
