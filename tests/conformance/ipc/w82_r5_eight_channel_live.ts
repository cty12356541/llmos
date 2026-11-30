/**
 * Live TypeScript client against a mounted system-control-daemon.
 *
 * Proves ServiceDirectory offers all eight daemon channels and the frozen
 * channel/wait/operation paths still answer. With
 * `--provision-service-capabilities` and `--provision-llm-root`, the operator
 * principal receives purpose-bound session slots and a host-limited LLM root
 * account: query_budget and blob mint/read/release must succeed.
 * `--llm-model-price local-qwen` must get llm_chat past the empty price
 * table. A closed discovered allowlist that does not offer `local-qwen`
 * fails before an attempt fence. A completed provider reply is also accepted.
 * `--register-llm-child` is a host registration; attenuate selectors
 * name that child and the child's query_budget reads the attenuated account.
 * list_tools and invoke_tool run the in-tree `nlos-wasm-sandbox-host` against
 * a guest that exports the catalog and a `run` entry returning JSON `42`.
 * A mint whose command_proof signature has one flipped byte must be rejected
 * before the successful mint/read/release.
 */
import assert from "node:assert/strict";
import { spawn, spawnSync, type ChildProcess } from "node:child_process";
import { createHash, randomBytes } from "node:crypto";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { SabiErrorCode } from "../../../gen/typescript/nlos/sabi/v1/envelope_pb.ts";
import {
  BlobReferenceClient,
  BlobReferenceError,
  BlobReferenceValidationError,
  Ed25519Signer,
  LlmGatewayClient,
  LlmGatewayError,
  OperationClient,
  OperationControlError,
  SabiServiceError,
  ServiceDirectoryClient,
  ToolSandboxClient,
  WaitClient,
  connectAuthenticatedSession,
} from "../../../sdk/typescript/src/index.ts";

const ROOT = fileURLToPath(new URL("../../..", import.meta.url));
function filled(byte: number, length = 16): Uint8Array {
  return new Uint8Array(length).fill(byte);
}

const CHILD_APPLICATION = filled(0x31);
const CHILD_PROCESS = filled(0x32);
const CHILD_SESSION = filled(0x33);
const PARENT_PROCESS = filled(0x34);
const CATALOG_JSON =
  '[{"name":"echo","summary":"catalog","effect_class":"READ_ONLY","input_schema_json":"{}"}]';

function hexId(bytes: Uint8Array): string {
  return Buffer.from(bytes).toString("hex");
}

class TamperedCommandSigner extends Ed25519Signer {
  override sign(message: Uint8Array): Uint8Array {
    const signature = super.sign(message);
    signature[0] ^= 0xff;
    return signature;
  }
}

function childRegistrationFlag(): string {
  return `${hexId(CHILD_APPLICATION)}:${hexId(CHILD_PROCESS)}:1:${hexId(CHILD_SESSION)}`;
}

function daemonBinary(): string {
  const targetRoot = process.env.CARGO_TARGET_DIR ?? join(ROOT, "target");
  const name = process.platform === "win32"
    ? "system-control-daemon.exe"
    : "system-control-daemon";
  const binary = join(targetRoot, "debug", name);
  return binary;
}

function ensureDaemonBinary(): string {
  const binary = daemonBinary();
  const probe = spawnSync(binary, ["--help"], { encoding: "utf8" });
  if (probe.status === 2) {
    return binary;
  }
  const build = spawnSync(
    "cargo",
    ["build", "-p", "nlos-system-control", "--features", "daemon", "--bin", "system-control-daemon"],
    { cwd: ROOT, encoding: "utf8", env: process.env },
  );
  if (build.status !== 0) {
    throw new Error(`daemon build failed: ${build.stderr}`);
  }
  return binary;
}

function wasmHostBinary(): string {
  const targetRoot = process.env.CARGO_TARGET_DIR ?? join(ROOT, "target");
  const name = process.platform === "win32"
    ? "nlos-wasm-sandbox-host.exe"
    : "nlos-wasm-sandbox-host";
  return join(targetRoot, "debug", name);
}

function ensureWasmHost(): string {
  const binary = wasmHostBinary();
  if (!existsSync(binary)) {
    const build = spawnSync(
      "cargo",
      ["build", "-p", "nlos-wasm-sandbox", "--bin", "nlos-wasm-sandbox-host"],
      { cwd: ROOT, encoding: "utf8", env: process.env },
    );
    if (build.status !== 0) {
      throw new Error(`wasm host build failed: ${build.stderr}`);
    }
  }
  if (!existsSync(binary)) {
    throw new Error(`wasm host binary missing: ${binary}`);
  }
  chmodSync(binary, 0o755);
  return binary;
}

