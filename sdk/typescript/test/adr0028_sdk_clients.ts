/**
 * ADR-0028 2A/3A TypeScript client checks.
 *
 * Digest hex constants are the Rust `blob_model.rs` outputs for the same
 * actor, scope, and request bytes asserted by the Python test.
 */
import assert from "node:assert/strict";
import { createHash, createPublicKey, verify as cryptoVerify } from "node:crypto";
import { readFileSync } from "node:fs";
import { mkdtemp, rm } from "node:fs/promises";
import { createServer, type Server, type Socket } from "node:net";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { create, fromBinary, toBinary } from "@bufbuild/protobuf";

import {
  ExchangeRequestSchema,
  ExchangeResponseSchema,
  ReceiptReferenceSchema,
  SabiResponseContextSchema,
  SchemaIdentitySchema,
} from "../../../gen/typescript/nlos/sabi/v1/envelope_pb.ts";
import {
  MintReferenceRequestSchema,
  MintReferenceResultSchema,
  ReadReferenceRequestSchema,
  ReadReferenceResultSchema,
  ReleaseReferenceRequestSchema,
  ReleaseReferenceResultSchema,
} from "../../../gen/typescript/nlos/sabi/v1/blob_reference_pb.ts";
import {
  AttenuateBudgetRequestSchema,
  AttenuateBudgetResultSchema,
  LlmUsageWireSchema,
} from "../../../gen/typescript/nlos/sabi/v1/llm_gateway_pb.ts";
import {
  BlobReferenceClient,
  BlobReferenceValidationError,
  mintCommandMessage,
  mintInputDigest,
  readInputDigest,
  releaseCommandMessage,
  releaseInputDigest,
  resolveBlobCommandScope,
  type BlobCommandActor,
  type BlobCommandScope,
  type MintReferenceParams,
} from "../src/blob_reference.ts";
import { Ed25519Signer } from "../src/principal_session.ts";
import {
  LlmGatewayClient,
  childBudgetReceipt,
  normalizeChildBudgetSelectors,
} from "../src/llm_gateway.ts";
import { IpcError } from "../src/local_rpc.ts";

const MINT_INPUT = "a20f5b25f67fb709b2bbd675dfc02bbaa12937c6874bf8aed3905fad7f3a1e18";
const MINT_CMD = "b9be877f841bb68d49c652ccf7974a5093087c8729c2a0aee0ddfa890f542f33";
const MINT_INPUT_ISSUED0 =
  "290c6adf38e6abe64ea0dab09d34b27c6fd47d8c50a9429de0e580ae0f8a343e";
const READ_INPUT = "12fbb8b03395e6d63931697544f91e7d7217078373890f213b005fe66d6ab218";
const RELEASE_INPUT = "0745311daea504b671c54a6d5dc6eff8742b34531bc7b5203cbf91bff4bcafe9";
const RELEASE_CMD = "1cfc687335477ccd943c597d948a80f960d08c9165d5038d79dae13a631ce326";
const RELEASE_INPUT_ISSUED0 =
  "e35483e18a6dae7ac1ac06b1cfbf6a86800827726179cc6b3b70e069a8caa41f";

const ISSUED_AT = 1_799_999_999_000n;
const KEY = filled(0x21, 16);
const EPOCH = fileURLToPath(
  new URL(
    "../../../schema/golden/epochs/v1.1-int-20261121/",
    import.meta.url,
  ),
);

function filled(byte: number, length: number): Uint8Array {
  return new Uint8Array(length).fill(byte);
}

function hex(bytes: Uint8Array): string {
  return Buffer.from(bytes).toString("hex");
}

function scope(issuedAtMs: bigint = ISSUED_AT): BlobCommandScope {
  return {
    workspaceId: filled(0x51, 16),
    namespaceId: filled(0x52, 16),
    workspaceRevision: 7n,
    sourceCapabilityId: filled(0x53, 16),
    sourceCapabilityGeneration: 3n,
    issuedAtMs,
  };
}

function actor(): BlobCommandActor {
  return {
    principalId: filled(0x54, 16),
    applicationId: filled(0x11, 16),
    processId: filled(0x12, 16),
    processGeneration: 1n,
  };
}

function mintParams(): MintReferenceParams {
  return {
    pathHandle: "voice/fixture.wav",
    fileDigestSha256: filled(0x33, 32),
    sizeBytes: 70_000n,
    maxReads: 4n,
    maxChunkBytes: 65_408n,
    validUntilMs: 1_800_000_000_000n,
    recipientPrincipalId: filled(0x22, 16),
  };
}

function epochBytes(name: string): Uint8Array {
  const text = readFileSync(join(EPOCH, name), "utf8").trim();
  return Uint8Array.from(Buffer.from(text, "hex"));
}

