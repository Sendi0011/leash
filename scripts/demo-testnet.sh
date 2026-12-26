#!/usr/bin/env bash
set -euo pipefail

# One-command testnet demo for Leash.
# Headline scenarios (allow, over-budget, price-jump) use a UsdPegged asset and no oracle.
# Oracle-failure scenarios (stale, divergent, unavailable) use named testnet mock feeds.
# One OracleQuoted scenario uses the live Reflector CEX/DEX XLM/USD feed.
# Usage:
#   STELLAR_SOURCE_ACCOUNT=<funded-identity> ./scripts/demo-testnet.sh

: "${STELLAR_SOURCE_ACCOUNT:?set STELLAR_SOURCE_ACCOUNT to a funded Stellar CLI identity name}"
POLICY_ID="${LEASH_POLICY_CONTRACT_ID:-CBKPDI3DTIY3S4RHNUOTYQGVRD2Z675ITPBYWTZ2OMPAAYDFURX5OGOC}"
MOCK_A="${LEASH_MOCK_ORACLE_A:-CDS6M6OMT7POSSGKBL2KNOVK6FKMOHCAFTAMAYNRZKWRC4RF66DAAGGR}"
MOCK_B="${LEASH_MOCK_ORACLE_B:-CAXRI5IITHL33WXW5CQRLOAOSJD5MKGWY2BAQXEMA6BHGZSV5KHVNJV4}"
REFLECTOR="CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63"
LUSD="CAEOGPQJ4N6MA2WCMVHCGZFFKV2EOTL3AFLIP6JIYEBUTDQNRTM3OZWH"
XLM_SAC="CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC"
MERCHANT="GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF"
NETWORK="${STELLAR_NETWORK:-testnet}"
RPC_URL="${STELLAR_RPC_URL:-https://soroban-testnet.stellar.org}"
PASSPHRASE="${STELLAR_NETWORK_PASSPHRASE:-Test SDF Network ; September 2015}"
CLI="${STELLAR_CLI:-stellar}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

SMART_ACCOUNT="$("$CLI" keys public-key "$STELLAR_SOURCE_ACCOUNT")"
now_ts() { date -u +%s; }

TMPDIR_DEMO="$(mktemp -d)"
trap 'rm -rf "$TMPDIR_DEMO"' EXIT

cli_invoke() {
  local contract_id="$1"; shift
  local attempt out
  for attempt in 1 2 3 4 5; do
    out="$("$CLI" contract invoke \
      --contract-id "$contract_id" \
      --source-account "$STELLAR_SOURCE_ACCOUNT" \
      --network "$NETWORK" \
      --rpc-url "$RPC_URL" \
      --network-passphrase "$PASSPHRASE" \
      "$@" 2>&1)" && { printf '%s\n' "$out"; return 0; }
    if printf '%s\n' "$out" | grep -qE 'client error \((Connect|SendRequest)\)'; then
      sleep "$attempt"
      continue
    fi
    printf '%s\n' "$out"
    return 0
  done
  printf '%s\n' "$out"
  return 0
}

invoke() {
  cli_invoke "$POLICY_ID" "$@"
}

mock_invoke() {
  local id="$1"; shift
  cli_invoke "$id" "$@"
}

report() {
  local label="$1" out="$2" expected="$3" kind="$4"
  local hash event
  hash="$(printf '%s\n' "$out" | grep -oE 'explorer/testnet/tx/[a-f0-9]{64}' | tail -n 1 | cut -d/ -f4 || true)"
  event="$(printf '%s\n' "$out" | grep -E 'Event:|HostError' | tail -n 1 || true)"
  printf '%-26s %s\n' "$label" "$event"
  if [ -n "$hash" ]; then
    printf '  tx: %s\n' "$hash"
  fi
  if [ "$kind" = "ok" ]; then
    printf '%s\n' "$out" | grep -qE 'Success|Transaction submitted successfully!' || { printf '%s\n' "$out"; echo "FAILED: expected success for $label" >&2; exit 1; }
  else
    printf '%s\n' "$out" | grep -q "Error(Contract, #$expected)" || { printf '%s\n' "$out"; echo "FAILED: expected Contract #$expected for $label" >&2; exit 1; }
  fi
}

