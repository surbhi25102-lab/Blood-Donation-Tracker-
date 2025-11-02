# 🩸 Blood Donation Tracking System - Soroban Smart Contract

A blockchain-based blood donation tracking system built on Stellar Soroban that ensures transparency, security, and immutability in the blood donation supply chain.

## 📋 Table of Contents

- [Overview](#overview)
- [Features](#features)
- [Architecture](#architecture)
- [Prerequisites](#prerequisites)
- [Installation](#installation)
- [Building](#building)
- [Testing](#testing)
- [Deployment](#deployment)
- [Usage](#usage)
- [Contract Functions](#contract-functions)
- [Data Structures](#data-structures)
- [Security](#security)
- [Events](#events)

## 🎯 Overview

This smart contract implements a complete blood donation lifecycle management system on the Stellar blockchain. It tracks every stage from donation collection to recipient delivery, ensuring data integrity, tamper-proof audit trails, and regulatory compliance.

### Key Benefits

- **Transparency**: Complete visibility of blood donation lifecycle
- **Immutability**: Tamper-proof records on blockchain
- **Traceability**: Track blood units from donor to recipient
- **Compliance**: Automated validation and audit logging
- **Security**: Role-based access control for hospitals and administrators

## ✨ Features

### Core Functionality

- ✅ **Donation Registration**: Record new blood donations with donor and hospital information
- ✅ **Test Status Management**: Track blood testing results (pending, passed, failed)
- ✅ **Storage Tracking**: Monitor storage location and temperature (with validation)
- ✅ **Recipient Assignment**: Link blood units to recipients
- ✅ **Status Flow Management**: Handle complete lifecycle (collected → tested → stored → dispatched → delivered)
- ✅ **Discard Tracking**: Record discarded units with reasons
- ✅ **Authorization System**: Admin-controlled hospital authorization
- ✅ **Audit Events**: Immutable event logs for all actions

### Safety Features

- 🌡️ **Temperature Validation**: Enforces safe storage range (2°C - 8°C)
- 🔒 **Access Control**: Only authorized hospitals can perform operations
- ✅ **Status Validation**: Prevents invalid state transitions
- 🛡️ **Input Validation**: Comprehensive checks on all operations

## 🏗️ Architecture

```
blood_donation/
├── src/
│   ├── lib.rs           # Main contract implementation
│   ├── types.rs         # Data structures and enums
│   ├── storage.rs       # Storage management
│   ├── events.rs        # Event definitions
│   └── test.rs          # Comprehensive test suite
├── Cargo.toml
└── README.md
```

### Data Flow

```
Register → Test → Store → Assign → Deliver
   ↓        ↓       ↓        ↓        ↓
Events logged at each stage
```

## 📦 Prerequisites

Before you begin, ensure you have the following installed:

### Required

1. **Rust** (1.74.0 or later)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Soroban CLI**
   ```bash
   cargo install --locked soroban-cli
   ```

3. **WASM Target**
   ```bash
   rustup target add wasm32-unknown-unknown
   ```

### Optional (for optimization)

4. **wasm-opt** (for WASM optimization)
   ```bash
   npm install -g wasm-opt
   ```
   Or install via Binaryen:
   - **macOS**: `brew install binaryen`
   - **Linux**: `sudo apt install binaryen` or download from [GitHub](https://github.com/WebAssembly/binaryen/releases)
   - **Windows**: Download from [GitHub releases](https://github.com/WebAssembly/binaryen/releases)

## 🚀 Installation

1. **Clone the repository**
   ```bash
   cd Bootcamp_project3
   ```

2. **Verify installation**
   ```bash
   cargo --version
   soroban --version
   rustc --version
   ```

## 🔨 Building

### Standard Build

**Windows (PowerShell):**
```powershell
.\scripts\build.ps1
```

**Linux/macOS:**
```bash
chmod +x scripts/build.sh
./scripts/build.sh
```

**Or manually:**
```bash
cargo build --target wasm32-unknown-unknown --release
```

Output: `target/wasm32-unknown-unknown/release/blood_donation.wasm`

### Optimized Build (Recommended for Production)

**Windows (PowerShell):**
```powershell
.\scripts\optimize.ps1
```

**Linux/macOS:**
```bash
chmod +x scripts/optimize.sh
./scripts/optimize.sh
```

This creates an optimized WASM file with reduced size for deployment.

## 🧪 Testing

Run the comprehensive test suite:

**Windows (PowerShell):**
```powershell
.\scripts\test.ps1
```

**Linux/macOS:**
```bash
chmod +x scripts/test.sh
./scripts/test.sh
```

**Or manually:**
```bash
cargo test --package blood-donation
```

### Test Coverage

The test suite includes:
- ✅ Contract initialization
- ✅ Hospital authorization/revocation
- ✅ Donation registration (success & failures)
- ✅ Test status updates
- ✅ Storage updates with temperature validation
- ✅ Recipient assignment flows
- ✅ Delivery tracking
- ✅ Discard operations
- ✅ Complete lifecycle scenarios
- ✅ Access control enforcement
- ✅ Edge cases and error handling

## 🌐 Deployment

### ✅ Live Deployment on Stellar Testnet

**Contract ID:** `CDETE55ROJDHEUOUIMDU6UC77VJ255TYIQL25PRN6OK5DZJXDVS5HJ7I`

**WASM Hash:** `7d374d00...ad787b01`

**Deployed:** November 2, 2025 at 12:59:21 UTC

🔗 **View on Stellar Expert:** [https://stellar.expert/explorer/testnet/contract/CDETE55ROJDHEUOUIMDU6UC77VJ255TYIQL25PRN6OK5DZJXDVS5HJ7I](https://stellar.expert/explorer/testnet/contract/CDETE55ROJDHEUOUIMDU6UC77VJ255TYIQL25PRN6OK5DZJXDVS5HJ7I)

![Stellar Expert Contract View](https://stellar.expert/explorer/testnet/contract/CDETE55ROJDHEUOUIMDU6UC77VJ255TYIQL25PRN6OK5DZJXDVS5HJ7I)

---

### Setup Stellar/Soroban Network

1. **Configure network** (Testnet or Futurenet)
   ```bash
   soroban network add testnet \
     --rpc-url https://soroban-testnet.stellar.org:443 \
     --network-passphrase "Test SDF Network ; September 2015"
   ```

2. **Create/Configure identity**
   ```bash
   soroban keys generate admin --network testnet
   soroban keys generate hospital1 --network testnet
   ```

3. **Fund accounts** (Testnet only)
   ```bash
   soroban keys fund admin --network testnet
   soroban keys fund hospital1 --network testnet
   ```

### Deploy Contract

**Windows (PowerShell):**
```powershell
$env:NETWORK = "testnet"
.\scripts\deploy.ps1
```

**Linux/macOS:**
```bash
export NETWORK=testnet
chmod +x scripts/deploy.sh
./scripts/deploy.sh
```

**Or manually (using soroban contract build + deploy):**
```powershell
# Build the contract
cd contracts/blood_donation
soroban contract build

# Deploy to testnet
soroban contract deploy `
  --wasm ../../target/wasm32v1-none/release/blood_donation.wasm `
  --source-account alice `
  --network testnet `
  --alias blood_donation
```

The contract ID will be saved to `.contract-id` for future use.

**Example Deployment Output:**
```
✅ Deployed!
CDETE55ROJDHEUOUIMDU6UC77VJ255TYIQL25PRN6OK5DZJXDVS5HJ7I
🔗 https://stellar.expert/explorer/testnet/contract/CDETE55ROJDHEUOUIMDU6UC77VJ255TYIQL25PRN6OK5DZJXDVS5HJ7I
```

## 📖 Usage

### Using the Deployed Contract

**Contract ID:** `CDETE55ROJDHEUOUIMDU6UC77VJ255TYIQL25PRN6OK5DZJXDVS5HJ7I`

Replace `<CONTRACT_ID>` in the examples below with the actual contract ID, or use the alias `blood_donation` if you deployed with `--alias`.

### Initialize Contract

```bash
soroban contract invoke \
  --id CDETE55ROJDHEUOUIMDU6UC77VJ255TYIQL25PRN6OK5DZJXDVS5HJ7I \
  --network testnet \
  --source-account alice \
  -- initialize \
  --admin $(soroban keys address alice)
```

**Or using alias:**
```bash
soroban contract invoke \
  --id blood_donation \
  --network testnet \
  --source-account alice \
  -- initialize \
  --admin $(soroban keys address alice)
```

### Authorize Hospital

```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  --source-account admin \
  -- authorize_hospital \
  --admin <ADMIN_ADDRESS> \
  --hospital <HOSPITAL_ADDRESS>
```

### Register Blood Donation

```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  --source-account hospital1 \
  -- register_donation \
  --hospital <HOSPITAL_ADDRESS> \
  --donation_id <32_BYTE_HEX_ID> \
  --donor_id <32_BYTE_HEX_ID> \
  --blood_group '{"OPositive":{}}' \
  --collection_time 1700000000
```

### Update Test Status

```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  --source-account hospital1 \
  -- update_test_status \
  --hospital <HOSPITAL_ADDRESS> \
  --donation_id <32_BYTE_HEX_ID> \
  --test_status '{"Passed":{}}'
```

### Update Storage

```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  --source-account hospital1 \
  -- update_storage \
  --hospital <HOSPITAL_ADDRESS> \
  --donation_id <32_BYTE_HEX_ID> \
  --storage_location "BloodBank-A-Rack-5" \
  --temperature 4
```

### Assign to Recipient

```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  --source-account hospital1 \
  -- assign_to_recipient \
  --hospital <HOSPITAL_ADDRESS> \
  --donation_id <32_BYTE_HEX_ID> \
  --recipient_id <32_BYTE_HEX_ID> \
  --delivery_time 1700010000
```

### Query Donation

```bash
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- get_donation \
  --donation_id <32_BYTE_HEX_ID>
```

For more examples, see:
- Windows: `.\scripts\invoke_examples.ps1`
- Linux/macOS: `./scripts/invoke_examples.sh`

## 🔧 Contract Functions

### Administrative Functions

| Function | Description | Access |
|----------|-------------|--------|
| `initialize` | Initialize contract with admin | Admin (first time only) |
| `authorize_hospital` | Authorize a hospital | Admin only |
| `revoke_hospital` | Revoke hospital authorization | Admin only |

### Write Functions (Hospital Only)

| Function | Description | Validation |
|----------|-------------|------------|
| `register_donation` | Register new blood donation | Unique donation ID |
| `update_test_status` | Update blood test results | Valid status |
| `update_storage` | Update storage location & temp | Temperature: 2°C - 8°C |
| `mark_ready_for_use` | Mark blood as ready | Test must pass |
| `assign_to_recipient` | Assign to recipient | Must be stored & tested |
| `mark_delivered` | Mark as delivered | Must be dispatched |
| `discard_blood_unit` | Discard with reason | Cannot discard delivered |

### Read Functions (Public)

| Function | Description | Returns |
|----------|-------------|---------|
| `get_donation` | Get full donation record | `DonationRecord` |
| `get_status` | Get current status | `DonationStatus` |
| `is_authorized` | Check hospital authorization | `bool` |
| `get_donation_count` | Get total donations | `u32` |
| `list_donations` | List donation IDs (paginated) | `Vec<BytesN<32>>` |
| `get_donations_batch` | Get multiple records | `Vec<DonationRecord>` |

## 📊 Data Structures

### DonationRecord

```rust
pub struct DonationRecord {
    pub donation_id: BytesN<32>,
    pub donor_id: BytesN<32>,
    pub blood_group: BloodGroup,
    pub hospital_id: Address,
    pub collection_time: u64,
    pub test_status: TestStatus,
    pub storage_location: String,
    pub storage_temp_celsius: i32,
    pub status: DonationStatus,
    pub has_recipient: bool,
    pub recipient_id: BytesN<32>,
    pub delivery_time: u64,
    pub discard_reason: Option<String>,
}
```

**Note:** The `has_recipient` flag indicates whether the blood unit has been assigned to a recipient. When `false`, `recipient_id` and `delivery_time` should be ignored.

### Enums

**BloodGroup:**
- `APositive`, `ANegative`, `BPositive`, `BNegative`
- `ABPositive`, `ABNegative`, `OPositive`, `ONegative`

**TestStatus:**
- `Pending`: Initial state
- `Passed`: Blood passed all tests
- `Failed`: Blood failed quality tests

**DonationStatus:**
- `Collected`: Initial registration
- `Tested`: Blood has been tested
- `Stored`: Blood in storage, ready for use
- `Dispatched`: Assigned and dispatched to recipient
- `Delivered`: Successfully delivered
- `Discarded`: Discarded with reason

## 🔐 Security

### Access Control

- **Admin**: Can authorize/revoke hospitals, initialize contract
- **Authorized Hospitals**: Can perform all donation-related operations
- **Public**: Can read donation records (transparency)

### Validation

1. **Temperature Validation**: Storage temp must be 2°C - 8°C
2. **Status Flow**: Enforces valid state transitions
3. **Authorization**: All write operations require authorization
4. **Duplicate Prevention**: Donation IDs must be unique
5. **Test Requirement**: Blood must pass tests before assignment

### Error Codes

| Code | Error | Description |
|------|-------|-------------|
| 1 | `AlreadyInitialized` | Contract already initialized |
| 2 | `NotInitialized` | Contract not initialized |
| 3 | `Unauthorized` | Caller not authorized |
| 4 | `DonationNotFound` | Donation ID doesn't exist |
| 5 | `DonationAlreadyExists` | Duplicate donation ID |
| 6 | `InvalidTemperature` | Temperature out of range |
| 7 | `InvalidStatus` | Invalid status transition |
| 8 | `TestNotPassed` | Test must pass first |
| 9 | `AlreadyAssigned` | Already assigned to recipient |
| 10 | `CannotDiscard` | Cannot discard in current state |

## 📡 Events

All operations emit events for audit trail:

| Event | Data | Emitted By |
|-------|------|------------|
| `donation_registered` | donation_id, donor_id, blood_group, hospital_id, collection_time | `register_donation` |
| `test_updated` | donation_id, old_status, new_status | `update_test_status` |
| `storage_updated` | donation_id, storage_location, temperature | `update_storage` |
| `status_changed` | donation_id, old_status, new_status | Various functions |
| `assigned_to_recipient` | donation_id, recipient_id, delivery_time | `assign_to_recipient` |
| `discarded` | donation_id, reason | `discard_blood_unit` |
| `hospital_authorized` | hospital_id | `authorize_hospital` |
| `hospital_revoked` | hospital_id | `revoke_hospital` |

## 🛠️ Development

### Project Structure

```
Bootcamp_project3/
├── contracts/
│   └── blood_donation/
│       ├── src/
│       │   ├── lib.rs          # Main contract
│       │   ├── types.rs        # Data structures
│       │   ├── storage.rs      # Storage layer
│       │   ├── events.rs       # Event definitions
│       │   └── test.rs         # Tests
│       └── Cargo.toml
├── scripts/
│   ├── build.sh / build.ps1
│   ├── test.sh / test.ps1
│   ├── optimize.sh / optimize.ps1
│   ├── deploy.sh / deploy.ps1
│   └── invoke_examples.sh / invoke_examples.ps1
├── Cargo.toml
└── README.md
```

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_register_donation_success

# Run with output
cargo test -- --nocapture
```

## 📝 License

This project is for educational purposes as part of a blockchain bootcamp project.

## 🤝 Contributing

This is a bootcamp project. Contributions, suggestions, and improvements are welcome!

## 📞 Support

For issues or questions:
1. Check the test suite for usage examples
2. Review the invocation examples in `scripts/`
3. Consult Soroban documentation: https://soroban.stellar.org/

## 🎓 Educational Value

This project demonstrates:
- Smart contract development with Rust
- Soroban SDK usage
- Blockchain data structures
- Access control patterns
- Event logging and audit trails
- Storage management
- Comprehensive testing
- Real-world use case implementation

---

Built with ❤️ using Rust and Soroban (Stellar Blockchain)
