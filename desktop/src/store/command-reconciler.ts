// ControlCommand Outcome Reconciler & Anti-Blind-Retry Guard ([CTRL-RECOVERY-001]).
// Authority: ADR-0025 Decision 2 & Decision 4, v0.5 §25.3 [CTRL-RECOVERY-001], [RCPT-PARTIAL-001].
// Prevents duplicate side effects when transport/IPC drops mid-flight by fencing target keys
// in `UNKNOWN_NEEDS_RECONCILE` until `getControlCommandStatus` resolves the authoritative outcome.

import {
  queryControlCommandStatus,
  submitControl,
  type StageDReadReceipt,
} from "../ipc";
import type {
  AnyControlActionInput,
  ControlScopeDto,
  OutcomeDto,
  StageDMutationOutcomeDto,
  TypedReceiptDto,
} from "../types";

export const BLIND_RETRY_FORBIDDEN_ON_UNKNOWN =
  "BLIND_RETRY_FORBIDDEN_ON_UNKNOWN" as const;

export const SAFE_TO_ISSUE_FRESH_COMMAND =
  "SAFE_TO_ISSUE_FRESH_COMMAND" as const;

export type TrackedCommandState =
  | "IN_FLIGHT"
  | "SUCCEEDED"
  | "REJECTED"
  | "UNKNOWN_NEEDS_RECONCILE";

export type ReconcileResolution =
  | "SUCCEEDED"
  | "REJECTED"
  | typeof SAFE_TO_ISSUE_FRESH_COMMAND
  | "UNKNOWN_NEEDS_RECONCILE";

export class BlindRetryForbiddenError extends Error {
  public readonly code = BLIND_RETRY_FORBIDDEN_ON_UNKNOWN;
  public readonly targetKey: string;
  public readonly blockingCommandIdHex: string;

  public constructor(targetKey: string, blockingCommandIdHex: string) {
    super(
      `${BLIND_RETRY_FORBIDDEN_ON_UNKNOWN}: target '${targetKey}' has unresolved command '${blockingCommandIdHex}' that must be reconciled via getControlCommandStatus before retrying`,
    );
    this.name = "BlindRetryForbiddenError";
    this.targetKey = targetKey;
    this.blockingCommandIdHex = blockingCommandIdHex;
  }
}

export interface TrackedCommandEntry<TAction = AnyControlActionInput> {
  readonly controlCommandIdHex: string;
  readonly targetKey: string;
  readonly action: TAction | null;
  readonly state: TrackedCommandState;
  /** The status describes the ID's history, but cannot prove this particular intent. */
  readonly unbound?: boolean;
  readonly reconcileResolution: ReconcileResolution | null;
  readonly safeToIssueFreshCommand: boolean;
  readonly receiptHex: string | null;
  readonly receiptIdHex: string | null;
  readonly failureCode: string | null;
  readonly failureMessage: string | null;
  readonly createdAtMs: number;
  readonly updatedAtMs: number;
}

export interface AuthoritativeCommandStatusProbe {
  readonly state: string;
  readonly controlCommandIdHex?: string;
  readonly scope?: string;
  readonly targetIdHex?: string;
  readonly receiptIdHex?: string | null;
  readonly failureCode?: string | null;
  readonly failureRetry?: string | null;
  readonly failureSafeMessage?: string | null;
}

export type CommandStatusQueryResponse =
  | StageDReadReceipt<"command_status_queried">
  | AuthoritativeCommandStatusProbe;

export type DispatchCommandTransport<
  TAction = AnyControlActionInput,
  TOutcome = OutcomeDto | StageDMutationOutcomeDto,
> = (
  action: TAction,
  meta: {
    readonly controlCommandIdHex: string;
    readonly targetKey: string;
  },
) => Promise<TypedReceiptDto<TOutcome>>;

export type GetControlCommandStatusTransport = (
  controlCommandIdHex: string,
) => Promise<CommandStatusQueryResponse>;

