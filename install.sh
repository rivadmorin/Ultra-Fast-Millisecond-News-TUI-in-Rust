#!/usr/bin/env bash

set -e

# Detect flags
AUTO_YES=false
for arg in "$@"; do
    if [ "$arg" = "-y" ] || [ "$arg" = "--yes" ]; then
        AUTO_YES=true
    fi
done

# Prompt helper function
prompt_yes_no() {
    if [ "$AUTO_YES" = true ]; then
        return 0
    fi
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
echo "         Live News TUI Installer      "
echo "======================================"

# Determine OS & Environment
OS="$(uname -s)"
IS_TERMUX=false
if [ -n "$TERMUX_VERSION" ] || [[ "$(uname -o 2>/dev/null)" == *"Android"* ]]; then
    IS_TERMUX=true
fi

echo "Detected OS: $OS"
if [ "$IS_TERMUX" = true ]; then
    echo "Environment: Termux (Android)"
fi

# 1. System Dependencies Installation
if [ "$IS_TERMUX" = true ]; then
    echo "Installing Termux dependencies..."
    pkg update -y
    pkg install -y openssl pkg-config clang make git rust
else
    # Standard Linux/Debian/macOS check
    if [ "$OS" = "Linux" ]; then
        dependencies=("curl" "git" "pkg-config" "libssl-dev" "build-essential")
        missing_deps=()
        for dep in "${dependencies[@]}"; do
            if ! dpkg -s "$dep" &>/dev/null && ! command -v "$dep" &>/dev/null; then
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
    elif [ "$OS" = "Darwin" ]; then
        # macOS brew
        if ! command -v brew &>/dev/null; then
            echo "Homebrew not found. Please install dependencies manually."
        else
            echo "Installing macOS dependencies..."
            brew install openssl pkg-config
        fi
    fi
fi

# 2. Rust/Cargo Check (Non-Termux only, Termux installs rust via pkg)
if [ "$IS_TERMUX" = false ]; then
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
fi

# 3. Compilation Check
if prompt_yes_no "Do you want to compile the application in Release mode?" "Y"; then
    echo "Compiling Live News TUI..."
    cargo build --release
else
    echo "Compilation cancelled. Exiting."
    exit 0
fi

# 4. Install Directory Selection
if [ "$IS_TERMUX" = true ]; then
    default_bin_dir="$PREFIX/bin"
else
    default_bin_dir="$HOME/.local/bin"
fi

if [ "$AUTO_YES" = true ]; then
    BIN_DIR="$default_bin_dir"
else
    read -p "Specify install directory [Default: $default_bin_dir]: " custom_bin_dir
    BIN_DIR="${custom_bin_dir:-$default_bin_dir}"
fi

mkdir -p "$BIN_DIR"
echo "Installing binary to $BIN_DIR/live_news_tui"
pkill -f live_news_tui || true
rm -f "$BIN_DIR/live_news_tui"
cp target/release/live_news_tui "$BIN_DIR/"

# 5. Shell PATH Configuration (For non-Termux, Termux prefix/bin is already in PATH)
if [ "$IS_TERMUX" = false ] && [[ ":$PATH:" != *":$BIN_DIR:"* ]]; then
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
