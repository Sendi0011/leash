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
| Policy contract: caps, allowlist, pause/revoke | Working (testnet lifecycle + demo scenarios) |
| Oracle guard (median, staleness, divergence) | Working (live Reflector + named mock failure scenarios) |
| Price-jump guard | Working (testnet, UsdPegged amount spike) |
| Velocity limits | In progress (local tests passing) |
| Testnet deployment | Working |
| SDK (preflight + on-chain client) | Working (8 unit tests + testnet install/enforce/uninstall) |
| Demo scenarios | Working (7 testnet scenarios, CLI-driven) |
| Radar indexer and dashboard | Planned |
| CLI plugin / MCP server | Planned |
| Mainnet canary deployment | Planned (gated, see [Mainnet](#mainnet)) |
| External audit | Not started |

Statuses move to "Working" only when the behavior is covered by tests and reproducible from this repository. Mocked components are listed in [Known limitations](#known-limitations).

## Deployments

| Network | Contract | ID | Deployment tx |
|---|---|---|---|
| Testnet | Leash policy (current) | `CDGM5PJMVKICPCO2SKDGSI5LN6WJPZWV6CHLT5E3PRLKZLSAE2QOQAT5` | `77bb93a0af683594d8a771f158e488d7f81b8307e6f59187a1834e36a942adda` |
| Testnet | Named mock oracle A (`LeashMockOracle`) | `CDS6M6OMT7POSSGKBL2KNOVK6FKMOHCAFTAMAYNRZKWRC4RF66DAAGGR` | `2688b9660e336fb8091e138ca3c3278f0b0d5d3d2a46310f03aeea4a07e047ea` |
| Testnet | Named mock oracle B (`LeashMockOracle`) | `CAXRI5IITHL33WXW5CQRLOAOSJD5MKGWY2BAQXEMA6BHGZSV5KHVNJV4` | `92ecf8947d664ee2df6786f2b7bba255e246f868a3ba8f0b92e1923727e990f2` |
| Testnet | LUSD test SAC (issuer `GCGMMQNOD2TFYIWIL5JY6VKPE6VIBR26N5KYUO3R2L6WIH6OX5B7BRKL`) | `CAEOGPQJ4N6MA2WCMVHCGZFFKV2EOTL3AFLIP6JIYEBUTDQNRTM3OZWH` | `76820c812c62f137ecb95643e9b342868691b166acc7a312a17b7270ca0e20a0` |
| Testnet | Reflector CEX/DEX feed (read-only dependency, XLM/USD) | `CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63` | external |
| Testnet | Native XLM SAC (read-only dependency) | `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC` | built-in |

Current policy WASM hash: `87e4406099b03fc41d7404a435effefeb9290c1470d5667b78aa89ec00c69e1a`; mock oracle WASM hash: `6efbe7010982e456e3d23bb607d31b8ddae1b87ec89579953a29db4314d6d3a7`.

Superseded policy deployments on testnet: `CAJIUBRIAOKATWVP252UPKM4N7KPUZRPHR4RPBZMALOZIRVH5XZKWIVS` (wasm `73580bf4890c22427b52ae01a71825f19a6b3dff98ca228ad45d0eda2b87f898`, upload `3b8875b9d4fb947f6169953368e3a0cd3ffbffa2f54ed6341b374c68ce43f720`, deploy `6eaa7689945ef183b1054c25128432d4ee452dd35aa91b530f239eecea5550d0`), `CCV373QHWYQZDWYHMUDU3UWBNUTLALMYSXBG3D2TZLZFBFMF7J4TYJBK` (wasm `dec0b5a159aaba00c477e1635f15b6a8bd6abe437816646cdd302e973ac338ee`, deploy `dce0341a6cbfd243e4cb51c7186bbe7dc6ea696154f30061dab3e4165582f879`).

Transaction hashes from the lifecycle smoke on the first policy (`CAJIUB...VVS`): install `6b4ab9c4e6285edbb88b06e63ffeb523fddf03e69e19a84fb4aca54cae559012`, set_paused true `cd6994f288e84fc603779f561f80c1a0becccc8277e170847fccab6f57e60ac4`, set_limits `febd14e83801269872178d1f13d6d95b8de9c015a47d55e5fe4119f412850103`, unpause `e284c33ff9298dda4573fd54dbcacd921d25edd8771374702779c3130baa5bfb`, uninstall `22571b99a797c53dd88bcf40ee8191e354c61f5a69885aa9ecb993746ac55285`; `scripts/smoke-testnet.sh` run: `1c2eebeb59cdd8a4ecba6841e5840e2d5974243cbb78b4f63337e07915eca953`, `3cc70bb3731e9a28662cd372b48c0176076212929620b3466bc215e29c615e41`, `43c110005f6dcbe7d01781d1db9f4f0674672c725ed35ce97c86b3398a49ed65` (full log in `/tmp/leash-smoke.log`). On the current policy (`CDGM5...AT5`), the same smoke script produced install `d6852b53965c70bd8482699dd772257d3d6b2b8aa45bd06610f093bb45205752`, set_paused(true) `9532e5e2c9561b62ad0a1cfd55e3904dd1000f9cf2ca8fdb43d026cfbd229d28`, set_paused(false) `e012a5434cef09ac549b40ef165b9ce487b077d079d29764d8e721fadc3547f0`, set_limits `f1b070b2dbed7c4cb9882b356101d419e61a4ab10a0b35f6b3ab5eb1214e53bd`, uninstall `24afc2d80c30ffad67e86a8ae737e1119842e3f020071ede74451deab2984213` (full log in `/tmp/leash-smoke-final.log`).

## Testnet demo

One command runs all seven scenarios against the current policy and prints each outcome and transaction hash:

```bash
STELLAR_SOURCE_ACCOUNT=deployer ./scripts/demo-testnet.sh
```

Replace `deployer` with your own funded Stellar CLI identity name. All scenarios use a synthetic `transfer` context from the source identity's classic G account to sentinel merchant `GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF`, install a policy for a distinct rule ID, and uninstall it afterwards so reruns are clean.

| Scenario | Asset / feed | Expected outcome | Representative tx |
|---|---|---|---|
| 1. Allow 0.50 USD | LUSD `UsdPegged`, no oracle | `PolicyInstalled`, `PaymentEnforced` (`usd_value=5000000`), `PolicyUninstalled` | `d74a1a18e51a15f283e48a819f4090f4b4c04d02c2186de497d9730671dd2d17` |
| 2. Over-budget | LUSD `UsdPegged`, no oracle | 0.60 USD allowed, second 0.60 USD denied `Contract #10` (`BudgetExceeded`) | `ab485b22e9b91b6631743aabde3a571ed7e19b13bddf207220f3ff6b8dec5736` |
| 3. Price-jump | LUSD `UsdPegged`, no oracle | 0.50 USD baseline allowed, 5.00 USD denied `Contract #9` (`PriceJump`) | `0f9e08e1a1a3c2daa0a59ff420d5752f6b0f25fd4c42f1e44e85367a1cb84ba5` |
| 4. Oracle stale | Named mock A | Denied `Contract #11` (`OracleStale`) | `fcb1e23bb13efc3549df01f145242cbf493aa9376873fdb33a7ed6b102bd1132` |
| 5. Oracle divergent | Named mocks A + B | Denied `Contract #12` (`OracleDivergent`) | `370e2483e6d1596b2bbea19026cf82c0d7cc4689c6948975dfdcacaa9c9cf488` |
| 6. Oracle unavailable | Named mock A | Denied `Contract #13` (`OracleUnavailable`) | `3f89dfbb19c49a93a9c3bb8cea717e007eb5539eadbe117992f7ec71ef2fe769` |
| 7. Live XLM/USD | Reflector `CCYOZJ...` | 1 XLM allowed at live price (`usd_value=1176925`) | `024f18a100b4818297167100239284d0f6eba24ffca1efbdf66a8776ccf6daff` |

Denied scenarios fail in simulation (`HostError: Error(Contract, #N)`) and submit no transaction; allowed/enforced calls and all installs/uninstalls produce the printed tx hashes. Complete hashes for the verified run are in `/tmp/leash-demo-final.log`.

## TypeScript client

`packages/leash-sdk/src/client.ts` wraps `@stellar/stellar-sdk 17.4.0` `contract.Client.from` (reads the deployed spec, validates inputs at the boundary, accepts either a `signTransaction` callback or `LEASH_SECRET_KEY` in the process environment). Run `LEASH_SECRET_KEY=<funded-testnet-secret> npm run demo:client` (Node 22+) to install, enforce, read config, and uninstall against the current policy. Never commit or print the secret key.

Verified run: install `ae094efd6baae87074113759448407e5059c968f37a721e121823b6b03b3034e`, enforce `4bf2642fde666bece72f6569c6c3c6874ef26ca46f086fe13cce307b2482eea3`, uninstall `01b77e300f2570833fc5c6506c4d4d74908115961777f58695ecc97d15b72b20`.

## Quickstart

Commands verified today (testnet).

```bash
# Prerequisites: Rust (rust-toolchain.toml), Stellar CLI 30.0.1, Node 22+, funded local identity
cargo test -p leash-core -p leash-policy -p leash-mock-oracle
STELLAR_SOURCE_ACCOUNT=deployer ./scripts/deploy-testnet.sh
STELLAR_SOURCE_ACCOUNT=deployer ./scripts/smoke-testnet.sh
STELLAR_SOURCE_ACCOUNT=deployer ./scripts/demo-testnet.sh
LEASH_SECRET_KEY=<funded-testnet-secret> npm run demo:client
```

The smoke script installs a policy, reads config/state, exercises admin setters, checks that `enforce` denies while paused, and uninstalls. The demo script runs the seven scenarios in [Testnet demo](#testnet-demo).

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
- Testnet lifecycle smoke and demo (`scripts/smoke-testnet.sh`, `scripts/demo-testnet.sh`) use the source identity's classic G account as `smart_account` and call `enforce` with a synthetic transfer context; they are not a full smart-account integration. Denied scenarios fail in simulation and produce no failed on-chain transaction hash.
- Named mock: `contracts/leash-mock-oracle` (`LeashMockOracle`, deployed as mock A and mock B above) is a testnet-only configurable SEP-40 feed used solely for oracle-failure scenarios (stale, divergent, unavailable). It is not a price source and is not for production use. `UsdPegged` headline scenarios and the Reflector XLM/USD scenario use no mock.
- ABI risk: Leash uses a standalone OZ-shaped `Policy` interface (ADR-0001) because `stellar-accounts 0.8.0` pins `soroban-sdk 28` while this repo pins `30.0.0`. XDR compatibility with a deployed OZ smart account is not yet verified on-chain.
- Oracle risk: MVP freshness uses a 5s/ledger approximation of `max_oracle_age_ledgers` (ADR-0004), the live `OracleQuoted` scenario uses a single Reflector source, and single-baseline price jump replaces the designed per-merchant ceiling and bounded history.

## Development

See [AGENTS.md](AGENTS.md) for commands, conventions, and contribution rules, and [WORKFLOW.md](WORKFLOW.md) for the commit and review process.

## License

Apache-2.0
