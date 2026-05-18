#!/usr/bin/env bash
# Usage: ./scripts/deploy.sh [testnet|mainnet]
set -euo pipefail

NETWORK="${1:-testnet}"
WASM="target/wasm32-unknown-unknown/release/scouts_hive.wasm"
OPTIMIZED="target/wasm32-unknown-unknown/release/scouts_hive.optimized.wasm"

echo "▶ Building contract..."
stellar contract build

echo "▶ Optimizing WASM..."
stellar contract optimize --wasm "$WASM"

echo "▶ Deploying to $NETWORK..."
CONTRACT_ID=$(stellar contract deploy \
  --wasm "$OPTIMIZED" \
  --source deployer \
  --network "$NETWORK")

echo "✅ Deployed: $CONTRACT_ID"

# Persist contract ID for local tooling
mkdir -p .soroban/contract-ids
echo "$CONTRACT_ID" > ".soroban/contract-ids/$NETWORK.txt"
echo "   Saved to .soroban/contract-ids/$NETWORK.txt"