expect_ok() {
  local label="$1"; shift
  local out
  out="$("$@" 2>&1)" || true
  report "$label" "$out" "" "ok"
}

expect_denied() {
  local label="$1" expected="$2"; shift 2
  local out
  out="$("$@" 2>&1)" || true
  report "$label" "$out" "$expected" "denied"
}

write_params() {
  local path="$1" pegged="$2" per_tx="$3" budget="$4" price_jump="$5" sources_json="$6" decimals="$7" oracle_asset="$8"
  cat > "$path" <<EOF
{
  "paused": false,
  "per_tx_cap_usd": "$per_tx",
  "new_merchant_daily_cap_usd": "1000000",
  "daily_budget_usd": "$budget",
  "daily_budget_window_ledgers": 17280,
  "velocity_window_ledgers": 120,
  "velocity_max_txs": 10,
  "price_jump_bps": $price_jump,
  "stable_depeg_bps": 100,
  "max_oracle_age_ledgers": 100,
  "max_oracle_divergence_bps": 100,
  "oracle_sources": $sources_json,
  "assets": {
    "$LUSD": {
      "enabled": true,
      "is_stable_usd": $pegged,
      "token_decimals": 7,
      "oracle_decimals": $decimals,
      "oracle_asset": {"Other": "$oracle_asset"}
    }
  },
  "merchants": {
    "$MERCHANT": {"allowed": true, "is_new": false}
  }
}
EOF
}

write_rule() {
  local path="$1" id="$2"
  cat > "$path" <<EOF
{"id": $id, "context_type": "Default", "name": "demo", "signers": [], "signer_ids": [], "policies": [], "policy_ids": [], "valid_until": null}
EOF
}

write_context() {
  local path="$1" token="$2" amount="$3"
  cat > "$path" <<EOF
{"Contract": {"contract": {"address": "$token"}, "fn_name": {"symbol": "transfer"}, "args": [{"address": "$SMART_ACCOUNT"}, {"address": "$MERCHANT"}, {"i128": "$amount"}]}}
EOF
}

install_policy() {
  local id="$1" params="$2" rule="$3"
  expect_ok "install rule $id" invoke --send yes -- install \
    --smart_account "$SMART_ACCOUNT" \
    --install_params-file-path "$params" \
    --context_rule-file-path "$rule"
}

uninstall_policy() {
  local id="$1" rule="$2"
  expect_ok "uninstall rule $id" invoke --send yes -- uninstall \
    --smart_account "$SMART_ACCOUNT" \
    --context_rule-file-path "$rule"
}

enforce() {
  local label="$1" id="$2" token="$3" amount="$4" ctx="$5" rule="$6"
  write_context "$ctx" "$token" "$amount"
  expect_ok "$label" invoke --send yes -- enforce \
    --smart_account "$SMART_ACCOUNT" \
    --authenticated_signers "[{\"Delegated\":\"$SMART_ACCOUNT\"}]" \
    --context_rule-file-path "$rule" \
    --context-file-path "$ctx"
}

deny() {
  local label="$1" code="$2" id="$3" token="$4" amount="$5" ctx="$6" rule="$7"
  write_context "$ctx" "$token" "$amount"
  expect_denied "$label" "$code" invoke --send no -- enforce \
    --smart_account "$SMART_ACCOUNT" \
    --authenticated_signers "[{\"Delegated\":\"$SMART_ACCOUNT\"}]" \
    --context_rule-file-path "$rule" \
    --context-file-path "$ctx"
}

echo "Policy: $POLICY_ID  Smart account: $SMART_ACCOUNT"

for id in 10 20 30 35 40 50 60 70; do
  write_rule "$TMPDIR_DEMO/rule-$id.json" "$id"
done

expect_ok "mock A fresh" mock_invoke "$MOCK_A" --send yes -- set_price --price 100000000 --timestamp "$(now_ts)"
expect_ok "mock B divergent" mock_invoke "$MOCK_B" --send yes -- set_price --price 140000000 --timestamp "$(now_ts)"
expect_ok "mock A available" mock_invoke "$MOCK_A" --send yes -- set_unavailable --unavailable false

