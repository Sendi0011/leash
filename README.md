# Leash

<img src="docs/assets/leash-icon-512.png" width="96" alt="Leash logo">

On-chain spending policy for AI agents on Stellar.

Leash lets a person or organization give an AI agent permission to pay for things (x402 and MPP endpoints, API calls, services) without handing it a key that can drain the account. The design attaches a Soroban policy contract to a smart account so the limits are enforced in the account's authorization path. On testnet today, the policy contract is exercised through `enforce` calls with a synthetic transfer context, and a separate deployed custom smart account gates real native XLM transfers with an account-local per-authorization spend limit in `__check_auth`; see [Project status](#project-status) and [Known limitations](#known-limitations).

**Proven today vs. not yet:** Leash policy contract behavior is exercised on testnet through synthetic transfer contexts. A separate deployed smart account gates real transfers with a per-authorization limit only (no spend history, no recipient/token allowlist, no `LeashPolicy::enforce` call). Full `LeashPolicy::enforce` gating from a smart account is not yet proven.

> **Status: pre-release.** Leash is under active development and runs on testnet. Nothing here has been audited. The [status table](#project-status) is the source of truth for what works today.
>
> **Proven today:** on testnet, the policy contract's install/enforce/uninstall lifecycle, USD caps, fixed-window budget, allowlist, price-jump guard, velocity, oracle checks, authenticated signer and transfer source binding, CLI/TypeScript clients calling `enforce` with a synthetic transfer context, automatic Radar ingest of failed on-chain transactions, and a real native XLM SAC transfer allowed/denied by a deployed smart account's `__check_auth` using an account-local per-authorization spend limit.
>
> **Not yet proven:** gating a real token transfer through `LeashPolicy::enforce` from a smart account's `__check_auth` (blocked by re-entry; see [ADR 0009](docs/adr/0009-smart-account-gating-feasibility.md)).

## The problem

Agents that can pay are useful, and an agent holding a funded key is a liability. Today the choices are poor:

- Give the agent a hot key and hope it behaves.
- Approve every payment by hand and lose the point of automation.
- Enforce limits in application code the agent itself can bypass or be tricked out of.

A prompt-injected agent that is told "this API now costs 500 USDC" will pay it unless something outside the agent says no.

## How Leash works

The intended integration is an owner-controlled smart account with the agent registered as a restricted delegated signer, scoped to token transfers and governed by a Leash policy contract. Every authorization the agent signs would then be evaluated by the policy before the account authorizes the transfer.

On testnet today, the deployed policy enforces those checks when `enforce` is called with a non-empty `authenticated_signers` list and a `transfer` context whose `from` equals `smart_account`. `scripts/demo-testnet.sh` and `scripts/client-demo.ts` invoke `enforce` directly with a synthetic transfer context from a classic G account; they do not execute a gated token transfer through a smart account. Separately, `contracts/leash-smart-account` (`CA3SA44GKZ2UMBDHUG2ZIE4KE24FWB5EJZWVF2PEHEPDIJZULGGJ53WZ`) verifies an ed25519 agent signature and enforces an account-local per-authorization `SpendLimit` from `auth_contexts` in `__check_auth`, which gates real native XLM SAC transfers on testnet. It stores no spend history and does not call `LeashPolicy::enforce` (see [ADR 0009](docs/adr/0009-smart-account-gating-feasibility.md)).

```
  Owner ──configures──▶ Leash Policy (per smart account + context rule)
                             ▲
                             │ enforce(context, authenticated_signers, rule, smart_account)
                             │
  CLI / TypeScript client ───┘  (classic G source today; smart-account __check_auth target)
                             │
                             ├─ allow ──▶ state committed, PaymentEnforced event emitted
                             └─ deny  ──▶ transaction fails with a LeashError reason code
```

### What the policy enforces

| Rule | Behavior |
|---|---|
| Per-transaction cap | No single payment above a USD limit. |
| Budget | Fixed-window USD budget (MVP). Window/amount configured on policy; spend resets on window rollover. |
| Merchant allowlist | Payments only to approved recipients. New merchants start with a low per-transaction cap. |
| Price-jump guard | Rejects a USD amount sharply above the previous accepted amount (MVP global ratcheting baseline, see [ADR 0008](docs/adr/0008-price-jump-baseline-ratchet.md)). |
| Velocity | Limits payment count over a fixed ledger window. |
| Oracle safety | `OracleQuoted` assets take a median of configured feeds; stale, divergent, or missing prices deny the payment. `UsdPegged` assets convert 1:1 with no oracle. |
| Revocation | The owner can pause or uninstall the policy for a context rule. Smart-account signer revocation is not wired in the testnet demo. |

Budgets are denominated in USD. `UsdPegged` assets convert at configured decimals; `OracleQuoted` assets convert using the configured oracle price. USDC, EURC, and USDT0 need matching asset config and available feeds to be usable.

## Components

- **`contracts/`**: Soroban policy contract, `leash-core` math helpers, and named testnet mock oracle (Rust).
- **`packages/leash-sdk`**: TypeScript client: policy setup, validation, and typed `enforce`/config/state calls.
- **`scripts/leash.ts`**: minimal CLI for reading policy config/state and recording radar denials.
- **`apps/radar`**: minimal RPC event scan, JSON report/state, and local dashboard for policy events.
- **`scripts/demo.ts`**: local deterministic demo of the USD/pricing checks.

See [ARCHITECTURE.md](ARCHITECTURE.md) for the design and [WORKFLOW.md](WORKFLOW.md) for how the project is built and released.

## Project status

| Area | Status |
|---|---|
| Policy contract: caps, allowlist, pause/uninstall | Working (testnet lifecycle + 8 demo scenarios) |
| Authenticated signer and transfer source binding | Working (unit tests + current testnet deployment) |
| Oracle guard (median, staleness, divergence) | Partial: live single source (Reflector), multi-source median verified with named mocks |
| Price-jump guard | Working (MVP ratchet, see [ADR 0008](docs/adr/0008-price-jump-baseline-ratchet.md)) |
| Velocity limits | Implemented and unit-tested; not exercised in the testnet demo |
| Testnet deployment | Working |
| SDK (validation + on-chain client) | Working (16 unit tests + testnet install/enforce/config/uninstall) |
| Demo scenarios | Working (8 testnet scenarios, synthetic `enforce` context) |
| Radar (minimal scan + local dashboard) | Working (RPC event scan, failed-tx auto-ingest; local report/state) |
| Smart-account-gated transfer (account-local limit) | Working (per-authorization limit only; not `LeashPolicy::enforce`) |
| CLI (read-only status/config/state) | Working (minimal) |
| MCP server (status + radar scan) | Working (minimal, stdio) |
| Mainnet canary deployment | Planned (gated, see [Mainnet](#mainnet)) |
| External audit | Not started |

Statuses move to "Working" only when the behavior is covered by tests and reproducible from this repository. Mocked components are listed in [Known limitations](#known-limitations).

## Deployments

| Network | Contract | ID | Deployment tx |
|---|---|---|---|
| Testnet | Leash policy (current) | `CBKPDI3DTIY3S4RHNUOTYQGVRD2Z675ITPBYWTZ2OMPAAYDFURX5OGOC` | `c3bb5d8446b8143b354190178424d2a869d9599f06b64c625841953c995f130e` |
| Testnet | Named mock oracle A (`LeashMockOracle`) | `CDS6M6OMT7POSSGKBL2KNOVK6FKMOHCAFTAMAYNRZKWRC4RF66DAAGGR` | `2688b9660e336fb8091e138ca3c3278f0b0d5d3d2a46310f03aeea4a07e047ea` |
| Testnet | Named mock oracle B (`LeashMockOracle`) | `CAXRI5IITHL33WXW5CQRLOAOSJD5MKGWY2BAQXEMA6BHGZSV5KHVNJV4` | `92ecf8947d664ee2df6786f2b7bba255e246f868a3ba8f0b92e1923727e990f2` |
| Testnet | LUSD test SAC (issuer `GCGMMQNOD2TFYIWIL5JY6VKPE6VIBR26N5KYUO3R2L6WIH6OX5B7BRKL`) | `CAEOGPQJ4N6MA2WCMVHCGZFFKV2EOTL3AFLIP6JIYEBUTDQNRTM3OZWH` | `76820c812c62f137ecb95643e9b342868691b166acc7a312a17b7270ca0e20a0` |
| Testnet | Reflector CEX/DEX feed (read-only dependency, XLM/USD) | `CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63` | external |
| Testnet | Native XLM SAC (read-only dependency) | `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC` | built-in |
| Testnet | Leash smart account (account-local spend limit) | `CA3SA44GKZ2UMBDHUG2ZIE4KE24FWB5EJZWVF2PEHEPDIJZULGGJ53WZ` | `faa6227af2869d97e2c0c8f94710bd10dd90ad849e1b4c8267ba33c0108c37ac` |

Current policy WASM hash: `44a495a1d8551c4e13cc948a7bf0faee4672c3484cc4a08b64833646a682e99d`; smart account WASM hash: `e56b89bea234f4a7dfea0d841e55a4fa794e0f5fd62d95123792883c5e4ee9e0`; mock oracle WASM hash: `6efbe7010982e456e3d23bb607d31b8ddae1b87ec89579953a29db4314d6d3a7`.

Verified real transfer flow through the deployed smart account (deployer-controlled signer, `SpendLimit` 10,000,000 stroops): funded 30,000,000 stroops via SAC transfer `4a422c1e148de5ae69cf9868f6aee8db8d4a7ff63b3db29ee57ce1dfbd47b684`; allowed 5,000,000 stroops `66a0e772ca83eceba526e3b7bf0aa54b2462153695e0d99777c8843089647d25` (SUCCESS, ledger 6466979); denied 10,000,001 stroops `16b7ed0a4f662f9e66551e97a10f0a6f9613de05ec185b6d9bafdc79164617b8` (FAILED, ledger 6467313, diagnostic `Error(Auth, InvalidAction)`); post-transfer balance 25,000,000 stroops unchanged by the denial. The limit is per-authorization (no spend history): many separate transfers under the limit each pass. `pnpm demo:smart-account` reproduces an allowed and denied transfer end-to-end against `CA3SA44GKZ2UMBDHUG2ZIE4KE24FWB5EJZWVF2PEHEPDIJZULGGJ53WZ` (fund `1dd5443a936fa3c846388130d2fb6af73f67f2e9c810a889980d1396db536d48`, allow `f2208b830fe1d91f60f62329cf97309341a7547eed85924995104b08ab048abb`, deny `ca2a2beef5d7343b06c61cc594bf2ed9834b2a1a191ec7d0345bbf194e6fa75c` with `Error(Contract, #5)` in diagnostic events and top-level `Error(Auth, invalid_action)`); full log: [docs/evidence/smart-account-demo.log](docs/evidence/smart-account-demo.log).

Historical deployments and superseded smoke hashes are in [docs/deployments/testnet-v0.1.0.md](docs/deployments/testnet-v0.1.0.md). Verified run logs for the current deployment are in [docs/evidence/](docs/evidence/).

## Testnet demo

One command runs the demo scenarios against the current policy and prints each outcome and transaction hash (denied scenarios fail in simulation and produce no tx hash):

```bash
STELLAR_SOURCE_ACCOUNT=leash ./scripts/demo-testnet.sh
```

Replace `leash` with your own funded Stellar CLI identity name. All scenarios use a synthetic `transfer` context from the source identity's classic G account to sentinel merchant `GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF`, install a policy for a distinct rule ID, and uninstall it afterwards so reruns are clean. Set `LEASH_POLICY_CONTRACT_ID` to target a different deployed policy.

| Scenario | Asset / feed | Expected outcome (denials = simulation failure, no tx hash) | Representative tx |
|---|---|---|---|
| 1. Allow 0.50 USD | LUSD `UsdPegged`, no oracle | `PolicyInstalled`, `PaymentEnforced` (`usd_value=5000000`), `PolicyUninstalled` | `6cb3dd4fe3792ccac4ddf136d062a4d9f442aa5dc1cdef2bb80b50a696c01120` |
| 2. Over-budget | LUSD `UsdPegged`, no oracle | 0.60 USD allowed, second 0.60 USD denied `Contract #10` (`BudgetExceeded`) | allow: `e4d1f606d6c80a1826bad2b06a0168a2ef46254a35ae745ea88be210f73491a4`; denial: no tx (simulation) |
| 3. Price-jump | LUSD `UsdPegged`, no oracle | 0.50 USD baseline allowed, 5.00 USD denied `Contract #9` (`PriceJump`) | allow: `dfad6a06a246e34b59ca5141cc562d6abd0d17fb536cb3176d2319ead4268585`; denial: no tx (simulation) |
| 4. Merchant not allowlisted | LUSD `UsdPegged`, no oracle | Denied `Contract #6` (`MerchantNotAllowed`) | no tx (simulation) |
| 5. Oracle stale | Named mock A | Denied `Contract #11` (`OracleStale`) | no tx (simulation) |
| 6. Oracle divergent | Named mocks A + B | Denied `Contract #12` (`OracleDivergent`) | no tx (simulation) |
| 7. Oracle unavailable | Named mock A | Denied `Contract #13` (`OracleUnavailable`) | no tx (simulation) |
| 8. Live XLM/USD | Reflector `CCYOZJ...` | 1 XLM allowed at live price (`usd_value=1153814`) | `129b3cad68bcdfc46ce045dd7be976ecaddbdef899ffaa699d90894d313efaff` |

Denied scenarios fail in simulation (`HostError: Error(Contract, #N)`) and submit no transaction; allowed/enforced calls and all installs/uninstalls produce the printed tx hashes. Full run: [docs/evidence/demo-testnet.log](docs/evidence/demo-testnet.log).

## TypeScript client

`packages/leash-sdk/src/client.ts` wraps `@stellar/stellar-sdk 17.4.0` `contract.Client.from` (reads the deployed spec, validates inputs at the boundary, accepts either a `signTransaction` callback or a secret key in the process environment). Run `LEASH_SECRET_KEY="$(stellar keys secret leash -q)" pnpm demo:client` (Node 22.12+) to install, enforce, read config, and uninstall against the current policy; `smart_account` is derived from the key. Never commit or print the secret key.

Verified run against the current policy `CBKPDI3DTIY3S4RHNUOTYQGVRD2Z675ITPBYWTZ2OMPAAYDFURX5OGOC`: install `784bb54f784c824d015f11638e747a28db2f157bff8cfa07ed9858d17e870190`, enforce `369e90e45ebd68182410e9437d1fe54325e8a9f9268d72794535f9c7527f914a`, uninstall `46018a6df4f1aeeaa3edfb227307edfaec7fe4774a0a1467914287ca894fbbcc`; full log: [docs/evidence/client-demo.log](docs/evidence/client-demo.log).

## CLI and Radar

```bash
pnpm run leash status   # prints config/state or a decoded contract error
pnpm run radar          # scans events and writes apps/radar/report.json + state.json
pnpm run radar:serve    # serves local dashboard at http://localhost:8080
pnpm run mcp            # stdio MCP server (tools: leash_status, leash_scan_radar)
```

`leash status` decodes Soroban contract errors (for example `#1 NotInstalled`) instead of printing raw simulation failures. `radar` scans contract events from Soroban RPC (default recent window, or `LEASH_START_LEDGER`), writes `apps/radar/report.json` and `apps/radar/state.json`, and best-effort auto-ingests RPC transactions for failed invoke-host-function txs touching the policy contract (records source `failed_tx`, reason `InvokeHostFunctionFailed`, `code: null`; the host's `InvokeHostFunctionResult` XDR has no contract-error arm). It can also load `apps/radar/denials.json` entries (`simulation` | `failed_tx` | `preflight` | `rpc_scan_unavailable`). Record denials manually with `pnpm run leash record-denial simulation 10 <txHash>`. The failed-tx scan is best-effort over the latest ~50 ledgers (bounded page count) because RPC `getTransactions` pages forward only; RPC history is retention-limited and failed-tx error-code decoding is not guaranteed. Warnings are recorded in the report. The MCP server exposes the same read-only status and radar scan over stdio for agent clients.

## Quickstart

Commands verified on testnet. Prerequisites: Rust 1.95.0 (`rust-toolchain.toml`), Stellar CLI 30.0.1, Node 22.23.2 (22.12+), pnpm 9.15.9.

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

Use any funded testnet identity name in place of `leash`. `deploy-testnet.sh` prints a new `LEASH_POLICY_CONTRACT_ID`; pass it as `LEASH_POLICY_CONTRACT_ID=<id>` to `smoke-testnet.sh`, `demo-testnet.sh`, or `demo:client` to target that deployment. Otherwise those commands target the current verified testnet policy `CBKPDI3DTIY3S4RHNUOTYQGVRD2Z675ITPBYWTZ2OMPAAYDFURX5OGOC`. `demo:smart-account` requires the secret key matching the deployed smart account's configured signer (or `LEASH_SMART_ACCOUNT_ID` for an account deployed with that signer). The smoke script installs a policy, reads config/state, exercises admin setters, checks that `enforce` denies while paused, and uninstalls. The demo script runs the eight scenarios in [Testnet demo](#testnet-demo).

Expected output from the verified run (`docs/evidence/`):

```text
pnpm demo -> "allowed": true, "usdValue": "9004500"; "reason": "OracleDivergent"
scripts/smoke-testnet.sh -> "Smoke test passed."
scripts/demo-testnet.sh -> 8 scenarios, "Demo complete."
pnpm demo:client -> install tx, enforce tx, "configured assets: 1", uninstall tx
pnpm demo:smart-account -> spend_limit=10000000, one allowed tx (status=SUCCESS), one denied tx (status=FAILED, Error(Contract, #5) and Error(Auth, invalid_action)), final_balance=25000000
```

## Security

- Leash is unaudited. The smart-account client kits it builds on have not completed a public audit either. Use testnet, or mainnet at small value with the caps described below.
- The policy has no admin key and no upgrade authority. The only party who can change a policy is the owning smart account.
- The threat model and remaining open risks are in [docs/threat-model.md](docs/threat-model.md) and [ARCHITECTURE.md](ARCHITECTURE.md#threat-model).
- To report a vulnerability, see [SECURITY.md](SECURITY.md).
- Dependency audit: `pnpm audit --prod` is run in CI (non-blocking) and passes locally after pinning transitive `axios` via `pnpm.overrides`.

## Mainnet

Mainnet use follows explicit gates: full test and fuzz suite, a documented threat model, an external review, and a canary period with hard value caps. The checklist lives in [WORKFLOW.md](WORKFLOW.md#mainnet-readiness-gates). Until the audit gate is cleared, mainnet deployments are labeled beta and capped.

## Known limitations

- Denied payments revert on-chain and emit no contract event. Radar scans on-chain policy events, auto-ingests failed invoke-host-function txs touching the policy contract from RPC (best-effort, latest ~50-ledger window), and can label denials from `apps/radar/denials.json` (`simulation`, `failed_tx`, `preflight`) recorded via `pnpm run leash record-denial ...`. Failed-tx errors decode only as `InvokeHostFunctionFailed` with `code: null` (ADR 0005 notes the gap).
- Oracle coverage depends on which feeds exist for an asset on the target network.
- Real gated transfer is proven only for the deployed smart account's account-local `SpendLimit` (`10,000,000` stroops, per-authorization limit, no spend history), not for full `LeashPolicy::enforce` (USD caps, budget, allowlist, oracle, velocity). The smart account has no recipient allowlist, no token allowlist, counts raw token units regardless of token contract, and does not call `LeashPolicy::enforce`. `scripts/smoke-testnet.sh` and `scripts/demo-testnet.sh` still use the source identity's classic G account as `smart_account` and call `enforce` with a synthetic transfer context (policy decision only); their denied scenarios fail in simulation and produce no failed on-chain transaction hash. The observed testnet `__check_auth` denial emits `Error(Contract, #5)` (`SpendLimitExceeded`) in diagnostic events under a top-level `Error(Auth, invalid_action)`, not as a direct `#[contracterror]` result.
- Named mock: `contracts/leash-mock-oracle` (`LeashMockOracle`, deployed as mock A and mock B above) is a testnet-only configurable SEP-40 feed used solely for oracle-failure scenarios (stale, divergent, unavailable). It is not a price source and is not for production use. `UsdPegged` headline scenarios and the Reflector XLM/USD scenario use no mock.
- ABI risk: Leash uses a standalone OZ-shaped `Policy` interface (ADR-0001) because `stellar-accounts 0.8.0` pins `soroban-sdk 28` while this repo pins `30.0.0`. XDR compatibility with a deployed OZ smart account is not yet verified on-chain.
- Current deployment `CBKPDI3DTIY3S4RHNUOTYQGVRD2Z675ITPBYWTZ2OMPAAYDFURX5OGOC` includes the signer and source-binding checks (`UnauthorizedSigner` for empty `authenticated_signers`, `UnsupportedContext` when transfer `from != smart_account` or `to == smart_account`).
- Oracle risk: MVP freshness uses a 5s/ledger approximation of `max_oracle_age_ledgers` (ADR-0004) and the live `OracleQuoted` scenario uses a single Reflector source.
- Price-jump guard is a global USD baseline ratchet (MVP): an accepted payment can raise the baseline by up to `price_jump_bps`, so a merchant can increase price by `price_jump_bps` per accepted payment. Increases are bounded by the per-tx cap and daily budget. Baseline advances only after per-tx cap and price-jump checks pass (before budget check); denied jumps do not advance it. Not a per-merchant ceiling and not bounded history.
- `new_merchant_daily_cap_usd` is the legacy field name for the new-merchant per-transaction USD cap (applied when `MerchantConfig.is_new` is true); renaming would break the deployed ABI.

## Development

See [AGENTS.md](AGENTS.md) for commands, conventions, and contribution rules, and [WORKFLOW.md](WORKFLOW.md) for the commit and review process.

## License

Apache-2.0
