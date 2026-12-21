// KartaXona bezaklari: logo, maskotlar, stollar, karta orqa tomonlari va belgilar.
// Hammasi shu yerda SVG bilan chizilgan (tashqi rasm yo'q), shuning uchun ilova yengil qoladi.
// Stol va karta orqasi bir marta data-URL qilinadi va CSS fon sifatida keshlanadi.
(() => {
  "use strict";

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

  // ---------- stollar va karta orqalari ----------
  // Rasmlar: egasining Google Stitch loyihasi, tools/stitch.py assets/tables, assets/backs (WebP) ga o'tkazadi.
  // id lar eski (katalog va o'yinchilarda saqlangan bezaklar buzilmasin), nomlari yangi. felt: tik ekran chetlari uchun rang.
  const TABLES = [
    { id: "firuza", felt: ["#3b8f88", "#2a5652", "#10201f"] },
    { id: "zumrad", felt: ["#5a3a26", "#3c281e", "#150d08"] },
    { id: "anor", felt: ["#8a2a2e", "#4d1316", "#1c0607"] },
    { id: "tun", felt: ["#2e4a66", "#25343c", "#0b1218"] },
    { id: "yongoq", felt: ["#7a4e2a", "#5a381e", "#1f130a"] },
    { id: "qum", felt: ["#5a4c42", "#3b3532", "#141110"] },
    { id: "binafsha", felt: ["#2f4f86", "#2a3f5f", "#0c1422"] },
    { id: "kumush", felt: ["#6a3a2c", "#412622", "#170c0b"] },
  ];
  const BACKS = ["girih", "kok-girih", "ikat", "atlas", "suzani", "olmos", "yol", "tun"].map((id) => ({ id }));
  const ART_V = "18";
  const known = (list, id, def) => (list.some((x) => x.id === id) ? id : def);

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

  const NAMES = {
    "table:firuza": "Dengiz", "table:zumrad": "Bog‘", "table:anor": "Anor oltin", "table:tun": "Qish", "table:yongoq": "Soat",
    "table:qum": "Tog‘", "table:binafsha": "Samarqand", "table:kumush": "Choyxona",
    "back:girih": "Gilam", "back:kok-girih": "Toshkent", "back:ikat": "Muz", "back:atlas": "Bahor", "back:suzani": "Qasr",
    "back:olmos": "Samuray", "back:yol": "Ajdar", "back:tun": "Qirol" };
  window.ART = {
    TABLES, BACKS, MASCOTS, ICONS, star8,
    itemName: (id) => NAMES[id] || id,
    icon: (k) => ICONS[k] || "",
    logo, logoBadge,
    mascot: (k) => MASCOTS[k] || MASCOTS.tulki,
    tableUrl: (id, v) => `url('assets/tables/${known(TABLES, id, "firuza")}${v ? "-v" : ""}.webp?v=${ART_V}')`,
    backUrl: (id) => `url('assets/backs/${known(BACKS, id, "girih")}.webp?v=${ART_V}')`,
    // Yonboshlab yotgan karta orqasi (chap va o'ng raqiblar uchun).
    backUrlH: (id) => `url('assets/backs/${known(BACKS, id, "girih")}-h.webp?v=${ART_V}')`,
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
      // Stol rasmi oldindan yuklanadi: o'yinga kirganda bo'sh fon ko'rinmasin.
      const v = matchMedia("(orientation: portrait)").matches;
      const m = this.tableUrl(tableId || "firuza", v).match(/url\('(.+)'\)/);
      if (m) new Image().src = m[1];
    },
  };
})();
