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
- **`scripts/leash.ts`**: minimal CLI for reading policy config/state and running Radar.
- **`apps/radar`**: minimal RPC event scan, JSON report/state, and local dashboard for policy events.
- **`apps/demo`**: scripted scenarios that exercise the full path.

See [ARCHITECTURE.md](ARCHITECTURE.md) for the design and [WORKFLOW.md](WORKFLOW.md) for how the project is built and released.

## Project status

| Area | Status |
|---|---|
| Policy contract: caps, allowlist, pause/revoke | Working (testnet lifecycle + demo scenarios) |
| Oracle guard (median, staleness, divergence) | Working (live Reflector + named mock failure scenarios) |
| Price-jump guard | Working (testnet, UsdPegged amount spike) |
| Velocity limits | In progress (local tests passing) |
| Testnet deployment | Working |
| SDK (preflight + on-chain client) | Working (8 unit tests + testnet install/enforce/uninstall) |
| Demo scenarios | Working (7 testnet scenarios, CLI-driven) |
| Radar (minimal scan + local dashboard) | Working (RPC event scan; local report/state) |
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

Current policy WASM hash: `44a495a1d8551c4e13cc948a7bf0faee4672c3484cc4a08b64833646a682e99d`; mock oracle WASM hash: `6efbe7010982e456e3d23bb607d31b8ddae1b87ec89579953a29db4314d6d3a7`.

Superseded policy deployments on testnet: `CAJIUBRIAOKATWVP252UPKM4N7KPUZRPHR4RPBZMALOZIRVH5XZKWIVS` (wasm `73580bf4890c22427b52ae01a71825f19a6b3dff98ca228ad45d0eda2b87f898`, upload `3b8875b9d4fb947f6169953368e3a0cd3ffbffa2f54ed6341b374c68ce43f720`, deploy `6eaa7689945ef183b1054c25128432d4ee452dd35aa91b530f239eecea5550d0`), `CCV373QHWYQZDWYHMUDU3UWBNUTLALMYSXBG3D2TZLZFBFMF7J4TYJBK` (wasm `dec0b5a159aaba00c477e1635f15b6a8bd6abe437816646cdd302e973ac338ee`, deploy `dce0341a6cbfd243e4cb51c7186bbe7dc6ea696154f30061dab3e4165582f879`).

Transaction hashes from the lifecycle smoke on the first policy (`CAJIUB...VVS`): install `6b4ab9c4e6285edbb88b06e63ffeb523fddf03e69e19a84fb4aca54cae559012`, set_paused true `cd6994f288e84fc603779f561f80c1a0becccc8277e170847fccab6f57e60ac4`, set_limits `febd14e83801269872178d1f13d6d95b8de9c015a47d55e5fe4119f412850103`, unpause `e284c33ff9298dda4573fd54dbcacd921d25edd8771374702779c3130baa5bfb`, uninstall `22571b99a797c53dd88bcf40ee8191e354c61f5a69885aa9ecb993746ac55285`; `scripts/smoke-testnet.sh` run: `1c2eebeb59cdd8a4ecba6841e5840e2d5974243cbb78b4f63337e07915eca953`, `3cc70bb3731e9a28662cd372b48c0176076212929620b3466bc215e29c615e41`, `43c110005f6dcbe7d01781d1db9f4f0674672c725ed35ce97c86b3398a49ed65` (full log in `/tmp/leash-smoke.log`). On the current policy (`CDGM5...AT5`), the same smoke script produced install `d6852b53965c70bd8482699dd772257d3d6b2b8aa45bd06610f093bb45205752`, set_paused(true) `9532e5e2c9561b62ad0a1cfd55e3904dd1000f9cf2ca8fdb43d026cfbd229d28`, set_paused(false) `e012a5434cef09ac549b40ef165b9ce487b077d079d29764d8e721fadc3547f0`, set_limits `f1b070b2dbed7c4cb9882b356101d419e61a4ab10a0b35f6b3ab5eb1214e53bd`, uninstall `24afc2d80c30ffad67e86a8ae737e1119842e3f020071ede74451deab2984213` (full log in `/tmp/leash-smoke-final.log`).

## Testnet demo

One command runs the demo scenarios against the current policy and prints each outcome and transaction hash (denied scenarios fail in simulation and produce no tx hash):

```bash
STELLAR_SOURCE_ACCOUNT=leash ./scripts/demo-testnet.sh
```

