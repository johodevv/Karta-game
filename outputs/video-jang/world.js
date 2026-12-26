// KartaXona reklama filmi: o'z dunyomiz (maydon, gumbazlar, choyxona stoli) va o'z qahramonlarimiz (do'ppili kartachilar).
import * as THREE from "three";
import { RoundedBoxGeometry } from "three/addons/geometries/RoundedBoxGeometry.js";
import { SVGLoader } from "three/addons/loaders/SVGLoader.js";
export { THREE };
export const R = { // viloyat: rang va nom
  andijon: ["#2196d6", "ANDIJON"], buxoro: ["#d0652f", "BUXORO"], fargona: ["#f5a81c", "FARG‘ONA"], jizzax: ["#b9793b", "JIZZAX"], namangan: ["#25b060", "NAMANGAN"],
  navoiy: ["#4a5be0", "NAVOIY"], qashqadaryo: ["#8b46d6", "QASHQADARYO"], qoraqalpoq: ["#16a596", "QORAQALPOG‘ISTON"], samarqand: ["#2f72f0", "SAMARQAND"], sirdaryo: ["#25b8dc", "SIRDARYO"],
  surxondaryo: ["#ea5128", "SURXONDARYO"], toshkent: ["#5d90bd", "TOSHKENT VILOYATI"], toshkent_sh: ["#e0344b", "TOSHKENT SHAHRI"], xorazm: ["#e0398a", "XORAZM"] };
export const IDS = Object.keys(R);
export const clamp = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x)), lerp = (a, b, k) => a + (b - a) * k;
export const seg = (t, a, b) => clamp((t - a) / (b - a));
export const io = (k) => k * k * (3 - 2 * k), out = (k) => 1 - Math.pow(1 - k, 3), inn = (k) => k * k * k;
export const back = (k) => { const c = 1.9; return 1 + (c + 1) * Math.pow(k - 1, 3) + c * Math.pow(k - 1, 2); };
export const rnd = (i) => { const x = Math.sin(i * 127.1 + 11.7) * 43758.5453; return x - Math.floor(x); };
const cv = (w, h, f) => { const c = document.createElement("canvas"); c.width = w; c.height = h; f(c.getContext("2d"), w, h); return c; };
const tex = (c, rep) => { const t = new THREE.CanvasTexture(c); t.colorSpace = THREE.SRGBColorSpace; t.anisotropy = 8; if (rep) { t.wrapS = t.wrapT = THREE.RepeatWrapping; t.repeat.set(...rep); } return t; };
const load = (src) => new Promise((ok, no) => { const i = new Image(); i.onload = () => ok(i); i.onerror = () => no(new Error(src)); i.src = src; });
const svgImg = (svg, s) => load("data:image/svg+xml;charset=utf-8," + encodeURIComponent(svg.replace("<svg ", `<svg xmlns="http://www.w3.org/2000/svg" width="${s}" height="${s}" `)));
const M = (o) => new THREE.MeshStandardMaterial(Object.assign({ roughness: .62, metalness: 0 }, o));
const mesh = (g, m, x = 0, y = 0, z = 0) => { const o = new THREE.Mesh(g, m); o.position.set(x, y, z); o.castShadow = o.receiveShadow = true; return o; };
const shade = (hex, k) => "#" + new THREE.Color(hex).multiplyScalar(k).getHexString();
export const IMG = {}, TEX = {};

export async function assets() {
  await Promise.all(IDS.map(async (id) => { IMG["em_" + id] = await svgImg(window.ART.region(id), 384); }));
  const cards = ["AH", "KH", "QH", "JH", "10H", "AS", "KS", "AD", "QD", "JC", "9H", "7C", "AC", "10D"];
  await Promise.all(cards.map(async (c) => { IMG[c] = await load(`web/assets/cards/${c}.webp`); TEX[c] = tex(cv(384, 558, (g) => { g.drawImage(IMG[c], 0, 0, 384, 558); })); }));
  IMG.toj = await load("web/assets/backs/toj.webp"); TEX.toj = tex(cv(720, 1048, (g) => { g.imageSmoothingQuality = "high"; g.drawImage(IMG.toj, 0, 0, 720, 1048); }));
  IMG.logo = await load("data:image/svg+xml;charset=utf-8," + encodeURIComponent(window.ART.logo("qalqon")));
  IMG.badge = await load("data:image/svg+xml;charset=utf-8," + encodeURIComponent(window.ART.logoBadge("qalqon")));
  for (const f of ["home", "battle"]) IMG["app_" + f] = await load(`app/${f}.png`);
  const n = await (await fetch("app/n.json")).json(); IMG.play = await Promise.all([...Array(n.n).keys()].map((i) => load(`app/g${String(i).padStart(3, "0")}.jpg`)));
  await Promise.all(["900 80px Montserrat", "800 80px Montserrat", "600 80px Montserrat"].map((f) => document.fonts.load(f, "ABCʻ‘O0")));
}

