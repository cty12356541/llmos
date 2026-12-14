import { invoke } from "@tauri-apps/api/core";
import { createVerificationSeal } from "../ui/verification-seal";
import { isIme, message, type Access, type Challenge, type Request, type Response, type Send } from "./model";
import { gauge } from "./photos";
import { button, details, el, hint, icon, identityLines, line, row } from "./ui";
import { workspace } from "./workspace";

const app = document.querySelector<HTMLElement>("#app")!;
const stage = el("main");
const status = el("span", "connection");
const time = el("span", "time");
const theme = button("切换明暗", () => {
  const html = document.documentElement;
  html.dataset.nlosTheme = getComputedStyle(html).colorScheme === "dark" ? "paper-workstation" : "graphite-workstation";
}, "quiet", "theme-switch");
const revoke = button("撤销授权", () => lock("已清空当前窗口，正在撤销授权…", true), "quiet", "lock");
const footer = el("footer", "tray", icon("app-launcher"), el("strong", "", "本机巡检"), status, time, revoke, theme);
app.replaceChildren(stage, footer);

let epoch = 0;
let active = "";
let dispose = () => {};
let composing = false;
document.addEventListener("compositionstart", () => { composing = true; });
document.addEventListener("compositionend", () => { composing = false; });

async function host<R extends Request>(request: R, session?: string): Promise<Response<R>> {
  let timer = 0;
  try {
    return await Promise.race([
      invoke<Response<R>>("survey_request", { request: session ? { ...request, session } : request }),
      new Promise<never>((_, reject) => { timer = window.setTimeout(() => reject("timeout"), 30_000); }),
    ]);
  } finally {
    clearTimeout(timer);
  }
}

function reset() {
  epoch++;
  dispose();
  dispose = () => {};
  active = "";
  time.textContent = "";
  composing = false;
  revoke.hidden = true;
  stage.replaceChildren();
  return epoch;
}

function lock(reason: string, notifyHost = false) {
  const session = active;
  const turn = reset();
  if (!notifyHost || !session) {
    welcome(reason);
    return;
  }
  status.textContent = "窗口已锁定";
  stage.append(el("p", "loading", reason));
  void host({ op: "revoke" }, session).then(() => {
    if (turn === epoch) welcome("授权已撤销。已保存的报告和导出文件仍保留。如刚才正在保存，请重新授权后核对。");
  }, () => {
    if (turn === epoch) welcome("窗口已锁定。撤销结果未明，请退出本机巡检再打开。", false);
  });
}

function enter(access: Access) {
  const turn = reset();
  if (!access.authorized || !access.session || !Number.isFinite(access.remainingMs) || access.remainingMs <= 0) {
    welcome("未获得有效授权。");
    return;
  }
  active = access.session;
  const start = Date.now(), monotonic = performance.now();
  const remaining = () => access.remainingMs - Math.max(Date.now() - start, performance.now() - monotonic);
  const current = () => {
    if (turn !== epoch) return false;
    if (remaining() > 0) return true;
    lock(message("expired"));
    return false;
  };
  const send: Send = async request => {
    if (!current()) throw "expired";
    try {
      const result = await host(request, active);
      if (!current()) throw "expired";
      return result;
    } catch (error) {
      if (turn === epoch && ["expired", "unauthorized", "denied"].includes(String(error))) lock(message(error));
      throw error;
    }
  };
  const tick = () => {
    if (!current()) return;
    const seconds = Math.ceil(remaining() / 1000);
    time.textContent = seconds > 60 ? "授权剩余 " + Math.ceil(seconds / 60) + " 分钟" : "授权剩余 " + seconds + " 秒";
    time.classList.toggle("warning", seconds <= 60);
  };
  const timer = window.setInterval(tick, 1000);
  window.addEventListener("focus", tick);
  document.addEventListener("visibilitychange", tick);
  dispose = () => {
    clearInterval(timer);
    window.removeEventListener("focus", tick);
    document.removeEventListener("visibilitychange", tick);
  };
  status.textContent = "本机已授权";
  revoke.hidden = false;
  revoke.title = "立即清空当前窗口，未保存的输入将丢失";
  stage.append(workspace(send));
  tick();
}

