import { create } from "@bufbuild/protobuf";
import { createHash, randomBytes, timingSafeEqual } from "node:crypto";

import {
  BlobCommandProofWireSchema,
  BlobCommandScopeWireSchema,
  MintReferenceRequestSchema,
  MintReferenceResultSchema,
  ReadReferenceRequestSchema,
  ReadReferenceResultSchema,
  ReleaseReferenceRequestSchema,
  ReleaseReferenceResultSchema,
  type BlobCommandProofWire,
  type MintReferenceResult,
  type ReadReferenceResult,
  type ReleaseReferenceResult,
} from "../../../gen/typescript/nlos/sabi/v1/blob_reference_pb.ts";
import { type MethodSemantics } from "./common.ts";
import { IpcError, equalBytes } from "./local_rpc.ts";
import { type Ed25519Signer } from "./principal_session.ts";
import {
  SABI_ID_BYTES,
  SHA256_DIGEST_BYTES,
  SabiServiceClient,
  SabiServiceError,
  connectAuthenticatedServiceClient,
  connectServiceClient,
  copyBytes,
  type CallOptions,
  type RpcTarget,
  type SabiClientOptions,
  type ServiceErrorContext,
} from "./sabi_client.ts";
import { type ServiceRequirement } from "./service_directory.ts";

export const BLOB_REFERENCE_SCHEMA = "nlos.sabi.BlobReference";
export const BLOB_REFERENCE_MAJOR = 1;
export const BLOB_REFERENCE_MINOR = 0;
export const BLOB_REFERENCE_SERVICE = "blob_reference";
export const MAX_BLOB_CHUNK_BYTES = 65_408;
export const MAX_BLOB_FRAME_BYTES = 65_536;

export const MINT_REFERENCE_METHOD = "mint_reference";
export const READ_REFERENCE_METHOD = "read_reference";
export const RELEASE_REFERENCE_METHOD = "release_reference";

const MAX_BLOB_CHUNK_BIGINT = BigInt(MAX_BLOB_CHUNK_BYTES);
const MAX_I64_BIGINT = (1n << 63n) - 1n;

const MINT_SEMANTICS: MethodSemantics = {
  sideEffecting: true,
  longRunning: true,
};
const READ_RELEASE_SEMANTICS: MethodSemantics = {
  sideEffecting: true,
  longRunning: false,
};

export type BlobValidationErrorCode =
  | "INVALID_RECIPIENT_PRINCIPAL"
  | "INVALID_REFERENCE_ID"
  | "INVALID_CHUNK_BOUND"
  | "INVALID_PATH_HANDLE"
  | "INVALID_DIGEST"
  | "INVALID_ARGUMENT"
  | "UNALIGNED_OFFSET"
  | "HOLDER_MISMATCH"
  | "OFFSET_MISMATCH"
  | "CHUNK_DIGEST_MISMATCH"
  | "MISSING_COMMAND_PROOF"
  | "BINDING_MISMATCH"
  | "INVALID_COMMAND_SCOPE"
  | "INVALID_COMMAND_SIGNER"
  | "INVALID_COMMAND_SIGNATURE";

/**
 * Client-side validation / integrity error for `BlobReferenceClient`.
 * Error messages strictly omit raw blob bytes, receipts, keys, and digests.
 */
export class BlobReferenceValidationError extends Error {
  readonly code: BlobValidationErrorCode;

  constructor(code: BlobValidationErrorCode, message: string) {
    super(message);
    this.name = "BlobReferenceValidationError";
    this.code = code;
  }
}

export class BlobReferenceError extends SabiServiceError {
  constructor(context: ServiceErrorContext) {
    super(context);
    this.name = "BlobReferenceError";
  }
}

const U64_MAX = (1n << 64n) - 1n;
const TEXT = new TextEncoder();

export const COMMAND_MESSAGE_DOMAIN = TEXT.encode("nlos/capability/command/v1");
export const COMMAND_KIND_MINT = 4;
export const COMMAND_KIND_RELEASE = 5;
export const MINT_INPUT_DOMAIN = TEXT.encode("nlos/blob/mint/input/v1");
export const READ_INPUT_DOMAIN = TEXT.encode("nlos/blob/read/input/v1");
export const RELEASE_INPUT_DOMAIN = TEXT.encode("nlos/blob/release/input/v1");