export interface CommandReconcilerOptions<
  TAction = AnyControlActionInput,
  TOutcome = OutcomeDto | StageDMutationOutcomeDto,
> {
  readonly dispatchCommand?: DispatchCommandTransport<TAction, TOutcome>;
  readonly getControlCommandStatus?: GetControlCommandStatusTransport;
  readonly nowMs?: () => number;
}

export interface DispatchRequest<TAction = AnyControlActionInput> {
  readonly action: TAction;
  readonly targetKey?: string;
  /** Explicit replay / diagnostic ID. A status read alone cannot bind its original verb. */
  readonly controlCommandIdHex?: string;
}

export type CommandDispatchResult<
  TOutcome = OutcomeDto | StageDMutationOutcomeDto,
> =
  | {
      readonly ok: true;
      readonly state: "SUCCEEDED";
      readonly controlCommandIdHex: string;
      readonly targetKey: string;
      readonly receipt: TypedReceiptDto<TOutcome>;
    }
  | {
      readonly ok: true;
      readonly state: "SUCCEEDED";
      readonly controlCommandIdHex: string;
      readonly targetKey: string;
      /** A status read returns a reference, never the missing write receipt. */
      readonly receiptIdHex: string;
      readonly recovered: true;
    }
  | {
      readonly ok: false;
      readonly state: "REJECTED";
      readonly code: string;
      readonly message: string;
      readonly controlCommandIdHex: string;
      readonly targetKey: string;
      readonly receipt?: TypedReceiptDto<TOutcome>;
    }
  | {
      readonly ok: false;
      readonly state: "UNKNOWN_NEEDS_RECONCILE";
      readonly code: "TRANSPORT_OUTCOME_UNKNOWN";
      readonly message: string;
      readonly controlCommandIdHex: string;
      readonly targetKey: string;
    }
  | {
      readonly ok: false;
      readonly state: "UNKNOWN_NEEDS_RECONCILE";
      readonly code: typeof BLIND_RETRY_FORBIDDEN_ON_UNKNOWN;
      readonly message: string;
      readonly controlCommandIdHex: string;
      readonly blockingCommandIdHex: string;
      readonly targetKey: string;
    };

export type BlindRetryAttemptResult =
  | {
      readonly ok: false;
      readonly accepted: false;
      readonly code: typeof BLIND_RETRY_FORBIDDEN_ON_UNKNOWN;
      readonly state: "UNKNOWN_NEEDS_RECONCILE";
      readonly targetKey: string;
      readonly blockingCommandIdHex: string;
      readonly message: string;
    }
  | {
      readonly ok: true;
      readonly accepted: true;
      readonly code: typeof SAFE_TO_ISSUE_FRESH_COMMAND;
      readonly targetKey: string;
    };

export interface CommandReconcileResult {
  readonly controlCommandIdHex: string;
  readonly targetKey: string;
  readonly state: TrackedCommandState;
  readonly resolution: ReconcileResolution;
  readonly safeToIssueFreshCommand: boolean;
  readonly receiptIdHex: string | null;
  readonly failureCode: string | null;
  readonly failureMessage: string | null;
}

const ID_HEX = /^[0-9a-f]{32}$/i;

function freshCommandId(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(16));
  return Array.from(bytes, (byte) => byte.toString(16).padStart(2, "0")).join("");
}

function controlTargetId(action: unknown): string | undefined {
  if (!action || typeof action !== "object") return undefined;
  const input = action as Record<string, unknown>;
  for (const key of [
    "targetIdHex", "nodeIdHex", "planIdHex", "processIdHex", "topicIdHex",
    "attemptIdHex", "operationIdHex", "candidateIdHex", "scopeTargetIdHex",
    "associationIdHex", "grantIdHex",
  ]) {
    const value = input[key];
    if (typeof value === "string") return value.trim().toLowerCase();
  }
  return undefined;
}

