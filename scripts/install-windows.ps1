# Gibraltar-Code Installation Script for Windows
# Run in PowerShell as Administrator

Write-Host "=== Gibraltar-Code Installation for Windows ===" -ForegroundColor Cyan

# Check for Rust
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "Rust not found. Please install from https://rustup.rs" -ForegroundColor Yellow
    Write-Host "After installing Rust, run this script again." -ForegroundColor Yellow
    Start-Process "https://rustup.rs"
    exit 1
}

# Build from source
Write-Host "Building Gibraltar-Code..." -ForegroundColor Green
cargo build --release

# Create installation directory
$installDir = "$env:LOCALAPPDATA\Gibraltar-Code\bin"
if (-not (Test-Path $installDir)) {
    New-Item -ItemType Directory -Path $installDir -Force | Out-Null
}

# Copy binary
Write-Host "Installing to $installDir..." -ForegroundColor Green
Copy-Item "target\release\gibraltar-code.exe" "$installDir\gibraltar-code.exe" -Force

# Add to PATH if not already present
$currentPath = [Environment]::GetEnvironmentVariable("PATH", "User")
if ($currentPath -notlike "*$installDir*") {
    [Environment]::SetEnvironmentVariable("PATH", "$currentPath;$installDir", "User")
    Write-Host "Added to PATH. Please restart your terminal." -ForegroundColor Yellow
}

Write-Host ""
Write-Host "=== Installation Complete ===" -ForegroundColor Cyan
Write-Host "Run 'gibraltar-code --help' to get started" -ForegroundColor Green
Write-Host "Run 'gibraltar-code init' in your project directory" -ForegroundColor Green
