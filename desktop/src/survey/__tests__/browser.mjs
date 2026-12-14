// Run after vite build --mode survey. CHROME points to a headless Chromium executable.
// This is an isolated, simulated IPC client, never a connection to the installed app.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as wait } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const desktop = fileURLToPath(new URL("../../../", import.meta.url));
const dist = resolve(process.argv[2] || join(desktop, "dist-survey"));
const csp = JSON.parse(readFileSync(join(desktop, "src-tauri/tauri.survey.conf.json"))).app.security.csp;
const markup = readFileSync(join(dist, "survey.html"));
if (!process.env.CHROME) throw Error("Set CHROME to the local Chromium executable.");
const server = createServer((req, res) => {
  if (req.url === "/") {
    res.writeHead(200, { "Content-Type": "text/html", "Content-Security-Policy": csp });
    res.end(markup);
  } else if (/^\/assets\/[\w.-]+\.(js|css)$/.test(req.url) && markup.includes(req.url)) {
    res.writeHead(200, { "Content-Type": req.url.endsWith(".js") ? "text/javascript" : "text/css" });
    res.end(readFileSync(join(dist, req.url)));
  } else res.writeHead(404).end();
});

function simulate() {
  const identity = { generation: 1, publisherKey: "test", packageSha256: "test", executableSha256: "test",
    applicationId: "test", installationId: "test", principal: "test" };
  const m = window.mock = { calls: [], history: [], drafts: [], pending: {}, authorized: false, duration: 1800000 };
  const status = () => ({ identity, authorized: m.authorized,
    remainingMs: m.duration, session: m.authorized ? m.session : undefined });
  const result = () => ({ document: m.doc, receipt: m.history[0], history: m.history, historyIncomplete: m.incomplete });
  const commit = (r, report) => {
    const digest = String(report.revision).repeat(64);
    m.doc = { report, report_sha256: digest };
    m.history.unshift({ commandId: r.commandId, reportId: report.report_id, revision: report.revision,
      sha256: digest, artifactRevision: report.revision, receiptId: "test", identity,
      execution: { pid: 1, verb: r.op, inputSha256: "test", outputSha256: "test", executedAtMs: Date.now() } });
    return { state: "committed", ...m.history[0], ...result() };
  };
  window.__TAURI_INTERNALS__ = {
    invoke: async (name, { request: r }) => {
      if (name !== "survey_request") throw "wrong bridge";
      m.calls.push(r.op);
      if (r.op === "status") return status();
      if (r.op === "prepare") return { identity, challenge: "test", armMs: 350, ttlMs: 60000,
        durationMs: m.duration, seal: "本机校验" };
      if (r.op === "decide") {
        if (r.challenge !== "test" || (r.allow && !["pointer", "keyboard"].includes(r.source))) throw "denied";
        m.authorized = r.allow;
        m.session = crypto.randomUUID();
        return status();
      }
      if (r.session !== m.session || !m.authorized) throw "unauthorized";
      switch (r.op) {
        case "revoke": m.authorized = false; return { authorized: false };
        case "list":
          if (m.pages && !r.after) return { reports: [], drafts: [], unreadable: 2, nextCursor: "e".repeat(32) };
          if (m.pages && r.after !== "e".repeat(32)) throw "invalid_input";
          return { reports: m.doc ? [{ reportId: m.doc.report.report_id, revision: m.doc.report.revision,
          sha256: m.doc.report_sha256, updatedAtMs: Date.now(), recordCount: m.doc.report.records.length, issueCount: 0 }] : [],
          drafts: m.drafts };
        case "open":
          if (m.hold) await new Promise(resolve => { m.release = resolve; });
          return structuredClone(result());
        case "create": {
          const input = JSON.parse(r.reportJson);
          if (input.report && m.recovery) {
            m.recovery = false;
            m.drafts = [];
            m.history = [];
            return structuredClone(commit(r, input.report));
          }
          if (input.report) {
            const conflict = { commandId: r.commandId, reportId: input.report.report_id, state: "conflict" };
            m.drafts = [conflict];
            m.pending[r.commandId] = { ...conflict, candidate: input };
            return conflict;
          }
          return structuredClone(commit(r, input));
        }
        case "edit": {
          if (m.waitEdit) await new Promise(resolve => { m.resumeEdit = resolve; });
          if (r.expectedRevision !== m.doc.report.revision || r.expectedSha256 !== m.doc.report_sha256) throw "stale";
          const report = structuredClone(m.doc.report);
          const item = report.records.find(x => x.checkpoint === r.checkpoint && x.route === r.route);
          report.revision++;
          item.status = r.status;
          item.note = r.note;
          if (m.conflict) {
            m.conflict = false;
            item.note = "另一现场记录";
            commit({ ...r, commandId: "f".repeat(32) }, report);
            const draft = { commandId: r.commandId, reportId: r.reportId, state: "conflict", edit: {
              expectedRevision: r.expectedRevision, expectedSha256: r.expectedSha256, note: r.note, status: r.status,
              route: r.route, checkpoint: r.checkpoint } };
            m.drafts = [draft];
            return draft;
          }
          const saved = structuredClone(commit(r, report));
          if (m.drop) {
            m.pending[r.commandId] = saved;
            const reason = m.drop === true ? "lost_reply" : m.drop;
            m.drop = false;
            throw reason;
          }
          return saved;
        }
        case "dismiss": m.drafts = []; return { dismissed: true };
        case "query": {
          if (m.missing) throw "not_found";
          return m.pending[r.commandId] ?? Promise.reject("not_found");
        }
        case "export": return { fileName: "example." + r.format };
        case "showExport": return {};
        case "search": return { matches: m.doc.report.records.filter(x => x.note.includes(r.query)) };
        default: throw "invalid_input";
      }
    },
  };
  window.$ = selector => document.querySelector(selector);
  window.btn = label => [...document.querySelectorAll("button")].find(b => b.innerText === label && b.offsetWidth);
  window.typeText = (selector, value) => {
    const input = $(selector);
    input.value = value;
    input.dispatchEvent(new Event("input", { bubbles: true }));
  };
  window.pickDocument = (selector, name, content, type) => {
    const picker = $(selector);
    const tx = new DataTransfer();
    const file = new File([typeof content === "number" ? new Uint8Array(content) : content], name, { type });
    m.read = false;
    file.arrayBuffer = () => {
      m.read = true;
      return File.prototype.arrayBuffer.call(file);
    };
    tx.items.add(file);
    picker.files = tx.files;
    picker.dispatchEvent(new Event("change"));
  };
  window.attach = async (selector, mime) => {
    const transfer = new DataTransfer();
    const canvas = document.createElement("canvas");
    canvas.width = 120; canvas.height = 50;
    const blob = await new Promise(done => canvas.toBlob(done, mime));
    const file = new File([blob], "test", { type: mime });
    transfer.items.add(file);
    const picker = $(selector);
    picker.files = transfer.files;
    picker.dispatchEvent(new Event("change"));
    return btoa(String.fromCharCode(...new Uint8Array(await blob.arrayBuffer())));
  };
}

