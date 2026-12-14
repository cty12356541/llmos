import { statuses, validText, type Inspection, type Status } from "./model";

export class CsvError extends Error {
  constructor(readonly line: number, reason: string) {
    super(`第 ${line} 行${reason}`);
    this.name = "CsvError";
  }
}

const maxBytes = 1_048_576;
const headers = [
  ["线路", "点位", "状态", "备注"],
  ["route", "checkpoint", "status", "note"],
];
const headerHint = "表头请按顺序填写“线路,点位,状态,备注”。";
const keys = Object.keys(statuses) as Status[];

function fields(bytes: Uint8Array, line: number): string[] {
  let text: string;
  try {
    // Only the file's first BOM is metadata. Never strip later cell content.
    text = new TextDecoder("utf-8", { fatal: true, ignoreBOM: line !== 1 }).decode(bytes);
  } catch {
    throw new CsvError(line, "编码有误，请另存为 UTF-8 CSV。");
  }

  const row: string[] = [];
  let pos = 0;
  while (row.length < 4) {
    if (text[pos] === '"') {
      const start = pos + 1;
      let end = text.indexOf('"', start);
      while (end >= 0 && text[end + 1] === '"') end = text.indexOf('"', end + 2);
      if (end < 0) throw new CsvError(line, "引号未闭合，请补齐双引号并删除单元格内的换行。");
      row.push(text.slice(start, end).replaceAll('""', '"'));
      pos = end + 1;
      if (pos < text.length && text[pos] !== ",") throw new CsvError(line, "结束引号后只能接英文逗号或换行。");
    } else {
      const start = pos;
      const comma = text.indexOf(",", pos);
      pos = comma < 0 ? text.length : comma;
      const value = text.slice(start, pos);
      if (value.includes('"')) throw new CsvError(line, "引号位置有误，请用双引号包住整格，内部双引号写两次。");
      row.push(value);
    }
    if (pos === text.length || row.length === 4) break;
    pos++;
  }
  if (row.length !== 4 || pos !== text.length) throw new CsvError(line, line === 1 ? headerHint :
    "应有 4 列，请用英文逗号分隔，含逗号的单元格用双引号包住。");
  return row;
}

/** Parse the entire selection before the editor changes its unsaved draft. */
export function parseSurveyCsv(bytes: Uint8Array): Inspection[] {
  if (bytes.length > maxBytes) {
    let line = 1;
    for (let i = 0; i < maxBytes; i++) if (bytes[i] === 10) line++;
    throw new CsvError(line, "超过文件大小限制，请拆分为每份不超过 1 MiB 的 CSV。");
  }

  // Split on LF or CRLF before decoding so encoding errors have a physical
  // line number. Only empty lines at EOF may be skipped.
  let end = bytes.length;
  while (end && bytes[end - 1] === 10) {
    end--;
    if (bytes[end - 1] === 13) end--;
  }
  const records: Inspection[] = [];
  const sites = new Map<string, number>();
  let start = 0;
  let line = 0;
  for (let i = 0; i <= end; i++) {
    if (i < end && bytes[i] !== 10) continue;
    const stop = i < end && bytes[i - 1] === 13 ? i - 1 : i;
    line++;
    if (records.length === 256) throw new CsvError(line, "超出 256 条记录，请拆分为多份报告。");
    if (line > 1 && start === stop) throw new CsvError(line, "是空行，请删除或补全记录。");
    const row = fields(bytes.subarray(start, stop), line);
    start = i + 1;
    if (line === 1) {
      if (!headers.some(header => header.every((name, j) => row[j] === name))) {
        throw new CsvError(line, headerHint);
      }
      continue;
    }

    const [route, checkpoint, label, note] = row;
    const status = keys.find(key => key === label || statuses[key] === label);
    if (!status) throw new CsvError(line, `的状态请填写${Object.values(statuses).join("、")}。`);
    for (const index of [0, 1, 3]) {
      const limit = index === 3 ? 1024 : 128;
      if (!validText(row[index], limit)) {
        throw new CsvError(line, `的${headers[0][index]}须填写单行文字，去掉首尾空格和控制字符，限 ${limit} 字节。`);
      }
    }
    const site = route + "\n" + checkpoint;
    const previous = sites.get(site);
    if (previous) throw new CsvError(line, `与第 ${previous} 行的线路和点位重复，请核对后修改。`);
    sites.set(site, line);
    records.push({ route, checkpoint, status, note });
  }
  if (!records.length) throw new CsvError(2, "请填写至少一条巡检记录。");
  return records;
}
