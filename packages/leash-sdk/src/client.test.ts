import assert from "node:assert/strict";
import test from "node:test";
import {
  assertAddress,
  assertNonNegativeAmount,
  assertU32,
  buildDefaultRule,
  buildTransferContext,
} from "./client.ts";
import { scValToNative } from "@stellar/stellar-sdk";

const SMART = "GCGMMQNOD2TFYIWIL5JY6VKPE6VIBR26N5KYUO3R2L6WIH6OX5B7BRKL";
const MERCHANT = "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF";
const TOKEN = "CAEOGPQJ4N6MA2WCMVHCGZFFKV2EOTL3AFLIP6JIYEBUTDQNRTM3OZWH";

test("buildDefaultRule produces a Default rule with no signers", () => {
  const rule = buildDefaultRule(7, "agent");
  assert.deepEqual(rule.context_type, { tag: "Default" });
  assert.equal(rule.id, 7);
  assert.equal(rule.name, "agent");
  assert.equal(rule.valid_until, null);
  assert.deepEqual(rule.signers, []);
});

test("buildTransferContext encodes typed transfer arguments as ScVals", () => {
  const ctx = buildTransferContext({
    smartAccount: SMART,
    merchant: MERCHANT,
    token: TOKEN,
    amount: 5000000n,
  });
  assert.equal(ctx.tag, "Contract");
  const [contractCtx] = ctx.values;
  assert.equal(contractCtx.contract, TOKEN);
  assert.equal(contractCtx.fn_name, "transfer");
  assert.equal(contractCtx.args.length, 3);
  assert.equal(scValToNative(contractCtx.args[0]), SMART);
  assert.equal(scValToNative(contractCtx.args[1]), MERCHANT);
  assert.equal(scValToNative(contractCtx.args[2]), 5000000n);
});

test("boundary validation rejects malformed inputs", () => {
  assert.throws(() => assertAddress("not-an-address", "account"), TypeError);
  assert.throws(() => assertAddress(SMART, "contract"), TypeError);
  assert.throws(() => assertNonNegativeAmount(-1n), TypeError);
  assert.throws(() => assertU32(0x100000000), RangeError);
  assert.throws(() => buildDefaultRule(1, "bad name"), TypeError);
});
