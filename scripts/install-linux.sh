#!/bin/bash
# Gibraltar-Code Installation Script for Linux
set -e

echo "=== Gibraltar-Code Installation for Linux ==="

# Check for Rust
if ! command -v cargo &> /dev/null; then
    echo "Rust not found. Installing via rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source "$HOME/.cargo/env"
fi

# Install system dependencies
if command -v apt-get &> /dev/null; then
    echo "Installing dependencies (Debian/Ubuntu)..."
    sudo apt-get update
    sudo apt-get install -y libdbus-1-dev pkg-config libssl-dev git
elif command -v dnf &> /dev/null; then
    echo "Installing dependencies (Fedora/RHEL)..."
    sudo dnf install -y dbus-devel pkgconf-pkg-config openssl-devel git
elif command -v pacman &> /dev/null; then
    echo "Installing dependencies (Arch)..."
    sudo pacman -Sy --noconfirm dbus pkgconf openssl git
fi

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