export interface BlobCommandScope {
  readonly workspaceId: Uint8Array;
  readonly namespaceId: Uint8Array;
  readonly workspaceRevision: bigint;
  readonly sourceCapabilityId: Uint8Array;
  readonly sourceCapabilityGeneration: bigint;
  /**
   * Signer claim timestamp. Digest helpers hash this integer literally,
   * including zero, matching Rust `scope_fields`. Zero is a client sentinel
   * resolved by `resolveBlobCommandScope` before hashing; retries must reuse
   * the concrete value.
   */
  readonly issuedAtMs?: bigint;
}

export interface BlobCommandActor {
  readonly principalId: Uint8Array;
  readonly applicationId: Uint8Array;
  readonly processId: Uint8Array;
  readonly processGeneration: bigint;
}

export interface BlobReferenceClientOptions extends SabiClientOptions {
  /** `null` clears a handshake signer and leaves mint/release fail-closed. */
  readonly commandSigner?: Ed25519Signer | null;
  readonly commandScope?: BlobCommandScope;
}

export interface BlobCommandCallOptions extends CallOptions {
  readonly commandSigner?: Ed25519Signer | null;
  readonly commandScope?: BlobCommandScope;
  /** Negative tests only. Does not strip a signer that is already present. */
  readonly allowMissingCommandProof?: boolean;
  /** Wall clock used when `issuedAtMs` is zero. */
  readonly nowMs?: bigint;
}

type Sha256 = ReturnType<typeof createHash>;

function u64be(value: bigint): Uint8Array {
  if (value < 0n || value > U64_MAX) {
    throw new BlobReferenceValidationError(
      "INVALID_ARGUMENT",
      "integer field is outside u64 range",
    );
  }
  const out = new Uint8Array(8);
  new DataView(out.buffer).setBigUint64(0, value, false);
  return out;
}

function updateU64(hash: Sha256, value: bigint): void {
  hash.update(u64be(value));
}

function updateBytes(hash: Sha256, data: Uint8Array): void {
  hash.update(Buffer.from(data.buffer, data.byteOffset, data.byteLength));
}

function ownedBytes(value: Uint8Array) {
  const out = new Uint8Array(value.byteLength);
  out.set(value);
  return out;
}

function updateField(hash: Sha256, data: Uint8Array): void {
  updateU64(hash, BigInt(data.byteLength));
  updateBytes(hash, data);
}

function requireU64(field: string, value: bigint, minimum = 0n): bigint {
  if (value < minimum || value > U64_MAX) {
    throw new BlobReferenceValidationError(
      "INVALID_ARGUMENT",
      `${field} must be within ${minimum.toString()}..=2^64-1`,
    );
  }
  return value;
}

function requireId(
  field: string,
  value: Uint8Array,
  code: BlobValidationErrorCode,
): Uint8Array {
  if (value.byteLength !== SABI_ID_BYTES) {
    throw new BlobReferenceValidationError(
      code,
      `${field} must contain exactly ${SABI_ID_BYTES} bytes`,
    );
  }
  return copyBytes(value);
}

export function validateBlobCommandScope(scope: BlobCommandScope): BlobCommandScope {
  return {
    workspaceId: requireId(
      "commandScope.workspaceId",
      scope.workspaceId,
      "INVALID_COMMAND_SCOPE",
    ),
    namespaceId: requireId(
      "commandScope.namespaceId",
      scope.namespaceId,
      "INVALID_COMMAND_SCOPE",
    ),
    workspaceRevision: requireU64(
      "commandScope.workspaceRevision",
      scope.workspaceRevision,
      1n,
    ),
    sourceCapabilityId: requireId(
      "commandScope.sourceCapabilityId",
      scope.sourceCapabilityId,
      "INVALID_COMMAND_SCOPE",
    ),
    sourceCapabilityGeneration: requireU64(
      "commandScope.sourceCapabilityGeneration",
      scope.sourceCapabilityGeneration,
      1n,
    ),
    issuedAtMs: requireU64(
      "commandScope.issuedAtMs",
      scope.issuedAtMs ?? 0n,
    ),
  };
}

export function resolveBlobCommandScope(
  scope: BlobCommandScope,
  nowMs?: bigint,
): BlobCommandScope {
  const validated = validateBlobCommandScope(scope);
  if (validated.issuedAtMs !== 0n) {
    return validated;
  }
  const filled =
    nowMs === undefined
      ? BigInt(Math.max(1, Date.now()))
      : requireU64("nowMs", nowMs, 1n);
  return { ...validated, issuedAtMs: filled };
}