Replace `leash` with your own funded Stellar CLI identity name. All scenarios use a synthetic `transfer` context from the source identity's classic G account to sentinel merchant `GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF`, install a policy for a distinct rule ID, and uninstall it afterwards so reruns are clean. Set `LEASH_POLICY_CONTRACT_ID` to target a different deployed policy.

| Scenario | Asset / feed | Expected outcome (denials = simulation failure, no tx hash) | Representative tx |
|---|---|---|---|
| 1. Allow 0.50 USD | LUSD `UsdPegged`, no oracle | `PolicyInstalled`, `PaymentEnforced` (`usd_value=5000000`), `PolicyUninstalled` | `bfae550bf086a94258359fae76598bbec4238f29c69c5593bf8d2b0134a78b96` |
| 2. Over-budget | LUSD `UsdPegged`, no oracle | 0.60 USD allowed, second 0.60 USD denied `Contract #10` (`BudgetExceeded`) | allow: `91fe17406c1237cbd637437e5f7350f9884ba992bf340699944beebeeff15807`; denial: no tx (simulation) |
| 3. Price-jump | LUSD `UsdPegged`, no oracle | 0.50 USD baseline allowed, 5.00 USD denied `Contract #9` (`PriceJump`) | allow: `412b20db0d09871951df95ec7a111faae955ee12bd701f2b2507f94f0c7907a3`; denial: no tx (simulation) |
| 4. Merchant not allowlisted | LUSD `UsdPegged`, no oracle | Denied `Contract #6` (`MerchantNotAllowed`) | no tx (simulation) |
| 5. Oracle stale | Named mock A | Denied `Contract #11` (`OracleStale`) | no tx (simulation) |
| 6. Oracle divergent | Named mocks A + B | Denied `Contract #12` (`OracleDivergent`) | no tx (simulation) |
| 7. Oracle unavailable | Named mock A | Denied `Contract #13` (`OracleUnavailable`) | no tx (simulation) |
| 8. Live XLM/USD | Reflector `CCYOZJ...` | 1 XLM allowed at live price (`usd_value=1149899`) | `3b3396afcb75e3b7c850a19ac03297febb16aefb1977e4b74117559b05d9f659` |

Denied scenarios fail in simulation (`HostError: Error(Contract, #N)`) and submit no transaction; allowed/enforced calls and all installs/uninstalls produce the printed tx hashes. Evidence: `docs/deployments/testnet-v0.1.0.md`.

## TypeScript client

`packages/leash-sdk/src/client.ts` wraps `@stellar/stellar-sdk 17.4.0` `contract.Client.from` (reads the deployed spec, validates inputs at the boundary, accepts either a `signTransaction` callback or `LEASH_SECRET_KEY` in the process environment). Run `LEASH_SECRET_KEY="$(stellar keys secret leash -q)" npm run demo:client` (Node 22+) to install, enforce, read config, and uninstall against the current policy; `smart_account` is derived from the key. Never commit or print the secret key.

Verified run against the previous policy (`CDGM5...AT5`): install `3e0ab876b0877883a12c9a0495d5e29ef073a7b8c90a685c254778b874169b51`, enforce `eba530147aece356a55bc454d6d6d2791f769c950902d8ac2d290784e02c60a3`, uninstall `e2a6917c37df8650e9c5073659f7dd380059424854b873c80d404ac92efedc07`. Rerun against the current policy with your own funded identity.

## CLI and Radar

```bash
npm run leash -- status   # prints config/state or a decoded contract error
npm run radar             # scans events and writes apps/radar/report.json + state.json
npm run radar:serve       # serves local dashboard at http://localhost:8080
npm run mcp               # stdio MCP server (tools: leash_status, leash_scan_radar)
```

`leash status` decodes Soroban contract errors (for example `#1 NotInstalled`) instead of printing raw simulation failures. `radar` scans contract events from Soroban RPC (default recent window, or `LEASH_START_LEDGER`), writes `apps/radar/report.json` and `apps/radar/state.json`, and can load `apps/radar/denials.json` (entries with `source` = `simulation` | `failed_tx` | `preflight` | `rpc_scan_unavailable`) to label denials by source. Record denials with `npm run leash -- record-denial simulation 10 <txHash>`. RPC event history is retention-limited and network calls can fail; warnings are recorded in the report. The MCP server exposes the same read-only status and radar scan over stdio for agent clients.

## Quickstart

Commands verified today (testnet).

