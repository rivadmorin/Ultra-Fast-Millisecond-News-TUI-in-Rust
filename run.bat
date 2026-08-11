@echo off
title Live News TUI Launcher

echo Starting Live News TUI...

if exist "target\release\live_news_tui.exe" (
    "target\release\live_news_tui.exe" %*
    goto end
)

if exist "target\x86_64-pc-windows-gnu\release\live_news_tui.exe" (
    "target\x86_64-pc-windows-gnu\release\live_news_tui.exe" %*
    goto end
)

where live_news_tui.exe >nul 2>nul
if %errorlevel% equ 0 (
    live_news_tui.exe %*
    goto end
)

if exist "%USERPROFILE%\.local\bin\live_news_tui.exe" (
    "%USERPROFILE%\.local\bin\live_news_tui.exe" %*
    goto end
)

echo Live News TUI is not compiled or installed.
set /p choice="Do you want to run the installer now? [Y/N] (Default: Y): "
if "%choice%"=="" set choice=Y
if /I "%choice%"=="Y" (
    powershell -NoProfile -ExecutionPolicy Bypass -File install.ps1
    if exist "%USERPROFILE%\.local\bin\live_news_tui.exe" (
        "%USERPROFILE%\.local\bin\live_news_tui.exe" %*
    ) else if exist "target\release\live_news_tui.exe" (
        "target\release\live_news_tui.exe" %*
    ) else if exist "target\x86_64-pc-windows-gnu\release\live_news_tui.exe" (
        "target\x86_64-pc-windows-gnu\release\live_news_tui.exe" %*
    )
) else (
    echo Launch cancelled.
)

:end
