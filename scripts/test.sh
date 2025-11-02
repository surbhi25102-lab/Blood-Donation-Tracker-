#!/bin/bash
# Run all tests for Blood Donation Smart Contract

echo "🧪 Running tests for Blood Donation Smart Contract..."

cd "$(dirname "$0")/.."

cargo test --package blood-donation

if [ $? -eq 0 ]; then
    echo "✅ All tests passed!"
else
    echo "❌ Tests failed!"
    exit 1
fi
