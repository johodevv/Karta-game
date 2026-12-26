// node muqova.mjs <soniya> <chiqish.jpg>  -> muqova: yuqoridagi belgisiz, profil to'rida (3:4) hech narsa kesilmaydi
import { createRequire } from "module"; const { chromium } = createRequire(import.meta.url)("playwright"); import fs from "fs";
const [t, out] = process.argv.slice(2); const b = await chromium.launch({ args: ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader", "--ignore-gpu-blocklist"] }); const p = await b.newPage(); p.on("pageerror", (e) => console.log("PE", e.message));
await p.addInitScript(() => { globalThis.MUQOVA = true; }); await p.goto("http://127.0.0.1:8777/film.html"); await p.waitForFunction(() => window.ready); await p.evaluate((c) => F.init(c), JSON.parse(fs.readFileSync("cues.json")));
fs.writeFileSync(out, Buffer.from((await p.evaluate((t) => F.frame(t).toDataURL("image/jpeg", .95), +t)).split(",")[1], "base64")); await b.close();
