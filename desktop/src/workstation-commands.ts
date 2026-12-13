// Workstation writes are bound to the rows shown by the active host. The
// authority retains the final say on permissions, state and revisions.
import {
  resolveTaskRowAllowedVerbs,
  type WorkstationCompositor,
  type WorkstationCompositorSnapshot,
  type WorkstationTaskRowInput,
} from "./compositor";
import { computeLauncherAppVerbs, type ApplicationMutationTarget, type InstalledApplicationEntry } from "./dock";
import { queryControlCommandStatus } from "./ipc";
import type { AnyControlActionInput, ConfigDto } from "./types";

type TaskVerb = "pause" | "resume" | "cancel";
type AppVerb = "disable-application" | "uninstall-application";
type Verb = TaskVerb | AppVerb;
type Phase = "submitting" | "checking" | "completed" | "rejected" | "unknown" | "unavailable";

interface Notice {
  readonly key: string;
  readonly verb: Verb;
  readonly label: string;
  readonly action?: AnyControlActionInput;
  phase: Phase;
  id?: string;
  unbound?: boolean;
}

const copy = {
  "zh-CN": {
    pause: "暂停", resume: "继续", cancel: "取消",
    "disable-application": "禁用", "uninstall-application": "卸载",
    submitting: "正在提交", checking: "正在查询", completed: "操作已完成",
    rejected: "操作被拒绝", unknown: "结果待查，请勿重复提交",
    unavailable: "操作不可用，未提交", query: "查询结果", close: "关闭",
  },
  "en-US": {
    pause: "Pause", resume: "Resume", cancel: "Cancel",
    "disable-application": "Disable", "uninstall-application": "Uninstall",
    submitting: "Submitting", checking: "Checking", completed: "Action completed",
    rejected: "Action rejected", unknown: "Outcome unknown. Do not resubmit.",
    unavailable: "Unavailable. Nothing submitted.", query: "Check result", close: "Dismiss",
  },
};

function unresolved(row: Notice): boolean {
  return row.phase === "unknown" || row.phase === "checking" || row.phase === "submitting";
}

/** Ephemeral scope shared by pending commands and layout acknowledgements. Never log or persist. */
export function workstationContextKey(connection: Pick<ConfigDto, "socketPath" | "keyFile">,
  view: WorkstationCompositorSnapshot): string {
  return JSON.stringify([connection.socketPath, connection.keyFile, view.activePrincipal.principalIdHex,
    view.activePrincipal.dataContainerScopeIdHex, view.activeWorkspaceIdHex]);
}

export function withTaskActivity(entry: InstalledApplicationEntry, tasks: readonly WorkstationTaskRowInput[],
  complete: boolean): InstalledApplicationEntry {
  let active = false;
  let uncertain = !complete;
  for (const task of tasks) {
    if (task.isTerminal || task.applicationIdHex === null) continue;
    if (!task.applicationIdHex || !/^(?!0{32}$)[0-9a-f]{32}$/i.test(task.applicationIdHex)) {
      uncertain = true;
    } else if (task.applicationIdHex.toLowerCase() === entry.applicationIdHex.toLowerCase()) {
      if (task.installationGeneration === entry.installationGeneration) active = true;
      else uncertain = true;
    }
  }
  return { ...entry, hasActiveTasks: active, taskActivityIncomplete: uncertain };
}

export class WorkstationCommands {
  private rows = new Map<string, Notice>();
  private readonly parked = new Map<string, Map<string, Notice>>();
  private context?: string;
  private epoch = 0;
  private confirmationId?: string;

  constructor(
    private readonly shell: WorkstationCompositor,
    private readonly checkHost: () => Promise<boolean>,
    private readonly refresh: () => void,
    private readonly doc: Document = document,
    private readonly verifyRemoval: (entry: InstalledApplicationEntry) => Promise<boolean> = async () => false,
  ) {}

  // Only the verified original user and workspace can reactivate these
  // controls. Never carry terminal notices or late replies across a lock.
  public deactivate(forget = false): void {
    const context = this.context;
    this.context = undefined;
    this.epoch++;
    if (this.confirmationId && this.shell.getSnapshot().activeZ4Modal?.promptId === this.confirmationId) {
      this.shell.cancelZ4Modal();
    }
    this.confirmationId = undefined;
    const ledger = this.shell.commandReconciler;
    for (const [key, row] of this.rows) {
      const id = row.id ?? ledger.getBlockingUnknownCommandId(key);
      if (forget || !id || !unresolved(row)) this.rows.delete(key);
      else this.rows.set(key, { ...row, id, unbound: ledger.getEntry(id)?.unbound, phase: "unknown" });
    }
    if (forget) this.parked.clear();
    else if (context && this.rows.size) this.parked.set(context, this.rows);
    this.rows = new Map();
    ledger.clearAll();
    this.shell.setCommandFeedback(null);
  }