function assertDigests(): void {
  const bound = scope();
  const who = actor();
  const mint = mintParams();
  assert.equal(hex(mintInputDigest(mint, bound)), MINT_INPUT);
  assert.equal(hex(mintCommandMessage(who, KEY, mint, bound)), MINT_CMD);
  assert.equal(
    hex(readInputDigest({ referenceId: filled(0x61, 16), offset: 16n, lengthBytes: 32n })),
    READ_INPUT,
  );
  assert.equal(hex(releaseInputDigest(filled(0x61, 16), bound)), RELEASE_INPUT);
  assert.equal(
    hex(releaseCommandMessage(who, KEY, filled(0x61, 16), bound)),
    RELEASE_CMD,
  );
  const zero = scope(0n);
  assert.equal(hex(mintInputDigest(mint, zero)), MINT_INPUT_ISSUED0);
  assert.equal(hex(releaseInputDigest(filled(0x61, 16), zero)), RELEASE_INPUT_ISSUED0);
  const resolved = resolveBlobCommandScope(zero, ISSUED_AT);
  assert.equal(resolved.issuedAtMs, ISSUED_AT);
  assert.equal(hex(mintInputDigest(mint, resolved)), MINT_INPUT);
  assert.equal(resolveBlobCommandScope(resolved, ISSUED_AT + 50n).issuedAtMs, ISSUED_AT);
}

function blobSchema() {
  return create(SchemaIdentitySchema, {
    name: "nlos.sabi.BlobReference",
    major: 1,
    minor: 0,
  });
}

function llmSchema() {
  return create(SchemaIdentitySchema, {
    name: "nlos.sabi.LlmGateway",
    major: 1,
    minor: 0,
  });
}

interface CapturedExchange {
  readonly service: string;
  readonly method: string;
  readonly payload: Uint8Array;
  readonly proposalOrInputDigestSha256: Uint8Array;
}

async function serveOnce(
  handler: (captured: CapturedExchange) => Uint8Array,
): Promise<{ endpoint: string; seen: CapturedExchange[]; close: () => Promise<void> }> {
  const dir = await mkdtemp(join("/tmp", "nlos-adr0028-"));
  const endpoint = join(dir, "daemon.sock");
  const seen: CapturedExchange[] = [];
  const server: Server = createServer((socket: Socket) => {
    const chunks: Buffer[] = [];
    socket.on("data", (chunk: Buffer) => {
      chunks.push(chunk);
      const buf = Buffer.concat(chunks);
      if (buf.length < 4) return;
      const declared = buf.readUInt32BE(0);
      if (buf.length < 4 + declared) return;
      const request = fromBinary(ExchangeRequestSchema, buf.subarray(4, 4 + declared));
      const envelope = request.envelope;
      if (envelope === undefined || envelope.commonContext.case !== "requestContext") {
        socket.destroy();
        return;
      }
      const captured: CapturedExchange = {
        service: envelope.service,
        method: envelope.method,
        payload: Uint8Array.from(envelope.payload),
        proposalOrInputDigestSha256: Uint8Array.from(
          envelope.commonContext.value.proposalOrInputDigestSha256,
        ),
      };
      seen.push(captured);
      const payload = handler(captured);
      const response = create(ExchangeResponseSchema, {
        envelope: {
          schema: create(SchemaIdentitySchema, {
            name: "nlos.sabi.Envelope",
            major: 1,
            minor: 1,
          }),
          requestId: envelope.requestId,
          service: envelope.service,
          method: envelope.method,
          commonContext: {
            case: "responseContext",
            value: create(SabiResponseContextSchema, {
              correlationId: envelope.commonContext.value.correlationId,
              receipts: [
                create(ReceiptReferenceSchema, { receiptId: filled(0x44, 16) }),
              ],
            }),
          },
          payload,
        },
      });
      const wire = toBinary(ExchangeResponseSchema, response);
      const prefix = Buffer.alloc(4);
      prefix.writeUInt32BE(wire.byteLength);
      socket.end(Buffer.concat([prefix, Buffer.from(wire)]));
    });
  });
  await new Promise<void>((resolve) => server.listen(endpoint, resolve));
  return {
    endpoint,
    seen,
    close: async () => {
      await new Promise<void>((resolve, reject) =>
        server.close((err) => (err ? reject(err) : resolve())),
      );
      await rm(dir, { recursive: true, force: true });
    },
  };
}

