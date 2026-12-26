import { createInterface } from "node:readline";
import { decodeContractError } from "../packages/leash-sdk/src/errors.ts";
import { createPolicyClient, getPolicyConfig, getPolicyState } from "../packages/leash-sdk/src/client.ts";
import { scanOnce } from "./radar.ts";

type JsonRpcRequest = { jsonrpc?: string; id?: string | number | null; method?: string; params?: unknown };
type ToolResult = { content: Array<{ type: "text"; text: string }>; isError?: boolean };

const serverInfo = { name: "leash-mcp", version: "0.1.0" };
const tools = [
  {
    name: "leash_status",
    description: "Read Leash policy config/state for a smart account and context rule. Returns decoded contract errors.",
    inputSchema: {
      type: "object",
      properties: {
        contractId: { type: "string" },
        rpcUrl: { type: "string" },
        smartAccount: { type: "string" },
        contextRuleId: { type: "number" },
      },
      required: ["smartAccount"],
    },
  },
  {
    name: "leash_scan_radar",
    description: "Scan Leash policy contract events from Soroban RPC and write apps/radar/report.json.",
    inputSchema: {
      type: "object",
      properties: {
        contractId: { type: "string" },
        rpcUrl: { type: "string" },
        startLedger: { type: "number" },
        limit: { type: "number" },
      },
    },
  },
] as const;

function text(value: unknown, isError = false): ToolResult {
  return { content: [{ type: "text", text: JSON.stringify(value, (_k, v) => typeof v === "bigint" ? v.toString() : v, 2) }], ...(isError ? { isError: true } : {}) };
}

async function callTool(name: string, args: Record<string, unknown>): Promise<ToolResult> {
  if (name === "leash_status") {
    const contractId = String(args.contractId ?? process.env.LEASH_POLICY_CONTRACT_ID ?? "CDGM5PJMVKICPCO2SKDGSI5LN6WJPZWV6CHLT5E3PRLKZLSAE2QOQAT5");
    const rpcUrl = String(args.rpcUrl ?? process.env.LEASH_RPC_URL ?? "https://soroban-testnet.stellar.org");
    const smartAccount = String(args.smartAccount ?? process.env.LEASH_SMART_ACCOUNT ?? "");
    const contextRuleId = Number(args.contextRuleId ?? process.env.LEASH_CONTEXT_RULE_ID ?? 1);
    if (!smartAccount) return text({ error: "smartAccount is required" }, true);
    const client = await createPolicyClient({ contractId, rpcUrl, publicKey: smartAccount });
    const configTx = await getPolicyConfig(client, { smartAccount, contextRuleId });
    const configErr = decodeContractError(configTx.simulation?.error);
    if (configErr || configTx.simulation?.error) return text({ contractId, smartAccount, contextRuleId, error: configErr ?? configTx.simulation?.error }, true);
    const stateTx = await getPolicyState(client, { smartAccount, contextRuleId });
    const stateErr = decodeContractError(stateTx.simulation?.error);
    if (stateErr || stateTx.simulation?.error) return text({ contractId, smartAccount, contextRuleId, config: configTx.result, error: stateErr ?? stateTx.simulation?.error }, true);
    return text({ contractId, smartAccount, contextRuleId, config: configTx.result, state: stateTx.result });
  }
  if (name === "leash_scan_radar") {
    if (args.contractId) process.env.LEASH_POLICY_CONTRACT_ID = String(args.contractId);
    if (args.rpcUrl) process.env.LEASH_RPC_URL = String(args.rpcUrl);
    if (args.startLedger !== undefined) process.env.LEASH_START_LEDGER = String(args.startLedger);
    if (args.limit !== undefined) process.env.LEASH_EVENT_LIMIT = String(args.limit);
    const report = await scanOnce();
    return text(report);
  }
  return text({ error: `unknown tool: ${name}` }, true);
}

function send(msg: unknown): void {
  process.stdout.write(`${JSON.stringify(msg)}\n`);
}

async function handle(req: JsonRpcRequest): Promise<void> {
  const id = req.id ?? null;
  const method = req.method ?? "";
  try {
    if (method === "initialize") {
      send({ jsonrpc: "2.0", id, result: { protocolVersion: "2024-11-05", capabilities: { tools: {} }, serverInfo } });
      return;
    }
    if (method === "notifications/initialized" || method === "ping") {
      if (req.id !== undefined) send({ jsonrpc: "2.0", id, result: {} });
      return;
    }
    if (method === "tools/list") {
      send({ jsonrpc: "2.0", id, result: { tools } });
      return;
    }
    if (method === "tools/call") {
      const params = (req.params ?? {}) as { name?: string; arguments?: Record<string, unknown> };
      const result = await callTool(String(params.name ?? ""), params.arguments ?? {});
      send({ jsonrpc: "2.0", id, result });
      return;
    }
    if (req.id !== undefined) send({ jsonrpc: "2.0", id, error: { code: -32601, message: `Method not found: ${method}` } });
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err);
    if (req.id !== undefined) send({ jsonrpc: "2.0", id, error: { code: -32000, message } });
  }
}

const rl = createInterface({ input: process.stdin, crlfDelay: Infinity });
rl.on("line", (line) => {
  if (!line.trim()) return;
  void handle(JSON.parse(line) as JsonRpcRequest);
});
