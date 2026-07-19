#!/bin/bash
# Gibraltar-Code Installation Script for WSL/WSL2
set -e

echo "=== Gibraltar-Code Installation for WSL ==="

# Detect WSL version
if grep -qi microsoft /proc/version; then
    echo "WSL detected"
else
    echo "Warning: This doesn't appear to be WSL. Use install-linux.sh instead."
fi

# Check for Rust
if ! command -v cargo &> /dev/null; then
    echo "Rust not found. Installing via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

# Install system dependencies
echo "Installing dependencies..."
sudo apt-get update
sudo apt-get install -y libdbus-1-dev pkg-config libssl-dev git build-essential

# Build from source
echo "Building Gibraltar-Code..."
cargo build --release

# Install to /usr/local/bin
echo "Installing to /usr/local/bin..."
sudo cp target/release/gibraltar-code /usr/local/bin/
sudo chmod +x /usr/local/bin/gibraltar-code

echo ""
echo "=== Installation Complete ==="
echo "Run 'gibraltar-code --help' to get started"
echo "Run 'gibraltar-code init' in your project directory"
echo ""
echo "Note: For Windows notifications, ensure WSLg is enabled (WSL2 with GUI support)"
