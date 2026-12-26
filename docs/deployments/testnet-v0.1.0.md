# Testnet deployment (v0.1.0)

Network: Stellar testnet (`Test SDF Network ; September 2015`), RPC `https://soroban-testnet.stellar.org`.

## Current deployment

| Contract | ID | Notes |
|---|---|---|
| `leash-policy` (current verified) | `CBKPDI3DTIY3S4RHNUOTYQGVRD2Z675ITPBYWTZ2OMPAAYDFURX5OGOC` | Deployed 2026-12-26 from current source (includes signer/from-binding enforcement). WASM `44a495a1d8551c4e13cc948a7bf0faee4672c3484cc4a08b64833646a682e99d`; upload `fd937740c9ecebbc71867fdf93991a57e1cce7a324d88746bf5079d73257d14b`; deploy `c3bb5d8446b8143b354190178424d2a869d9599f06b64c625841953c995f130e`. |
| `leash-mock-oracle` A | `CDS6M6OMT7POSSGKBL2KNOVK6FKMOHCAFTAMAYNRZKWRC4RF66DAAGGR` | Testnet-only named mock SEP-40 feed. WASM `6efbe7010982e456e3d23bb607d31b8ddae1b87ec89579953a29db4314d6d3a7`. |
| `leash-mock-oracle` B | `CAXRI5IITHL33WXW5CQRLOAOSJD5MKGWY2BAQXEMA6BHGZSV5KHVNJV4` | Testnet-only named mock SEP-40 feed. |

## Current evidence

All logs were produced with funded testnet identity `deployer` (`GCGMMQNOD2TFYIWIL5JY6VKPE6VIBR26N5KYUO3R2L6WIH6OX5B7BRKL`) against `CBKPDI3DTIY3S4RHNUOTYQGVRD2Z675ITPBYWTZ2OMPAAYDFURX5OGOC`.

- `docs/evidence/smoke-testnet.log`: install `5e9518037f412c0807369041cb0798e344a8a1e490a8404cb71d4a87c79feeb3`, paused enforce `Error(Contract, #3)`, set_paused(true) `d8a314324f11b388afe509bcfd3fa05d09befc62a13d23cb7b4d374b36291ef5`, set_paused(false) `2b32435d2ee1ee512ab3e9e5607305ca339ca0aa2397cbd7b6ad439b875277a6`, set_limits `bb85cb7c6ccf9153c56f55eda3d32a934f9d93e11331627fb2d74c7a907a5cba`, uninstall `64d9b350ea59e0a57f602bd8207c381e7d5bd0ccdec2d6f7d2ec4024a1e7c89`, get_config after uninstall `Error(Contract, #1)`, `Smoke test passed.`
- Earlier lifecycle smoke on the same deployed policy: paused enforce `Error(Contract, #3)`, install `72a1fcb5efc2074e71bccdc8062f9f58729919c0221b1695394d6f05497a73ba`, uninstall `9b283664815f32283ce5d62e0f681227bf5f11f235f704ac656627249c79950c`.
- `docs/evidence/demo-testnet.log`: 8 scenarios, `Demo complete.`; allow `6cb3dd4fe3792ccac4ddf136d062a4d9f442aa5dc1cdef2bb80b50a696c01120` (`usd_value=5000000`), over-budget spend `e4d1f606d6c80a1826bad2b06a0168a2ef46254a35ae745ea88be210f73491a4` and `Error(Contract, #10)`, price-jump baseline `dfad6a06a246e34b59ca5141cc562d6abd0d17fb536cb3176d2319ead4268585` and `Error(Contract, #9)`, merchant `Error(Contract, #6)`, oracle stale `#11` / divergent `#12` / unavailable `#13`, live XLM `129b3cad68bcdfc46ce045dd7be976ecaddbdef899ffaa699d90894d313efaff` (`usd_value=1153814`).
- `docs/evidence/client-demo.log`: install `784bb54f784c824d015f11638e747a28db2f157bff8cfa07ed9858d17e870190`, enforce `369e90e45ebd68182410e9437d1fe54325e8a9f9268d72794535f9c7527f914a`, `configured assets: 1`, uninstall `46018a6df4f1aeeaa3edfb227307edfaec7fe4774a0a1467914287ca894fbbcc`.
- `docs/evidence/local-demo.log`: `pnpm demo` -> `"allowed": true`, `"usdValue": "9004500"`, `"reason": "OracleDivergent"`.

