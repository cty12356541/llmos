// Only the worker's document-v1 payload crosses the bridge in snake_case.
export interface Identity {
  publisherKey: string;
  packageSha256: string;
  executableSha256: string;
  applicationId: string;
  installationId: string;
  generation: number;
  principal: string;
  manifestDigest?: string;
}
export interface Access { identity: Identity; authorized: boolean; remainingMs: number; session?: string }
export interface Challenge {
  challenge: string;
  identity: Identity;
  seal: string;
  armMs: number;
  ttlMs: number;
  durationMs: number;
}
export const statuses = { ok: "正常", issue: "异常", pending: "待复核" };
export type Status = keyof typeof statuses;
export interface Photo { id: string; revision: number; sha256: string; png_base64: string }
export interface Inspection { route: string; checkpoint: string; status: Status; note: string; photo?: Photo }
export interface Report { version: 1; report_id: string; revision: number; records: Inspection[] }
export interface Snapshot { report: Report; report_sha256: string }
export interface Receipt {
  commandId: string;
  reportId: string;
  revision: number;
  sha256: string;
  artifactRevision: number;
  receiptId: string;
  identity: Identity;
  execution: { pid: number; verb: string; inputSha256: string; outputSha256: string; executedAtMs: number };
}
export interface Opened { document: Snapshot; receipt: Receipt; history?: Receipt[]; historyIncomplete?: boolean }
export interface Summary {
  reportId: string;
  revision: number;
  sha256: string;
  updatedAtMs: number;
  recordCount: number;
  issueCount: number;
}
interface Version { reportId: string; expectedRevision: number; expectedSha256: string }
type Patch = Omit<Inspection, "photo"> & Omit<Version, "reportId">;
interface Command { commandId: string; reportId: string }
export type Draft = Command & { state: "conflict" | "unknown"; edit?: Patch; canRecover?: boolean; candidate?: Snapshot };
export type Write = Draft | (Command & Opened & { state: "committed" });
export interface Library { reports: Summary[]; drafts: Draft[]; nextCursor?: string; unreadable?: number }
export type Edit = { op: "edit" } & Command & Patch;
export type Create = { op: "create"; commandId: string; reportJson: string };
export type Match = Omit<Inspection, "photo"> & { photo_id: string | null };

interface Calls {
  status: [unknown, Access];
  prepare: [unknown, Challenge];
  decide: [{ challenge: string; allow: boolean; source: "pointer" | "keyboard" | "automation" }, Access];
  revoke: [unknown, { authorized: false }];
  showExport: [unknown, unknown];
  list: [{ after?: string }, Library];
  open: [{ reportId: string }, Opened];
  create: [Create, Write];
  edit: [Edit, Write];
  query: [{ commandId: string }, Write];
  search: [Version & { query: string }, { matches: Match[] }];
  export: [Version & { format: "html" | "json" }, { fileName: string }];
  dismiss: [{ commandId: string }, { dismissed: true }];
  digestPng: [{ pngBase64: string }, { sha256: string }];
}
export type Request = { [K in keyof Calls]: { op: K } & Calls[K][0] }[keyof Calls];
export type Response<R extends Request> = Calls[R["op"]][1];
export type Send = <R extends Request>(request: R) => Promise<Response<R>>;

// A page scans both report heads and command records. It can contain no
// visible reports and still have a continuation. Never infer EOF from count.
export function appendPage(previous: Library, page: Library): Library {
  if (page.nextCursor && (!/^[0-9a-f]{32}$/.test(page.nextCursor) ||
    (previous.nextCursor && page.nextCursor <= previous.nextCursor))) throw "storage";
  const reports = new Map(previous.reports.map(item => [item.reportId, item]));
  const drafts = new Map(previous.drafts.map(item => [item.commandId, item]));
  for (const item of page.reports) reports.set(item.reportId, item);
  for (const draft of page.drafts) drafts.set(draft.commandId, draft);
  return {
    reports: [...reports.values()].sort((a, b) => b.updatedAtMs - a.updatedAtMs),
    drafts: [...drafts.values()],
    unreadable: (previous.unreadable ?? 0) + (page.unreadable ?? 0),
    nextCursor: page.nextCursor,
  };
}

