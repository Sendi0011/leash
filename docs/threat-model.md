# Threat Model (MVP)

Status: pre-release draft for testnet/beta. Last reviewed: 2026-12-27.

## Assets

- Smart-account funds and token balances controlled by Leash policy.
- Policy config/state (caps, allowlists, budget/velocity windows, oracle settings).
- Owner/operator keys used for deployment and demo scripts.
- Event/report data used by Radar and CLI.

## Trust boundaries

- On-chain: smart account invokes `leash-policy`; policy reads oracle contracts. The deployed `contracts/leash-smart-account` gates real native XLM transfers via ed25519 signature verification and an account-local per-authorization `SpendLimit` in `__check_auth` (no spend history, no recipient/token allowlist, raw token units), without calling `leash-policy` (ADR 0009).
- Off-chain: CLI/SDK/Radar call Soroban RPC and parse responses.
- Operator boundary: local shell holds testnet identity secrets; repo must not.

## Main threats and mitigations

| Threat | Mitigation | Residual risk |
|---|---|---|
| Agent overspend / prompt-injected payment | On-chain per-tx cap, daily budget, velocity, allowlist, pause/revoke | Policy only enforces configured context/rules; misconfiguration can over-permit. |
| Bad/stale/divergent oracle price | Median-of-sources, staleness max-age, divergence bps checks, fail-closed errors | Freshness uses ledger-age approximation (ADR-0004); single live source in demo. |
| Price spike / merchant bait-and-switch | Global USD baseline price-jump guard, per-tx cap, and daily budget | MVP ratchet allows a merchant to raise price by up to `price_jump_bps` per accepted payment (bounded by per-tx cap and budget); not per-merchant and not bounded history. |
| Unauthorized admin/config change | No policy admin/upgrade key; smart account is authority | Full `LeashPolicy::enforce` gating through smart-account `__check_auth` is not end-to-end yet (ADR 0009); deployed smart account enforces only an account-local per-authorization spend limit (no spend history). |
| Replay/state corruption | Contract state keyed by smart account + context rule; checked arithmetic | No formal audit; fuzz/property coverage is limited. |
| Secret leakage | `.env.example` names only; scripts use local Stellar identities; no key printing | Operator can still leak keys outside repo controls. |
| Malicious/compromised dependency | Pinned toolchain/SDK versions; CI; dependency audit command documented; `pnpm.overrides` pins axios | Transitive deps can still change; keep audit in CI/review. |
| RPC tampering / stale reads | On-chain enforcement is authoritative; CLI/Radar treat RPC as untrusted input | Off-chain views can be incomplete due to RPC retention/outages. |
| Denial/event blind spots | Contract emits policy events; Radar auto-ingests failed invoke-host-function txs touching the contract from RPC (best-effort latest ~50-ledger window); manual `denials.json` still supported | Denied txs revert with no contract event; failed-tx scan is retention-limited and `InvokeHostFunctionResult` XDR has no contract-error arm (`code: null`). |

## Operational controls

- Run only on testnet unless WORKFLOW mainnet gates are met.
- Keep value caps small for any beta.
- Pause/revoke via smart-account policy controls on incident.
- Verify deployment IDs and tx hashes before trusting a demo.

## Open items

- Expand cargo-fuzz/property targets to full policy/state transitions (core math target added).
- Decode contract error codes from failed transactions (host XDR lacks a contract-error arm); capture diagnostics from `getTransaction` where available.
- Keep dependency audit green (axios override currently applied).
- Complete external review/audit before non-beta mainnet.
