import type { ReasonCode } from "./types.ts";

export class LeashSdkError extends Error {
  readonly code: ReasonCode | "SchemaError" | "DecodeError";

  constructor(code: LeashSdkError["code"], message: string) {
    super(message);
    this.code = code;
  }
}

export const CONTRACT_ERROR_NAMES: Readonly<Record<number, string>> = {
  1: "NotInstalled",
  2: "AlreadyInstalled",
  3: "Paused",
  4: "UnsupportedContext",
  5: "AssetNotAllowed",
  6: "MerchantNotAllowed",
  7: "VelocityExceeded",
  8: "ExceedsPerTxCap",
  9: "PriceJump",
  10: "BudgetExceeded",
  11: "OracleStale",
  12: "OracleDivergent",
  13: "OracleUnavailable",
  14: "InvalidConfig",
  15: "Overflow",
};

export type DecodedContractError = {
  code: number;
  name: string;
  message: string;
};

export function decodeContractError(message: string | undefined): DecodedContractError | null {
  if (!message) return null;
  const match = /Error\(Contract,\s*#(\d+)\)/.exec(message);
  if (!match || !match[1]) return null;
  const code = Number(match[1]);
  const name = CONTRACT_ERROR_NAMES[code] ?? "UnknownContractError";
  return { code, name, message };
}
