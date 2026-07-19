#!/bin/bash
# Gibraltar-Code Installation Script for macOS
set -e

echo "=== Gibraltar-Code Installation for macOS ==="

# Check for Rust
if ! command -v cargo &> /dev/null; then
    echo "Rust not found. Installing via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

# Check for Xcode Command Line Tools
if ! xcode-select -p &> /dev/null; then
    echo "Installing Xcode Command Line Tools..."
    xcode-select --install
    echo "Please run this script again after Xcode tools are installed."
    exit 1
fi

# Build from source
echo "Building Gibraltar-Code..."
cargo build --release

# Install to /usr/local/bin
echo "Installing to /usr/local/bin..."
sudo mkdir -p /usr/local/bin
sudo cp target/release/gibraltar-code /usr/local/bin/
sudo chmod +x /usr/local/bin/gibraltar-code

echo ""
echo "=== Installation Complete ==="
echo "Run 'gibraltar-code --help' to get started"
echo "Run 'gibraltar-code init' in your project directory"
