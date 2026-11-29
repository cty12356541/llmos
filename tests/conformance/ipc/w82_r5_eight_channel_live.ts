/**
 * Live TypeScript client against a mounted system-control-daemon.
 *
 * Proves ServiceDirectory offers all eight daemon channels, WaitControl and
 * OperationControl still answer, and the three v1.1 channels fail closed
 * after a real handshake. Blob mint/release carry ADR-0028 command proofs.
 * The socket has no API to register a capability slot, provision an LLM
 * account, or register a child session, and the embedded price table is empty.
 */
import assert from "node:assert/strict";
import { spawn, spawnSync, type ChildProcess } from "node:child_process";
import { createHash, randomBytes } from "node:crypto";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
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
  ToolSandboxError,
  WaitClient,
  connectAuthenticatedSession,
} from "../../../sdk/typescript/src/index.ts";

const ROOT = fileURLToPath(new URL("../../..", import.meta.url));
const DEADLINE_NS = 9_000_000_000_000n;

function filled(byte: number, length = 16): Uint8Array {
  return new Uint8Array(length).fill(byte);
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

function mountLayout(root: string): string[] {
  const host = join(root, "wasm-host");
  const artifact = join(root, "tool.wasm");
  const workspace = join(root, "workspace");
  const manifest = join(root, "tools.manifest");
  writeFileSync(host, "not-executed");
  chmodSync(host, 0o755);
  writeFileSync(artifact, Buffer.from([0x00, 0x61, 0x73, 0x6d]));
  mkdirSync(workspace);
  writeFileSync(
    manifest,
    [
      "registration 00112233445566778899aabbccddeeff 0102030405060708090a0b0c0d0e0f10 1",
      `artifact ${artifact}`,
      "tool echo run 1 1",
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

async function expectRights(
  run: () => Promise<unknown>,
  errorType: new (...args: never[]) => SabiServiceError,
  snippet: string,
): Promise<string> {
  try {
    await run();
  } catch (error) {
    if (!(error instanceof errorType)) {
      throw error;
    }
    assert.equal(error.code, SabiErrorCode.RIGHTS, error.safeMessage);
    if (snippet.length > 0) {
      assert.ok(error.safeMessage.includes(snippet), error.safeMessage);
    }
    return error.safeMessage;
  }
  throw new Error(`expected ${errorType.name}`);
}

async function main(): Promise<void> {
  const binary = ensureDaemonBinary();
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
      ...mountLayout(root),
    ],
    { cwd: ROOT, stdio: ["ignore", "pipe", "pipe"] },
  );
  let stderr = "";
  daemon.stderr.on("data", (chunk: Buffer) => {
    stderr += chunk.toString("utf8");
  });
  try {
    const ready = await readReady(daemon);
    const seed = Uint8Array.from(
      Buffer.from(readFileHex(seedPath), "hex"),
    );
    const signer = new Ed25519Signer(seed);
    const { client: rpc, identity } = await connectAuthenticatedSession(
      auth,
      signer,
      ready.principal,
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

      const deadline = { deadlineMonotonicNs: DEADLINE_NS };
      const idempotencyKey = filled(0x44);
      const llm = new LlmGatewayClient(rpc, { identity });
      const tools = new ToolSandboxClient(rpc, { identity });
      const scope = {
        workspaceId: filled(0x09),
        namespaceId: filled(0x08),
        workspaceRevision: 1n,
        sourceCapabilityId: filled(0x53),
        sourceCapabilityGeneration: 1n,
        issuedAtMs: 1_700_000_000_000n,
      };
      const blobs = new BlobReferenceClient(rpc, {
        identity,
        commandSigner: signer,
        commandScope: scope,
      });
      const unsigned = new BlobReferenceClient(rpc, { identity });
      const fileDigest = Uint8Array.from(createHash("sha256").update("probe").digest());
      await assert.rejects(
        unsigned.mintReference(
          {
            pathHandle: "probe.bin",
            fileDigestSha256: fileDigest,
            sizeBytes: 5n,
            maxReads: 1n,
            maxChunkBytes: 64n,
            validUntilMs: 4_102_444_800_000n,
            recipientPrincipalId: ready.principal,
          },
          deadline,
        ),
        (error: unknown) =>
          error instanceof BlobReferenceValidationError &&
          error.code === "MISSING_COMMAND_PROOF",
      );

      const account = await expectRights(
        () => llm.queryBudget(),
        LlmGatewayError,
        "no provisioned account",
      );
      await expectRights(
        () =>
          llm.llmChat(
            { model: "local-qwen", turns: [{ role: "user", content: "ping" }] },
            { ...deadline, idempotencyKey },
          ),
        LlmGatewayError,
        "no provisioned account",
      );
      await expectRights(
        () =>
          llm.attenuateBudget(
            {
              childLimit: {
                apiCalls: 1n,
                promptTokens: 1n,
                completionTokens: 1n,
                totalTokens: 2n,
                costMicrocredits: 1n,
              },
              validUntilMs: 4_102_444_800_000n,
            },
            { ...deadline, idempotencyKey: filled(0x45) },
          ),
        LlmGatewayError,
        "no provisioned account",
      );
      await expectRights(
        () => tools.listTools(deadline),
        ToolSandboxError,
        "",
      );
      const proof = await expectRights(
        () =>
          blobs.mintReference(
            {
              pathHandle: "probe.bin",
              fileDigestSha256: fileDigest,
              sizeBytes: 5n,
              maxReads: 1n,
              maxChunkBytes: 64n,
              validUntilMs: 4_102_444_800_000n,
              recipientPrincipalId: ready.principal,
            },
            deadline,
          ),
        BlobReferenceError,
        "command proof source",
      );
      await assert.rejects(
        blobs.readReference({
          referenceId: filled(0x61),
          offset: 0n,
          lengthBytes: 32n,
        }),
        (error: unknown) =>
          error instanceof BlobReferenceError &&
          error.code === SabiErrorCode.NOT_FOUND &&
          error.safeMessage.includes("unavailable"),
      );
      await expectRights(
        () => blobs.releaseReference(filled(0x61)),
        BlobReferenceError,
        "command proof source",
      );
      assert.equal(account.includes("not configured"), false);
      assert.equal(proof.includes("not configured"), false);
      console.log(
        `[w82-r5-ts-live] PASS offered=${offered.join(",")} account=${JSON.stringify(account)} proof=${JSON.stringify(proof)}`,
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

function readFileHex(path: string): string {
  return readFileSync(path, "utf8").trim();
}

main().catch((error: unknown) => {
  console.error(error);
  process.exit(1);
});
