import {
  Account,
  Address,
  Contract,
  Keypair,
  nativeToScVal,
  Networks,
  Operation,
  rpc,
  scValToNative,
  TransactionBuilder,
  authorizeEntry,
  xdr,
} from "@stellar/stellar-sdk";

const secretKey = process.env.LEASH_SECRET_KEY;
if (!secretKey) {
  throw new Error("set LEASH_SECRET_KEY to a funded testnet secret key (never commit or print it)");
}

const keypair = Keypair.fromSecret(secretKey);
const source = keypair.publicKey();
const smartAccountId = process.env.LEASH_SMART_ACCOUNT_ID ??
  "CA3SA44GKZ2UMBDHUG2ZIE4KE24FWB5EJZWVF2PEHEPDIJZULGGJ53WZ";
const tokenId = process.env.LEASH_TOKEN_ID ??
  "CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC";
const merchant = process.env.LEASH_MERCHANT_ADDRESS ??
  "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF";
const rpcUrl = process.env.LEASH_RPC_URL ?? "https://soroban-testnet.stellar.org";
const networkPassphrase = Networks.TESTNET;
const allowedAmount = 5_000_000n;
const deniedAmount = 10_000_001n;
const targetBalance = 30_000_000n;

const server = new rpc.Server(rpcUrl);
const accountContract = new Contract(smartAccountId);
const tokenContract = new Contract(tokenId);

function txBuilder(account: Account): TransactionBuilder {
  return new TransactionBuilder(account, {
    fee: "100000",
    networkPassphrase,
  }).setTimeout(300);
}

async function freshAccount(): Promise<Account> {
  return server.getAccount(source);
}

async function submit(xdrBlob: string): Promise<string> {
  const tx = TransactionBuilder.fromXDR(xdrBlob, networkPassphrase);
  tx.sign(keypair);
  const response = await server._sendTransaction(tx);
  if (response.status !== "PENDING") {
    const error = (response as { errorResultXdr?: string }).errorResultXdr ?? "";
    throw new Error(`submit failed (${response.status}): ${error}`);
  }
  return response.hash;
}

async function submitUnsigned(account: Account, operation: xdr.Operation): Promise<string> {
  const tx = txBuilder(account).addOperation(operation).build();
  const sim = await server.simulateTransaction(tx);
  if (!rpc.Api.isSimulationSuccess(sim)) {
    throw new Error(`simulation failed: ${JSON.stringify(sim)}`);
  }
  const built = rpc.assembleTransaction(tx, sim).build();
  return submit(built.toXDR());
}

async function waitForTx(hash: string): Promise<rpc.Api.GetTransactionResponse> {
  for (let i = 0; i < 60; i++) {
    const result = await server.getTransaction(hash);
    if (result.status !== "NOT_FOUND") {
      return result;
    }
    await new Promise((resolve) => setTimeout(resolve, 1000));
  }
  throw new Error(`timed out waiting for tx ${hash}`);
}

function formatErrorTopic(json: unknown): string | null {
  if (json === null || typeof json !== "object" || !("error" in json)) {
    return null;
  }
  const err = (json as { error: unknown }).error;
  if (typeof err === "string") {
    return `Error(${err})`;
  }
  if (err !== null && typeof err === "object" && "contract" in err) {
    return `Error(Contract, #${(err as { contract: number }).contract})`;
  }
  if (err !== null && typeof err === "object" && "auth" in err) {
    return `Error(Auth, ${String((err as { auth: unknown }).auth)})`;
  }
  return JSON.stringify(err);
}

function diagnosticSummary(result: rpc.Api.GetTransactionResponse): string {
  const errors: string[] = [];
  for (const diagnostic of result.diagnosticEventsXdr ?? []) {
    for (const topic of diagnostic.event.body.value.topics) {
      const formatted = formatErrorTopic(topic.toJson());
      if (formatted !== null) {
        errors.push(formatted);
      }
    }
  }
  return errors.length > 0 ? errors.join(" | ") : "none";
}