export function deriveLogicalTargetKey(action: unknown): string {
  if (typeof action !== "object" || action === null) {
    return "scope:unknown";
  }
  const rec = action as Record<string, unknown>;
  const actionKind = typeof rec.action === "string" ? rec.action : "command";
  const scope = typeof rec.scope === "string" ? rec.scope : "default";
  const target = controlTargetId(action) ?? "global";
  // Both spellings compile to the same write in normalizeControlAction.
  if (actionKind === "scoped-operation" && typeof rec.verb === "string") {
    const kind = rec.verb.endsWith("-application") ? rec.verb : rec.verb + "-operation";
    return `${scope}:${kind}:${target}`;
  }
  const verb = typeof rec.verb === "string" ? `:${rec.verb}` : "";
  return `${scope}:${actionKind}${verb}:${target}`;
}

function isOutcomeFailure(
  outcome: unknown,
): outcome is Extract<OutcomeDto, { kind: "failure" }> {
  return (
    typeof outcome === "object" &&
    outcome !== null &&
    (outcome as { kind?: unknown }).kind === "failure"
  );
}

function workstationResultKind(action: unknown): string | undefined {
  const input = action as { action?: string; verb?: string } | null;
  const verb = input?.action === "scoped-operation" ? input.verb : input?.action;
  switch (verb) {
    case "pause": case "pause-operation": return "operation_paused";
    case "resume": case "resume-operation": return "operation_resumed";
    case "cancel": case "cancel-operation": return "operation_cancelled";
    case "disable-application": return "application_disabled";
    case "uninstall-application": return "application_uninstalled";
    default: return undefined;
  }
}

function isTransportAmbiguousFailure(
  failure: Extract<OutcomeDto, { kind: "failure" }>,
): boolean {
  const code = failure.code.trim().toUpperCase().replace(/^SABI_ERROR_CODE_/, "");
  const retry = failure.retry.trim().toUpperCase().replace(/^RETRY_DIRECTIVE_/, "");
  return (
    code === "IPC" ||
    code === "TIMEOUT" ||
    code === "DEADLINE" ||
    code === "DEADLINE_EXCEEDED" ||
    code === "UNCERTAIN" ||
    code === "HOST_LOST" ||
    code === "EFFECT_UNKNOWN" ||
    retry === "QUERY_OPERATION_OR_RETRY_SAME_IDEMPOTENCY_KEY" ||
    retry === "RETRY_SAME_IDEMPOTENCY_KEY" ||
    retry === "RECONCILE_FIRST"
  );
}

function extractErrorMessage(err: unknown): string {
  if (err instanceof Error) {
    return err.message;
  }
  if (typeof err === "object" && err !== null) {
    const rec = err as { code?: unknown; message?: unknown };
    if (typeof rec.message === "string") {
      return typeof rec.code === "string"
        ? `${rec.code}: ${rec.message}`
        : rec.message;
    }
  }
  return String(err);
}

function isFullStatusReceipt(
  res: CommandStatusQueryResponse,
): res is StageDReadReceipt<"command_status_queried"> {
  return (
    typeof res === "object" &&
    res !== null &&
    "outcome" in res &&
    typeof (res as { outcome?: unknown }).outcome === "object" &&
    (res as { outcome?: unknown }).outcome !== null
  );
}

function reconciliationResult(entry: TrackedCommandEntry<unknown>): CommandReconcileResult {
  return {
    controlCommandIdHex: entry.controlCommandIdHex,
    targetKey: entry.targetKey,
    state: entry.state,
    resolution: entry.reconcileResolution ?? "UNKNOWN_NEEDS_RECONCILE",
    safeToIssueFreshCommand: entry.safeToIssueFreshCommand,
    receiptIdHex: entry.receiptIdHex,
    failureCode: entry.failureCode,
    failureMessage: entry.failureMessage,
  };
}

export class ControlCommandReconciler<
  TAction = AnyControlActionInput,
  TOutcome = OutcomeDto | StageDMutationOutcomeDto,