export const makeId = () => Array.from(crypto.getRandomValues(new Uint8Array(16)),
  b => b.toString(16).padStart(2, "0")).join("");

export function version(doc: Snapshot): Version {
  return { reportId: doc.report.report_id, expectedRevision: doc.report.revision, expectedSha256: doc.report_sha256 };
}

export function editRequest(doc: Snapshot, item: Inspection, status: Status, note: string): Edit {
  return { op: "edit", commandId: makeId(), ...version(doc),
    route: item.route, checkpoint: item.checkpoint, status, note };
}

export function isIme(event: Pick<KeyboardEvent, "keyCode" | "isComposing">): boolean {
  return event.isComposing || event.keyCode === 229;
}

const bytes = (text: string) => new TextEncoder().encode(text).length;
export const validText = (text: string, limit: number) => text.length > 0 && text.trim() === text &&
  !/[\u0000-\u001f\u007f-\u009f\u2028-\u202e\u2066-\u2069]/u.test(text) && bytes(text) <= limit;

// Early guidance only. The host and the installed application validate again.
export function checkReport(report: Report): string | undefined {
  if (!/^[A-Za-z0-9_-]{1,64}$/.test(report.report_id)) return "编号限 1 至 64 个英文字母、数字、减号或下划线。";
  if (!report.records.length || report.records.length > 256) return "一份报告需有 1 至 256 条记录。";
  const sites = new Set<string>();
  const photos = new Set<string>();
  for (const [index, row] of report.records.entries()) {
    const which = "第 " + (index + 1) + " 条记录";
    if (!validText(row.route, 128) || !validText(row.checkpoint, 128)) {
      return which + "的线路和点位都要填写，各限 128 字节，约 42 个汉字。";
    }
    if (!validText(row.note, 1024)) return which + "的备注需为单行，限 1,024 字节，约 341 个汉字。";
    const key = row.route + "\n" + row.checkpoint;
    if (sites.has(key)) return which + "的线路和点位与前面重复，请调整。";
    sites.add(key);
    if (row.photo) {
      if (photos.has(row.photo.id)) return "附件编号重复，请重新选择照片。";
      photos.add(row.photo.id);
    }
  }
  if (photos.size < 1 || photos.size > 8) return "请为整份报告添加 1 至 8 张照片，每条记录最多一张。";
  if (bytes(JSON.stringify(report)) > 1_048_576 - 8192 - 128) {
    return "报告太大。请减少照片，或将部分记录另存为一份报告。";
  }
}

export const errors: Record<string, string> = {
  unauthorized: "还未授权。请重新核对权限。",
  expired: "授权已到期。如刚才正在保存，请重新授权后核对报告。",
  denied: "已拒绝访问，报告库仍锁定。",
  not_ready: "请先点一下巡检窗口，稍候再试。",
  stale: "报告已有新版本。请重新打开，再核对内容。",
  not_found: "未找到对应记录，请刷新报告库。",
  invalid_input: "内容不符合巡检格式，请核对编号、照片和记录。",
  conflict: "已有同编号报告或更新的版本，原报告未被覆盖。",
  id_reused: "保存编号重复，请先查询原操作的结果。",
  storage: "无法核验本机报告库。请保留原目录，检查磁盘空间、访问权限和备份。",
  unavailable: "无法使用本机巡检程序，请检查安装包是否完整。",
  export_failed: "导出失败。请检查“下载”文件夹的权限和可用空间。",
  invalid_photo: "照片无法读取。请选用不超过 20 MB、2,400 万像素的静态 JPEG 或 PNG。",
  invalid_backup: "请选用本应用导出且不超过 1 MiB 的 JSON 备份。",
};
export function message(error: unknown): string {
  return typeof error === "string" && Object.prototype.hasOwnProperty.call(errors, error)
    ? errors[error] : "未能确认操作结果，请先核对记录。";
}
