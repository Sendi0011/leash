# AGENTS.md

Guidance for anyone, human or automated, working in this repository. Read [README.md](README.md), [ARCHITECTURE.md](ARCHITECTURE.md), and [WORKFLOW.md](WORKFLOW.md) first.

## Project

Leash is an on-chain spending-policy layer for AI agents on Stellar. A Soroban policy contract attached to a smart account enforces limits on what an agent signer can pay.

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

# TypeScript (Node 22+)
pnpm install
npm run test:sdk

# Demo (testnet)
stellar keys generate leash --fund --network testnet
STELLAR_SOURCE_ACCOUNT=leash ./scripts/demo-testnet.sh
LEASH_SECRET_KEY="$(stellar keys secret leash -q)" npm run demo:client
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

Updated at each release. Target: clone, install, copy `.env.example`, run `pnpm demo`. See the README quickstart.
