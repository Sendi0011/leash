# ADR 0002: Agent signer model and Protocol 27 delegated auth

- Status: Accepted (Phase 0)
- Date: 2026-12-23

## Context

Leash needs an agent key that can sign payments but never escape policy limits. VERIFY item: delegated authentication / agent signer model.

## Decision

Use an OpenZeppelin smart account as the owner-controlled account. Register the agent as a signer in a context rule scoped to token transfer/payment contexts required by x402/MPP flows, and attach Leash policy to that rule.

- Default signer type for hackathon demo: Ed25519 delegated signer (agent key signs Soroban auth entries; account transaction source can be a separate funded invoker as required by flow).
- Smart account authorization path evaluates the selected context rule: signers authenticate, then policies enforce constraints. Policy rejection denies authorization.
- Protocol 27 (CAP-71) delegated auth is relevant for modular smart-account signer delegation (`__check_auth` forwarding to delegate signers). Leash will not depend on CAP-71-specific internals for MVP policy enforcement; it depends on OZ smart-account context-rule + policy enforcement. CAP-71 support remains compatible if the selected OZ account implementation uses delegated signers.

For x402 specifically, client signs Soroban auth entries (not necessarily full tx envelope); facilitator/relayer may submit. This matches agent-as-signer (authorization) rather than agent-as-fee-payer.

## Consequences

- Policy must inspect Soroban `Context` for token transfer invocation and bind checks to smart account / expected asset / merchant / amount.
- Agent key compromise impact is bounded by policy (caps, budget, allowlist, velocity, pause/revoke).
- Owner keeps an admin context rule able to change/revoke rules/policies; demos must not remove final admin rule.

## Sources

- Stellar docs, Custom Accounts / Smart Account signers (context rules bind signers and scope). https://developers.stellar.org/docs/build/guides/contract-accounts/smart-accounts
- OpenZeppelin Smart Accounts docs (context rules, signers, policies; client computes auth digest). https://docs.openzeppelin.com/stellar-contracts/accounts/smart-account
- CAP-71 delegated auth example / Protocol 27 support (`soroban-sdk` v27+, delegates added to auth entry, re-simulate). https://developers.stellar.org/docs/build/smart-contracts/example-contracts/delegate-auth
- Stellar signing guide (C-account auth entries, source account pays fees; smart wallet/passkey example). https://developers.stellar.org/docs/build/guides/transactions/signing-soroban-invocations
