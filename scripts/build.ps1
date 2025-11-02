# PowerShell Build script for Blood Donation Smart Contract

Write-Host "🔨 Building Blood Donation Smart Contract..." -ForegroundColor Cyan

# Build the contract
cargo build --target wasm32-unknown-unknown --release

# Check if build was successful
if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ Build successful!" -ForegroundColor Green
    Write-Host "📦 WASM file location: target/wasm32-unknown-unknown/release/blood_donation.wasm" -ForegroundColor Yellow
} else {
    Write-Host "❌ Build failed!" -ForegroundColor Red
    exit 1
}