Denied demo scenarios fail in simulation (`HostError: Error(Contract, #N)`) and produce no on-chain transaction hash; this is recorded as a limitation.

## Historical superseded deployments

These are retained for auditability and are not the current target.

- `CDGM5PJMVKICPCO2SKDGSI5LN6WJPZWV6CHLT5E3PRLKZLSAE2QOQAT5` (superseded policy): does not include post-v0.1.0 source hardening. Historical client demo: install `3e0ab876b0877883a12c9a0495d5e29ef073a7b8c90a685c254778b874169b51`, enforce `eba530147aece356a55bc454d6d6d2791f769c950902d8ac2d290784e02c60a3`, uninstall `e2a6917c37df8650e9c5073659f7dd380059424854b873c80d404ac92efedc07`. Historical smoke on this policy: install `d6852b53965c70bd8482699dd772257d3d6b2b8aa45bd06610f093bb45205752`, set_paused(true) `9532e5e2c9561b62ad0a1cfd55e3904dd1000f9cf2ca8fdb43d026cfbd229d28`, set_paused(false) `e012a5434cef09ac549b40ef165b9ce487b077d079d29764d8e721fadc3547f0`, set_limits `f1b070b2dbed7c4cb9882b356101d419e61a4ab10a0b35f6b3ab5eb1214e53bd`, uninstall `24afc2d80c30ffad67e86a8ae737e1119842e3f020071ede74451deab2984213`.
- `CAJIUBRIAOKATWVP252UPKM4N7KPUZRPHR4RPBZMALOZIRVH5XZKWIVS` (superseded first policy): WASM `73580bf4890c22427b52ae01a71825f19a6b3dff98ca228ad45d0eda2b87f898`, upload `3b8875b9d4fb947f6169953368e3a0cd3ffbffa2f54ed6341b374c68ce43f720`, deploy `6eaa7689945ef183b1054c25128432d4ee452dd35aa91b530f239eecea5550d0`. Historical lifecycle smoke: install `6b4ab9c4e6285edbb88b06e63ffeb523fddf03e69e19a84fb4aca54cae559012`, set_paused(true) `cd6994f288e84fc603779f561f80c1a0becccc8277e170847fccab6f57e60ac4`, set_limits `febd14e83801269872178d1f13d6d95b8de9c015a47d55e5fe4119f412850103`, unpause `e284c33ff9298dda4573fd54dbcacd921d25edd8771374702779c3130baa5bfb`, uninstall `22571b99a797c53dd88bcf40ee8191e354c61f5a69885aa9ecb993746ac55285`. Historical `scripts/smoke-testnet.sh` run: `1c2eebeb59cdd8a4ecba6841e5840e2d5974243cbb78b4f63337e07915eca953`, `3cc70bb3731e9a28662cd372b48c0176076212929620b3466bc215e29c615e41`, `43c110005f6dcbe7d01781d1db9f4f0674672c725ed35ce97c86b3398a49ed65`.
- `CCV373QHWYQZDWYHMUDU3UWBNUTLALMYSXBG3D2TZLZFBFMF7J4TYJBK` (superseded policy): WASM `dec0b5a159aaba00c477e1635f15b6a8bd6abe437816646cdd302e973ac338ee`, deploy `dce0341a6cbfd243e4cb51c7186bbe7dc6ea696154f30061dab3e4165582f879`.
