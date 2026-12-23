import { parsePolicyConfig, type Decision, type OracleQuote, type PolicyConfig } from "./types.ts";
import { LeashSdkError } from "./errors.ts";

export function amountToUsd(
  amount: bigint,
  tokenDecimals: number,
  price: bigint,
  oracleDecimals: number,
  usdScaleDecimals = 7,
): bigint {
  if (amount < 0n || price <= 0n || tokenDecimals < 0 || oracleDecimals < 0 || usdScaleDecimals < 0) {
    throw new LeashSdkError("InvalidConfig", "invalid amount/price/decimals");
  }
  const tokenScale = 10n ** BigInt(tokenDecimals);
  const oracleScale = 10n ** BigInt(oracleDecimals);
  const usdScale = 10n ** BigInt(usdScaleDecimals);
  return (amount * price * usdScale) / (tokenScale * oracleScale);
}

export function median(values: bigint[]): bigint | null {
  if (values.length === 0) return null;
  const sorted = [...values].sort((a, b) => (a < b ? -1 : a > b ? 1 : 0));
  const mid = Math.floor(sorted.length / 2);
  if (sorted.length % 2 === 1) return sorted[mid] ?? null;
  const left = sorted[mid - 1];
  const right = sorted[mid];
  if (left === undefined || right === undefined) return null;
  return (left + right) / 2n;
}

export function preflightPayment(input: {
  config: PolicyConfig;
  amount: bigint;
  tokenDecimals: number;
  quotes: OracleQuote[];
  nowUnixSeconds: bigint;
  dailySpentUsd: bigint;
  txCountInWindow: number;
  baselineUnitUsdScaled?: bigint;
  currentUnitUsdScaled?: bigint;
  paused?: boolean;
  assetAllowed?: boolean;
  merchantAllowed?: boolean;
}): Decision {
  const config = parsePolicyConfig(input.config);
  if (input.paused) return { allowed: false, reason: "Paused", detail: "policy paused" };
  if (input.assetAllowed === false) return { allowed: false, reason: "AssetNotAllowed", detail: "asset not allowlisted" };
  if (input.merchantAllowed === false) return { allowed: false, reason: "MerchantNotAllowed", detail: "merchant not allowlisted" };
  if (input.txCountInWindow >= config.velocityMaxTxs) {
    return { allowed: false, reason: "VelocityExceeded", detail: "velocity window exhausted" };
  }
  if (input.quotes.length === 0) return { allowed: false, reason: "OracleUnavailable", detail: "no oracle quotes" };

  const fresh: bigint[] = [];
  for (const q of input.quotes) {
    if (q.timestamp > input.nowUnixSeconds) return { allowed: false, reason: "OracleStale", detail: "oracle timestamp in future" };
    const age = input.nowUnixSeconds - q.timestamp;
    const maxAge = BigInt(config.maxOracleAgeLedgers) * 5n;
    if (maxAge > 0n && age > maxAge) continue;
    fresh.push(q.price);
  }
  if (fresh.length === 0) return { allowed: false, reason: "OracleStale", detail: "all oracle quotes stale" };
  if (input.quotes.length > 1 && fresh.length < 2) return { allowed: false, reason: "OracleUnavailable", detail: "insufficient fresh oracle sources" };

  const med = median(fresh);
  if (med === null || med <= 0n) return { allowed: false, reason: "OracleUnavailable", detail: "median unavailable" };
  for (const px of fresh) {
    const diff = px > med ? px - med : med - px;
    const bps = (diff * 10_000n) / med;
    if (bps > BigInt(config.maxOracleDivergenceBps)) {
      return { allowed: false, reason: "OracleDivergent", detail: "oracle divergence above threshold" };
    }
  }

  const usdValue = amountToUsd(input.amount, input.tokenDecimals, med, 8);
  if (usdValue > config.perTxCapUsd) return { allowed: false, usdValue, reason: "ExceedsPerTxCap", detail: "per-tx cap exceeded" };

  if (input.baselineUnitUsdScaled !== undefined && input.currentUnitUsdScaled !== undefined) {
    if (input.baselineUnitUsdScaled <= 0n || input.currentUnitUsdScaled <= 0n) {
      return { allowed: false, usdValue, reason: "PriceJump", detail: "invalid baseline/current price" };
    }
    const diff = input.currentUnitUsdScaled > input.baselineUnitUsdScaled
      ? input.currentUnitUsdScaled - input.baselineUnitUsdScaled
      : input.baselineUnitUsdScaled - input.currentUnitUsdScaled;
    const bps = (diff * 10_000n) / input.baselineUnitUsdScaled;
    if (bps > BigInt(config.priceJumpBps)) return { allowed: false, usdValue, reason: "PriceJump", detail: "price jump exceeded" };
  }

  if (input.dailySpentUsd + usdValue > config.dailyBudgetUsd) {
    return { allowed: false, usdValue, reason: "BudgetExceeded", detail: "daily budget exceeded" };
  }
  return { allowed: true, usdValue };
}
