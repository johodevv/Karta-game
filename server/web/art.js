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

  // ---------- stollar ----------
  // Hamma stol bir xil tuzilmada, ranglari boshqa. 0 (firuza) hammaga tekin, qolganlari do'kon uchun.
  const TABLES = [
    { id: "firuza", felt: ["#3aa8a4", "#1f7479", "#0e3f46"], ring: ["#6b4523", "#2e1a0b"], disk: ["#f1dfb5", "#cfb07a"], emblem: "#163f45", gold: "#e9c46e", flower: ["#c0563f", "#7e2a1d"] },
    { id: "zumrad", felt: ["#3fae62", "#1f6f3c", "#0e3a1f"], ring: ["#6b4523", "#2e1a0b"], disk: ["#efe2bd", "#c9b17d"], emblem: "#1d4a2b", gold: "#e9c46e", flower: ["#d9a441", "#8a5a14"] },
    { id: "anor", felt: ["#b23a44", "#7a1f28", "#3a0c12"], ring: ["#3d2412", "#1a0d05"], disk: ["#f3dcb6", "#d0a875"], emblem: "#5c1a1f", gold: "#f0c86a", flower: ["#e8b25a", "#9c6a1c"] },
    { id: "tun", felt: ["#3f6fb8", "#21437e", "#0d1d3e"], ring: ["#4a3420", "#1d1309"], disk: ["#e9e1c8", "#bfb08a"], emblem: "#1b2f57", gold: "#e3c27a", flower: ["#6aa3c9", "#2d5f86"] },
    { id: "yongoq", felt: ["#a8703f", "#6e4520", "#33200d"], ring: ["#2c1a0b", "#120a03"], disk: ["#f0dcb0", "#c79f68"], emblem: "#4a2c14", gold: "#f0c86a", flower: ["#3f8f8b", "#1d5552"] },
    { id: "qum", felt: ["#d9bd84", "#a88a52", "#5c4723"], ring: ["#5a3a1c", "#2a190a"], disk: ["#f6ecd2", "#d9c497"], emblem: "#1f5d73", gold: "#1f5d73", flower: ["#2f7f9a", "#174a5c"] },
    { id: "binafsha", felt: ["#8456b0", "#4f3274", "#22143a"], ring: ["#3d2412", "#1a0d05"], disk: ["#efe0c4", "#c8ad84"], emblem: "#3b2554", gold: "#e9c46e", flower: ["#d9688a", "#8f2f4d"] },
    { id: "kumush", felt: ["#7d8d96", "#4b575e", "#1f272c"], ring: ["#3a3f44", "#16191c"], disk: ["#eef0ee", "#c5cbc8"], emblem: "#2c353b", gold: "#d7dde0", flower: ["#9fb3bf", "#5f7480"] },
  ];

  function tableSvg(p) {
    const W = 1600, H = 760, cx = 800, cy = 380;
    // Medalyon chetidagi girih yulduzchalari va mixlar.
    const band = [];
    for (let i = 0; i < 28; i++) {
      const a = (Math.PI * 2 * i) / 28;
      band.push(`<polygon points="${star8(cx + 268 * Math.cos(a), cy + 268 * Math.sin(a), 15, 0.62)}" fill="${p.gold}" opacity=".85"/>`);
    }
    const studs = [];
    for (let i = 0; i < 40; i++) {
      const a = (Math.PI * 2 * (i + 0.5)) / 40;
      studs.push(`<circle cx="${R(cx + 318 * Math.cos(a))}" cy="${R(cy + 318 * Math.sin(a))}" r="5" fill="url(#stud)"/>`);
    }
    // Chetlardagi gullar va mayda yulduzlar (o'rtadan uzoqda, kartalarga xalaqit bermaydi).
    const deco = [];
    const fl = [[90, 110, 60, 10], [210, 330, 44, 40], [100, 560, 58, 70], [300, 690, 40, 20], [1510, 120, 58, 30], [1390, 300, 42, 5], [1500, 540, 60, 60], [1300, 690, 42, 15], [440, 60, 34, 25], [1160, 60, 34, 50]];
    for (const [x, y, s, r] of fl) deco.push(blossom(x, y, s, p.flower[0], p.flower[1], r));
    const st = [[180, 210], [330, 150], [60, 400], [250, 470], [420, 610], [160, 700], [1420, 200], [1270, 150], [1560, 400], [1350, 470], [1180, 610], [1440, 700], [560, 720], [1040, 720], [620, 36], [980, 36]];
    for (const [x, y] of st) deco.push(`<polygon points="${star8(x, y, 11, 0.5)}" fill="${p.gold}" opacity=".55"/>`);
    // O'rtadagi emblema: katta girih yulduzi, ichida kichik rozetka.
    const emb = `<g opacity=".92"><polygon points="${star8(cx, cy, 150, 0.7)}" fill="${p.emblem}" stroke="${p.gold}" stroke-width="5"/>
      <polygon points="${star8(cx, cy, 104, 0.7)}" fill="none" stroke="${p.gold}" stroke-width="2.5" opacity=".7"/>
      <circle cx="${cx}" cy="${cy}" r="46" fill="${p.disk[0]}" stroke="${p.gold}" stroke-width="4"/>
      <polygon points="${star8(cx, cy, 34, 0.45)}" fill="${p.emblem}"/></g>`;
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" preserveAspectRatio="xMidYMid slice">
      <defs>
        <radialGradient id="felt" cx="50%" cy="50%" r="75%"><stop offset="0" stop-color="${p.felt[0]}"/><stop offset=".6" stop-color="${p.felt[1]}"/><stop offset="1" stop-color="${p.felt[2]}"/></radialGradient>
        <pattern id="nap" width="8" height="8" patternUnits="userSpaceOnUse"><circle cx="2" cy="2" r=".9" fill="#fff" opacity=".05"/><circle cx="6" cy="6" r=".9" fill="#000" opacity=".08"/></pattern>
        <radialGradient id="disk" cx="45%" cy="40%" r="70%"><stop offset="0" stop-color="${p.disk[0]}"/><stop offset="1" stop-color="${p.disk[1]}"/></radialGradient>
        <linearGradient id="ring" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${p.ring[0]}"/><stop offset="1" stop-color="${p.ring[1]}"/></linearGradient>
        <radialGradient id="stud" cx="35%" cy="35%" r="70%"><stop offset="0" stop-color="#fff4c4"/><stop offset=".5" stop-color="${p.gold}"/><stop offset="1" stop-color="#5a3a10"/></radialGradient>
        <pattern id="girih" width="60" height="60" patternUnits="userSpaceOnUse"><polygon points="${star8(30, 30, 14, 0.6)}" fill="none" stroke="${p.emblem}" stroke-width="1.4" opacity=".16"/><polygon points="${star8(0, 0, 9, 0.6)} " fill="${p.emblem}" opacity=".08"/></pattern>
        <radialGradient id="vig" cx="50%" cy="50%" r="70%"><stop offset=".55" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity=".32"/></radialGradient>
      </defs>
      <rect width="${W}" height="${H}" fill="url(#felt)"/><rect width="${W}" height="${H}" fill="url(#nap)"/>
      ${deco.join("")}
      <circle cx="${cx}" cy="${cy + 10}" r="340" fill="#000" opacity=".26"/>
      <circle cx="${cx}" cy="${cy}" r="336" fill="url(#ring)"/>
      <circle cx="${cx}" cy="${cy}" r="336" fill="none" stroke="${p.gold}" stroke-width="3" opacity=".8"/>
      ${studs.join("")}
      <circle cx="${cx}" cy="${cy}" r="296" fill="url(#disk)"/>
      <circle cx="${cx}" cy="${cy}" r="296" fill="url(#girih)"/>
      <circle cx="${cx}" cy="${cy}" r="292" fill="none" stroke="${p.ring[0]}" stroke-width="5"/>
      <circle cx="${cx}" cy="${cy}" r="244" fill="none" stroke="${p.ring[0]}" stroke-width="2" opacity=".6"/>
      ${band.join("")}
      ${emb}
      <rect width="${W}" height="${H}" fill="url(#vig)"/>
    </svg>`;
  }

  // ---------- karta orqa tomonlari ----------
  const BACKS = [
    { id: "girih", bg: ["#8a2a1e", "#5a160e"], fg: "#f1cf86", kind: "girih" },
    { id: "kok-girih", bg: ["#1f5a78", "#0f3247"], fg: "#e8d8a8", kind: "girih" },
    { id: "ikat", bg: ["#6a1f4f", "#3a0f2b"], fg: "#f3c766", kind: "ikat" },
    { id: "atlas", bg: ["#1c6b63", "#0c3a35"], fg: "#f0dca0", kind: "atlas" },
    { id: "suzani", bg: ["#f0e2c0", "#d8c290"], fg: "#a3382a", kind: "suzani" },
    { id: "olmos", bg: ["#2a2f6b", "#151840"], fg: "#d9c27a", kind: "diamond" },
    { id: "yol", bg: ["#3f5a2a", "#223416"], fg: "#e9d58e", kind: "stripes" },
    { id: "tun", bg: ["#15192b", "#07090f"], fg: "#e6c36e", kind: "stars" },
  ];

  function backPattern(b) {
    const f = b.fg;
    if (b.kind === "girih") return `<pattern id="p" width="36" height="36" patternUnits="userSpaceOnUse"><polygon points="${star8(18, 18, 12, 0.62)}" fill="none" stroke="${f}" stroke-width="1.6"/><polygon points="${star8(0, 0, 6, 0.5)}" fill="${f}"/><polygon points="${star8(36, 0, 6, 0.5)}" fill="${f}"/><polygon points="${star8(0, 36, 6, 0.5)}" fill="${f}"/><polygon points="${star8(36, 36, 6, 0.5)}" fill="${f}"/></pattern>`;
    if (b.kind === "ikat") return `<pattern id="p" width="40" height="44" patternUnits="userSpaceOnUse"><path d="M20 2 L36 22 L20 42 L4 22Z" fill="none" stroke="${f}" stroke-width="3"/><path d="M20 12 L28 22 L20 32 L12 22Z" fill="${f}" opacity=".8"/><path d="M0 0 L4 0 L0 6Z M40 0 L36 0 L40 6Z" fill="${f}"/></pattern>`;
    if (b.kind === "atlas") return `<pattern id="p" width="30" height="24" patternUnits="userSpaceOnUse"><path d="M0 8 Q7.5 0 15 8 T30 8" fill="none" stroke="${f}" stroke-width="2.2"/><path d="M0 18 Q7.5 10 15 18 T30 18" fill="none" stroke="${f}" stroke-width="1.2" opacity=".6"/></pattern>`;
    if (b.kind === "suzani") return `<pattern id="p" width="48" height="48" patternUnits="userSpaceOnUse"><circle cx="24" cy="24" r="13" fill="${f}"/><circle cx="24" cy="24" r="8" fill="none" stroke="#f6ecd0" stroke-width="2"/><circle cx="24" cy="24" r="3" fill="#2f6b57"/>${[0, 90, 180, 270].map((a) => `<ellipse cx="24" cy="5" rx="3" ry="5" fill="#2f6b57" transform="rotate(${a + 45} 24 24)"/>`).join("")}</pattern>`;
    if (b.kind === "diamond") return `<pattern id="p" width="24" height="24" patternUnits="userSpaceOnUse"><path d="M12 0 L24 12 L12 24 L0 12Z" fill="none" stroke="${f}" stroke-width="1.5"/><circle cx="12" cy="12" r="2.4" fill="${f}"/></pattern>`;
    if (b.kind === "stripes") return `<pattern id="p" width="20" height="20" patternUnits="userSpaceOnUse" patternTransform="rotate(45)"><rect width="7" height="20" fill="${f}" opacity=".85"/><rect x="10" width="2" height="20" fill="${f}" opacity=".5"/></pattern>`;
    return `<pattern id="p" width="46" height="46" patternUnits="userSpaceOnUse"><polygon points="${star8(12, 12, 6, 0.45)}" fill="${f}"/><polygon points="${star8(34, 32, 4, 0.45)}" fill="${f}" opacity=".7"/><circle cx="36" cy="8" r="1.4" fill="${f}"/><circle cx="8" cy="36" r="1.2" fill="${f}"/></pattern>`;
  }

  function backSvg(b) {
    const light = b.kind === "suzani";
    const frame = light ? "#7a2a1e" : "#f3e3b8";
    return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 349">
      <defs><linearGradient id="bg" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="${b.bg[0]}"/><stop offset="1" stop-color="${b.bg[1]}"/></linearGradient>${backPattern(b)}</defs>
      <rect width="240" height="349" rx="18" fill="${frame}"/>
      <rect x="12" y="12" width="216" height="325" rx="10" fill="url(#bg)"/>
      <rect x="12" y="12" width="216" height="325" rx="10" fill="url(#p)" opacity="${light ? 1 : 0.55}"/>
      <rect x="20" y="20" width="200" height="309" rx="7" fill="none" stroke="${b.fg}" stroke-width="2" opacity=".8"/>
      <g transform="translate(120 174.5)"><circle r="44" fill="${b.bg[1]}" stroke="${b.fg}" stroke-width="3"/>
        <polygon points="${star8(0, 0, 32, 0.62)}" fill="${b.fg}"/><circle r="11" fill="${b.bg[1]}"/>
        <text y="5" text-anchor="middle" font-family="Georgia,serif" font-weight="700" font-size="15" fill="${b.fg}">K</text></g>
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
    tableSvg: (id) => tableSvg(TABLES.find((x) => x.id === id) || TABLES[0]),
    backSvg: (id) => backSvg(BACKS.find((x) => x.id === id) || BACKS[0]),
    tableUrl(id) { const k = "t:" + id; return cache[k] || (cache[k] = svgUrl(this.tableSvg(id))); },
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
