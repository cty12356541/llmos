// CHROME=/absolute/path/to/chrome-headless-shell node desktop/scripts/verify-workstation-commands.mjs
// A local, disposable WebView with simulated Tauri IPC. No daemon or live profile.
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { buildSync } from "esbuild";

function mockHost(mode) {
  const principal = "ac".repeat(16);
  const user = { principalIdHex: principal, dataContainerScopeIdHex: "ed".repeat(16), displayName: "A",
    theme: "graphite-workstation", locale: mode === "english" ? "en-US" : "zh-CN" };
  const ws = { workspaceIdHex: "cc".repeat(16), ownerPrincipalIdHex: principal, name: "Home",
    state: "ACTIVE", revision: 1, layoutMode: "three-pane-workstation" };
  const other = { ...ws, name: "Other", workspaceIdHex: "aa".repeat(16) };
  const host = { activeUser: user, workspaces: [other, ws], activeWorkspace: ws, layoutMode: ws.layoutMode,
    sessionGeneration: 1, sessionState: "ACTIVE" };
  const config = { socketPath: "/a", principalHex: principal, keyFile: "/ka", source: "session", platformSupported: true };
  const app = { applicationIdHex: "a1".repeat(16), installationIdHex: "9c".repeat(16), packageIdHex: "ae".repeat(16),
    status: 1, currentInstallationGeneration: mode === "invalid" ? undefined : 5, createdAtMs: 1797393600000,
    packageManifestDigestHex: "cd".repeat(32) };
  const task = { taskIdHex: "41".repeat(16), planIdHex: "dd".repeat(16), taskState: "TASK_LIFECYCLE_STATE_RUNNING",
    expectedGenerationOrRevision: mode === "invalid" ? 0 : 7, applicationIdHex: null, installationGeneration: 0 };
  if (mode === "active") Object.assign(task, { applicationIdHex: app.applicationIdHex, installationGeneration: 5 });
  if (mode === "terminal") task.taskState = "TASK_LIFECYCLE_STATE_COMPLETED";
  const mock = { host, ws, user, config, app, task, writes: [], reads: [], next: "success", status: "missing",
    truncated: mode === "partial", failTasks: mode === "offline", cursor: mode === "cursor" ? "01" : null };
  const fail = () => { throw Error("Simulated disconnect"); };
  window.__TAURI_INTERNALS__ = { invoke: async (name, args) => {
    switch (name) {
      case "get_config": return structuredClone(config);
      case "set_config":
        if (mock.holdSave) await new Promise((resolve) => { mock.finishSave = resolve; });
        if (mock.failSave) fail();
        return structuredClone(Object.assign(config, args.input));
      case "compositor_get_snapshot": return structuredClone(host);
      case "compositor_set_layout": {
        const mode = args.layoutMode;
        if (mode !== ws.layoutMode) ws.revision++;
        ws.layoutMode = mode;
        host.layoutMode = mode;
        const reply = structuredClone(host);
        if (mock.holdLayout) await new Promise((resolve) => { mock.finishLayout = resolve; });
        if (mock.wrongLayout) reply.layoutMode = "three-pane-workstation";
        return reply;
      }
      case "compositor_session_transition":
        if (args.transition === "lock") { host.sessionState = "LOCKED"; host.sessionGeneration++; }
        if (args.transition === "unlock" && mode !== "reject-unlock") host.sessionState = "ACTIVE";
        return structuredClone(host);
      case "list_installed_applications":
        return { outcome: { kind: "installed_applications_listed", applications: [structuredClone(app)],
          nextCursorHex: null, truncated: mode === "partial-apps" } };
      case "list_tasks":
        if (mock.failTasks) fail();
        return { outcome: { kind: "tasks_listed", tasks: [structuredClone(task)],
          nextCursorHex: mock.cursor, truncated: mock.truncated } };
      case "submit_control": {
        mock.writes.push(structuredClone(args));
        const { action, controlCommandIdHex } = args;
        const kind = action.action === "disable-application" ? "application_disabled"
          : action.action === "uninstall-application" ? "application_uninstalled"
          : mock.next === "wrong-kind" ? "operation_resumed" : "operation_paused";
        if (mock.next === "drop") fail();
        if (mock.next === "hold") await new Promise((resolve) => { mock.finish = resolve; });
        const outcome = mock.next === "denied" ? { kind: "failure", code: "SABI_ERROR_CODE_CONFLICT",
          retry: "RETRY_DIRECTIVE_DO_NOT_RETRY", safe_message: "private " + principal }
          : { kind, receipt_id_hex: "ef".repeat(16) };
        return { controlCommandIdHex, outcome };
      }
      case "query_control_command_status": {
        mock.reads.push(args.targetCommandIdHex);
        const action = mock.writes.at(-1).action;
        if (mock.status === "hold") await new Promise((resolve) => { mock.finish = resolve; });
        const outcome = mock.status === "missing"
          ? { kind: "failure", code: "SABI_ERROR_CODE_NOT_FOUND", retry: "RETRY_DIRECTIVE_DO_NOT_RETRY", safe_message: "missing" }
          : { kind: "command_status_queried", state: "CONTROL_COMMAND_LIFECYCLE_STATE_COMPLETED",
            controlCommandIdHex: args.targetCommandIdHex, scope: "CONTROL_SCOPE_" + action.scope.toUpperCase(),
            targetIdHex: action.targetIdHex, receiptIdHex: "ef".repeat(16) };
        return { controlCommandIdHex: "ce".repeat(16), outcome };
      }
      default: return fail();
    }
  } };
  return mock;
}

