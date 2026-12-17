@echo off
setlocal
cd /d "%~dp0"
node tools\codex-live\start.mjs %*
if errorlevel 1 pause
