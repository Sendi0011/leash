import { existsSync, mkdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { dirname } from "node:path";
import { scValToNative, type xdr } from "@stellar/stellar-sdk";
import { decodeContractError } from "../../packages/leash-sdk/src/errors.ts";

export type EventRow = {
  ledger: number;
  txHash: string;
  contractId: string;
  topic: string;
  data: unknown;
  pagingToken: string;
};

export type RadarState = {
  contractId: string;
  rpcUrl: string;
  cursor: string | null;
  lastLedger: number | null;
  updatedAt: string;
};

export type DenialSource = "simulation" | "failed_tx" | "preflight" | "rpc_scan_unavailable";

export type DenialEntry = {
  source: DenialSource;
  reason: string;
  code: number | null;
  txHash?: string;
};

export type RadarReport = {
  contractId: string;
  rpcUrl: string;
  startLedger: number;
  latestLedger: number | null;
  events: number;
  counts: Record<string, number>;
  denials: {
    bySource: Record<string, number>;
    byReason: Record<string, number>;
    entries: DenialEntry[];
  };
  recent: EventRow[];
  warnings: string[];
  generatedAt: string;
};

export function decodeTopic(topic: xdr.ScVal[]): string {
  const first = topic[0];
  if (!first) return "unknown";
  try {
    const native = scValToNative(first);
    return typeof native === "string" ? native : JSON.stringify(native, (_k, v) => typeof v === "bigint" ? v.toString() : v);
  } catch {
    return first.switch().name;
  }
}

export function decodeData(value: xdr.ScVal): unknown {
  try {
    return scValToNative(value);
  } catch {
    return value.toXDR("base64");
  }
}

export function dedupeRows(rows: EventRow[]): EventRow[] {
  const seen = new Set<string>();
  const out: EventRow[] = [];
  for (const row of rows) {
    if (seen.has(row.pagingToken)) continue;
    seen.add(row.pagingToken);
    out.push(row);
  }
  return out;
}

function isDenialSource(value: unknown): value is DenialSource {
  return value === "simulation" || value === "failed_tx" || value === "preflight" || value === "rpc_scan_unavailable";
}

export function normalizeDenials(raw: unknown): DenialEntry[] {
  if (!Array.isArray(raw)) return [];
  const entries: DenialEntry[] = [];
  for (const item of raw) {
    if (typeof item !== "object" || item === null) continue;
    const record = item as Record<string, unknown>;
    if (!isDenialSource(record.source)) continue;
    const code = typeof record.code === "number" && Number.isInteger(record.code) ? record.code : null;
    const named = code === null ? null : decodeContractError(`Error(Contract, #${code})`);
    const reason = typeof record.reason === "string" && record.reason.length > 0
      ? record.reason
      : named?.name ?? "UnknownContractError";
    const txHash = typeof record.txHash === "string" ? record.txHash : undefined;
    entries.push({ source: record.source, reason, code, ...(txHash ? { txHash } : {}) });
  }
  return entries;
}

export function buildReport(args: {
  contractId: string;
  rpcUrl: string;
  startLedger: number;
  latestLedger: number | null;
  rows: EventRow[];
  denials: DenialEntry[];
  warnings: string[];
  generatedAt: string;
}): RadarReport {
  const rows = dedupeRows(args.rows).sort((a, b) => a.ledger - b.ledger);
  const counts = new Map<string, number>();
  for (const row of rows) counts.set(row.topic, (counts.get(row.topic) ?? 0) + 1);
  const bySource = new Map<string, number>();
  const byReason = new Map<string, number>();
  for (const denial of args.denials) {
    bySource.set(denial.source, (bySource.get(denial.source) ?? 0) + 1);
    byReason.set(denial.reason, (byReason.get(denial.reason) ?? 0) + 1);
  }
  return {
    contractId: args.contractId,
    rpcUrl: args.rpcUrl,
    startLedger: args.startLedger,
    latestLedger: args.latestLedger,
    events: rows.length,
    counts: Object.fromEntries([...counts.entries()].sort()),
    denials: {
      bySource: Object.fromEntries([...bySource.entries()].sort()),
      byReason: Object.fromEntries([...byReason.entries()].sort()),
      entries: args.denials,
    },
    recent: rows.slice(-20),
    warnings: args.warnings,
    generatedAt: args.generatedAt,
  };
}

export function readJsonFile<T>(path: string): T | null {
  if (!existsSync(path)) return null;
  return JSON.parse(readFileSync(path, "utf8")) as T;
}

export function writeJsonAtomic(path: string, value: unknown): void {
  mkdirSync(dirname(path), { recursive: true });
  const tmp = `${path}.tmp`;
  writeFileSync(tmp, `${JSON.stringify(value, (_k, v) => typeof v === "bigint" ? v.toString() : v, 2)}\n`);
  renameSync(tmp, path);
}

export function appendDenial(path: string, denial: { source: DenialSource; code: number; txHash?: string; reason?: string }): void {
  const existing = normalizeDenials(readJsonFile<unknown>(path));
  const next = normalizeDenials([...existing, denial]);
  writeJsonAtomic(path, next);
}
