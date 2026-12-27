import test from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { nativeToScVal, StrKey, xdr, type rpc } from "@stellar/stellar-sdk";
import {
  buildReport,
  decodeInvokeHostFunctionError,
  decodeTopic,
  dedupeRows,
  normalizeDenials,
  readJsonFile,
  txTouchesContract,
  writeJsonAtomic,
  type EventRow,
  type RadarState,
} from "./core.ts";

const rows: EventRow[] = [
  {
    ledger: 20,
    txHash: "b".repeat(64),
    contractId: "C".repeat(56),
    topic: "payment_enforced",
    data: { usd_value: "5000000" },
    pagingToken: "0002",
  },
  {
    ledger: 10,
    txHash: "a".repeat(64),
    contractId: "C".repeat(56),
    topic: "policy_installed",
    data: {},
    pagingToken: "0001",
  },
];

test("decodes a symbol topic and falls back for non-string topics", () => {
  assert.equal(decodeTopic([nativeToScVal("payment_enforced", { type: "symbol" })]), "payment_enforced");
  assert.equal(decodeTopic([nativeToScVal(7, { type: "u32" })]), "7");
  assert.equal(decodeTopic([]), "unknown");
});

test("deduplicates rows by paging token", () => {
  assert.equal(dedupeRows([...rows, rows[0]!]).length, 2);
});

test("decodes failed invoke_host_function txs from result XDR", () => {
  const failed = new xdr.TransactionResult({
    feeCharged: 100n,
    result: xdr.TransactionResultResult.txFailed([
      xdr.OperationResult.opInner(
        xdr.OperationResultTr.invokeHostFunction(xdr.InvokeHostFunctionResult.invokeHostFunctionTrapped()),
      ),
    ]),
    ext: xdr.TransactionResultExt.v0(),
  }).toXdr("base64");
  assert.deepEqual(decodeInvokeHostFunctionError(failed), {
    source: "failed_tx",
    reason: "InvokeHostFunctionFailed",
    code: null,
  });
  const succeeded = new xdr.TransactionResult({
    feeCharged: 100n,
    result: xdr.TransactionResultResult.txSuccess([
      xdr.OperationResult.opInner(
        xdr.OperationResultTr.invokeHostFunction(xdr.InvokeHostFunctionResult.invokeHostFunctionSuccess(new Uint8Array(32))),
      ),
    ]),
    ext: xdr.TransactionResultExt.v0(),
  }).toXdr("base64");
  assert.equal(decodeInvokeHostFunctionError(succeeded), null);
  assert.equal(decodeInvokeHostFunctionError("not-xdr"), null);
});

test("detects failed transactions touching the policy contract", () => {
  const target = "CBKPDI3DTIY3S4RHNUOTYQGVRD2Z675ITPBYWTZ2OMPAAYDFURX5OGOC";
  const other = "CAJJ7PQL2KSSL74PL4YMJIVSAGFH4B75K4IB6CUDUK3HBOYHAXWQYDK6";
  const metaFor = (contractId: string) => xdr.TransactionMeta.fromXdrObject({
    v: 4,
    v4: {
      ext: { v: 0 },
      txChangesBefore: [],
      operations: [{
        ext: { v: 0 },
        changes: [{
          type: 1,
          updated: {
            lastModifiedLedgerSeq: 1,
            ext: { v: 0 },
            data: {
              type: 6,
              contractData: {
                ext: { v: 0 },
                contract: { type: 1, contractId: StrKey.decodeContract(contractId) },
                key: xdr.ScVal.scvSymbol("k").toXdrObject(),
                val: xdr.ScVal.scvU32(1).toXdrObject(),
                durability: 0,
              },
            },
          },
        }],
        events: [],
      }],
      txChangesAfter: [],
      sorobanMeta: null,
      events: [],
      diagnosticEvents: [],
    },
  });
  const txFor = (contractId: string) => ({ resultMetaXdr: metaFor(contractId) }) as unknown as rpc.Api.TransactionInfo;
  assert.equal(txTouchesContract(txFor(target), target), true);
  assert.equal(txTouchesContract(txFor(other), target), false);
  assert.equal(txTouchesContract({} as rpc.Api.TransactionInfo, target), false);
});

test("builds a deterministic report with denials labeled by source and reason", () => {
  const denials = normalizeDenials([
    { source: "simulation", code: 10 },
    { source: "preflight", reason: "OracleStale", code: 11 },
    { source: "failed_tx", code: 9 },
    { source: "invalid", code: 9 },
  ]);
  const report = buildReport({
    contractId: "C".repeat(56),
    rpcUrl: "https://soroban-testnet.stellar.org",
    startLedger: 1,
    latestLedger: 20,
    rows,
    denials,
    warnings: [],
    generatedAt: "2026-12-25T00:00:00.000Z",
  });
  assert.equal(report.events, 2);
  assert.deepEqual(report.counts, { payment_enforced: 1, policy_installed: 1 });
  assert.deepEqual(report.recent.map((r) => r.ledger), [10, 20]);
  assert.deepEqual(report.denials.bySource, { failed_tx: 1, preflight: 1, simulation: 1 });
  assert.deepEqual(report.denials.byReason, { BudgetExceeded: 1, OracleStale: 1, PriceJump: 1 });
});

test("state file round-trips atomically", () => {
  const dir = mkdtempSync(join(tmpdir(), "leash-radar-"));
  try {
    const path = join(dir, "nested", "state.json");
    const state: RadarState = {
      contractId: "C".repeat(56),
      rpcUrl: "https://soroban-testnet.stellar.org",
      cursor: "0002",
      lastLedger: 20,
      updatedAt: "2026-12-25T00:00:00.000Z",
    };
    assert.equal(readJsonFile<RadarState>(path), null);
    writeJsonAtomic(path, state);
    assert.deepEqual(readJsonFile<RadarState>(path), state);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