// ---------- karta ----------
const cardShape = (() => { const w = .69, h = 1, r = .055, s = new THREE.Shape(); s.moveTo(-w / 2 + r, -h / 2); s.lineTo(w / 2 - r, -h / 2); s.quadraticCurveTo(w / 2, -h / 2, w / 2, -h / 2 + r); s.lineTo(w / 2, h / 2 - r); s.quadraticCurveTo(w / 2, h / 2, w / 2 - r, h / 2); s.lineTo(-w / 2 + r, h / 2); s.quadraticCurveTo(-w / 2, h / 2, -w / 2, h / 2 - r); s.lineTo(-w / 2, -h / 2 + r); s.quadraticCurveTo(-w / 2, -h / 2, -w / 2 + r, -h / 2); return s; })();
const cardG = new THREE.ShapeGeometry(cardShape, 6); { const p = cardG.attributes.position, u = cardG.attributes.uv; for (let i = 0; i < p.count; i++) u.setXY(i, p.getX(i) / .69 + .5, p.getY(i) + .5); }
export function card(face, size = 1) {
  const g = new THREE.Group(); const f = new THREE.Mesh(cardG, M({ map: TEX[face], roughness: .45, emissive: "#ffffff", emissiveMap: TEX[face], emissiveIntensity: .18 })); f.position.z = .006; const b = new THREE.Mesh(cardG, M({ map: TEX.toj, roughness: .45 })); b.rotation.y = Math.PI; b.position.z = -.006;
  f.castShadow = b.castShadow = true; g.add(f, b); g.scale.setScalar(size); return g;
}
function fan(faces, size = .5) { const g = new THREE.Group(), n = faces.length; faces.forEach((c, i) => { const k = card(c, size), a = (i - (n - 1) / 2) * -.24; const p = new THREE.Group(); k.position.y = size * .62; p.add(k); p.rotation.z = a; p.position.z = i * .014; g.add(p); }); return g; }

// ---------- naqshlar ----------
const star = (g, x, y, r1, r2, n, rot = 0) => { g.beginPath(); for (let i = 0; i < n * 2; i++) { const a = rot + i * Math.PI / n, r = i % 2 ? r2 : r1; g.lineTo(x + Math.cos(a) * r, y + Math.sin(a) * r); } g.closePath(); };
const tile = (bg, c1, c2, c3) => cv(256, 256, (g) => { g.fillStyle = bg; g.fillRect(0, 0, 256, 256); g.lineWidth = 6; for (const [x, y] of [[0, 0], [256, 0], [0, 256], [256, 256], [128, 128]]) { star(g, x, y, 92, 52, 8, Math.PI / 8); g.fillStyle = c1; g.fill(); g.strokeStyle = c2; g.stroke(); star(g, x, y, 46, 22, 8); g.fillStyle = c2; g.fill(); g.beginPath(); g.arc(x, y, 11, 0, 7); g.fillStyle = c3; g.fill(); } for (const [x, y] of [[128, 0], [0, 128], [256, 128], [128, 256]]) { star(g, x, y, 30, 15, 4, Math.PI / 4); g.fillStyle = c3; g.fill(); } });
const ground = () => cv(1024, 1024, (g) => { g.fillStyle = "#e2b978"; g.fillRect(0, 0, 1024, 1024); for (let y = 0; y < 8; y++) for (let x = -1; x < 8; x++) { const o = y % 2 ? 64 : 0, k = rnd(x * 7 + y * 31 + 5); g.fillStyle = `hsl(${33 + k * 7},${56 + k * 12}%,${67 + k * 8}%)`; g.fillRect(x * 128 + o + 3, y * 128 + 3, 122, 122); g.fillStyle = "#ffffff18"; g.fillRect(x * 128 + o + 3, y * 128 + 3, 122, 8); g.fillStyle = "#7a4a1520"; g.fillRect(x * 128 + o + 3, y * 128 + 115, 122, 10); } });
const carpet = () => cv(1024, 1024, (g) => { const c = 512; const ring = (r, f) => { g.beginPath(); g.arc(c, c, r, 0, 7); g.fillStyle = f; g.fill(); }; ring(512, "#6d0f22"); ring(496, "#f3c04a"); ring(484, "#a3152f"); for (let i = 0; i < 40; i++) { const a = i / 40 * Math.PI * 2; star(g, c + Math.cos(a) * 446, c + Math.sin(a) * 446, 27, 12, 4, a); g.fillStyle = i % 2 ? "#ffd76a" : "#fff3d6"; g.fill(); } ring(408, "#f3c04a"); ring(398, "#17346f"); for (let i = 0; i < 16; i++) { const a = i / 16 * Math.PI * 2; star(g, c + Math.cos(a) * 322, c + Math.sin(a) * 322, 58, 27, 8, a); g.fillStyle = "#1fa7a7"; g.fill(); g.lineWidth = 6; g.strokeStyle = "#ffd76a"; g.stroke(); star(g, c + Math.cos(a) * 322, c + Math.sin(a) * 322, 24, 11, 8); g.fillStyle = "#fff3d6"; g.fill(); } ring(238, "#f3c04a"); ring(228, "#a3152f"); });
const stripes = (a, b, c, n = 9) => cv(512, 256, (g, w, h) => { g.fillStyle = a; g.fillRect(0, 0, w, h); const s = w / n; for (let i = 0; i < n; i++) { g.fillStyle = b; g.fillRect(i * s, 0, s * .3, h); g.fillStyle = c; g.fillRect(i * s + s * .42, 0, s * .08, h); g.fillRect(i * s + s * .8, 0, s * .06, h); } });
const ikat = (a, b, c) => cv(512, 512, (g, w, h) => { g.fillStyle = a; g.fillRect(0, 0, w, h); for (let x = 0; x < 4; x++) for (let y = 0; y < 3; y++) { const X = x * 128 + 64, Y = y * 170 + 85; for (const [r, f] of [[74, b], [50, c], [26, a]]) { g.beginPath(); for (let i = 0; i <= 24; i++) { const k = i / 24, yy = Y - r * 1.1 + k * r * 2.2, ww = Math.sin(k * Math.PI) * r * .72 * (i % 2 ? .82 : 1.08); g.lineTo(X + ww, yy); } for (let i = 24; i >= 0; i--) { const k = i / 24, yy = Y - r * 1.1 + k * r * 2.2, ww = Math.sin(k * Math.PI) * r * .72 * (i % 2 ? .82 : 1.08); g.lineTo(X - ww, yy); } g.closePath(); g.fillStyle = f; g.fill(); } } });
const doppi = (bg, fg) => cv(256, 128, (g, w, h) => { g.fillStyle = bg; g.fillRect(0, 0, w, h); g.strokeStyle = fg; g.fillStyle = fg; g.lineWidth = 5; for (let i = 0; i < 4; i++) { const x = i * 64 + 32; g.beginPath(); g.moveTo(x - 15, 96); g.bezierCurveTo(x - 22, 40, x + 22, 34, x + 13, 62); g.bezierCurveTo(x + 8, 76, x - 4, 70, x + 1, 58); g.stroke(); g.beginPath(); g.arc(x - 15, 96, 6, 0, 7); g.fill(); } g.fillRect(0, 110, w, 8); });

