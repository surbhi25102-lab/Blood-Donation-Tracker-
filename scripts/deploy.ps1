# PowerShell Deploy script for Blood Donation Smart Contract

# Configuration
$env:NETWORK = if ($env:NETWORK) { $env:NETWORK } else { "testnet" }
$wasmFile = "target\wasm32-unknown-unknown\release\blood_donation_optimized.wasm"

Write-Host "🚀 Deploying Blood Donation Smart Contract to $($env:NETWORK)..." -ForegroundColor Cyan

# Check if soroban CLI is installed
if (-Not (Get-Command soroban -ErrorAction SilentlyContinue)) {
    Write-Host "❌ Soroban CLI not found!" -ForegroundColor Red
    Write-Host "Install it with: cargo install --locked soroban-cli" -ForegroundColor Yellow
    exit 1
}

# Check if WASM file exists
if (-Not (Test-Path $wasmFile)) {
    Write-Host "⚠️ Optimized WASM not found. Using standard build..." -ForegroundColor Yellow
    $wasmFile = "target\wasm32-unknown-unknown\release\blood_donation.wasm"
    
    if (-Not (Test-Path $wasmFile)) {
        Write-Host "❌ WASM file not found. Run build.ps1 first!" -ForegroundColor Red
        exit 1
    }
}

# Deploy contract
Write-Host "📤 Deploying contract..." -ForegroundColor Cyan
$contractId = soroban contract deploy --wasm $wasmFile --network $env:NETWORK --source-account default

if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ Contract deployed successfully!" -ForegroundColor Green
    Write-Host "📝 Contract ID: $contractId" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "Save this Contract ID for future interactions!" -ForegroundColor Cyan
    
    # Save contract ID to file
    $contractId | Out-File -FilePath ".contract-id" -NoNewline
    Write-Host "💾 Contract ID saved to .contract-id" -ForegroundColor Green
} else {
    Write-Host "❌ Deployment failed!" -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "Next steps:" -ForegroundColor Cyan
Write-Host "1. Initialize the contract with an admin address" -ForegroundColor White
Write-Host "2. Authorize hospitals" -ForegroundColor White
Write-Host "3. Start registering donations" -ForegroundColor White
Write-Host ""
Write-Host "See invoke_examples.ps1 for usage examples" -ForegroundColor Yellow
