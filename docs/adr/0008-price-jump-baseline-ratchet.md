# ADR 0008: MVP price-jump guard is a baseline ratchet

- Status: Accepted (MVP)
- Date: 2026-12-26

## Context

ARCHITECTURE described a per-merchant ceiling and bounded price history. The implemented MVP guard tracks one global baseline USD value per policy state.

## Decision

- Keep the MVP guard as a global baseline ratchet (`state.baseline_usd_value`) to avoid ABI/storage expansion before testnet redeploy.
- Deny when `usd_value > baseline_usd_value * (10000 + price_jump_bps) / 10000` after a baseline exists.
- Set baseline to the accepted payment's USD value on each accepted payment (the baseline ratchets up by up to `price_jump_bps` per accepted payment).
- Enforce order is velocity, per-tx cap, then price-jump, then budget. A denied price-jump does not advance the baseline; an accepted payment does.
- Do not claim per-merchant ceiling or bounded history.

## Consequences

- Protection is weaker than the target design (cross-merchant payments can ratchet baseline upward).
- Interface remains ABI-compatible with the deployed testnet contract.
- Future work: add per-merchant ceiling/history with an explicit interface change, ADR, migration/redeploy, and tests.

## Sources

- `contracts/leash-policy/src/lib.rs` (`check_price_jump`)
- `docs/contract-interface.md`
