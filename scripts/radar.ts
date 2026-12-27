import { createServer } from "node:http";
import { fileURLToPath } from "node:url";
import { dirname, resolve } from "node:path";
import { rpc } from "@stellar/stellar-sdk";
import {
  buildReport,
  decodeData,
  decodeInvokeHostFunctionError,
  decodeTopic,
  dedupeRows,
  normalizeDenials,
  readJsonFile,
  txTouchesContract,
  writeJsonAtomic,
  type DenialEntry,
  type EventRow,
  type RadarReport,
  type RadarState,
} from "../apps/radar/core.ts";

const repoRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const command = process.argv[2] ?? "scan";
const contractId =
  process.env.LEASH_POLICY_CONTRACT_ID ??
  "CBKPDI3DTIY3S4RHNUOTYQGVRD2Z675ITPBYWTZ2OMPAAYDFURX5OGOC";
const rpcUrl = process.env.LEASH_RPC_URL ?? "https://soroban-testnet.stellar.org";
const radarDir = resolve(repoRoot, process.env.LEASH_RADAR_DIR ?? "apps/radar");
const statePath = resolve(radarDir, "state.json");
const reportPath = resolve(radarDir, "report.json");
const denialsPath = resolve(radarDir, "denials.json");
const limit = process.env.LEASH_EVENT_LIMIT ? Number(process.env.LEASH_EVENT_LIMIT) : 200;
const startLedgerEnv = process.env.LEASH_START_LEDGER
  ? Number(process.env.LEASH_START_LEDGER)
  : undefined;
const port = process.env.LEASH_RADAR_PORT ? Number(process.env.LEASH_RADAR_PORT) : 8080;

const server = new rpc.Server(rpcUrl);

