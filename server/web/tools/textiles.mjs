// Stol fonlari va karta orqalarini muzey matolaridan yasaydi: node tools/textiles.mjs <kesh-papka>
// (server/web ichidan). Rasmlar Art Institute of Chicago ochiq kolleksiyasidan (CC0, public domain):
// https://www.artic.edu/open-access. Kesh papkada <id>.jpg bo'lmasa, IIIF'dan curl bilan yuklab olinadi.
// Natija: assets/tables/<id>.webp (1600×760), <id>-v.webp (760×1600);
//         assets/backs/<id>.webp (480×698), <id>-h.webp (698×480).
import { createRequire } from "module";
import { readFileSync, writeFileSync, mkdirSync, existsSync } from "fs";
import { execFileSync } from "child_process";
import { dirname, join } from "path";
import { fileURLToPath } from "url";
const require = createRequire(import.meta.url);
const { chromium } = require("playwright");
const web = join(dirname(fileURLToPath(import.meta.url)), "..");
const cache = process.argv[2];
const only = process.argv[3] || "";
if (!cache) throw new Error("kesh papkasini bering");
mkdirSync(cache, { recursive: true });

// AIC asar raqami -> IIIF image_id. Manbalar ro'yxati README.md da ham bor.
export const SRC = {
  39149: "fdd14e4c-7a78-0534-9b08-8668cf6b4758", // William Morris, "Tulip", 1875
  105102: "7d19b358-59d1-f92a-eab1-bda28d2beb69", // William Morris, "Oak", 1881
  248380: "a2c0e179-5afc-f007-8846-f52c40c68431", // Suzani, O'zbekiston (ehtimol Toshkent), 1840/1890
  149052: "30bad0c6-221f-b282-850d-6777540ef8ad", // William Morris, "Strawberry Thief", 1883
  52412: "08e75846-134f-f4e7-509f-9a470a7b470c", // William Morris, "Acanthus", 1876
  185614: "4487ca56-2851-4732-8656-f9909e6f91ad", // Ikat devoriy parda, Buxoro, 1801/50
  102142: "c8561311-d4d7-143e-645c-acf29b142b80", // William Morris, "Tulip and Rose", 1876
  8864: "95aef822-9c07-f8a3-8c86-07ff9102d8eb", // Temuriylar davri koshin panjara, Eron, XV asr
  72850: "1c9220b6-de61-1e98-3ea7-cf2efae93340", // Iznik koshinlari, taxm. 1560
  185617: "804569bd-8d81-c751-4de8-af70180e87d7", // Ikat mato bo'lagi, Buxoro, 1850/75
  185618: "0318c0cd-22bf-ecd1-6cad-c3940e283297", // Baxmal ikat, Buxoro, 1875/1900
  76338: "f958d5f9-627e-4892-fba6-1ca3fe4e5f31", // Suzani, O'zbekiston, 1825/75
  185615: "841c93ad-0c34-b915-d9d5-b67fc135c517", // Ikat devoriy parda, O'zbekiston, 1850/75
  103918: "2287bfa7-89a3-8c59-78ed-0d8f5f43b199", // William Morris, "Peacock and Dragon", 1878
};

// Stollar: mato, rang filtri, kesish (matoning ichki qismidan ulush: x, y, kenglik).
const TABLES = [
  { id: "firuza", src: 39149, f: "brightness(.62) saturate(1.1)", crop: [0.5, 0.5, 0.8] },
  { id: "zumrad", src: 105102, f: "brightness(.66) saturate(1.15) hue-rotate(-12deg)", crop: [0.5, 0.45, 0.85] },
  { id: "anor", src: 248380, f: "brightness(.58) saturate(1.1)", crop: [0.5, 0.5, 0.95] },
  { id: "tun", src: 149052, f: "brightness(.62) saturate(1.1)", crop: [0.5, 0.4, 0.78] },
  { id: "yongoq", src: 52412, f: "brightness(.72) saturate(.85) sepia(.35)", crop: [0.5, 0.5, 1] },
  { id: "qum", src: 102142, f: "brightness(.74) sepia(.55) saturate(1.2)", crop: [0.5, 0.5, 0.9] },
  { id: "binafsha", src: 185614, f: "brightness(.55) saturate(1.05) hue-rotate(-22deg)", crop: [0.5, 0.5, 0.9] },
  { id: "kumush", src: 103918, f: "brightness(.95) saturate(.3) contrast(1.05)", crop: [0.5, 0.5, 0.9] },
];
// Karta orqalari: mato, filtr, kesish.
const BACKS = [
  { id: "girih", src: 8864, f: "saturate(1.1)", crop: [0.5, 0.62, 0.62] },
  { id: "kok-girih", src: 72850, f: "saturate(1.1)", crop: [0.25, 0.5, 0.44] },
  { id: "ikat", src: 185617, f: "saturate(1.1)", crop: [0.5, 0.5, 1] },
  { id: "atlas", src: 185618, f: "saturate(1.15)", crop: [0.5, 0.35, 1] },
  { id: "suzani", src: 76338, f: "saturate(1.15) contrast(1.05)", crop: [0.5, 0.3, 1] },
  { id: "olmos", src: 185615, f: "saturate(1.05)", crop: [0.5, 0.5, 0.6] },
  { id: "yol", src: 103918, f: "brightness(1.2) saturate(1.35) contrast(1.05)", crop: [0.5, 0.5, 0.45] },
  { id: "tun", src: 149052, f: "saturate(1.1)", crop: [0.5, 0.3, 0.7] },
];

