import { CsvError, parseSurveyCsv } from "./csv";
import { checkReport, makeId, type Inspection, type Report, type Snapshot, type Status } from "./model";
import { readPhoto, samplePhoto } from "./photos";
import { button, el, field, hint, input, numbered, row, selectStatus, statusLabel, thumbnail } from "./ui";
import type { Panel } from "./workspace";

function blank(route = ""): Inspection {
  return { route, checkpoint: "", status: "pending", note: "" };
}

// WKWebView can disable valid CSV and JSON files in the native open panel.
// Only photos use an accept filter. Check document suffixes before reading.
function filePicker(onChoose: (file: File) => void) {
  const file = el("input", "file");
  file.type = "file";
  file.onchange = () => {
    const selected = file.files?.[0];
    file.value = "";
    if (selected) onChoose(selected);
  };
  return file;
}

export function editor(panel: Panel, seed?: Report) {
  const id = input("XC-" + makeId().slice(0, 6).toUpperCase(), "例如 XC-012", 64);
  id.spellcheck = false;
  const records = seed ? seed.records.map(item => ({ ...item })) : [blank()];
  const captions = new Map<Inspection, string>();
  const list = el("div", "records");
  const sample = button("填入可编辑示例", () => panel.run(async () => {
    const photo = await samplePhoto(panel.send);
    records.splice(0, 1,
      { route: "一号泵房", checkpoint: "出口压力表", status: "ok", note: "示例读数 0.58 MPa，在标记范围内。", photo },
      { route: "一号泵房", checkpoint: "阀门接头", status: "pending", note: "接头有水迹，下一班复核。" });
    captions.set(records[0], "示例插图");
    id.value = "DEMO-" + makeId().slice(0, 6).toUpperCase();
    changed();
    render();
    panel.notify("已填入两条示例记录，尚未保存。可修改内容或替换插图。");
  }));
  const count = el("span", "muted");
  const csv = filePicker(file => {
    if (sources.hidden || !sources.isConnected) return;
    panel.run(async () => {
      if (!file.name.toLowerCase().endsWith(".csv")) return panel.notify("请选择以 .csv 结尾的巡检表格。", true);
      if (file.size > 1_048_576) return panel.notify("文件过大。请拆分为每份不超过 1 MiB 的 CSV。", true);
      try {
        const rows = parseSurveyCsv(new Uint8Array(await file.arrayBuffer()));
        if (sources.hidden || !sources.isConnected) return;
        records.splice(0, records.length, ...rows);
        changed();
        render();
        panel.notify("已填入 " + rows.length + " 条记录，尚未保存。请核对内容并至少添加一张照片。");
      } catch (error) {
        panel.notify(error instanceof CsvError ? error.message : "无法读取 CSV，请检查文件后重新选择。", true);
      }
    });
  });
  csv.setAttribute("aria-label", "导入 CSV");
  const sources = row(el("label", "pick", csv, "导入 CSV"), sample);
  const format = hint("CSV 首行依次为线路、点位、状态、备注。请用 UTF-8 编码，状态填正常、待复核或异常。");
  sources.hidden = format.hidden = !!seed;
  const add = button("添加记录", () => {
    records.push(blank(records[records.length - 1].route));
    changed();
    render();
    list.lastElementChild?.querySelector<HTMLInputElement>("input")?.focus();
  });
  const save = button("保存报告", () => {
    const report: Report = { version: 1, report_id: id.value.trim(), revision: 1,
      records: records.map(item => ({ ...item, route: item.route.trim(), checkpoint: item.checkpoint.trim(), note: item.note.trim() })) };
    const error = checkReport(report);
    if (error) return panel.notify(error, true);
    panel.save({ op: "create", commandId: makeId(), reportJson: JSON.stringify(report) }, report.report_id);
  }, "primary");
  function changed() {
    sources.hidden = format.hidden = true;
    panel.dirty(true);
  }
  id.oninput = () => {
    // The example assigns its own number. Importing rows keeps a user number.
    sample.hidden = true;
    panel.dirty(true);
  };
  const photoCount = () => records.filter(r => r.photo).length;

  function record(item: Inspection, i: number) {
    const route = input(item.route, "例如 一号泵房", 128);
    const point = input(item.checkpoint, "例如 出口压力表", 128);
    const note = input(item.note, "填入读数或现场情况", 1024);
    const status = selectStatus(item.status);
    const remove = button("移除记录", () => {
      records.splice(i, 1);
      captions.delete(item);
      changed();
      render();
      add.focus();
    }, "quiet", "close");
    const image = el("div", "photo");
    const fields = el("div", "fields", field("线路", route), field("点位", point),
      field("状态", status), field("备注", note));
    const title = el("h2", "", "记录 " + numbered(i));
    const heading = row(title);
    if (records.length > 1) heading.append(remove);
    const article = el("section", "record", heading, el("div", "record-grid", fields, image));
    article.oninput = () => {
      item.route = route.value;
      item.checkpoint = point.value;
      item.note = note.value;
      item.status = status.value as Status;
      changed();
    };
    function showImage() {
      image.replaceChildren();
      const file = filePicker(selected => {
        if (photoCount() >= 8 && !item.photo) return panel.notify("每份报告最多 8 张照片。", true);
        panel.run(async () => {
          const result = await readPhoto(selected, panel.send);
          item.photo = result.photo;
          captions.set(item, result.caption);
          changed();
          showImage();
          updateCount();
          panel.notify("");
        });
      });
      file.accept = "image/png,image/jpeg";
      const choose = el("label", "pick", file, item.photo ? "更换" : "选择照片");
      file.setAttribute("aria-label", "第 " + (i + 1) + " 条记录选择照片");
      if (item.photo) {
        const removePhoto = button("移除", () => {
          delete item.photo;
          captions.delete(item);
          changed();
          showImage();
          updateCount();
        }, "quiet");
        image.append(thumbnail(item.photo, "第 " + (i + 1) + " 条记录附件"),
          el("small", "", captions.get(item) ?? ""), row(choose, removePhoto));
      } else {
        image.append(choose, hint("JPEG 或 PNG"));
      }
    }
    showImage();
    return article;
  }
  function updateCount() {
    count.textContent = records.length + " 条记录 · " + photoCount() + " 张照片";
  }
  function render() {
    list.replaceChildren(...records.map(record));
    add.disabled = records.length >= 256;
    updateCount();
  }
  render();
  return el("section", "editor",
    el("header", "page-head", el("h1", "", "新建报告"), sources),
    el("div", "identifier", field("报告编号", id), hint("可修改。保存后只能修订状态与备注。")),
    format, list, el("div", "instructions", hint("整份报告至少一张照片，最多八张。照片按需缩小为 PNG，保存前请核对。")),
    el("div", "action-bar", add, count, save));
}

