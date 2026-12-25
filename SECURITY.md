# Security Policy

## Status

Leash is pre-release, unaudited, and intended for Stellar testnet and small-value beta use only until the mainnet readiness gates in [WORKFLOW.md](WORKFLOW.md#mainnet-readiness-gates) are met.

## Reporting a vulnerability

Do not open a public GitHub issue for a security vulnerability.

Report privately by contacting the repository owner through GitHub (`@Sendi0011`) with:
- affected component and commit/tag,
- reproduction steps or proof of concept,
- impact assessment,
- any suggested mitigation.

If you need an encrypted channel, request one in the initial private contact.

## Scope

In scope:
- `contracts/leash-policy` and `crates/leash-core` authorization, budget, oracle, and state-transition logic.
- `contracts/leash-mock-oracle` only as test tooling (not a production oracle).
- `packages/leash-sdk`, `scripts/leash.ts`, and `apps/radar` when they could cause unsafe signing, secret exposure, or incorrect policy decisions.

Out of scope:
- vulnerabilities in third-party services (Stellar RPC/Horizon providers, Reflector, wallets, GitHub).
- social engineering, phishing, or compromised local machines.
- issues requiring physical access to an unlocked device.

## Disclosure

Please allow reasonable time for investigation and remediation before public disclosure. Fixes, mitigations, and residual risk will be documented in the repository.
