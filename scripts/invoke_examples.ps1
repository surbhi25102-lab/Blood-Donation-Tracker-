# PowerShell invocation examples for Blood Donation Smart Contract

# Load contract ID
if (Test-Path ".contract-id") {
    $contractId = Get-Content ".contract-id"
} else {
    Write-Host "❌ Contract ID not found. Deploy the contract first!" -ForegroundColor Red
    exit 1
}

$network = if ($env:NETWORK) { $env:NETWORK } else { "testnet" }

Write-Host "🩸 Blood Donation Smart Contract - Invocation Examples" -ForegroundColor Cyan
Write-Host "Contract ID: $contractId" -ForegroundColor Yellow
Write-Host "Network: $network" -ForegroundColor Yellow
Write-Host ""

# Example addresses (replace with real addresses)
$admin = "GADMIN123..."
$hospital1 = "GHOSP1ABC..."
$hospital2 = "GHOSP2XYZ..."

Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "1️⃣ Initialize Contract" -ForegroundColor Green
Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host @"
soroban contract invoke ``
  --id $contractId ``
  --network $network ``
  --source-account admin ``
  -- initialize ``
  --admin $admin
"@ -ForegroundColor White
Write-Host ""

Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "2️⃣ Authorize Hospital" -ForegroundColor Green
Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host @"
soroban contract invoke ``
  --id $contractId ``
  --network $network ``
  --source-account admin ``
  -- authorize_hospital ``
  --admin $admin ``
  --hospital $hospital1
"@ -ForegroundColor White
Write-Host ""

Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "3️⃣ Register Donation" -ForegroundColor Green
Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host @"
soroban contract invoke ``
  --id $contractId ``
  --network $network ``
  --source-account hospital1 ``
  -- register_donation ``
  --hospital $hospital1 ``
  --donation_id 0x0000000000000000000000000000000000000000000000000000000000000001 ``
  --donor_id 0x1111111111111111111111111111111111111111111111111111111111111111 ``
  --blood_group '{\"OPositive\":{}}' ``
  --collection_time 1700000000
"@ -ForegroundColor White
Write-Host ""

Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "4️⃣ Update Test Status" -ForegroundColor Green
Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host @"
soroban contract invoke ``
  --id $contractId ``
  --network $network ``
  --source-account hospital1 ``
  -- update_test_status ``
  --hospital $hospital1 ``
  --donation_id 0x0000000000000000000000000000000000000000000000000000000000000001 ``
  --test_status '{\"Passed\":{}}'
"@ -ForegroundColor White
Write-Host ""

Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "5️⃣ Update Storage" -ForegroundColor Green
Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host @"
soroban contract invoke ``
  --id $contractId ``
  --network $network ``
  --source-account hospital1 ``
  -- update_storage ``
  --hospital $hospital1 ``
  --donation_id 0x0000000000000000000000000000000000000000000000000000000000000001 ``
  --storage_location 'BloodBank-A-Rack-5' ``
  --temperature 4
"@ -ForegroundColor White
Write-Host ""

Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "6️⃣ Assign to Recipient" -ForegroundColor Green
Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host @"
soroban contract invoke ``
  --id $contractId ``
  --network $network ``
  --source-account hospital1 ``
  -- assign_to_recipient ``
  --hospital $hospital1 ``
  --donation_id 0x0000000000000000000000000000000000000000000000000000000000000001 ``
  --recipient_id 0x2222222222222222222222222222222222222222222222222222222222222222 ``
  --delivery_time 1700010000
"@ -ForegroundColor White
Write-Host ""

Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "7️⃣ Mark as Delivered" -ForegroundColor Green
Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host @"
soroban contract invoke ``
  --id $contractId ``
  --network $network ``
  --source-account hospital1 ``
  -- mark_delivered ``
  --hospital $hospital1 ``
  --donation_id 0x0000000000000000000000000000000000000000000000000000000000000001
"@ -ForegroundColor White
Write-Host ""

Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "8️⃣ Discard Blood Unit" -ForegroundColor Green
Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host @"
soroban contract invoke ``
  --id $contractId ``
  --network $network ``
  --source-account hospital1 ``
  -- discard_blood_unit ``
  --hospital $hospital1 ``
  --donation_id 0x0000000000000000000000000000000000000000000000000000000000000001 ``
  --reason 'Failed quality test'
"@ -ForegroundColor White
Write-Host ""

Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host "📖 Read Functions" -ForegroundColor Green
Write-Host "════════════════════════════════════════════════════════" -ForegroundColor Cyan
Write-Host ""
Write-Host "Get donation record:" -ForegroundColor Yellow
Write-Host @"
soroban contract invoke ``
  --id $contractId ``
  --network $network ``
  -- get_donation ``
  --donation_id 0x0000000000000000000000000000000000000000000000000000000000000001
"@ -ForegroundColor White
Write-Host ""

Write-Host "Get status:" -ForegroundColor Yellow
Write-Host @"
soroban contract invoke ``
  --id $contractId ``
  --network $network ``
  -- get_status ``
  --donation_id 0x0000000000000000000000000000000000000000000000000000000000000001
"@ -ForegroundColor White
Write-Host ""

Write-Host "Check if authorized:" -ForegroundColor Yellow
Write-Host @"
soroban contract invoke ``
  --id $contractId ``
  --network $network ``
  -- is_authorized ``
  --hospital $hospital1
"@ -ForegroundColor White
Write-Host ""

Write-Host "Get donation count:" -ForegroundColor Yellow
Write-Host @"
soroban contract invoke ``
  --id $contractId ``
  --network $network ``
  -- get_donation_count
"@ -ForegroundColor White
Write-Host ""

Write-Host "List donations:" -ForegroundColor Yellow
Write-Host @"
soroban contract invoke ``
  --id $contractId ``
  --network $network ``
  -- list_donations ``
  --start_index 0 ``
  --limit 10
"@ -ForegroundColor White
Write-Host ""
