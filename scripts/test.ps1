# PowerShell test script for Blood Donation Smart Contract

Write-Host "🧪 Running tests for Blood Donation Smart Contract..." -ForegroundColor Cyan

Set-Location (Split-Path -Parent $PSScriptRoot)

cargo test --package blood-donation

if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ All tests passed!" -ForegroundColor Green
} else {
    Write-Host "❌ Tests failed!" -ForegroundColor Red
    exit 1
}
