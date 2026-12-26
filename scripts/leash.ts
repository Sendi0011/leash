import { decodeContractError } from "../packages/leash-sdk/src/errors.ts";
import {
  createPolicyClient,
  getPolicyConfig,
  getPolicyState,
} from "../packages/leash-sdk/src/client.ts";

const command = process.argv[2] ?? "help";
const contractId =
  process.env.LEASH_POLICY_CONTRACT_ID ??
  "CDGM5PJMVKICPCO2SKDGSI5LN6WJPZWV6CHLT5E3PRLKZLSAE2QOQAT5";
const rpcUrl = process.env.LEASH_RPC_URL ?? "https://soroban-testnet.stellar.org";
const smartAccount =
  process.env.LEASH_SMART_ACCOUNT ??
  "GCGMMQNOD2TFYIWIL5JY6VKPE6VIBR26N5KYUO3R2L6WIH6OX5B7BRKL";
const ruleId = process.env.LEASH_CONTEXT_RULE_ID
  ? Number(process.env.LEASH_CONTEXT_RULE_ID)
  : 1;

function usage(): void {
  console.log(`leash cli
Usage:
  node --experimental-strip-types scripts/leash.ts status
  node --experimental-strip-types scripts/leash.ts config
  node --experimental-strip-types scripts/leash.ts state
  node --experimental-strip-types scripts/leash.ts radar
  node --experimental-strip-types scripts/leash.ts record-denial <simulation|failed_tx|preflight|rpc_scan_unavailable> <code> [txHash]

Env:
  LEASH_POLICY_CONTRACT_ID  policy contract (default: current testnet deployment)
  LEASH_RPC_URL             Soroban RPC URL
  LEASH_SMART_ACCOUNT       smart account address (default: demo account)
  LEASH_CONTEXT_RULE_ID     context rule id (default: 1)`);
}

function printJson(value: unknown): string {
  return JSON.stringify(value, (_k, v) => (typeof v === "bigint" ? v.toString() : v), 2);
}

function reportResult(label: string, result: unknown, simulationError: string | undefined): void {
  const decoded = decodeContractError(simulationError);
  if (decoded || simulationError) {
    console.error(printJson({ contractId, smartAccount, ruleId, error: decoded ?? simulationError }));
    process.exit(1);
  }
  console.log(printJson({ contractId, smartAccount, ruleId, [label]: result }));
}

if (command === "help" || command === "--help") {
  usage();
  process.exit(0);
}

if (command === "radar") {
  await import("./radar.ts");
  process.exit(0);
}

if (command === "record-denial") {
  const source = process.argv[3];
  const code = Number(process.argv[4]);
  const txHash = process.argv[5];
  if (!source || !["simulation", "failed_tx", "preflight", "rpc_scan_unavailable"].includes(source) || !Number.isInteger(code)) {
    usage();
    process.exit(1);
  }
  const { appendDenial } = await import("../apps/radar/core.ts");
  const path = `${process.cwd()}/apps/radar/denials.json`;
  appendDenial(path, { source: source as any, code, ...(txHash ? { txHash } : {}) });
  console.log(printJson({ recorded: { source, code, ...(txHash ? { txHash } : {}) }, path }));
  process.exit(0);
}

if (command !== "status" && command !== "config" && command !== "state") {
  usage();
  process.exit(1);
}

const client = await createPolicyClient({ contractId, rpcUrl, publicKey: smartAccount });

if (command === "config" || command === "status") {
  const configTx = await getPolicyConfig(client, { smartAccount, contextRuleId: ruleId });
  reportResult("config", configTx.result, configTx.simulation?.error);
  if (command === "status") {
    const stateTx = await getPolicyState(client, { smartAccount, contextRuleId: ruleId });
    reportResult("state", stateTx.result, stateTx.simulation?.error);
  }
} else {
  const stateTx = await getPolicyState(client, { smartAccount, contextRuleId: ruleId });
  reportResult("state", stateTx.result, stateTx.simulation?.error);
}