const file = (id) => {
  const p = join(cache, id + ".jpg");
  if (!existsSync(p)) {
    for (const w of ["1686,", "843,", "600,"]) {
      try {
        execFileSync("curl", ["-sfL", "-A", "Mozilla/5.0 (compatible; KartaXona-art/1.0)", "-o", p,
          `https://www.artic.edu/iiif/2/${SRC[id]}/full/${w}/0/default.jpg`]);
        break;
      } catch { /* kichikroq o'lcham bilan qayta urinamiz */ }
    }
  }
  return "data:image/jpeg;base64," + readFileSync(p).toString("base64");
};

mkdirSync(join(web, "assets/tables"), { recursive: true });
mkdirSync(join(web, "assets/backs"), { recursive: true });
const b = await chromium.launch();
const p = await b.newPage();
await p.setContent("<html><body style='margin:0'></body></html>");
await p.evaluate(() => {
  // Mato atrofidagi kulrang/qora fonni olib tashlab, matoning ichki to'rtburchagini topadi.
  window.inner = (img) => {
    const s = 400 / Math.max(img.naturalWidth, img.naturalHeight);
    const w = Math.round(img.naturalWidth * s), h = Math.round(img.naturalHeight * s);
    const c = document.createElement("canvas"); c.width = w; c.height = h;
    const g = c.getContext("2d"); g.drawImage(img, 0, 0, w, h);
    const d = g.getImageData(0, 0, w, h).data;
    const bg = [0, 1, 2].map((k) => d[k]);
    const far = (x, y) => { const i = (y * w + x) * 4; return Math.abs(d[i] - bg[0]) + Math.abs(d[i + 1] - bg[1]) + Math.abs(d[i + 2] - bg[2]) > 60; };
    const colFrac = (x) => { let n = 0; for (let y = 0; y < h; y++) n += far(x, y); return n / h; };
    const rowFrac = (y) => { let n = 0; for (let x = 0; x < w; x++) n += far(x, y); return n / w; };
    let x0 = 0, x1 = w - 1, y0 = 0, y1 = h - 1;
    while (x0 < w / 3 && colFrac(x0) < 0.6) x0++;
    while (x1 > (2 * w) / 3 && colFrac(x1) < 0.6) x1--;
    while (y0 < h / 3 && rowFrac(y0) < 0.6) y0++;
    while (y1 > (2 * h) / 3 && rowFrac(y1) < 0.6) y1--;
    const m = 0.035; // matoning chekka tikuvini ham tashlaymiz
    const iw = x1 - x0, ih = y1 - y0;
    return [(x0 + iw * m) / s, (y0 + ih * m) / s, (x1 - iw * m) / s, (y1 - ih * m) / s];
  };
  // Ichki to'rtburchakdan W×H nisbatda kesadi. cx, cy: markaz (ulush), k: kenglik ulushi.
  // Agar matoda joy yetmasa, oyna (aks) bilan takrorlab to'ldiradi.
  window.fill = (g, img, W, H, [cx, cy, k], rot) => {
    const [x0, y0, x1, y1] = inner(img);
    const iw = x1 - x0, ih = y1 - y0;
    const tw = rot ? H : W, th = rot ? W : H; // matodagi kesim nisbati
    let sw = iw * k, sh = (sw * th) / tw;
    if (sh > ih) { sh = ih; sw = (sh * tw) / th; }
    const sx = Math.min(Math.max(x0 + iw * cx - sw / 2, x0), x1 - sw);
    const sy = Math.min(Math.max(y0 + ih * cy - sh / 2, y0), y1 - sh);
    g.save();
    if (rot) { g.translate(W, 0); g.rotate(Math.PI / 2); }
    g.drawImage(img, sx, sy, sw, sh, 0, 0, tw, th);
    g.restore();
    return Math.max(tw / sw, th / sh); // kattalashtirish darajasi
  };
});

