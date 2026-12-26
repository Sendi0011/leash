import { Address, Keypair, Networks, StrKey, nativeToScVal, type xdr } from "@stellar/stellar-sdk";
import {
  Client,
  basicNodeSigner,
  type AssembledTransaction,
  type MethodOptions,
  type SignTransactionLike,
} from "@stellar/stellar-sdk/contract";

export type OracleAsset =
  | { tag: "Stellar"; values: [string] }
  | { tag: "Other"; values: [string] };

export type ContextRuleType =
  | { tag: "Default" }
  | { tag: "CallContract"; values: [string] }
  | { tag: "CreateContract"; values: [string] }
  | { tag: "CreateContractExternalRef"; values: [string, string] };

export type Signer =
  | { tag: "Delegated"; values: [string] }
  | { tag: "External"; values: [string, string] };

export interface ContextRule {
  context_type: ContextRuleType;
  id: number;
  name: string;
  policies: string[];
  policy_ids: number[];
  signer_ids: number[];
  signers: Signer[];
  valid_until: number | null;
}

export interface AssetConfig {
  enabled: boolean;
  is_stable_usd: boolean;
  oracle_asset: OracleAsset;
  oracle_decimals: number;
  token_decimals: number;
}

export interface OracleSource {
  contract: string;
  max_age_ledgers: number;
}

export interface MerchantConfig {
  allowed: boolean;
  is_new: boolean;
}

export interface InstallParams {
  assets: Map<string, AssetConfig>;
  daily_budget_usd: bigint;
  daily_budget_window_ledgers: number;
  max_oracle_age_ledgers: number;
  max_oracle_divergence_bps: number;
  merchants: Map<string, MerchantConfig>;
  new_merchant_daily_cap_usd: bigint;
  oracle_sources: OracleSource[];
  paused: boolean;
  per_tx_cap_usd: bigint;
  price_jump_bps: number;
  stable_depeg_bps: number;
  velocity_max_txs: number;
  velocity_window_ledgers: number;
}

export interface PolicyState {
  baseline_amount: bigint;
  baseline_usd_value: bigint;
  daily_spent_usd: bigint;
  daily_tx_count: number;
  daily_window_ledgers: number;
  daily_window_start: number;
  has_baseline: boolean;
  initialized: boolean;
  velocity_bucket_start: number;
  velocity_count: number;
}

export type LeashContext = {
  tag: "Contract";
  values: [
    {
      args: xdr.ScVal[];
      contract: string;
      fn_name: string;
    },
  ];
};

export interface DecodedInstallParams extends Omit<InstallParams, "assets" | "merchants"> {
  assets: Array<[string, AssetConfig]>;
  merchants: Array<[string, MerchantConfig]>;
}

export interface LeashPolicyContract {
  enforce: (
    args: {
      context: LeashContext;
      authenticated_signers: Signer[];
      context_rule: ContextRule;
      smart_account: string;
    },
    options?: MethodOptions,
  ) => Promise<AssembledTransaction<null>>;
  install: (
    args: {
      install_params: InstallParams;
      context_rule: ContextRule;
      smart_account: string;
    },
    options?: MethodOptions,
  ) => Promise<AssembledTransaction<null>>;
  uninstall: (
    args: {
      context_rule: ContextRule;
      smart_account: string;
    },
    options?: MethodOptions,
  ) => Promise<AssembledTransaction<null>>;
  get_config: (
    args: {
      smart_account: string;
      context_rule_id: number;
    },
    options?: MethodOptions,
  ) => Promise<AssembledTransaction<DecodedInstallParams>>;
  get_state: (
    args: {
      smart_account: string;
      context_rule_id: number;
    },
    options?: MethodOptions,
  ) => Promise<AssembledTransaction<PolicyState>>;
}

export interface PolicyClientOptions {
  contractId: string;
  rpcUrl: string;
  networkPassphrase?: string;
  publicKey?: string;
  secretKey?: string;
  signTransaction?: SignTransactionLike;
}

const U32_MAX = 0xffffffff;

export function assertAddress(value: string, kind: "account" | "contract"): string {
  const valid = kind === "account"
    ? StrKey.isValidEd25519PublicKey(value)
    : StrKey.isValidContract(value);
  if (!valid) {
    throw new TypeError(`expected a valid Stellar ${kind} address`);
  }
  return value;
}

export function assertNonNegativeAmount(value: bigint): bigint {
  if (typeof value !== "bigint" || value < 0n) {
    throw new TypeError("expected a non-negative bigint amount");
  }
  return value;
}

export function assertU32(value: number): number {
  if (!Number.isInteger(value) || value < 0 || value > U32_MAX) {
    throw new RangeError("expected a u32 value");
  }
  return value;
}

export function buildDefaultRule(id: number, name = "leash"): ContextRule {
  assertU32(id);
  if (!/^[a-zA-Z0-9_-]{1,32}$/.test(name)) {
    throw new TypeError("rule name must be 1-32 ASCII letters, digits, _ or -");
  }
  return {
    context_type: { tag: "Default" },
    id,
    name,
    policies: [],
    policy_ids: [],
    signer_ids: [],
    signers: [],
    valid_until: null,
  };
}

