#!/usr/bin/env bash
# Generates TypeScript bindings and writes them to the Frontend repo.
# Usage: ./scripts/gen-bindings.sh [testnet|mainnet]
set -euo pipefail

NETWORK="${1:-testnet}"
ID_FILE=".soroban/contract-ids/$NETWORK.txt"

if [[ ! -f "$ID_FILE" ]]; then
  echo "❌ No contract ID for $NETWORK. Run scripts/deploy.sh first."
  exit 1
fi

CONTRACT_ID=$(cat "$ID_FILE")
OUT_DIR="../Scouts-Hive-Frontend/src/contracts/scouts-hive"

echo "▶ Generating TypeScript bindings → $OUT_DIR"
stellar contract bindings typescript \
  --contract-id "$CONTRACT_ID" \
  --network "$NETWORK" \
  --output-dir "$OUT_DIR"

echo "✅ Bindings written to $OUT_DIR"
