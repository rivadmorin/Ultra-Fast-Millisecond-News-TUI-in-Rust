# Windows Interactive PowerShell Uninstaller for Live News TUI
$ErrorActionPreference = "Stop"

Write-Host "======================================" -ForegroundColor Yellow
Write-Host "    Live News TUI Uninstaller" -ForegroundColor Yellow
Write-Host "======================================" -ForegroundColor Yellow

function Prompt-YesNo ($message, $default = $true) {
    $suffix = if ($default) { "[Y/n]" } else { "[y/N]" }
    $choice = Read-Host "$message $suffix"
    if ([string]::IsNullOrWhiteSpace($choice)) { return $default }
    return ($choice -match "^y(es)?$")
}

# Determine install directory
$defaultInstallDir = "$HOME\.local\bin"
$installDir = Read-Host "Specify install directory where binary resides [Default: $defaultInstallDir]"
if ([string]::IsNullOrWhiteSpace($installDir)) {
    $installDir = $defaultInstallDir
}

$binPath = "$installDir\live_news_tui.exe"

if (Test-Path $binPath) {
    if (Prompt-YesNo "Do you want to remove the binary from $binPath?" $true) {
        Remove-Item $binPath -Force
        Write-Host "Removed $binPath" -ForegroundColor Green
    }
} else {
    Write-Host "Binary not found at $binPath." -ForegroundColor Yellow
}

# Prompt to clean up persistent database/config folders
$localAppDataDir = "$env:LOCALAPPDATA\LiveNewsTUI"
$appDataDir = "$env:APPDATA\LiveNewsTUI"

$pathsToClean = @()
if (Test-Path $localAppDataDir) { $pathsToClean += $localAppDataDir }
if (Test-Path $appDataDir) { $pathsToClean += $appDataDir }

if ($pathsToClean.Count -gt 0) {
    if (Prompt-YesNo "Do you want to delete all local database and config files under AppData?" $false) {
        foreach ($p in $pathsToClean) {
            Remove-Item $p -Recurse -Force
            Write-Host "Deleted $p" -ForegroundColor Green
        }
    }
}

# Remove from PATH env if requested
$userPath = [Environment]::GetEnvironmentVariable("PATH", "User")
if ($userPath -like "*$installDir*") {
    if (Prompt-YesNo "Do you want to remove $installDir from your persistent User PATH environment variable?" $false) {
        $pathList = $userPath -split ";" | Where-Object { $_ -ne $installDir -and $_ -ne "" }
        $newPath = $pathList -join ";"
        [Environment]::SetEnvironmentVariable("PATH", $newPath, "User")
        Write-Host "PATH cleaned up. Please restart your terminal/IDE." -ForegroundColor Green
    }
}

Write-Host "======================================" -ForegroundColor Green
Write-Host "Uninstallation Complete!" -ForegroundColor Green
Write-Host "======================================" -ForegroundColor Green
