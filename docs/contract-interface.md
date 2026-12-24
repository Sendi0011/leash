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

`NotInstalled`, `Paused`, `UnsupportedContext`, `AssetNotAllowed`, `MerchantNotAllowed`, `VelocityExceeded`, `ExceedsPerTxCap`, `PriceJump`, `BudgetExceeded`, `OracleStale`, `OracleDivergent`, `OracleUnavailable`, `InvalidConfig`, `Overflow`.

Numeric mapping is assigned in contract code and becomes public ABI once released.

## Events (versioned)

- `policy_installed` / `policy_uninstalled`
- `config_updated` (field/kind)
- `payment_enforced` `{ agent, merchant, token, amount, usd_value, budget_remaining }`

No success event is emitted on denied/reverted payment (ADR-0005).

## Evaluation order

As ARCHITECTURE.md 4.4: installed/not paused -> supported transfer context -> asset configured -> merchant allowlisted -> velocity -> USD conversion -> per-tx cap -> price-jump -> budget -> commit state + emit event. Fail closed on missing/expired/stale/ambiguous data.

`is_stable_usd = true` marks a `UsdPegged` asset: 1:1 USD conversion, no oracle or depeg check (`stable_depeg_bps` is reserved for a future depeg check). `is_stable_usd = false` marks an `OracleQuoted` asset and requires fresh, convergent SEP-40 `lastprice` data. The MVP price-jump guard compares the payment's USD amount against `price_jump_bps` above the previous accepted amount; a per-merchant ceiling and bounded history remain future work.