> {
  private readonly dispatchTransport: DispatchCommandTransport<TAction, TOutcome>;
  private readonly statusTransport: GetControlCommandStatusTransport;
  private readonly nowMs: () => number;
  private readonly entries = new Map<string, TrackedCommandEntry<TAction>>();
  private readonly unknownLockByTargetKey = new Map<string, string>();
  private epoch = 0;

  public constructor(
    options: CommandReconcilerOptions<TAction, TOutcome> = {},
  ) {
    this.dispatchTransport =
      options.dispatchCommand ??
      ((action, meta) =>
        submitControl(
          action as AnyControlActionInput,
          meta.controlCommandIdHex,
        ) as Promise<TypedReceiptDto<TOutcome>>);
    this.statusTransport =
      options.getControlCommandStatus ?? queryControlCommandStatus;
    this.nowMs = options.nowMs ?? (() => Date.now());
  }

  public getEntry(
    controlCommandIdHex: string,
  ): TrackedCommandEntry<TAction> | undefined {
    return this.entries.get(controlCommandIdHex.toLowerCase());
  }

  public listEntries(): readonly TrackedCommandEntry<TAction>[] {
    return [...this.entries.values()];
  }

  public getBlockingUnknownCommandId(targetKey: string): string | null {
    const cmdId = this.unknownLockByTargetKey.get(targetKey);
    if (cmdId === undefined) {
      return null;
    }
    const entry = this.entries.get(cmdId);
    if (entry?.state !== "UNKNOWN_NEEDS_RECONCILE" && entry?.state !== "IN_FLIGHT") {
      this.unknownLockByTargetKey.delete(targetKey);
      return null;
    }
    return cmdId;
  }

  public isTargetBlockedByUnknown(targetKey: string): boolean {
    return this.getBlockingUnknownCommandId(targetKey) !== null;
  }

  public assertCanIssueForTarget(targetKey: string): void {
    const blockingId = this.getBlockingUnknownCommandId(targetKey);
    if (blockingId !== null) {
      throw new BlindRetryForbiddenError(targetKey, blockingId);
    }
  }

  public markUnknownNeedsReconcile(
    controlCommandIdHex: string,
    targetKey: string,
    failureMessage = "Transport disconnected before receipt confirmation",
    action: TAction | null = null,
    unbound = false,
  ): TrackedCommandEntry<TAction> {
    controlCommandIdHex = controlCommandIdHex.toLowerCase();
    const now = this.nowMs();
    const existing = this.getEntry(controlCommandIdHex);
    const entry: TrackedCommandEntry<TAction> = {
      controlCommandIdHex,
      targetKey,
      action: action ?? existing?.action ?? null,
      unbound: unbound || existing?.unbound,
      state: "UNKNOWN_NEEDS_RECONCILE",
      reconcileResolution: "UNKNOWN_NEEDS_RECONCILE",
      safeToIssueFreshCommand: false,
      receiptHex: existing?.receiptHex ?? null,
      receiptIdHex: existing?.receiptIdHex ?? null,
      failureCode: "TRANSPORT_OUTCOME_UNKNOWN",
      failureMessage,
      createdAtMs: existing?.createdAtMs ?? now,
      updatedAtMs: now,
    };
    this.entries.set(controlCommandIdHex, entry);
    this.unknownLockByTargetKey.set(targetKey, controlCommandIdHex);
    return entry;
  }

  /**
   * Explicit blind-retry probe: refuses with `BLIND_RETRY_FORBIDDEN_ON_UNKNOWN`
   * whenever `targetKey` has an unresolved `UNKNOWN_NEEDS_RECONCILE` command,
   * NEVER invoking `dispatchCommand`.
   */
  public retryBlindly(targetKey: string): BlindRetryAttemptResult {
    const blockingId = this.getBlockingUnknownCommandId(targetKey);
    if (blockingId !== null) {
      return {
        ok: false,
        accepted: false,
        code: BLIND_RETRY_FORBIDDEN_ON_UNKNOWN,
        state: "UNKNOWN_NEEDS_RECONCILE",
        targetKey,
        blockingCommandIdHex: blockingId,
        message: `${BLIND_RETRY_FORBIDDEN_ON_UNKNOWN}: reconcile command ${blockingId} via getControlCommandStatus before retrying '${targetKey}'`,
      };
    }
    return {
      ok: true,
      accepted: true,
      code: SAFE_TO_ISSUE_FRESH_COMMAND,
      targetKey,
    };
  }

  public async dispatch(
    request: DispatchRequest<TAction>,
  ): Promise<CommandDispatchResult<TOutcome>> {
    const targetKey =
      request.targetKey ?? deriveLogicalTargetKey(request.action);
    const blockingId = this.getBlockingUnknownCommandId(targetKey);
    if (blockingId !== null) {
      return {
        ok: false,
        state: "UNKNOWN_NEEDS_RECONCILE",
        code: BLIND_RETRY_FORBIDDEN_ON_UNKNOWN,
        controlCommandIdHex: blockingId,
        blockingCommandIdHex: blockingId,
        targetKey,
        message: `${BLIND_RETRY_FORBIDDEN_ON_UNKNOWN}: target '${targetKey}' is fenced by unresolved command '${blockingId}'`,
      };
    }

    const canonicalId = request.controlCommandIdHex === undefined
      ? freshCommandId()
      : request.controlCommandIdHex.toLowerCase();
    const previous = this.entries.get(canonicalId);
    if (!ID_HEX.test(canonicalId) || (previous && (
      previous.targetKey !== targetKey ||
      JSON.stringify(previous.action) !== JSON.stringify(request.action)
    ))) {
      return {
        ok: false, state: "REJECTED", targetKey, controlCommandIdHex: canonicalId,
        code: previous ? "COMMAND_ID_CONFLICT" : "INVALID_COMMAND_ID",
        message: previous ? "Command ID already belongs to a different request" : "Expected a 16-byte command ID",
      };
    }
    const startedAt = this.nowMs();
    const epoch = this.epoch;
    // Keep the dispatched payload stable even if its originating UI is edited.
    const action = structuredClone(request.action);
    let binding = request.controlCommandIdHex === undefined ? JSON.stringify(action) : null;
    const expectedKind = workstationResultKind(action);
    const unknown = (message: string) => ({
      ok: false, state: "UNKNOWN_NEEDS_RECONCILE", code: "TRANSPORT_OUTCOME_UNKNOWN",
      message, controlCommandIdHex: canonicalId, targetKey,
    } as const);

    this.unknownLockByTargetKey.set(targetKey, canonicalId);
    this.entries.set(canonicalId, {
      controlCommandIdHex: canonicalId,
      targetKey,
      action,
      state: "IN_FLIGHT",
      reconcileResolution: null,
      safeToIssueFreshCommand: false,
      receiptHex: null,
      receiptIdHex: null,
      failureCode: null,
      failureMessage: null,
      createdAtMs: startedAt,
      updatedAtMs: startedAt,
    });

    try {
      const receipt = await this.dispatchTransport(action, {
        controlCommandIdHex: canonicalId,
        targetKey,
      });
      if (this.epoch !== epoch) return unknown("Command context changed");

      if (receipt.controlCommandIdHex?.toLowerCase() !== canonicalId) {
        throw new Error("Write receipt does not match the submitted command ID");
      }

      const finishedAt = this.nowMs();

      if (isOutcomeFailure(receipt.outcome)) {
        if (isTransportAmbiguousFailure(receipt.outcome)) {
          throw new Error(receipt.outcome.safeMessage);
        }

        const rejectedEntry: TrackedCommandEntry<TAction> = {
          controlCommandIdHex: canonicalId,
          targetKey,
          action,
          state: "REJECTED",
          reconcileResolution: "REJECTED",
          safeToIssueFreshCommand: true,
          receiptHex: receipt.receiptHex,
          receiptIdHex: null,
          failureCode: receipt.outcome.code,
          failureMessage: receipt.outcome.safeMessage,
          createdAtMs: startedAt,
          updatedAtMs: finishedAt,
        };
        this.entries.set(canonicalId, rejectedEntry);
        return {
          ok: false,
          state: "REJECTED",
          code: receipt.outcome.code,
          message: receipt.outcome.safeMessage,
          controlCommandIdHex: canonicalId,
          targetKey,
          receipt,
        };
      }

      if (expectedKind && (receipt.outcome as { kind?: string })?.kind !== expectedKind) {
        // A status snapshot has no verb to resolve contradictory evidence.
        binding = null;
        throw new Error("Write receipt does not match the submitted action");
      }
      const receiptIdHex = (receipt.outcome as { receiptIdHex?: string }).receiptIdHex;
      if (!receiptIdHex || !ID_HEX.test(receiptIdHex)) {
        throw new Error("Write response is missing the receipt reference");
      }

      const succeededEntry: TrackedCommandEntry<TAction> = {
        controlCommandIdHex: canonicalId,
        targetKey,
        action,
        state: "SUCCEEDED",
        reconcileResolution: "SUCCEEDED",
        safeToIssueFreshCommand: true,
        receiptHex: receipt.receiptHex,
        receiptIdHex,
        failureCode: null,
        failureMessage: null,
        createdAtMs: startedAt,
        updatedAtMs: finishedAt,
      };
      this.entries.set(canonicalId, succeededEntry);
      return {
        ok: true,
        state: "SUCCEEDED",
        controlCommandIdHex: canonicalId,
        targetKey,
        receipt,
      };
    } catch (err: unknown) {
      if (this.epoch !== epoch) return unknown("Command context changed");
      const msg = extractErrorMessage(err);
      const pending = this.markUnknownNeedsReconcile(canonicalId, targetKey, msg, action,
        binding === null || binding !== JSON.stringify(action));
      // One read-only probe. The original ID stays fenced on a failed,
      // missing, ambiguous, or unrelated reply. Never resend the action.
      const status = await this.readStatus(canonicalId, { pending, binding });
      if (this.epoch !== epoch) return unknown("Command context changed");
      if (status.state === "SUCCEEDED" && status.receiptIdHex) {
        return {
          ok: true, state: "SUCCEEDED", controlCommandIdHex: canonicalId,
          recovered: true, receiptIdHex: status.receiptIdHex, targetKey,
        };
      }
      if (status.state === "REJECTED") {
        return {
          ok: false, state: "REJECTED", controlCommandIdHex: canonicalId,
          code: status.failureCode ?? "COMMAND_REJECTED",
          message: status.failureMessage ?? "Command rejected", targetKey,
        };
      }
      return unknown(msg);
    }
  }

  /** A missing record cannot clear a lock because the status ledger is bounded. */
  public async reconcile(
    controlCommandIdHex: string,
  ): Promise<CommandReconcileResult> {
    return this.readStatus(controlCommandIdHex);
  }

  private async readStatus(
    controlCommandIdHex: string,
    automatic?: { pending: TrackedCommandEntry<TAction>; binding: string | null },
  ): Promise<CommandReconcileResult> {
    const epoch = this.epoch;
    const canonicalId = controlCommandIdHex.toLowerCase();
    const existing = this.entries.get(canonicalId);
    const targetKey = existing?.targetKey ?? `reconcile:${canonicalId}`;
    if (existing && existing.state !== "UNKNOWN_NEEDS_RECONCILE") {
      return reconciliationResult(existing);
    }

    let state: CommandReconcileResult["state"] = "UNKNOWN_NEEDS_RECONCILE";
    let receiptIdHex: string | null = null;
    let failureCode: string | null = null;
    let failureMessage: string | null = null;
    try {
      const response = await this.statusTransport(canonicalId);
      // The outer ID belongs to the read. Only the nested snapshot
      // identifies the write. A failed read says nothing about the write.
      const full = isFullStatusReceipt(response);
      const status = full ? response.outcome : response;
      if ("kind" in status && status.kind === "failure") {
        failureCode = status.code;
        failureMessage = status.safeMessage;
      } else if (!("state" in status)) {
        throw new Error("Expected a command status snapshot");
      } else {
        const target = controlTargetId(existing?.action);
        const scope = (existing?.action as { scope?: string } | null)?.scope;
        const actualScope = status.scope?.toLowerCase().replace(/^control_scope_/, "").replaceAll("_", "-");
        if (status.controlCommandIdHex?.toLowerCase() !== canonicalId ||
            (target && (full || status.targetIdHex) && target !== status.targetIdHex?.toLowerCase()) ||
            (scope && (full || status.scope) && scope !== actualScope)) {
          throw new Error("Command status does not match the submitted command");
        }

        const raw = status.state.trim().toLowerCase().replace(/^control_command_lifecycle_state_/, "");
        failureCode = status.failureCode ?? null;
        failureMessage = status.failureSafeMessage ?? null;
        if (["completed", "succeeded", "committed"].includes(raw) && !failureCode &&
            status.receiptIdHex && ID_HEX.test(status.receiptIdHex)) {
          state = "SUCCEEDED";
          receiptIdHex = status.receiptIdHex;
          failureMessage = null;
        } else if (["rejected", "failed"].includes(raw) &&
            (!full || (failureCode && !status.receiptIdHex)) &&
            !isTransportAmbiguousFailure({
              kind: "failure", code: failureCode ?? "", retry: status.failureRetry ?? "",
              safeMessage: failureMessage ?? "",
            })) {
          state = "REJECTED";
          failureCode ??= "COMMAND_REJECTED";
          failureMessage ??= "Authoritative status reported rejection";
        } else {
          failureMessage ??= `Command remains unresolved (${raw})`;
        }
      }
    } catch (err: unknown) {
      failureCode = "TRANSPORT_OUTCOME_UNKNOWN";
      failureMessage = extractErrorMessage(err);
    }

    if (epoch !== this.epoch) {
      return {
        controlCommandIdHex: canonicalId, targetKey,
        state: "UNKNOWN_NEEDS_RECONCILE", resolution: "UNKNOWN_NEEDS_RECONCILE",
        safeToIssueFreshCommand: false, receiptIdHex: null, failureCode: null, failureMessage: null,
      };
    }
    const current = this.entries.get(canonicalId);
    // The wire status has no command digest. An external ID could belong to
    // an earlier verb on the very same target. Only an explicit lookup may
    // report its status. Never infer the outcome of this write from it.
    if (automatic && (automatic.binding === null || automatic.pending !== current ||
        JSON.stringify(current.action) !== automatic.binding)) {
      return reconciliationResult(automatic.pending);
    }
    // An older query cannot undo a terminal result or reopen a newer write.
    if (current && current.state !== "UNKNOWN_NEEDS_RECONCILE") {
      return reconciliationResult(current);
    }
    const updatedAtMs = this.nowMs();
    const next: TrackedCommandEntry<TAction> = {
      controlCommandIdHex: canonicalId,
      targetKey,
      action: existing?.action ?? null,
      state,
      reconcileResolution: state,
      safeToIssueFreshCommand: state !== "UNKNOWN_NEEDS_RECONCILE",
      receiptHex: existing?.receiptHex ?? null,
      receiptIdHex,
      failureCode,
      failureMessage,
      createdAtMs: existing?.createdAtMs ?? updatedAtMs,
      updatedAtMs,
    };
    if (current?.unbound) {
      return { ...reconciliationResult(next), resolution: "UNKNOWN_NEEDS_RECONCILE", safeToIssueFreshCommand: false };
    }
    if (!existing || current) {
      this.entries.set(canonicalId, next);
      if (state === "UNKNOWN_NEEDS_RECONCILE") {
        this.unknownLockByTargetKey.set(targetKey, canonicalId);
      } else if (this.unknownLockByTargetKey.get(targetKey) === canonicalId) {
        this.unknownLockByTargetKey.delete(targetKey);
      }
    }
    return reconciliationResult(next);
  }

  public clearAll(): void {
    this.epoch += 1;
    this.entries.clear();
    this.unknownLockByTargetKey.clear();
  }
}

