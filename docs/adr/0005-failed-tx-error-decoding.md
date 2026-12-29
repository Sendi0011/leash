# ADR 0005: Recovering contract errors from failed transactions

- Status: Accepted (Phase 0)
- Date: 2026-12-23

## Context

Denied policy payments fail the transaction and emit no contract success event. Radar/SDK must explain denials. VERIFY item: recovering contract error code from failed tx.

## Decision

Use Stellar RPC as primary source:

1. `sendTransaction` -> poll `getTransaction(hash)`.
2. If `status == FAILED`, read:
   - `resultXdr` / JSON result: transaction result code, operation result code, fee charged.
   - `diagnosticEventsXdr` / diagnostic events: host/contract error events (`topics[0] == "error"`), including contract error codes.
3. Map contract error code (`Error` enum / numeric) to Leash stable reason code. Unknown codes map to `UnknownContractError` with raw code preserved.

SDK preflight uses `simulateTransaction` before submit and returns typed reason code labeled `preflight` (advisory). On-chain/indexed failures are labeled `onchain`.

Horizon fallback is secondary for historical indexing only; RPC transaction status + diagnostic events are authoritative for Soroban contract failures.

## Consequences

- Error enum numeric values are a public, stable interface.
- Indexer stores: tx hash, ledger, status, tx/op result codes, decoded contract error code, source (`onchain`/`preflight`).
- User-facing denial messages must include reason code and tx hash when on-chain.

## Implementation note (2026-12-27)

Radar now auto-ingests failed invoke-host-function transactions from RPC (best-effort, latest ~50-ledger window) and records `source: "failed_tx"`, `reason: "InvokeHostFunctionFailed"`, `code: null`. Decoded contract error codes from failed tx results are not available because `InvokeHostFunctionResult` XDR has only success-hash/void-error arms (`invokeHostFunctionMalformed`, `invokeHostFunctionTrapped`, `invokeHostFunctionResourceLimitExceeded`, `invokeHostFunctionEntryArchived`, `invokeHostFunctionInsufficientRefundableFee`) and no `ContractError` arm; contract error mapping remains implemented for simulation/preflight and manual records.

## Sources

- Stellar docs, Read a failed result (FAILED meaning, `resultXdr`, `diagnosticEventsXdr`, contract error extraction). https://developers.stellar.org/docs/build/guides/transactions/submit-transaction-wait
- Stellar RPC methods (`getTransaction`, `simulateTransaction`, `sendTransaction`) and JS SDK rpc.Api status handling. https://developers.stellar.org/docs/data/apis/rpc/api-reference/methods
- Project skill: `.opencode/skills/stellar-data/SKILL.md` (FAILED result/diagnostic events handling).