function validateActor(actor: BlobCommandActor): BlobCommandActor {
  return {
    principalId: requireId("actor.principalId", actor.principalId, "INVALID_ARGUMENT"),
    applicationId: requireId(
      "actor.applicationId",
      actor.applicationId,
      "INVALID_ARGUMENT",
    ),
    processId: requireId("actor.processId", actor.processId, "INVALID_ARGUMENT"),
    processGeneration: requireU64("actor.processGeneration", actor.processGeneration, 1n),
  };
}

function requireIdempotencyKey(value: Uint8Array): Uint8Array {
  return requireId("idempotencyKey", value, "INVALID_ARGUMENT");
}

function validateMintFields(request: MintReferenceParams): void {
  if (request.pathHandle.length === 0) {
    throw new BlobReferenceValidationError(
      "INVALID_PATH_HANDLE",
      "mint pathHandle must be non-empty",
    );
  }
  if (request.fileDigestSha256.byteLength !== SHA256_DIGEST_BYTES) {
    throw new BlobReferenceValidationError(
      "INVALID_DIGEST",
      `fileDigestSha256 must contain exactly ${SHA256_DIGEST_BYTES} bytes`,
    );
  }
  requireId(
    "recipientPrincipalId",
    request.recipientPrincipalId,
    "INVALID_RECIPIENT_PRINCIPAL",
  );
  requireU64("sizeBytes", request.sizeBytes);
  requireU64("maxReads", request.maxReads);
  requireU64("maxChunkBytes", request.maxChunkBytes);
  requireU64("validUntilMs", request.validUntilMs);
}

function updateScope(hash: Sha256, scope: BlobCommandScope): void {
  updateBytes(hash, scope.workspaceId);
  updateBytes(hash, scope.namespaceId);
  updateU64(hash, scope.workspaceRevision);
  updateBytes(hash, scope.sourceCapabilityId);
  updateU64(hash, scope.sourceCapabilityGeneration);
  updateU64(hash, scope.issuedAtMs ?? 0n);
}

function updateActor(hash: Sha256, actor: BlobCommandActor, idempotencyKey: Uint8Array): void {
  updateBytes(hash, actor.principalId);
  updateBytes(hash, actor.applicationId);
  updateBytes(hash, actor.processId);
  updateU64(hash, actor.processGeneration);
  updateBytes(hash, idempotencyKey);
}

function updateMintFields(
  hash: Sha256,
  request: MintReferenceParams,
  scope: BlobCommandScope,
): void {
  updateScope(hash, scope);
  updateField(hash, TEXT.encode(request.pathHandle));
  updateField(hash, request.fileDigestSha256);
  updateField(hash, request.recipientPrincipalId);
  for (const value of [
    request.sizeBytes,
    request.maxReads,
    request.maxChunkBytes,
    request.validUntilMs,
  ]) {
    updateU64(hash, value);
  }
}

function updateReleaseFields(
  hash: Sha256,
  referenceId: Uint8Array,
  scope: BlobCommandScope,
): void {
  updateScope(hash, scope);
  updateField(hash, referenceId);
}

export function mintInputDigest(
  request: MintReferenceParams,
  scope: BlobCommandScope,
): Uint8Array {
  const bound = validateBlobCommandScope(scope);
  validateMintFields(request);
  const hash = createHash("sha256");
  updateBytes(hash, MINT_INPUT_DOMAIN);
  updateMintFields(hash, request, bound);
  return ownedBytes(Uint8Array.from(hash.digest()));
}

export function readInputDigest(request: {
  readonly referenceId: Uint8Array;
  readonly offset: bigint;
  readonly lengthBytes: bigint;
}): Uint8Array {
  requireId("referenceId", request.referenceId, "INVALID_REFERENCE_ID");
  requireU64("offset", request.offset);
  requireU64("lengthBytes", request.lengthBytes);
  const hash = createHash("sha256");
  updateBytes(hash, READ_INPUT_DOMAIN);
  updateField(hash, request.referenceId);
  updateU64(hash, request.offset);
  updateU64(hash, request.lengthBytes);
  return ownedBytes(Uint8Array.from(hash.digest()));
}

