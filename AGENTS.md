# AGENTS.md

Guidance for anyone, human or automated, working in this repository. Read [README.md](README.md), [ARCHITECTURE.md](ARCHITECTURE.md), and [WORKFLOW.md](WORKFLOW.md) first.

## Project

Leash is an on-chain spending-policy layer for AI agents on Stellar. A Soroban policy contract enforces limits on what an agent signer can pay; the target integration is a smart account that calls `enforce` during authorization.

## Pinned versions

- Stellar network: Protocol 30 "Bell" (testnet and mainnet)
- Stellar CLI 30.0.1
- Soroban Rust SDK 30.0.0
- JavaScript SDK 17.4.0, Node 22.12 or later
- Current versions: https://developers.stellar.org/docs/networks/software-versions

Do not rely on remembered API shapes. Soroban and its libraries changed several times in 2026. Confirm against current documentation, and cite the source in code comments or an ADR when behavior depends on it.

## Commands

Filled in as the toolchain lands. Keep this section accurate.

```bash
# Contracts
cargo fmt --all -- --check && cargo clippy -p leash-core -p leash-policy -p leash-mock-oracle --all-targets -- -D warnings
cargo test -p leash-core -p leash-policy -p leash-mock-oracle
stellar contract build

# TypeScript (Node 22.12+)
pnpm install --frozen-lockfile
pnpm test:sdk
pnpm demo

# Demo (testnet)
stellar keys generate leash --fund --network testnet
STELLAR_SOURCE_ACCOUNT=leash ./scripts/smoke-testnet.sh
STELLAR_SOURCE_ACCOUNT=leash ./scripts/demo-testnet.sh
LEASH_SECRET_KEY="$(stellar keys secret leash -q)" pnpm demo:client
LEASH_SECRET_KEY="$(stellar keys secret <smart-account-signer-identity> -q)" pnpm demo:smart-account
```

## Tooling

- Raven MCP (`stellar-raven`, https://raven.stellar.org/mcp) and the official Stellar Skills (`.opencode/skills/`, from `stellar/stellar-dev-skill`) are configured in this project. Consult them before writing Soroban code.
- `https://developers.stellar.org/llms.txt` is loaded as an OpenCode instruction source.

## Conventions

- Rust: `no_std` for contracts, no `unwrap` or `expect` outside tests, checked arithmetic only, no floating point, explicit error enums, small functions.
- TypeScript: strict mode, no `any`, validate all external input at the boundary.
- Comments explain why, never what. No commented-out code.
- Names are plain and specific. No decorative emoji in code, docs, or commits.
- Error codes and event layouts are public interfaces. Changing them requires an ADR and a doc update.

## Rules

- Testnet only unless the mainnet readiness gates in WORKFLOW.md are met.
- Never commit secrets. Never print secret keys or seed phrases.
- Tests ship with the code they cover. Do not add tests that cannot fail.
- Do not mock silently. Any mock is named as such in code and listed in the README under Known limitations.
- Commits follow WORKFLOW.md. Do not add co-author trailers or tool attribution to commits, code, or docs.
- If documentation cannot confirm an assumption, record it as a risk and stop to ask rather than guessing.

## How to run (for reviewers)

Verified on testnet with Rust 1.95.0, Stellar CLI 30.0.1, Node 22.23.2, and pnpm 9.15.9:

```bash
corepack enable
cp .env.example .env
pnpm install --frozen-lockfile

stellar keys generate leash --fund --network testnet

pnpm demo
pnpm test:sdk
cargo test -p leash-core -p leash-policy -p leash-mock-oracle
STELLAR_SOURCE_ACCOUNT=leash ./scripts/deploy-testnet.sh
STELLAR_SOURCE_ACCOUNT=leash ./scripts/smoke-testnet.sh
STELLAR_SOURCE_ACCOUNT=leash ./scripts/demo-testnet.sh
LEASH_SECRET_KEY="$(stellar keys secret leash -q)" pnpm demo:client
LEASH_SECRET_KEY="$(stellar keys secret <smart-account-signer-identity> -q)" pnpm demo:smart-account
```

Expected output: `pnpm demo` prints `allowed: true` (`usdValue: "9004500"`) and `reason: "OracleDivergent"`; `smoke-testnet.sh` prints `Smoke test passed.`; `demo-testnet.sh` prints 8 scenarios and `Demo complete.`; `demo:client` prints install tx, enforce tx, `configured assets: 1`, and uninstall tx. `demo:smart-account` requires the secret key matching the deployed smart account's configured signer (or `LEASH_SMART_ACCOUNT_ID` for an account deployed with that signer) and prints `spend_limit=10000000`, one allowed tx (`status=SUCCESS`), one denied tx (`status=FAILED`, `Error(Contract, #5)` and `Error(Auth, invalid_action)`), and `final_balance=25000000`. Full logs: [docs/evidence/](docs/evidence/).