async function verify(mode, m) {
  const wait = (ms = 35) => new Promise((resolve) => setTimeout(resolve, ms));
  const check = (ok, label) => { if (!ok) throw Error(label); };
  const el = (selector) => document.querySelector(selector);
  const pause = () => el("[data-task-verb=pause]");
  const button = () => el("[data-command-results] button");
  const state = () => el("[data-command-state]")?.dataset.commandState;
  const { writes, reads, host, task, app, ws } = m;
  await wait();
  const c = window.workstation;
  const open = (verb) => { c.setLauncherOpen(true); return el('[data-launcher-action="' + verb + '-application"]'); };
  function save(socket, key) {
    c.toggleDeepDiagnostics();
    el("[data-view-id=config]").click();
    const panel = el(".layout .view.active");
    const inputs = panel.querySelectorAll("input");
    inputs[0].value = socket;
    inputs[2].value = key;
    panel.querySelector("button").click();
    c.toggleDeepDiagnostics();
  }
  if (mode.startsWith("overlap-")) {
    m.next = "drop";
    pause().click(); await wait();
    const id = writes[0].controlCommandIdHex;
    check(state() === "unknown" && reads.length === 1 && reads[0] === id, "initial lost ACK");
    m.holdLayout = true;
    c.setLayoutMode("quadrants"); await wait();
    check(ws.revision === 2 && !!m.finishLayout, "layout accepted, reply delayed");
    const revision = () => c.getSnapshot().workspaces.find((item) => item.workspaceIdHex === ws.workspaceIdHex)?.revision;
    if (mode === "overlap-user") c.switchUser({ ...m.user, principalIdHex: "ee".repeat(16), displayName: "B" });
    else if (mode === "overlap-workspace") c.switchWorkspace("aa".repeat(16));
    else if (mode === "overlap-save") save("/b", "/ka");
    else c.lockSession();
    await wait();
    check(!state() && !c.commandReconciler.listEntries().length, "no cross-context feedback");
    if (mode === "overlap-save") check(revision() === 1 && !pause(), "another socket cannot adopt the layout");
    if (mode === "overlap-revision") ws.revision++;
    if (mode === "overlap-mode") host.layoutMode = ws.layoutMode = "workspace-maximize";
    if (mode === "overlap-user") c.switchUser(m.user);
    else if (mode === "overlap-workspace") c.switchWorkspace(ws.workspaceIdHex);
    else if (mode === "overlap-save") save("/a", "/ka");
    else c.unlockSession();
    await wait();
    const invalid = mode === "overlap-revision" || mode === "overlap-mode";
    const valid = () => invalid ? revision() === 1 && !pause() && !state()
      : revision() === 2 && !!pause() && state() === "unknown";
    check(valid(), "recover only the matching fresh snapshot, before the old reply");
    m.finishLayout(); await wait();
    check(valid() && writes.length === 1 && reads.length === 1, "ignore stale layout replies");
    if (!invalid) {
      pause().click();
      m.status = "completed";
      button().click(); await wait();
      check(state() === "completed" && writes.length === 1 && reads.length === 2 && reads[1] === id,
        "the original read-only lookup survives an interrupted layout change");
    }
    return;
  }
  if (mode === "normal") {
    pause().click(); await wait();
    check(writes.length === 1 && writes[0].action.expectedRevision === 7 && state() === "completed", "pause");
    button().click(); m.next = "denied"; pause().click(); await wait();
    check(state() === "rejected" && !el("[data-command-results]").innerText.includes("private"), "rejection");
    button().click(); m.next = "success"; open("disable").click(); await wait();
    const action = writes.at(-1).action;
    check(writes.length === 3 && state() === "completed" && action.action === "disable-application" &&
      action.expectedRevision === 5 && action.targetIdHex === app.packageIdHex, "disable package");
    return;
  }
  if (mode === "terminal" || mode === "invalid") {
    check(!pause() && !el("[data-task-verb=cancel]"), "read only");
    if (mode === "invalid") check(open("disable").disabled && !writes.length, "no revision");
    return;
  }
  if (["active", "partial", "offline", "cursor", "partial-apps"].includes(mode)) {
    const remove = open("uninstall");
    remove.click(); await wait();
    check(remove.disabled && !c.getSnapshot().z4Active && !writes.length, "unverified or active tasks");
    return;
  }
  if (mode.startsWith("remove")) {
    open("uninstall").click(); await wait();
    const confirm = el("[data-z4-action=confirm]");
    const details = c.getSnapshot().activeZ4Modal?.summary;
    check(confirm && !writes.length && details.includes("安装代次 5") && details.includes("安装于") &&
      !details.includes(app.installationIdHex), "local confirmation");
    if (mode === "remove-cancel") el("[data-z4-action=cancel]").click();
    if (mode === "remove-lock") c.lockSession();
    if (mode === "remove-drift") host.sessionGeneration++;
    if (mode === "remove-version") app.currentInstallationGeneration++;
    if (mode === "remove-replaced") app.installationIdHex = "db".repeat(16);
    if (mode === "remove-active") Object.assign(task, { applicationIdHex: app.applicationIdHex, installationGeneration: 5 });
    if (mode === "remove-partial") m.truncated = true;
    if (mode === "remove-offline") m.failTasks = true;
    await wait(400); confirm.click(); await wait();
    check(!el("[data-z4-action=confirm]"), "confirmation closed");
    check(mode === "remove" ? writes.length === 1 && writes[0].action.action === "uninstall-application" &&
      writes[0].action.targetIdHex === app.packageIdHex && state() === "completed" : !writes.length, "uninstall fence");
    return;
  }
  if (mode.startsWith("layout")) {
    m.holdLayout = mode === "layout-late";
    m.wrongLayout = mode === "layout-wrong";
    const revision = () => c.getSnapshot().workspaces.find((item) => item.workspaceIdHex === ws.workspaceIdHex).revision;
    c.setLayoutMode("quadrants"); await wait();
    if (mode === "layout-wrong") {
      pause().click(); await wait();
      check(revision() === 1 && !writes.length, "mismatched layout response"); return;
    }
    if (m.holdLayout) {
      c.setLayoutMode("workspace-maximize");
      m.holdLayout = false; m.finishLayout(); await wait();
    } else {
      check(revision() === 2, "first host layout revision");
      c.setLayoutMode("workspace-maximize"); await wait();
    }
    check(revision() === 3 && ws.revision === 3, "serialized revisions");
    pause().click(); await wait();
    check(writes.length === 1 && state() === "completed", "controls after layout"); return;
  }
  if (["owner", "workspace", "generation"].includes(mode)) {
    if (mode === "owner") m.config.principalHex = "ee".repeat(16);
    if (mode === "workspace") ws.revision++;
    if (mode === "generation") host.sessionGeneration++;
    pause().click(); await wait();
    check(!writes.length && state() === "unavailable", "changed owner or revision"); return;
  }
  m.next = mode.endsWith("-flight") ? "hold" : mode === "wrong-kind" ? "wrong-kind" : "drop";
  m.status = mode === "auto" || mode === "wrong-kind" ? "completed" : mode === "old-read" ? "hold" : "missing";
  const oldPause = pause();
  oldPause.click(); await wait();
  check(writes.length === 1 && (m.next === "hold" || reads[0] === writes[0].controlCommandIdHex), "one submission");
  if (mode === "auto") { check(state() === "completed" && reads.length === 1, "automatic recovery"); return; }
  const original = button(), readCount = reads.length;
  if (mode.startsWith("save")) {
    m.holdSave = true;
    m.failSave = mode === "save-rejected";
    save(mode === "save-key" ? "/a" : "/b", mode === "save-key" ? "/kb" : "/ka");
    await wait();
    check(m.finishSave && !state() && !pause(), "freeze on save start");
    m.finish?.(); original?.click(); oldPause.click(); await wait();
    check(reads.length === readCount && writes.length === 1, "late events while saving");
    m.holdSave = false; m.finishSave(); await wait();
    if (!m.failSave) {
      check(!state() && !c.commandReconciler.listEntries().length && pause(), "isolated new connection");
      original?.click(); oldPause.click(); await wait();
      check(writes.length === 1 && reads.length === readCount, "stale controls on new connection");
      save("/a", "/ka"); await wait();
    }
  } else if (["lock", "reject-unlock", "user-flight", "old-read", "old-button"].includes(mode)) {
    const lock = mode === "lock" || mode === "reject-unlock";
    if (lock) c.lockSession();
    else c.switchUser({ ...m.user, principalIdHex: "ee".repeat(16), displayName: "B" });
    m.finish?.(); original?.click(); oldPause.click(); await wait();
    check(!state() && !c.commandReconciler.listEntries().length && reads.length === readCount, "stale effects");
    if (lock) c.unlockSession(); else c.switchUser(m.user);
    await wait();
    if (mode === "reject-unlock") { check(!state() && !pause() && writes.length === 1, "still locked"); return; }
  }
  check(state() === "unknown" && button().textContent === (mode === "english" ? "Check result" : "查询结果"), "read action");
  pause().click(); el("[data-task-verb=cancel]").click(); await wait();
  check(writes.length === 1, "no repeat write");
  m.status = "completed"; button().click(); await wait();
  check(writes.length === 1 && reads.length === readCount + 1 && reads.at(-1) === writes[0].controlCommandIdHex &&
    state() === (mode === "wrong-kind" ? "unknown" : "completed"), "manual lookup of original ID");
}