export function releaseInputDigest(
  referenceId: Uint8Array,
  scope: BlobCommandScope,
): Uint8Array {
  const bound = validateBlobCommandScope(scope);
  requireId("referenceId", referenceId, "INVALID_REFERENCE_ID");
  const hash = createHash("sha256");
  updateBytes(hash, RELEASE_INPUT_DOMAIN);
  updateReleaseFields(hash, referenceId, bound);
  return ownedBytes(Uint8Array.from(hash.digest()));
}

export function mintCommandMessage(
  actor: BlobCommandActor,
  idempotencyKey: Uint8Array,
  request: MintReferenceParams,
  scope: BlobCommandScope,
): Uint8Array {
  const boundActor = validateActor(actor);
  const boundScope = validateBlobCommandScope(scope);
  const key = requireIdempotencyKey(idempotencyKey);
  validateMintFields(request);
  const hash = createHash("sha256");
  updateBytes(hash, COMMAND_MESSAGE_DOMAIN);
  hash.update(Uint8Array.of(COMMAND_KIND_MINT));
  updateActor(hash, boundActor, key);
  updateMintFields(hash, request, boundScope);
  return ownedBytes(Uint8Array.from(hash.digest()));
}

export function releaseCommandMessage(
  actor: BlobCommandActor,
  idempotencyKey: Uint8Array,
  referenceId: Uint8Array,
  scope: BlobCommandScope,
): Uint8Array {
  const boundActor = validateActor(actor);
  const boundScope = validateBlobCommandScope(scope);
  const key = requireIdempotencyKey(idempotencyKey);
  requireId("referenceId", referenceId, "INVALID_REFERENCE_ID");
  const hash = createHash("sha256");
  updateBytes(hash, COMMAND_MESSAGE_DOMAIN);
  hash.update(Uint8Array.of(COMMAND_KIND_RELEASE));
  updateActor(hash, boundActor, key);
  updateReleaseFields(hash, referenceId, boundScope);
  return ownedBytes(Uint8Array.from(hash.digest()));
}

function commitInputDigest(
  method: string,
  computed: Uint8Array,
  override: Uint8Array | undefined,
): Uint8Array {
  if (
    computed.byteLength !== SHA256_DIGEST_BYTES ||
    !computed.some((byte) => byte !== 0)
  ) {
    throw new BlobReferenceValidationError(
      "BINDING_MISMATCH",
      `${method} computed input digest is malformed`,
    );
  }
  if (override !== undefined) {
    const candidate = Buffer.from(
      override.buffer,
      override.byteOffset,
      override.byteLength,
    );
    const expected = Buffer.from(computed);
    if (
      candidate.byteLength !== SHA256_DIGEST_BYTES ||
      !timingSafeEqual(candidate, expected)
    ) {
      throw new BlobReferenceValidationError(
        "BINDING_MISMATCH",
        `${method} explicit proposalOrInputDigestSha256 does not match the computed input digest`,
      );
    }
  }
  return computed;
}

function commandProofWire(
  scope: BlobCommandScope,
  signerPrincipalId: Uint8Array,
  signature: Uint8Array,
): BlobCommandProofWire {
  if (signature.byteLength !== 64) {
    throw new BlobReferenceValidationError(
      "INVALID_COMMAND_SIGNATURE",
      "Ed25519 command signature must be 64 bytes",
    );
  }
  return create(BlobCommandProofWireSchema, {
    scope: create(BlobCommandScopeWireSchema, {
      workspaceId: copyBytes(scope.workspaceId),
      namespaceId: copyBytes(scope.namespaceId),
      workspaceRevision: scope.workspaceRevision,
      sourceCapabilityId: copyBytes(scope.sourceCapabilityId),
      sourceCapabilityGeneration: scope.sourceCapabilityGeneration,
      issuedAtMs: scope.issuedAtMs ?? 0n,
    }),
    signerPrincipalId: copyBytes(signerPrincipalId),
    signature: copyBytes(signature),
  });
}

function explicitOrGeneratedKey(value: Uint8Array | undefined): Uint8Array {
  const key = value ?? Uint8Array.from(randomBytes(SABI_ID_BYTES));
  if (key.byteLength !== SABI_ID_BYTES || !key.some((byte) => byte !== 0)) {
    throw new BlobReferenceValidationError(
      "INVALID_ARGUMENT",
      "idempotencyKey must be exactly 16 non-zero bytes",
    );
  }
  return copyBytes(key);
}