export function createCommandReconciler<
  TAction = AnyControlActionInput,
  TOutcome = OutcomeDto | StageDMutationOutcomeDto,
>(
  options?: CommandReconcilerOptions<TAction, TOutcome>,
): ControlCommandReconciler<TAction, TOutcome> {
  return new ControlCommandReconciler<TAction, TOutcome>(options);
}

/* ==========================================================================
   Batch Per-Target Outcome Summarizer ([RCPT-PARTIAL-001] & [CTRL-RECOVERY-001])
   ========================================================================== */

export type BatchTargetOutcomeStatus =
  | "succeeded"
  | "rejected"
  | "pending"
  | "unknown";

export interface BatchTargetOutcomeEntry {
  readonly targetIdHex: string;
  readonly targetLabel?: string;
  readonly scope?: ControlScopeDto | string;
  readonly state: TrackedCommandState | BatchTargetOutcomeStatus | string;
  readonly controlCommandIdHex?: string | null;
  readonly receiptIdHex?: string | null;
  readonly reason?: string | null;
}

export interface BatchTargetOutcomeRow {
  readonly targetIdHex: string;
  readonly targetLabel: string;
  readonly scope: string;
  readonly status: BatchTargetOutcomeStatus;
  readonly controlCommandIdHex: string | null;
  readonly receiptIdHex: string | null;
  readonly reason: string | null;
  readonly requiresReconcileBeforeRetry: boolean;
}

