# ADR 0006: Storage tiers and TTL strategy

- Status: Accepted (Phase 0)
- Date: 2026-12-23

## Context

Policy state must be cheap, bounded, and safe under TTL expiry. VERIFY item: TTL/storage tier choices.

## Decision

Use `instance()` for small global config only; use `persistent()` for durable policy state; avoid `temporary()` for authorization-critical limits.

Storage layout (initial):
- `instance`: config/version/admin-smart-account address/paused flag (small fixed fields) and instance TTL bump.
- `persistent`: per-policy/per-agent budget bucket, velocity buckets, merchant allowlist entries, price-history ring metadata/entries, oracle config references.

TTL policy:
- On mutating paths (`install`, config updates, `enforce` state commits), extend relevant TTLs when near threshold (`extend_ttl` threshold/extend-to constants; exact values finalized in code, day-ledger math explicit).
- No reliance on TTL for security. Expired/missing policy state fails closed with explicit error (`NotInstalled`/`InvalidConfig`/state-missing error as designed).
- Keep entries fine-grained (per merchant/per signer key) to avoid contention and large footprint.

## Consequences

- Contract must treat missing persistent entries as deny, never default-allow.
- State size is bounded (fixed ring length, bounded merchant config).
- Tests must cover expiry/missing-state denial and TTL extension on active paths.

## Sources

- Soroban storage/TTL guidance. https://developers.stellar.org/docs/learn/fundamentals/contract-development/storage/persisting-data
- Stellar smart-contract resources/fees (TTL/rent model). https://developers.stellar.org/docs/learn/fundamentals/fees-resource-limits-metering
- Project skill: `.opencode/skills/stellar-smart-contracts/development.md` (storage types, TTL behavior, fail-safe on missing state).
