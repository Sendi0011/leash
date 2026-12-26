# ADR 0001: OpenZeppelin smart-account policy interface

- Status: Accepted (Phase 0)
- Date: 2026-12-23

## Context

Leash must attach spending controls to a Stellar smart account without inventing an incompatible policy interface. Architecture VERIFY item: exact OpenZeppelin smart-account policy interface and enforcement shape.

## Decision

Leash policy contracts will implement the OpenZeppelin `Policy` trait shape (Soroban), not a custom interface:

- `install(e, install_params, context_rule, smart_account)` stores/validates policy config for a `(smart_account, context_rule)` binding. Must be authorized by `smart_account`.
- `enforce(e, context, authenticated_signers, context_rule, smart_account)` is called during smart-account authorization. It performs validation and may mutate policy state. It must panic/error when policy conditions are not met. Must be authorized by `smart_account`.
- `enforce` rejects an empty `authenticated_signers` list (`UnauthorizedSigner`) and only accepts a transfer context where `from == smart_account` and `to != smart_account`.
- `uninstall(e, context_rule, smart_account)` cleans up policy state and must panic if not installed. Must be authorized by `smart_account`.

There is no `can_enforce` method in the OZ `Policy` trait. Read-only preflight is a Leash SDK/simulation concern (separate from OZ policy trait). Policy sharing is possible but Leash will use one policy instance/state namespace per smart account + context rule to avoid cross-tenant risk.

Leash will treat `enforce` as the on-chain gate: smart account authorization succeeds only when required signers/policies pass; policy rejection fails the authorization/transaction.

## Consequences

- Contract interface must match OZ trait argument ordering/types exactly when compiled against the pinned OZ `stellar-accounts` crate version selected in Phase 1.
- SDK cannot rely on an on-chain dry-run hook from OZ policy trait; it will use simulation (`simulateTransaction`) and mirror checks.
- Any policy that can pass with empty signers is unsafe; Leash policy rejects an empty `authenticated_signers` list with `UnauthorizedSigner` and validates the transfer context binds `from == smart_account`.

## Sources

- OpenZeppelin Stellar Contracts (v0.8.0 tag), `packages/accounts/src/policies/mod.rs` (`Policy` trait: `enforce`, `install`, `uninstall`; no `can_enforce`; auth and panic semantics). https://raw.githubusercontent.com/OpenZeppelin/stellar-contracts/v0.8.0/packages/accounts/src/policies/mod.rs
- OpenZeppelin Contracts for Stellar docs, Smart Accounts / Policies / Authorization Flow. https://docs.openzeppelin.com/stellar-contracts/accounts/smart-account
- OpenZeppelin spending limit policy implementation (reference policy behavior: enforces transfer contexts, stateful). https://raw.githubusercontent.com/OpenZeppelin/stellar-contracts/main/packages/accounts/src/policies/spending_limit.rs