const chrome = process.env.CHROME;
if (!chrome) throw Error("Set CHROME to the local Chromium or chrome-headless-shell executable");
const src = fileURLToPath(new URL("../src/", import.meta.url));
const dir = mkdtempSync(join(tmpdir(), "llmos-workstation-"));
const modes = ["normal", "invalid", "terminal", "owner", "workspace", "generation", "auto", "unknown", "english",
  "overlap-lock", "overlap-save", "overlap-user", "overlap-workspace", "overlap-revision", "overlap-mode",
  "wrong-kind", "lock", "reject-unlock", "user-flight", "old-read", "old-button",
  "save-socket", "save-key", "save-flight", "save-rejected", "layout", "layout-late", "layout-wrong",
  "active", "partial", "offline", "cursor", "partial-apps", "remove", "remove-cancel", "remove-lock",
  "remove-drift", "remove-version", "remove-replaced", "remove-active", "remove-partial", "remove-offline"];
try {
  const source = readFileSync(join(src, "main.ts"), "utf8")
    .replace("compositor.mount(app);", "compositor.mount(app); window.workstation = compositor;");
  buildSync({ stdin: { contents: source, resolveDir: src, loader: "ts" },
    bundle: true, platform: "browser", outfile: join(dir, "app.js") });
  const file = join(dir, "test.html");
  writeFileSync(file, `<!doctype html><meta charset="utf-8"><link rel="stylesheet" href="app.css">
    <main id="app"></main><pre id="result"></pre>
    <script>const mode = location.hash.slice(1), host = (${mockHost})(mode);</script>
    <script src="app.js"></script><script>
    (${verify})(mode, host).then(() => "pass", e => String(e)).then(text => document.getElementById("result").textContent = text);
    </script>`);
  for (const mode of modes) {
    const dom = execFileSync(chrome, ["--headless", "--no-first-run", "--disable-sync", "--disable-component-update",
      "--disable-background-networking", "--disable-extensions", "--disable-gpu", "--host-resolver-rules=MAP * ~NOTFOUND",
      "--user-data-dir=" + join(dir, "profile"), "--window-size=900,680", "--virtual-time-budget=2400",
      "--dump-dom", pathToFileURL(file).href + "#" + mode],
    { encoding: "utf8", stdio: ["ignore", "pipe", "pipe"], timeout: 20000, maxBuffer: 4 << 20 });
    const result = dom.match(/<pre id="result">([^<]*)/u)?.[1];
    if (result !== "pass") throw Error(mode + ": " + (result || "no result"));
    console.log("PASS", mode);
  }
  console.log("Verified", modes.length, "workstation scenarios using simulated IPC");
} finally {
  rmSync(dir, { recursive: true, force: true });
}