echo "--- Scenario 1/8: allow (UsdPegged, no oracle) ---"
write_params "$TMPDIR_DEMO/p10.json" true 100000000 200000000 500 "[]" 7 "LUSD"
install_policy 10 "$TMPDIR_DEMO/p10.json" "$TMPDIR_DEMO/rule-10.json"
enforce "allow 0.50 USD" 10 "$LUSD" 5000000 "$TMPDIR_DEMO/ctx.json" "$TMPDIR_DEMO/rule-10.json"
uninstall_policy 10 "$TMPDIR_DEMO/rule-10.json"

echo "--- Scenario 2/8: over-budget (UsdPegged, no oracle) ---"
write_params "$TMPDIR_DEMO/p20.json" true 10000000 10000000 10000 "[]" 7 "LUSD"
install_policy 20 "$TMPDIR_DEMO/p20.json" "$TMPDIR_DEMO/rule-20.json"
enforce "budget spend 0.60 USD" 20 "$LUSD" 6000000 "$TMPDIR_DEMO/ctx.json" "$TMPDIR_DEMO/rule-20.json"
deny "over-budget (expect #10)" 10 20 "$LUSD" 6000000 "$TMPDIR_DEMO/ctx.json" "$TMPDIR_DEMO/rule-20.json"
uninstall_policy 20 "$TMPDIR_DEMO/rule-20.json"

echo "--- Scenario 3/8: price-jump (UsdPegged, no oracle) ---"
write_params "$TMPDIR_DEMO/p30.json" true 100000000 500000000 500 "[]" 7 "LUSD"
install_policy 30 "$TMPDIR_DEMO/p30.json" "$TMPDIR_DEMO/rule-30.json"
enforce "baseline 0.50 USD" 30 "$LUSD" 5000000 "$TMPDIR_DEMO/ctx.json" "$TMPDIR_DEMO/rule-30.json"
deny "price-jump (expect #9)" 9 30 "$LUSD" 50000000 "$TMPDIR_DEMO/ctx.json" "$TMPDIR_DEMO/rule-30.json"
uninstall_policy 30 "$TMPDIR_DEMO/rule-30.json"


echo "--- Scenario 4/8: merchant not allowlisted (deny #6) ---"
write_params "$TMPDIR_DEMO/p35.json" true 10000000 20000000 500 "[]" 7 "LUSD"
install_policy 35 "$TMPDIR_DEMO/p35.json" "$TMPDIR_DEMO/rule-35.json"
write_context "$TMPDIR_DEMO/ctx-bad.json" "$LUSD" 5000000
python3 - "$TMPDIR_DEMO/ctx-bad.json" <<'PY2'
import json, sys
p = sys.argv[1]
d = json.load(open(p))
# Valid address, intentionally not allowlisted by the policy.
d['Contract']['args'][1] = {'address': 'GCKTYZ444O5X3X2AMFJC4QZ627GNJW3TKXVUH4WOC76XLZU3ITZXRH2N'}
open(p, 'w').write(json.dumps(d))
PY2
expect_denied "merchant not allowlisted (expect #6)" 6 invoke --send no -- enforce \
  --smart_account "$SMART_ACCOUNT" \
  --authenticated_signers "[{\"Delegated\":\"$SMART_ACCOUNT\"}]" \
  --context_rule-file-path "$TMPDIR_DEMO/rule-35.json" \
  --context-file-path "$TMPDIR_DEMO/ctx-bad.json"
uninstall_policy 35 "$TMPDIR_DEMO/rule-35.json"

echo "--- Scenario 5/8: oracle stale (named mock) ---"

