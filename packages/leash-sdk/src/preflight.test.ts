import test from "node:test";
import assert from "node:assert/strict";
import { amountToUsd, preflightPayment } from "./preflight.ts";

const config = {
  smartAccount: "C".padEnd(56, "A"),
  contextRuleId: 1,
  perTxCapUsd: 10_000_000n,
  dailyBudgetUsd: 100_000_000n,
  dailyBudgetWindowLedgers: 17280,
  velocityWindowLedgers: 120,
  velocityMaxTxs: 5,
  priceJumpBps: 500,
  maxOracleDivergenceBps: 100,
  maxOracleAgeLedgers: 100,
};

test("converts amount to usd scale", () => {
  assert.equal(amountToUsd(12_500_000n, 7, 100_000_000n, 8), 12_500_000n);
});

test("allows fresh convergent payment", () => {
  const d = preflightPayment({
    config,
    amount: 9_000_000n,
    tokenDecimals: 7,
    quotes: [
      { source: "S1", price: 100_000_000n, timestamp: 1000n },
      { source: "S2", price: 100_100_000n, timestamp: 1001n },
    ],
    nowUnixSeconds: 1010n,
    dailySpentUsd: 0n,
    txCountInWindow: 0,
    assetAllowed: true,
    merchantAllowed: true,
  });
  assert.equal(d.allowed, true);
});

test("denies stale oracle", () => {
  const d = preflightPayment({
    config,
    amount: 10_000_000n,
    tokenDecimals: 7,
    quotes: [{ source: "S1", price: 100_000_000n, timestamp: 1n }],
    nowUnixSeconds: 10_000n,
    dailySpentUsd: 0n,
    txCountInWindow: 0,
  });
  assert.equal(d.allowed, false);
  if (!d.allowed) assert.equal(d.reason, "OracleStale");
});

test("denies divergence", () => {
  const d = preflightPayment({
    config,
    amount: 10_000_000n,
    tokenDecimals: 7,
    quotes: [
      { source: "S1", price: 100_000_000n, timestamp: 1000n },
      { source: "S2", price: 110_000_000n, timestamp: 1000n },
    ],
    nowUnixSeconds: 1010n,
    dailySpentUsd: 0n,
    txCountInWindow: 0,
  });
  assert.equal(d.allowed, false);
  if (!d.allowed) assert.equal(d.reason, "OracleDivergent");
});

test("denies budget exceeded", () => {
  const d = preflightPayment({
    config,
    amount: 9_000_000n,
    tokenDecimals: 7,
    quotes: [{ source: "S1", price: 100_000_000n, timestamp: 1000n }],
    nowUnixSeconds: 1010n,
    dailySpentUsd: 95_000_000n,
    txCountInWindow: 0,
  });
  assert.equal(d.allowed, false);
  if (!d.allowed) assert.equal(d.reason, "BudgetExceeded");
});
