@echo off
title Axi - Update Latest
cd /d "%~dp0"

echo ============================
echo       AXI - UPDATE LATEST
echo ============================
echo.

echo Fetching latest changes...
git fetch origin

if errorlevel 1 (
    echo Failed to fetch from GitHub.
    pause
    exit /b 1
)

echo.
echo Pulling latest changes...
git pull

if errorlevel 1 (
    echo Failed to pull changes.
    pause
    exit /b 1
)

echo.
echo Successfully updated to the latest version!
echo.
pause