const run = async (kind, t, alt) => {
  return p.evaluate(async ({ kind, t, alt, url }) => {
    const img = new Image(); img.src = url; await img.decode();
    const T = kind === "t";
    const W = T ? (alt ? 760 : 1600) : alt ? 698 : 480;
    const H = T ? (alt ? 1600 : 760) : alt ? 480 : 698;
    const c = document.createElement("canvas"); c.width = W; c.height = H;
    const g = c.getContext("2d");
    if (T) {
      const tmp = document.createElement("canvas"); tmp.width = W; tmp.height = H;
      const tg = tmp.getContext("2d");
      // Tik ekranda mato ham buriladi (naqsh ko'proq ko'rinadi), agar mato o'zi tik bo'lmasa.
      const tall = img.naturalHeight > img.naturalWidth;
      const rot = alt && !tall; // keng matodan tik stol: 90° burib olamiz
      const up = fill(tg, img, W, H, t.crop, rot);
      g.filter = t.f + (up > 1.6 ? " blur(.6px)" : "");
      g.drawImage(tmp, 0, 0);
      g.filter = "none";
      // Chetlari to'qroq, o'rtasi biroz yorug' (kartalar ko'rinsin).
      const r = Math.hypot(W, H) / 2;
      let gr = g.createRadialGradient(W / 2, H / 2, r * 0.25, W / 2, H / 2, r);
      gr.addColorStop(0, "rgba(255,240,210,.10)");
      gr.addColorStop(0.55, "rgba(0,0,0,0)");
      gr.addColorStop(1, "rgba(0,0,0,.55)");
      g.fillStyle = gr; g.fillRect(0, 0, W, H);
      return c.toDataURL("image/webp", 0.8);
    }
    // Karta orqasi: oq hoshiya, ichida mato, ingichka oltin chiziq.
    const R = 26, M = 16;
    g.beginPath(); g.roundRect(1, 1, W - 2, H - 2, R); g.fillStyle = "#fbf8f1"; g.fill();
    g.lineWidth = 2; g.strokeStyle = "#cbbfa6"; g.stroke();
    const iw = W - 2 * M, ih = H - 2 * M;
    const tmp = document.createElement("canvas"); tmp.width = iw; tmp.height = ih;
    const tg = tmp.getContext("2d");
    fill(tg, img, iw, ih, t.crop, alt);
    g.save(); g.beginPath(); g.roundRect(M, M, iw, ih, 14); g.clip();
    g.filter = t.f; g.drawImage(tmp, M, M); g.filter = "none";
    const gr = g.createRadialGradient(W / 2, H / 2, Math.min(W, H) * 0.2, W / 2, H / 2, Math.hypot(W, H) / 2);
    gr.addColorStop(0, "rgba(0,0,0,0)"); gr.addColorStop(1, "rgba(0,0,0,.28)");
    g.fillStyle = gr; g.fillRect(0, 0, W, H);
    g.restore();
    g.beginPath(); g.roundRect(M + 5, M + 5, iw - 10, ih - 10, 10);
    g.lineWidth = 2.5; g.strokeStyle = "rgba(246,214,140,.85)"; g.stroke();
    g.beginPath(); g.roundRect(M, M, iw, ih, 14); g.lineWidth = 1.5; g.strokeStyle = "rgba(60,40,20,.5)"; g.stroke();
    return c.toDataURL("image/webp", 0.86);
  }, { kind, t, alt, url: file(t.src) });
};

const jobs = [
  ...TABLES.flatMap((t) => [["tables/" + t.id, "t", t, false], ["tables/" + t.id + "-v", "t", t, true]]),
  ...BACKS.flatMap((t) => [["backs/" + t.id, "b", t, false], ["backs/" + t.id + "-h", "b", t, true]]),
];
for (const [out, kind, t, alt] of jobs) {
  if (only && !out.includes(only)) continue;
  const data = await run(kind, t, alt);
  writeFileSync(join(web, "assets", out + ".webp"), Buffer.from(data.split(",")[1], "base64"));
  console.log(out);
}
await b.close();
