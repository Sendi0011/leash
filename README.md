# Leash

On-chain spending policy for AI agents on Stellar.

Leash lets a person or organization give an AI agent permission to pay for things (x402 and MPP endpoints, API calls, services) without handing it a key that can drain the account. The limits are enforced by a Soroban policy contract attached to a smart account. They hold even if the agent is compromised, prompt-injected, or simply wrong.

> **Status: pre-release.** Leash is under active development and runs on testnet. Nothing here has been audited. The [status table](#project-status) is the source of truth for what works today.

## The problem

Agents that can pay are useful, and an agent holding a funded key is a liability. Today the choices are poor:

- Give the agent a hot key and hope it behaves.
- Approve every payment by hand and lose the point of automation.
- Enforce limits in application code the agent itself can bypass or be tricked out of.

A prompt-injected agent that is told "this API now costs 500 USDC" will pay it unless something outside the agent says no.

## How Leash works

The owner holds a smart account. The agent is registered as a restricted signer on that account, scoped to token transfers, and governed by a Leash policy contract. Every payment the agent signs is evaluated by the policy before the account authorizes it.

```
 Owner ──configures──▶ Smart Account ◀──delegated, scoped signer── Agent
                            │
                            │ every authorization is checked by
                            ▼
                       Leash Policy ──reads──▶ Oracles (price + staleness checks)
                            │
                            ├─ allow ──▶ transfer executes, event emitted
                            └─ deny  ──▶ transaction fails with a reason code
```

### What the policy enforces

| Rule | Behavior |
|---|---|
| Per-transaction cap | No single payment above a USD limit. |
| Budget | Fixed-window USD budget (MVP). Window/amount configured on policy; spend resets on window rollover. |
| Merchant allowlist | Payments only to approved recipients. New merchants start with a low cap. |
| Price-jump guard | Rejects a USD amount sharply above the previous accepted amount (MVP single baseline). |
| Velocity | Limits payment count over a fixed ledger window. |
| Oracle safety | `OracleQuoted` assets use a median of independent feeds; stale, divergent, or missing prices deny the payment. `UsdPegged` assets convert 1:1 with no oracle. |
| Revocation | The owner can pause or remove the agent immediately. |

Budgets are denominated in USD. The agent can pay in USDC, EURC, or USDT0 and the policy converts safely.

## Components

- **`contracts/`**: Soroban policy contract and oracle-guard library (Rust).
- **`packages/sdk`**: TypeScript client: policy setup, pre-flight checks, payment flow.
- **`packages/cli`**: Stellar CLI plugin for paying x402 and MPP endpoints under a policy.
- **`packages/mcp`**: MCP server so any agent can pay through Leash.
- **`apps/radar`**: indexer and public dashboard for agent payments and denials on Stellar, plus the owner console (limits, revoke).
- **`apps/demo`**: scripted scenarios that exercise the full path.

See [ARCHITECTURE.md](ARCHITECTURE.md) for the design and [WORKFLOW.md](WORKFLOW.md) for how the project is built and released.

## Project status

| Area | Status |
|---|---|
| Policy contract: caps, allowlist, pause/revoke | In progress (local tests + testnet lifecycle smoke) |
| Oracle guard (median, staleness, divergence) | In progress (local tests passing) |
| Price-jump guard and velocity limits | In progress (local tests passing) |
| Testnet deployment | Working |
| SDK (preflight) | In progress (local tests passing) |
| Demo scenarios | Planned |
| Radar indexer and dashboard | Planned |
| CLI plugin / MCP server | Planned |
| Mainnet canary deployment | Planned (gated, see [Mainnet](#mainnet)) |
| External audit | Not started |

Statuses move to "Working" only when the behavior is covered by tests and reproducible from this repository. Mocked components are listed in [Known limitations](#known-limitations).

## Deployments

| Network | Contract | ID |
|---|---|---|
| Testnet | Leash policy | `CAJIUBRIAOKATWVP252UPKM4N7KPUZRPHR4RPBZMALOZIRVH5XZKWIVS` |

Reproduce the lifecycle smoke test against that contract with:
`STELLAR_SOURCE_ACCOUNT=deployer ./scripts/smoke-testnet.sh`
It installs a policy, reads `get_config`/`get_state`, checks `set_paused`/`set_limits`, verifies `enforce` denies while paused (`Contract #3`), and uninstalls. The deploy transaction is `6eaa7689945ef183b1054c25128432d4ee452dd35aa91b530f239eecea5550d0`.

Example transaction hashes for each demo scenario are listed in [`apps/demo/README.md`](apps/demo/README.md) once available.

## Quickstart

Commands verified today (testnet). Node/pnpm and the SDK demo are not wired to on-chain scenarios yet.

```bash
# Prerequisites: Rust (rust-toolchain.toml), Stellar CLI 30.0.1, funded local identity
cargo test -p leash-core -p leash-policy
STELLAR_SOURCE_ACCOUNT=deployer ./scripts/deploy-testnet.sh
STELLAR_SOURCE_ACCOUNT=deployer ./scripts/smoke-testnet.sh
```

The smoke script installs a policy, reads config/state, exercises admin setters, checks that `enforce` denies while paused, and uninstalls.

## Security

- Leash is unaudited. The smart-account client kits it builds on have not completed a public audit either. Use testnet, or mainnet at small value with the caps described below.
- The policy has no admin key and no upgrade authority. The only party who can change a policy is the owning smart account.
- The threat model and the remaining open risks are in [ARCHITECTURE.md](ARCHITECTURE.md#threat-model).
- To report a vulnerability, see [SECURITY.md](SECURITY.md).

## Mainnet

Mainnet use follows explicit gates: full test and fuzz suite, a documented threat model, an external review, and a canary period with hard value caps. The checklist lives in [WORKFLOW.md](WORKFLOW.md#mainnet-readiness-gates). Until the audit gate is cleared, mainnet deployments are labeled beta and capped.

## Known limitations

- Denied payments revert on-chain and emit no contract event. Radar identifies them from failed transactions and from SDK pre-flight reports, and labels the source of each.
- Oracle coverage depends on which feeds exist for an asset on the target network.
- Testnet lifecycle smoke (`scripts/smoke-testnet.sh`) uses the source identity's classic G account as `smart_account` and calls `enforce` with a synthetic transfer context; it is not a full smart-account integration.
- ABI risk: Leash uses a standalone OZ-shaped `Policy` interface (ADR-0001) because `stellar-accounts 0.8.0` pins `soroban-sdk 28` while this repo pins `30.0.0`. XDR compatibility with a deployed OZ smart account is not yet verified on-chain.
- Oracle risk: MVP freshness uses a 5s/ledger approximation of `max_oracle_age_ledgers` (ADR-0004), and single-baseline price jump replaces the designed per-merchant ceiling and bounded history.

## Development

See [AGENTS.md](AGENTS.md) for commands, conventions, and contribution rules, and [WORKFLOW.md](WORKFLOW.md) for the commit and review process.

## License

Apache-2.0
