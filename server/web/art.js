// KartaXona bezaklari: logo, maskotlar, stollar, karta orqa tomonlari va belgilar.
// Hammasi shu yerda SVG bilan chizilgan (tashqi rasm yo'q), shuning uchun ilova yengil qoladi.
// Stol va karta orqasi bir marta data-URL qilinadi va CSS fon sifatida keshlanadi.
(() => {
  "use strict";

  const svgUrl = (s) => `url('data:image/svg+xml,${encodeURIComponent(s.replace(/\s+/g, " ")).replace(/'/g, "%27")}')`;
  const R = (n) => Math.round(n * 10) / 10;

  // 8 burchakli yulduz (ikki kvadrat ustma-ust): girih naqshining asosi.
  function star8(cx, cy, r, inner) {
    const k = inner ?? 0.72;
    const pts = [];
    for (let i = 0; i < 16; i++) {
      const a = (Math.PI / 8) * i - Math.PI / 2;
      const rr = i % 2 ? r * k : r;
      pts.push(`${R(cx + rr * Math.cos(a))},${R(cy + rr * Math.sin(a))}`);
    }
    return pts.join(" ");
  }
  // Anor guli: stol chetidagi bezak.
  function blossom(x, y, s, c1, c2, rot) {
    const petals = [0, 72, 144, 216, 288].map((a) => `<ellipse cx="0" cy="${-s * 0.55}" rx="${s * 0.36}" ry="${s * 0.58}" transform="rotate(${a})" fill="${c1}"/>`).join("");
    return `<g transform="translate(${x} ${y}) rotate(${rot || 0})" opacity=".9">${petals}<circle r="${s * 0.32}" fill="${c2}"/><circle r="${s * 0.14}" fill="#f6d68a"/></g>`;
  }

  // Takrorlanadigan "tasodif": bezaklar har safar bir xil joyda chiqadi.
  function rng(seed) {
    let s = seed >>> 0;
    return () => { s = (s * 1664525 + 1013904223) >>> 0; return s / 4294967296; };
  }
  // Markaziy medalyon atrofida bo'sh joy: bezaklar kartalar ustiga tushmasin.
  const farFromCenter = (x, y, r) => (x - 800) ** 2 / 1.25 + (y - 380) ** 2 > r * r;
  function scatter(seed, n, r, fn) {
    const rnd = rng(seed), out = [];
    let guard = 0;
    while (out.length < n && guard++ < n * 30) {
      const x = rnd() * 1600, y = rnd() * 760;
      if (farFromCenter(x, y, r)) out.push(fn(x, y, rnd));
    }
    return out.join("");
  }
  const sparkle = (x, y, s, c, o) => `<path d="M${R(x)} ${R(y - s)} Q${R(x + s * 0.18)} ${R(y - s * 0.18)} ${R(x + s)} ${R(y)} Q${R(x + s * 0.18)} ${R(y + s * 0.18)} ${R(x)} ${R(y + s)} Q${R(x - s * 0.18)} ${R(y + s * 0.18)} ${R(x - s)} ${R(y)} Q${R(x - s * 0.18)} ${R(y - s * 0.18)} ${R(x)} ${R(y - s)}Z" fill="${c}" opacity="${o ?? 0.9}"/>`;
  const leaf = (x, y, s, rot, c1, c2) => `<g transform="translate(${R(x)} ${R(y)}) rotate(${R(rot)})"><path d="M0 0 C${R(s * 0.5)} ${R(-s * 0.45)} ${R(s * 1.3)} ${R(-s * 0.4)} ${R(s * 1.7)} 0 C${R(s * 1.3)} ${R(s * 0.4)} ${R(s * 0.5)} ${R(s * 0.45)} 0 0Z" fill="${c1}"/><path d="M${R(s * 0.1)} 0 L${R(s * 1.55)} 0" stroke="${c2}" stroke-width="${R(s * 0.07)}" opacity=".7"/></g>`;
  // Qatlamli gul: tashqi va ichki gulbarglar, nurli o'rta.
  function bloom(x, y, s, p, rot) {
    const pet = (n, len, w, c, off) => Array.from({ length: n }, (_, i) => `<ellipse cx="0" cy="${R(-len)}" rx="${R(w)}" ry="${R(len)}" transform="rotate(${R((360 / n) * i + off)})" fill="${c}"/>`).join("");
    return `<g transform="translate(${R(x)} ${R(y)}) rotate(${R(rot)})">
      ${pet(8, s * 0.62, s * 0.3, p.flower[1], 0)}${pet(8, s * 0.48, s * 0.24, p.flower[0], 22.5)}${pet(6, s * 0.3, s * 0.16, p.flower[2], 0)}
      <circle r="${R(s * 0.2)}" fill="url(#pollen)"/></g>`;
  }
  function pomegranate(x, y, s, rot, open) {
    const seeds = open ? Array.from({ length: 14 }, (_, i) => { const a = i * 2.4, rr = s * 0.12 + (i % 4) * s * 0.07; return `<ellipse cx="${R(Math.cos(a) * rr)}" cy="${R(Math.sin(a) * rr + s * 0.05)}" rx="${R(s * 0.06)}" ry="${R(s * 0.08)}" fill="url(#seed)"/>`; }).join("") : "";
    return `<g transform="translate(${R(x)} ${R(y)}) rotate(${R(rot)})">
      ${leaf(-s * 0.2, -s * 0.85, s * 0.55, -150, "#3f8f3a", "#1f5a1f")}${leaf(s * 0.15, -s * 0.85, s * 0.5, -30, "#4fa344", "#1f5a1f")}
      <circle r="${R(s * 0.62)}" fill="url(#fruit)"/>
      <path d="M${R(-s * 0.18)} ${R(-s * 0.56)} L${R(-s * 0.2)} ${R(-s * 0.78)} L${R(-s * 0.07)} ${R(-s * 0.66)} L0 ${R(-s * 0.82)} L${R(s * 0.07)} ${R(-s * 0.66)} L${R(s * 0.2)} ${R(-s * 0.78)} L${R(s * 0.18)} ${R(-s * 0.56)}Z" fill="#8e1b22"/>
      ${open ? `<path d="M${R(-s * 0.4)} ${R(-s * 0.1)} Q0 ${R(-s * 0.36)} ${R(s * 0.42)} ${R(-s * 0.06)} Q${R(s * 0.3)} ${R(s * 0.46)} 0 ${R(s * 0.48)} Q${R(-s * 0.34)} ${R(s * 0.4)} ${R(-s * 0.4)} ${R(-s * 0.1)}Z" fill="#fde7c8"/>${seeds}` : ""}
      <ellipse cx="${R(-s * 0.24)}" cy="${R(-s * 0.26)}" rx="${R(s * 0.14)}" ry="${R(s * 0.08)}" transform="rotate(-35)" fill="#fff" opacity=".45"/></g>`;
  }

  // ---------- stollar ----------
  // Har stolning o'z naqshi bor. 0 (firuza) hammaga tekin, qolganlari do'kon uchun.
  // felt: movut, ring: gardish, disk: medalyon, gold: zarhal, flower: [o'rta, tashqi, ichki] gul ranglari.
  const TABLES = [
    { id: "firuza", motif: "flowers", felt: ["#3fd0c4", "#14929a", "#064b55"], ring: ["#8a5a2b", "#3a200c"], disk: ["#fff1cf", "#e2c28a"], emblem: "#0e5a63", gold: "#ffcf5c", flower: ["#ff7a59", "#c8323b", "#ffd36b"] },
    { id: "zumrad", motif: "botanic", felt: ["#4fe08a", "#16a457", "#06502a"], ring: ["#7a5a1c", "#2e1f06"], disk: ["#f6f0d2", "#d6c98e"], emblem: "#0f5a32", gold: "#ffd65c", flower: ["#fff4c4", "#ffffff", "#ffd65c"] },
    { id: "anor", motif: "pomegranate", felt: ["#ff5a6e", "#c21d3b", "#5c0618"], ring: ["#5a2a10", "#220c03"], disk: ["#fff0d6", "#ecc690"], emblem: "#8e1b2e", gold: "#ffd36b", flower: ["#ffb84a", "#ff7a3a", "#fff"] },
    { id: "tun", motif: "night", felt: ["#4d7cff", "#2140b8", "#0a1450"], ring: ["#2a3566", "#0d1230"], disk: ["#eef2ff", "#b9c6f0"], emblem: "#1c2a7a", gold: "#ffd98a", flower: ["#ffe9a8", "#ffffff", "#ffd98a"] },
    { id: "yongoq", motif: "inlay", felt: ["#c98a4e", "#8a5226", "#3e2008"], ring: ["#2c1a0b", "#120a03"], disk: ["#fbe8c0", "#dcb57a"], emblem: "#6a3a14", gold: "#ffd06a", flower: ["#2fb5a8", "#ffd06a", "#fff"] },
    { id: "qum", motif: "dunes", felt: ["#ffd98a", "#f0a948", "#a35a1a"], ring: ["#7a3a10", "#3a1804"], disk: ["#fffaf0", "#f3dcb0"], emblem: "#0e7f96", gold: "#0e7f96", flower: ["#19b7c9", "#ffffff", "#ffd06a"] },
    { id: "binafsha", motif: "ikat", felt: ["#c07bff", "#7a2fd6", "#2e0c66"], ring: ["#3d1a5c", "#160624"], disk: ["#fbf0ff", "#e2c6f5"], emblem: "#5a1fa0", gold: "#ffd36b", flower: ["#ff5fa8", "#ffd36b", "#4fd8ff"] },
    { id: "kumush", motif: "marble", felt: ["#f4f6f8", "#c9d2da", "#7d8a96"], ring: ["#56616c", "#20272e"], disk: ["#ffffff", "#dfe5ea"], emblem: "#3a4652", gold: "#c5a45a", flower: ["#9fb3bf", "#ffffff", "#c5a45a"] },
  ];

  // Stol chetidagi bezaklar: har naqsh o'zicha.
  function tableDecor(p) {
    const g = p.gold;
    switch (p.motif) {
      case "flowers": {
        const fl = [[80, 100, 74, 10], [230, 300, 52, 40], [90, 560, 70, 70], [290, 700, 48, 20], [1520, 110, 72, 30], [1380, 290, 50, 5], [1510, 560, 74, 60], [1310, 700, 50, 15], [450, 60, 40, 25], [1150, 60, 40, 50]];
        const leaves = fl.map(([x, y, s, r]) => leaf(x, y, s * 0.9, r + 120, "#1f7a4a", "#0b3f24") + leaf(x, y, s * 0.8, r - 60, "#2a9a5a", "#0b3f24")).join("");
        return leaves + fl.map(([x, y, s, r]) => bloom(x, y, s, p, r)).join("") +
          scatter(11, 34, 420, (x, y, r) => sparkle(x, y, 6 + r() * 9, g, 0.55 + r() * 0.4)) +
          scatter(12, 26, 430, (x, y, r) => `<ellipse cx="${R(x)}" cy="${R(y)}" rx="7" ry="4" transform="rotate(${R(r() * 180)} ${R(x)} ${R(y)})" fill="${p.flower[0]}" opacity=".7"/>`);
      }
      case "botanic": {
        const vine = (d) => `<path d="${d}" fill="none" stroke="${g}" stroke-width="4" stroke-linecap="round" opacity=".75"/>`;
        const vines = ["M0 120 C120 60 200 200 330 140 S520 40 560 0", "M0 620 C140 700 220 560 360 640 S500 760 540 760", "M1600 120 C1480 60 1400 200 1270 140 S1080 40 1040 0", "M1600 620 C1460 700 1380 560 1240 640 S1100 760 1060 760"].map(vine).join("");
        const lv = scatter(21, 70, 400, (x, y, r) => leaf(x, y, 22 + r() * 22, r() * 360, r() > 0.5 ? "#8ef0a8" : "#3ccf74", "#0b4a26"));
        const fl = scatter(22, 18, 420, (x, y, r) => bloom(x, y, 16 + r() * 12, p, r() * 90));
        return vines + lv + fl + scatter(23, 24, 430, (x, y, r) => sparkle(x, y, 5 + r() * 8, g, 0.7));
      }
      case "pomegranate": {
        const fr = [[110, 120, 70, -15, 0], [240, 360, 54, 20, 1], [100, 600, 76, 10, 1], [1490, 120, 70, 15, 1], [1370, 380, 52, -20, 0], [1500, 610, 78, -8, 0], [460, 690, 44, 30, 0], [1140, 690, 44, -30, 1]];
        return scatter(31, 40, 420, (x, y, r) => leaf(x, y, 20 + r() * 18, r() * 360, "#3fa04a", "#14501c")) +
          fr.map(([x, y, s, r, o]) => pomegranate(x, y, s, r, o)).join("") +
          scatter(32, 30, 430, (x, y, r) => `<ellipse cx="${R(x)}" cy="${R(y)}" rx="6" ry="8" fill="url(#seed)" opacity=".9"/>`) +
          scatter(33, 22, 430, (x, y, r) => sparkle(x, y, 6 + r() * 8, g, 0.8));
      }
      case "night": {
        const stars = scatter(41, 150, 360, (x, y, r) => `<circle cx="${R(x)}" cy="${R(y)}" r="${R(0.8 + r() * 2.2)}" fill="#fff" opacity="${R(0.4 + r() * 0.6)}"/>`);
        const big = scatter(42, 20, 400, (x, y, r) => sparkle(x, y, 8 + r() * 12, "#fff6d0", 0.95));
        const moon = `<g transform="translate(170 150)"><circle r="92" fill="url(#moonglow)"/><circle r="62" fill="#fff4c8"/><circle cx="28" cy="-14" r="56" fill="${p.felt[1]}"/></g>`;
        const cons = `<path d="M1300 110 L1380 160 L1460 130 L1520 200 L1450 260 M1380 160 L1400 240" fill="none" stroke="#fff" stroke-opacity=".35" stroke-width="1.6"/>` + [[1300, 110], [1380, 160], [1460, 130], [1520, 200], [1450, 260], [1400, 240]].map(([x, y]) => sparkle(x, y, 9, "#fff", 1)).join("");
        return `<ellipse cx="800" cy="380" rx="1100" ry="160" transform="rotate(-18 800 380)" fill="url(#milky)"/>` + stars + big + moon + cons;
      }
      case "inlay": {
        const band = (y) => Array.from({ length: 34 }, (_, i) => `<path d="M${i * 48} ${y} l24 -14 l24 14 l-24 14Z" fill="${i % 2 ? "#f3d9a4" : "#5a3010"}" stroke="${g}" stroke-width="1.5"/>`).join("");
        const rose = (x, y) => `<g transform="translate(${x} ${y})"><circle r="70" fill="#5a3010" stroke="${g}" stroke-width="4"/>${Array.from({ length: 12 }, (_, i) => `<path d="M0 -62 L12 -20 L-12 -20Z" fill="${i % 2 ? "#f3d9a4" : "#2fb5a8"}" transform="rotate(${i * 30})"/>`).join("")}<circle r="20" fill="${g}"/><polygon points="${star8(0, 0, 14, 0.5)}" fill="#5a3010"/></g>`;
        return `<rect width="1600" height="760" filter="url(#grain)" opacity=".55"/>` + band(24) + band(736) + rose(150, 170) + rose(1450, 170) + rose(150, 590) + rose(1450, 590);
      }
      case "dunes": {
        const dune = (y, c, o) => `<path d="M0 ${y} C200 ${y - 60} 380 ${y + 40} 600 ${y - 10} S1000 ${y - 70} 1200 ${y} S1500 ${y + 30} 1600 ${y - 20} L1600 760 L0 760Z" fill="${c}" opacity="${o}"/>`;
        const sun = `<g transform="translate(1440 140)"><circle r="120" fill="url(#sunglow)"/><circle r="56" fill="#fff3c4"/>${Array.from({ length: 16 }, (_, i) => `<path d="M0 -70 L6 -96 L-6 -96Z" fill="#fff3c4" transform="rotate(${i * 22.5})"/>`).join("")}</g>`;
        const tiles = (x, y) => `<g transform="translate(${x} ${y})">${Array.from({ length: 6 }, (_, i) => `<polygon points="${star8(i * 46, 0, 18, 0.6)}" fill="${i % 2 ? "#19b7c9" : "#0e5e8a"}" stroke="#fff" stroke-width="2"/>`).join("")}</g>`;
        return dune(560, "#c06a20", 0.35) + dune(640, "#8a4410", 0.35) + sun + tiles(60, 60) + tiles(60, 700) + tiles(1310, 700) +
          scatter(51, 30, 420, (x, y, r) => sparkle(x, y, 5 + r() * 7, "#fff8dc", 0.8));
      }
      case "ikat": {
        const col = (x, flip) => Array.from({ length: 8 }, (_, i) => {
          const y = i * 100 + (flip ? 50 : 0), c = p.flower[i % 3];
          return `<g transform="translate(${x} ${y})" filter="url(#soft)"><path d="M0 -46 L44 0 L0 46 L-44 0Z" fill="${c}"/><path d="M0 -28 L26 0 L0 28 L-26 0Z" fill="${p.felt[2]}"/><path d="M0 -12 L11 0 L0 12 L-11 0Z" fill="#fff"/><path d="M-44 0 l-12 -8 l0 16Z M44 0 l12 -8 l0 16Z" fill="${c}"/></g>`;
        }).join("");
        return col(90, false) + col(220, true) + col(1510, false) + col(1380, true) +
          scatter(61, 26, 420, (x, y, r) => sparkle(x, y, 6 + r() * 8, p.gold, 0.85));
      }
      case "marble": {
        const frame = `<rect x="34" y="34" width="1532" height="692" rx="26" fill="none" stroke="${g}" stroke-width="4"/><rect x="50" y="50" width="1500" height="660" rx="18" fill="none" stroke="#56616c" stroke-width="1.5" opacity=".6"/>`;
        const corner = (x, y, r) => `<g transform="translate(${x} ${y}) rotate(${r})"><path d="M0 0 L90 0 A90 90 0 0 1 0 90Z" fill="none" stroke="${g}" stroke-width="3"/><polygon points="${star8(26, 26, 18, 0.5)}" fill="${g}"/></g>`;
        return `<rect width="1600" height="760" filter="url(#marble)" opacity=".9"/>` + frame + corner(50, 50, 0) + corner(1550, 50, 90) + corner(1550, 710, 180) + corner(50, 710, 270);
      }
    }
    return "";
  }

  // Medalyon markazidagi ramz.
  function tableEmblem(p, cx, cy) {
    const e = p.emblem, g = p.gold;
    const base = `<polygon points="${star8(cx, cy, 150, 0.7)}" fill="${e}" stroke="${g}" stroke-width="5"/><polygon points="${star8(cx, cy, 104, 0.7)}" fill="none" stroke="${g}" stroke-width="2.5" opacity=".7"/>`;
    if (p.motif === "pomegranate") return base + `<g transform="translate(0 6)">${pomegranate(cx, cy, 70, 0, 1)}</g>`;
    if (p.motif === "night") return base + `<g transform="translate(${cx} ${cy})"><circle r="52" fill="#fff4c8"/><circle cx="22" cy="-12" r="46" fill="${e}"/>${sparkle(30, 18, 16, "#fff4c8", 1)}</g>`;
    if (p.motif === "flowers" || p.motif === "botanic") return base + bloom(cx, cy, 60, p, 0);
    if (p.motif === "dunes") return base + `<g transform="translate(${cx} ${cy})">${Array.from({ length: 12 }, (_, i) => `<path d="M0 -60 L9 -24 L-9 -24Z" fill="#fff3c4" transform="rotate(${i * 30})"/>`).join("")}<circle r="26" fill="#fff3c4"/></g>`;
    return base + `<circle cx="${cx}" cy="${cy}" r="46" fill="${p.disk[0]}" stroke="${g}" stroke-width="4"/><polygon points="${star8(cx, cy, 34, 0.45)}" fill="${e}"/>`;
  }

  // v: tik ekran uchun (760×1600). Medalyon o'rtada qoladi, chetdagi bezaklar 90° buriladi.
  function tableSvg(p, v) {
    const W = v ? 760 : 1600, H = v ? 1600 : 760, cx = v ? 380 : 800, cy = v ? 760 : 380;
    const band = [];
    for (let i = 0; i < 28; i++) {
      const a = (Math.PI * 2 * i) / 28;
      band.push(`<polygon points="${star8(cx + 268 * Math.cos(a), cy + 268 * Math.sin(a), 15, 0.62)}" fill="${p.gold}" opacity=".9"/>`);
    }
    const studs = [];
    for (let i = 0; i < 40; i++) {
      const a = (Math.PI * 2 * (i + 0.5)) / 40;
      studs.push(`<circle cx="${R(cx + 318 * Math.cos(a))}" cy="${R(cy + 318 * Math.sin(a))}" r="5.5" fill="url(#stud)"/>`);
    }
    const light = p.motif === "marble" || p.motif === "dunes";
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" preserveAspectRatio="xMidYMid slice">
      <defs>
        <radialGradient id="felt" cx="50%" cy="48%" r="78%"><stop offset="0" stop-color="${p.felt[0]}"/><stop offset=".55" stop-color="${p.felt[1]}"/><stop offset="1" stop-color="${p.felt[2]}"/></radialGradient>
        <radialGradient id="spot" cx="50%" cy="46%" r="50%"><stop offset="0" stop-color="#fff" stop-opacity="${light ? 0.25 : 0.32}"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>
        <filter id="noise" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency=".85" numOctaves="2" seed="3"/><feColorMatrix values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 .5 -.18"/></filter>
        <filter id="grain" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency=".003 .09" numOctaves="3" seed="7"/><feColorMatrix values="0 0 0 0 .12  0 0 0 0 .05  0 0 0 0 .01  0 0 0 1.6 -.55"/></filter>
        <filter id="marble" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency=".0035 .006" numOctaves="5" seed="12"/><feColorMatrix values="0 0 0 0 .32  0 0 0 0 .36  0 0 0 0 .42  -2.4 0 0 0 1.25"/><feComponentTransfer><feFuncA type="table" tableValues="0 0 .12 .9 .15 0"/></feComponentTransfer></filter>
        <filter id="soft"><feGaussianBlur stdDeviation="1.6"/></filter>
        <radialGradient id="pollen" cx="40%" cy="35%" r="70%"><stop offset="0" stop-color="#fffbe0"/><stop offset=".6" stop-color="${p.gold}"/><stop offset="1" stop-color="#8a5a10"/></radialGradient>
        <radialGradient id="fruit" cx="38%" cy="32%" r="75%"><stop offset="0" stop-color="#ff8a7a"/><stop offset=".5" stop-color="#e0283c"/><stop offset="1" stop-color="#6e0a18"/></radialGradient>
        <radialGradient id="seed" cx="35%" cy="30%" r="70%"><stop offset="0" stop-color="#ffd0d6"/><stop offset=".5" stop-color="#ff2f55"/><stop offset="1" stop-color="#8e0a24"/></radialGradient>
        <radialGradient id="moonglow"><stop offset=".55" stop-color="#fff4c8" stop-opacity=".5"/><stop offset="1" stop-color="#fff4c8" stop-opacity="0"/></radialGradient>
        <radialGradient id="sunglow"><stop offset=".4" stop-color="#fff3c4" stop-opacity=".7"/><stop offset="1" stop-color="#fff3c4" stop-opacity="0"/></radialGradient>
        <radialGradient id="milky"><stop offset="0" stop-color="#b8c8ff" stop-opacity=".28"/><stop offset="1" stop-color="#b8c8ff" stop-opacity="0"/></radialGradient>
        <radialGradient id="disk" cx="45%" cy="38%" r="72%"><stop offset="0" stop-color="${p.disk[0]}"/><stop offset="1" stop-color="${p.disk[1]}"/></radialGradient>
        <linearGradient id="ring" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${p.ring[0]}"/><stop offset="1" stop-color="${p.ring[1]}"/></linearGradient>
        <linearGradient id="rim" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fff6c8"/><stop offset=".35" stop-color="${p.gold}"/><stop offset=".65" stop-color="#8a5a14"/><stop offset="1" stop-color="${p.gold}"/></linearGradient>
        <radialGradient id="stud" cx="35%" cy="35%" r="70%"><stop offset="0" stop-color="#fffbe0"/><stop offset=".5" stop-color="${p.gold}"/><stop offset="1" stop-color="#5a3a10"/></radialGradient>
        <pattern id="girih" width="60" height="60" patternUnits="userSpaceOnUse"><polygon points="${star8(30, 30, 14, 0.6)}" fill="none" stroke="${p.emblem}" stroke-width="1.4" opacity=".2"/><polygon points="${star8(0, 0, 9, 0.6)} " fill="${p.emblem}" opacity=".1"/></pattern>
        <radialGradient id="vig" cx="50%" cy="50%" r="72%"><stop offset=".6" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity="${light ? 0.18 : 0.3}"/></radialGradient>
      </defs>
      <rect width="${W}" height="${H}" fill="url(#felt)"/>
      <rect width="${W}" height="${H}" filter="url(#noise)" opacity=".5"/>
      <rect width="${W}" height="${H}" fill="url(#spot)"/>
      ${v ? `<g transform="translate(760 0) rotate(90)">${tableDecor(p)}</g>` : tableDecor(p)}
      <circle cx="${cx}" cy="${cy + 14}" r="346" fill="#000" opacity=".3"/>
      <circle cx="${cx}" cy="${cy}" r="338" fill="url(#ring)"/>
      <circle cx="${cx}" cy="${cy}" r="338" fill="none" stroke="url(#rim)" stroke-width="6"/>
      ${studs.join("")}
      <circle cx="${cx}" cy="${cy}" r="300" fill="url(#rim)"/>
      <circle cx="${cx}" cy="${cy}" r="294" fill="url(#disk)"/>
      <circle cx="${cx}" cy="${cy}" r="294" fill="url(#girih)"/>
      <circle cx="${cx}" cy="${cy}" r="244" fill="none" stroke="${p.gold}" stroke-width="2.5" opacity=".75"/>
      ${band.join("")}
      <g opacity=".95">${tableEmblem(p, cx, cy)}</g>
      <ellipse cx="${cx - 90}" cy="${cy - 170}" rx="190" ry="70" transform="rotate(-24 ${cx - 90} ${cy - 170})" fill="#fff" opacity=".12"/>
      <rect width="${W}" height="${H}" fill="url(#vig)"/>
    </svg>`;
  }

  // ---------- karta orqa tomonlari ----------
  // Zarhal ramka, burchak bezaklari, o'rtada medalyon va yaltiroq nur.
  const BACKS = [
    { id: "girih", bg: ["#e0323a", "#7a0c16"], fg: "#ffd36b", kind: "girih" },
    { id: "kok-girih", bg: ["#2f8cff", "#0b2f7a"], fg: "#ffe39a", kind: "rosette" },
    { id: "ikat", bg: ["#e83fa0", "#5c0d4a"], fg: "#ffd36b", kind: "ikat" },
    { id: "atlas", bg: ["#18c2b0", "#05574f"], fg: "#fff1b8", kind: "atlas" },
    { id: "suzani", bg: ["#fff6e2", "#f0d9a8"], fg: "#d62e3a", kind: "suzani" },
    { id: "olmos", bg: ["#7a5cff", "#22127a"], fg: "#ffe39a", kind: "diamond" },
    { id: "yol", bg: ["#3fcf6a", "#0c5a2a"], fg: "#fff1b8", kind: "stripes" },
    { id: "tun", bg: ["#26306e", "#05071c"], fg: "#ffd98a", kind: "stars" },
  ];

  function backPattern(b) {
    const f = b.fg;
    if (b.kind === "girih") return `<pattern id="p" width="36" height="36" patternUnits="userSpaceOnUse"><polygon points="${star8(18, 18, 12, 0.62)}" fill="none" stroke="${f}" stroke-width="1.6"/><polygon points="${star8(0, 0, 6, 0.5)}" fill="${f}"/><polygon points="${star8(36, 0, 6, 0.5)}" fill="${f}"/><polygon points="${star8(0, 36, 6, 0.5)}" fill="${f}"/><polygon points="${star8(36, 36, 6, 0.5)}" fill="${f}"/></pattern>`;
    if (b.kind === "rosette") return `<pattern id="p" width="40" height="40" patternUnits="userSpaceOnUse"><circle cx="20" cy="20" r="13" fill="none" stroke="${f}" stroke-width="1.4"/>${[0, 45, 90, 135].map((a) => `<ellipse cx="20" cy="20" rx="4" ry="13" fill="none" stroke="${f}" stroke-width="1.2" transform="rotate(${a} 20 20)"/>`).join("")}<circle cx="0" cy="0" r="3" fill="${f}"/><circle cx="40" cy="40" r="3" fill="${f}"/><circle cx="40" cy="0" r="3" fill="${f}"/><circle cx="0" cy="40" r="3" fill="${f}"/></pattern>`;
    if (b.kind === "ikat") return `<pattern id="p" width="40" height="44" patternUnits="userSpaceOnUse"><path d="M20 2 L36 22 L20 42 L4 22Z" fill="none" stroke="${f}" stroke-width="3"/><path d="M20 12 L28 22 L20 32 L12 22Z" fill="#4fd8ff" opacity=".9"/><path d="M0 0 L4 0 L0 6Z M40 0 L36 0 L40 6Z" fill="${f}"/></pattern>`;
    if (b.kind === "atlas") return `<pattern id="p" width="30" height="24" patternUnits="userSpaceOnUse"><path d="M0 8 Q7.5 0 15 8 T30 8" fill="none" stroke="${f}" stroke-width="2.2"/><path d="M0 18 Q7.5 10 15 18 T30 18" fill="none" stroke="#ff7a9a" stroke-width="1.6" opacity=".8"/></pattern>`;
    if (b.kind === "suzani") return `<pattern id="p" width="48" height="48" patternUnits="userSpaceOnUse"><circle cx="24" cy="24" r="13" fill="${f}"/><circle cx="24" cy="24" r="8" fill="none" stroke="#fff6e2" stroke-width="2"/><circle cx="24" cy="24" r="3" fill="#1f8a5a"/>${[0, 90, 180, 270].map((a) => `<ellipse cx="24" cy="5" rx="3" ry="5" fill="#1f8a5a" transform="rotate(${a + 45} 24 24)"/>`).join("")}</pattern>`;
    if (b.kind === "diamond") return `<pattern id="p" width="24" height="24" patternUnits="userSpaceOnUse"><path d="M12 0 L24 12 L12 24 L0 12Z" fill="none" stroke="${f}" stroke-width="1.5"/><circle cx="12" cy="12" r="2.4" fill="#7ff0ff"/></pattern>`;
    if (b.kind === "stripes") return `<pattern id="p" width="20" height="20" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="7" height="20" fill="${f}" opacity=".85"/><rect x="10" width="2" height="20" fill="#ffd36b" opacity=".8"/></pattern>`;
    return `<pattern id="p" width="46" height="46" patternUnits="userSpaceOnUse"><polygon points="${star8(12, 12, 6, 0.45)}" fill="${f}"/><polygon points="${star8(34, 32, 4, 0.45)}" fill="#fff" opacity=".8"/><circle cx="36" cy="8" r="1.4" fill="#fff"/><circle cx="8" cy="36" r="1.2" fill="${f}"/></pattern>`;
  }

  function backEmblem(b) {
    const f = b.fg, d = b.bg[1];
    switch (b.kind) {
      case "ikat": return `<path d="M0 -36 L30 0 L0 36 L-30 0Z" fill="${f}"/><path d="M0 -22 L18 0 L0 22 L-18 0Z" fill="#4fd8ff"/><path d="M0 -9 L8 0 L0 9 L-8 0Z" fill="#fff"/>`;
      case "atlas": return `<path d="M0 -34 C22 -34 30 -6 14 10 C2 22 -18 30 -20 12 C-22 -4 -6 -6 -2 4 C0 -10 -18 -16 -18 -24 C-14 -34 -6 -34 0 -34Z" fill="${f}"/><circle cx="4" cy="-14" r="5" fill="#ff7a9a"/>`;
      case "suzani": return `${[0, 45, 90, 135, 180, 225, 270, 315].map((a) => `<ellipse cy="-24" rx="9" ry="14" fill="${f}" transform="rotate(${a})"/>`).join("")}<circle r="16" fill="#1f8a5a"/><circle r="7" fill="#ffd36b"/>`;
      case "diamond": return `<path d="M-30 -10 L-16 -28 L16 -28 L30 -10 L0 32Z" fill="#7ff0ff"/><path d="M-30 -10 L30 -10 M-16 -28 L-8 -10 L0 32 L8 -10 L16 -28" fill="none" stroke="#fff" stroke-width="2" opacity=".9"/><path d="M-16 -28 L-8 -10 L-30 -10Z" fill="#fff" opacity=".5"/>`;
      case "stripes": return `${Array.from({ length: 12 }, (_, i) => `<path d="M0 -36 L6 -18 L-6 -18Z" fill="${f}" transform="rotate(${i * 30})"/>`).join("")}<circle r="16" fill="${f}"/>`;
      case "stars": return `<circle r="28" fill="#fff4c8"/><circle cx="12" cy="-7" r="25" fill="${d}"/>${sparkle(14, 14, 10, "#fff4c8", 1)}`;
      case "rosette": return `${Array.from({ length: 12 }, (_, i) => `<ellipse cy="-20" rx="6" ry="15" fill="${f}" transform="rotate(${i * 30})"/>`).join("")}<circle r="11" fill="${d}" stroke="${f}" stroke-width="3"/>`;
      default: return `<polygon points="${star8(0, 0, 32, 0.62)}" fill="${f}"/><circle r="11" fill="${d}"/><polygon points="${star8(0, 0, 7, 0.5)}" fill="${f}"/>`;
    }
  }

  function backSvg(b) {
    const light = b.kind === "suzani";
    const corner = (x, y, r) => `<g transform="translate(${x} ${y}) rotate(${r})"><path d="M0 0 L34 0 A34 34 0 0 1 0 34Z" fill="url(#gold)" opacity=".95"/><path d="M0 0 L22 0 A22 22 0 0 1 0 22Z" fill="url(#bg)"/><polygon points="${star8(9, 9, 6, 0.5)}" fill="url(#gold)"/></g>`;
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 349">
      <defs><linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="${b.bg[0]}"/><stop offset="1" stop-color="${b.bg[1]}"/></linearGradient>
        <linearGradient id="gold" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fff6c8"/><stop offset=".4" stop-color="#ffd36b"/><stop offset=".7" stop-color="#b07a22"/><stop offset="1" stop-color="#ffe39a"/></linearGradient>
        <radialGradient id="med" cx="40%" cy="35%" r="75%"><stop offset="0" stop-color="${b.bg[0]}"/><stop offset="1" stop-color="${b.bg[1]}"/></radialGradient>
        <radialGradient id="glow" cx="50%" cy="50%" r="50%"><stop offset="0" stop-color="#fff" stop-opacity="${light ? 0.1 : 0.32}"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>
        <linearGradient id="shine" x1="0" y1="0" x2="1" y2="1"><stop offset=".3" stop-color="#fff" stop-opacity="0"/><stop offset=".45" stop-color="#fff" stop-opacity=".28"/><stop offset=".52" stop-color="#fff" stop-opacity="0"/></linearGradient>
        ${backPattern(b)}</defs>
      <rect width="240" height="349" rx="18" fill="#fffdf6"/>
      <rect x="9" y="9" width="222" height="331" rx="12" fill="url(#bg)"/>
      <rect x="9" y="9" width="222" height="331" rx="12" fill="url(#p)" opacity="${light ? 1 : 0.5}"/>
      <rect x="9" y="9" width="222" height="331" rx="12" fill="url(#glow)"/>
      <rect x="17" y="17" width="206" height="315" rx="9" fill="none" stroke="url(#gold)" stroke-width="3.5"/>
      <rect x="24" y="24" width="192" height="301" rx="6" fill="none" stroke="url(#gold)" stroke-width="1.2" opacity=".8"/>
      ${corner(17, 17, 0)}${corner(223, 17, 90)}${corner(223, 332, 180)}${corner(17, 332, 270)}
      <g transform="translate(120 174.5)"><circle r="58" fill="url(#gold)"/><circle r="53" fill="url(#med)"/>
        <circle r="47" fill="none" stroke="url(#gold)" stroke-width="1.5" opacity=".8"/>
        ${Array.from({ length: 16 }, (_, i) => `<circle cy="-62" r="3" fill="url(#gold)" transform="rotate(${i * 22.5})"/>`).join("")}
        ${backEmblem(b)}</g>
      <rect x="9" y="9" width="222" height="331" rx="12" fill="url(#shine)"/>
    </svg>`;
  }

  // ---------- maskotlar (egasi bittasini tanlaydi) ----------
  const MASCOTS = {
    // 1. Tulki: ayyor karta ustasi, quloqlari ortida kartalar yelpig'ichi.
    tulki: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120">
      <defs><linearGradient id="tf" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#f29a3a"/><stop offset="1" stop-color="#b8521a"/></linearGradient></defs>
      <g transform="translate(60 52)"><rect x="-13" y="-46" width="26" height="38" rx="3" fill="#fff8e6" stroke="#5a3a12" stroke-width="2" transform="rotate(-24)"/>
      <rect x="-13" y="-48" width="26" height="38" rx="3" fill="#fff8e6" stroke="#5a3a12" stroke-width="2"/>
      <rect x="-13" y="-46" width="26" height="38" rx="3" fill="#fff8e6" stroke="#5a3a12" stroke-width="2" transform="rotate(24)"/>
      <text x="0" y="-32" text-anchor="middle" font-size="13" fill="#b3261e" font-family="Georgia,serif">♥</text></g>
      <path d="M22 30 L44 52 L30 62Z" fill="url(#tf)" stroke="#4a2408" stroke-width="2.5" stroke-linejoin="round"/>
      <path d="M98 30 L76 52 L90 62Z" fill="url(#tf)" stroke="#4a2408" stroke-width="2.5" stroke-linejoin="round"/>
      <path d="M27 37 L39 50 L32 55Z M93 37 L81 50 L88 55Z" fill="#3a1a06"/>
      <path d="M60 46 C84 46 98 60 100 74 L60 110 L20 74 C22 60 36 46 60 46Z" fill="url(#tf)" stroke="#4a2408" stroke-width="2.5" stroke-linejoin="round"/>
      <path d="M22 76 C34 82 46 84 56 86 L60 110 Z M98 76 C86 82 74 84 64 86 L60 110Z" fill="#fff3dc" stroke="#4a2408" stroke-width="2" stroke-linejoin="round"/>
      <path d="M41 69 Q47 63 53 69 Q47 72 41 69Z M67 69 Q73 63 79 69 Q73 72 67 69Z" fill="#2a1405"/>
      <circle cx="49" cy="68" r="1.6" fill="#fff"/><circle cx="75" cy="68" r="1.6" fill="#fff"/>
      <path d="M54 102 Q60 98 66 102 L60 109Z" fill="#2a1405"/>
    </svg>`,
    // 2. Lochin: Xorazm osmonining burguti, yon ko'rinishda.
    lochin: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120">
      <defs><linearGradient id="lf" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#9a6a3a"/><stop offset="1" stop-color="#4d2e14"/></linearGradient></defs>
      <path d="M30 104 C22 74 30 40 58 26 C78 16 98 26 102 44 C104 52 98 58 90 58 L84 58 C88 74 82 92 70 104Z" fill="url(#lf)" stroke="#2a1606" stroke-width="2.5" stroke-linejoin="round"/>
      <path d="M90 44 C104 42 114 50 112 62 C110 70 104 74 100 76 C102 68 100 62 94 60Z" fill="#f1c24a" stroke="#2a1606" stroke-width="2.5" stroke-linejoin="round"/>
      <path d="M100 76 C104 72 108 68 110 63" fill="none" stroke="#2a1606" stroke-width="2"/>
      <circle cx="80" cy="44" r="8" fill="#f6e2a0" stroke="#2a1606" stroke-width="2"/><circle cx="82" cy="44" r="4" fill="#1a0c03"/><circle cx="83.5" cy="42.5" r="1.3" fill="#fff"/>
      <path d="M72 36 Q82 30 92 38" fill="none" stroke="#2a1606" stroke-width="3" stroke-linecap="round"/>
      <path d="M74 52 C70 64 64 74 56 82" fill="none" stroke="#2a1606" stroke-width="5" stroke-linecap="round" opacity=".75"/>
      <path d="M40 62 Q50 70 46 84 M50 56 Q60 66 58 80 M34 80 Q42 88 40 98" fill="none" stroke="#e9c98f" stroke-width="2.4" stroke-linecap="round" opacity=".8"/>
    </svg>`,
    // 3. Kalta minor: Xiva ramzi, karta shaklidagi nishon ichida.
    minor: `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120">
      <defs><linearGradient id="mb" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#3a9aa8"/><stop offset="1" stop-color="#1b5d6a"/></linearGradient>
        <linearGradient id="mc" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#c8a26a"/><stop offset=".5" stop-color="#f1dcae"/><stop offset="1" stop-color="#a77d47"/></linearGradient></defs>
      <rect x="22" y="8" width="76" height="104" rx="10" fill="#fff6df" stroke="#5a3a12" stroke-width="3"/>
      <path d="M38 100 L44 34 Q60 28 76 34 L82 100Z" fill="url(#mc)" stroke="#5a3a12" stroke-width="2.5" stroke-linejoin="round"/>
      <path d="M43 44 Q60 39 77 44 L77.6 52 Q60 47 42.4 52Z" fill="url(#mb)"/>
      <path d="M41.6 60 Q60 55 78.4 60 L79 67 Q60 62 41 67Z" fill="url(#mb)"/>
      <path d="M40.3 76 Q60 71 79.7 76 L80.3 83 Q60 78 39.7 83Z" fill="url(#mb)"/>
      <path d="M44 34 Q60 22 76 34" fill="#2f7f8c" stroke="#5a3a12" stroke-width="2.5"/>
      <path d="M36 100 L84 100" stroke="#5a3a12" stroke-width="3"/>
      <text x="32" y="26" font-family="Georgia,serif" font-size="14" fill="#b3261e">♦</text><text x="80" y="108" font-family="Georgia,serif" font-size="14" fill="#1a1a1a">♠</text>
    </svg>`,
  };

  // 4. Qalqon: egasining hozirgi bot logosidan (to'q ko'k, oltin, qalqon ichida echki boshi).
  MASCOTS.qalqon = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120">
      <defs><linearGradient id="qg" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffe7a0"/><stop offset=".5" stop-color="#d4a23e"/><stop offset="1" stop-color="#8a5c16"/></linearGradient></defs>
      <path d="M60 8 L104 22 L100 66 C96 90 80 104 60 114 C40 104 24 90 20 66 L16 22Z" fill="#13254a" stroke="url(#qg)" stroke-width="6" stroke-linejoin="round"/>
      <path d="M44 40 C30 30 22 42 30 52 C34 56 40 54 42 50 M76 40 C90 30 98 42 90 52 C86 56 80 54 78 50" fill="none" stroke="url(#qg)" stroke-width="7" stroke-linecap="round"/>
      <path d="M44 42 C50 36 70 36 76 42 C80 52 74 72 66 84 L60 98 L54 84 C46 72 40 52 44 42Z" fill="url(#qg)" stroke="#5a3a10" stroke-width="2"/>
      <path d="M48 56 L55 59 M72 56 L65 59" stroke="#13254a" stroke-width="3.5" stroke-linecap="round"/>
      <path d="M56 80 Q60 84 64 80" fill="none" stroke="#13254a" stroke-width="2.5" stroke-linecap="round"/>
    </svg>`;

  // Dumaloq nishon ko'rinishi (bot logosi uslubida): avatar, stiker va ilova belgisi uchun.
  function logoBadge(mascot) {
    const m = MASCOTS[mascot] ? mascot : "qalqon";
    const inner = MASCOTS[m].replace(/^<svg[^>]*>/, "").replace(/<\/svg>\s*$/, "").replace(/id="(\w+)"/g, `id="bd-$1"`).replace(/url\(#(\w+)\)/g, "url(#bd-$1)");
    const card = (rot, label, red) => `<g transform="rotate(${rot} 160 190)"><rect x="136" y="58" width="48" height="68" rx="5" fill="#fffdf6" stroke="#2a1a0c" stroke-width="2"/>
      <text x="142" y="76" font-family="Georgia,serif" font-weight="700" font-size="15" fill="${red ? "#b3261e" : "#111"}">${label}</text></g>`;
    const suits = [["♠", 52, 168, "#e2b04a"], ["♣", 268, 168, "#e2b04a"], ["♦", 66, 222, "#c8302a"], ["♥", 254, 222, "#c8302a"]]
      .map(([s, x, y, c]) => `<text x="${x}" y="${y}" text-anchor="middle" font-size="22" fill="${c}">${s}</text>`).join("");
    return `<svg class="kx-badge" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 320 320" role="img" aria-label="KartaXona">
      <defs><path id="bd-top" d="M50 160 A110 110 0 0 1 270 160"/><path id="bd-bot" d="M42 160 A118 118 0 0 0 278 160"/>
        <linearGradient id="bd-gold" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffe7a0"/><stop offset="1" stop-color="#b07a22"/></linearGradient></defs>
      <circle cx="160" cy="160" r="156" fill="#fffaf0"/><circle cx="160" cy="160" r="148" fill="#13254a"/>
      <circle cx="160" cy="160" r="141" fill="none" stroke="url(#bd-gold)" stroke-width="3"/>
      <circle cx="160" cy="160" r="96" fill="#8e1f24"/><circle cx="160" cy="160" r="96" fill="none" stroke="url(#bd-gold)" stroke-width="3"/>
      <text font-family="Georgia,serif" font-weight="900" font-size="31" fill="#fffaf0" letter-spacing="2"><textPath href="#bd-top" startOffset="50%" text-anchor="middle">KARTAXONA</textPath></text>
      <text font-family="Georgia,serif" font-weight="700" font-size="22" fill="#fffaf0" letter-spacing="3"><textPath href="#bd-bot" startOffset="50%" text-anchor="middle">BURA · DURAK</textPath></text>
      ${suits}${card(-34, "A", true)}${card(-14, "J", false)}${card(8, "A", false)}${card(30, "K", true)}
      <g transform="translate(112 118) scale(.8)">${inner}</g>
    </svg>`;
  }

  // ---------- logo ----------
  // «KARTAXONA»: hajmli metall harflar, «O» o'rnida maskot medalyoni.
  function logo(mascot) {
    const m = MASCOTS[mascot] ? mascot : "tulki";
    const inner = MASCOTS[m].replace(/^<svg[^>]*>/, "").replace(/<\/svg>\s*$/, "").replace(/id="(\w+)"/g, `id="lg-$1"`).replace(/url\(#(\w+)\)/g, "url(#lg-$1)");
    // textLength: har qanday shriftda ham harflar belgilangan joyga sig'adi.
    const word = (txt, x, len) => `<text x="${x}" y="116" textLength="${len}" lengthAdjust="spacingAndGlyphs" font-family="Georgia,'Times New Roman',serif" font-weight="900" font-size="96"
        fill="url(#lg-metal)" stroke="#2a1708" stroke-width="7" paint-order="stroke" filter="url(#lg-sh)">${txt}</text>
      <text x="${x}" y="116" textLength="${len}" lengthAdjust="spacingAndGlyphs" font-family="Georgia,'Times New Roman',serif" font-weight="900" font-size="96" fill="none" stroke="#fff6d8" stroke-width="1.2" opacity=".55">${txt}</text>`;
    return `<svg class="kx-logo" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 160" role="img" aria-label="KartaXona">
      <defs>
        <linearGradient id="lg-metal" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fbf3dc"/><stop offset=".42" stop-color="#c9bfa6"/><stop offset=".52" stop-color="#7d7360"/><stop offset=".7" stop-color="#bdb196"/><stop offset="1" stop-color="#ece0bd"/></linearGradient>
        <linearGradient id="lg-rim" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#ffe9a8"/><stop offset=".5" stop-color="#c58d2c"/><stop offset="1" stop-color="#6a4210"/></linearGradient>
        <filter id="lg-sh" x="-10%" y="-10%" width="120%" height="140%"><feDropShadow dx="0" dy="5" stdDeviation="3" flood-color="#000" flood-opacity=".7"/></filter>
      </defs>
      ${word("KARTAX", 14, 384)}
      <g transform="translate(462 80)" filter="url(#lg-sh)"><circle r="56" fill="url(#lg-rim)" stroke="#2a1708" stroke-width="5"/><circle r="47" fill="#2a1a0c"/>
        <g transform="translate(-44 -46) scale(.74)">${inner}</g></g>
      ${word("NA", 524, 104)}
    </svg>`;
  }

  // ---------- belgilar (24×24, chiziqli) ----------
  const P = (d) => `<svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${d}</svg>`;
  const ICONS = {
    menu: P(`<path d="M4 7h16M4 12h16M4 17h16"/>`),
    back: P(`<path d="M15 5l-7 7 7 7"/>`),
    close: P(`<path d="M6 6l12 12M18 6L6 18"/>`),
    rules: P(`<path d="M5 4h9a4 4 0 014 4v12H9a4 4 0 01-4-4z"/><path d="M9 9h5M9 13h5"/>`),
    lang: P(`<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18"/>`),
    sound: P(`<path d="M4 10v4h4l5 4V6L8 10z"/><path d="M16 9a4 4 0 010 6M18.5 6.5a8 8 0 010 11"/>`),
    mute: P(`<path d="M4 10v4h4l5 4V6L8 10z"/><path d="M17 10l4 4M21 10l-4 4"/>`),
    trophy: P(`<path d="M8 4h8v5a4 4 0 01-8 0z"/><path d="M8 6H5a3 3 0 003 4M16 6h3a3 3 0 01-3 4M12 13v4M8 20h8M9 17h6"/>`),
    league: P(`<path d="M12 3l2.6 5.4 5.9.8-4.3 4.1 1 5.8L12 16.4 6.8 19.1l1-5.8L3.5 9.2l5.9-.8z"/>`),
    tasks: P(`<rect x="4" y="4" width="16" height="16" rx="3"/><path d="M8 12l3 3 5-6"/>`),
    admin: P(`<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z"/><path d="M9 12l2 2 4-4"/>`),
    user: P(`<circle cx="12" cy="8" r="4"/><path d="M4 21a8 8 0 0116 0"/>`),
    refresh: P(`<path d="M20 11A8 8 0 006 5.3L4 7M4 13a8 8 0 0014 5.7L20 17"/><path d="M4 3v4h4M20 21v-4h-4"/>`),
    plus: P(`<path d="M12 5v14M5 12h14"/>`),
    gift: P(`<rect x="4" y="9" width="16" height="11" rx="1"/><path d="M3 9h18M12 9v11M12 9c-2-4-6-4-6-1s6 1 6 1zm0 0c2-4 6-4 6-1s-6 1-6 1z"/>`),
    key: P(`<circle cx="8" cy="15" r="4"/><path d="M11 12l9-9M17 6l3 3M15 8l2 2"/>`),
    share: P(`<circle cx="6" cy="12" r="2.5"/><circle cx="18" cy="6" r="2.5"/><circle cx="18" cy="18" r="2.5"/><path d="M8.3 10.8l7.4-3.6M8.3 13.2l7.4 3.6"/>`),
    settings: P(`<path d="M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M20 18h0"/><circle cx="16" cy="6" r="2"/><circle cx="10" cy="12" r="2"/><circle cx="18" cy="18" r="2"/>`),
    bot: P(`<rect x="5" y="8" width="14" height="11" rx="3"/><path d="M12 4v4M9 13h0M15 13h0M9 16h6"/>`),
    users: P(`<circle cx="9" cy="8" r="3.5"/><path d="M2.5 20a6.5 6.5 0 0113 0"/><circle cx="17" cy="9" r="2.5"/><path d="M16 14a5 5 0 016 6"/>`),
    wallet: P(`<rect x="3" y="6" width="18" height="13" rx="2"/><path d="M3 10h18M16 14h2"/>`),
    rotate: P(`<rect x="7" y="2" width="10" height="20" rx="2"/><path d="M11 18h2"/>`),
    globe: P(`<circle cx="12" cy="12" r="9"/><path d="M3 12h18"/>`),
    chat: P(`<path d="M4 5h16v11H9l-5 4z"/>`),
  };

  const NAMES = { firuza: "Firuza", zumrad: "Zumrad", anor: "Anor", tun: "Tun", yongoq: "Yong‘oq", qum: "Qum", binafsha: "Binafsha", kumush: "Kumush",
    girih: "Girih", "kok-girih": "Ko‘k girih", ikat: "Ikat", atlas: "Atlas", suzani: "Suzani", olmos: "Olmos", yol: "Yo‘l-yo‘l" };
  const cache = {};
  window.ART = {
    TABLES, BACKS, MASCOTS, ICONS, star8,
    itemName: (id) => NAMES[String(id).split(":")[1]] || id,
    icon: (k) => ICONS[k] || "",
    logo, logoBadge,
    mascot: (k) => MASCOTS[k] || MASCOTS.tulki,
    tableSvg: (id, v) => tableSvg(TABLES.find((x) => x.id === id) || TABLES[0], v),
    backSvg: (id) => backSvg(BACKS.find((x) => x.id === id) || BACKS[0]),
    tableUrl(id, v) { const k = (v ? "v:" : "t:") + id; return cache[k] || (cache[k] = svgUrl(this.tableSvg(id, v))); },
    backUrl(id) { const k = "b:" + id; return cache[k] || (cache[k] = svgUrl(this.backSvg(id))); },
    // Yonboshlab yotgan karta orqasi (chap va o'ng raqiblar uchun).
    backUrlH(id) {
      const k = "h:" + id;
      if (cache[k]) return cache[k];
      const inner = this.backSvg(id).replace(/^<svg[^>]*>/, "").replace(/<\/svg>\s*$/, "");
      return (cache[k] = svgUrl(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 349 240"><g transform="translate(349 0) rotate(90)">${inner}</g></svg>`));
    },
    // Tanlangan stol va karta orqasini CSS o'zgaruvchilariga yozadi (hozir doim standart).
    apply(tableId, backId) {
      const st = document.documentElement.style;
      st.setProperty("--table-bg", this.tableUrl(tableId || "firuza"));
      st.setProperty("--table-bg-v", this.tableUrl(tableId || "firuza", true));
      // Tik ekranda stol rasmi bo'yiga yetmaydi: tepasi va pasti shu movut rangida.
      const tp = TABLES.find((x) => x.id === (tableId || "firuza")) || TABLES[0];
      st.setProperty("--felt1", tp.felt[1]);
      st.setProperty("--felt2", tp.felt[2]);
      st.setProperty("--back-bg", this.backUrl(backId || "girih"));
      st.setProperty("--back-bg-h", this.backUrlH(backId || "girih"));
      st.setProperty("--back-bg-tun", this.backUrl("tun"));
    },
  };
})();