function catalogWat(catalog: string): string {
  const escaped = Buffer.from(catalog, "utf8")
    .toString("hex")
    .replace(/../g, (pair) => `\\${pair}`);
  const result = Buffer.from("42", "utf8")
    .toString("hex")
    .replace(/../g, (pair) => `\\${pair}`);
  return [
    "(module",
    '  (import "wasi_snapshot_preview1" "fd_write" (func $write (param i32 i32 i32 i32) (result i32)))',
    '  (memory (export "memory") 1)',
    `  (data (i32.const 32) "${escaped}")`,
    `  (data (i32.const 512) "${result}")`,
    '  (func (export "__nlos_tool_catalog__") (result i32)',
    "    (i32.store (i32.const 0) (i32.const 32))",
    `    (i32.store (i32.const 4) (i32.const ${Buffer.byteLength(catalog)}))`,
    "    (drop (call $write (i32.const 1) (i32.const 0) (i32.const 1) (i32.const 12)))",
    "    (i32.const 0))",
    '  (func (export "run") (result i32)',
    "    (i32.store (i32.const 16) (i32.const 512))",
    "    (i32.store (i32.const 20) (i32.const 2))",
    "    (drop (call $write (i32.const 1) (i32.const 16) (i32.const 1) (i32.const 28)))",
    "    (i32.const 0))",
    ")",
    "",
  ].join("\n");
}

function mountLayout(root: string, host: string): string[] {
  const artifact = join(root, "catalog.wat");
  const workspace = join(root, "workspace");
  const manifest = join(root, "tools.manifest");
  writeFileSync(artifact, catalogWat(CATALOG_JSON));
  mkdirSync(workspace);
  writeFileSync(join(workspace, "probe.bin"), "probe");
  writeFileSync(
    manifest,
    [
      "registration 00112233445566778899aabbccddeeff 0102030405060708090a0b0c0d0e0f10 1",
      `artifact ${artifact}`,
      "tool echo run 3000 10",
      "",
    ].join("\n"),
  );
  const seed = join(root, "client.seed");
  writeFileSync(seed, Buffer.from(randomBytes(32)).toString("hex") + "\n");
  chmodSync(seed, 0o600);
  return [
    "--operator-key-file",
    seed,
    "--identity-key-file",
    seed,
    "--provision-service-capabilities",
    "--provision-llm-root",
    "--llm-model-price",
    "local-qwen",
    "--register-llm-child",
    childRegistrationFlag(),
    "--enable-llm-gateway",
    "--wasm-sandbox-host",
    host,
    "--tool-registry-manifest",
    manifest,
    "--workspace-root",
    workspace,
    "--workspace-id",
    "09".repeat(16),
    "--workspace-namespace",
    "08".repeat(16),
    "--workspace-revision",
    "1",
  ];
}

async function readReady(
  daemon: ChildProcess,
): Promise<{ principal: Uint8Array; line: string }> {
  const stdout = daemon.stdout;
  if (stdout === null) {
    throw new Error("daemon stdout is not piped");
  }
  let buffered = "";
  const principal = await new Promise<string>((resolve, reject) => {
    const timer = setTimeout(() => reject(new Error("daemon READY timeout")), 30_000);
    stdout.on("data", (chunk: Buffer) => {
      buffered += chunk.toString("utf8");
      const ready = buffered.split("\n").find((line) => line.startsWith("READY "));
      if (ready) {
        clearTimeout(timer);
        resolve(ready.trim());
      }
    });
    daemon.on("exit", (code) => {
      clearTimeout(timer);
      reject(new Error(`daemon exited ${code} before READY`));
    });
  });
  const field = principal.split(" ").find((part) => part.startsWith("principal="));
  const hex = field?.slice("principal=".length) ?? "";
  if (!/^[0-9a-f]{32}$/.test(hex)) {
    throw new Error(`READY missing principal: ${principal}`);
  }
  return { principal: Uint8Array.from(Buffer.from(hex, "hex")), line: principal };
}

async function expectServiceError(
  run: () => Promise<unknown>,
  errorType: new (...args: never[]) => SabiServiceError,
  code: SabiErrorCode,
  snippet: string,
): Promise<string> {
  try {
    await run();
  } catch (error) {
    if (!(error instanceof errorType)) {
      throw error;
    }
    assert.equal(error.code, code, error.safeMessage);
    if (snippet.length > 0) {
      assert.ok(error.safeMessage.includes(snippet), error.safeMessage);
    }
    return error.safeMessage;
  }
  throw new Error(`expected ${errorType.name}`);
}

