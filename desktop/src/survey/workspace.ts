import { editor, recoveredCreation, restore } from "./editor";
import { appendPage, message, type Create, type Draft, type Edit, type Library, type Report, type Send, type Write } from "./model";
import { viewer } from "./viewer";
import { button, date, details, el, hint, icon, input, receiptPanel, field } from "./ui";

export interface Panel {
  send: Send;
  run: (work: () => Promise<void>) => void;
  notify: (text: string, warning?: boolean, ...actions: HTMLElement[]) => void;
  dirty: (value: boolean) => void;
  save: (request: Edit | Create, reportId: string) => void;
  open: (reportId: string, conflict?: Draft) => void;
  copy: (report: Report) => void;
}

export function workspace(send: Send) {
  const nav = el("nav");
  nav.setAttribute("aria-label", "本机报告");
  const content = el("article");
  const feedback = el("div", "feedback");
  feedback.setAttribute("role", "status");
  const current = el("div", "sheet", feedback, content);
  const root = el("div", "workspace", nav, current);
  let busy = false;
  let changed = false;
  let formVersion = 0;
  let submitted: { commandId: string; version: number } | undefined;
  content.addEventListener("input", () => { formVersion++; });
  let library: Library = { reports: [], drafts: [] };
  let selected = "";
  const uncertain = new Map<string, Draft>();
  const reconciled = new Set<string>();
  const toggle = button("报告库", () => {
    const open = nav.toggleAttribute("data-expanded");
    toggle.setAttribute("aria-expanded", String(open));
  }, "compact-toggle", "chevron-down");
  toggle.setAttribute("aria-expanded", "false");
  // Avoid changing the draft while a save or photo conversion is pending.
  // Revocation stays available in the tray outside this region.
  for (const type of ["click", "beforeinput", "keydown", "paste", "drop"]) {
    root.addEventListener(type, event => {
      if (busy && !(event instanceof KeyboardEvent && event.key === "Tab")) {
        event.preventDefault();
        event.stopPropagation();
      }
    }, true);
  }

  function run(work: () => Promise<void>) {
    if (busy) return;
    busy = true;
    root.setAttribute("aria-busy", "true");
    // IME composition can emit non-cancellable input while a reply is in
    // flight. Freeze only the controls this operation actually took over.
    const fields = content.querySelectorAll<HTMLInputElement | HTMLSelectElement>("input:enabled, select:enabled");
    fields.forEach(field => { field.disabled = true; });
    const progress = el("span", "", "正在处理，请稍候…");
    const wait = window.setTimeout(() => feedback.append(progress), 400);
    void work().catch(error => notify(message(error), true)).finally(() => {
      clearTimeout(wait);
      progress.remove();
      fields.forEach(field => { field.disabled = false; });
      root.removeAttribute("aria-busy");
      busy = false;
    });
  }

  function notify(text: string, warning = false, ...actions: HTMLElement[]) {
    feedback.classList.toggle("warning", warning);
    feedback.replaceChildren();
    if (text) feedback.append(el("span", "", text), ...actions);
  }

  function navigate(next: () => void) {
    if (busy) return;
    if (!changed) {
      next();
      return;
    }
    const keep = button("继续编辑", () => notify(""));
    notify("有未保存的输入。要放弃并继续吗？", true, keep, button("放弃输入", next));
    keep.focus();
  }

  function display(page: HTMLElement, id = "") {
    formVersion++;
    selected = id;
    nav.removeAttribute("data-expanded");
    toggle.setAttribute("aria-expanded", "false");
    changed = false;
    notify("");
    content.replaceChildren(page);
    renderLibrary();
    current.scrollTop = 0;
    const heading = page.querySelector("h1");
    if (heading) {
      heading.tabIndex = -1;
      heading.focus({ preventScroll: true });
    }
  }

  const newReport = () => display(editor(panel));
  const importBackup = () => display(restore(panel));

  function renderLibrary() {
    const drafts = new Map([...uncertain, ...library.drafts.map(d => [d.commandId, d] as const)]);
    toggle.replaceChildren(icon("chevron-down"), drafts.size ? "待核对 " + drafts.size : "报告库 " + library.reports.length);
    toggle.classList.toggle("warning", drafts.size > 0);
    nav.replaceChildren(
      el("header", "brand", icon("app-launcher"), el("strong", "", "本机巡检")),
      el("div", "tools",
        button("新建报告", () => navigate(newReport), "primary"),
        button("导入备份", () => navigate(importBackup)), toggle),
    );
    if (drafts.size) {
      nav.append(el("h2", "subhead warning", "待核对　" + drafts.size));
      for (const item of drafts.values()) {
        const label = item.state === "unknown" ? (item.canRecover ? "保存中断 · 查看草稿" : "结果未明 · 查询原操作")
          : item.edit ? "版本冲突 · 核对草稿" : "编号重复 · 核对内容";
        const pick = button("", () => {
          if (item.state === "conflict" && item.edit) open(item.reportId, item);
          else navigate(() => query(item.commandId));
        }, "entry");
        pick.append(el("strong", "", item.reportId), el("small", "warning", label));
        nav.append(pick);
      }
    }
    nav.append(el("div", "subhead", el("h2", "", (library.nextCursor ? "已载入　" : "报告库　") + library.reports.length),
      button("刷新", () => run(async () => { await refresh(); notify("报告列表已刷新。"); }), "quiet", "retry")));
    if (library.unreadable) nav.append(el("p", "hint warning",
      "有 " + library.unreadable + " 条存储记录无法核验，已跳过。请保留原目录并检查备份。"));
    if (library.nextCursor || library.unreadable) {
      const id = input("", "完整报告编号", 64);
      nav.append(details("按报告编号打开", field("报告编号", id), button("打开报告", () => {
        if (!/^[A-Za-z0-9_-]{1,64}$/.test(id.value.trim())) return notify("请输入完整的报告编号。", true);
        open(id.value.trim());
      })));
    }
    if (!library.reports.length && !library.unreadable)
      nav.append(hint(library.nextCursor ? "这一页没有报告，请继续加载。" : "已保存的报告会显示在这里。"));
    for (const item of library.reports) {
      const pick = button("", () => open(item.reportId), "entry");
      if (item.reportId === selected) pick.setAttribute("aria-current", "true");
      pick.append(el("strong", "", item.reportId), el("small", "", "第 " + item.revision + " 版 · " +
        item.recordCount + " 项 · " + item.issueCount + " 项异常"), el("small", "", date(item.updatedAtMs)));
      nav.append(pick);
    }
    if (library.nextCursor) nav.append(button("加载更多", () => run(async () => {
      await refresh(true);
      notify(library.nextCursor ? "已载入下一页。" : "已载入全部可用报告。");
    }), "more"));
    const id = input("", "32 位保存编号", 32);
    nav.append(details("按保存编号查回执", field("保存编号", id), button("查询回执", () => navigate(() => {
      if (!/^[0-9a-f]{32}$/.test(id.value)) return notify("请输入完整的保存编号。", true);
      query(id.value);
    }))));
  }

  async function refresh(more = false) {
    const previous = more ? library : { reports: [], drafts: [] };
    const page = await send(more && library.nextCursor ? { op: "list", after: library.nextCursor } : { op: "list" });
    library = appendPage(previous, page);
    renderLibrary();
  }

  function open(reportId: string, conflict?: Draft) {
    navigate(() => run(async () => {
      const result = await send({ op: "open", reportId });
      if (result.document.report.report_id !== reportId) throw "stale";
      display(viewer(panel, result, conflict, dismiss), reportId);
    }));
  }

  function dismiss(item: Draft) {
    run(async () => {
      await send({ op: "dismiss", commandId: item.commandId });
      await refresh();
      const result = await send({ op: "open", reportId: item.reportId });
      display(viewer(panel, result), item.reportId);
      notify("已移出待核对列表，原报告未更改。");
    });
  }

  function unknown(item: Draft, error?: unknown) {
    uncertain.set(item.commandId, item);
    renderLibrary();
    const reference = el("code", "", item.commandId);
    const current = () => submitted?.commandId === item.commandId && submitted.version === formVersion;
    const text = current() ? "尚无法确认本次保存。请按原编号查询，切勿重复提交。"
      : "本次输入尚未提交。请先查询这份报告的上次保存。";
    const detail = error === "not_found" ? "暂未查到原编号，请稍后再查。"
      : error === "unavailable" || error === "storage" ? message(error) : "";
    notify(text + detail, true, button(current() ? "查询本次保存" : "查询上次保存",
      () => query(item.commandId, changed && !current())), details("保存编号", reference));
  }

  async function publish(result: Write, queried: boolean) {
    if (result.state === "unknown") {
      // Only an explicit read-only query can prove that the old publisher
      // stopped. A stale list entry or a timer cannot authorize a second save.
      if (queried && result.canRecover) {
        if (result.edit) {
          const now = await send({ op: "open", reportId: result.reportId });
          if (now.document.report.report_id !== result.reportId) throw "stale";
          display(viewer(panel, now, result), result.reportId);
        } else if (result.candidate && result.candidate.report.report_id === result.reportId) {
          display(recoveredCreation(panel, result.candidate, result.commandId), result.reportId);
        } else throw "storage";
        uncertain.delete(result.commandId);
        reconciled.add(result.commandId);
        await refresh();
        return;
      }
      unknown(result);
      return;
    }
    uncertain.delete(result.commandId);
    if (result.state === "conflict") {
      const now = await send({ op: "open", reportId: result.reportId });
      display(viewer(panel, now, result, dismiss), result.reportId);
    } else if (result.state === "committed") {
      if (queried) {
        const proof = receiptPanel(result.receipt);
        proof.open = true;
        display(el("section", "", el("h1", "", result.reportId), hint("该次保存已提交。以下是当时的回执。"),
          proof, button("打开最新版本", () => open(result.reportId), "primary")), result.reportId);
      } else {
        display(viewer(panel, result), result.reportId);
        notify("已保存第 " + result.receipt.revision + " 版。");
      }
    }
    await refresh();
  }

  function query(commandId: string, keepInput = false) {
    run(async () => {
      try {
        const result = await send({ op: "query", commandId });
        if (result.commandId !== commandId) throw "stale";
        if (keepInput) {
          // A late reply belongs to the submitted snapshot. Later keystrokes
          // and a different proposal for this same report still belong to the user.
          if (result.state === "unknown" && !result.canRecover) {
            unknown(result);
            return;
          }
          uncertain.delete(commandId);
          reconciled.add(commandId);
          const state = result.state === "committed" ? "上次已保存第 " + result.receipt.revision + " 版。"
            : result.state === "conflict" ? "上次保存有冲突。" : "上次保存中断。";
          notify(state + "当前输入已保留，尚未提交。", true,
            button("查看上次结果", () => navigate(() => query(commandId))));
          await refresh();
          return;
        }
        await publish(result, true);
      } catch (error) {
        const item = uncertain.get(commandId);
        if (item) unknown(item, error);
        else throw error;
      }
    });
  }

  function save(request: Edit | Create, reportId: string) {
    const pending = [...uncertain.values(), ...library.drafts].find(d =>
      d.reportId === reportId && d.state === "unknown" && !reconciled.has(d.commandId));
    if (pending) {
      unknown(pending);
      return;
    }
    run(async () => {
      const commandId = request.commandId;
      submitted = { commandId, version: formVersion };
      let result: Write;
      try {
        result = await send(request);
        if (result.commandId !== commandId || result.reportId !== reportId) throw "unconfirmed";
      } catch (error) {
        // The worker or store may become unavailable *after* publication.
        // Only definitive rejections leave no operation to reconcile.
        if (["invalid_input", "conflict", "stale", "denied", "expired", "unauthorized", "not_ready"]
          .includes(String(error))) throw error;
        unknown({ state: "unknown", commandId, reportId }, error);
        return;
      }
      if (request.op === "create" && result.state === "conflict") {
        // Keep all unsaved fields, including photos, on a duplicate create.
        notify("编号已存在，原报告未被覆盖。新建时可换一个编号，导入时请核对备份。", true);
        await refresh();
      } else await publish(result, false);
    });
  }

  const panel: Panel = {
    send, run, notify, save, open,
    dirty(value) {
      changed = value;
      formVersion++;
    },
    copy: report => navigate(() => {
      display(editor(panel, report));
      changed = true;
      notify("已填入草稿内容并分配新编号。核对后保存为独立报告，原报告保持不变。");
    }),
  };
  newReport();
  run(async () => {
    await refresh();
    notify("");
  });
  return root;
}
