# ADR 0009: Smart-account payment gating feasibility (timeboxed)

- Status: Accepted (timeboxed evaluation, 2026-12-27)
- Date: 2026-12-27

## Context

Group 3 requires real smart-account-gated token transfer evidence, or a precise fallback. The target integration is an OpenZeppelin smart account context rule that invokes `LeashPolicy::enforce` during authorization (ADR 0001/0002).

## OZ stellar-accounts compatibility (primary sources)

crates.io `stellar-accounts` versions/dependencies (fetched 2026-12-27 via crates.io API):

| stellar-accounts | soroban-sdk dependency | created |
|---|---|---|
| 0.8.0 (latest) | ^28.0.0 | 2026-10-20 |
| 0.7.3 | ^26.1.0 | 2026-10-20 |
| 0.7.2 | ^26.1.0 | 2026-06-09 |
| 0.7.1 | ^25.3.0 | 2026-04-10 |
| 0.7.0 | ^25.3.0 | 2026-04-03 |
| 0.6.0 | ^23.4.0 | 2026-01-21 |
| 0.5.0 | ^23.0.2 | 2025-10-28 |

Pinned project SDK is `soroban-sdk = "=30.0.0"` (`Cargo.toml`). crates.io shows `soroban-sdk` 30.0.0 published 2026-11-24 and 30.1.0 published 2026-12-18; no `stellar-accounts` release depends on 30.x.

Source: https://crates.io/api/v1/crates/stellar-accounts (repository https://github.com/OpenZeppelin/stellar-contracts), https://crates.io/api/v1/crates/stellar-accounts/{version}/dependencies, https://crates.io/api/v1/crates/soroban-sdk.

Decision: OZ `stellar-accounts` releases are not build-compatible with this repo's pinned `soroban-sdk 30.0.0` without a toolchain/SDK migration. SDK migration was out of timebox and risks ABI/build drift.

## Minimal custom account feasibility

Primary-source verification (Stellar docs):

- `__check_auth` may mutate account contract storage and is safe to use for stateful policy checks ("safe to write to the account contract storage from `__check_auth`..." / spend-limit example). https://developers.stellar.org/docs/build/smart-contracts/example-contracts/custom-account
- `__check_auth` is called by Soroban host during `require_auth` verification; it receives signature payload, signatures, and auth context. It should not call `require_auth` on its own contract address to avoid recursion. https://developers.stellar.org/docs/build/smart-contracts/example-contracts/custom-account
- Authorization framework allows contract-specific logic and cross-contract sub-calls in normal contract execution; docs do not state a blanket prohibition on contract invocation from `__check_auth`. However, calling a policy contract that itself calls `smart_account.require_auth()` would re-enter the same account authorization path and is unsafe for this design. https://developers.stellar.org/docs/learn/fundamentals/contract-development/authorization

Conclusion: a minimal custom account can verify an ed25519 agent signature and enforce local/context rules. Directly calling the current `LeashPolicy::enforce` from `__check_auth` is not safe as-is because `enforce` requires `smart_account.require_auth()`. A safe integration would need either an internal policy-check entrypoint that does not require auth (new ABI) or policy logic embedded in the account. Both require interface/contract changes and new testnet deployment + real token flow.

## Timebox outcome

Timebox reached before a real gated token transfer could be built and proven. No real smart-account-gated transfer was executed.

## Consequences

- README/docs must state only synthetic `enforce` proof (classic G account invoking policy directly).
- ABI/integration risk remains prominent (ADR 0001).
- Next step after timebox: add a no-auth internal check path or account-embedded policy path, then prove one real token transfer allow + one denied with decoded error on testnet.
