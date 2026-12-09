@echo off
setlocal enabledelayedexpansion
REM ============================================================
REM  Drag a decrypted PS5 GTA VI save FOLDER onto this file.
REM  It writes a new Xbox slot into your LARP saves folder.
REM
REM  EDIT this path if your saves folder is different:
set "LARP_SAVES=C:\path\to\CNF\data\7952987A\saves\0009000000000001\00000000-0000-0000-0000-00007952987a"
REM ============================================================

if "%~1"=="" (
  echo.
  echo   Drag a decrypted PS5 save FOLDER onto this .cmd file.
  echo   (the folder that contains chives.dat and the SARCxxxx save file^)
  echo.
  pause
  exit /b 1
)
where node >nul 2>nul
if errorlevel 1 (
  echo.
  echo   Node.js is not installed. Get it from https://nodejs.org  then retry.
  echo.
  pause
  exit /b 1
)
if not exist "%LARP_SAVES%" (
  echo.
  echo   Saves folder not found:
  echo     %LARP_SAVES%
  echo   Open this .cmd in Notepad and fix the LARP_SAVES line.
  echo.
  pause
  exit /b 1
)
node "%~dp0ps5-to-larp.js" "%~1"
echo.
pause