  public activate(connection: Pick<ConfigDto, "socketPath" | "keyFile">): void {
    const view = this.shell.getSnapshot();
    if (!connection.socketPath || !connection.keyFile || view.sessionState !== "ACTIVE") {
      this.deactivate();
      return;
    }
    const context = workstationContextKey(connection, view);
    if (this.context === context) return;
    if (this.context) this.deactivate();
    this.context = context;
    this.rows = this.parked.get(context) ?? new Map();
    this.parked.delete(context);
    for (const row of this.rows.values()) {
      if (row.id && row.action) {
        this.shell.commandReconciler.markUnknownNeedsReconcile(row.id, row.key, undefined, row.action, row.unbound);
      }
    }
    this.render();
  }

  private live(epoch: number): boolean {
    const view = this.shell.getSnapshot();
    return epoch === this.epoch && !!this.context && view.sessionState === "ACTIVE" && !view.z4Active;
  }

  private async verified(epoch: number): Promise<boolean> {
    return this.live(epoch) && await this.checkHost().catch(() => false) && this.live(epoch);
  }

  public async readStatus(id: string) {
    const epoch = this.epoch;
    if (!(await this.verified(epoch))) throw new Error("Command context unavailable");
    const reply = await queryControlCommandStatus(id);
    if (!(await this.verified(epoch))) throw new Error("Command context changed");
    return reply;
  }

  public task(task: WorkstationTaskRowInput, verb: TaskVerb): Promise<void> {
    const id = task.taskId.toLowerCase();
    const revision = task.expectedRevision;
    const valid = () => {
      const view = this.shell.getSnapshot();
      return view.tasks.includes(task) && task.workspaceIdHex === view.activeWorkspaceIdHex &&
        task.expectedRevision === revision && task.taskId.toLowerCase() === id &&
        view.tasks.filter((item) => item.taskId.toLowerCase() === id).length === 1 &&
        resolveTaskRowAllowedVerbs(task, view.locale, view.disclosure)
          .some((allowed) => allowed.toLowerCase() === verb);
    };
    return this.submit({
      key: "task:" + id, verb, label: task.title, phase: "submitting",
      action: revision !== undefined && valid() ? {
        action: `${verb}-operation`, targetIdHex: id,
        expectedRevision: revision, scope: "task",
        reason: `Requested ${verb} from workstation task pane`,
      } : undefined,
    }, valid);
  }

  public async application(target: ApplicationMutationTarget, verb: AppVerb): Promise<void> {
    const epoch = this.epoch;
    if (!this.live(epoch)) return;
    const model = this.shell.launcherModel;
    const entry = model.getApplication(target.applicationIdHex, target.installationIdHex);
    const packageId = entry?.packageIdHex?.toLowerCase();
    const revision = target.expectedGenerationOrRevision;
    const valid = () => {
      if (!entry || !model.hasMutationBinding(entry) || entry.packageIdHex.toLowerCase() !== packageId ||
          entry.installationGeneration !== revision ||
          model.getApplication(target.applicationIdHex, target.installationIdHex) !== entry) return false;
      const view = this.shell.getSnapshot();
      const verbs = computeLauncherAppVerbs(entry);
      if (verb === "uninstall-application" &&
          !computeLauncherAppVerbs(withTaskActivity(entry, view.tasks, true)).canUninstall) return false;
      return verb === "disable-application" ? verbs.canDisable : verbs.canUninstall;
    };
    this.shell.setLauncherOpen(false);
    const row: Notice = {
      key: "application:" + packageId, verb, label: entry?.displayName ?? "", phase: "submitting",
      // Lifecycle mutations take a package ID. Launch keeps its distinct application / installation pair.
      action: packageId && revision !== undefined && valid() ? {
        action: verb, targetIdHex: packageId, scope: "application", expectedRevision: revision,
        reason: verb === "disable-application" ? "Disabled from workstation launcher" : "Uninstalled from workstation launcher",
      } : undefined,
    };
    const existing = this.rows.get(row.key);
    if (!this.live(epoch) || (existing && unresolved(existing))) return;
    if (!entry || !row.action || verb !== "uninstall-application") return this.submit(row, valid);
    // Local confirmation only. The host still owns authorization and revision checks.
    const en = this.shell.getSnapshot().locale === "en-US";
    const installed = entry.installedAtLabel
      ? (en ? ", installed " : "，安装于 ") + entry.installedAtLabel : "";
    this.confirmationId = crypto.randomUUID();
    this.shell.openZ4Modal({
      promptId: this.confirmationId,
      title: en ? "Uninstall application?" : "确认卸载应用？",
      summary: en ? `Remove ${row.label} (installation generation ${revision}${installed}) from this device.`
        : `将从此设备卸载「${row.label}」（安装代次 ${revision}${installed}）。`,
      confirmLabel: en ? "Uninstall" : "卸载",
      onCancel: () => { this.confirmationId = undefined; },
      onConfirm: () => {
        this.confirmationId = undefined;
        if (this.live(epoch)) void this.submit(row, valid, entry);
      },
    });
  }

