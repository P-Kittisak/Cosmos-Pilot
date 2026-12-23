@echo off
cd /d "%~dp0"
if not exist "bin\tg-server.exe" goto notbuilt
if not exist "crates\game\dist\index.html" goto notbuilt
start "" http://127.0.0.1:4187/
"bin\tg-server.exe" "crates\game\dist" 4187
if errorlevel 1 pause
exit /b
:notbuilt
echo Not built yet. See README.md: run scripts\build.ps1 first.
pause
exit /b 1