```bash
# Prerequisites: Rust (rust-toolchain.toml), Stellar CLI 30.0.1 on PATH, Node 22+, pnpm
corepack enable
pnpm install
pnpm demo
pnpm test:sdk

stellar keys generate leash --fund --network testnet
cargo test -p leash-core -p leash-policy -p leash-mock-oracle
STELLAR_SOURCE_ACCOUNT=leash ./scripts/deploy-testnet.sh
STELLAR_SOURCE_ACCOUNT=leash ./scripts/smoke-testnet.sh
STELLAR_SOURCE_ACCOUNT=leash ./scripts/demo-testnet.sh
LEASH_SECRET_KEY="$(stellar keys secret leash -q)" pnpm demo:client
```

Use any funded testnet identity name in place of `leash`. `deploy-testnet.sh` prints a new `LEASH_POLICY_CONTRACT_ID`; pass it as `LEASH_POLICY_CONTRACT_ID=<id>` to `smoke-testnet.sh`, `demo-testnet.sh`, or `demo:client` to target that deployment. Otherwise those commands target the current verified testnet policy `CBKPDI3DTIY3S4RHNUOTYQGVRD2Z675ITPBYWTZ2OMPAAYDFURX5OGOC`. The smoke script installs a policy, reads config/state, exercises admin setters, checks that `enforce` denies while paused, and uninstalls. The demo script runs the eight scenarios in [Testnet demo](#testnet-demo).

## Security

- Leash is unaudited. The smart-account client kits it builds on have not completed a public audit either. Use testnet, or mainnet at small value with the caps described below.
- The policy has no admin key and no upgrade authority. The only party who can change a policy is the owning smart account.
- The threat model and remaining open risks are in [docs/threat-model.md](docs/threat-model.md) and [ARCHITECTURE.md](ARCHITECTURE.md#threat-model).
- To report a vulnerability, see [SECURITY.md](SECURITY.md).
- Dependency audit: `pnpm audit --prod` is run in CI (non-blocking) and passes locally after pinning transitive `axios` via `pnpm.overrides`.

## Mainnet

Mainnet use follows explicit gates: full test and fuzz suite, a documented threat model, an external review, and a canary period with hard value caps. The checklist lives in [WORKFLOW.md](WORKFLOW.md#mainnet-readiness-gates). Until the audit gate is cleared, mainnet deployments are labeled beta and capped.

## Known limitations

- Denied payments revert on-chain and emit no contract event. Radar scans on-chain policy events and can label denials from `apps/radar/denials.json` (`simulation`, `failed_tx`, `preflight`) recorded via `npm run leash -- record-denial ...`; it does not auto-ingest failed transactions from RPC yet.
- Oracle coverage depends on which feeds exist for an asset on the target network.
- No real token transfer gated end-to-end on testnet yet. `scripts/smoke-testnet.sh` and `scripts/demo-testnet.sh` use the source identity's classic G account as `smart_account` and call `enforce` with a synthetic transfer context (policy decision only). Denied scenarios fail in simulation and produce no failed on-chain transaction hash.
- Named mock: `contracts/leash-mock-oracle` (`LeashMockOracle`, deployed as mock A and mock B above) is a testnet-only configurable SEP-40 feed used solely for oracle-failure scenarios (stale, divergent, unavailable). It is not a price source and is not for production use. `UsdPegged` headline scenarios and the Reflector XLM/USD scenario use no mock.
- ABI risk: Leash uses a standalone OZ-shaped `Policy` interface (ADR-0001) because `stellar-accounts 0.8.0` pins `soroban-sdk 28` while this repo pins `30.0.0`. XDR compatibility with a deployed OZ smart account is not yet verified on-chain.
- Source hardening after the verified deploy: `enforce` now rejects empty `authenticated_signers` (`UnauthorizedSigner`) and requires transfer `from == smart_account` and `to != smart_account`. These changes are in source; redeploy is required before the verified testnet ID reflects them.
- Oracle risk: MVP freshness uses a 5s/ledger approximation of `max_oracle_age_ledgers` (ADR-0004) and the live `OracleQuoted` scenario uses a single Reflector source.
- Price-jump guard: MVP uses a ratcheting baseline (first accepted amount sets baseline; later amounts may not exceed baseline * (10000 + `price_jump_bps`) / 10000; baseline advances on accepted payments). It is not a per-merchant ceiling and not bounded history.
- `new_merchant_daily_cap_usd` is the legacy field name for the new-merchant per-transaction USD cap (applied when `MerchantConfig.is_new` is true); renaming would break the deployed ABI.

## Development

See [AGENTS.md](AGENTS.md) for commands, conventions, and contribution rules, and [WORKFLOW.md](WORKFLOW.md) for the commit and review process.

## License

Apache-2.0