export interface MintReferenceParams {
  readonly pathHandle: string;
  readonly fileDigestSha256: Uint8Array;
  readonly sizeBytes: bigint;
  readonly maxReads: bigint;
  readonly maxChunkBytes: bigint;
  readonly validUntilMs: bigint;
  readonly recipientPrincipalId: Uint8Array;
}

export interface ReadReferenceParams {
  readonly referenceId: Uint8Array;
  readonly offset: bigint;
  readonly lengthBytes: bigint;
  readonly chunkSizeBytes?: bigint;
  readonly expectedRecipientPrincipalId?: Uint8Array;
}

interface TrackedBlobToken {
  readonly recipientPrincipalId: Uint8Array;
  readonly maxChunkBytes: bigint;
  readonly sizeBytes: bigint;
}

/**
 * Thin SABI client for `nlos.sabi.BlobReference` (`v1.0`). Enforces explicit
 * 16-byte `recipientPrincipalId`, `1..=65408` `maxChunkBytes`, `<= 65536`
 * encoded payload frame bounds, aligned offsets, holder principal checks,
 * per-chunk SHA-256 verification, and zero leakage of raw blob/key/receipt bytes.
 */
export class BlobReferenceClient {
  readonly #client: SabiServiceClient;
  readonly #commandSigner: Ed25519Signer | undefined;
  readonly #commandScope: BlobCommandScope | undefined;
  readonly #knownTokens = new Map<string, TrackedBlobToken>();