export interface BatchTargetOutcomeSummary {
  readonly total: number;
  readonly succeeded: number;
  readonly rejected: number;
  readonly pending: number;
  readonly unknown: number;
  readonly isPartial: boolean;
  readonly hasUnknownRequiringReconcile: boolean;
  readonly rows: readonly BatchTargetOutcomeRow[];
}

function classifyBatchTargetStatus(raw: string): BatchTargetOutcomeStatus {
  const norm = raw.trim().toLowerCase();
  if (norm === "succeeded" || norm === "committed" || norm === "completed") {
    return "succeeded";
  }
  if (norm === "rejected" || norm === "failed" || norm === "cancelled") {
    return "rejected";
  }
  if (norm === "in_flight" || norm === "pending" || norm === "running") {
    return "pending";
  }
  return "unknown";
}

export function summarizeBatchTargetOutcomes(
  entries: readonly BatchTargetOutcomeEntry[],
): BatchTargetOutcomeSummary {
  let succeeded = 0;
  let rejected = 0;
  let pending = 0;
  let unknown = 0;
  const rows: BatchTargetOutcomeRow[] = [];

  for (const item of entries) {
    const status = classifyBatchTargetStatus(item.state);
    if (status === "succeeded") {
      succeeded += 1;
    } else if (status === "rejected") {
      rejected += 1;
    } else if (status === "pending") {
      pending += 1;
    } else {
      unknown += 1;
    }

    rows.push({
      targetIdHex: item.targetIdHex,
      targetLabel: item.targetLabel ?? item.targetIdHex,
      scope: item.scope ?? "task",
      status,
      controlCommandIdHex: item.controlCommandIdHex ?? null,
      receiptIdHex: item.receiptIdHex ?? null,
      reason: item.reason ?? null,
      requiresReconcileBeforeRetry: status === "unknown",
    });
  }

  const total = rows.length;
  const isPartial = succeeded > 0 && succeeded < total;

  return {
    total,
    succeeded,
    rejected,
    pending,
    unknown,
    isPartial,
    hasUnknownRequiringReconcile: unknown > 0,
    rows,
  };
}
