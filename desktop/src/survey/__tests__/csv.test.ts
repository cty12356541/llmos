import { CsvError, parseSurveyCsv } from "../csv";
import { checkReport, statuses, type Status } from "../model";

function assert(value: unknown, message: string): asserts value {
  if (!value) throw Error(message);
}

const encode = (text: string) => new TextEncoder().encode(text);
const header = "线路,点位,状态,备注";
const english = "route,checkpoint,status,note";
const row = "南线,水位计,正常,读数稳定";
const sample = header + "\n" + row;
const parse = (text: string) => parseSurveyCsv(encode(text));

function reject(input: string | Uint8Array, line: number, hint: string) {
  try {
    parseSurveyCsv(typeof input === "string" ? encode(input) : input);
  } catch (error) {
    assert(error instanceof CsvError, "only CSV errors should reach the editor");
    assert(error.line === line && error.message.startsWith(`第 ${line} 行`) && error.message.includes(hint), error.message);
    assert(!error.message.includes("私密") && !error.message.includes("水位计"), "message echoed a cell");
    return;
  }
  throw Error("expected refusal on line " + line);
}

const quoted = parse('\uFEFF"线路","点位",状态,备注\r\n"南,线","表""一",异常,"读数""低"",复查"\r\n\r\n');
assert(quoted.length === 1 && quoted[0].route === "南,线" && quoted[0].checkpoint === '表"一' &&
  quoted[0].status === "issue" && quoted[0].note === '读数"低",复查', "quoted fields and CRLF");
for (const key of Object.keys(statuses) as Status[]) {
  for (const label of [key, statuses[key]]) {
    const [item] = parse(`${english}\n北线,001,${label},../示例.png`);
    assert(item.status === key && item.checkpoint === "001" && item.note === "../示例.png" &&
      !("photo" in item), "status mapping, leading zeroes and literal paths");
  }
}

const route = "线".repeat(42) + "01";
const note = "读".repeat(340) + "📋";
const max = `${header}\n${route},${"A".repeat(128)},pending,${note}`;
assert(parse(max)[0].note === note, "inclusive UTF-8 byte limits");
reject(max + "a", 2, "备注");
reject(max.replace(route, route + "a"), 2, "线路");
reject(max.replace(",pending", "a,pending"), 2, "点位");

const full = header + Array.from({ length: 256 }, (_, i) => `\n北线,${i},ok,已查`).join("");
assert(parse(full + "\n\n").length === 256, "256 rows plus trailing blank lines");
reject(full + "\n" + row, 258, "256");
const padded = new Uint8Array(1_048_576).fill(10);
padded.set(encode(sample));
assert(parseSurveyCsv(padded).length === 1, "exactly 1 MiB");
reject(new Uint8Array(1_048_577), 1, "1 MiB");

reject("", 1, "表头");
reject(header + "\n\n", 2, "记录");
reject("\uFEFF\uFEFF" + sample, 1, "表头");
reject(header + "\n\uFEFF" + row, 2, "线路");
reject("线路,点位,status,note\n" + row, 1, "表头");
reject("线路,状态,点位,备注\n" + row, 1, "表头");
reject(sample + "\n\n" + row, 3, "空行");
reject(sample + "\r\n" + row, 3, "重复");
reject(sample + '\n"南线","水位计",issue,私密', 3, "重复");
assert(parse(sample + "\n西线,水位计,正常,读数稳定").length === 2, "same checkpoint on another route");
reject(sample + "\n北线,表,ok", 3, "4 列");
reject(sample + "\n北线,表,ok,私密,", 3, "4 列");
reject(sample + "\n北线,表,ok,私密,../图.png", 3, "4 列");
for (const bad of ["私密", "OK", "constructor", "__proto__", ""]) {
  reject(`${header}\n北线,表,${bad},私密`, 2, "状态");
}
for (const bad of ['"私密', '私"密', '"私"密', '"私\r\n密"']) {
  reject(`${sample}\n北线,表,ok,${bad}`, 3, "引号");
}
for (const bad of ["", " ", " 私密", "私密 ", "私\r密", "私\t密", "私\u0000密", "私\u202e密", "私\u2028密"]) {
  reject(`${header}\n北线,表,ok,${bad}`, 2, "备注");
}
reject(header + "\n,表,ok,私密", 2, "线路");
reject(header + "\n北线,,ok,私密", 2, "点位");
reject(new Uint8Array([...encode(sample + "\n"), 0xff]), 3, "UTF-8");

// The desktop tsconfig intentionally omits Node types.
const fsModule = "node:fs";
const { readFileSync } = await import(fsModule);
const template: Uint8Array = readFileSync(new URL("../../../guide/巡检记录模板.csv", import.meta.url));
assert(template[0] === 0xef && template[1] === 0xbb && template[2] === 0xbf, "template UTF-8 BOM");
const records = parseSurveyCsv(template);
assert(records.length === 2 && records.every(item => !("photo" in item)), "two editable examples");
const report = { version: 1 as const, report_id: "CSV-1", revision: 1, records };
assert(checkReport(report)?.includes("照片"), "the imported draft still needs a user-selected photo");
records[0].photo = { id: "P1", revision: 1, png_base64: "aW1hZ2U=", sha256: "a".repeat(64) };
assert(!checkReport(report), "template fields satisfy the editor checks");