// ---------- dunyo ----------
export function world(scene) {
  const W = { flags: [], bunt: [] };
  const sky = new THREE.Mesh(new THREE.SphereGeometry(120, 32, 20), new THREE.MeshBasicMaterial({ side: THREE.BackSide, fog: false, map: tex(cv(1024, 512, (g) => { const a = g.createLinearGradient(0, 0, 0, 512); a.addColorStop(0, "#1f6fe0"); a.addColorStop(.3, "#46a5f5"); a.addColorStop(.5, "#b9e6ff"); a.addColorStop(1, "#d8f1ff"); g.fillStyle = a; g.fillRect(0, 0, 1024, 512); for (let i = 0; i < 15; i++) { const x = rnd(i) * 1024, y = 105 + rnd(i + 40) * 105, s = 15 + rnd(i + 9) * 26; g.fillStyle = "#ffffffee"; for (let k = 0; k < 6; k++) { g.beginPath(); g.ellipse(x + (k - 2.5) * s * .75, y - Math.sin(k / 5 * Math.PI) * s * .6, s * .8, s * .6, 0, 0, 7); g.fill(); } } })) })); scene.add(sky); W.sky = sky;
  const gr = mesh(new THREE.CircleGeometry(60, 48), M({ map: tex(ground(), [14, 14]), roughness: .9 })); gr.rotation.x = -Math.PI / 2; scene.add(gr);
  const gil = mesh(new THREE.CircleGeometry(5.4, 64), M({ map: tex(carpet()), roughness: .95 }), 0, .02, 0); gil.rotation.x = -Math.PI / 2; scene.add(gil);
  // me'morlik
  const T1 = tex(tile("#0f5fa8", "#19a6b8", "#f7d06a", "#ffffff"), [.32, .32]), T2 = tex(tile("#127c93", "#1f56b0", "#ffe29a", "#ffffff"), [.32, .32]), sand = M({ color: "#e8b877", roughness: .85 }), gold = M({ color: "#f7c23c", roughness: .35, metalness: .35 });
  const arch = (s, w, h, r) => { s.moveTo(-w / 2, 0); s.lineTo(-w / 2, h * .55); s.quadraticCurveTo(-w / 2, h * .86, 0, h); s.quadraticCurveTo(w / 2, h * .86, w / 2, h * .55); s.lineTo(w / 2, 0); s.closePath(); return s; };
  const dome = (r, c) => { const pts = []; for (let i = 0; i <= 26; i++) { const k = i / 26, a = k * Math.PI / 2; pts.push(new THREE.Vector2(Math.max(.001, Math.cos(a) * r * (1 + .16 * Math.sin(k * Math.PI))), Math.pow(k, .9) * r * 1.35)); } const g = new THREE.LatheGeometry(pts, 96), p = g.attributes.position; for (let i = 0; i < p.count; i++) { const a = Math.atan2(p.getZ(i), p.getX(i)), q = 1 + .045 * Math.abs(Math.sin(a * 14)); p.setX(i, p.getX(i) * q); p.setZ(i, p.getZ(i) * q); } g.computeVertexNormals(); const o = new THREE.Group(); o.add(mesh(g, M({ color: c, roughness: .35 }))); o.add(mesh(new THREE.SphereGeometry(r * .09, 12, 10), gold, 0, r * 1.42, 0), mesh(new THREE.ConeGeometry(r * .05, r * .4, 10), gold, 0, r * 1.62, 0)); return o; };
  const madrasa = (x, z, ry, k, t) => {
    const g = new THREE.Group(), s = new THREE.Shape(); s.moveTo(-5, 0); s.lineTo(-5, 10); s.lineTo(5, 10); s.lineTo(5, 0); s.closePath(); s.holes.push(arch(new THREE.Path(), 6.4, 8.6));
    const f = mesh(new THREE.ExtrudeGeometry(s, { depth: 1.6, bevelEnabled: false }), M({ map: t, roughness: .5 }), 0, 0, -1.6); g.add(f);
    const s2 = arch(new THREE.Shape(), 7.1, 9.1); s2.holes.push(arch(new THREE.Path(), 6.4, 8.6)); g.add(mesh(new THREE.ExtrudeGeometry(s2, { depth: .18, bevelEnabled: false }), gold, 0, 0, .02));
    const s3 = arch(new THREE.Shape(), 6.4, 8.6); g.add(mesh(new THREE.ShapeGeometry(s3, 16), M({ map: tex(tile("#0b3f7c", "#0f6c9c", "#e8b84c", "#bfefff"), [.5, .5]), roughness: .6 }), 0, 0, -1.4)); g.add(mesh(new THREE.ExtrudeGeometry(arch(new THREE.Shape(), 2.3, 4), { depth: .2, bevelEnabled: false }), M({ color: "#7a4518" }), 0, 0, -1.4));
    for (const q of [-1, 1]) { g.add(mesh(new THREE.BoxGeometry(6, 6, 1.4), sand, q * 8, 3, -1)); for (let i = 0; i < 2; i++) { g.add(mesh(new THREE.ExtrudeGeometry(arch(new THREE.Shape(), 2, 4), { depth: .1, bevelEnabled: false }), M({ map: t }), q * (6.6 + i * 2.8), .5, -.28)); } g.add(mesh(new THREE.BoxGeometry(6.3, .5, 1.7), M({ map: t }), q * 8, 6.1, -1)); const mi = mesh(new THREE.CylinderGeometry(.62, .85, 12, 20), M({ map: t }), q * 11.8, 6, -1); g.add(mi, mesh(new THREE.CylinderGeometry(.95, .6, .7, 20), gold, q * 11.8, 12.2, -1)); const d = dome(.75, "#12a4b4"); d.position.set(q * 11.8, 12.5, -1); g.add(d); const D = dome(2.3, "#18b0bf"); D.position.set(q * 7.6, 7.6, -4.6); g.add(mesh(new THREE.CylinderGeometry(2.1, 2.1, 2.6, 24), M({ map: t }), q * 7.6, 6.3, -4.6), D); }
    g.position.set(x, 0, z); g.rotation.y = ry; g.scale.setScalar(k); scene.add(g); return g;
  };
  W.arch = [madrasa(0, -21, 0, 1.12, T1), madrasa(-23, -6, Math.PI / 2 * .9, 1, T2), madrasa(23, -6, -Math.PI / 2 * .9, 1, T2), madrasa(0, 25, Math.PI, 1.05, T1)];
  // daraxtlar
  for (let i = 0; i < 12; i++) { const a = i / 12 * Math.PI * 2 + .27, r = 16.5; const x = Math.sin(a) * r, z = Math.cos(a) * r; const g = new THREE.Group(); g.add(mesh(new THREE.CylinderGeometry(.18, .28, 2.6, 8), M({ color: "#7b4a22" }), 0, 1.3, 0)); for (let k = 0; k < 5; k++) g.add(mesh(new THREE.IcosahedronGeometry(1.05 + rnd(i * 5 + k) * .35, 2), M({ color: k % 2 ? "#3fae4a" : "#56c257", roughness: .9 }), Math.sin(k * 1.3) * .8, 3.1 + (k % 3) * .6, Math.cos(k * 1.3) * .8)); g.position.set(x, 0, z); scene.add(g); (W.trees ||= []).push(g); }
  // viloyat bayroqlari
  IDS.forEach((id, i) => {
    const a = (i + .5) / 14 * Math.PI * 2, r = 9.4, g = new THREE.Group();
    g.add(mesh(new THREE.CylinderGeometry(.07, .09, 5.4, 10), gold, 0, 2.7, 0), mesh(new THREE.SphereGeometry(.2, 14, 10), gold, 0, 5.5, 0), mesh(new THREE.CylinderGeometry(.04, .04, 1.9, 8).rotateZ(Math.PI / 2), gold, 0, 5.05, .1));
    const geo = new THREE.PlaneGeometry(1.75, 2.9, 10, 14); const c = R[id][0];
    const m = mesh(geo, M({ side: THREE.DoubleSide, map: tex(cv(350, 580, (x) => { x.fillStyle = c; x.fillRect(0, 0, 350, 580); x.fillStyle = "#ffffff22"; x.fillRect(0, 0, 350, 580); const q = x.createLinearGradient(0, 0, 0, 580); q.addColorStop(0, c); q.addColorStop(1, shade(c, .6)); x.fillStyle = q; x.fillRect(14, 14, 322, 552); x.lineWidth = 7; x.strokeStyle = "#ffdf86"; x.strokeRect(20, 20, 310, 540); x.drawImage(IMG["em_" + id], 50, 60, 250, 250); let s = 54; const nm = R[id][1].split(" "); x.textAlign = "center"; x.lineJoin = "round"; nm.forEach((w, k) => { s = 60; do { x.font = `900 ${--s}px Montserrat`; } while (x.measureText(w).width > 290); x.strokeStyle = "#0009"; x.lineWidth = 10; x.strokeText(w, 175, 405 + k * 66); x.fillStyle = "#fff"; x.fillText(w, 175, 405 + k * 66); }); })) }), 0, 3.6, .14);
    g.add(m); g.position.set(Math.sin(a) * r, 0, Math.cos(a) * r); g.rotation.y = a + Math.PI; scene.add(g); W.flags.push({ m, base: geo.attributes.position.array.slice(), i, g, a });
  });
  // bayroqchali iplar
  const cols = ["#ffcf3f", "#ea3c53", "#22b6c8", "#ffffff", "#3bbf5c"]; const tri = new THREE.Shape(); tri.moveTo(-.2, 0); tri.lineTo(.2, 0); tri.lineTo(0, -.46); const tg = new THREE.ShapeGeometry(tri);
  for (let i = 0; i < 14; i++) { const p = W.flags[i].g.position, q = W.flags[(i + 1) % 14].g.position; for (let k = 1; k < 9; k++) { const u = k / 9; const b = new THREE.Mesh(tg, M({ color: cols[(i + k) % 5], side: THREE.DoubleSide })); b.position.set(lerp(p.x, q.x, u), 5.35 - Math.sin(u * Math.PI) * .7, lerp(p.z, q.z, u)); b.rotation.y = Math.atan2(p.x + q.x, p.z + q.z); scene.add(b); W.bunt.push([b, i + k]); } }
  // stol
  const st = new THREE.Group(); st.add(mesh(new THREE.CylinderGeometry(1.95, 1.95, .16, 56), M({ color: "#8a4a1c", roughness: .4 }), 0, .92, 0), mesh(new THREE.TorusGeometry(1.95, .09, 12, 64).rotateX(Math.PI / 2), gold, 0, .97, 0), mesh(new THREE.CylinderGeometry(1.8, 1.8, .04, 56), M({ color: "#0c7f6b", roughness: .95 }), 0, 1.0, 0), mesh(new THREE.CylinderGeometry(.35, .75, .9, 20), M({ color: "#6d3712" }), 0, .45, 0)); { const rg = mesh(new THREE.RingGeometry(1.28, 1.34, 64), M({ color: "#ffd768" }), 0, 1.025, 0); rg.rotation.x = -Math.PI / 2; const s8 = mesh(new THREE.CircleGeometry(.62, 48), M({ map: tex(cv(256, 256, (g) => { g.fillStyle = "#0c7f6b"; g.fillRect(0, 0, 256, 256); star(g, 128, 128, 120, 66, 8); g.fillStyle = "#0a6b5a"; g.fill(); g.lineWidth = 6; g.strokeStyle = "#ffd768"; g.stroke(); })) }), 0, 1.024, 0); s8.rotation.x = -Math.PI / 2; st.add(rg, s8); } scene.add(st); W.table = st;
  W.tick = (t) => { for (const f of W.flags) { const p = f.m.geometry.attributes.position; for (let i = 0; i < p.count; i++) { const x = f.base[i * 3], y = f.base[i * 3 + 1], k = (1.45 - y) / 2.9; p.setZ(i, Math.sin(t * 3.4 + f.i + y * 2.1 + x) * .13 * k); } p.needsUpdate = true; f.m.geometry.computeVertexNormals(); } for (const [b, i] of W.bunt) b.rotation.x = Math.sin(t * 4 + i) * .28; };
  return W;
}

