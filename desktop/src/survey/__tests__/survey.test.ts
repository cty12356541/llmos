import { appendPage, checkReport, editRequest, isIme, makeId, type Report, type Snapshot } from "../model";

function assert(value: unknown, message: string) {
  if (!value) throw Error(message);
}

const photo = { id: "P01", revision: 1, png_base64: "aW1hZ2U=", sha256: "a".repeat(64) };
const first = { route: "泵房", checkpoint: "压力表", note: "读数正常", status: "ok" as const, photo };
const report: Report = { version: 1, revision: 1, report_id: "TEST_1", records: [first] };
const snap: Snapshot = { report, report_sha256: "b".repeat(64) };
assert(!checkReport(report), "valid UTF-8");
for (const bad of [
  { ...report, report_id: "../a" },
  { ...report, records: [] },
  { ...report, records: [first, first] },
  { ...report, records: [{ ...first, photo: undefined }] },
  { ...report, records: [{ ...first, route: "泵".repeat(43) }] },
  { ...report, records: [{ ...first, note: "读".repeat(342) }] },
  { ...report, records: [{ ...first, checkpoint: "a\u202eb" }] },
  { ...report, records: [{ ...first, note: "a\nb" }] },
  { ...report, records: Array.from({ length: 9 }, (_, i) => ({ ...first, route: String(i), photo: { ...photo, id: String(i) } })) },
  { ...report, records: Array.from({ length: 4 }, (_, i) => ({ ...first, route: String(i), photo: { ...photo, id: String(i), png_base64: "A".repeat(300_000) } })) },
]) assert(checkReport(bad), "reject invalid report");
const request = editRequest(snap, first, "issue", "需要复检");
assert(request.expectedRevision === 1 && request.expectedSha256 === snap.report_sha256, "pin edit to inspected revision");
assert(!("photo" in request) && request.status === "issue" && first.status === "ok", "never alter the original");
assert(request.commandId !== makeId() && /^[0-9a-f]{32}$/.test(request.commandId), "new 128-bit command id");
assert(isIme({ isComposing: true, keyCode: 13 }) && isIme({ isComposing: false, keyCode: 229 }), "composition guard");
const head = { reportId: "Q", revision: 1, updatedAtMs: 7, sha256: "a".repeat(64), recordCount: 2, issueCount: 0 };
const empty = { reports: [], drafts: [] };
const gap = appendPage(empty, { ...empty, nextCursor: "e".repeat(32), unreadable: 1 });
assert(gap.nextCursor && !gap.reports.length && gap.unreadable === 1, "continue past hidden records");
const more = appendPage(gap, { ...empty, reports: [head], nextCursor: "f".repeat(32) });
const last = appendPage(more, { ...empty,
  reports: [{ ...head, reportId: "A", updatedAtMs: 10 }, { ...head, revision: 2 }], unreadable: 1 });
assert(last.unreadable === 2 && last.reports.length === 2 && last.reports[1].revision === 2 &&
  !last.nextCursor, "sort and deduplicate heads, accumulate withheld records");
for (const invalid of ["../db", "e".repeat(32), "c".repeat(32)]) {
  let refused = false;
  try { appendPage(gap, { ...empty, nextCursor: invalid }); } catch { refused = true; }
  assert(refused, "refuse invalid or repeated cursors");
}
console.log("Survey input, edit binding, pagination, command identity and IME checks passed");