async function main(): Promise<void> {
  const binary = ensureDaemonBinary();
  const host = ensureWasmHost();
  const root = mkdtempSync(join(tmpdir(), "nlos-w82-ts-live-"));
  const auth = join(root, "auth.sock");
  const plain = join(root, "plain.sock");
  const state = join(root, "state");
  mkdirSync(state);
  const seedPath = join(root, "client.seed");
  const daemon = spawn(
    binary,
    [
      "--root",
      state,
      "--auth-socket",
      auth,
      "--plain-socket",
      plain,
      ...mountLayout(root, host),
    ],
    { cwd: ROOT, stdio: ["ignore", "pipe", "pipe"] },
  );
  let stderr = "";
  daemon.stderr.on("data", (chunk: Buffer) => {
    stderr += chunk.toString("utf8");
  });
  try {
    const ready = await readReady(daemon);
    const childIdentity = parseLlmChild(ready.line);
    assert.equal(
      `${hexId(childIdentity.application)}:${hexId(childIdentity.process)}:${childIdentity.generation}:${hexId(childIdentity.session)}`,
      childRegistrationFlag(),
    );
    const seed = Uint8Array.from(
      Buffer.from(readFileHex(seedPath), "hex"),
    );
    const signer = new Ed25519Signer(seed);
    const { client: rpc, identity } = await connectAuthenticatedSession(
      auth,
      signer,
      ready.principal,
      {
        applicationId: childIdentity.application,
        processId: PARENT_PROCESS,
        processGeneration: 1n,
      },
    );
    try {
      const directory = ServiceDirectoryClient.fromClient(rpc, identity);
      const requirements = [
        { service: "system_control", schemaName: "nlos.sabi.SystemControl", major: 1, minimumMinor: 0 },
        { service: "channel", schemaName: "nlos.sabi.ChannelControl", major: 1, minimumMinor: 0 },
        WaitClient.serviceRequirement(),
        OperationClient.serviceRequirement(),
        { service: "service_directory", schemaName: "nlos.sabi.ServiceDirectory", major: 1, minimumMinor: 0 },
        LlmGatewayClient.serviceRequirement(),
        ToolSandboxClient.serviceRequirement(),
        BlobReferenceClient.serviceRequirement(),
      ];
      const offered: string[] = [];
      for (const requirement of requirements) {
        const binding = await directory.negotiate(requirement);
        assert.equal(binding.candidate?.service, requirement.service);
        offered.push(requirement.service);
      }
      assert.equal(offered.length, 8);

      const waits = new WaitClient(rpc, { identity });
      const listed = await waits.listWaits();
      assert.equal(listed.waits.length, 0);
      const operations = new OperationClient(rpc, { identity });
      await assert.rejects(
        operations.query({ operationId: filled(0xee), generation: 1n }),
        (error: unknown) =>
          error instanceof OperationControlError &&
          error.code === SabiErrorCode.NOT_FOUND,
      );

      const caps = parseServiceCaps(ready.line);
      const llmCap = requireCap(caps, "llm_gateway");
      const toolCap = requireCap(caps, "tool_sandbox");
      const blobCap = requireCap(caps, "blob_reference");
      const deadline = { deadlineMonotonicNs: futureDeadlineNs() };
      const validUntilMs = BigInt(Date.now() + 60_000);
      const idempotencyKey = filled(0x44);
      const handles = (cap: ServiceCap) => [
        { slot: cap.slot, generation: cap.generation },
      ];
      const llm = new LlmGatewayClient(rpc, {
        identity,
        capabilityHandles: handles(llmCap),
      });
      const tools = new ToolSandboxClient(rpc, {
        identity,
        capabilityHandles: handles(toolCap),
      });
      const scope = {
        workspaceId: filled(0x09),
        namespaceId: filled(0x08),
        workspaceRevision: 1n,
        sourceCapabilityId: blobCap.id,
        sourceCapabilityGeneration: blobCap.generation,
      };
      const blobs = new BlobReferenceClient(rpc, {
        identity,
        capabilityHandles: handles(blobCap),
        commandSigner: signer,
        commandScope: scope,
      });
      const unbound = new BlobReferenceClient(rpc, {
        identity,
        capabilityHandles: [],
        commandSigner: signer,
        commandScope: scope,
      });
      const unsigned = new BlobReferenceClient(rpc, { identity });
      const fileDigest = Uint8Array.from(createHash("sha256").update("probe").digest());
      const mintParams = {
        pathHandle: "probe.bin",
        fileDigestSha256: fileDigest,
        sizeBytes: 5n,
        maxReads: 1n,
        maxChunkBytes: 64n,
        validUntilMs,
        recipientPrincipalId: ready.principal,
      };
      await assert.rejects(
        unsigned.mintReference(mintParams, deadline),
        (error: unknown) =>
          error instanceof BlobReferenceValidationError &&
          error.code === "MISSING_COMMAND_PROOF",
      );
      await expectServiceError(
        () => unbound.mintReference(mintParams, deadline),
        BlobReferenceError,
        SabiErrorCode.RIGHTS,
        "command proof source",
      );

      const budget = await llm.queryBudget(deadline);
      assert.equal(budget.remaining?.apiCalls, 10_000n);
      const childLimit = {
        apiCalls: 1n,
        promptTokens: 1n,
        completionTokens: 1n,
        totalTokens: 2n,
        costMicrocredits: 1n,
      };
      await expectServiceError(
        () =>
          llm.attenuateBudget(
            {
              childLimit,
              validUntilMs,
              childProcessId: childIdentity.process,
              childSessionId: filled(0x99),
            },
            { ...deadline, idempotencyKey: filled(0x45) },
          ),
        LlmGatewayError,
        SabiErrorCode.NOT_FOUND,
        "not registered",
      );
      const attenuated = await llm.attenuateBudget(
        {
          childLimit,
          validUntilMs,
          childProcessId: childIdentity.process,
          childSessionId: childIdentity.session,
          childPrincipalId: ready.principal,
        },
        { ...deadline, idempotencyKey: filled(0x47) },
      );
      assert.equal(attenuated.grantedLimit?.apiCalls, 1n);
      const childLink = await connectAuthenticatedSession(
        auth,
        signer,
        ready.principal,
        {
          applicationId: childIdentity.application,
          processId: childIdentity.process,
          processGeneration: childIdentity.generation,
        },
      );
      let childRemaining = 0n;
      try {
        const childLlm = new LlmGatewayClient(childLink.client, {
          identity: childLink.identity,
          capabilityHandles: handles(llmCap),
        });
        const childBudget = await childLlm.queryBudget(deadline);
        assert.equal(childBudget.limit?.apiCalls, 1n);
        childRemaining = childBudget.remaining?.apiCalls ?? 0n;
        assert.equal(childRemaining, 1n);
      } finally {
        childLink.client.close();
      }
      const parentAfter = await llm.queryBudget(deadline);
      assert.equal(parentAfter.limit?.apiCalls, 10_000n);
      assert.equal(parentAfter.remaining?.apiCalls, 10_000n);
      let chat = "ok";
      try {
        const result = await llm.llmChat(
          {
            model: "local-qwen",
            turns: [{ role: "user", content: "ping" }],
            maxOutputTokens: 16,
          },
          { ...deadline, idempotencyKey },
        );
        chat = `ok:api=${result.usage?.apiCalls ?? 0n}`;
      } catch (error) {
        if (!(error instanceof LlmGatewayError)) {
          throw error;
        }
        assert.equal(error.safeMessage.includes("no supported price"), false, error.safeMessage);
        assert.equal(error.safeMessage.includes("no provisioned account"), false, error.safeMessage);
        assert.equal(
          error.safeMessage.includes("provider effect requires reconciliation"),
          false,
          error.safeMessage,
        );
        const knownProviderStop = [
          "provider does not offer this model",
          "provider call failed",
        ].some((snippet) => error.safeMessage.includes(snippet));
        assert.equal(knownProviderStop, true, error.safeMessage);
        chat = describeFailure(error);
      }
      const catalog = await tools.listTools(deadline);
      assert.equal(catalog.tools.length, 1);
      assert.equal(catalog.tools[0]?.name, "echo");
      const invoked = await tools.invokeTool(
        { tool: "echo", argumentsJson: "{}" },
        { ...deadline, idempotencyKey: filled(0x48) },
      );
      assert.equal(invoked.outputJson, "42");
      const wrongDigest = Uint8Array.from(fileDigest);
      wrongDigest[0] ^= 0xff;
      await expectServiceError(
        () =>
          blobs.mintReference(
            { ...mintParams, fileDigestSha256: wrongDigest },
            { ...deadline, idempotencyKey: filled(0x46) },
          ),
        BlobReferenceError,
        SabiErrorCode.INVALID_ARGUMENT,
        "differs from its mint-time commitment",
      );
      const tampered = new BlobReferenceClient(rpc, {
        identity,
        capabilityHandles: handles(blobCap),
        commandSigner: new TamperedCommandSigner(seed),
        commandScope: scope,
      });
      await expectServiceError(
        () =>
          tampered.mintReference(mintParams, {
            ...deadline,
            idempotencyKey: filled(0x49),
          }),
        BlobReferenceError,
        SabiErrorCode.DURABILITY,
        "Blob capability authority failed",
      );
      const minted = await blobs.mintReference(mintParams, deadline);
      assert.equal(minted.referenceId.byteLength, 16);
      const read = await blobs.readReference(
        {
          referenceId: minted.referenceId,
          offset: 0n,
          lengthBytes: 64n,
        },
        deadline,
      );
      assert.equal(read.chunk.byteLength, 5);
      await blobs.releaseReference(minted.referenceId, deadline);
      console.log(
        `[w82-r5-ts-live] PASS offered=${offered.join(",")} query_budget=ok attenuate=ok child_remaining=${childRemaining} parent_remaining=10000 llm_chat=${JSON.stringify(chat)} list_tools=ok:1 invoke_tool=ok:${invoked.outputJson} wrong_digest=ok tampered_proof=ok mint=ok read=ok release=ok`,
      );
    } finally {
      rpc.close();
    }
  } catch (error) {
    throw new Error(`${error instanceof Error ? error.message : String(error)}\n${stderr}`);
  } finally {
    if (daemon.exitCode === null) {
      daemon.kill("SIGTERM");
      await new Promise((resolve) => daemon.once("exit", resolve));
    }
  }
}