// ---------- qahramon ----------
const SKIN = ["#f0b98d", "#e3a474", "#d8955f", "#f4c79f"];
export function man(i, id, o = {}) {
  const c = R[id][0], g = new THREE.Group(), body = new THREE.Group(); g.add(body); const skin = M({ color: SKIN[(o.skin ?? i) % 4], roughness: .55 }), dark = M({ color: "#22160f", roughness: .5 });
  const cloth = tex(o.girl ? ikat(c, "#fff4dc", shade(c, .45)) : i % 3 === 1 ? ikat(shade(c, .8), "#ffe9b8", shade(c, .4)) : stripes(c, shade(c, .55), "#ffe7a6"), o.girl ? [1.5, 1] : [2, 1]);
  const rob = M({ map: cloth, roughness: .75 });
  // etiklar
  for (const q of [-1, 1]) { const b = mesh(new RoundedBoxGeometry(.3, .26, .46, 4, .11), dark, q * .21, .13, .06); g.add(b); }
  // chopon
  const prof = (o.girl ? [[.02, .14], [.56, .14], [.58, .2], [.44, .62], [.36, .92], [.4, 1.16], [.36, 1.34], [.2, 1.44], [.02, 1.46]] : [[.02, .18], [.5, .18], [.53, .25], [.5, .6], [.47, .86], [.5, 1.12], [.44, 1.32], [.22, 1.45], [.02, 1.46]]).map((p) => new THREE.Vector2(...p));
  body.add(mesh(new THREE.LatheGeometry(new THREE.SplineCurve(prof).getPoints(40), 40), rob));
  if (!o.girl) { const l = mesh(new THREE.TorusGeometry(.485, .062, 12, 40).rotateX(Math.PI / 2), M({ color: o.belt || "#fff1cf" }), 0, .8, 0); l.scale.y = 1.6; body.add(l, mesh(new RoundedBoxGeometry(.16, .16, .1, 4, .04), M({ color: o.belt || "#fff1cf" }), .05, .8, .5)); for (const q of [-1, 1]) { const f = mesh(new RoundedBoxGeometry(.09, .3, .05, 3, .02), M({ color: o.belt || "#fff1cf" }), .05 + q * .06, .62, .5); f.rotation.z = q * .25; body.add(f); }
    const v = mesh(new THREE.ConeGeometry(.17, .42, 3), M({ color: "#fffaf0" }), 0, 1.2, .38); v.rotation.set(-.22, Math.PI, Math.PI); v.scale.z = .35; body.add(v); }
  // qo'llar
  const arm = (q) => { const s = new THREE.Group(); s.position.set(q * .42, 1.26, 0); const up = mesh(new THREE.CapsuleGeometry(.135, .3, 6, 14), rob, 0, -.2, 0); s.add(up); const e = new THREE.Group(); e.position.y = -.42; s.add(e); e.add(mesh(new THREE.CapsuleGeometry(.12, .2, 6, 14), rob, 0, -.14, 0), mesh(new THREE.TorusGeometry(.115, .035, 8, 20).rotateX(Math.PI / 2), M({ color: "#ffd768", roughness: .4 }), 0, -.29, 0)); const h = new THREE.Group(); h.position.y = -.42; e.add(h); h.add(mesh(new THREE.SphereGeometry(.145, 18, 14), skin)); const th = mesh(new THREE.CapsuleGeometry(.05, .09, 4, 8), skin, -q * .11, .02, .07); th.rotation.z = q * .7; h.add(th); for (let k = 0; k < 4; k++) h.add(mesh(new THREE.CapsuleGeometry(.042, .06, 4, 8), skin, (k - 1.5) * .068, -.09, .075)); body.add(s); return { s, e, h }; };
  const L = arm(1), Rr = arm(-1);
  // bosh
  const H = new THREE.Group(); H.position.y = 1.86; body.add(H); const hd = mesh(new THREE.SphereGeometry(.5, 40, 30), skin); hd.scale.set(1.02, .98, .93); H.add(hd); const jaw = mesh(new THREE.SphereGeometry(.36, 30, 20), skin, 0, -.22, .06); jaw.scale.set(1.05, .82, 1); H.add(jaw);
  for (const q of [-1, 1]) { const e = mesh(new THREE.SphereGeometry(.12, 16, 12), skin, q * .5, -.04, 0); e.scale.set(.6, 1, .8); H.add(e); const ck = mesh(new THREE.SphereGeometry(.1, 16, 12), M({ color: "#f08a72", transparent: true, opacity: .55 }), q * .29, -.16, .385); ck.scale.set(1, .7, .35); ck.castShadow = false; H.add(ck); }
  const nose = mesh(new THREE.SphereGeometry(.095, 18, 14), skin, 0, -.07, .5); nose.scale.set(1.1, .9, 1); H.add(nose);
  const eyes = [-1, 1].map((q) => { const e = new THREE.Group(); e.position.set(q * .185, .085, .385); const w = mesh(new THREE.SphereGeometry(.135, 24, 18), M({ color: "#ffffff", roughness: .2 })); w.scale.set(.95, 1.15, .62); const p = new THREE.Group(); p.add(mesh(new THREE.SphereGeometry(.07, 18, 14), M({ color: o.eye || "#3b2110", roughness: .15 })), mesh(new THREE.SphereGeometry(.024, 10, 8), new THREE.MeshBasicMaterial({ color: "#fff" }), .022, .032, .055)); p.children[0].scale.z = .5; p.position.z = .063; const lid = mesh(new THREE.SphereGeometry(.146, 24, 14, 0, Math.PI * 2, 0, Math.PI / 2), skin); lid.scale.set(.98, 1.14, .68); e.add(w, p, lid); H.add(e); const br = mesh(new THREE.CapsuleGeometry(.036, .19, 6, 10).rotateZ(Math.PI / 2), M({ color: o.grey ? "#e9e4da" : "#1d120b" }), q * .19, .275, .43); H.add(br); return { e, p, lid, br, q }; });
  const mouthDark = M({ color: "#5a0f14", roughness: .7 }); const mo = new THREE.Group(); mo.position.set(0, -.27, .385); const mm = mesh(new THREE.SphereGeometry(.15, 24, 16), mouthDark); mm.scale.set(1, .6, .3); const te = mesh(new RoundedBoxGeometry(.17, .034, .03, 3, .012), M({ color: "#fff" }), 0, .036, .027), tg2 = mesh(new THREE.SphereGeometry(.07, 14, 10), M({ color: "#f0606c" }), 0, -.05, .025); tg2.scale.set(1.1, .5, .4); mo.add(mm, te, tg2); H.add(mo); const lip = mesh(new THREE.TorusGeometry(.12, .02, 8, 20, Math.PI * .8), dark, 0, -.24, .42); lip.rotation.z = Math.PI * 1.1; H.add(lip);
  const hair = M({ color: o.grey ? "#efeae0" : "#1d120b", roughness: .8 });
  if (!o.girl && o.mus !== 0) for (const q of [-1, 1]) { const m = mesh(new THREE.CapsuleGeometry(.05, .15, 6, 10), hair, q * .1, -.175, .485); m.rotation.z = q * (Math.PI / 2 - .32); H.add(m); }
  if (o.beard) { const b = mesh(new THREE.SphereGeometry(.34, 26, 18, 0, Math.PI * 2, Math.PI * .5, Math.PI * .5), hair, 0, -.28, .1); b.scale.set(1.05, 1.15, .98); H.add(b); mo.position.z += .05; }
  const cap = mesh(new THREE.SphereGeometry(.515, 36, 18, 0, Math.PI * 2, 0, Math.PI * .42), hair, 0, .02, -.035); H.add(cap); cap.rotation.x = -.22;
  if (o.girl) { for (const q of [-1, 1]) { const l = mesh(new THREE.CapsuleGeometry(.075, .34, 6, 12), hair, q * .455, -.04, .16); l.rotation.set(.1, 0, q * .1); H.add(l, mesh(new THREE.SphereGeometry(.055, 14, 10), M({ color: "#ffd768", metalness: .5, roughness: .25 }), q * .5, -.27, .1)); for (let k = 0; k < 3; k++) { const s = mesh(new THREE.CapsuleGeometry(.013, .07, 4, 6), hair, q * (.27 + k * .028), .2 - k * .035, .43 - k * .02); s.rotation.z = -q * (.5 + k * .3); H.add(s); } } const lp = mesh(new THREE.TorusGeometry(.142, .013, 8, 28), M({ color: "#c94a57", roughness: .45 }), 0, 0, .012); lp.scale.y = .62; mo.add(lp); }
  if (o.girl) for (let k = 0; k < 8; k++) { const a = (k - 3.5) * .3; const z = mesh(new THREE.CapsuleGeometry(.038, 1.05, 5, 8), hair, Math.sin(a) * .49, -.6, -Math.cos(a) * .4 - .02); z.rotation.x = .1; H.add(z); H.add(mesh(new THREE.SphereGeometry(.05, 10, 8), M({ color: "#ffd768", metalness: .4, roughness: .3 }), Math.sin(a) * .49, -1.17, -Math.cos(a) * .4 - .08)); }
  const hat = new THREE.Group(); hat.position.set(0, .34, -.03); H.add(hat);
  if (o.hat === "chugurma" || o.hat === "telpak") { const col = o.hat === "telpak" ? "#3a2415" : "#fbf6ea"; const b = mesh(new THREE.SphereGeometry(.5, 24, 16), M({ color: col, roughness: 1 }), 0, .2, 0); b.scale.set(1.12, .78, 1.08); hat.add(b); for (let k = 0; k < 90; k++) { const a = k * 2.399, y = 1 - (k / 89) * 1.55, r = Math.sqrt(1 - Math.min(1, y * y)); hat.add(mesh(new THREE.SphereGeometry(.13, 8, 6), b.material, Math.cos(a) * r * .55, .2 + y * .38, Math.sin(a) * r * .53)); } }
  else { const dc = o.girl ? doppi("#8d1230", "#ffd768") : doppi(o.dop || "#14141c", "#ffffff"); const dt = tex(dc, [2, 1]); const g4 = new THREE.CylinderGeometry(.4, .485, .3, 4, 5).toNonIndexed ? new THREE.CylinderGeometry(.4, .485, .3, 48, 6) : null; const p = g4.attributes.position; for (let k = 0; k < p.count; k++) { const x = p.getX(k), z = p.getZ(k), a = Math.atan2(z, x), sq = 1 / Math.pow(Math.pow(Math.abs(Math.cos(a)), 5) + Math.pow(Math.abs(Math.sin(a)), 5), 1 / 5), m = lerp(1, sq, .32 * (p.getY(k) + .15) / .3 + .12); p.setX(k, x * m * .98); p.setZ(k, z * m * .98); } g4.computeVertexNormals(); const dm = M({ map: dt, roughness: .8 }), top = M({ map: tex(cv(256, 256, (x) => { x.fillStyle = o.girl ? "#8d1230" : o.dop || "#14141c"; x.fillRect(0, 0, 256, 256); x.strokeStyle = o.girl ? "#ffd768" : "#fff"; x.lineWidth = 7; x.beginPath(); x.moveTo(20, 20); x.lineTo(236, 236); x.moveTo(236, 20); x.lineTo(20, 236); x.stroke(); star(x, 128, 128, 60, 26, 4); x.fillStyle = x.strokeStyle; x.fill(); })), roughness: .8 }); hat.add(mesh(g4, [dm, top, top], 0, .12, 0)); }
  hat.rotation.x = -.14;
  // yelpig'ich kartalar (o'ng qo'lda)
  const sets = [["AH", "KH", "QH", "JH", "10H"], ["AS", "KS", "AC", "JC"], ["AD", "QD", "10D", "9H"]]; const F = fan(sets[i % 3], .5); F.position.set(0, -.08, .13); Rr.h.add(F);
  g.traverse((x) => { if (x.isMesh) x.frustumCulled = true; });
  const me = { g, body, H, L, R: Rr, F, eyes, mo, lip, hat, i, id };
  me.pose = (p = {}, t = 0) => {
    const b = Math.sin(t * 5 + i * 1.7); body.position.y = (p.jump || 0) + b * .012; body.scale.set(1 - b * .008 - (p.sq || 0) * .5, 1 + b * .012 + (p.sq || 0), 1 - b * .008 - (p.sq || 0) * .5); body.rotation.set(p.lean || 0, p.tw || 0, p.roll || 0);
    const A = (a, v) => { a.s.rotation.set(v[0], v[1] || 0, v[2] || 0); a.e.rotation.set(v[3] || 0, 0, v[4] || 0); a.h.rotation.set(v[5] || 0, v[6] || 0, v[7] || 0); };
    A(L, p.l || [.12, 0, .22, -.35]); A(Rr, p.r || [-.62, 0, -.18, -1.5, .25, .55]); H.rotation.set((p.hx || 0) + Math.sin(t * 2.3 + i) * .02, p.hy || 0, (p.hz || 0) + Math.sin(t * 1.9 + i * 2) * .025); F.visible = p.cards !== false;
    const bl = Math.abs((t * .9 + i * .37) % 2.6 - 1.3) < .045 ? 1 : 0; const br = p.brow ?? .3; for (const e of eyes) { e.br.rotation.z = -e.q * br; e.br.position.y = .285 - Math.max(0, br) * .05 + (p.up || 0) * .08; e.lid.rotation.x = lerp(-.95, .5, Math.max(bl, p.lid ?? .32)); e.lid.rotation.z = -e.q * br * .7; e.p.position.x = (p.lx || 0) * .05; e.p.position.y = (p.ly || 0) * .05; }
    const m = p.mouth ?? 0; mo.visible = m > .06; mo.scale.set(.75 + m * .45, .35 + m * 1.05, 1); lip.visible = !mo.visible; lip.rotation.z = p.sad ? Math.PI * .1 : Math.PI * 1.1; lip.position.y = p.sad ? -.36 : -.24;
  };
  me.at = (x, z, ry, y = 0, s = 1) => { g.visible = true; g.position.set(x, y, z); g.rotation.y = ry; g.scale.setScalar(s); return me; };
  return me;
}

