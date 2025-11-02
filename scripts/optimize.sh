#!/bin/bash
# Optimize WASM for deployment

echo "⚙️ Optimizing WASM for deployment..."

# Install wasm-opt if not available
if ! command -v wasm-opt &> /dev/null; then
    echo "⚠️ wasm-opt not found. Install it with:"
    echo "   npm install -g wasm-opt"
    echo "   or via binaryen package"
    exit 1
fi

WASM_FILE="target/wasm32-unknown-unknown/release/blood_donation.wasm"
OPTIMIZED_FILE="target/wasm32-unknown-unknown/release/blood_donation_optimized.wasm"

# Check if WASM file exists
if [ ! -f "$WASM_FILE" ]; then
    echo "❌ WASM file not found. Run build.sh first!"
    exit 1
fi

# Optimize
wasm-opt -Oz "$WASM_FILE" -o "$OPTIMIZED_FILE"

echo "✅ Optimization complete!"
echo "📦 Optimized WASM: $OPTIMIZED_FILE"

# Show file sizes
echo ""
echo "File sizes:"
ls -lh "$WASM_FILE" "$OPTIMIZED_FILE" | awk '{print $9, $5}'
