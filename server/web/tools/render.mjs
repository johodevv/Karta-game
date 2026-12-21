// Stol va karta orqalarini WebP qilib chizadi: node tools/render.mjs (server/web ichidan).
// Playwright (Chromium) kerak. Natija: assets/tables/<id>.webp, <id>-v.webp; assets/backs/<id>.webp, <id>-h.webp.
import { createRequire } from "module";
import { readFileSync, writeFileSync, mkdirSync } from "fs";
import { dirname, join } from "path";
import { fileURLToPath } from "url";
const require = createRequire(import.meta.url);
const { chromium } = require("playwright");
const web = join(dirname(fileURLToPath(import.meta.url)), "..");
const only = process.argv[2] || "";
mkdirSync(join(web, "assets/tables"), { recursive: true });
mkdirSync(join(web, "assets/backs"), { recursive: true });
const b = await chromium.launch();
const p = await b.newPage();
await p.setContent("<html><body style='margin:0'></body></html>");
await p.addScriptTag({ content: readFileSync(join(web, "tools/paint.js"), "utf8") });
const jobs = await p.evaluate(() => [
  ...PAINT.TABLES.flatMap((t) => [["tables/" + t.id, "t", t.id, false], ["tables/" + t.id + "-v", "t", t.id, true]]),
  ...PAINT.BACKS.flatMap((x) => [["backs/" + x.id, "b", x.id, false], ["backs/" + x.id + "-h", "b", x.id, true]]),
]);
for (const [out, kind, id, alt] of jobs) {
  if (only && !out.includes(only)) continue;
  const data = await p.evaluate(async ([kind, id, alt]) => {
    const svg = kind === "t" ? PAINT.tableSvg(id, alt) : PAINT.backSvg(id, alt);
    const img = new Image();
    img.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(svg);
    await img.decode();
    const c = document.createElement("canvas");
    c.width = img.naturalWidth; c.height = img.naturalHeight;
    c.getContext("2d").drawImage(img, 0, 0);
    return c.toDataURL("image/webp", kind === "t" ? 0.82 : 0.86);
  }, [kind, id, alt]);
  writeFileSync(join(web, "assets", out + ".webp"), Buffer.from(data.split(",")[1], "base64"));
  console.log(out);
}
await b.close();