const profile = mkdtempSync(join(tmpdir(), "survey-browser-"));
const child = spawn(process.env.CHROME, ["--headless", "--no-first-run", "--disable-sync", "--disable-gpu",
  "--disable-background-networking", "--disable-component-update", "--disable-extensions", "--remote-debugging-pipe",
  "--host-resolver-rules=MAP * ~NOTFOUND,EXCLUDE 127.0.0.1", "--user-data-dir=" + profile],
{ stdio: ["ignore", "ignore", "inherit", "pipe", "pipe"] });
const pending = new Map(), errors = [];
const closed = new Promise(resolve => child.once("close", resolve));
let stopped;
function stop(error) {
  stopped = error;
  for (const { reject } of pending.values()) reject(error);
  pending.clear();
}
child.on("error", stop);
child.once("exit", (code, signal) => stop(Error("Chromium exited: " + (signal || code))));
child.stdio[3].on("error", stop);
let seq = 0, sessionId, buffer = "";
child.stdio[4].setEncoding("utf8").on("data", chunk => {
  const parts = (buffer + chunk).split("\0");
  buffer = parts.pop();
  for (const part of parts) {
    const item = JSON.parse(part);
    if (item.method === "Runtime.exceptionThrown" ||
      (item.method === "Log.entryAdded" && item.params.entry.source === "security")) errors.push(item.params);
    if (pending.has(item.id)) {
      const { resolve, reject } = pending.get(item.id);
      pending.delete(item.id);
      if (item.error) reject(Error(item.error.message)); else resolve(item.result);
    }
  }
});
function call(method, params = {}) {
  if (stopped) return Promise.reject(stopped);
  const id = ++seq;
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      pending.delete(id);
      reject(Error("Timed out " + method));
    }, 15000);
    pending.set(id, { resolve: result => { clearTimeout(timer); resolve(result); },
      reject: error => { clearTimeout(timer); reject(error); } });
    child.stdio[3].write(JSON.stringify({ id, method, params, sessionId }) + "\0");
  });
}
const evaluate = async expression => {
  const r = await call("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
  if (r.exceptionDetails) throw Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
  return r.result.value;
};
async function until(expression) {
  for (let i = 0; i < 80; i++) {
    if (await evaluate(expression)) return;
    await wait(40);
  }
  throw Error("Not reached: " + expression + "\n" + await evaluate("document.body.innerText"));
}
async function click(label) {
  const button = "btn(" + JSON.stringify(label) + ")";
  await until(button + " && !" + button + ".disabled");
  await evaluate(button + ".click()");
  await until("!$('.workspace[aria-busy]')");
}
async function chooseDocument(selector, name, content, type = "") {
  await evaluate("pickDocument(..." + JSON.stringify([selector, name, content, type]) + ")");
  await until("!$('.workspace[aria-busy]')");
  return evaluate("mock.read");
}
const size = (width, height) => call("Emulation.setDeviceMetricsOverride", { width, height, mobile: false, deviceScaleFactor: 1 });
async function shot(name) {
  await wait(70);
  assert(await evaluate("document.body.scrollWidth <= innerWidth && !['nav','.sheet','main'].some(s=>$(s) && $(s).scrollWidth>$(s).clientWidth+1)"), name + " overflowed");
  if (process.env.SURVEY_SHOTS) {
    const { data } = await call("Page.captureScreenshot", { format: "png" });
    writeFileSync(join(process.env.SURVEY_SHOTS, name + ".png"), Buffer.from(data, "base64"));
  }
}
async function grant() {
  await click("查看并授权");
  await until("!!$('dialog')");
  assert(await evaluate("$('dialog .primary').disabled && document.activeElement === btn('拒绝')"));
  await until("!$('dialog .primary').disabled");
  await evaluate("window.dispatchEvent(new Event('blur')); window.dispatchEvent(new Event('focus'))");
  assert(await evaluate("$('dialog .primary').disabled"));
  await until("!$('dialog .primary').disabled");
  await evaluate("$('dialog .primary').click()");
  assert(await evaluate("!mock.authorized"));
  const { x, y } = await evaluate("(() => {const r=$('dialog .primary').getBoundingClientRect(); return {x:r.x+8,y:r.y+8}})()");
  for (const composing of [true, false]) {
    await evaluate("document.dispatchEvent(new CompositionEvent('" + (composing ? "compositionstart" : "compositionend") + "'))");
    for (const type of ["mousePressed", "mouseReleased"])
      await call("Input.dispatchMouseEvent", { x, y, type, button: "left", clickCount: 1 });
    if (composing) assert(await evaluate("!mock.authorized"));
  }
  await until("!!$('.editor') && !$('.workspace[aria-busy]')");
}

try {
  await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
  const { targetId } = await call("Target.createTarget", { url: "about:blank" });
  sessionId = (await call("Target.attachToTarget", { targetId, flatten: true })).sessionId;
  await call("Page.enable"); await call("Runtime.enable"); await call("Log.enable");
  await size(1180, 800);
  await call("Page.addScriptToEvaluateOnNewDocument", { source: "(" + simulate + ")()" });
  await call("Page.navigate", { url: "http://127.0.0.1:" + server.address().port + "/" });
  await until("window.btn && !!btn('查看并授权')");
  await shot("welcome");
  await click("查看并授权"); await shot("consent"); await click("拒绝");
  assert.deepEqual(await evaluate("mock.calls"), ["status", "prepare", "decide"]);
  await grant();
  await shot("empty");
  await click("填入可编辑示例"); await shot("sample");
  await size(660, 520); await shot("compact");
  await evaluate("$('.compact-toggle').click()");
  assert(await evaluate("$('nav').hasAttribute('data-expanded')"));
  await evaluate("$('.compact-toggle').click()");
  await size(360, 640); await shot("zoom"); await size(1180, 800);
  await evaluate("$('.thumbnail').click()"); await shot("photo"); await click("关闭大图");
  await click("保存报告"); await shot("saved");
  if (process.env.SURVEY_SHOTS) {
    writeFileSync(join(process.env.SURVEY_SHOTS, "sample-input.json"), await evaluate("JSON.stringify(mock.doc.report)"));
  }
  await evaluate("typeText('input[type=search]', '读数')");
  await click("搜索"); assert(await evaluate("!btn('修改记录') && !!btn('打开原报告')"));
  await click("查看全部"); await click("导出网页"); await click("打开下载文件夹"); await click("备份 JSON");
  await evaluate("mock.conflict=true"); await click("修改记录");
  await evaluate("typeText('.edit-fields input','来不及保存的修改')"); await click("保存修订");
  await shot("conflict");
  await click("撤销授权"); await grant();
  await evaluate("$('.entry').click()"); await until("!!$('.compare h2')");
  await click("取回草稿并核对");
  assert.equal(await evaluate("$('.edit-fields input').value"), "来不及保存的修改");
  await click("保存修订"); await click("重新打开");
  assert.equal(await evaluate("$('.read-text p').textContent"), "来不及保存的修改");
  await evaluate("$('.entry').click()"); await until("!!$('.compare h2')"); await click("移出待核对");
  await evaluate("mock.drop=true"); await click("修改记录"); await evaluate("typeText('.edit-fields input','<img src=x>需复核')");
  await click("保存修订"); await click("保存修订");
  assert.equal(await evaluate("mock.calls.filter(x=>x==='edit').length"), 3);
  await click("查询本次保存");
  await until("!!btn('打开最新版本')"); await click("打开最新版本");
  assert(await evaluate("$('.read-text p').textContent === '<img src=x>需复核' && !$('.read-text img')"));
  assert.equal(await evaluate("document.querySelectorAll('.viewer details details').length"), 4);
  await evaluate("mock.pages=true;mock.incomplete=true"); await click("刷新");
  assert(await evaluate("!!btn('加载更多') && !$('nav .entry') && $('nav').innerText.includes('2 条存储记录')"));
  await click("加载更多"); await click("重新打开");
  assert(await evaluate("!btn('加载更多') && !!$('nav .entry') && $('article').innerText.includes('部分历史回执')"));
  await evaluate(`(()=>{
    mock.pages=false;
    mock.incomplete=false;
    const r=mock.doc.report, item=r.records[0];
    const d={state:"unknown",commandId:"8".repeat(32),reportId:r.report_id,canRecover:true,edit:{
      expectedRevision:r.revision,expectedSha256:mock.doc.report_sha256,route:item.route,
      checkpoint:item.checkpoint,status:"issue",note:"取回中断的备注"}};
    mock.pending[d.commandId]=d;mock.drafts=[d];
  })()`);
  await click("刷新"); await evaluate("$('.entry').click()"); await until("!!btn('取回草稿并核对')");
  assert(await evaluate("!btn('移出待核对') && mock.calls.filter(op=>op==='edit').length===3"));
  await click("取回草稿并核对");
  assert.equal(await evaluate("$('.edit-fields input').value"), "取回中断的备注");
  await click("保存修订");
  assert(await evaluate("mock.history[0].commandId!=='8'.repeat(32) && mock.doc.report.records[0].note==='取回中断的备注'"));
  await evaluate(`(()=>{
    mock.recovery=true;
    const candidate=structuredClone(mock.doc);
    candidate.report.report_id='RESUMED_01';
    const d={state:"unknown",commandId:"9".repeat(32),reportId:"RESUMED_01",canRecover:true};
    mock.pending[d.commandId]={...d,candidate};mock.drafts=[d];
  })()`);
  await click("刷新"); await evaluate("$('.entry').click()"); await until("!!btn('已核对，另行保存')");
  assert(await evaluate("mock.recovery && !!$('.restore img') && mock.calls.filter(op=>op==='create').length===1"));
  await shot("recovered");
  await size(360, 640); await shot("recovered-small"); await size(1180, 800);
  await click("已核对，另行保存");
  assert(await evaluate("mock.history[0].commandId!=='9'.repeat(32) && mock.doc.report.report_id==='RESUMED_01' && !mock.recovery"));
  // The user typed more text after the first request lost its reply.
  await evaluate("mock.drop='unavailable'"); await click("修改记录");
  await evaluate("mock.waitEdit=true; typeText('.edit-fields input','已提交的备注'); btn('保存修订').click()");
  await until("!!mock.resumeEdit && !!$('.workspace[aria-busy]')");
  await evaluate("$('.edit-fields input').focus()");
  await call("Input.imeSetComposition", { text: "待确认", selectionStart: 3, selectionEnd: 3 });
  await call("Input.insertText", { text: "待确认" });
  assert(await evaluate("$('.edit-fields input').disabled && $('.edit-fields input').value==='已提交的备注' " +
    "&& !btn('撤销授权').disabled"));
  await evaluate("mock.waitEdit=false; mock.resumeEdit()");
  await until("!$('.workspace[aria-busy]') && !$('.edit-fields input').disabled");
  const sent = await evaluate("mock.calls.filter(op=>op==='edit').length");
  assert(await evaluate("$('.feedback').innerText.includes('检查安装包') && !!btn('查询本次保存')"));
  await click("保存修订");
  await evaluate("mock.missing=true"); await click("查询本次保存");
  assert(await evaluate("$('.feedback').innerText.includes('暂未查到原编号')"));
  await click("保存修订");
  assert.equal(await evaluate("mock.calls.filter(op=>op==='edit').length"), sent);
  await evaluate("mock.missing=false");
  await evaluate("typeText('.edit-fields input','现场补写的备注')");
  await click("查询本次保存");
  assert(await evaluate("$('.edit-fields input').value==='现场补写的备注' && mock.doc.report.records[0].note==='已提交的备注'"));
  await click("查看上次结果"); await click("继续编辑");
  assert(await evaluate("$('.edit-fields input').value==='现场补写的备注'"));
  await click("取消修改"); await click("重新打开");
  // A previous command for this report is unresolved. Don't mislabel a
  // different proposal as sent, or erase it when checking the old command.
  await evaluate(`(()=>{
    const pending={...mock.pending['8'.repeat(32)],commandId:'6'.repeat(32),reportId:mock.doc.report.report_id};
    mock.pending[pending.commandId]=pending;
    mock.drafts=[{reportId:pending.reportId,commandId:pending.commandId,state:'unknown'}];
  })()`);
  const edits = await evaluate("mock.calls.filter(op=>op==='edit').length");
  await click("刷新"); await click("修改记录");
  await evaluate("typeText('.edit-fields input','还没有发出的另一笔修订')");
  await click("保存修订");
  assert(await evaluate("$('.feedback').innerText.includes('尚未提交')"));
  await click("查询上次保存");
  assert(await evaluate("$('.edit-fields input').value==='还没有发出的另一笔修订' && !!btn('查看上次结果')"));
  assert.equal(await evaluate("mock.calls.filter(op=>op==='edit').length"), edits);
  await click("取消修改");
  await evaluate(`(()=>{
    const candidate=structuredClone(mock.doc);
    candidate.report.records[0].note='未保存的新建草稿';
    const duplicate={state:'conflict',reportId:mock.doc.report.report_id,commandId:'7'.repeat(32)};
    mock.pending[duplicate.commandId]={...duplicate,candidate};mock.drafts=[duplicate];
  })()`);
  await click("刷新"); await evaluate("$('.entry').click()"); await until("!!btn('用新编号取回草稿')");
  assert(await evaluate("$('.compare').innerText.includes('未保存的新建草稿') && $('.records').innerText.includes('已提交的备注')"));
  await shot("duplicate");
  await click("用新编号取回草稿");
  assert(await evaluate("[...document.querySelectorAll('.editor input')].some(i=>i.value==='未保存的新建草稿') && " +
    "$('.identifier input').value!==mock.doc.report.report_id && mock.doc.report.records[0].note==='已提交的备注'"));
  await click("新建报告"); await click("放弃输入");
  assert.equal(await evaluate("$('.photo input[type=file]').accept"), "image/png,image/jpeg");
  const png = await evaluate("attach('.photo input[type=file]','image/png')");
  await until("!!$('.photo img') && !$('.workspace[aria-busy]')");
  assert.equal(await evaluate("$('.photo img').src.split(',')[1]"), png);
  await evaluate("attach('.photo input[type=file]','image/jpeg')");
  await until("$('.photo small').textContent.includes('已转为 PNG')");
  await click("切换明暗"); await shot("dark");
  await click("添加记录");
  assert.equal(await evaluate("document.querySelectorAll('.record').length"), 2);
  await click("新建报告"); await click("放弃输入");
  await evaluate("typeText('.identifier input', 'CSV-42')");
  const imports = await evaluate("mock.calls.filter(op=>op==='create').length");
  const csv = ".page-head input[type=file]";
  assert(await evaluate("!$('.page-head input[type=file]').hasAttribute('accept')"));
  const template = readFileSync(join(desktop, "guide/巡检记录模板.csv"), "utf8");
  assert.equal(await chooseDocument(csv, "巡检.csv.txt", template, "text/csv"), false);
  assert(await evaluate("$('.feedback').innerText.includes('.csv')"));
  assert.equal(await chooseDocument(csv, "巡检.csv", 1_048_577), false);
  assert(await evaluate("$('.feedback').innerText.includes('1 MiB')"));
  assert(await chooseDocument(csv, "巡检.csv", "线路,点位,状态,备注\n"));
  assert(await evaluate("$('.feedback').innerText.includes('至少一条')"));
  await chooseDocument(csv, "巡检.csv", "线路,点位,状态,备注\n东线,一号,正常,观察\n东线,一号,异常,同一地点");
  assert(await evaluate("$('.feedback').innerText.includes('第 3 行') && !$('.fields input').value && $('.identifier input').value==='CSV-42'"));
  assert(await chooseDocument(csv, "巡检记录模板.CSV", template));
  assert(await evaluate("document.querySelectorAll('.record').length===2 && !$('.page-head input').offsetWidth " +
    "&& $('.identifier input').value==='CSV-42' && $('.feedback').innerText.includes('尚未保存')"));
  await click("保存报告");
  assert.equal(await evaluate("mock.calls.filter(op=>op==='create').length"), imports);
  await evaluate("attach('.photo input[type=file]','image/png')");
  await until("!!$('.photo img') && !$('.workspace[aria-busy]')");
  await shot("csv-import");
  await click("保存报告");
  assert(await evaluate("mock.doc.report.report_id==='CSV-42' && mock.doc.report.records[0].photo " +
    "&& mock.doc.report.records[1].status==='pending' && mock.doc.report.records[1].checkpoint==='二号水表'"));
  await click("导入备份");
  const backup = ".restore input[type=file]";
  assert(await evaluate("!$('.restore input[type=file]').hasAttribute('accept')"));
  const snapshot = await evaluate("JSON.stringify(mock.doc)");
  assert(await chooseDocument(backup, "备份.JSON", snapshot));
  assert(await evaluate("!!btn('确认导入')"));
  assert.equal(await chooseDocument(backup, "备份.json.txt", snapshot, "application/json"), false);
  assert(await evaluate("!btn('确认导入') && $('.feedback').innerText.includes('.json')"));
  assert.equal(await chooseDocument(backup, "备份.json", 1_048_577), false);
  assert(await evaluate("!btn('确认导入') && $('.feedback').innerText.includes('1 MiB')"));
  assert(await chooseDocument(backup, "备份.json", template));
  assert(await evaluate("!btn('确认导入') && $('.feedback').innerText.includes('JSON 备份')"));
  assert(await chooseDocument(backup, "NLOS-CSV-42-v1-0123456789abcdef01234567.json", snapshot));
  assert.equal(await evaluate("mock.calls.filter(op=>op==='create').length"), imports + 1);
  await click("确认导入");
  await until("document.body.innerText.includes('未被覆盖')");
  assert(await evaluate("!!btn('确认导入')"));
  await evaluate("mock.hold=true; $('.entry').click();btn('放弃输入').click()");
  await until("!!mock.release");
  await evaluate("btn('撤销授权').click(); mock.release()");
  await until("!!btn('查看并授权')");
  assert(await evaluate("!document.body.innerText.includes(mock.doc.report.report_id) && !$('.workspace')"));
  await evaluate("mock.duration=550; mock.hold=false"); await grant();
  await until("!!btn('查看并授权')");
  assert(await evaluate("!$('.entry') && !$('.workspace')"));
  assert.deepEqual(errors, []);
  console.log("PASS: simulated IPC, real Chromium DOM and CSP, consent, 3 sizes/themes, CSV, files, IME, conflicts, reconciliation, expiry, revocation");
} finally {
  server.closeAllConnections(); server.close();
  child.kill();
  await closed;
  rmSync(profile, { recursive: true, force: true, maxRetries: 4 });
}
