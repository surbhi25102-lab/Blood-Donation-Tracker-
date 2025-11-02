#!/bin/bash
# Build script for Blood Donation Smart Contract

echo "🔨 Building Blood Donation Smart Contract..."

# Build the contract
cargo build --target wasm32-unknown-unknown --release

# Check if build was successful
if [ $? -eq 0 ]; then
    echo "✅ Build successful!"
    echo "📦 WASM file location: target/wasm32-unknown-unknown/release/blood_donation.wasm"
else
    echo "❌ Build failed!"
    exit 1
fi
