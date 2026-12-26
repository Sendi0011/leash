#!/usr/bin/env bash
set -euo pipefail

# Testnet lifecycle smoke test for the deployed Leash policy contract.
# Uses the source identity's classic G account as smart_account and calls enforce
# with a synthetic transfer context; this is not a full smart-account payment flow.
# Usage:
#   STELLAR_SOURCE_ACCOUNT=<funded-identity> ./scripts/smoke-testnet.sh

: "${STELLAR_SOURCE_ACCOUNT:?set STELLAR_SOURCE_ACCOUNT to a funded Stellar CLI identity name}"
CONTRACT_ID="${LEASH_POLICY_CONTRACT_ID:-CBKPDI3DTIY3S4RHNUOTYQGVRD2Z675ITPBYWTZ2OMPAAYDFURX5OGOC}"
NETWORK="${STELLAR_NETWORK:-testnet}"
RPC_URL="${STELLAR_RPC_URL:-https://soroban-testnet.stellar.org}"
PASSPHRASE="${STELLAR_NETWORK_PASSPHRASE:-Test SDF Network ; September 2015}"
RULE_ID="${LEASH_CONTEXT_RULE_ID:-1}"
CLI="${STELLAR_CLI:-stellar}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

SMART_ACCOUNT="$("$CLI" keys public-key "$STELLAR_SOURCE_ACCOUNT")"

invoke() {
  "$CLI" contract invoke \
    --contract-id "$CONTRACT_ID" \
    --source-account "$STELLAR_SOURCE_ACCOUNT" \
    --network "$NETWORK" \
    --rpc-url "$RPC_URL" \
    --network-passphrase "$PASSPHRASE" \
    "$@"
}

PARAMS="$(mktemp)"
RULE="$(mktemp)"
CONTEXT="$(mktemp)"
trap 'rm -f "$PARAMS" "$RULE" "$CONTEXT"' EXIT

cat > "$PARAMS" <<'EOF'
{
  "paused": false,
  "per_tx_cap_usd": "10000000",
  "new_merchant_daily_cap_usd": "1000000",
  "daily_budget_usd": "20000000",
  "daily_budget_window_ledgers": 17280,
  "velocity_window_ledgers": 120,
  "velocity_max_txs": 5,
  "price_jump_bps": 500,
  "stable_depeg_bps": 100,
  "max_oracle_age_ledgers": 100,
  "max_oracle_divergence_bps": 100,
  "oracle_sources": [],
  "assets": {},
  "merchants": {}
}
EOF

cat > "$RULE" <<EOF
{
  "id": $RULE_ID,
  "context_type": "Default",
  "name": "smoke",
  "signers": [],
  "signer_ids": [],
  "policies": [],
  "policy_ids": [],
  "valid_until": null
}
EOF

cat > "$CONTEXT" <<EOF
{"Contract": {"contract": {"address": "$SMART_ACCOUNT"}, "fn_name": {"symbol": "transfer"}, "args": [{"address": "$SMART_ACCOUNT"}, {"address": "$SMART_ACCOUNT"}, {"i128": "1000000"}]}}
EOF

echo "== install =="
invoke --send yes -- install \
  --smart_account "$SMART_ACCOUNT" \
  --install_params-file-path "$PARAMS" \
  --context_rule-file-path "$RULE"

echo "== get_config =="
invoke -- get_config --smart_account "$SMART_ACCOUNT" --context_rule_id "$RULE_ID"

echo "== get_state =="
invoke -- get_state --smart_account "$SMART_ACCOUNT" --context_rule_id "$RULE_ID"

echo "== set_paused(true) =="
invoke --send yes -- set_paused --context_rule_id "$RULE_ID" --paused true --smart_account "$SMART_ACCOUNT"

echo "== enforce while paused (expect Contract #3 Paused) =="
if invoke --send no -- enforce \
  --smart_account "$SMART_ACCOUNT" \
  --authenticated_signers "[{\"Delegated\":\"$SMART_ACCOUNT\"}]" \
  --context_rule-file-path "$RULE" \
  --context-file-path "$CONTEXT"; then
  echo "expected enforce to fail while paused" >&2
  exit 1
fi

echo "== set_paused(false) =="
invoke --send yes -- set_paused --context_rule_id "$RULE_ID" --paused false --smart_account "$SMART_ACCOUNT"

echo "== set_limits =="
invoke --send yes -- set_limits \
  --context_rule_id "$RULE_ID" \
  --per_tx_cap_usd 5000000 \
  --new_merchant_daily_cap_usd 500000 \
  --daily_budget_usd 15000000 \
  --smart_account "$SMART_ACCOUNT"

echo "== get_config after set_limits =="
invoke -- get_config --smart_account "$SMART_ACCOUNT" --context_rule_id "$RULE_ID"

echo "== uninstall =="
invoke --send yes -- uninstall --smart_account "$SMART_ACCOUNT" --context_rule-file-path "$RULE"

echo "== get_config after uninstall (expect Contract #1 NotInstalled) =="
if invoke -- get_config --smart_account "$SMART_ACCOUNT" --context_rule_id "$RULE_ID"; then
  echo "expected get_config to fail after uninstall" >&2
  exit 1
fi

echo "Smoke test passed."
