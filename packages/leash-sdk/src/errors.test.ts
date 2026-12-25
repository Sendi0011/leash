import test from "node:test";
import assert from "node:assert/strict";
import { CONTRACT_ERROR_NAMES, decodeContractError } from "./errors.ts";

test("decodes a Soroban host error into a named Leash reason", () => {
  assert.deepEqual(decodeContractError("HostError: Error(Contract, #10)"), {
    code: 10,
    name: "BudgetExceeded",
    message: "HostError: Error(Contract, #10)",
  });
});

test("returns UnknownContractError for an unmapped code", () => {
  const decoded = decodeContractError("HostError: Error(Contract, #999)");
  assert.equal(decoded?.name, "UnknownContractError");
});

test("ignores messages without a contract error code", () => {
  assert.equal(decodeContractError(undefined), null);
  assert.equal(decodeContractError("network timeout"), null);
});

test("covers every code in the contract error enum", () => {
  assert.equal(Object.keys(CONTRACT_ERROR_NAMES).length, 15);
  assert.equal(CONTRACT_ERROR_NAMES[1], "NotInstalled");
  assert.equal(CONTRACT_ERROR_NAMES[15], "Overflow");
});
