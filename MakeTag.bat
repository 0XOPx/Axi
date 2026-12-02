@echo off
title Axi - Make Tag
cd /d "%~dp0"

echo ============================
echo       AXI - MAKE TAG
echo ============================
echo.

set /p VERSION=Enter version (e.g. 1.0.1): 

if "%VERSION%"=="" (
    echo Error: Version cannot be empty.
    pause
    exit /b 1
)

set TAG=v%VERSION%

echo.
echo Creating tag %TAG%...
git tag -a "%TAG%" -m "Release %TAG%"

if errorlevel 1 (
    echo Failed to create tag.
    pause
    exit /b 1
)

echo.
echo Pushing tag to GitHub...
git push origin "%TAG%"

if errorlevel 1 (
    echo Failed to push tag.
    pause
    exit /b 1
)

echo.
echo Successfully created and pushed %TAG%!
echo GitHub Actions should now start the release workflow.
echo.
pause