interface ServiceCap {
  slot: bigint;
  generation: bigint;
  id: Uint8Array;
}

function parseServiceCaps(line: string): Map<string, ServiceCap> {
  const field = line.split(" ").find((part) => part.startsWith("service_caps="));
  const value = field?.slice("service_caps=".length) ?? "";
  const caps = new Map<string, ServiceCap>();
  if (value.length === 0 || value === "none") {
    return caps;
  }
  for (const entry of value.split(",")) {
    const [service, slot, id, generation] = entry.split(":");
    if (
      service === undefined ||
      slot === undefined ||
      id === undefined ||
      generation === undefined ||
      !/^[0-9a-f]{32}$/.test(id)
    ) {
      throw new Error(`bad service cap ${entry}`);
    }
    caps.set(service, {
      slot: BigInt(slot),
      generation: BigInt(generation),
      id: Uint8Array.from(Buffer.from(id, "hex")),
    });
  }
  return caps;
}

interface LlmChildIdentity {
  application: Uint8Array;
  process: Uint8Array;
  generation: bigint;
  session: Uint8Array;
}

function parseLlmChild(line: string): LlmChildIdentity {
  const field = line.split(" ").find((part) => part.startsWith("llm_child="));
  const value = field?.slice("llm_child=".length) ?? "";
  const [application, processId, generation, session] = value.split(":");
  if (
    application === undefined ||
    processId === undefined ||
    generation === undefined ||
    session === undefined ||
    !/^[0-9a-f]{32}$/.test(application) ||
    !/^[0-9a-f]{32}$/.test(processId) ||
    !/^[0-9a-f]{32}$/.test(session) ||
    !/^[1-9][0-9]*$/.test(generation)
  ) {
    throw new Error(`READY missing llm child: ${line}`);
  }
  return {
    application: Uint8Array.from(Buffer.from(application, "hex")),
    process: Uint8Array.from(Buffer.from(processId, "hex")),
    generation: BigInt(generation),
    session: Uint8Array.from(Buffer.from(session, "hex")),
  };
}

function requireCap(caps: Map<string, ServiceCap>, service: string): ServiceCap {
  const cap = caps.get(service);
  if (cap === undefined) {
    throw new Error(`READY missing service cap ${service}`);
  }
  return cap;
}

function futureDeadlineNs(): bigint {
  return BigInt(Date.now()) * 1_000_000n + 120_000_000_000n;
}

function describeFailure(error: SabiServiceError): string {
  return `${error.code}:${error.safeMessage}`;
}

function readFileHex(path: string): string {
  return readFileSync(path, "utf8").trim();
}

main().catch((error: unknown) => {
  console.error(error);
  process.exit(1);
});
