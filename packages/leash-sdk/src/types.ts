export type ReasonCode =
  | "Paused"
  | "AssetNotAllowed"
  | "MerchantNotAllowed"
  | "VelocityExceeded"
  | "ExceedsPerTxCap"
  | "PriceJump"
  | "BudgetExceeded"
  | "OracleStale"
  | "OracleDivergent"
  | "OracleUnavailable"
  | "InvalidConfig"
  | "Overflow"
  | "UnknownContractError";

export type OracleQuote = {
  source: string;
  price: bigint;
  timestamp: bigint;
};

export type PolicyConfig = {
  smartAccount: string;
  contextRuleId: number;
  perTxCapUsd: bigint;
  dailyBudgetUsd: bigint;
  dailyBudgetWindowLedgers: number;
  velocityWindowLedgers: number;
  velocityMaxTxs: number;
  priceJumpBps: number;
  maxOracleDivergenceBps: number;
  maxOracleAgeLedgers: number;
};

export type Decision =
  | { allowed: true; usdValue: bigint; reason?: undefined }
  | { allowed: false; usdValue?: bigint; reason: ReasonCode; detail: string };

export function parsePolicyConfig(value: PolicyConfig): PolicyConfig {
  if (!value.smartAccount || value.contextRuleId < 0) {
    throw new Error("invalid config");
  }
  if (value.perTxCapUsd <= 0n || value.dailyBudgetUsd <= 0n) {
    throw new Error("invalid caps");
  }
  if (value.dailyBudgetWindowLedgers <= 0 || value.velocityWindowLedgers <= 0 || value.velocityMaxTxs <= 0) {
    throw new Error("invalid windows");
  }
  if (value.priceJumpBps < 0 || value.maxOracleDivergenceBps < 0 || value.maxOracleAgeLedgers < 0) {
    throw new Error("invalid bounds");
  }
  return value;
}
