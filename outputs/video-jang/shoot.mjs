// node shoot.mjs at 0.5,1.2,...   -> shots/  |  node shoot.mjs all <from> <to> <outdir>
import { createRequire } from "module"; const { chromium } = createRequire(import.meta.url)("playwright"); import fs from "fs";
const [mode, a, b2, dir = "shots"] = process.argv.slice(2); const b = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] }); const p = await b.newPage(); p.on("console", (m) => { if (m.type() === "error") console.log("E", m.text()); }); p.on("pageerror", (e) => console.log("PE", e.message));
await p.goto("http://127.0.0.1:8777/film.html"); await p.waitForFunction(() => window.ready); const cues = fs.existsSync("cues.json") ? JSON.parse(fs.readFileSync("cues.json")) : null; const Q = await p.evaluate((c) => F.init(c), cues); fs.mkdirSync(dir, { recursive: true });
const sh = async (t, f, q) => fs.writeFileSync(f, Buffer.from((await p.evaluate(([t, q]) => F.frame(t).toDataURL("image/jpeg", q), [t, q])).split(",")[1], "base64"));
if (mode === "at") for (const t of a.split(",")) { const z = Date.now(); await sh(+t, `${dir}/t${(+t).toFixed(2).padStart(5, "0")}.jpg`, .9); console.log(t, Date.now() - z, "ms"); }
else for (let i = +a; i < +b2; i++) { const f = `${dir}/${String(i).padStart(5, "0")}.jpg`; if (!fs.existsSync(f)) await sh(i / 30, f, .95); }
await b.close();
