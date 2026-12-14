import { createIconElement, type IconName } from "../ui/icons";
import { statuses, type Identity, type Inspection, type Photo, type Receipt, type Status } from "./model";

type Child = Node | string;
export function el<K extends keyof HTMLElementTagNameMap>(tag: K, cls = "", ...children: Child[]): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (cls) node.className = cls;
  node.append(...children);
  return node;
}
export const icon = (name: IconName) => createIconElement(name);
export const row = (...children: Child[]) => el("div", "row", ...children);
export const hint = (text: string) => el("p", "hint", text);

export function button(text: string, action: (e: MouseEvent) => void, cls = "", symbol?: IconName) {
  const b = el("button", cls, text);
  b.type = "button";
  if (symbol) b.prepend(icon(symbol));
  b.onclick = action;
  return b;
}

export function input(value: string, placeholder: string, maxLength: number) {
  const node = el("input");
  node.autocomplete = "off";
  node.maxLength = maxLength;
  node.value = value;
  node.placeholder = placeholder;
  return node;
}

export function selectStatus(current: Status) {
  const select = el("select");
  for (const [key, title] of Object.entries(statuses)) select.add(new Option(title, key));
  select.value = current;
  return select;
}

export const field = (label: string, control: HTMLElement) => el("label", "field", label, control);
export const line = (label: string, text: string | number) => el("div", "", el("dt", "", label), el("dd", "", String(text)));
export const details = (title: string, ...content: Child[]) => el("details", "", el("summary", "", title), ...content);
export const numbered = (i: number) => String(i + 1).padStart(2, "0");
export const statusLabel = (status: Status) => el("span", "state " + status, statuses[status]);
export const samePlace = (a: Pick<Inspection, "route" | "checkpoint">, b: Inspection) =>
  a.route === b.route && a.checkpoint === b.checkpoint;

export function thumbnail(photo: Photo, alt: string) {
  const img = el("img");
  img.alt = alt;
  img.loading = "lazy";
  img.src = "data:image/png;base64," + photo.png_base64;
  const view = button("", () => {
    // Keep the dialog inside the authorized subtree so revocation also removes
    // the enlarged image, even if the modal is still in the browser's top layer.
    const expanded = img.cloneNode() as HTMLImageElement;
    expanded.loading = "eager";
    const close = button("关闭大图", () => dialog.close(), "", "close");
    const dialog = el("dialog", "preview", expanded, close);
    dialog.setAttribute("aria-label", alt);
    dialog.onclose = () => dialog.remove();
    view.after(dialog);
    dialog.showModal();
    close.focus();
  }, "thumbnail");
  view.title = "查看大图";
  view.setAttribute("aria-label", "查看大图，" + alt);
  view.append(img);
  return view;
}

export function identityLines(identity: Identity) {
  return el("dl", "technical",
    line("应用", identity.applicationId), line("安装", identity.installationId),
    line("安装代次", identity.generation), line("安装主体", identity.principal),
    line("发布公钥", identity.publisherKey), line("应用包 SHA-256", identity.packageSha256),
    line("程序 SHA-256", identity.executableSha256),
    ...(identity.manifestDigest ? [line("清单摘要", identity.manifestDigest)] : []));
}

export const date = (ms: number) => new Date(ms).toLocaleString("zh-CN", {
  month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit", hour12: false,
});

export function receiptPanel(r: Receipt) {
  const x = r.execution;
  return details("第 " + r.revision + " 版　" + date(x.executedAtMs),
    el("dl", "technical", line("保存编号", r.commandId), line("回执", r.receiptId),
      line("报告摘要", r.sha256), line("存储修订", r.artifactRevision),
      line("执行进程", x.pid), line("操作", x.verb),
      line("输入摘要", x.inputSha256), line("输出摘要", x.outputSha256)),
    identityLines(r.identity));
}
