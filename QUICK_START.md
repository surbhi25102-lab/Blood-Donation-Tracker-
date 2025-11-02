# 🚀 Quick Start Guide - Blood Donation Smart Contract

## ⚡ 5-Minute Setup

### 1. Install Prerequisites

```powershell
# Install Rust (if not installed)
# Visit: https://rustup.rs/

# Add WASM target
rustup target add wasm32-unknown-unknown

# Install Soroban CLI
cargo install --locked soroban-cli
```

### 2. Build the Contract

```powershell
cd "c:\Users\BISWAJIT DAS\Desktop\Bootcamp_project3"
.\scripts\build.ps1
```

### 3. Run Tests

```powershell
.\scripts\test.ps1
```

Expected output: `test result: ok. 21 passed; 0 failed`

### 4. Deploy (Optional - requires Stellar account)

```powershell
# Configure testnet
soroban network add testnet `
  --rpc-url https://soroban-testnet.stellar.org:443 `
  --network-passphrase "Test SDF Network ; September 2015"

# Create and fund account
soroban keys generate admin --network testnet
soroban keys fund admin --network testnet

# Deploy
$env:NETWORK = "testnet"
.\scripts\deploy.ps1
```

## 📋 Common Commands

### Building
```powershell
# Standard build
cargo build --target wasm32-unknown-unknown --release

# Or use script
.\scripts\build.ps1
```

### Testing
```powershell
# Run all tests
cargo test --package blood-donation

# Or use script
.\scripts\test.ps1

# Run specific test
cargo test test_register_donation_success
```

### Optimization (Optional)
```powershell
# Requires wasm-opt: npm install -g wasm-opt
.\scripts\optimize.ps1
```

## 🎯 Contract Workflow

```
1. Admin initializes contract
   └─> initialize(admin_address)

2. Admin authorizes hospitals
   └─> authorize_hospital(admin, hospital_address)

3. Hospital registers donation
   └─> register_donation(hospital, donation_id, donor_id, blood_group, time)

4. Hospital updates test status
   └─> update_test_status(hospital, donation_id, "Passed")

5. Hospital updates storage
   └─> update_storage(hospital, donation_id, location, temperature)

6. Hospital assigns to recipient
   └─> assign_to_recipient(hospital, donation_id, recipient_id, delivery_time)

7. Hospital marks as delivered
   └─> mark_delivered(hospital, donation_id)
```

## 🔍 Example Invocations

See complete examples in:
- `scripts\invoke_examples.ps1` (Windows)
- `scripts\invoke_examples.sh` (Linux/macOS)

### Initialize Contract
```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  --source-account admin \
  -- initialize \
  --admin <ADMIN_ADDRESS>
```

### Register Donation
```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  --source-account hospital1 \
  -- register_donation \
  --hospital <HOSPITAL_ADDRESS> \
  --donation_id 0x0000000000000000000000000000000000000000000000000000000000000001 \
  --donor_id 0x1111111111111111111111111111111111111111111111111111111111111111 \
  --blood_group '{"OPositive":{}}' \
  --collection_time 1700000000
```

### Query Donation
```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- get_donation \
  --donation_id 0x0000000000000000000000000000000000000000000000000000000000000001
```

## 🩸 Blood Group Format

Use these formats when registering donations:

- `'{"APositive":{}}'`
- `'{"ANegative":{}}'`
- `'{"BPositive":{}}'`
- `'{"BNegative":{}}'`
- `'{"ABPositive":{}}'`
- `'{"ABNegative":{}}'`
- `'{"OPositive":{}}'`
- `'{"ONegative":{}}'`

## 🌡️ Temperature Rules

**Valid Range:** 2°C to 8°C

Any temperature outside this range will be **rejected** by the contract.

## 📊 Status Flow

```
Collected → Tested → Stored → Dispatched → Delivered
                              ↓
                          Discarded
```

## ❗ Common Issues

### Issue: "soroban: command not found"
**Solution:** Install Soroban CLI
```powershell
cargo install --locked soroban-cli
```

### Issue: "error: linker `rust-lld` not found"
**Solution:** Add WASM target
```powershell
rustup target add wasm32-unknown-unknown
```

### Issue: "failed to connect to network"
**Solution:** Check network configuration
```powershell
soroban network ls
```

### Issue: Temperature validation fails
**Solution:** Ensure temperature is between 2 and 8 (inclusive)

## 📁 File Locations

- **Contract Source:** `contracts/blood_donation/src/lib.rs`
- **Tests:** `contracts/blood_donation/src/test.rs`
- **Types:** `contracts/blood_donation/src/types.rs`
- **Built WASM:** `target/wasm32-unknown-unknown/release/blood_donation.wasm`
- **Contract ID:** `.contract-id` (after deployment)

## 🔗 Useful Links

- **Soroban Docs:** https://soroban.stellar.org/docs
- **Soroban Examples:** https://soroban.stellar.org/docs/examples
- **Stellar Discord:** https://discord.gg/stellar
- **Stellar Laboratory:** https://laboratory.stellar.org/

## 💡 Tips

1. **Always run tests** before deploying
2. **Use testnet first** to validate everything works
3. **Save contract ID** after deployment (stored in `.contract-id`)
4. **Check event logs** for audit trail
5. **Use batch functions** for efficiency when querying multiple records

## 📞 Need Help?

1. Check the full **README.md** for detailed documentation
2. Review **PROJECT_SUMMARY.md** for project overview
3. Examine the **tests** in `src/test.rs` for usage patterns
4. Consult **invoke_examples** scripts for command syntax

---

**Happy Coding! 🚀🩸**