  constructor(target: RpcTarget, options: BlobReferenceClientOptions = {}) {
    const { commandSigner, commandScope, ...sabiOptions } = options;
    this.#client = new SabiServiceClient(
      target,
      {
        service: BLOB_REFERENCE_SERVICE,
        schemaName: BLOB_REFERENCE_SCHEMA,
        schemaMajor: BLOB_REFERENCE_MAJOR,
        schemaMinor: BLOB_REFERENCE_MINOR,
        maxPayloadBytes: MAX_BLOB_FRAME_BYTES,
        createError: (context) => new BlobReferenceError(context),
      },
      sabiOptions,
    );
    this.#commandSigner = commandSigner ?? undefined;
    this.#commandScope =
      commandScope === undefined
        ? undefined
        : validateBlobCommandScope(commandScope);
  }

  static fromEndpoint(
    endpoint: string,
    options: BlobReferenceClientOptions = {},
  ): BlobReferenceClient {
    return new BlobReferenceClient(endpoint, options);
  }

  static async connect(
    endpoint: string,
    options: BlobReferenceClientOptions = {},
  ): Promise<BlobReferenceClient> {
    return connectServiceClient(
      endpoint,
      (rpc, opts) => new BlobReferenceClient(rpc, opts),
      options,
    );
  }

  static async connectAuthenticated(
    endpoint: string,
    signer: Ed25519Signer,
    principalId: Uint8Array,
    options: Omit<BlobReferenceClientOptions, "principalId"> = {},
  ): Promise<BlobReferenceClient> {
    const { commandSigner, commandScope, ...rest } = options;
    return connectAuthenticatedServiceClient(
      endpoint,
      signer,
      principalId,
      (rpc, opts) =>
        new BlobReferenceClient(rpc, {
          ...opts,
          commandSigner:
            commandSigner === undefined ? signer : (commandSigner ?? undefined),
          commandScope,
        }),
      rest,
    );
  }

  static serviceRequirement(): ServiceRequirement {
    return {
      service: BLOB_REFERENCE_SERVICE,
      schemaName: BLOB_REFERENCE_SCHEMA,
      major: BLOB_REFERENCE_MAJOR,
      minimumMinor: BLOB_REFERENCE_MINOR,
    };
  }

  get identity() {
    return this.#client.identity;
  }

  close(): void {
    this.#client.close();
  }

  #commandActor(): BlobCommandActor {
    const identity = this.#client.identity;
    return {
      principalId: identity.principalId,
      applicationId: identity.applicationId,
      processId: identity.processId,
      processGeneration: identity.processGeneration,
    };
  }

  #bindCommand(options: BlobCommandCallOptions): {
    signer: Ed25519Signer | undefined;
    scope: BlobCommandScope | undefined;
  } {
    const signer =
      options.commandSigner === undefined
        ? this.#commandSigner
        : (options.commandSigner ?? undefined);
    const scopeInput = options.commandScope ?? this.#commandScope;
    const scope =
      scopeInput === undefined
        ? undefined
        : resolveBlobCommandScope(scopeInput, options.nowMs);
    if (
      options.allowMissingCommandProof !== true &&
      (signer === undefined || scope === undefined)
    ) {
      throw new BlobReferenceValidationError(
        "MISSING_COMMAND_PROOF",
        "blob mint/release requires an Ed25519Signer and BlobCommandScope; the daemon never signs on the caller's behalf",
      );
    }
    return { signer, scope };
  }

  async mintReference(
    params: MintReferenceParams,
    options: BlobCommandCallOptions = {},
  ): Promise<MintReferenceResult> {
    validateRelativePathHandle(params.pathHandle);
    if (params.fileDigestSha256.byteLength !== SHA256_DIGEST_BYTES) {
      throw new BlobReferenceValidationError(
        "INVALID_DIGEST",
        `fileDigestSha256 must contain exactly ${SHA256_DIGEST_BYTES} bytes`,
      );
    }
    if (
      params.recipientPrincipalId === undefined ||
      params.recipientPrincipalId.byteLength !== SABI_ID_BYTES
    ) {
      throw new BlobReferenceValidationError(
        "INVALID_RECIPIENT_PRINCIPAL",
        `recipientPrincipalId must contain exactly ${SABI_ID_BYTES} bytes`,
      );
    }
    if (params.sizeBytes < 0n) {
      throw new BlobReferenceValidationError(
        "INVALID_ARGUMENT",
        "sizeBytes must be non-negative",
      );
    }
    if (params.maxReads <= 0n) {
      throw new BlobReferenceValidationError(
        "INVALID_ARGUMENT",
        "maxReads must be positive",
      );
    }
    validateChunkBound("maxChunkBytes", params.maxChunkBytes);
    if (params.validUntilMs <= 0n || params.validUntilMs > MAX_I64_BIGINT) {
      throw new BlobReferenceValidationError(
        "INVALID_ARGUMENT",
        "validUntilMs must be positive and within int64 range",
      );
    }

    const bound = this.#bindCommand(options);
    const idempotencyKey = explicitOrGeneratedKey(options.idempotencyKey);
    let digest: Uint8Array = new Uint8Array();
    let commandProof: BlobCommandProofWire | undefined;
    if (bound.scope !== undefined) {
      digest = commitInputDigest(
        MINT_REFERENCE_METHOD,
        mintInputDigest(params, bound.scope),
        options.proposalOrInputDigestSha256,
      );
      if (bound.signer !== undefined) {
        commandProof = commandProofWire(
          bound.scope,
          this.#client.identity.principalId,
          bound.signer.sign(
            mintCommandMessage(
              this.#commandActor(),
              idempotencyKey,
              params,
              bound.scope,
            ),
          ),
        );
      }
    } else if (options.proposalOrInputDigestSha256 !== undefined) {
      if (options.proposalOrInputDigestSha256.byteLength !== SHA256_DIGEST_BYTES) {
        throw new BlobReferenceValidationError(
          "INVALID_DIGEST",
          `proposalOrInputDigestSha256 must contain exactly ${SHA256_DIGEST_BYTES} bytes`,
        );
      }
      digest = ownedBytes(options.proposalOrInputDigestSha256);
    }

    const requestMessage = create(MintReferenceRequestSchema, {
      schema: this.#client.schemaIdentity(),
      pathHandle: params.pathHandle,
      fileDigestSha256: copyBytes(params.fileDigestSha256),
      sizeBytes: params.sizeBytes,
      maxReads: params.maxReads,
      maxChunkBytes: params.maxChunkBytes,
      validUntilMs: params.validUntilMs,
      recipientPrincipalId: copyBytes(params.recipientPrincipalId),
      commandProof,
    });

    const { result } = await this.#client.call({
      method: MINT_REFERENCE_METHOD,
      semantics: MINT_SEMANTICS,
      requestSchema: MintReferenceRequestSchema,
      requestMessage,
      responseSchema: MintReferenceResultSchema,
      options: {
        ...options,
        idempotencyKey,
        proposalOrInputDigestSha256: digest,
      },
      autoGenerateIdempotencyKey: false,
      redactProtobufDecodeError: true,
    });

    if (result.referenceId.byteLength !== SABI_ID_BYTES) {
      throw new IpcError(
        "COMPATIBILITY",
        `MintReferenceResult referenceId must contain ${SABI_ID_BYTES} bytes`,
      );
    }
    this.#knownTokens.set(tokenKey(result.referenceId), {
      recipientPrincipalId: copyBytes(params.recipientPrincipalId),
      maxChunkBytes: params.maxChunkBytes,
      sizeBytes: params.sizeBytes,
    });
    return result;
  }

  async readReference(
    params: ReadReferenceParams,
    options: BlobCommandCallOptions = {},
  ): Promise<ReadReferenceResult> {
    if (params.referenceId.byteLength !== SABI_ID_BYTES) {
      throw new BlobReferenceValidationError(
        "INVALID_REFERENCE_ID",
        `referenceId must contain exactly ${SABI_ID_BYTES} bytes`,
      );
    }
    if (params.offset < 0n) {
      throw new BlobReferenceValidationError(
        "UNALIGNED_OFFSET",
        "blob read offset must be non-negative",
      );
    }
    validateChunkBound("lengthBytes", params.lengthBytes);

    if (params.expectedRecipientPrincipalId !== undefined) {
      if (params.expectedRecipientPrincipalId.byteLength !== SABI_ID_BYTES) {
        throw new BlobReferenceValidationError(
          "INVALID_RECIPIENT_PRINCIPAL",
          `expectedRecipientPrincipalId must contain exactly ${SABI_ID_BYTES} bytes`,
        );
      }
    }
    if (params.chunkSizeBytes !== undefined) {
      validateChunkBound("chunkSizeBytes", params.chunkSizeBytes);
    }

    const tracked = this.#knownTokens.get(tokenKey(params.referenceId));
    const expectedRecipient =
      params.expectedRecipientPrincipalId ?? tracked?.recipientPrincipalId;
    if (
      expectedRecipient !== undefined &&
      !equalBytes(this.#client.identity.principalId, expectedRecipient)
    ) {
      throw new BlobReferenceValidationError(
        "HOLDER_MISMATCH",
        "authenticated session principal does not match blob recipient",
      );
    }

    const blockSize = params.chunkSizeBytes ?? tracked?.maxChunkBytes;
    if (blockSize !== undefined && params.offset % blockSize !== 0n) {
      throw new BlobReferenceValidationError(
        "UNALIGNED_OFFSET",
        "blob read offset must align to mint-time chunk size",
      );
    }

    const digest = commitInputDigest(
      READ_REFERENCE_METHOD,
      readInputDigest({
        referenceId: params.referenceId,
        offset: params.offset,
        lengthBytes: params.lengthBytes,
      }),
      options.proposalOrInputDigestSha256,
    );
    const requestMessage = create(ReadReferenceRequestSchema, {
      schema: this.#client.schemaIdentity(),
      referenceId: copyBytes(params.referenceId),
      offset: params.offset,
      lengthBytes: params.lengthBytes,
    });

    const { result } = await this.#client.call({
      method: READ_REFERENCE_METHOD,
      semantics: READ_RELEASE_SEMANTICS,
      requestSchema: ReadReferenceRequestSchema,
      requestMessage,
      responseSchema: ReadReferenceResultSchema,
      options: { ...options, proposalOrInputDigestSha256: digest },
      autoGenerateIdempotencyKey: true,
      redactProtobufDecodeError: true,
    });

    if (result.chunk.byteLength > MAX_BLOB_CHUNK_BYTES) {
      throw new IpcError(
        "FRAME_TOO_LARGE",
        `BlobReference chunk exceeds ${MAX_BLOB_CHUNK_BYTES} bytes`,
      );
    }
    if (BigInt(result.chunk.byteLength) > params.lengthBytes) {
      throw new IpcError(
        "COMPATIBILITY",
        "BlobReference chunk length exceeds requested lengthBytes",
      );
    }
    if (result.offset !== params.offset) {
      throw new BlobReferenceValidationError(
        "OFFSET_MISMATCH",
        "BlobReference response offset does not match request offset",
      );
    }
    if (result.chunkDigestSha256.byteLength !== SHA256_DIGEST_BYTES) {
      throw new BlobReferenceValidationError(
        "INVALID_DIGEST",
        `BlobReference chunk digest must contain ${SHA256_DIGEST_BYTES} bytes`,
      );
    }

    const actualDigest = createHash("sha256").update(result.chunk).digest();
    if (!timingSafeEqual(actualDigest, result.chunkDigestSha256)) {
      throw new BlobReferenceValidationError(
        "CHUNK_DIGEST_MISMATCH",
        "BlobReference chunk SHA-256 verification failed",
      );
    }
    return result;
  }

  async releaseReference(
    referenceId: Uint8Array,
    options: BlobCommandCallOptions = {},
  ): Promise<ReleaseReferenceResult> {
    if (referenceId.byteLength !== SABI_ID_BYTES) {
      throw new BlobReferenceValidationError(
        "INVALID_REFERENCE_ID",
        `referenceId must contain exactly ${SABI_ID_BYTES} bytes`,
      );
    }
    const bound = this.#bindCommand(options);
    const idempotencyKey = explicitOrGeneratedKey(options.idempotencyKey);
    let digest: Uint8Array = new Uint8Array();
    let commandProof: BlobCommandProofWire | undefined;
    if (bound.scope !== undefined) {
      digest = commitInputDigest(
        RELEASE_REFERENCE_METHOD,
        releaseInputDigest(referenceId, bound.scope),
        options.proposalOrInputDigestSha256,
      );
      if (bound.signer !== undefined) {
        commandProof = commandProofWire(
          bound.scope,
          this.#client.identity.principalId,
          bound.signer.sign(
            releaseCommandMessage(
              this.#commandActor(),
              idempotencyKey,
              referenceId,
              bound.scope,
            ),
          ),
        );
      }
    } else if (options.proposalOrInputDigestSha256 !== undefined) {
      if (options.proposalOrInputDigestSha256.byteLength !== SHA256_DIGEST_BYTES) {
        throw new BlobReferenceValidationError(
          "INVALID_DIGEST",
          `proposalOrInputDigestSha256 must contain exactly ${SHA256_DIGEST_BYTES} bytes`,
        );
      }
      digest = ownedBytes(options.proposalOrInputDigestSha256);
    }
    const requestMessage = create(ReleaseReferenceRequestSchema, {
      schema: this.#client.schemaIdentity(),
      referenceId: copyBytes(referenceId),
      commandProof,
    });

    const { result } = await this.#client.call({
      method: RELEASE_REFERENCE_METHOD,
      semantics: READ_RELEASE_SEMANTICS,
      requestSchema: ReleaseReferenceRequestSchema,
      requestMessage,
      responseSchema: ReleaseReferenceResultSchema,
      options: {
        ...options,
        idempotencyKey,
        proposalOrInputDigestSha256: digest,
      },
      autoGenerateIdempotencyKey: false,
      redactProtobufDecodeError: true,
    });
    if (result.released) {
      this.#knownTokens.delete(tokenKey(referenceId));
    }
    return result;
  }
}