expect_ok "mock A stale" mock_invoke "$MOCK_A" --send yes -- set_price --price 100000000 --timestamp "$(( $(now_ts) - 10000 ))"
write_params "$TMPDIR_DEMO/p40.json" false 100000000 200000000 10000 "[{\"contract\":\"$MOCK_A\",\"max_age_ledgers\":100}]" 8 "USDC"
install_policy 40 "$TMPDIR_DEMO/p40.json" "$TMPDIR_DEMO/rule-40.json"
deny "oracle stale (expect #11)" 11 40 "$LUSD" 5000000 "$TMPDIR_DEMO/ctx.json" "$TMPDIR_DEMO/rule-40.json"
uninstall_policy 40 "$TMPDIR_DEMO/rule-40.json"

echo "--- Scenario 6/8: oracle divergent (named mocks) ---"
expect_ok "mock A fresh" mock_invoke "$MOCK_A" --send yes -- set_price --price 100000000 --timestamp "$(now_ts)"
expect_ok "mock B divergent" mock_invoke "$MOCK_B" --send yes -- set_price --price 140000000 --timestamp "$(now_ts)"
write_params "$TMPDIR_DEMO/p50.json" false 100000000 200000000 10000 "[{\"contract\":\"$MOCK_A\",\"max_age_ledgers\":100},{\"contract\":\"$MOCK_B\",\"max_age_ledgers\":100}]" 8 "USDC"
install_policy 50 "$TMPDIR_DEMO/p50.json" "$TMPDIR_DEMO/rule-50.json"
deny "oracle divergent (expect #12)" 12 50 "$LUSD" 5000000 "$TMPDIR_DEMO/ctx.json" "$TMPDIR_DEMO/rule-50.json"
uninstall_policy 50 "$TMPDIR_DEMO/rule-50.json"

echo "--- Scenario 7/8: oracle unavailable (named mock) ---"
expect_ok "mock A unavailable" mock_invoke "$MOCK_A" --send yes -- set_unavailable --unavailable true
write_params "$TMPDIR_DEMO/p60.json" false 100000000 200000000 10000 "[{\"contract\":\"$MOCK_A\",\"max_age_ledgers\":100}]" 8 "USDC"
install_policy 60 "$TMPDIR_DEMO/p60.json" "$TMPDIR_DEMO/rule-60.json"
deny "oracle unavailable (expect #13)" 13 60 "$LUSD" 5000000 "$TMPDIR_DEMO/ctx.json" "$TMPDIR_DEMO/rule-60.json"
uninstall_policy 60 "$TMPDIR_DEMO/rule-60.json"
expect_ok "mock A available" mock_invoke "$MOCK_A" --send yes -- set_unavailable --unavailable false

echo "--- Scenario 8/8: live Reflector XLM/USD feed (OracleQuoted) ---"
python3 - "$TMPDIR_DEMO/p70.json" "$XLM_SAC" "$REFLECTOR" <<'PY'
import json, sys
path, token, reflector = sys.argv[1:4]
params = {
  "paused": False,
  "per_tx_cap_usd": "100000000",
  "new_merchant_daily_cap_usd": "1000000",
  "daily_budget_usd": "200000000",
  "daily_budget_window_ledgers": 17280,
  "velocity_window_ledgers": 120,
  "velocity_max_txs": 10,
  "price_jump_bps": 10000,
  "stable_depeg_bps": 100,
  "max_oracle_age_ledgers": 300,
  "max_oracle_divergence_bps": 100,
  "oracle_sources": [{"contract": reflector, "max_age_ledgers": 300}],
  "assets": {
    token: {
      "enabled": True,
      "is_stable_usd": False,
      "token_decimals": 7,
      "oracle_decimals": 14,
      "oracle_asset": {"Other": "XLM"},
    }
  },
  "merchants": {"GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF": {"allowed": True, "is_new": False}},
}
with open(path, "w") as f:
    json.dump(params, f)
PY
install_policy 70 "$TMPDIR_DEMO/p70.json" "$TMPDIR_DEMO/rule-70.json"
enforce "allow 1 XLM at live price" 70 "$XLM_SAC" 10000000 "$TMPDIR_DEMO/ctx.json" "$TMPDIR_DEMO/rule-70.json"
uninstall_policy 70 "$TMPDIR_DEMO/rule-70.json"

echo "Demo complete."