export function buildTransferContext(args: {
  smartAccount: string;
  merchant: string;
  token: string;
  amount: bigint;
}): LeashContext {
  assertAddress(args.smartAccount, "account");
  assertAddress(args.merchant, "account");
  assertAddress(args.token, "contract");
  const amount = assertNonNegativeAmount(args.amount);
  return {
    tag: "Contract",
    values: [
      {
        args: [
          Address.fromString(args.smartAccount).toScVal(),
          Address.fromString(args.merchant).toScVal(),
          nativeToScVal(amount, { type: "i128" }),
        ],
        contract: args.token,
        fn_name: "transfer",
      },
    ],
  };
}

function validateInstallParams(params: InstallParams): void {
  if (!(params.assets instanceof Map) || !(params.merchants instanceof Map)) {
    throw new TypeError("assets and merchants must be Maps");
  }
  for (const [token, cfg] of params.assets) {
    assertAddress(token, "contract");
    assertU32(cfg.token_decimals);
    assertU32(cfg.oracle_decimals);
    if (cfg.oracle_asset.tag === "Stellar") {
      assertAddress(cfg.oracle_asset.values[0], "contract");
    }
  }
  for (const [merchant, cfg] of params.merchants) {
    assertAddress(merchant, "account");
    if (typeof cfg.allowed !== "boolean" || typeof cfg.is_new !== "boolean") {
      throw new TypeError("merchant config flags must be booleans");
    }
  }
  for (const source of params.oracle_sources) {
    assertAddress(source.contract, "contract");
    assertU32(source.max_age_ledgers);
  }
  assertNonNegativeAmount(params.per_tx_cap_usd);
  assertNonNegativeAmount(params.new_merchant_daily_cap_usd);
  assertNonNegativeAmount(params.daily_budget_usd);
  assertU32(params.daily_budget_window_ledgers);
  assertU32(params.velocity_window_ledgers);
  assertU32(params.velocity_max_txs);
  assertU32(params.price_jump_bps);
  assertU32(params.stable_depeg_bps);
  assertU32(params.max_oracle_age_ledgers);
  assertU32(params.max_oracle_divergence_bps);
}

export async function createPolicyClient(options: PolicyClientOptions): Promise<Client & LeashPolicyContract> {
  const contractId = assertAddress(options.contractId, "contract");
  const rpcUrl = new URL(options.rpcUrl).toString();
  const networkPassphrase = options.networkPassphrase ?? Networks.TESTNET;
  if (networkPassphrase.length === 0) {
    throw new TypeError("networkPassphrase must not be empty");
  }

  let publicKey = options.publicKey;
  let signTransaction = options.signTransaction;
  if (options.secretKey !== undefined) {
    const keypair = Keypair.fromSecret(options.secretKey);
    publicKey = keypair.publicKey();
    signTransaction = basicNodeSigner(keypair, networkPassphrase);
  }
  if (publicKey !== undefined) {
    assertAddress(publicKey, "account");
  }

  // Client.from reads the deployed spec so custom types are encoded without codegen;
  // generated methods take a single named-args object (https://stellar.github.io/js-stellar-sdk/guides/06-invoke-a-contract).
  return Client.from<LeashPolicyContract>({
    contractId,
    rpcUrl,
    networkPassphrase,
    publicKey,
    signTransaction,
  });
}

export function installPolicy(
  client: Client & LeashPolicyContract,
  args: { smartAccount: string; rule: ContextRule; params: InstallParams },
  options?: MethodOptions,
): Promise<AssembledTransaction<null>> {
  assertAddress(args.smartAccount, "account");
  validateInstallParams(args.params);
  return client.install(
    {
      install_params: args.params,
      context_rule: args.rule,
      smart_account: args.smartAccount,
    },
    options,
  );
}

export function enforcePayment(
  client: Client & LeashPolicyContract,
  args: {
    smartAccount: string;
    rule: ContextRule;
    context: LeashContext;
    authenticatedSigners?: Signer[];
  },
  options?: MethodOptions,
): Promise<AssembledTransaction<null>> {
  assertAddress(args.smartAccount, "account");
  const authenticatedSigners = args.authenticatedSigners ?? [
    { tag: "Delegated", values: [args.smartAccount] },
  ];
  return client.enforce(
    {
      context: args.context,
      authenticated_signers: authenticatedSigners,
      context_rule: args.rule,
      smart_account: args.smartAccount,
    },
    options,
  );
}

export function uninstallPolicy(
  client: Client & LeashPolicyContract,
  args: { smartAccount: string; rule: ContextRule },
  options?: MethodOptions,
): Promise<AssembledTransaction<null>> {
  assertAddress(args.smartAccount, "account");
  return client.uninstall(
    { context_rule: args.rule, smart_account: args.smartAccount },
    options,
  );
}

export function getPolicyConfig(
  client: Client & LeashPolicyContract,
  args: { smartAccount: string; contextRuleId: number },
  options?: MethodOptions,
): Promise<AssembledTransaction<DecodedInstallParams>> {
  assertAddress(args.smartAccount, "account");
  return client.get_config(
    {
      smart_account: args.smartAccount,
      context_rule_id: assertU32(args.contextRuleId),
    },
    options,
  );
}

export function getPolicyState(
  client: Client & LeashPolicyContract,
  args: { smartAccount: string; contextRuleId: number },
  options?: MethodOptions,
): Promise<AssembledTransaction<PolicyState>> {
  assertAddress(args.smartAccount, "account");
  return client.get_state(
    {
      smart_account: args.smartAccount,
      context_rule_id: assertU32(args.contextRuleId),
    },
    options,
  );
}