async function readContractValue(method: string): Promise<unknown> {
  const sim = await server.simulateTransaction(
    txBuilder(await freshAccount()).addOperation(accountContract.call(method)).build(),
  );
  if (!rpc.Api.isSimulationSuccess(sim)) {
    throw new Error(`simulating ${method} failed: ${JSON.stringify(sim)}`);
  }
  return scValToNative(sim.result.retval);
}

async function readBalance(): Promise<bigint> {
  const sim = await server.simulateTransaction(
    txBuilder(await freshAccount())
      .addOperation(tokenContract.call("balance", Address.fromString(smartAccountId).toScVal()))
      .build(),
  );
  if (!rpc.Api.isSimulationSuccess(sim)) {
    throw new Error(`simulating balance failed: ${JSON.stringify(sim)}`);
  }
  return BigInt(scValToNative(sim.result.retval));
}

async function gatedTransfer(amount: bigint): Promise<void> {
  const transferOp = tokenContract.call(
    "transfer",
    Address.fromString(smartAccountId).toScVal(),
    Address.fromString(merchant).toScVal(),
    nativeToScVal(amount, { type: "i128" }),
  );
  const tx = txBuilder(await freshAccount()).addOperation(transferOp).build();
  const sim = await server.simulateTransaction(
    tx,
    { cpuInstructions: 2_000_000 },
    "record_allow_nonroot",
  );
  if (!rpc.Api.isSimulationSuccess(sim)) {
    throw new Error(`simulating transfer failed: ${JSON.stringify(sim)}`);
  }
  const auth = await Promise.all(
    (sim.result.auth ?? []).map((entry) =>
      authorizeEntry(
        entry,
        async (_preimage, payload) => ({
          signatureScVal: xdr.ScVal.scvBytes(keypair.sign(payload)),
        }),
        sim.latestLedger + 100,
        networkPassphrase,
      ),
    ),
  );
  if (auth.length === 0) {
    throw new Error("simulation returned no authorization entries");
  }
  const signedTx = txBuilder(await freshAccount())
    .addOperation(Operation.invokeHostFunction({
      func: (transferOp.body.value as xdr.InvokeHostFunctionOp).hostFunction,
      auth,
    }))
    .build();
  const resim = await server.simulateTransaction(signedTx);
  const xdrBlob = rpc.Api.isSimulationSuccess(resim)
    ? rpc.assembleTransaction(signedTx, resim).build().toXDR()
    : rpc.assembleTransaction(tx, sim)
        .clearOperations()
        .addOperation(Operation.invokeHostFunction({
          func: (transferOp.body.value as xdr.InvokeHostFunctionOp).hostFunction,
          auth,
        }))
        .build()
        .toXDR();
  const hash = await submit(xdrBlob);
  const result = await waitForTx(hash);
  console.log(`amount=${amount.toString()} tx=${hash} status=${result.status} diagnostic=${diagnosticSummary(result)}`);
}

const onChainSigner = Buffer.from(await readContractValue("signer") as Uint8Array).toString("hex");
const localSigner = Buffer.from(keypair.rawPublicKey()).toString("hex");
if (onChainSigner !== localSigner) {
  throw new Error("LEASH_SECRET_KEY does not match the smart account's configured signer");
}
const limit = await readContractValue("spend_limit");
console.log(`smart_account=${smartAccountId} signer=${onChainSigner} spend_limit=${limit}`);

const balance = await readBalance();
if (balance < targetBalance) {
  const fundAmount = targetBalance - balance;
  const fundHash = await submitUnsigned(
    await freshAccount(),
    tokenContract.call(
      "transfer",
      Address.fromString(source).toScVal(),
      Address.fromString(smartAccountId).toScVal(),
      nativeToScVal(fundAmount, { type: "i128" }),
    ),
  );
  const fundResult = await waitForTx(fundHash);
  console.log(`fund_amount=${fundAmount.toString()} tx=${fundHash} status=${fundResult.status}`);
}

await gatedTransfer(allowedAmount);
await gatedTransfer(deniedAmount);
console.log(`final_balance=${await readBalance()}`);
