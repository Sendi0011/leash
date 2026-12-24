#!/usr/bin/env bash
set -euo pipefail

# Deploys Leash policy contract to Stellar testnet.
# Requires: stellar CLI 30.x, funded testnet identity (name), no secrets committed.
# Usage:
#   STELLAR_SOURCE_ACCOUNT=<funded-identity> ./scripts/deploy-testnet.sh

: "${STELLAR_SOURCE_ACCOUNT:?set STELLAR_SOURCE_ACCOUNT to a funded Stellar CLI identity name}"
CLI="${STELLAR_CLI:-stellar}"
NETWORK="${STELLAR_NETWORK:-testnet}"
RPC_URL="${STELLAR_RPC_URL:-https://soroban-testnet.stellar.org}"
PASSPHRASE="${STELLAR_NETWORK_PASSPHRASE:-Test SDF Network ; September 2015}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

"$CLI" contract build --manifest-path contracts/leash-policy/Cargo.toml

WASM="target/wasm32v1-none/release/leash_policy.wasm"
test -f "$WASM"

echo "Deploying $WASM to $NETWORK..."
CONTRACT_ID=$("$CLI" contract deploy \
  --wasm "$WASM" \
  --source-account "$STELLAR_SOURCE_ACCOUNT" \
  --network "$NETWORK" \
  --rpc-url "$RPC_URL" \
  --network-passphrase "$PASSPHRASE")

echo "LEASH_POLICY_CONTRACT_ID=$CONTRACT_ID"
