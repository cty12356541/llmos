// The Rust test control_host_receipts verifies this same fixture against
// serde_json::to_value(ReceiptDto). Only the Tauri transport is substituted.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { queryControlCommandStatus, submitControl } from "../../src/ipc";
import { createCommandReconciler } from "../../src/store/command-reconciler";

const samples = JSON.parse(
  readFileSync(new URL("../fixtures/control-host-receipts.json", import.meta.url), "utf8"),
);
const actions = [
  "pause-operation", "resume-operation", "cancel-operation",
  "disable-application", "uninstall-application", "pause-operation",
] as const;

function input(index: number) {
  const action = actions[index];
  return {
    action,
    scope: action.endsWith("application") ? "application" as const : "task" as const,
    targetIdHex: "11".repeat(16),
    expectedRevision: 7,
    reason: "workstation test",
  };
}

async function usingHost(
  invoke: (method: string, args: Record<string, unknown>) => unknown,
  exercise: () => Promise<void>,
) {
  const previous = Object.getOwnPropertyDescriptor(globalThis, "window");
  Object.defineProperty(globalThis, "window", {
    configurable: true, value: { __TAURI_INTERNALS__: { invoke } },
  });
  try {
    await exercise();
  } finally {
    if (previous) Object.defineProperty(globalThis, "window", previous);
    else Reflect.deleteProperty(globalThis, "window");
  }
}

test("native write replies settle without a status probe, including the original failure message", async () => {
  assert.equal(samples.length, actions.length);
  for (const [index, sample] of samples.entries()) {
    const calls: string[] = [];
    await usingHost((method, args) => {
      calls.push(method);
      assert.equal(method, "submit_control");
      assert.match(String(args.controlCommandIdHex), /^[0-9a-f]{32}$/);
      return { ...sample, controlCommandIdHex: args.controlCommandIdHex };
    }, async () => {
      const commands = createCommandReconciler();
      const result = await commands.dispatch({ action: input(index) });
      assert.deepEqual(calls, ["submit_control"]);
      assert.equal(commands.isTargetBlockedByUnknown(result.targetKey), false);
      if (sample.outcome.kind === "failure") {
        assert.equal(result.state, "REJECTED");
        assert.equal(result.message, sample.outcome.safe_message);
      } else {
        assert.equal(result.state, "SUCCEEDED");
        assert.equal(result.receipt.outcome.receiptIdHex, sample.outcome.receipt_id_hex);
      }
    });
  }
});

test("camel case remains supported, conflicting native aliases cannot confirm success", async () => {
  const sample = samples[0];
  const receiptIdHex = sample.outcome.receipt_id_hex;
  for (const outcome of [
    { kind: sample.outcome.kind, receiptIdHex },
    { ...sample.outcome, receiptIdHex },
  ]) {
    await usingHost(() => ({ ...sample, outcome }), async () => {
      assert.equal((await submitControl(input(0))).outcome.receiptIdHex, receiptIdHex);
    });
  }
  for (const outcome of [
    { ...sample.outcome, receiptIdHex: "ff".repeat(16) },
    { ...samples[5].outcome, safeMessage: "different message" },
  ]) {
    await usingHost(() => ({ ...sample, outcome }), async () => {
      await assert.rejects(submitControl(input(0)), { code: "CONTROL" });
    });
  }
});

test("status failures retain the native safe message", async () => {
  await usingHost((method) => {
    assert.equal(method, "query_control_command_status");
    return samples[5];
  }, async () => {
    const result = await queryControlCommandStatus(samples[5].controlCommandIdHex);
    assert.equal(result.outcome.safeMessage, "conflict");
  });
});
