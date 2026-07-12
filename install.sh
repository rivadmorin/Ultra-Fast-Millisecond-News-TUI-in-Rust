#!/usr/bin/env bash

set -e

# Prompt helper function
prompt_yes_no() {
    local msg="$1"
    local default="$2"
    local choice
    if [ "$default" = "Y" ]; then
        read -p "$msg [Y/n]: " choice
        choice="${choice:-Y}"
    else
        read -p "$msg [y/N]: " choice
        choice="${choice:-N}"
    fi
    if [[ "$choice" =~ ^[Yy](es)?$ ]]; then
        return 0
    else
        return 1
    fi
}

echo "======================================"
echo "    Live News TUI Installer (Debian)"
echo "======================================"

# Determine OS
OS="$(uname -s)"
echo "Detected OS: $OS"

if [ "$OS" != "Linux" ]; then
    echo "Warning: This installer is optimized for Linux Debian/Ubuntu systems."
    if ! prompt_yes_no "Do you want to continue anyway?" "N"; then
        echo "Exiting."
        exit 0
    fi
fi

# 1. System Dependencies Check
dependencies=("curl" "git" "pkg-config")
if [ "$OS" = "Linux" ]; then
    dependencies+=("libssl-dev")
fi

missing_deps=()
for dep in "${dependencies[@]}"; do
    if ! command -v "$dep" &> /dev/null; then
        missing_deps+=("$dep")
    fi
done

if [ ${#missing_deps[@]} -gt 0 ]; then
    echo "Missing dependencies: ${missing_deps[*]}"
    if prompt_yes_no "Do you want to install missing dependencies via apt-get? (Requires sudo)" "Y"; then
        sudo apt-get update
        sudo apt-get install -y "${missing_deps[@]}"
    else
        echo "Please install dependencies manually before continuing."
        exit 1
    fi
fi

# 2. Rust/Cargo Check
if ! command -v cargo &> /dev/null; then
    echo "Rust/Cargo is not installed."
    if prompt_yes_no "Do you want to install Rust via rustup?" "Y"; then
        curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
        # Load environment
        if [ -f "$HOME/.cargo/env" ]; then
            source "$HOME/.cargo/env"
        elif [ -f "$HOME/.profile" ]; then
            source "$HOME/.profile"
        fi
    else
        echo "Please install Rust/Cargo manually before continuing."
        exit 1
    fi
fi

# 3. Python Requirements Check (Not needed, app is pure Rust)

# 4. Compilation Check
if prompt_yes_no "Do you want to compile the application in Release mode?" "Y"; then
    echo "Compiling Live News TUI..."
    cargo build --release
else
    echo "Compilation cancelled. Exiting."
    exit 0
fi

# 5. Install Directory Selection
default_bin_dir="$HOME/.local/bin"
read -p "Specify install directory [Default: $default_bin_dir]: " custom_bin_dir
BIN_DIR="${custom_bin_dir:-$default_bin_dir}"

mkdir -p "$BIN_DIR"
echo "Installing binary to $BIN_DIR/live_news_tui"
pkill -f live_news_tui || true
rm -f "$BIN_DIR/live_news_tui"
cp target/release/live_news_tui "$BIN_DIR/"

# 6. Shell PATH Configuration
if [[ ":$PATH:" != *":$BIN_DIR:"* ]]; then
    if prompt_yes_no "Do you want to add $BIN_DIR to your shell PATH permanently?" "Y"; then
        SHELL_RC=""
        if [[ "$SHELL" == *"zsh"* ]]; then
            SHELL_RC="$HOME/.zshrc"
        else
            SHELL_RC="$HOME/.bashrc"
        fi

        echo "Adding $BIN_DIR to PATH in $SHELL_RC"
        echo "export PATH=\"$BIN_DIR:\$PATH\"" >> "$SHELL_RC"
        echo "Please restart your terminal or run: source $SHELL_RC"
    fi
fi

echo "======================================"
echo "Installation complete!"
echo "Run 'live_news_tui' to start."
echo "======================================"
