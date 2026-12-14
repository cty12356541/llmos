import { makeId, type Photo, type Send } from "./model";

const limit = 256 * 1024;
const invalid = "invalid_photo";

interface Size { width: number; height: number }

// Bound the decoded dimensions before handing a local file to WebKit.
export function imageSize(bytes: Uint8Array): Size & { mime: string } {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.length);
  if (bytes.length >= 33 && view.getUint32(0) === 0x89504e47 && view.getUint32(4) === 0x0d0a1a0a &&
      view.getUint32(12) === 0x49484452) {
    for (let p = 8; p + 12 <= bytes.length; p += 12 + view.getUint32(p)) {
      if (view.getUint32(p + 4) === 0x6163544c) throw invalid; // APNG
      if (view.getUint32(p + 4) === 0x49444154) break;
    }
    return { mime: "image/png", width: view.getUint32(16), height: view.getUint32(20) };
  }
  if (bytes[0] === 255 && bytes[1] === 216) {
    let p = 2;
    while (p + 9 <= bytes.length && bytes[p++] === 255) {
      while (bytes[p] === 255) p++;
      if (p + 8 > bytes.length) break;
      const marker = bytes[p++];
      if ([192, 193, 194].includes(marker)) {
        return { mime: "image/jpeg", width: view.getUint16(p + 5), height: view.getUint16(p + 3) };
      }
      const length = view.getUint16(p);
      if (length < 2 || marker === 218) break;
      p += length;
    }
  }
  throw invalid;
}

function encode(file: Blob): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = reader.onabort = () => reject(invalid);
    reader.onload = () => resolve(String(reader.result).split(",")[1]);
    reader.readAsDataURL(file);
  });
}

async function asPhoto(pngBase64: string, send: Send): Promise<Photo> {
  const sha256 = crypto.subtle
    ? Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",
      Uint8Array.from(atob(pngBase64), c => c.charCodeAt(0)))), n => n.toString(16).padStart(2, "0")).join("")
    : (await send({ op: "digestPng", pngBase64 })).sha256;
  return { id: "P-" + makeId().slice(0, 10), revision: 1, sha256, png_base64: pngBase64 };
}

export async function readPhoto(file: File, send: Send): Promise<{ photo: Photo; caption: string }> {
  if (file.size > 20_000_000) throw invalid;
  const { width, height, mime } = imageSize(new Uint8Array(await file.arrayBuffer()));
  if (!width || !height || width * height > 24_000_000 || Math.max(width, height) > 12_000) throw invalid;
  const base64 = await encode(file);
  const image = new Image();
  image.src = "data:" + mime + ";base64," + base64;
  await image.decode().catch(() => { throw invalid; });
  if (mime === "image/png" && file.size <= limit && Math.max(width, height) <= 2048) {
    return { photo: await asPhoto(base64, send), caption: "保留原图" };
  }
  const canvas = document.createElement("canvas");
  const ctx = canvas.getContext("2d");
  if (!ctx) throw invalid;
  const w = image.naturalWidth, h = image.naturalHeight;
  let scale = Math.min(1, 2048 / Math.max(w, h));
  for (let i = 0; i < 10; i++) {
    canvas.width = Math.max(1, Math.round(w * scale));
    canvas.height = Math.max(1, Math.round(h * scale));
    ctx.imageSmoothingQuality = "high";
    ctx.drawImage(image, 0, 0, canvas.width, canvas.height);
    const png = await new Promise<Blob | null>(resolve => canvas.toBlob(resolve, "image/png"));
    if (!png) throw invalid;
    if (png.size <= limit) return {
      photo: await asPhoto(await encode(png), send),
      caption: (scale < 1 ? "已缩小并转为 PNG" : "已转为 PNG") + " · " + canvas.width + " × " + canvas.height,
    };
    scale *= Math.min(0.85, Math.sqrt(limit / png.size) * 0.95);
  }
  throw invalid;
}

// A diagram supplied as sample input, never as an application result.
export function gauge(): HTMLCanvasElement {
  const canvas = document.createElement("canvas");
  canvas.width = 720;
  canvas.height = 504;
  canvas.setAttribute("aria-label", "示例插图，泵房压力表");
  canvas.setAttribute("role", "img");
  const c = canvas.getContext("2d");
  if (!c) return canvas;
  const ink = "#30343a", paper = "#f3f4f6";
  c.fillStyle = paper;
  c.fillRect(0, 0, 720, 504);
  c.translate(360, 234);
  c.strokeStyle = c.fillStyle = ink;
  c.lineWidth = 2;
  c.strokeRect(-28, 150, 56, 74);
  c.strokeRect(-48, 212, 96, 14);
  c.strokeRect(-39, 226, 78, 44);
  for (const r of [174, 162, 151, 10]) {
    c.beginPath();
    c.arc(0, 0, r, 0, Math.PI * 2);
    c.fillStyle = r === 10 ? ink : paper;
    c.fill();
    c.stroke();
  }
  c.fillStyle = ink;
  c.textAlign = "center";
  c.font = "18px monospace";
  for (let i = 0; i <= 50; i++) {
    const a = Math.PI * (0.75 + 1.5 * i / 50);
    const major = i % 5 === 0;
    c.save();
    c.rotate(a);
    c.fillRect(major ? 118 : 130, -1, major ? 22 : 10, major ? 3 : 2);
    c.restore();
    if (major) c.fillText((i / 50).toFixed(1), Math.cos(a) * 96, Math.sin(a) * 96 + 6);
  }
  c.fillText("MPa", 0, 58);
  c.fillText("P-03", 0, 99);
  c.save();
  c.rotate(-1.2);
  c.beginPath();
  c.moveTo(-26, -6);
  c.lineTo(119, 0);
  c.lineTo(-26, 6);
  c.fill();
  c.restore();
  c.textAlign = "left";
  c.fillText("01  /  P-03", -326, -188);
  c.fillText("SAMPLE", 258, 239);
  for (const x of [-306, 306]) {
    c.fillRect(x - 12, 0, 24, 2);
    c.fillRect(x, -11, 2, 24);
  }
  return canvas;
}

export const samplePhoto = (send: Send) => asPhoto(gauge().toDataURL("image/png").split(",")[1], send);
