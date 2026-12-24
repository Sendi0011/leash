# Architecture

Living document. Update it in the same commit as any change that alters a decision recorded here. Decisions that were genuinely debated get an ADR in `docs/adr/`.

Items marked **VERIFY** are assumptions about external APIs that must be confirmed against current documentation in Phase 0 and then recorded in an ADR. Do not build on a VERIFY item until it is resolved.

## 1. Goals and non-goals

**Goals**
- Make it safe to give an AI agent spending authority: limits enforced by a contract, outside the agent's control.
- Work with existing agent payment rails (x402, MPP) without changing them.
- Be auditable: every decision is explainable and observable.
- Be minimal on-chain: small state, bounded cost, no admin keys.

**Non-goals**
- Custody. Leash never holds funds or keys.
- A new payment protocol.
- Off-chain approval workflows or human-in-the-loop UX beyond revoke and limit changes.
- Privacy or ZK features (the Noir verifier does not hide inputs today).

## 2. System context

```
┌────────┐   configure/revoke    ┌───────────────┐
│ Owner  │──────────────────────▶│ Smart Account │
└────────┘                       │ (OZ-based)    │
                                 └───────┬───────┘
                                         │ context rule: agent signer
                                         │ scoped to token transfer
┌────────┐  signs auth entries           ▼
│ Agent  │──────────────────────▶  Leash Policy ───▶ Oracle Guard ──▶ Reflector / RedStone / Pyth
└───┬────┘                               │
    │ x402 / MPP                         │ events
    ▼                                    ▼
┌──────────┐                       ┌───────────┐
│ Merchant │◀── transfer ──────────│ Token SAC │
└──────────┘                       └───────────┘
                                         │
                                  RPC (events, transactions)
                                         ▼
                                   Radar indexer ──▶ API ──▶ Dashboard / Owner console
```

## 3. Repository layout

```
contracts/
  leash-policy/        Soroban policy contract
  oracle-guard/        library: median, staleness, divergence (no_std)
packages/
  sdk/                 TypeScript client and pre-flight engine
  cli/                 Stellar CLI plugin
  mcp/                 MCP server
apps/
  radar/               indexer, API, web UI
  demo/                scripted scenarios, local labeled mock merchant
docs/
  adr/                 architecture decision records
  threat-model.md      expanded threat model
```

Rust workspace at the root; pnpm workspace for TypeScript. Use Scaffold Stellar for typed client generation where it fits; do not adopt its layout if it fights this structure.

## 4. Policy contract

### 4.1 Integration model (VERIFY)

The policy attaches to a smart account via the OpenZeppelin smart-account framework. Expected shape: a policy contract implementing a `Policy` interface with a read-only check, a state-changing `enforce`, and `install` / `uninstall` hooks, bound to a context rule that scopes a signer (the agent) to specific contexts. VERIFY the exact trait, signatures, auth requirements, and whether `enforce` may mutate state. VERIFY how Protocol 27 delegated authentication fits the agent-signer setup, and whether it changes how the agent key is registered.

The policy evaluates the invocation context. For x402 on Stellar, the payment is a token-contract `transfer(from, to, amount)`; `to` is the merchant. VERIFY the exact payload against the x402 Stellar spec and facilitator behavior.

### 4.2 Configuration (per installed policy instance)

- `owner`: the smart account. Only it may change configuration.
- `assets`: map of token contract to asset config: `UsdPegged` (`is_stable_usd = true`) or `OracleQuoted` (`is_stable_usd = false`), decimals.
- `per_tx_cap_usd`
- `daily_budget_usd` and `daily_budget_window_ledgers` (fixed-window reset, MVP)
- `velocity_max_txs` and `velocity_window_ledgers` (fixed-window count, MVP)
- `merchants`: allowlist map of address to `{ allowed, is_new }` (MVP; no per-merchant ceiling or cap yet)
- `new_merchant_daily_cap_usd`: cap applied to new merchants
- `price_jump_bps`: tolerance against the previous accepted USD amount (MVP single baseline, not a per-merchant ring)
- `oracle`: `oracle_sources`, `max_oracle_age_ledgers`, `max_oracle_divergence_bps`, `stable_depeg_bps`
- `paused: bool`

All amounts are fixed-point integers (i128). No floating point anywhere. MVP state lives in one `PolicyRecord` per `(smart_account, context_rule_id)`; budget and velocity are fixed-window (ledger-indexed), not leaky buckets.

### 4.3 State

- Budget window: `(daily_window_start, daily_spent_usd, daily_tx_count)`
- Velocity window: `(velocity_bucket_start, velocity_count)`
- Price-jump baseline: `(baseline_amount, baseline_usd_value, has_baseline)`

State is namespaced per policy instance and per agent signer. Storage tiers and TTL strategy are decided in an ADR; every code path that reads state must either extend its TTL or tolerate expiry safely. Expired state must fail closed, never open.

### 4.4 Evaluation order

Cheap, deterministic checks first; oracle reads last.

1. Policy installed and not paused.
2. Context is a supported token `transfer` from the smart account. Anything else is denied.
3. Asset is configured.
4. Merchant is on the allowlist.
5. Velocity.
6. Convert amount to USD: 1:1 for `UsdPegged` (no oracle or depeg check); oracle guard for `OracleQuoted`.
7. Per-transaction cap (`new_merchant_daily_cap_usd` applies to new merchants).
8. Price-jump guard: payment USD amount against `price_jump_bps` of the previous accepted amount (MVP single baseline; per-merchant ceiling and bounded history remain future work).
9. Budget: fixed window in ledgers; `daily_spent_usd + amount <= daily_budget_usd`, reset when the window index changes.
10. On success: commit window/baseline state and emit event.

