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

echo "======================================"
echo "    Live News TUI Uninstaller"
echo "======================================"

default_bin_dir="$HOME/.local/bin"
read -p "Specify install directory where binary resides [Default: $default_bin_dir]: " custom_bin_dir
BIN_DIR="${custom_bin_dir:-$default_bin_dir}"

bin_path="$BIN_DIR/live_news_tui"

if [ -f "$bin_path" ]; then
    if prompt_yes_no "Do you want to remove the binary from $bin_path?" "Y"; then
        rm -f "$bin_path"
        echo "Removed binary: $bin_path"
    fi
else
    echo "Binary not found at $bin_path"
fi

# Clean up SQLite and Config folders
paths_to_clean=()
if [ -d "$HOME/.local/share/LiveNews" ]; then
    paths_to_clean+=("$HOME/.local/share/LiveNews")
fi
if [ -d "$HOME/.local/share/LiveNewsTUI" ]; then
    paths_to_clean+=("$HOME/.local/share/LiveNewsTUI")
fi
if [ -d "$HOME/.config/LiveNewsTUI" ]; then
    paths_to_clean+=("$HOME/.config/LiveNewsTUI")
fi

if [ ${#paths_to_clean[@]} -gt 0 ]; then
    echo "Found local directories: ${paths_to_clean[*]}"
    if prompt_yes_no "Do you want to delete all configuration and database files?" "N"; then
        for path in "${paths_to_clean[@]}"; do
            rm -rf "$path"
            echo "Deleted: $path"
        done
    fi
fi

echo "======================================"
echo "Uninstallation complete!"
echo "======================================"
