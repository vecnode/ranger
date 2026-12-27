@echo off
rem  ranger - build and open the window, in a double-click.
rem
rem  Builds the release binary and starts it: the same two commands as
rem      cargo build --release -p ranger
rem      .\target\release\ranger.exe
rem
rem  There is nothing to install. The data folder is created on first launch,
rem  and closing the window quits unless close-to-tray is on in Settings.

setlocal EnableExtensions
chcp 65001 >nul
title ranger
cd /d "%~dp0.."

where cargo >nul 2>&1
if errorlevel 1 (
  echo.
  echo   Cargo was not found on PATH.
  echo   Install Rust 1.95 or newer: https://rustup.rs/
  echo.
  pause
  exit /b 1
)

echo.
echo   Building ranger for release...
echo.

cargo build --release -p ranger
if errorlevel 1 (
  echo.
  echo   The build failed. The error is above.
  echo.
  pause
  exit /b 1
)

echo.
echo   Opening the window. Close it to quit.
echo.

start "" "%~dp0..\target\release\ranger.exe" %*
exit /b 0