  private async submit(row: Notice, valid: () => boolean, removal?: InstalledApplicationEntry): Promise<void> {
    const epoch = this.epoch;
    const existing = this.rows.get(row.key);
    if (!this.live(epoch) || (existing && unresolved(existing))) return;
    this.rows.set(row.key, row);
    if (!row.action) {
      row.phase = "unavailable";
      this.render();
      return;
    }
    this.render();
    let owned = await this.verified(epoch);
    if (removal && owned && this.live(epoch) && valid()) {
      owned = await this.verifyRemoval(removal).catch(() => false) && await this.verified(epoch);
    }
    if (epoch !== this.epoch) return;
    if (!owned || !this.live(epoch) || !valid()) {
      row.phase = "unavailable";
      this.render();
      return;
    }
    const ledger = this.shell.commandReconciler;
    const pending = ledger.dispatch({ action: row.action, targetKey: row.key });
    row.id = ledger.getBlockingUnknownCommandId(row.key) ?? undefined;
    const result = await pending.catch(() => null);
    if (epoch !== this.epoch) return;
    if (!result) {
      row.phase = row.id ? "unknown" : "unavailable";
      this.render();
      return;
    }
    row.id = result.controlCommandIdHex;
    const current = await this.verified(epoch);
    if (epoch !== this.epoch) return;
    if (!current) ledger.markUnknownNeedsReconcile(row.id, row.key, undefined, row.action);
    row.phase = !current || result.state === "UNKNOWN_NEEDS_RECONCILE"
      ? "unknown" : result.ok ? "completed" : "rejected";
    this.render();
    if (row.phase !== "unknown") this.refresh();
  }

  private async query(row: Notice): Promise<void> {
    const epoch = this.epoch;
    if (!this.live(epoch) || !row.id || row.phase !== "unknown" || this.rows.get(row.key) !== row) return;
    row.phase = "checking";
    this.render();
    const status = await this.shell.commandReconciler.reconcile(row.id);
    if (epoch !== this.epoch) return;
    row.phase = status.resolution === "SUCCEEDED" ? "completed" : status.resolution === "REJECTED" ? "rejected" : "unknown";
    this.render();
    if (row.phase !== "unknown") this.refresh();
  }

  public render(): void {
    if (!this.context || !this.rows.size) {
      this.shell.setCommandFeedback(null);
      return;
    }
    const words = copy[this.shell.getSnapshot().locale];
    const panel = this.doc.createElement("section");
    panel.className = "nlos-surface-elevated";
    panel.setAttribute("aria-live", "polite");
    panel.setAttribute("data-command-results", "");
    panel.style.cssText = "position:absolute;right:12px;bottom:12px;max-width:calc(100% - 24px);max-height:40%;overflow:auto";
    for (const row of this.rows.values()) {
      const item = this.doc.createElement("div");
      item.setAttribute("data-command-state", row.phase);
      item.style.cssText = "display:flex;align-items:center;flex-wrap:wrap;gap:8px;padding:8px 12px";
      const text = this.doc.createElement("span");
      text.textContent = [row.label, words[row.verb], words[row.phase]].filter(Boolean).join(" · ");
      item.appendChild(text);
      if (row.phase === "unknown" || !unresolved(row)) {
        const button = this.doc.createElement("button");
        button.type = "button";
        button.className = "nlos-btn";
        button.textContent = row.phase === "unknown" ? words.query : words.close;
        button.addEventListener("click", () => {
          if (this.rows.get(row.key) !== row) return;
          if (row.phase === "unknown") void this.query(row);
          else if (!unresolved(row)) { this.rows.delete(row.key); this.render(); }
        });
        item.appendChild(button);
      }
      panel.appendChild(item);
    }
    this.shell.setCommandFeedback(panel);
  }
}