function verifyEd25519(seed: Uint8Array, message: Uint8Array, signature: Uint8Array): void {
  const signer = new Ed25519Signer(seed);
  const prefix = Buffer.from("302a300506032b6570032100", "hex");
  const key = createPublicKey({
    key: Buffer.concat([prefix, Buffer.from(signer.publicKey)]),
    format: "der",
    type: "spki",
  });
  assert.equal(
    cryptoVerify(null, Buffer.from(message), key, Buffer.from(signature)),
    true,
  );
}

async function main(): Promise<void> {
  assertDigests();
  const seed = Uint8Array.from({ length: 32 }, (_, index) => index);
  const signer = new Ed25519Signer(seed);
  const identity = {
    principalId: filled(0x54, 16),
    applicationId: filled(0x11, 16),
    processId: filled(0x12, 16),
    processGeneration: 1n,
  };

  const blobServer = await serveOnce((captured) => {
    if (captured.method === "mint_reference") {
      return toBinary(
        MintReferenceResultSchema,
        create(MintReferenceResultSchema, {
          schema: blobSchema(),
          referenceId: filled(0x61, 16),
          mintedAtMs: 100n,
        }),
      );
    }
    if (captured.method === "read_reference") {
      const chunk = Uint8Array.from([0x10, 0x20]);
      return toBinary(
        ReadReferenceResultSchema,
        create(ReadReferenceResultSchema, {
          schema: blobSchema(),
          chunk,
          offset: 16n,
          chunkDigestSha256: createHash("sha256").update(chunk).digest(),
        }),
      );
    }
    return toBinary(
      ReleaseReferenceResultSchema,
      create(ReleaseReferenceResultSchema, {
        schema: blobSchema(),
        released: true,
      }),
    );
  });
  try {
    const blob = new BlobReferenceClient(blobServer.endpoint, {
      ...identity,
      commandSigner: signer,
      commandScope: scope(),
    });
    const minted = await blob.mintReference(mintParams(), {
      idempotencyKey: KEY,
      deadlineMonotonicNs: 9_000_000_000n,
    });
    assert.equal(minted.referenceId.byteLength, 16);
    // Mint recipient is 0x22 and the signer principal is 0x54, matching the
    // Rust vector. Read on an untracked client so the holder check does not
    // reject that split before the digest is attached.
    const reader = new BlobReferenceClient(blobServer.endpoint, {
      ...identity,
      principalId: filled(0x22, 16),
    });
    await reader.readReference({
      referenceId: filled(0x61, 16),
      offset: 16n,
      lengthBytes: 32n,
    });
    reader.close();
    await blob.releaseReference(filled(0x61, 16), { idempotencyKey: KEY });
    blob.close();

    assert.equal(hex(blobServer.seen[0]!.proposalOrInputDigestSha256), MINT_INPUT);
    const mintMessage = fromBinary(MintReferenceRequestSchema, blobServer.seen[0]!.payload);
    assert.ok(mintMessage.commandProof?.scope);
    assert.equal(mintMessage.commandProof.scope.issuedAtMs, ISSUED_AT);
    assert.equal(hex(mintMessage.commandProof.signerPrincipalId), hex(filled(0x54, 16)));
    assert.equal(hex(mintMessage.commandProof.signature), hex(signer.sign(Buffer.from(MINT_CMD, "hex"))));
    verifyEd25519(seed, Buffer.from(MINT_CMD, "hex"), mintMessage.commandProof.signature);

    assert.equal(hex(blobServer.seen[1]!.proposalOrInputDigestSha256), READ_INPUT);
    const readMessage = fromBinary(ReadReferenceRequestSchema, blobServer.seen[1]!.payload);
    assert.equal(readMessage.offset, 16n);

    assert.equal(hex(blobServer.seen[2]!.proposalOrInputDigestSha256), RELEASE_INPUT);
    const releaseMessage = fromBinary(
      ReleaseReferenceRequestSchema,
      blobServer.seen[2]!.payload,
    );
    assert.equal(
      hex(releaseMessage.commandProof!.signature),
      hex(signer.sign(Buffer.from(RELEASE_CMD, "hex"))),
    );
    verifyEd25519(
      seed,
      Buffer.from(RELEASE_CMD, "hex"),
      releaseMessage.commandProof!.signature,
    );
  } finally {
    await blobServer.close();
  }

  const zeroServer = await serveOnce(() =>
    toBinary(
      MintReferenceResultSchema,
      create(MintReferenceResultSchema, {
        schema: blobSchema(),
        referenceId: filled(0x61, 16),
        mintedAtMs: 100n,
      }),
    ),
  );
  try {
    const blob = new BlobReferenceClient(zeroServer.endpoint, {
      ...identity,
      commandSigner: signer,
    });
    await blob.mintReference(mintParams(), {
      idempotencyKey: KEY,
      deadlineMonotonicNs: 9_000_000_000n,
      commandScope: scope(0n),
      nowMs: ISSUED_AT,
    });
    blob.close();
    assert.equal(hex(zeroServer.seen[0]!.proposalOrInputDigestSha256), MINT_INPUT);
    assert.notEqual(hex(zeroServer.seen[0]!.proposalOrInputDigestSha256), MINT_INPUT_ISSUED0);
    const minted = fromBinary(MintReferenceRequestSchema, zeroServer.seen[0]!.payload);
    assert.equal(minted.commandProof?.scope?.issuedAtMs, ISSUED_AT);
  } finally {
    await zeroServer.close();
  }

  const closed = new BlobReferenceClient("/tmp/nlos-adr0028-missing.sock", identity);
  await assert.rejects(
    closed.mintReference(mintParams(), {
      idempotencyKey: KEY,
      deadlineMonotonicNs: 9_000_000_000n,
      commandScope: scope(),
    }),
    (error: unknown) =>
      error instanceof BlobReferenceValidationError &&
      error.code === "MISSING_COMMAND_PROOF",
  );
  const signed = new BlobReferenceClient("/tmp/nlos-adr0028-missing.sock", {
    ...identity,
    commandSigner: signer,
    commandScope: scope(),
  });
  await assert.rejects(
    signed.mintReference(mintParams(), {
      idempotencyKey: KEY,
      deadlineMonotonicNs: 9_000_000_000n,
      proposalOrInputDigestSha256: filled(0x01, 32),
    }),
    (error: unknown) =>
      error instanceof BlobReferenceValidationError && error.code === "BINDING_MISMATCH",
  );

  const goldenRequest = epochBytes(
    "nlos.sabi.LlmGateway.AttenuateBudgetRequest-child-selectors-v1.1.hex",
  );
  const goldenResult = epochBytes(
    "nlos.sabi.LlmGateway.AttenuateBudgetResult-binding-receipt-v1.1.hex",
  );
  const llmServer = await serveOnce(() => goldenResult);
  try {
    const llm = new LlmGatewayClient(llmServer.endpoint, identity);
    const result = await llm.attenuateBudget(
      {
        childLimit: {
          apiCalls: 100n,
          promptTokens: 200_000n,
          completionTokens: 50_000n,
          totalTokens: 250_000n,
          costMicrocredits: 1_500_000n,
        },
        validUntilMs: 1_800_000_000_000n,
        childProcessId: filled(0x71, 16),
        childSessionId: filled(0x72, 16),
        childPrincipalId: filled(0x73, 16),
      },
      { idempotencyKey: KEY, deadlineMonotonicNs: 9_000_000_000n },
    );
    llm.close();
    assert.equal(llmServer.seen[0]!.proposalOrInputDigestSha256.byteLength, 0);
    assert.deepEqual(llmServer.seen[0]!.payload, goldenRequest);
    const wire = fromBinary(AttenuateBudgetRequestSchema, llmServer.seen[0]!.payload);
    assert.equal(hex(wire.childProcessId), hex(filled(0x71, 16)));
    assert.equal(hex(wire.childSessionId), hex(filled(0x72, 16)));
    assert.equal(hex(wire.childPrincipalId), hex(filled(0x73, 16)));
    const receipt = childBudgetReceipt(result);
    assert.equal(hex(receipt.childAccountId), hex(filled(0x74, 16)));
    assert.equal(hex(receipt.childBindingDigest), hex(filled(0x75, 32)));
    assert.deepEqual(
      normalizeChildBudgetSelectors({}),
      {
        childProcessId: new Uint8Array(),
        childSessionId: new Uint8Array(),
        childPrincipalId: new Uint8Array(),
      },
    );
  } finally {
    await llmServer.close();
  }

  await assert.rejects(
    new LlmGatewayClient("/tmp/nlos-adr0028-missing.sock", identity).attenuateBudget(
      {
        childLimit: {
          apiCalls: 0n,
          promptTokens: 0n,
          completionTokens: 0n,
          totalTokens: 1n,
          costMicrocredits: 0n,
        },
        validUntilMs: 1n,
        childProcessId: filled(0x71, 15),
      },
      { idempotencyKey: KEY, deadlineMonotonicNs: 9_000_000_000n },
    ),
    (error: unknown) => error instanceof IpcError && error.code === "INVALID_CONFIG",
  );

  // Keep the result schema referenced so a drift in granted_limit encoding fails typecheck.
  create(LlmUsageWireSchema, { totalTokens: 1n });
  create(AttenuateBudgetResultSchema, { schema: llmSchema() });
}

main().catch((error: unknown) => {
  console.error(error);
  process.exitCode = 1;
});
