# Gibraltar-Code Installation Guide

## Quick Install

### Pre-built Binaries (Easiest)

Download pre-built binaries from [GitHub Releases](https://github.com/Gibraltar-ai/Gibraltar-Code/releases):

| Platform | Binary |
|----------|--------|
| Linux x86_64 | `gibraltar-code-linux-x86_64` |
| Linux ARM64 | `gibraltar-code-linux-aarch64` |
| macOS x86_64 | `gibraltar-code-macos-x86_64` |
| macOS ARM64 (Apple Silicon) | `gibraltar-code-macos-aarch64` |
| Windows x86_64 | `gibraltar-code-windows-x86_64.exe` |
| Windows WSL/WSL2 | `gibraltar-code-linux-x86_64` (use Linux binary) |

```bash
# Example: Linux x86_64
curl -L https://github.com/Gibraltar-ai/Gibraltar-Code/releases/latest/download/gibraltar-code-linux-x86_64 -o gibraltar-code
chmod +x gibraltar-code
sudo mv gibraltar-code /usr/local/bin/
```

### Build from Source

#### Linux

```bash
# Clone the repository
git clone https://github.com/Gibraltar-ai/Gibraltar-Code.git
cd Gibraltar-Code

# Run installation script
./scripts/install-linux.sh
```

**Manual build:**
```bash
# Install dependencies (Debian/Ubuntu)
sudo apt-get update
sudo apt-get install -y libdbus-1-dev pkg-config libssl-dev git

# Install Rust (if not installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Build and install
cargo build --release
sudo cp target/release/gibraltar-code /usr/local/bin/
```

#### macOS

```bash
# Clone the repository
git clone https://github.com/Gibraltar-ai/Gibraltar-Code.git
cd Gibraltar-Code

# Run installation script
./scripts/install-macos.sh
```

**Manual build:**
```bash
# Ensure Xcode Command Line Tools are installed
xcode-select --install

# Install Rust (if not installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Build and install
cargo build --release
sudo cp target/release/gibraltar-code /usr/local/bin/
```

#### Windows

```powershell
# Clone the repository
git clone https://github.com/Gibraltar-ai/Gibraltar-Code.git
cd Gibraltar-Code

# Run installation script (PowerShell as Administrator)
.\scripts\install-windows.ps1
```

**Manual build:**
1. Install [Rust](https://rustup.rs)
2. Install [Visual Studio Build Tools](https://visualstudio.microsoft.com/downloads/) with C++ workload
3. Build: `cargo build --release`
4. Copy `target\release\gibraltar-code.exe` to a directory in your PATH

#### WSL/WSL2

```bash
# Clone the repository
git clone https://github.com/Gibraltar-ai/Gibraltar-Code.git
cd Gibraltar-Code

# Run installation script
./scripts/install-wsl.sh
```

## Verification

After installation, verify it works:

```bash
gibraltar-code --version
# Output: gibraltar-code 0.2.0

gibraltar-code --help
# Shows all available commands
```

## First Project Setup

```bash
# Navigate to your project
cd my-project

# Initialize Gibraltar-Code
gibraltar-code init

# Register your session
gibraltar-code session register --name backend

# Check status
gibraltar-code session list
```

## Enterprise Features

Enterprise features require registration:

```bash
# Register for 7-day free trial
gibraltar-code enterprise register

# Check license status
gibraltar-code enterprise status
```

## Troubleshooting

### Linux: dbus-1 not found

```bash
# Debian/Ubuntu
sudo apt-get install libdbus-1-dev

# Fedora/RHEL
sudo dnf install dbus-devel

# Arch Linux
sudo pacman -S dbus
```

### macOS: linker errors

Ensure Xcode Command Line Tools are installed:
```bash
xcode-select --install
```

### Windows: MSVC not found

Install Visual Studio Build Tools with C++ workload from:
https://visualstudio.microsoft.com/downloads/

### Permission denied

```bash
# Make sure you have write access to /usr/local/bin
sudo chown -R $(whoami) /usr/local/bin

# Or install to user directory
cargo install --path . --root ~/.local
export PATH="$HOME/.local/bin:$PATH"
```

### Build fails with git2

The `git2` crate requires cmake and libgit2 on some systems:

```bash
# Debian/Ubuntu
sudo apt-get install cmake libgit2-dev

# macOS
brew install cmake libgit2

# Or use bundled libgit2
LIBGIT2_SYS_USE_PKG_CONFIG=0 cargo build --release
```

## Uninstallation

```bash
# Linux/macOS
sudo rm /usr/local/bin/gibraltar-code

# Windows (PowerShell)
Remove-Item "$env:LOCALAPPDATA\Gibraltar-Code" -Recurse

# Remove project data (optional)
rm -rf .gibraltar-code/
```

## Updating

```bash
# From source
git pull
cargo build --release
sudo cp target/release/gibraltar-code /usr/local/bin/

# Or download new binary from releases
```

## Support

- Issues: https://github.com/Gibraltar-ai/Gibraltar-Code/issues
- Documentation: https://gibraltar-code.readthedocs.io
