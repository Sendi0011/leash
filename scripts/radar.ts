import { rpc, scValToNative, xdr } from "@stellar/stellar-sdk";

type EventRow = {
  ledger: number;
  txHash: string;
  contractId: string;
  topic: string;
  data: unknown;
};

const contractId =
  process.env.LEASH_POLICY_CONTRACT_ID ??
  "CDGM5PJMVKICPCO2SKDGSI5LN6WJPZWV6CHLT5E3PRLKZLSAE2QOQAT5";
const rpcUrl = process.env.LEASH_RPC_URL ?? "https://soroban-testnet.stellar.org";
const limit = process.env.LEASH_EVENT_LIMIT ? Number(process.env.LEASH_EVENT_LIMIT) : 200;
const startLedgerEnv = process.env.LEASH_START_LEDGER
  ? Number(process.env.LEASH_START_LEDGER)
  : undefined;

const server = new rpc.Server(rpcUrl);

function decodeTopic(topic: xdr.ScVal[]): string {
  const first = topic[0];
  if (!first) return "unknown";
  try {
    const native = scValToNative(first);
    return typeof native === "string" ? native : JSON.stringify(native);
  } catch {
    return first.switch().name;
  }
}

function decodeData(value: xdr.ScVal): unknown {
  try {
    return scValToNative(value);
  } catch {
    return value.toXDR("base64");
  }
}

async function resolveStartLedger(): Promise<number> {
  if (startLedgerEnv && Number.isFinite(startLedgerEnv)) return startLedgerEnv;
  const latest = await server.getLatestLedger();
  // Default to a wide recent window; RPC retention is limited.
  return Math.max(2, latest.sequence - 20000);
}

async function scanEvents(): Promise<{ rows: EventRow[]; startLedger: number }> {
  const startLedger = await resolveStartLedger();
  let cursor: string | undefined;
  const rows: EventRow[] = [];
  for (let i = 0; i < 40; i++) {
    const res = await server.getEvents({
      ...(cursor ? { cursor } : { startLedger }),
      filters: [{ type: "contract", contractIds: [contractId] }],
      limit: 100,
    });
    for (const ev of res.events) {
      rows.push({
        ledger: ev.ledger,
        txHash: ev.txHash,
        contractId: ev.contractId?.toString() ?? contractId,
        topic: decodeTopic(ev.topic),
        data: decodeData(ev.value),
      });
      if (rows.length >= limit) return { rows, startLedger };
    }
    if (res.events.length === 0 || !res.latestLedger) break;
    cursor = res.events[res.events.length - 1]?.pagingToken;
    if (!cursor) break;
  }
  return { rows, startLedger };
}

const { rows, startLedger } = await scanEvents();
const counts = new Map<string, number>();
for (const row of rows) counts.set(row.topic, (counts.get(row.topic) ?? 0) + 1);

const summary = {
  contractId,
  rpcUrl,
  startLedger,
  events: rows.length,
  counts: Object.fromEntries([...counts.entries()].sort()),
  recent: rows.slice(-20),
};

console.log(JSON.stringify(summary, (_k, v) => (typeof v === "bigint" ? v.toString() : v), 2));