function validateChunkBound(field: string, value: bigint): void {
  if (value <= 0n) {
    throw new BlobReferenceValidationError(
      "INVALID_CHUNK_BOUND",
      `${field} must be within 1..=${MAX_BLOB_CHUNK_BYTES}`,
    );
  }
  if (value > MAX_BLOB_CHUNK_BIGINT) {
    throw new IpcError(
      "FRAME_TOO_LARGE",
      `${field} exceeds MAX_BLOB_CHUNK_BYTES (${MAX_BLOB_CHUNK_BYTES})`,
    );
  }
}

function validateRelativePathHandle(pathHandle: string): void {
  if (
    pathHandle.length === 0 ||
    pathHandle.length > 1024 ||
    pathHandle.includes("\0") ||
    pathHandle.includes("\\")
  ) {
    throw new BlobReferenceValidationError(
      "INVALID_PATH_HANDLE",
      "pathHandle must be a bounded relative POSIX path",
    );
  }
  const segments = pathHandle.split("/");
  if (
    segments.length > 32 ||
    segments.some(
      (segment) =>
        segment.length === 0 ||
        segment === "." ||
        segment === ".." ||
        segment.length > 255,
    )
  ) {
    throw new BlobReferenceValidationError(
      "INVALID_PATH_HANDLE",
      "pathHandle contains invalid path segments",
    );
  }
}

function tokenKey(referenceId: Uint8Array): string {
  return Buffer.from(referenceId).toString("hex");
}
