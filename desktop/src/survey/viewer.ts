import { editRequest, isIme, validText, version, type Draft, type Inspection, type Opened, type Status } from "./model";
import { button, details, el, field, hint, input, numbered, receiptPanel, row, samePlace, selectStatus, statusLabel, thumbnail } from "./ui";
import type { Panel } from "./workspace";

export function viewer(panel: Panel, opened: Opened, conflict?: Draft, dismiss?: (item: Draft) => void) {
  const snap = opened.document;
  const { records, report_id: id, revision } = snap.report;
  const list = el("div", "records");
  const proof = details("保存回执", ...(opened.history?.length ? opened.history : [opened.receipt]).map(receiptPanel));
  const find = input("", "线路、点位或备注", 128);
  find.type = "search";
  find.setAttribute("aria-label", "搜索本报告");
  const search = button("搜索", () => {
    const query = find.value.trim();
    if (!validText(query, 128)) return panel.notify("请输入关键词，最长约 42 个汉字。", true);
    panel.run(async () => {
      const result = await panel.send({ op: "search", ...version(snap), query });
      const filtered = records.filter(item => result.matches.some(match => samePlace(match, item)));
      if (filtered.length !== result.matches.length) throw "stale";
      // Search only locates items. Re-open and recheck the authoritative report before editing.
      list.replaceChildren(...filtered.map(item => el("section", "record",
        row(el("h2", "", item.route + "　/　" + item.checkpoint), statusLabel(item.status)),
        el("p", "", item.note), button("打开原报告", () => panel.open(id)))));
      if (!filtered.length) list.append(hint("未找到匹配的记录。"));
      clear.hidden = false;
      panel.notify("本版找到 " + filtered.length + " 条记录。");
    });
  }, "", "search");
  const clear = button("查看全部", () => {
    panel.notify("");
    clear.hidden = true;
    find.value = "";
    render();
  }, "quiet");
  clear.hidden = true;
  find.onkeydown = e => {
    if (e.key === "Enter" && !isIme(e)) search.click();
  };

  const exportButton = (format: "html" | "json", text: string) => button(text, () => {
    panel.run(async () => {
      const result = await panel.send({ op: "export", ...version(snap), format });
      panel.notify("已保存至“下载”　" + result.fileName, false,
        button("打开下载文件夹", () => panel.run(async () => {
          await panel.send({ op: "showExport" });
          panel.notify("已请求打开“下载”文件夹。");
        }), "", "external-jump"));
    });
  });
  const tools = el("div", "viewer-tools", row(find, search, clear),
    row(exportButton("html", "导出网页"), exportButton("json", "备份 JSON")));
  const compare = el("section", "compare");

  function edit(item: Inspection, patch?: Draft["edit"]) {
    const status = selectStatus(patch?.status ?? item.status);
    const note = input(patch?.note ?? item.note, "请填写备注", 1024);
    const save = button("保存修订", () => {
      if (!validText(note.value.trim(), 1024)) return panel.notify("请填写单行备注，最长约 341 个汉字。", true);
      if (note.value.trim() === item.note && status.value === item.status) return panel.notify("内容未变更。");
      panel.save(editRequest(snap, item, status.value as Status, note.value.trim()), id);
    }, "primary");
    const cancel = button("取消修改", () => {
      panel.dirty(false);
      panel.notify("");
      compare.hidden = tools.hidden = false;
      render();
    });
    const editor = el("section", "record",
      el("h2", "", item.route + "　/　" + item.checkpoint),
      hint("基于第 " + revision + " 版修订，线路、点位和照片保持不变。"),
      el("div", "fields edit-fields", field("状态", status), field("备注", note)), row(cancel, save));
    if (patch) editor.prepend(el("strong", "warning", "草稿已填入。请核对后另行保存，原操作仍可查。"));
    panel.dirty(true);
    compare.hidden = tools.hidden = true;
    list.replaceChildren(editor);
    note.focus();
  }

  function render() {
    list.replaceChildren(...records.map((item, i) => {
      const text = el("div", "read-text",
        row(el("h2", "", numbered(i) + "　" + item.route + "　/　" + item.checkpoint), statusLabel(item.status)),
        el("p", "", item.note), button("修改记录", () => edit(item)));
      const card = el("section", "record record-grid", text);
      if (item.photo) card.append(el("figure", "attachment",
        thumbnail(item.photo, item.checkpoint + "的照片"), el("figcaption", "", "附件 " + item.photo.id)));
      return card;
    }));
  }
  render();
  if (conflict) {
    const recovered = conflict.state === "unknown" && conflict.canRecover;
    compare.append(el("h2", "warning", recovered ? "上次保存中断，原版本仍在" : "版本冲突，未覆盖原报告"),
      details("原保存编号", el("code", "", conflict.commandId)));
    const patch = conflict.edit;
    const current = patch && records.find(item => samePlace(patch, item));
    if (patch && current) {
      const side = (label: string, record: Inspection) => el("div", "", row(el("b", "", label),
        statusLabel(record.status)), el("p", "", record.note));
      compare.append(hint(current.route + "　/　" + current.checkpoint),
        el("div", "diff", side("当前第 " + revision + " 版", current), side("基于第 " + patch.expectedRevision + " 版的草稿", patch)));
      if (patch.status !== current.status || patch.note !== current.note) {
        compare.append(button("取回草稿并核对", () => edit(current, patch)));
      } else compare.append(hint("草稿与当前内容一致。"));
    } else if (conflict.candidate?.report.report_id === id) {
      const original = conflict.candidate.report;
      compare.append(el("h2", "", "未保存的同编号草稿"),
        ...original.records.map((item, index) => {
          const line = el("section", "record record-grid", el("div", "read-text",
            row(el("b", "", numbered(index) + "　" + item.route + "　/　" + item.checkpoint),
              statusLabel(item.status)), el("p", "", item.note)));
          if (item.photo) line.append(el("figure", "attachment", thumbnail(item.photo, "草稿中" + item.checkpoint + "的照片")));
          return line;
        }),
        button("用新编号取回草稿", () => panel.copy(original)),
        hint("下方是报告库中的当前版本。取回草稿后仍需核对并手动保存。"));
    } else compare.append(hint("请核对同编号报告，确认无误后可将这条提示移出列表。"));
    if (dismiss && conflict.state === "conflict") compare.append(button("移出待核对", () => dismiss(conflict), "quiet"));
  }
  const issues = records.filter(item => item.status === "issue").length;
  return el("section", "viewer",
    el("header", "page-head", el("h1", "", id), button("重新打开", () => panel.open(id), "", "retry")),
    hint("第 " + revision + " 版　/　" + records.length + " 条记录　/　" + issues + " 项异常"), compare,
    tools, list,
    ...(opened.historyIncomplete ? [el("p", "warning", "部分历史回执未通过校验，当前版本已核验。请保留原目录并备份当前报告。")] : []),
    proof);
}