Any failure returns a distinct error code.

### 4.5 Budget algorithm

Fixed window. `window_index = ledger_sequence / daily_budget_window_ledgers`; on index change (or first use), reset `daily_spent_usd` and `daily_tx_count` and set `daily_window_start = window_index * daily_budget_window_ledgers`. Deny if `daily_spent_usd + usd_value > daily_budget_usd`; otherwise add. O(1) state, checked arithmetic only. A fixed window permits a burst at the boundary; leaky bucket remains a future option.

### 4.6 Error codes

`NotInstalled`, `Paused`, `UnsupportedContext`, `AssetNotAllowed`, `MerchantNotAllowed`, `VelocityExceeded`, `ExceedsPerTxCap`, `PriceJump`, `BudgetExceeded`, `OracleStale`, `OracleDivergent`, `OracleUnavailable`, `InvalidConfig`, `Overflow`.

Codes are part of the public interface. They are stable once released and documented in the SDK.

### 4.6.1 Events

On success: `payment_enforced { agent, merchant, token, amount, usd_value, budget_remaining }`. Configuration changes emit their own events. Topic and field layout is versioned.

### 4.7 Entry points (indicative)

`install`, `uninstall`, `can_enforce`, `enforce`, owner-only configuration setters (`set_merchant`, `set_budget`, `set_paused`, ...), and read-only views (`get_config`, `get_state`). Exact surface is fixed in Phase 1.

## 5. Oracle guard

A `no_std` library used by the policy. Inputs: asset feed configuration. Behavior:

- Read from at least `min_sources` independent feeds (Reflector, RedStone, Pyth, Chainlink where available).
- Reject any reading older than `max_age_secs`.
- Take the median; reject if the spread between sources exceeds `max_divergence_bps`.
- Fail closed: missing or insufficient data denies the payment.

Each provider's contract interface and testnet/mainnet addresses are VERIFY items, taken from the oracle-providers page. Provider adapters sit behind one trait so a provider can be added or removed without touching policy logic.

## 6. Observability and the revert problem

A payment the policy rejects fails the transaction, and a failed transaction emits no contract event. Observability is therefore built from three sources, each labeled in the data model:

1. **Success events** from RPC event queries (`queryEvents` is beta; keep `getEvents` as a fallback).
2. **Failed transactions** read from RPC transaction history, with the contract error code decoded into a reason. VERIFY that the error code is recoverable from the result for failed Soroban invocations.
3. **SDK pre-flight denials**: the SDK simulates before submitting and may report the simulated denial to Radar. These are advisory, labeled `preflight`, and never presented as on-chain facts.

The indexer must be idempotent and restartable from a ledger cursor, and must handle reorg-free but delayed finality gracefully.

## 7. SDK

- Wraps the smart-account client kit for account and signer setup.
- Pre-flight engine mirrors the policy's checks using simulation, returning a typed reason code before any fee is spent.
- x402 flow: parse the 402 requirement, run pre-flight, sign, submit via facilitator, return the resource.
- All external input validated at the boundary (schema validation); no `any`.

## 8. Threat model

| Threat | Mitigation |
|---|---|
| Prompt-injected agent pays an inflated price | Price-jump guard, per-tx cap, budget |
| Compromised agent key | Scoped signer, budget bounds loss, owner revokes immediately |
| Malicious merchant ramps price slowly | History-relative guard plus absolute ceiling and budget |
| Oracle manipulation or staleness | Multi-source median, age and divergence checks, fail closed |
| Stablecoin depeg | Optional depeg check, per-asset allowlist |
| Clawback or allowlisted assets | Check asset flags and issuer at configuration time |
| State expiry (TTL) reopening limits | Fail closed on missing state, explicit TTL extension |
| Replay / duplicate authorization | Rely on Soroban auth nonce semantics (VERIFY) |
| Policy misconfiguration | `InvalidConfig` validation, safe defaults, dry-run tooling in SDK |
| Admin or upgrade key abuse | None exist; only the owner smart account configures |
| Unaudited dependencies | Testnet or capped mainnet; pinned versions; audit gate |

Residual risks (documented honestly): dependency on third-party oracles, reliance on unaudited smart-account kits, and the agent's own ability to spend up to the configured limits.

## 9. Testing strategy

- Unit tests for every branch and every error code.
- Property tests and fuzzing for the bucket arithmetic, median, and price-jump logic (invariants: budget never exceeded, no overflow, denial on any anomaly).
- Integration tests on a local network and on testnet for the end-to-end scenarios.
- SDK tests against recorded fixtures, with a small set of live testnet tests.
- No placeholder tests. A test that cannot fail is deleted.

## 10. Deployment and upgrades

Policy instances are immutable once deployed. A new version is a new instance installed by the owner. There is no proxy and no admin. Contracts are published to Stellar Registry with a reproducible build; the build recipe is documented and verified in CI. Evaluate Protocol 28 shared executables only if a fleet use case appears.

## 11. Open questions

Tracked as VERIFY items above. Each is closed by an ADR that cites the documentation consulted.
