import type { ReasonCode } from "./types.ts";

export class LeashSdkError extends Error {
  readonly code: ReasonCode | "SchemaError" | "DecodeError";

  constructor(code: LeashSdkError["code"], message: string) {
    super(message);
    this.code = code;
  }
}
