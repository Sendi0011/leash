# ADR 0007: Reuse vs replace OZ spending-limit policy

- Status: Accepted (Phase 0)
- Date: 2026-12-23

## Context

OpenZeppelin has spending-limit/threshold policies for smart accounts. VERIFY item: can Smart Account Kit existing spending-limit policy be extended or replaced?

## Decision

Do not extend OZ `SpendingLimitPolicy` in-place for Leash MVP; implement a Leash-specific policy contract implementing OZ `Policy`.

Reasons:
- OZ spending-limit tracks total amount over a rolling window for `transfer` contexts; it does not provide USD conversion, oracle median/staleness/divergence checks, merchant allowlist, per-merchant caps/new-merchant cap, price-jump history guard, velocity buckets, or asset depeg/oracle config required by Leash.
- Leash requires explicit fail-closed reason codes for each guard. Reusing OZ policy would hide or conflate reasons.
- OZ policy is a good reference for safe patterns (context-rule binding, signer checks, stateful enforce, TTL/entry handling) and may be used alongside Leash policy in future compositions.

Possible future composition: OZ simple-threshold/spending-limit for coarse controls + Leash policy for merchant/USD/oracle safety. MVP uses Leash policy as the enforcement source of truth.

## Consequences

- More contract code/tests, but matches product requirements and auditability.
- Must maintain OZ `Policy` compatibility (`install/enforce/uninstall` signatures/semantics).
- README/Known limitations must state relationship to OZ policies.

## Sources

- OZ spending-limit policy source (rolling window transfer cap only). https://raw.githubusercontent.com/OpenZeppelin/stellar-contracts/main/packages/accounts/src/policies/spending_limit.rs
- OZ policies overview (Policy trait lifecycle). https://raw.githubusercontent.com/OpenZeppelin/stellar-contracts/v0.8.0/packages/accounts/src/policies/mod.rs
- Architecture requirements (`ARCHITECTURE.md`) for USD/oracle/merchant/price-jump/velocity/reason codes.
