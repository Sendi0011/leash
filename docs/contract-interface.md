# Contract Interface (Phase 0 freeze)

Status: draft-freeze for Phase 1 implementation. Changes require ADR + doc update.

## Policy contract (OZ-compatible)

Implements OpenZeppelin `Policy` trait semantics (ADR-0001):
- `install(e, install_params, context_rule, smart_account)`
- `enforce(e, context, authenticated_signers, context_rule, smart_account)`
- `uninstall(e, context_rule, smart_account)`

Owner/admin operations (only smart account, MVP):
- `set_paused(context_rule_id, paused, smart_account)`
- `set_asset(context_rule_id, token, config, smart_account)`
- `set_merchant(context_rule_id, merchant, config, smart_account)`
- `set_limits(context_rule_id, per_tx_cap_usd, new_merchant_daily_cap_usd, daily_budget_usd, smart_account)`
- `set_velocity(context_rule_id, velocity_window_ledgers, velocity_max_txs, smart_account)`
- `set_oracle(context_rule_id, oracle_sources, max_oracle_age_ledgers, max_oracle_divergence_bps, stable_depeg_bps, smart_account)`

Read-only:
- `get_config(smart_account, context_rule_id)`
- `get_state(smart_account, context_rule_id)`

## Error codes (stable)

`NotInstalled`, `AlreadyInstalled`, `Paused`, `UnsupportedContext`, `AssetNotAllowed`, `MerchantNotAllowed`, `VelocityExceeded`, `ExceedsPerTxCap`, `PriceJump`, `BudgetExceeded`, `OracleStale`, `OracleDivergent`, `OracleUnavailable`, `InvalidConfig`, `Overflow`, `UnauthorizedSigner`.

Numeric mapping is assigned in contract code (`contracts/leash-policy/src/errors.rs`) and is public ABI once released.

## Events (versioned)

- `policy_installed` / `policy_uninstalled`
- `config_updated` (field/kind)
- `payment_enforced` `{ agent, merchant, token, amount, usd_value, budget_remaining }`

No success event is emitted on denied/reverted payment (ADR-0005).

## Enforcement

- `enforce` requires smart-account auth (`smart_account.require_auth()`).
- `enforce` rejects an empty `authenticated_signers` list with `UnauthorizedSigner`.
- `enforce` accepts only `Context::Contract` calls to `transfer(from,to,amount)` where `from == smart_account` and `to != smart_account`.

## Evaluation order

As ARCHITECTURE.md 4.4: installed/not paused -> signer present -> supported transfer context -> asset configured -> merchant allowlisted -> velocity -> USD conversion -> per-tx cap -> price-jump -> budget -> commit state + emit event. Fail closed on missing/expired/stale/ambiguous data.

`is_stable_usd = true` marks a `UsdPegged` asset: 1:1 USD conversion, no oracle or depeg check (`stable_depeg_bps` is reserved for a future depeg check). `is_stable_usd = false` marks an `OracleQuoted` asset and requires fresh, convergent SEP-40 `lastprice` data.

`new_merchant_daily_cap_usd` is the configured per-transaction USD cap applied when `MerchantConfig.is_new` is true (legacy field name kept for ABI compatibility).

The MVP price-jump guard is a global baseline check (per policy state, not per merchant): after the first accepted payment, a payment is denied when `usd_value > baseline_usd_value * (10000 + price_jump_bps) / 10000`; the baseline is then set to the accepted payment's USD amount. It is not a per-merchant ceiling and not a bounded moving window; both remain future work.
