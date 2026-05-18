#!/usr/bin/env bash
# Usage: ./scripts/invoke.sh [testnet|mainnet] <function> [args...]
# Example: ./scripts/invoke.sh testnet get_contact_fee_bps
set -euo pipefail

NETWORK="${1:-testnet}"
FUNC="${2:?Usage: invoke.sh <network> <function> [args...]}"
shift 2

ID_FILE=".soroban/contract-ids/$NETWORK.txt"
if [[ ! -f "$ID_FILE" ]]; then
  echo "❌ No contract ID found for $NETWORK. Run scripts/deploy.sh first."
  exit 1
fi

CONTRACT_ID=$(cat "$ID_FILE")

stellar contract invoke \
  --id "$CONTRACT_ID" \
  --source deployer \
  --network "$NETWORK" \
  -- "$FUNC" "$@"