function errorMessage(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

async function resolveStartLedger(): Promise<number> {
  if (startLedgerEnv && Number.isFinite(startLedgerEnv)) return startLedgerEnv;
  const latest = await server.getLatestLedger();
  return Math.max(2, latest.sequence - 20000);
}

export async function scanOnce(options?: {
  contractId?: string;
  rpcUrl?: string;
  startLedger?: number;
  limit?: number;
}): Promise<RadarReport> {
  const contractId0 = options?.contractId ?? contractId;
  const rpcUrl0 = options?.rpcUrl ?? rpcUrl;
  const limit0 = options?.limit ?? limit;
  const startLedgerEnv0 = options?.startLedger ?? startLedgerEnv;
  const server0 = options?.rpcUrl ? new rpc.Server(rpcUrl0) : server;
  const warnings: string[] = [];
  const state = readJsonFile<RadarState>(statePath);
  const canResume =
    state !== null &&
    state.contractId === contractId0 &&
    state.rpcUrl === rpcUrl0 &&
    state.cursor !== null &&
    startLedgerEnv0 === undefined;
  const startLedger = startLedgerEnv0 && Number.isFinite(startLedgerEnv0)
    ? startLedgerEnv0
    : Math.max(2, (await server0.getLatestLedger()).sequence - 20000);
  let cursor: string | undefined = canResume ? state?.cursor ?? undefined : undefined;
  const rows: EventRow[] = [];

  for (let i = 0; i < 40; i++) {
    try {
      const res = await server0.getEvents({
        ...(cursor ? { cursor } : { startLedger }),
        filters: [{ type: "contract", contractIds: [contractId0] }],
        limit: 100,
      });
      for (const ev of res.events) {
        const pagingToken = (ev as { id?: string; pagingToken?: string }).id ?? ev.pagingToken;
        if (!pagingToken) continue;
        rows.push({
          ledger: ev.ledger,
          txHash: ev.txHash,
          contractId: ev.contractId?.toString() ?? contractId0,
          topic: decodeTopic(ev.topic),
          data: decodeData(ev.value),
          pagingToken,
        });
      }
      if (rows.length >= limit0 || res.events.length === 0) break;
      const last = res.events[res.events.length - 1] as { id?: string; pagingToken?: string } | undefined;
      const next = last?.id ?? last?.pagingToken;
      if (!next || next === cursor) break;
      cursor = next;
    } catch (err) {
      warnings.push(`getEvents failed: ${errorMessage(err)}`);
      break;
    }
  }

  const unique = dedupeRows(rows);
  const existingDenials = normalizeDenials(readJsonFile<unknown>(denialsPath));
  const scannedDenials: DenialEntry[] = [];
  let latestLedger: number | null = null;
  try {
    latestLedger = (await server0.getLatestLedger()).sequence;
  } catch (err) {
    warnings.push(`getLatestLedger failed: ${errorMessage(err)}`);
  }

  // getTransactions pages forward only, so start from a recent bounded window.
  try {
    const seenTx = new Set(existingDenials.map((d) => d.txHash).filter(Boolean));
    const txStartLedger = latestLedger === null ? startLedger : Math.max(startLedger, latestLedger - 50);
    let txCursor: string | undefined;
    for (let page = 0; page < 20; page++) {
      const txRes = await server0.getTransactions({
        ...(txCursor ? { pagination: { cursor: txCursor, limit: 200 } } : { startLedger: txStartLedger, pagination: { limit: 200 } }),
      });
      for (const tx of txRes.transactions) {
        if (seenTx.has(tx.txHash)) continue;
        if (tx.status !== "FAILED") continue;
        if (!txTouchesContract(tx, contractId0)) continue;
        const decoded = decodeInvokeHostFunctionError(tx.resultXdr.toXdr("base64"));
        if (decoded) {
          scannedDenials.push({ ...decoded, txHash: tx.txHash });
          seenTx.add(tx.txHash);
        }
      }
      if (!txRes.cursor || txRes.cursor === txCursor || txRes.transactions.length === 0) break;
      txCursor = txRes.cursor;
      if (latestLedger !== null && txRes.transactions[txRes.transactions.length - 1]!.ledger >= latestLedger) break;
    }
  } catch (err) {
    warnings.push(`getTransactions failed-tx scan unavailable: ${errorMessage(err)}`);
  }

  const denials = normalizeDenials([...existingDenials, ...scannedDenials]);
  if (scannedDenials.length > 0) writeJsonAtomic(denialsPath, denials);
  const generatedAt = new Date().toISOString();
  const report = buildReport({
    contractId: contractId0,
    rpcUrl: rpcUrl0,
    startLedger,
    latestLedger,
    rows: unique,
    denials,
    warnings,
    generatedAt,
  });

  const nextCursor = unique[unique.length - 1]?.pagingToken ?? state?.cursor ?? null;
  const nextState: RadarState = {
    contractId: contractId0,
    rpcUrl: rpcUrl0,
    cursor: nextCursor,
    lastLedger: unique[unique.length - 1]?.ledger ?? state?.lastLedger ?? null,
    updatedAt: generatedAt,
  };
  writeJsonAtomic(statePath, nextState);
  writeJsonAtomic(reportPath, report);
  return report;
}

function renderDashboard(report: RadarReport): string {
  const counts = Object.entries(report.counts)
    .map(([k, v]) => `<li>${k}: ${v}</li>`)
    .join("");
  const denials = Object.entries(report.denials.byReason)
    .map(([k, v]) => `<li>${k}: ${v}</li>`)
    .join("");
  const recent = report.recent
    .slice(-10)
    .reverse()
    .map((r) => `<li>ledger ${r.ledger} · ${r.topic} · ${r.txHash}</li>`)
    .join("");
  return `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><title>Leash Radar</title></head>
<body>
<h1>Leash Radar</h1>
<p>Contract: ${report.contractId}</p>
<p>Events scanned: ${report.events} · latest ledger: ${report.latestLedger ?? "unknown"} · generated: ${report.generatedAt}</p>
<h2>Event counts</h2><ul>${counts || "<li>none</li>"}</ul>
<h2>Denials by reason (from denial reports)</h2><ul>${denials || "<li>none</li>"}</ul>
<h2>Denials by source</h2><ul>${Object.entries(report.denials.bySource).map(([k, v]) => `<li>${k}: ${v}</li>`).join("") || "<li>none</li>"}</ul>
<h2>Recent events</h2><ul>${recent || "<li>none</li>"}</ul>
<p>JSON: <a href="/report">/report</a> · <a href="/events">/events</a></p>
</body></html>`;
}

async function serve(): Promise<void> {
  let report = await scanOnce();
  const refresh = setInterval(() => {
    void scanOnce().then((next) => { report = next; }).catch((err) => {
      console.error(`radar refresh failed: ${errorMessage(err)}`);
    });
  }, 30_000);

  const http = createServer((req, res) => {
    const path = (req.url ?? "/").split("?")[0];
    if (path === "/report") {
      res.writeHead(200, { "content-type": "application/json" });
      res.end(JSON.stringify(report, (_k, v) => typeof v === "bigint" ? v.toString() : v, 2));
    } else if (path === "/events") {
      res.writeHead(200, { "content-type": "application/json" });
      res.end(JSON.stringify(report.recent, (_k, v) => typeof v === "bigint" ? v.toString() : v, 2));
    } else if (path === "/") {
      res.writeHead(200, { "content-type": "text/html; charset=utf-8" });
      res.end(renderDashboard(report));
    } else {
      res.writeHead(404, { "content-type": "text/plain" });
      res.end("not found");
    }
  });
  http.listen(port, () => console.log(`Leash Radar listening on http://localhost:${port}`));
  process.on("SIGINT", () => { clearInterval(refresh); http.close(() => process.exit(0)); });
}

const isMain = process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (isMain) {
  if (command === "serve") {
    await serve();
  } else if (command === "scan") {
    const report = await scanOnce();
    console.log(JSON.stringify(report, (_k, v) => typeof v === "bigint" ? v.toString() : v, 2));
  } else {
    console.error("usage: node --experimental-strip-types scripts/radar.ts [scan|serve]");
    process.exit(1);
  }
}
