#!/bin/bash
# Deploy Blood Donation Smart Contract to Stellar Network

# Configuration
NETWORK="${NETWORK:-testnet}"  # Default to testnet, can be overridden
WASM_FILE="target/wasm32-unknown-unknown/release/blood_donation_optimized.wasm"

echo "🚀 Deploying Blood Donation Smart Contract to $NETWORK..."

# Check if soroban CLI is installed
if ! command -v soroban &> /dev/null; then
    echo "❌ Soroban CLI not found!"
    echo "Install it with: cargo install --locked soroban-cli"
    exit 1
fi

# Check if WASM file exists
if [ ! -f "$WASM_FILE" ]; then
    echo "⚠️ Optimized WASM not found. Using standard build..."
    WASM_FILE="target/wasm32-unknown-unknown/release/blood_donation.wasm"
    
    if [ ! -f "$WASM_FILE" ]; then
        echo "❌ WASM file not found. Run build.sh first!"
        exit 1
    fi
fi

# Deploy contract
echo "📤 Deploying contract..."
CONTRACT_ID=$(soroban contract deploy \
    --wasm "$WASM_FILE" \
    --network "$NETWORK" \
    --source-account default)

if [ $? -eq 0 ]; then
    echo "✅ Contract deployed successfully!"
    echo "📝 Contract ID: $CONTRACT_ID"
    echo ""
    echo "Save this Contract ID for future interactions!"
    
    # Save contract ID to file
    echo "$CONTRACT_ID" > .contract-id
    echo "💾 Contract ID saved to .contract-id"
else
    echo "❌ Deployment failed!"
    exit 1
fi

echo ""
echo "Next steps:"
echo "1. Initialize the contract with an admin address"
echo "2. Authorize hospitals"
echo "3. Start registering donations"
echo ""
echo "See invoke_examples.sh for usage examples"
