# Testnet deployment (v0.1.0)

Network: Stellar testnet (`Test SDF Network ; September 2015`), RPC `https://soroban-testnet.stellar.org`.

| Contract | ID | Notes |
|---|---|---|
| `leash-policy` (current verified) | `CDGM5PJMVKICPCO2SKDGSI5LN6WJPZWV6CHLT5E3PRLKZLSAE2QOQAT5` | Deployed 2026-12-25 from release WASM; used by demo/smoke/SDK defaults. |
| `leash-mock-oracle` A | `CDS6M6OMT7POSSGKBL2KNOVK6FKMOHCAFTAMAYNRZKWRC4RF66DAAGGR` | Testnet-only named mock SEP-40 feed. |
| `leash-mock-oracle` B | `CAXRI5IITHL33WXW5CQRLOAOSJD5MKGWY2BAQXEMA6BHGZSV5KHVNJV4` | Testnet-only named mock SEP-40 feed. |

## Evidence

- Representative tx hashes verified on testnet are listed in `README.md` (Testnet demo / TypeScript client). CI runs format, clippy, Rust tests, WASM build, SDK tests, and local demo on each push.
- Representative tx hashes are listed in `README.md` (Testnet demo / TypeScript client).
- Denied demo scenarios fail in simulation (`HostError: Error(Contract, #N)`) and produce no on-chain transaction hash; this is recorded as a limitation.

## Redeploy note

Source changes after `v0.1.0-testnet` (A1 signer/context hardening, error code additions) require a new testnet deploy before scripts target the new behavior. Until redeployed, the verified ID above reflects the deployed WASM.
