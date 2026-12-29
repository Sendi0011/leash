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

Built and deployed `contracts/leash-smart-account` (`CA3SA44GKZ2UMBDHUG2ZIE4KE24FWB5EJZWVF2PEHEPDIJZULGGJ53WZ`, WASM `e56b89bea234f4a7dfea0d841e55a4fa794e0f5fd62d95123792883c5e4ee9e0`) with an ed25519 `Signer` and account-local per-authorization `SpendLimit` (10,000,000 stroops) enforced from `auth_contexts` in `__check_auth`, without calling `LeashPolicy::enforce`. Note: source now rejects `spend_limit <= 0` (`InvalidConfig`) and is covered by a unit test; the deployed instance predates that source change and was not redeployed. The contract stores no spend history: it sums transfer amounts inside one authorization and compares to the limit, so separate transfers under the limit each pass. It has no recipient allowlist, no token allowlist, and counts raw token units regardless of which token contract is called. Real native XLM SAC transfer evidence on testnet: funded 30,000,000 stroops (`4a422c1e148de5ae69cf9868f6aee8db8d4a7ff63b3db29ee57ce1dfbd47b684`), allowed 5,000,000 stroops `66a0e772ca83eceba526e3b7bf0aa54b2462153695e0d99777c8843089647d25` (SUCCESS, ledger 6466979); denied 10,000,001 stroops `16b7ed0a4f662f9e66551e97a10f0a6f9613de05ec185b6d9bafdc79164617b8` (FAILED, ledger 6467313, diagnostic `Error(Auth, InvalidAction)`); post-transfer balance 25,000,000 stroops unchanged by the denial. `scripts/smart-account-demo.ts` (`pnpm demo:smart-account`) reproduces an allowed and denied transfer end-to-end: fund `1dd5443a936fa3c846388130d2fb6af73f67f2e9c810a889980d1396db536d48`, allow `f2208b830fe1d91f60f62329cf97309341a7547eed85924995104b08ab048abb` (SUCCESS), deny `ca2a2beef5d7343b06c61cc594bf2ed9834b2a1a191ec7d0345bbf194e6fa75c` (FAILED with `Error(Contract, #5)` in diagnostic events and top-level `Error(Auth, invalid_action)`), `final_balance=25000000`; full log: `docs/evidence/smart-account-demo.log`. JS auth signing uses `authorizeEntry` (or `authorizeInvocation`) with raw `ScVal.scvBytes(kp.sign(payload))`, `simulateTransaction` with `authMode: "record_allow_nonroot"` plus extra CPU instructions for the denied path, and resimulation; the SDK's classic `KeypairSigner` auth-map encoding is rejected by the custom account.

## Consequences

- README/docs distinguish synthetic `enforce` proof (classic G account), account-local `__check_auth` per-authorization spend-limit gating (real token transfer, no spend history, no recipient/token allowlist, raw token units), and the still-unproven full `LeashPolicy::enforce` path.
- ABI/integration risk remains prominent (ADR 0001). In the observed testnet denials, the host's top-level error is `Error(Auth, InvalidAction)` while `Error(Contract, #5)` (`AccountError::SpendLimitExceeded`) appears in diagnostic events rather than as the transaction result code.
- Next step: add a no-auth internal policy-check path or account-embedded Leash policy, then prove real allow + deny with decoded `LeashError` codes on testnet.