// ---------- xarita ----------
export async function mapGroup() {
  const d = await (await fetch("ne/m60.json")).json(), G = new THREE.Group(), P = {}, ld = new SVGLoader(); const k = 11 / d.w;
  for (const id of IDS) {
    const sv = ld.parse(`<svg xmlns="http://www.w3.org/2000/svg"><path d="${d.r[id].d}"/></svg>`); const g = new THREE.Group(); const mt = M({ color: R[id][0], roughness: .5 }), sd = M({ color: shade(R[id][0], .5), roughness: .7 });
    let bb = new THREE.Box2(), best = 0; for (const p of sv.paths) for (const s of SVGLoader.createShapes(p)) { const e = new THREE.ExtrudeGeometry(s, { depth: 60, bevelEnabled: true, bevelThickness: 5, bevelSize: 3, bevelSegments: 2, curveSegments: 2 }); e.scale(k, -k, k); e.translate(-5.5, d.h * k / 2, 0); { const ix = e.attributes.position; const a = e.index ? e.index.array : null; if (a) for (let i = 0; i < a.length; i += 3) [a[i], a[i + 1]] = [a[i + 1], a[i]]; else for (let i = 0; i < ix.count; i += 3) for (const at of [e.attributes.position, e.attributes.normal, e.attributes.uv]) for (let q = 0; q < at.itemSize; q++) { const x = at.array[i * at.itemSize + q]; at.array[i * at.itemSize + q] = at.array[(i + 1) * at.itemSize + q]; at.array[(i + 1) * at.itemSize + q] = x; } } e.computeVertexNormals(); g.add(mesh(e, [mt, sd])); const pts = s.getPoints(); const ar = Math.abs(THREE.ShapeUtils.area(pts)); if (ar > best) { best = ar; bb = new THREE.Box2().setFromPoints(pts); } }
    const c = bb.getCenter(new THREE.Vector2()); const at = window.ART.MAP[id]; const x = (at.c[0] * 2 * k) - 5.5, y = d.h * k / 2 - at.c[1] * 2 * k; const fl = new THREE.Group(); const pole = mesh(new THREE.CylinderGeometry(.025, .025, 1, 8).rotateX(Math.PI / 2), M({ color: "#ffe08a" }), 0, 0, .5); const sp = new THREE.Sprite(new THREE.SpriteMaterial({ map: tex(cv(384, 384, (q) => q.drawImage(IMG["em_" + id], 0, 0, 384, 384))), depthTest: true })); sp.scale.setScalar(.82); sp.position.z = 1.15; fl.add(pole, sp); fl.position.set(x, y, .3); g.add(fl); G.add(g); P[id] = { g, mt, fl, sp, x, y };
  }
  G.rotation.x = -Math.PI / 2; return { G, P };
}