function consent(challenge: Challenge, trigger: HTMLButtonElement) {
  const turn = epoch;
  const seal = createVerificationSeal({ ariaLabel: "本机验证标记" });
  const minutes = Math.ceil(challenge.durationMs / 60_000);
  const dialog = el("dialog", "consent",
    el("header", "", seal.element, el("strong", "", "本机授权"), el("code", "", challenge.seal)),
    el("h2", "", "允许访问本机报告库？"),
    el("dl", "scope",
      line("应用", "本机巡检 · 内部试用版。已核对应用包签名，未获 Apple 开发者签名或公证。"),
      line("范围", "读取当前账户的巡检报告，可新建、修订、搜索，并按你的操作导出到“下载”。"),
      line("期限及费用", "本次打开期间，最长 " + minutes + " 分钟。无需模型、不上传云端、不计费。"),
      line("撤销影响", "可随时撤销。未保存的输入会清空，已保存的报告和导出文件会保留。")),
    hint("程序在当前账户下本地运行，未强制系统级隔离。请仅使用脱敏材料。"),
    details("查看签名与安装信息", hint("使用随本机程序固定的 Ed25519 公钥验证。"), identityLines(challenge.identity)));
  const deny = button("拒绝", () => decide(false, "keyboard"));
  const allow = button("允许本次访问", event => {
    if (event.isTrusted && !composing && !allow.disabled && document.hasFocus()) {
      decide(true, event.detail === 0 ? "keyboard" : "pointer");
    }
  }, "primary");
  allow.disabled = true;
  deny.autofocus = true;
  const actions = row(deny, allow);
  dialog.append(actions);
  dialog.setAttribute("aria-label", "本机报告库访问授权");
  const started = Date.now();
  const expires = window.setTimeout(() => decide(false, "automation", true), challenge.ttlMs);
  let timer = 0;
  let pending = false;
  function disarm() {
    clearTimeout(timer);
    allow.disabled = true;
  }
  function arm() {
    disarm();
    timer = window.setTimeout(() => {
      if (document.hasFocus() && !pending) allow.disabled = false;
    }, Math.max(350, challenge.armMs));
  }
  function decide(approve: boolean, source: "pointer" | "keyboard" | "automation", timedOut = false) {
    if (pending || turn !== epoch) return;
    pending = true;
    const expired = timedOut || Date.now() - started >= challenge.ttlMs;
    const granted = approve && !expired;
    dispose();
    dispose = () => {};
    status.textContent = "核对授权中";
    void host({ op: "decide", challenge: challenge.challenge, allow: granted, source }).then(access => {
      if (turn !== epoch) return;
      if (granted && access.authorized) enter(access);
      else welcome(expired ? "确认已超时，请重新查看权限。" : "已拒绝访问，未打开报告库。");
    }, error => {
      if (turn === epoch) welcome(message(error));
    });
  }
  dialog.oncancel = event => {
    event.preventDefault();
    if (!composing) decide(false, "keyboard");
  };
  dialog.onkeydown = event => {
    if ((composing || isIme(event) || event.repeat) && ["Enter", " ", "Escape"].includes(event.key)) event.preventDefault();
  };
  dispose = () => {
    disarm();
    window.removeEventListener("focus", arm);
    window.removeEventListener("blur", disarm);
    clearTimeout(expires);
    seal.unmount();
    dialog.close();
    dialog.remove();
    trigger.focus();
  };
  status.textContent = "安全确认进行中";
  stage.append(dialog);
  dialog.showModal();
  deny.focus();
  seal.mount();
  window.addEventListener("focus", arm);
  window.addEventListener("blur", disarm);
  arm();
}

function welcome(reason = "", available = true) {
  const turn = reset();
  status.textContent = "尚未授权";
  const ready = button("查看并授权", () => {
    ready.disabled = true;
    void host({ op: "prepare" }).then(result => {
      if (turn === epoch) consent(result, ready);
    }).catch(error => {
      if (turn === epoch) welcome(message(error));
    });
  }, "primary", "shield-seal");
  const figure = el("figure", "cover-art", gauge(), el("figcaption", "", "示例图　泵房压力表"));
  const intro = el("section", "intro",
    el("div", "eyebrow", icon("lock"), "NLOS　/　本机巡检"),
    el("h1", "", "巡检报告"),
    el("p", "lead", "导入或填写记录，配上照片，离线生成报告。"),
    hint("报告保存在这台 Mac 的当前账户下。"),
    hint("首次使用可从示例开始。"));
  if (reason) {
    const note = el("p", "feedback", reason);
    note.setAttribute("role", "status");
    intro.append(note);
  }
  if (available) intro.append(ready);
  stage.append(el("div", "welcome", intro, figure));
  if (available) ready.focus();
}

window.addEventListener("pagehide", () => {
  const previous = active;
  reset();
  if (previous) void host({ op: "revoke" }, previous).catch(() => undefined);
});

const initial = reset();
status.textContent = "检查安装中";
stage.append(el("p", "loading", "正在检查本机安装…"));
void host({ op: "status" }).then(access => {
  if (initial !== epoch) return;
  if (typeof document.createElement("dialog").showModal !== "function") {
    welcome("此系统的网页组件不支持安全确认窗口。请使用较新版本的 macOS。", false);
    return;
  }
  if (access.authorized) enter(access);
  else welcome();
}, error => {
  if (initial !== epoch) return;
  welcome(message(error) + " 处理后请按 ⌘Q 退出，再重新打开“本机巡检”。", false);
});
