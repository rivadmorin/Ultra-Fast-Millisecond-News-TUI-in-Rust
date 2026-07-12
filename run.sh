#!/usr/bin/env bash

set -e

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

echo "Starting Live News TUI..."

# Check if binary is in local target/release
if [ -f "target/release/live_news_tui" ]; then
    exec ./target/release/live_news_tui "$@"
# Check if command is in system PATH
elif command -v live_news_tui &> /dev/null; then
    exec live_news_tui "$@"
# Try standard install dir
elif [ -f "$HOME/.local/bin/live_news_tui" ]; then
    exec "$HOME/.local/bin/live_news_tui" "$@"
else
    echo "Live News TUI is not compiled or installed."
    if prompt_yes_no "Do you want to run the installer now?" "Y"; then
        ./install.sh
        # If successfully installed, run it
        if [ -f "$HOME/.local/bin/live_news_tui" ]; then
            exec "$HOME/.local/bin/live_news_tui" "$@"
        elif [ -f "target/release/live_news_tui" ]; then
            exec ./target/release/live_news_tui "$@"
        fi
    fi
fi
