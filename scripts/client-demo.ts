import { Keypair } from "@stellar/stellar-sdk";
import {
  assertAddress,
  buildDefaultRule,
  buildTransferContext,
  createPolicyClient,
  enforcePayment,
  getPolicyConfig,
  installPolicy,
  uninstallPolicy,
  type InstallParams,
} from "../packages/leash-sdk/src/client.ts";

const secretKey = process.env.LEASH_SECRET_KEY;
if (!secretKey) {
  throw new Error("set LEASH_SECRET_KEY to a funded testnet secret key (never commit it)");
}

const contractId = process.env.LEASH_POLICY_CONTRACT_ID ??
  "CDGM5PJMVKICPCO2SKDGSI5LN6WJPZWV6CHLT5E3PRLKZLSAE2QOQAT5";
const rpcUrl = process.env.LEASH_RPC_URL ?? "https://soroban-testnet.stellar.org";
const smartAccount = assertAddress(Keypair.fromSecret(secretKey).publicKey(), "account");
const token = "CAEOGPQJ4N6MA2WCMVHCGZFFKV2EOTL3AFLIP6JIYEBUTDQNRTM3OZWH";
const merchant = "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF";
const rule = buildDefaultRule(902, "ts-client");

const params: InstallParams = {
  assets: new Map([
    [
      token,
      {
        enabled: true,
        is_stable_usd: true,
        oracle_asset: { tag: "Other", values: ["LUSD"] },
        oracle_decimals: 7,
        token_decimals: 7,
      },
    ],
  ]),
  daily_budget_usd: 200000000n,
  daily_budget_window_ledgers: 17280,
  max_oracle_age_ledgers: 100,
  max_oracle_divergence_bps: 100,
  merchants: new Map([[merchant, { allowed: true, is_new: false }]]),
  new_merchant_daily_cap_usd: 1000000n,
  oracle_sources: [],
  paused: false,
  per_tx_cap_usd: 100000000n,
  price_jump_bps: 500,
  stable_depeg_bps: 100,
  velocity_max_txs: 10,
  velocity_window_ledgers: 120,
};

const client = await createPolicyClient({ contractId, rpcUrl, secretKey });
let installed = false;

try {
  const install = await installPolicy(client, { smartAccount, rule, params }).then(
    (tx) => tx.signAndSend(),
  );
  installed = true;
  console.log("install tx:", install.sendTransactionResponse?.hash);

  const context = buildTransferContext({
    smartAccount,
    merchant,
    token,
    amount: 5000000n,
  });
  const enforce = await enforcePayment(client, { smartAccount, rule, context }).then(
    (tx) => tx.signAndSend(),
  );
  console.log("enforce tx:", enforce.sendTransactionResponse?.hash);

  const config = await getPolicyConfig(client, {
    smartAccount,
    contextRuleId: rule.id,
  });
  console.log("configured assets:", config.result?.assets.length);
} finally {
  if (installed) {
    const uninstall = await uninstallPolicy(client, { smartAccount, rule }).then(
      (tx) => tx.signAndSend(),
    );
    console.log("uninstall tx:", uninstall.sendTransactionResponse?.hash);
  }
}
