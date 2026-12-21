// KartaXona: stol va karta orqalarining "bo'yalgan" (rangtasvir) uslubidagi manbasi.
// Bu fayl ilovaga yuklanmaydi: tools/render.mjs uni brauzerda chizib, assets/tables va
// assets/backs ichiga WebP qilib saqlaydi. Og'ir SVG filtrlar telefonda emas, shu yerda ishlaydi.
// Naqshlar o'zimizniki (girih, anor, Rishton sopoli, suzani, atlas, Kalta minor), hech qaysi o'yindan olinmagan.
(() => {
  "use strict";
  const R = (n) => Math.round(n * 10) / 10;
  function rng(seed) { let s = seed >>> 0; return () => { s = (s * 1664525 + 1013904223) >>> 0; return s / 4294967296; }; }
  function star8(cx, cy, r, k) {
    const p = [];
    for (let i = 0; i < 16; i++) { const a = (Math.PI / 8) * i - Math.PI / 2, rr = i % 2 ? r * (k ?? 0.72) : r; p.push(`${R(cx + rr * Math.cos(a))},${R(cy + rr * Math.sin(a))}`); }
    return p.join(" ");
  }
  let uid = 0;
  const id = (p) => `${p}${++uid}`;

  // ---------- umumiy filtrlar ----------
  const FILTERS = `
    <filter id="paint" x="-20%" y="-20%" width="140%" height="140%"><feTurbulence type="fractalNoise" baseFrequency=".035" numOctaves="2" seed="4"/><feDisplacementMap in="SourceGraphic" scale="7" xChannelSelector="R" yChannelSelector="G"/></filter>
    <filter id="drop" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur in="SourceAlpha" stdDeviation="9"/><feOffset dx="6" dy="12"/><feComponentTransfer><feFuncA type="linear" slope=".55"/></feComponentTransfer><feMerge><feMergeNode/><feMergeNode in="SourceGraphic"/></feMerge></filter>
    <filter id="dropS" x="-30%" y="-30%" width="160%" height="160%"><feGaussianBlur in="SourceAlpha" stdDeviation="3"/><feOffset dx="2" dy="4"/><feComponentTransfer><feFuncA type="linear" slope=".5"/></feComponentTransfer><feMerge><feMergeNode/><feMergeNode in="SourceGraphic"/></feMerge></filter>
    <filter id="bevel" x="-10%" y="-10%" width="120%" height="120%"><feGaussianBlur in="SourceAlpha" stdDeviation="3" result="b"/><feSpecularLighting in="b" surfaceScale="5" specularConstant=".9" specularExponent="28" lighting-color="#fff6d8" result="s"><feDistantLight azimuth="235" elevation="38"/></feSpecularLighting><feComposite in="s" in2="SourceAlpha" operator="in" result="s2"/><feComposite in="SourceGraphic" in2="s2" operator="arithmetic" k2="1" k3=".5"/></filter>
    <filter id="cloth" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency=".75 .9" numOctaves="3" seed="2" result="n"/><feDiffuseLighting in="n" surfaceScale="1.6" diffuseConstant="1" lighting-color="#fff" result="l"><feDistantLight azimuth="225" elevation="58"/></feDiffuseLighting><feComposite in="l" in2="SourceGraphic" operator="arithmetic" k1="1.05" k2="0" k3="0" k4="0"/></filter>
    <filter id="mottle" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency=".012" numOctaves="4" seed="9" result="n"/><feColorMatrix in="n" values="0 0 0 0 .35  0 0 0 0 .22  0 0 0 0 .08  0 0 0 -1.4 .95" result="m"/><feComposite in="m" in2="SourceGraphic" operator="in"/></filter>
    <filter id="glow" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="6"/></filter>
    <filter id="soft" x="-20%" y="-20%" width="140%" height="140%"><feGaussianBlur stdDeviation="2.2"/></filter>
    <filter id="haze" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="30"/></filter>`;
  const GOLD = (gid) => `<linearGradient id="${gid}" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fff3c0"/><stop offset=".3" stop-color="#f3c552"/><stop offset=".55" stop-color="#a8701c"/><stop offset=".78" stop-color="#f6d26a"/><stop offset="1" stop-color="#8a5612"/></linearGradient>`;

  // ---------- bo'yalgan elementlar ----------
  // Gulbarg: (0,0) dan yuqoriga, uchi och, asosi to'q.
  const petal = (len, w, fill, rot, curl) => `<path d="M0 0 C${R(w)} ${R(-len * 0.3)} ${R(w * (curl || 0.9))} ${R(-len * 0.8)} 0 ${R(-len)} C${R(-w * (curl || 0.9))} ${R(-len * 0.8)} ${R(-w)} ${R(-len * 0.3)} 0 0Z" fill="url(#${fill})" transform="rotate(${R(rot)})"/>`;
  // Dahliya / chinnigul: 4 qavat gulbarg, o'rtasida changchilar.
  function dahlia(x, y, r, pal, rot, seed) {
    const g = id("pg"), gi = id("pi"), c = id("pc");
    const rnd = rng(seed);
    const rings = [[16, 1, 0.26], [14, 0.8, 0.24], [12, 0.6, 0.22], [9, 0.4, 0.2]];
    let out = `<defs><linearGradient id="${g}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${pal[0]}"/><stop offset=".3" stop-color="${pal[1]}"/><stop offset="1" stop-color="${pal[2]}"/></linearGradient>
      <linearGradient id="${gi}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${pal[3] || pal[0]}"/><stop offset=".5" stop-color="${pal[1]}"/><stop offset="1" stop-color="${pal[2]}"/></linearGradient>
      <radialGradient id="${c}" cx="40%" cy="35%" r="70%"><stop offset="0" stop-color="#ffe9a0"/><stop offset=".5" stop-color="${pal[4] || "#e0a020"}"/><stop offset="1" stop-color="#5a2a08"/></radialGradient></defs>`;
    out += `<g transform="translate(${R(x)} ${R(y)}) rotate(${R(rot)})" filter="url(#drop)"><g filter="url(#paint)">`;
    rings.forEach(([n, k, w], ri) => {
      const off = ri * 11 + rnd() * 8;
      for (let i = 0; i < n; i++) out += petal(r * k * (0.92 + rnd() * 0.16), r * w * k * 1.4, ri < 2 ? g : gi, (360 / n) * i + off, 0.8 + rnd() * 0.2);
      out += `<circle r="${R(r * k * 0.35)}" fill="${pal[2]}" opacity=".25"/>`;
    });
    out += `<circle r="${R(r * 0.17)}" fill="url(#${c})"/>`;
    for (let i = 0; i < 14; i++) { const a = rnd() * 6.28, d = rnd() * r * 0.13; out += `<circle cx="${R(Math.cos(a) * d)}" cy="${R(Math.sin(a) * d)}" r="${R(r * 0.022)}" fill="#fff3c0" opacity=".85"/>`; }
    return out + `</g></g>`;
  }
  // Barg: gradient, tomir chiziqlari.
  function leaf(x, y, s, rot, c1, c2) {
    const g = id("lg");
    return `<defs><linearGradient id="${g}" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="${c1}"/><stop offset="1" stop-color="${c2}"/></linearGradient></defs>
      <g transform="translate(${R(x)} ${R(y)}) rotate(${R(rot)})" filter="url(#dropS)"><path d="M0 0 C${R(s * 0.35)} ${R(-s * 0.32)} ${R(s * 0.85)} ${R(-s * 0.3)} ${R(s * 1.2)} 0 C${R(s * 0.85)} ${R(s * 0.3)} ${R(s * 0.35)} ${R(s * 0.32)} 0 0Z" fill="url(#${g})"/>
      <path d="M0 0 L${R(s * 1.1)} 0" stroke="${c2}" stroke-width="${R(s * 0.04)}" opacity=".8"/>${[0.3, 0.55, 0.8].map((k) => `<path d="M${R(s * k)} 0 l${R(s * 0.14)} ${R(-s * 0.13)} M${R(s * k)} 0 l${R(s * 0.14)} ${R(s * 0.13)}" stroke="${c2}" stroke-width="${R(s * 0.025)}" opacity=".6"/>`).join("")}</g>`;
  }
  // Mayda 5 gulbargli gulcha.
  function blossom(x, y, s, c1, c2, rot) {
    return `<g transform="translate(${R(x)} ${R(y)}) rotate(${R(rot)})" filter="url(#dropS)">${[0, 72, 144, 216, 288].map((a) => `<ellipse cy="${R(-s * 0.55)}" rx="${R(s * 0.33)}" ry="${R(s * 0.55)}" fill="${c1}" transform="rotate(${a})"/>`).join("")}<circle r="${R(s * 0.25)}" fill="${c2}"/></g>`;
  }
  const sparkle = (x, y, s, c, o) => `<path d="M${R(x)} ${R(y - s)} Q${R(x + s * 0.15)} ${R(y - s * 0.15)} ${R(x + s)} ${R(y)} Q${R(x + s * 0.15)} ${R(y + s * 0.15)} ${R(x)} ${R(y + s)} Q${R(x - s * 0.15)} ${R(y + s * 0.15)} ${R(x - s)} ${R(y)} Q${R(x - s * 0.15)} ${R(y - s * 0.15)} ${R(x)} ${R(y - s)}Z" fill="${c}" opacity="${o ?? 1}"/>`;
  // Anor: soyali meva, toj, yorilgan bo'lsa donalari.
  function pomegranate(x, y, s, rot, open) {
    const f = id("fr"), sd = id("sd");
    const rnd = rng(Math.round(x * 7 + y));
    let seeds = "";
    if (open) for (let i = 0; i < 26; i++) { const a = rnd() * 6.28, d = Math.sqrt(rnd()) * s * 0.34; seeds += `<ellipse cx="${R(Math.cos(a) * d)}" cy="${R(Math.sin(a) * d + s * 0.06)}" rx="${R(s * 0.055)}" ry="${R(s * 0.07)}" transform="rotate(${R(rnd() * 90)} ${R(Math.cos(a) * d)} ${R(Math.sin(a) * d + s * 0.06)})" fill="url(#${sd})"/>`; }
    return `<defs><radialGradient id="${f}" cx="36%" cy="30%" r="78%"><stop offset="0" stop-color="#ff9a86"/><stop offset=".35" stop-color="#e3283f"/><stop offset=".8" stop-color="#7c0a1c"/><stop offset="1" stop-color="#3e040c"/></radialGradient>
      <radialGradient id="${sd}" cx="35%" cy="30%" r="70%"><stop offset="0" stop-color="#fff0f2"/><stop offset=".35" stop-color="#ff3a5c"/><stop offset="1" stop-color="#8a0622"/></radialGradient></defs>
      <g transform="translate(${R(x)} ${R(y)}) rotate(${R(rot)})" filter="url(#drop)">
      <circle r="${R(s * 0.62)}" fill="url(#${f})"/>
      <path d="M${R(-s * 0.2)} ${R(-s * 0.56)} L${R(-s * 0.24)} ${R(-s * 0.8)} L${R(-s * 0.08)} ${R(-s * 0.67)} L0 ${R(-s * 0.86)} L${R(s * 0.08)} ${R(-s * 0.67)} L${R(s * 0.24)} ${R(-s * 0.8)} L${R(s * 0.2)} ${R(-s * 0.56)}Z" fill="#7c0a1c"/>
      ${open ? `<path d="M${R(-s * 0.42)} ${R(-s * 0.12)} Q0 ${R(-s * 0.4)} ${R(s * 0.44)} ${R(-s * 0.06)} Q${R(s * 0.32)} ${R(s * 0.5)} 0 ${R(s * 0.5)} Q${R(-s * 0.36)} ${R(s * 0.42)} ${R(-s * 0.42)} ${R(-s * 0.12)}Z" fill="#fbe3c4"/>${seeds}` : ""}
      <ellipse cx="${R(-s * 0.24)}" cy="${R(-s * 0.26)}" rx="${R(s * 0.16)}" ry="${R(s * 0.08)}" transform="rotate(-35 ${R(-s * 0.24)} ${R(-s * 0.26)})" fill="#fff" opacity=".5" filter="url(#soft)"/></g>`;
  }
  // Atirgul: ichma-ich egilgan gulbarglar.
  function rose(x, y, r, pal, rot) {
    const g = id("rg");
    let s = `<defs><radialGradient id="${g}" cx="50%" cy="60%" r="70%"><stop offset="0" stop-color="${pal[2]}"/><stop offset=".6" stop-color="${pal[1]}"/><stop offset="1" stop-color="${pal[0]}"/></radialGradient></defs><g transform="translate(${R(x)} ${R(y)}) rotate(${R(rot)})" filter="url(#drop)"><g filter="url(#paint)">`;
    for (let k = 0; k < 5; k++) {
      const rr = r * (1 - k * 0.18);
      for (let i = 0; i < 5; i++) { const a = i * 72 + k * 36; s += `<path d="M0 0 C${R(rr * 0.7)} ${R(-rr * 0.2)} ${R(rr * 0.7)} ${R(-rr * 0.95)} 0 ${R(-rr)} C${R(-rr * 0.7)} ${R(-rr * 0.95)} ${R(-rr * 0.7)} ${R(-rr * 0.2)} 0 0Z" fill="url(#${g})" stroke="${pal[2]}" stroke-width="1.5" stroke-opacity=".5" transform="rotate(${a})"/>`; }
    }
    return s + `<circle r="${R(r * 0.12)}" fill="${pal[2]}"/></g></g>`;
  }

  // Bezaklar markaz atrofida bo'sh joyda: (x-800)^2/1.25 + (y-380)^2 > r^2
  const far = (x, y, r) => (x - 800) ** 2 / 1.25 + (y - 380) ** 2 > r * r;
  function scatter(seed, n, r, fn) {
    const rnd = rng(seed), out = [];
    let g = 0;
    while (out.length < n && g++ < n * 40) { const x = rnd() * 1600, y = rnd() * 760; if (far(x, y, r)) out.push(fn(x, y, rnd)); }
    return out.join("");
  }

  // ---------- stollar ----------
  // felt: [o'rta, chet, eng chet]; flower: gul palitrasi [uch, o'rta, asos, ichki, o'rtasi]
  const TABLES = [
    { id: "firuza", motif: "dahlia", felt: ["#2aa6a0", "#0f5f66", "#04262c"], ring: ["#5a3418", "#200e04"], flower: ["#ff9a72", "#d8303a", "#4a0610", "#ffb08a", "#f0a020"], small: ["#ff8a3d", "#ffd36b"], leaf: ["#3d8a52", "#0d3a20"] },
    { id: "zumrad", motif: "magnolia", felt: ["#2fae66", "#0f6234", "#042814"], ring: ["#4a3a10", "#1a1204"], flower: ["#ffffff", "#f6d9e6", "#c77a9a", "#fff6fa", "#e8b030"], small: ["#fff4d0", "#ffd36b"], leaf: ["#7fd08a", "#1d5a2a"] },
    { id: "anor", motif: "pomegranate", felt: ["#c2303e", "#7a0f20", "#2c040a"], ring: ["#3a1a08", "#140602"], flower: ["#ffd9a0", "#f08a3a", "#8a3a08", "#ffe8c0", "#c02020"], small: ["#ffb84a", "#fff3c0"], leaf: ["#5fb050", "#1a4a18"] },
    { id: "tun", motif: "night", felt: ["#3654c8", "#16237a", "#050a2c"], ring: ["#26305e", "#0a0e26"], flower: ["#ffffff", "#cfe0ff", "#6a86d8", "#ffffff", "#ffd98a"], small: ["#fff6d0", "#ffd98a"], leaf: ["#6a86d8", "#1c2a6a"] },
    { id: "yongoq", motif: "wood", felt: ["#a86a38", "#6a3a18", "#2a1406"], ring: ["#2a1608", "#0e0602"], flower: ["#ffcf7a", "#e07a2a", "#7a2a08", "#ffe0a0", "#7a2a08"], small: ["#d8581e", "#ffb84a"], leaf: ["#d8781e", "#6a2a08"] },
    { id: "qum", motif: "desert", felt: ["#f2c27a", "#c8843e", "#6a3a12"], ring: ["#6a3410", "#2a1204"], flower: ["#ffd6e2", "#f07aa0", "#9a2a52", "#ffe6ee", "#f0c030"], small: ["#19b7c9", "#ffffff"], leaf: ["#8aa858", "#3a4a18"] },
    { id: "binafsha", motif: "iris", felt: ["#9a52d8", "#52208e", "#1c0638"], ring: ["#34164e", "#12041e"], flower: ["#f6e8ff", "#a070f0", "#3a1490", "#ffe9a0", "#ffd36b"], small: ["#ff7ab8", "#ffd36b"], leaf: ["#6ab07a", "#1a4a2a"] },
    { id: "kumush", motif: "marble", felt: ["#f4f4f2", "#cfd2d4", "#8a9096"], ring: ["#4a5058", "#1c2024"], flower: ["#ffffff", "#f2e6e0", "#c8a898", "#ffffff", "#d8b040"], small: ["#e8d8c8", "#c5a45a"], leaf: ["#9ab0a0", "#3a5040"] },
  ];

  function feltLayer(p, W, H) {
    const g = id("felt"), sp = id("spot"), vg = id("vig");
    return `<defs><radialGradient id="${g}" cx="50%" cy="48%" r="75%"><stop offset="0" stop-color="${p.felt[0]}"/><stop offset=".6" stop-color="${p.felt[1]}"/><stop offset="1" stop-color="${p.felt[2]}"/></radialGradient>
      <radialGradient id="${sp}" cx="50%" cy="47%" r="45%"><stop offset="0" stop-color="#fff6dc" stop-opacity=".35"/><stop offset="1" stop-color="#fff6dc" stop-opacity="0"/></radialGradient>
      <radialGradient id="${vg}" cx="50%" cy="50%" r="72%"><stop offset=".5" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity=".6"/></radialGradient></defs>
      <rect width="${W}" height="${H}" fill="url(#${g})" filter="url(#cloth)"/>
      <rect width="${W}" height="${H}" fill="url(#${sp})"/>
      <!--VIG:${vg}-->`;
  }

  function decor(p) {
    const L = p.leaf, F = p.flower, S = p.small;
    const big = [[90, 90, 120, 10], [250, 330, 84, 40], [80, 600, 116, 70], [330, 700, 76, 20], [1510, 90, 118, 30], [1360, 300, 82, 5], [1520, 600, 120, 60], [1280, 710, 78, 15], [520, 40, 58, 25], [1090, 40, 58, 50], [600, 735, 52, 10], [1010, 735, 52, 30]];
    const leaves = (seed, n) => scatter(seed, n, 400, (x, y, r) => leaf(x, y, 34 + r() * 34, r() * 360, L[0], L[1]));
    const smalls = (seed, n) => scatter(seed, n, 410, (x, y, r) => blossom(x, y, 10 + r() * 10, S[0], S[1], r() * 70));
    const sparks = (seed, n, c) => scatter(seed, n, 420, (x, y, r) => sparkle(x, y, 5 + r() * 11, c || "#ffe7a0", 0.6 + r() * 0.4));
    switch (p.motif) {
      case "dahlia": case "magnolia": case "iris":
        return leaves(11, 46) + big.map(([x, y, s, r], i) => (p.motif === "iris" && i % 3 === 1 ? rose(x, y, s * 0.8, [F[1], F[2], F[0]], r) : dahlia(x, y, s, F, r, i + 3))).join("") + smalls(12, 34) + sparks(13, 40);
      case "pomegranate":
        return leaves(21, 54) + big.map(([x, y, s, r], i) => (i % 4 === 3 ? dahlia(x, y, s * 0.7, F, r, i) : pomegranate(x, y, s * 1.1, r - 20, i % 2))).join("") + scatter(22, 30, 420, (x, y, rr) => `<ellipse cx="${R(x)}" cy="${R(y)}" rx="7" ry="9" fill="#ff3a5c" opacity=".85" filter="url(#dropS)"/>`) + sparks(23, 30);
      case "night": {
        const neb = `<g filter="url(#haze)" opacity=".55"><ellipse cx="300" cy="200" rx="320" ry="120" fill="#a070ff"/><ellipse cx="1350" cy="560" rx="340" ry="130" fill="#3ab0ff"/><ellipse cx="1250" cy="160" rx="200" ry="90" fill="#ff70c0"/></g>`;
        const stars = scatter(31, 220, 330, (x, y, r) => `<circle cx="${R(x)}" cy="${R(y)}" r="${R(0.7 + r() * 2.2)}" fill="#fff" opacity="${R(0.35 + r() * 0.65)}"/>`);
        const moon = `<g transform="translate(180 170)"><circle r="120" fill="#fff4c8" opacity=".35" filter="url(#haze)"/><circle r="70" fill="#fff6d6"/><circle cx="-18" cy="-10" r="14" fill="#e8dcb0" opacity=".6"/><circle cx="20" cy="22" r="9" fill="#e8dcb0" opacity=".6"/><circle cx="32" cy="-18" r="62" fill="${p.felt[1]}"/></g>`;
        const lotus = [[1470, 620, 96, 0], [120, 620, 90, 10], [1450, 150, 70, 20]].map(([x, y, s, r], i) => dahlia(x, y, s, F, r, i + 40)).join("");
        return neb + stars + sparks(32, 34, "#fff6d0") + moon + lotus;
      }
      case "wood": {
        const grain = `<rect width="1600" height="760" fill="#000" filter="url(#woodgrain)" opacity=".55"/>`;
        const inlay = (y) => Array.from({ length: 34 }, (_, i) => `<path d="M${i * 48} ${y} l24 -14 l24 14 l-24 14Z" fill="${i % 2 ? "#f3d9a4" : "#4a2008"}"/>`).join("");
        const autumn = scatter(41, 60, 400, (x, y, r) => leaf(x, y, 30 + r() * 34, r() * 360, ["#e8902a", "#c8401a", "#f0c040"][Math.floor(r() * 3)], "#5a1a04"));
        return grain + `<g filter="url(#bevel)">${inlay(26)}${inlay(734)}</g>` + autumn + [[120, 150, 90, 0], [1480, 610, 96, 20], [1480, 150, 70, 40], [120, 610, 70, 10]].map(([x, y, s, r], i) => dahlia(x, y, s, F, r, i + 50)).join("") + sparks(42, 20);
      }
      case "desert": {
        const dune = (y, c, o) => `<path d="M0 ${y} C200 ${y - 70} 380 ${y + 40} 600 ${y - 10} S1000 ${y - 80} 1200 ${y} S1500 ${y + 30} 1600 ${y - 20} L1600 760 L0 760Z" fill="${c}" opacity="${o}"/>`;
        const sun = `<g transform="translate(1440 140)"><circle r="160" fill="#fff3c4" opacity=".6" filter="url(#haze)"/><circle r="66" fill="#fff6d6"/></g>`;
        const tile = (x, y, s) => `<g transform="translate(${x} ${y})" filter="url(#bevel)"><polygon points="${star8(0, 0, s, 0.62)}" fill="#0e6e9a"/><polygon points="${star8(0, 0, s * 0.7, 0.55)}" fill="#19b7c9"/><circle r="${s * 0.25}" fill="#fff"/></g>`;
        return dune(520, "#a85a1c", 0.35) + dune(610, "#7a3a0c", 0.4) + sun + [[90, 90], [200, 640], [1500, 640], [90, 380], [1510, 380]].map(([x, y]) => tile(x, y, 46)).join("") + [[300, 120, 80, 10], [1250, 680, 76, 40], [320, 650, 70, 20], [1300, 90, 70, 30], [560, 720, 54, 10], [1060, 40, 54, 30], [1530, 500, 62, 0]].map(([x, y, s, r], i) => dahlia(x, y, s, F, r, i + 60)).join("") + scatter(52, 26, 410, (x, y, r) => leaf(x, y, 30 + r() * 26, r() * 360, p.leaf[0], p.leaf[1])) + sparks(51, 30, "#fff8dc");
      }
      case "marble": {
        const veins = `<rect width="1600" height="760" fill="#000" filter="url(#marble)"/>`;
        const frame = `<g filter="url(#bevel)"><rect x="30" y="30" width="1540" height="700" rx="28" fill="none" stroke="url(#gold)" stroke-width="10"/></g>`;
        return veins + frame + big.slice(0, 8).map(([x, y, s, r], i) => rose(x, y, s * 0.75, ["#ffffff", "#f2e2da", "#c89a88"], r)).join("") + leaves(61, 30) + sparks(62, 24, "#e8c870");
      }
    }
    return "";
  }

  function medallion(p, cx, cy) {
    const ring = id("ring"), parch = id("parch"), burn = id("burn"), em = id("em");
    const studs = Array.from({ length: 36 }, (_, i) => { const a = (Math.PI * 2 * (i + 0.5)) / 36; return `<circle cx="${R(cx + 318 * Math.cos(a))}" cy="${R(cy + 318 * Math.sin(a))}" r="7" fill="url(#gold)"/>`; }).join("");
    const band = Array.from({ length: 24 }, (_, i) => { const a = (Math.PI * 2 * i) / 24; return `<polygon points="${star8(cx + 262 * Math.cos(a), cy + 262 * Math.sin(a), 13, 0.55)}" fill="url(#gold)"/>`; }).join("");
    const suits = [["♠", 0, "#1a1a1a"], ["♥", 90, "#c8102e"], ["♣", 180, "#1a1a1a"], ["♦", 270, "#c8102e"]].map(([s, a, c]) => {
      const r = ((a - 90) * Math.PI) / 180;
      return `<text x="${R(cx + 84 * Math.cos(r))}" y="${R(cy + 84 * Math.sin(r) + 19)}" text-anchor="middle" font-family="Georgia,serif" font-size="56" fill="${c}">${s}</text>`;
    }).join("");
    return `<defs><linearGradient id="${ring}" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${p.ring[0]}"/><stop offset="1" stop-color="${p.ring[1]}"/></linearGradient>
      <radialGradient id="${parch}" cx="45%" cy="40%" r="70%"><stop offset="0" stop-color="#fff6de"/><stop offset=".7" stop-color="#efd9a8"/><stop offset="1" stop-color="#c79a58"/></radialGradient>
      <radialGradient id="${burn}"><stop offset=".78" stop-color="#5a2a08" stop-opacity="0"/><stop offset="1" stop-color="#5a2a08" stop-opacity=".55"/></radialGradient>
      <radialGradient id="${em}" cx="45%" cy="40%" r="70%"><stop offset="0" stop-color="${p.felt[0]}"/><stop offset="1" stop-color="${p.felt[2]}"/></radialGradient></defs>
      <circle cx="${cx}" cy="${cy + 18}" r="350" fill="#000" opacity=".45" filter="url(#haze)"/>
      <g filter="url(#bevel)"><circle cx="${cx}" cy="${cy}" r="342" fill="url(#${ring})"/>
        <circle cx="${cx}" cy="${cy}" r="342" fill="none" stroke="url(#gold)" stroke-width="9"/>${studs}
        <circle cx="${cx}" cy="${cy}" r="296" fill="url(#gold)"/></g>
      <circle cx="${cx}" cy="${cy}" r="286" fill="url(#${parch})"/>
      <circle cx="${cx}" cy="${cy}" r="286" fill="#000" filter="url(#mottle)" opacity=".5"/>
      <circle cx="${cx}" cy="${cy}" r="286" fill="url(#${burn})"/>
      <circle cx="${cx}" cy="${cy}" r="232" fill="none" stroke="#a8701c" stroke-width="2.5" opacity=".7"/>
      <g opacity=".9">${band}</g>
      <g filter="url(#drop)"><g filter="url(#bevel)"><polygon points="${star8(cx, cy, 214, 0.72)}" fill="url(#gold)"/><polygon points="${star8(cx, cy, 200, 0.72)}" fill="url(#${em})"/></g>
        <polygon points="${star8(cx, cy, 166, 0.72)}" fill="none" stroke="url(#gold)" stroke-width="3" opacity=".85"/>
        ${Array.from({ length: 8 }, (_, i) => { const a = (Math.PI / 4) * i - Math.PI / 2; return `<polygon points="${star8(cx + 172 * Math.cos(a), cy + 172 * Math.sin(a), 11, 0.5)}" fill="url(#gold)"/>`; }).join("")}
        <circle cx="${cx}" cy="${cy}" r="124" fill="#fff6de" opacity=".94"/><circle cx="${cx}" cy="${cy}" r="124" fill="none" stroke="url(#gold)" stroke-width="6"/>
        ${suits}<g filter="url(#bevel)"><polygon points="${star8(cx, cy, 34, 0.5)}" fill="url(#gold)"/></g></g>
      <ellipse cx="${cx - 90}" cy="${cy - 175}" rx="200" ry="70" transform="rotate(-24 ${cx - 90} ${cy - 175})" fill="#fff" opacity=".14" filter="url(#haze)"/>`;
  }

  function tableSvg(p, v) {
    uid = 0;
    const W = v ? 760 : 1600, H = v ? 1600 : 760, cx = W / 2, cy = v ? 760 : 380;
    const felt = feltLayer(p, W, H);
    const vg = felt.match(/<!--VIG:(\w+)-->/)[1];
    const d = decor(p);
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}">
      <defs>${FILTERS}${GOLD("gold")}
        <filter id="woodgrain" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency=".002 .07" numOctaves="4" seed="7"/><feColorMatrix values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0 0 0 2.2 -.8"/></filter>
        <filter id="marble" x="0" y="0" width="100%" height="100%"><feTurbulence type="fractalNoise" baseFrequency=".004 .007" numOctaves="5" seed="12"/><feColorMatrix values="0 0 0 0 .3  0 0 0 0 .32  0 0 0 0 .36  -3 0 0 0 1.5"/><feComponentTransfer><feFuncA type="table" tableValues="0 0 .1 .85 .1 0 0"/></feComponentTransfer></filter></defs>
      ${felt}
      ${v ? `<g transform="translate(760 0) rotate(90)">${d}</g>` : d}
      <rect width="${W}" height="${H}" fill="url(#${vg})"/>
      ${medallion(p, cx, cy)}
    </svg>`;
  }

  // ---------- karta orqalari (240×349, 2x render) ----------
  const BACKS = [
    { id: "girih", kind: "lacquer", bg: ["#d8283a", "#5a0612"] },
    { id: "kok-girih", kind: "rishton", bg: ["#fbf6ea", "#e8dcc0"] },
    { id: "ikat", kind: "ikat", bg: ["#3a0c52", "#14031e"] },
    { id: "atlas", kind: "atlas", bg: ["#ffe34a", "#e0262a"] },
    { id: "suzani", kind: "suzani", bg: ["#fff4dc", "#ecd8b0"] },
    { id: "olmos", kind: "glass", bg: ["#1a2a6a", "#060a24"] },
    { id: "yol", kind: "garden", bg: ["#1f6a3e", "#06261a"] },
    { id: "tun", kind: "minaret", bg: ["#2a3a8a", "#050720"] },
  ];

  function backBody(b) {
    const W = 240, H = 349;
    const rnd = rng(b.id.length * 97);
    switch (b.kind) {
      case "lacquer": {
        // Qizil lak, zarhal girih to'ri va o'rtada bo'rtma medalyon.
        let net = "";
        for (let y = 0; y < 12; y++) for (let x = 0; x < 8; x++) net += `<polygon points="${star8(x * 32 + (y % 2) * 16, y * 32, 10, 0.55)}" fill="none" stroke="url(#gold)" stroke-width="1.4" opacity=".75"/>`;
        return `${net}<g filter="url(#bevel)"><circle cx="120" cy="174" r="60" fill="url(#gold)"/><circle cx="120" cy="174" r="52" fill="#7a0a18"/><polygon points="${star8(120, 174, 44, 0.62)}" fill="url(#gold)"/><circle cx="120" cy="174" r="15" fill="#7a0a18"/></g>`;
      }
      case "rishton": {
        // Rishton sopoli: oq fonda ko'k-firuza gul, nuqtalar, to'lqinli hoshiya.
        const pet = (a, len, w, c) => `<ellipse cy="${-len}" rx="${w}" ry="${len}" fill="${c}" transform="rotate(${a})"/>`;
        let s = `<g transform="translate(120 174)" filter="url(#paint)">`;
        for (let i = 0; i < 12; i++) s += pet(i * 30, 58, 13, "#0c3a8a");
        for (let i = 0; i < 12; i++) s += pet(i * 30 + 15, 42, 10, "#1e8fd0");
        for (let i = 0; i < 8; i++) s += pet(i * 45, 24, 8, "#22b8b0");
        s += `<circle r="12" fill="#0c3a8a"/><circle r="5" fill="#fff"/></g>`;
        let dots = "";
        for (let i = 0; i < 60; i++) { const x = 24 + rnd() * 192, y = 24 + rnd() * 300; if ((x - 120) ** 2 + (y - 174) ** 2 > 92 * 92) dots += `<circle cx="${R(x)}" cy="${R(y)}" r="${R(1.5 + rnd() * 3)}" fill="${rnd() > 0.5 ? "#1e8fd0" : "#0c3a8a"}"/>`; }
        const wave = `<path d="M24 40 ${Array.from({ length: 12 }, (_, i) => `q8 -10 16 0`).join(" ")}" fill="none" stroke="#1e8fd0" stroke-width="3"/><path d="M24 309 ${Array.from({ length: 12 }, () => `q8 10 16 0`).join(" ")}" fill="none" stroke="#1e8fd0" stroke-width="3"/>`;
        return dots + wave + s;
      }
      case "ikat": {
        // Abr (ikat): chetlari "oqib" turgan ustunlar.
        const cols = ["#ff4fa0", "#ffd23a", "#2fd0ff", "#7cf08a", "#ff7a3a"];
        let s = `<g filter="url(#ikatbleed)">`;
        for (let c = 0; c < 4; c++) for (let r = 0; r < 7; r++) {
          const x = 30 + c * 60, y = 20 + r * 52 + (c % 2) * 26, col = cols[(c + r) % cols.length];
          s += `<path d="M${x} ${y - 26} L${x + 22} ${y} L${x} ${y + 26} L${x - 22} ${y}Z" fill="${col}"/><path d="M${x} ${y - 13} L${x + 10} ${y} L${x} ${y + 13} L${x - 10} ${y}Z" fill="#14031e"/><circle cx="${x}" cy="${y}" r="3.5" fill="#fff"/>`;
        }
        return s + `</g>`;
      }
      case "atlas": {
        // Xon-atlas: sariq-qizil-yashil-ko'k to'lqinli abr chiziqlari.
        const cols = ["#e0262a", "#1a8a3a", "#1a3aa8", "#ffffff", "#ffe34a"];
        let s = `<g filter="url(#ikatbleed)">`;
        for (let i = 0; i < 16; i++) {
          const y = -10 + i * 24, c = cols[i % cols.length];
          s += `<path d="M0 ${y} C30 ${y - 18} 60 ${y + 18} 90 ${y} S150 ${y - 18} 180 ${y} S230 ${y + 18} 260 ${y} L260 ${y + 12} C230 ${y + 30} 210 ${y - 6} 180 ${y + 12} S120 ${y + 30} 90 ${y + 12} S30 ${y - 6} 0 ${y + 12}Z" fill="${c}" opacity=".9"/>`;
        }
        return s + `</g>`;
      }
      case "suzani": {
        // Suzani: katta qizil rozetkalar, yashil barglar, chok izlari.
        const ros = (x, y, r) => `<g transform="translate(${x} ${y})" filter="url(#paint)"><circle r="${r}" fill="#c8202e"/><circle r="${r * 0.72}" fill="#fff4dc"/><circle r="${r * 0.58}" fill="#e8483e"/>${Array.from({ length: 10 }, (_, i) => `<ellipse cy="${-r * 0.42}" rx="${r * 0.1}" ry="${r * 0.16}" fill="#fff4dc" transform="rotate(${i * 36})"/>`).join("")}<circle r="${r * 0.18}" fill="#2a1a6a"/><circle r="${r}" fill="none" stroke="#2a1a6a" stroke-width="2.5" stroke-dasharray="4 3"/></g>`;
        const lv = (x, y, a) => `<path d="M0 0 C8 -10 22 -10 30 0 C22 10 8 10 0 0Z" fill="#1f7a3a" transform="translate(${x} ${y}) rotate(${a})"/>`;
        return [[60, 70, 30], [180, 70, 30], [60, 280, 30], [180, 280, 30]].map(([x, y, r]) => ros(x, y, r)).join("") + ros(120, 175, 52) +
          [[100, 110, 40], [140, 110, 140], [100, 240, -40], [140, 240, 220], [40, 175, 90], [200, 175, -90]].map(([x, y, a]) => lv(x, y, a)).join("");
      }
      case "glass": {
        // Vitraj: rangli bo'laklar va qora qo'rg'oshin chiziqlari, o'rtada olmos.
        const pts = [];
        for (let i = 0; i < 30; i++) pts.push([10 + rnd() * 220, 10 + rnd() * 329]);
        const cols = ["#2f6bff", "#7a3cff", "#18c0d8", "#ff4f8a", "#ffd23a", "#3ad07a", "#1a3ab0"];
        let s = "";
        // Oddiy uchburchak to'ri (Voronoi o'rniga): qatorlar bo'yicha.
        for (let r = 0; r < 9; r++) for (let c = 0; c < 6; c++) {
          const x = c * 44 - (r % 2) * 22, y = r * 42, j = () => (rnd() - 0.5) * 14;
          s += `<path d="M${R(x + j())} ${R(y + j())} L${R(x + 44 + j())} ${R(y + j())} L${R(x + 22 + j())} ${R(y + 42 + j())}Z" fill="${cols[(r * 3 + c) % cols.length]}" stroke="#0a0a14" stroke-width="3" stroke-linejoin="round"/>`;
          s += `<path d="M${R(x + 44)} ${R(y)} L${R(x + 66)} ${R(y + 42)} L${R(x + 22)} ${R(y + 42)}Z" fill="${cols[(r * 3 + c + 4) % cols.length]}" stroke="#0a0a14" stroke-width="3" stroke-linejoin="round"/>`;
        }
        return `<g opacity=".95">${s}</g><rect width="240" height="349" fill="url(#glassLight)"/>
          <g transform="translate(120 174)" filter="url(#drop)"><path d="M-46 -14 L-24 -40 L24 -40 L46 -14 L0 46Z" fill="#bff6ff" stroke="#0a0a14" stroke-width="4"/><path d="M-46 -14 L46 -14 M-24 -40 L-12 -14 L0 46 L12 -14 L24 -40" fill="none" stroke="#0a0a14" stroke-width="2.5"/><path d="M-24 -40 L-12 -14 L-46 -14Z" fill="#fff" opacity=".7"/></g>`;
      }
      case "garden": {
        // Anor bog'i: shoxlar, barglar va anorlar.
        let s = `<path d="M120 349 C110 280 140 230 118 170 C100 120 130 70 120 0" fill="none" stroke="#5a3a18" stroke-width="7"/>`;
        for (let i = 0; i < 16; i++) s += leaf(120 + (rnd() - 0.5) * 30, 20 + i * 20, 22 + rnd() * 10, i % 2 ? 200 + rnd() * 40 : -20 - rnd() * 40, "#7fd08a", "#0d3a20");
        s += pomegranate(70, 110, 46, -15, 0) + pomegranate(172, 214, 52, 20, 1) + pomegranate(66, 290, 40, 10, 0);
        return s;
      }
      case "minaret": {
        // Tungi Xiva: Kalta minor siluet, oy, yulduzlar.
        let stars = "";
        for (let i = 0; i < 70; i++) stars += `<circle cx="${R(rnd() * 240)}" cy="${R(rnd() * 220)}" r="${R(0.6 + rnd() * 1.8)}" fill="#fff" opacity="${R(0.4 + rnd() * 0.6)}"/>`;
        const tower = `<g fill="#0a0c22"><path d="M84 349 L92 170 Q120 158 148 170 L156 349Z"/><path d="M92 170 Q120 140 148 170Z"/><rect x="30" y="300" width="180" height="49"/><path d="M30 300 Q60 270 90 300Z M150 300 Q180 270 210 300Z"/></g>
          ${[200, 230, 260, 290].map((y) => `<path d="M${90 - (y - 170) * 0.03} ${y} L${150 + (y - 170) * 0.03} ${y}" stroke="#1e8fd0" stroke-width="5" opacity=".75"/>`).join("")}`;
        return `<circle cx="168" cy="72" r="64" fill="#fff4c8" opacity=".35" filter="url(#haze)"/><circle cx="168" cy="72" r="30" fill="#fff6d6"/><circle cx="182" cy="62" r="27" fill="#1c2a6a"/>${stars}${sparkle(60, 60, 8, "#fff", 1)}${sparkle(200, 150, 6, "#fff", 1)}${tower}`;
      }
    }
    return "";
  }

  function backSvg(b, horizontal) {
    uid = 0;
    const light = b.kind === "rishton" || b.kind === "suzani";
    const bg = id("bg"), sh = id("sh");
    const corner = (x, y, r) => `<g transform="translate(${x} ${y}) rotate(${r})"><path d="M0 0 L30 0 A30 30 0 0 1 0 30Z" fill="url(#gold)"/><polygon points="${star8(9, 9, 6, 0.5)}" fill="#fff6d6"/></g>`;
    const body = `<defs>${FILTERS}${GOLD("gold")}
        <filter id="ikatbleed" x="-10%" y="-10%" width="120%" height="120%"><feTurbulence type="fractalNoise" baseFrequency=".02 .5" numOctaves="2" seed="5"/><feDisplacementMap in="SourceGraphic" scale="9" xChannelSelector="R" yChannelSelector="G"/></filter>
        <radialGradient id="glassLight" cx="40%" cy="30%" r="80%"><stop offset="0" stop-color="#fff" stop-opacity=".35"/><stop offset="1" stop-color="#000" stop-opacity=".35"/></radialGradient>
        <linearGradient id="${bg}" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="${b.bg[0]}"/><stop offset="1" stop-color="${b.bg[1]}"/></linearGradient>
        <linearGradient id="${sh}" x1="0" y1="0" x2="1" y2="1"><stop offset=".28" stop-color="#fff" stop-opacity="0"/><stop offset=".42" stop-color="#fff" stop-opacity=".3"/><stop offset=".5" stop-color="#fff" stop-opacity="0"/></linearGradient>
        <clipPath id="cl"><rect x="10" y="10" width="220" height="329" rx="11"/></clipPath></defs>
      <rect width="240" height="349" rx="18" fill="#fffdf6"/>
      <g clip-path="url(#cl)"><rect width="240" height="349" fill="url(#${bg})"/>
        ${b.kind === "atlas" || b.kind === "ikat" || b.kind === "glass" || b.kind === "garden" || b.kind === "minaret" || b.kind === "lacquer" ? "" : `<rect width="240" height="349" fill="#000" filter="url(#mottle)" opacity=".12"/>`}
        ${backBody(b)}
        <rect width="240" height="349" fill="url(#${sh})"/></g>
      <g filter="url(#bevel)"><rect x="17" y="17" width="206" height="315" rx="8" fill="none" stroke="url(#gold)" stroke-width="5"/>
        ${corner(17, 17, 0)}${corner(223, 17, 90)}${corner(223, 332, 180)}${corner(17, 332, 270)}</g>
      <rect x="25" y="25" width="190" height="299" rx="5" fill="none" stroke="${light ? "#a8701c" : "#fff3c0"}" stroke-width="1.2" opacity=".7"/>`;
    if (horizontal) return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 349 240" width="698" height="480"><g transform="translate(349 0) rotate(90)">${body}</g></svg>`;
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 349" width="480" height="698">${body}</svg>`;
  }

  window.PAINT = { TABLES, BACKS, tableSvg: (i, v) => tableSvg(TABLES.find((t) => t.id === i) || TABLES[0], v), backSvg: (i, h) => backSvg(BACKS.find((t) => t.id === i) || BACKS[0], h) };
})();
