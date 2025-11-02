# PowerShell Optimize WASM script

Write-Host "⚙️ Optimizing WASM for deployment..." -ForegroundColor Cyan

$wasmFile = "target\wasm32-unknown-unknown\release\blood_donation.wasm"
$optimizedFile = "target\wasm32-unknown-unknown\release\blood_donation_optimized.wasm"

# Check if WASM file exists
if (-Not (Test-Path $wasmFile)) {
    Write-Host "❌ WASM file not found. Run build.ps1 first!" -ForegroundColor Red
    exit 1
}

# Check if wasm-opt is available
if (-Not (Get-Command wasm-opt -ErrorAction SilentlyContinue)) {
    Write-Host "⚠️ wasm-opt not found. Install it with:" -ForegroundColor Yellow
    Write-Host "   npm install -g wasm-opt" -ForegroundColor Yellow
    Write-Host "   or via binaryen package" -ForegroundColor Yellow
    exit 1
}

# Optimize
wasm-opt -Oz $wasmFile -o $optimizedFile

if ($LASTEXITCODE -eq 0) {
    Write-Host "✅ Optimization complete!" -ForegroundColor Green
    Write-Host "📦 Optimized WASM: $optimizedFile" -ForegroundColor Yellow
    
    # Show file sizes
    Write-Host "`nFile sizes:" -ForegroundColor Cyan
    Get-Item $wasmFile, $optimizedFile | Format-Table Name, @{Label="Size (KB)"; Expression={[math]::Round($_.Length/1KB, 2)}}
} else {
    Write-Host "❌ Optimization failed!" -ForegroundColor Red
    exit 1
}
