# Windows Interactive PowerShell Installer for Live News TUI
$ErrorActionPreference = "Stop"

# Ensure Cargo/Rust binaries are in PATH for current session
if (Test-Path "$HOME\.cargo\bin") {
    if ($env:PATH -notlike "*$HOME\.cargo\bin*") {
        $env:PATH += ";$HOME\.cargo\bin"
    }
}

Write-Host "======================================" -ForegroundColor Cyan
Write-Host "    Live News TUI Installer (Windows)" -ForegroundColor Cyan
Write-Host "======================================" -ForegroundColor Cyan

# Interactive Prompt helper
function Prompt-YesNo ($message, $default = $true) {
    $suffix = if ($default) { "[Y/n]" } else { "[y/N]" }
    $choice = Read-Host "$message $suffix"
    if ([string]::IsNullOrWhiteSpace($choice)) { return $default }
    return ($choice -match "^y(es)?$")
}

# Check Git
if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    Write-Host "WARNING: Git is not installed." -ForegroundColor Yellow
    if (Prompt-YesNo "Do you want to install Git via winget?" $true) {
        winget install --id Git.Git -e --source winget
    } else {
        Write-Host "Please install Git manually before continuing." -ForegroundColor Red
        exit 1
    }
}

# Check Cargo/Rust
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "WARNING: Rust/Cargo is not installed." -ForegroundColor Yellow
    if (Prompt-YesNo "Do you want to install Rust via rustup?" $true) {
        Invoke-WebRequest -Uri "https://win.rustup.rs/x86_64" -OutFile "$env:TEMP\rustup-init.exe"
        Start-Process -FilePath "$env:TEMP\rustup-init.exe" -ArgumentList "-y" -Wait
        $env:PATH += ";$HOME\.cargo\bin"
        Write-Host "Rust installed successfully." -ForegroundColor Green
    } else {
        Write-Host "Please install Rust/Cargo manually before continuing." -ForegroundColor Red
        exit 1
    }
}

# Compile Release binary
if (Prompt-YesNo "Do you want to compile the application in Release mode?" $true) {
    Write-Host "Compiling Live News TUI..." -ForegroundColor Green
    
    # Detect available linker (MSVC link.exe vs MinGW gcc.exe)
    $hasMsvcLinker = [bool](Get-Command link.exe -ErrorAction SilentlyContinue)
    $hasGcc = [bool](Get-Command gcc.exe -ErrorAction SilentlyContinue)
    
    if (-not $hasMsvcLinker -and $hasGcc) {
        Write-Host "MSVC Linker (link.exe) not found. Using MinGW GCC toolchain (x86_64-pc-windows-gnu)..." -ForegroundColor Yellow
        & rustup target add x86_64-pc-windows-gnu | Out-Null
        & cargo build --release --target x86_64-pc-windows-gnu
    } else {
        & cargo build --release
    }
} else {
    Write-Host "Compilation cancelled. Exiting." -ForegroundColor Yellow
    exit 0
}

# Find built release executable
$sourceBin = if (Test-Path "target\release\live_news_tui.exe") {
    "target\release\live_news_tui.exe"
} elseif (Test-Path "target\x86_64-pc-windows-gnu\release\live_news_tui.exe") {
    "target\x86_64-pc-windows-gnu\release\live_news_tui.exe"
} else {
    Write-Host "ERROR: Compiled binary not found in target directories." -ForegroundColor Red
    exit 1
}

# Choose install directory
$defaultInstallDir = "$HOME\.local\bin"
$installDir = Read-Host "Specify install directory [Default: $defaultInstallDir]"
if ([string]::IsNullOrWhiteSpace($installDir)) {
    $installDir = $defaultInstallDir
}

if (-not (Test-Path $installDir)) {
    New-Item -ItemType Directory -Force -Path $installDir | Out-Null
}

$binPath = "$installDir\live_news_tui.exe"
Write-Host "Installing binary to $binPath" -ForegroundColor Green
Stop-Process -Name "live_news_tui" -ErrorAction SilentlyContinue
Copy-Item $sourceBin -Destination $binPath -Force

# Add to PATH persistently if not already there
$userPath = [Environment]::GetEnvironmentVariable("PATH", "User")
if ($userPath -notlike "*$installDir*") {
    if (Prompt-YesNo "Do you want to add $installDir to your persistent user PATH environment variable?" $true) {
        [Environment]::SetEnvironmentVariable("PATH", "$userPath;$installDir", "User")
        Write-Host "PATH updated successfully. Please restart your terminal/IDE for PATH changes to take effect." -ForegroundColor Green
    }
}

Write-Host "======================================" -ForegroundColor Green
Write-Host "Installation Complete!" -ForegroundColor Green
Write-Host "You can launch the app by running: live_news_tui" -ForegroundColor Green
Write-Host "======================================" -ForegroundColor Green
