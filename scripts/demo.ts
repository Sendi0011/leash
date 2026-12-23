import { preflightPayment } from "../packages/leash-sdk/src/preflight.ts";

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

const allowed = preflightPayment({
  config,
  amount: 9_000_000n,
  tokenDecimals: 7,
  quotes: [
    { source: "oracle-a", price: 100_000_000n, timestamp: 1000n },
    { source: "oracle-b", price: 100_100_000n, timestamp: 1001n },
  ],
  nowUnixSeconds: 1010n,
  dailySpentUsd: 0n,
  txCountInWindow: 0,
  assetAllowed: true,
  merchantAllowed: true,
});

const denied = preflightPayment({
  config,
  amount: 9_000_000n,
  tokenDecimals: 7,
  quotes: [
    { source: "oracle-a", price: 100_000_000n, timestamp: 1000n },
    { source: "oracle-b", price: 120_000_000n, timestamp: 1000n },
  ],
  nowUnixSeconds: 1010n,
  dailySpentUsd: 0n,
  txCountInWindow: 0,
  assetAllowed: true,
  merchantAllowed: true,
});

console.log(JSON.stringify({ allowed, denied }, (_k, v) => typeof v === "bigint" ? v.toString() : v, 2));
