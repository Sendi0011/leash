import test from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { nativeToScVal } from "@stellar/stellar-sdk";
import {
  buildReport,
  decodeTopic,
  dedupeRows,
  normalizeDenials,
  readJsonFile,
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
