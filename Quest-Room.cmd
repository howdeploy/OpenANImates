@echo off
setlocal
cd /d "%~dp0"
if not exist "target\room-dev\openanimates-desktop.exe" (
  echo Build the VR desktop first. See docs\quest-room.ru.md
  pause
  exit /b 1
)
set "OPENANIMATES_VR=1"
if exist "%LOCALAPPDATA%\OpenANImates\gigastt-2.23.0\gigastt.exe" set "OPENANIMATES_VR_GIGASTT=%LOCALAPPDATA%\OpenANImates\gigastt-2.23.0\gigastt.exe"
set "OPENANIMATES_ROOM_DIR=%CD%\src\desktop\game"
set "OPENANIMATES_PROFILE=%APPDATA%\OpenANImates\profile-vr.json"
start "" "target\room-dev\openanimates-desktop.exe"
