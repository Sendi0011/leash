# Contract Interface (Phase 0 freeze)

Status: draft-freeze for Phase 1 implementation. Changes require ADR + doc update.

## Policy contract (OZ-compatible)

Implements OpenZeppelin `Policy` trait semantics (ADR-0001):
- `install(e, install_params, context_rule, smart_account)`
- `enforce(e, context, authenticated_signers, context_rule, smart_account)`
- `uninstall(e, context_rule, smart_account)`

Owner/admin operations (only smart account):
- `set_paused(paused: bool)`
- `set_asset(token, config)`
- `set_merchant(merchant, config)`
- `set_budget(config)`
- `set_velocity(config)`
- `set_oracle(config)`
- `set_limits(config)` (per-tx/new-merchant/price-jump)

Read-only:
- `get_config()`
- `get_state(agent_or_context_key)` (budget/velocity/history summaries)
- `can_enforce(context, amount_hint?)` optional Leash view for SDK preflight parity; not part of OZ trait.

## Error codes (stable)

`NotInstalled`, `Paused`, `UnsupportedContext`, `AssetNotAllowed`, `MerchantNotAllowed`, `VelocityExceeded`, `ExceedsPerTxCap`, `PriceJump`, `BudgetExceeded`, `OracleStale`, `OracleDivergent`, `OracleUnavailable`, `InvalidConfig`, `Overflow`.

Numeric mapping is assigned in contract code and becomes public ABI once released.

## Events (versioned)

- `policy_installed` / `policy_uninstalled`
- `config_updated` (field/kind)
- `payment_enforced` `{ agent, merchant, token, amount, usd_value, budget_remaining }`

No success event is emitted on denied/reverted payment (ADR-0005).

## Evaluation order

As ARCHITECTURE.md 4.4: installed/not paused -> supported transfer context -> asset configured -> merchant allowlisted -> velocity -> USD conversion/oracle guard -> per-tx cap -> price-jump -> budget -> commit state + emit event. Fail closed on missing/expired/stale/ambiguous data.