export function recoveredCreation(panel: Panel, snapshot: Snapshot, originalId: string) {
  const { report } = snapshot;
  const preview = el("section", "restore", el("h1", "", report.report_id),
    el("p", "warning", "上次操作中断，以下内容尚未保存到报告库。"),
    hint("草稿为第 " + report.revision + " 版。请逐项核对，再决定是否用新的保存编号提交。"),
    el("code", "", "原保存编号 " + originalId));
  for (const [index, record] of report.records.entries()) {
    const item = el("section", "record record-grid",
      el("div", "read-text", el("h2", "", numbered(index) + "　" + record.route + "　/　" + record.checkpoint),
        statusLabel(record.status), el("p", "", record.note)));
    if (record.photo) item.append(el("figure", "attachment",
      thumbnail(record.photo, record.checkpoint + "的照片"), el("figcaption", "", "附件 " + record.photo.id)));
    preview.append(item);
  }
  preview.append(button("已核对，另行保存", () => {
    panel.save({ op: "create", commandId: makeId(), reportJson: JSON.stringify(snapshot) }, report.report_id);
  }, "primary"));
  return preview;
}

export function restore(panel: Panel) {
  const review = el("div");
  const file = filePicker(selected => panel.run(async () => {
    review.replaceChildren();
    panel.dirty(false);
    if (!selected.name.toLowerCase().endsWith(".json")) return panel.notify("请选择本应用导出的 .json 备份文件。", true);
    if (selected.size > 1_048_576) throw "invalid_backup";
    let text: string;
    let report: Report;
    try {
      text = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(await selected.arrayBuffer());
      const doc = JSON.parse(text);
      report = doc.report;
      if (typeof doc.report_sha256 !== "string" || !/^[a-f0-9]{64}$/.test(doc.report_sha256) ||
        report.version !== 1 || typeof report.report_id !== "string" ||
        !/^[A-Za-z0-9_-]{1,64}$/.test(report.report_id) || !Array.isArray(report.records) ||
        !report.records.length || report.records.length > 256 ||
        !Number.isSafeInteger(report.revision) || report.revision < 1) throw "invalid_backup";
    } catch {
      throw "invalid_backup";
    }
    panel.notify("");
    // Forward the exact bytes as text. JSON.parse must not erase duplicate keys
    // or change the serialized content checked by the installed program.
    review.append(el("h2", "", report.report_id),
      hint("备份为第 " + report.revision + " 版，共 " + report.records.length + " 条记录。导入时会检查完整性。"),
      button("确认导入", () => panel.save({ op: "create", reportJson: text, commandId: makeId() }, report.report_id), "primary"));
    panel.dirty(true);
  }));
  return el("section", "restore", el("h1", "", "导入备份"),
    hint("选择从本机巡检导出的 JSON 文件。同编号报告不会被覆盖。"),
    el("label", "pick", file, "选择 JSON 备份"), review);
}
