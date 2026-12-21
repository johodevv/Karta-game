// Karta yuzlarini yig'adi: node tools/cards.mjs <atlas-svg-papka> (server/web ichidan).
// Manba: "Atlasnye" kolodasi SVG, muallif Dmitry Fomin, CC0 1.0 (Wikimedia Commons,
// Category:SVG_Atlasnye_playing_cards). Fayl nomlari: 6C.svg … TS.svg, JH.svg, AS.svg (T = 10).
// Biz rasmni olib, kirillcha mayda burchak belgilarini katta lotin belgilariga almashtiramiz:
// qo'lda kartalar ustma-ust turganda faqat chap yuqori burchak ko'rinadi.
// Natija: assets/cards/<rank><suit>.webp, 480×698.
import { createRequire } from "module";
import { readFileSync, writeFileSync, mkdirSync } from "fs";
import { dirname, join } from "path";
import { fileURLToPath } from "url";
const require = createRequire(import.meta.url);
const { chromium } = require("playwright");
const web = join(dirname(fileURLToPath(import.meta.url)), "..");
const src = process.argv[2];
if (!src) throw new Error("atlas SVG papkasini bering");
mkdirSync(join(web, "assets/cards"), { recursive: true });
const svgs = {};
for (const r of ["6", "7", "8", "9", "T", "J", "Q", "K", "A"])
  for (const s of ["C", "D", "H", "S"])
    // Och pushti qizil o'rniga to'qroq, aniqroq qizil.
    svgs[r + s] = readFileSync(join(src, r + s + ".svg"), "utf8").replace(/#ff5555\b|#f55\b/gi, "#d8232c");
const b = await chromium.launch();
const p = await b.newPage();
await p.setContent("<html><body style='margin:0'></body></html>");
const out = await p.evaluate(async (svgs) => {
  const W = 480, H = 698, SW = 360, SH = 540;
  const load = async (u) => { const i = new Image(); i.src = u; await i.decode(); return i; };
  // Atlasning o'z burchak belgilarini (kirillcha harf + kichik pip) olib tashlaymiz:
  // butunlay chap yuqori yoki o'ng past burchak ichida turgan shakllar.
  const strip = (text) => {
    const doc = new DOMParser().parseFromString(text, "image/svg+xml");
    const svg = document.importNode(doc.documentElement, true);
    svg.setAttribute("width", SW); svg.setAttribute("height", SH);
    svg.style.cssText = "position:absolute;left:0;top:0";
    document.body.appendChild(svg);
    const o = svg.getBoundingClientRect(), sx = SW / o.width, sy = SH / o.height;
    for (const el of [...svg.querySelectorAll("path,rect,circle,ellipse,polygon,polyline,text,use")]) {
      const r = el.getBoundingClientRect();
      if (!r.width && !r.height) continue;
      const x0 = (r.left - o.left) * sx, y0 = (r.top - o.top) * sy, x1 = (r.right - o.left) * sx, y1 = (r.bottom - o.top) * sy;
      if ((x0 > 8 && y0 > 20 && x1 < 48 && y1 < 126) || (x0 > SW - 48 && y0 > SH - 126 && x1 < SW - 8 && y1 < SH - 20)) el.remove();
    }
    const s = new XMLSerializer().serializeToString(svg);
    svg.remove();
    return "data:image/svg+xml;base64," + btoa(unescape(encodeURIComponent(s)));
  };
  const imgs = {};
  for (const [k, t] of Object.entries(svgs)) imgs[k] = await load(strip(t));
  // Rasmni yuqori aniqlikda chizib, siyoh chegarasini topamiz.
  const K = 4;
  const raster = (img) => {
    const c = document.createElement("canvas"); c.width = SW * K; c.height = SH * K;
    const g = c.getContext("2d"); g.drawImage(img, 0, 0, c.width, c.height);
    return c;
  };
  const bbox = (c, x0, y0, x1, y1) => {
    const g = c.getContext("2d");
    const d = g.getImageData(x0 * K, y0 * K, (x1 - x0) * K, (y1 - y0) * K);
    const w = d.width; let a = [1e9, 1e9, -1, -1];
    for (let i = 0; i < d.data.length; i += 4) {
      const al = d.data[i + 3], s = d.data[i] + d.data[i + 1] + d.data[i + 2];
      if (al > 40 && s < 690) { const p = i / 4, x = p % w, y = (p / w) | 0;
        if (x < a[0]) a[0] = x; if (y < a[1]) a[1] = y; if (x > a[2]) a[2] = x; if (y > a[3]) a[3] = y; }
    }
    return [x0 + a[0] / K, y0 + a[1] / K, x0 + (a[2] + 1) / K, y0 + (a[3] + 1) / K];
  };
  // Har mast uchun bitta pip: tuzning o'rtasidagi belgi.
  const pip = {};
  for (const s of "CDHS") { const c = raster(imgs["A" + s]); pip[s] = [c, bbox(c, 60, 60, 300, 480)]; }
  const RED = "#d8232c", BLACK = "#16161a";
  const drawPip = (g, s, cx, cy, h) => {
    const [c, [x0, y0, x1, y1]] = pip[s]; const sc = h / (y1 - y0), w = (x1 - x0) * sc;
    g.drawImage(c, x0 * K, y0 * K, (x1 - x0) * K, (y1 - y0) * K, cx - w / 2, cy - h / 2, w, h);
  };
  const round = (g, x, y, w, h, r) => { g.beginPath(); g.roundRect(x, y, w, h, r); };
  const res = {};
  for (const r of ["6", "7", "8", "9", "T", "J", "Q", "K", "A"]) for (const s of "CDHS") {
    const key = r + s, img = imgs[key];
    const c = document.createElement("canvas"); c.width = W; c.height = H; const g = c.getContext("2d");
    round(g, 1, 1, W - 2, H - 2, 26); g.fillStyle = "#ffffff"; g.fill();
    g.lineWidth = 2; g.strokeStyle = "#cfc6b4"; g.stroke();
    const court = "JQK".includes(r);
    // Rasm qismi: indekslarsiz markaz.
    const area = court ? [29, 12, 331, 528] : [50, 12, 310, 528];
    const rc = raster(img);
    let [x0, y0, x1, y1] = bbox(rc, ...area);
    const box = court ? [70, 44, W - 70, H - 44] : r === "A" ? null : [74, 40, W - 74, H - 40];
    g.save(); round(g, 1, 1, W - 2, H - 2, 26); g.clip();
    if (r === "A") {
      drawPip(g, s, W / 2, H / 2, 250);
    } else {
      const sc = Math.min((box[2] - box[0]) / (x1 - x0), (box[3] - box[1]) / (y1 - y0));
      const dw = (x1 - x0) * sc, dh = (y1 - y0) * sc;
      const dx = (W - dw) / 2, dy = (H - dh) / 2;
      g.drawImage(rc, x0 * K, y0 * K, (x1 - x0) * K, (y1 - y0) * K, dx, dy, dw, dh);
    }
    g.restore();
    // Burchak belgisi (chap yuqori va o'ng past, 180° burilgan).
    const col = "DH".includes(s) ? RED : BLACK;
    const label = r === "T" ? "10" : r;
    const corner = () => {
      g.fillStyle = col; g.textAlign = "center"; g.textBaseline = "alphabetic";
      g.font = `bold ${r === "T" ? 54 : 62}px "Liberation Serif", serif`;
      if (r === "T") { g.save(); g.translate(38, 64); g.scale(0.78, 1); g.fillText(label, 0, 0); g.restore(); }
      else g.fillText(label, 38, 64);
      drawPip(g, s, 38, 98, 44);
    };
    corner();
    g.save(); g.translate(W, H); g.rotate(Math.PI); corner(); g.restore();
    res[key] = c.toDataURL("image/webp", 0.9);
  }
  return res;
}, svgs);
for (const [k, d] of Object.entries(out)) {
  const name = k.replace(/^T/, "10");
  writeFileSync(join(web, "assets/cards", name + ".webp"), Buffer.from(d.split(",")[1], "base64"));
}
console.log(Object.keys(out).length, "ta karta");
await b.close();
