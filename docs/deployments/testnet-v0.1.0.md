# Testnet deployment (v0.1.0)

Network: Stellar testnet (`Test SDF Network ; September 2015`), RPC `https://soroban-testnet.stellar.org`.

| Contract | ID | Notes |
|---|---|---|
| `leash-policy` (current verified) | `CBKPDI3DTIY3S4RHNUOTYQGVRD2Z675ITPBYWTZ2OMPAAYDFURX5OGOC` | Deployed 2026-12-26 from current source (includes signer/from-binding enforcement). Deploy tx `c3bb5d8446b8143b354190178424d2a869d9599f06b64c625841953c995f130e`; smoke tx `72a1fcb5efc2074e71bccdc8062f9f58729919c0221b1695394d6f05497a73ba`. |
| `leash-mock-oracle` A | `CDS6M6OMT7POSSGKBL2KNOVK6FKMOHCAFTAMAYNRZKWRC4RF66DAAGGR` | Testnet-only named mock SEP-40 feed. |
| `leash-mock-oracle` B | `CAXRI5IITHL33WXW5CQRLOAOSJD5MKGWY2BAQXEMA6BHGZSV5KHVNJV4` | Testnet-only named mock SEP-40 feed. |

## Evidence

- Representative tx hashes verified on testnet are listed in `README.md` (Testnet demo / TypeScript client). CI runs format, clippy, Rust tests, WASM build, SDK tests, and local demo on each push.
- Current smoke run (deployer identity): install `72a1fcb5efc2074e71bccdc8062f9f58729919c0221b1695394d6f05497a73ba`, paused-enforce denied `Contract #3`, uninstall `9b283664815f32283ce5d62e0f681227bf5f11f235f704ac656627249c79950c`.
- Current 8-scenario demo run (deployer identity): allow `bfae550bf086a94258359fae76598bbec4238f29c69c5593bf8d2b0134a78b96`, over-budget spend `91fe17406c1237cbd637437e5f7350f9884ba992bf340699944beebeeff15807` (#10), price-jump baseline `412b20db0d09871951df95ec7a111faae955ee12bd701f2b2507f94f0c7907a3` (#9), merchant #6, oracle stale #11 / divergent #12 / unavailable #13, live XLM `3b3396afcb75e3b7c850a19ac03297febb16aefb1977e4b74117559b05d9f659`; full log `/tmp/demo6.log`.
- Denied demo scenarios fail in simulation (`HostError: Error(Contract, #N)`) and produce no on-chain transaction hash; this is recorded as a limitation.

## Redeploy note

Previous verified policy `CDGM5PJMVKICPCO2SKDGSI5LN6WJPZWV6CHLT5E3PRLKZLSAE2QOQAT5` remains deployed but does not include post-v0.1.0 source hardening. Scripts/SDK defaults now target the current verified ID above.
