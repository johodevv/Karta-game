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
  const BACKS = ["girih", "kok-girih", "ikat", "atlas", "suzani", "olmos", "yol", "tun", "dost"].map((id) => ({ id }));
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
    smile: P(`<circle cx="12" cy="12" r="9"/><path d="M8.5 14.5a4.5 4.5 0 007 0M9 9.5h.01M15 9.5h.01"/>`),
    nowifi: P(`<path d="M3 3l18 18M8.5 15.5a5 5 0 015-1M5 12a10 10 0 014-2.6M12 19h.01M15 10a10 10 0 014 2"/>`),
    shield: P(`<path d="M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z" fill="currentColor"/>`),
    sword: P(`<path d="M20 4l-9.5 9.5M20 4h-4L8.5 11.5l4 4L20 8zM5 14l5 5M7.5 16.5L4 20" stroke-width="2.4"/>`),
    hands: P(`<path d="M8 12l3 3a1.8 1.8 0 002.6-2.6M13.5 14.5l1.5 1.5a1.8 1.8 0 002.6-2.6L12 8l-3 2.5a2 2 0 01-2.6-3L10 4.5h5l5 4M3 8l4.5 6.5L11 18"/>`),
    crown: P(`<path d="M4 18h16M4 15L3 7l5 4 4-6 4 6 5-4-1 8z" fill="currentColor"/>`),
    play: P(`<path d="M7 4.5l12 7.5-12 7.5z" fill="currentColor"/>`),
    home: P(`<path d="M3.5 11.5L12 4l8.5 7.5"/><path d="M6 10v10h4.5v-5.5h3V20H18V10"/>`),
    send: P(`<path d="M20.5 4L3.5 11l6.5 2.6L12.8 20z" fill="currentColor"/><path d="M20 4.5l-9.7 9"/>`),
    friends: P(`<circle cx="8" cy="8" r="3.5"/><path d="M1.5 20a6.5 6.5 0 0113 0M18 8v6M15 11h6"/>`),
    fire: P(`<path d="M12 3c1 4 5 6 5 11a5 5 0 01-10 0c0-2 1-3 2-4 0 2 1 3 2 3 1-3-1-6 1-10z" fill="currentColor"/>`),
    bag: P(`<path d="M5 8h14l-1 12H6zM9 8V6a3 3 0 016 0v2"/>`),
    copy: P(`<rect x="8" y="8" width="12" height="12" rx="2"/><path d="M16 8V4H4v12h4"/>`),
    check: P(`<path d="M5 12.5l4.5 4.5L19 7.5" stroke-width="2.6"/>`),
    down: P(`<path d="M12 4v11M7 11l5 5 5-5M5 20h14" stroke-width="2.6"/>`),
    help: P(`<circle cx="12" cy="12" r="9"/><path d="M9.5 9.5a2.5 2.5 0 115 0c0 1.7-2.5 2-2.5 3.8M12 17h.01"/>`),
  };

  // ---------- rangli belgilar (48×48): pastki qator, sovg'a, mukofotlar ----------
  const G = (d) => `<svg viewBox="0 0 48 48" aria-hidden="true">${d}</svg>`;
  const BIG = {
    gift: G(`<path d="M8 22h32v17a3 3 0 01-3 3H11a3 3 0 01-3-3z" fill="#c9233f"/><path d="M8 22h16v20H11a3 3 0 01-3-3z" fill="#ee4560"/><rect x="5" y="15" width="38" height="9" rx="2.5" fill="#ff6b7f"/><path d="M20.5 15h7v27h-7z" fill="#ffd25e"/><path d="M24 15C18 3.5 8 7 12 12.5c2 2.5 7 2.5 12 2.5zM24 15C30 3.5 40 7 36 12.5c-2 2.5-7 2.5-12 2.5z" fill="none" stroke="#ffd25e" stroke-width="3.2" stroke-linejoin="round"/>`),
    friends: G(`<circle cx="31.5" cy="17" r="7.5" fill="#f2c193"/><path d="M24 15c0-6 4-9 8-8.5 5 .5 7.5 4 7 9-3-1-5-2.5-6.5-4.5-2 2.5-5 4-8.5 4z" fill="#6b3a1c"/><path d="M18 42c0-10 5.5-15.5 13.5-15.5S45 32 45 42z" fill="#f59e0b"/><circle cx="17" cy="19" r="8" fill="#ffd9a8"/><path d="M8.6 18.5C8 11 12 8.5 17.5 8.7c5.5.2 9 3.8 8 9.8-3-2-4.5-3-5.5-4.5-3 2.5-7 3.5-11.4 4.5z" fill="#2b2019"/><path d="M2.5 43c0-10 6-15.5 14.5-15.5S31.5 33 31.5 43z" fill="#17b8a2"/>`),
    phone: G(`<rect x="10" y="2" width="25" height="43" rx="6.5" fill="#3a2a1c"/><rect x="13" y="6.5" width="19" height="33" rx="2.5" fill="#79c7f2"/><path d="M13 25l19-9v21a2.5 2.5 0 01-2.5 2.5h-14A2.5 2.5 0 0113 37z" fill="#4fa6db"/><rect x="16" y="13" width="13" height="17" rx="2.5" fill="#fff"/><path d="M22.5 15.8c2.200 2.200 4 3.500 4 5.300a2.100 2.100 0 01-3.300 1.600c.1.800.4 1.400.9 1.900h-3.200c.5-.5.8-1.100.9-1.900a2.100 2.100 0 01-3.300-1.600c0-1.800 1.800-3.100 4-5.300z" fill="#1d1712"/><circle cx="35.5" cy="36.5" r="9" fill="#1fb457"/><path d="M35.5 32v9M31 36.5h9" stroke="#fff" stroke-width="3" stroke-linecap="round"/>`),
    tasks: G(`<rect x="8" y="7" width="32" height="37" rx="5" fill="#fff3d6"/><path d="M8 12a5 5 0 015-5h6v37h-6a5 5 0 01-5-5z" fill="#ffe3ad"/><rect x="16" y="3" width="16" height="8.5" rx="3" fill="#c98a2b"/><path d="M13.5 20.5l3.2 3.2 5.3-6.5M13.5 33l3.2 3.2 5.3-6.5" fill="none" stroke="#1fa45a" stroke-width="3.6" stroke-linecap="round" stroke-linejoin="round"/><path d="M27 21.5h8M27 34h8" stroke="#c3a679" stroke-width="3.2" stroke-linecap="round"/>`),
    league: G(`<path d="M13 3h9l4 13h-8z" fill="#e5484d"/><path d="M35 3h-9l-4 13h8z" fill="#3b82f6"/><circle cx="24" cy="29" r="15.5" fill="#e2951a"/><circle cx="24" cy="29" r="12" fill="#ffd25e"/><path d="M24 20l2.7 5.6 6.1.8-4.5 4.2 1.1 6.1L24 33.8l-5.4 2.9 1.1-6.1-4.5-4.2 6.1-.8z" fill="#c77c0c"/>`),
    trophy: G(`<path d="M12 11H5c0 8 3 12 9 13M36 11h7c0 8-3 12-9 13" fill="none" stroke="#d98d10" stroke-width="3.6" stroke-linecap="round"/><path d="M11 6h26v12a13 13 0 01-26 0z" fill="#ffc22e"/><path d="M11 6h9v24.3A13 13 0 0111 18z" fill="#ffe08a"/><path d="M20.5 30h7v8h-7z" fill="#d98d10"/><rect x="13" y="37" width="22" height="7" rx="2.5" fill="#8a5c16"/>`),
    shop: G(`<path d="M9 15h30l3 26a3 3 0 01-3 3H9a3 3 0 01-3-3z" fill="#7c4ddb"/><path d="M9 15h13l-2 29H9a3 3 0 01-3-3z" fill="#9a72ee"/><path d="M16 21v-7a8 8 0 0116 0v7" fill="none" stroke="#ffd25e" stroke-width="3.3" stroke-linecap="round"/><path d="M24 24c3 4 7.5 5.5 7.5 9 0 3.5-4.5 4-6 1.5.2 2 .8 3.2 2 4.5h-7c1.2-1.3 1.8-2.5 2-4.5-1.5 2.5-6 2-6-1.5 0-3.5 4.5-5 7.5-9z" fill="#ffd25e"/>`),
    admin: G(`<path d="M24 3l17 6v13c0 11-7 18.5-17 23C14 40.5 7 33 7 22V9z" fill="#1f6f8b"/><path d="M24 3v42C14 40.5 7 33 7 22V9z" fill="#2f93b4"/><path d="M16 24l6 6 11-13" fill="none" stroke="#ffe39a" stroke-width="4.2" stroke-linecap="round" stroke-linejoin="round"/>`),
    coins: G(`<ellipse cx="17" cy="36" rx="13" ry="6.5" fill="#a86a12"/><path d="M4 30h26v6H4z" fill="#a86a12"/><ellipse cx="17" cy="30" rx="13" ry="6.5" fill="#ffc22e"/><ellipse cx="17" cy="30" rx="9" ry="4" fill="#ffe08a"/><ellipse cx="31" cy="24" rx="13" ry="6.5" fill="#a86a12"/><path d="M18 18h26v6H18z" fill="#a86a12"/><ellipse cx="31" cy="18" rx="13" ry="6.5" fill="#ffc22e"/><ellipse cx="31" cy="18" rx="9" ry="4" fill="#ffe08a"/>`),
    crown: G(`<path d="M6 38h36v5H6z" fill="#c77c0c"/><path d="M5 14l9.5 9L24 7l9.5 16L43 14l-3 24H8z" fill="#ffc22e"/><path d="M5 14l9.5 9L24 7v31H8z" fill="#ffd96a"/><circle cx="24" cy="30" r="3.6" fill="#e5484d"/><circle cx="13.5" cy="32" r="2.4" fill="#2dd4bf"/><circle cx="34.5" cy="32" r="2.4" fill="#2dd4bf"/><circle cx="24" cy="6" r="3" fill="#ffe9a8"/><circle cx="5" cy="13" r="2.6" fill="#ffe9a8"/><circle cx="43" cy="13" r="2.6" fill="#ffe9a8"/>`),
    fire: G(`<path d="M25 3c2 8 13 12 13 25a14 14 0 01-28 0c0-6 3-9 5-13 1 4 2 6 5 7 1-7-1-12 5-19z" fill="#f4511e"/><path d="M25 20c1 4 6 6 6 13a7 7 0 01-14 0c0-3 1.5-5 3-7 .5 2 1 3 2.5 3.5.5-3 0-6 2.5-9.5z" fill="#ffc22e"/>`),
    swords: G(`<path d="M8 5l22 25-4 4L5 9V5zM40 5L18 30l4 4L43 9V5z" fill="#dfe6ee"/><path d="M8 5l22 25-2 2L5 7V5z" fill="#fff"/><path d="M12 30l7 7-3 3-3-2-5 5-3-3 5-5-2-3zM36 30l-7 7 3 3 3-2 5 5 3-3-5-5 2-3z" fill="#c98a2b"/>`),
    jester: G(`<path d="M12 35h24v2c0 5-5 9-12 9s-12-4-12-9z" fill="#ffd9a8"/><circle cx="19.5" cy="39.5" r="1.6" fill="#2a1a12"/><circle cx="28.5" cy="39.5" r="1.6" fill="#2a1a12"/><path d="M20.5 43c2 1.300 5 1.300 7 0" fill="none" stroke="#2a1a12" stroke-width="1.500" stroke-linecap="round"/><path d="M40 30c2-9 5-12 4-20-7 0-10 4-12 10-1-7-4-12-8-15v25z" fill="#7c4ddb"/><path d="M24 5c-4 3-7 8-8 15-2-6-5-10-12-10-1 8 2 11 4 20h16z" fill="#e5484d"/><rect x="7" y="28.500" width="34" height="7.500" rx="3.700" fill="#ffc22e"/><circle cx="4.500" cy="10" r="3.500" fill="#ffe08a"/><circle cx="24" cy="5" r="3.500" fill="#ffe08a"/><circle cx="43.500" cy="10" r="3.500" fill="#ffe08a"/>`),
    bolt: G(`<path d="M28 3L9 27h12l-3 18 21-26H26z" fill="#ffc22e"/><path d="M28 3L9 27h12z" fill="#ffe08a"/>`),
  };

  // Liga nishonlari: qalqon, har ligada o'z rangi; ustada toj.
  const LG = { bronze: ["#e3a06a", "#9a5526", 1], silver: ["#f1f4f8", "#8d99aa", 2], gold: ["#ffe28a", "#d08a14", 3], platinum: ["#a9f2e6", "#1f9488", 4], diamond: ["#bfe3ff", "#2f74e0", 5], master: ["#edc4ff", "#8b2fd6", 0] };
  function leagueBadge(k) {
    const [a, b, n] = LG[k] || LG.bronze;
    const star = (x, y, r) => `<polygon points="${star5(x, y, r)}" fill="${n === 1 ? "#fff6ea" : b}"/>`;
    const at = { 1: [[24, 25, 9]], 2: [[17, 25, 6], [31, 25, 6]], 3: [[24, 17, 5.5], [16, 29, 5.5], [32, 29, 5.5]], 4: [[17, 18, 5], [31, 18, 5], [17, 31, 5], [31, 31, 5]], 5: [[24, 14, 4.6], [14.5, 22, 4.6], [33.5, 22, 4.6], [18, 33, 4.6], [30, 33, 4.6]] }[n];
    const mid = at ? at.map((p) => star(...p)).join("") : `<path d="M12 33h24v4H12zM11.5 16l7 7L24 12l5.5 11 7-7-2.5 15h-20z" fill="#ffd25e" stroke="#5b1d92" stroke-width="1.2" stroke-linejoin="round"/>`;
    return `<svg viewBox="0 0 48 48" aria-hidden="true"><path d="M24 2l18 6.5V23c0 11.5-7.5 18.5-18 23C13.5 41.5 6 34.5 6 23V8.5z" fill="${b}"/><path d="M24 5.5l14.8 5.3V23c0 9.6-6 15.6-14.8 19.6C15.2 38.6 9.2 32.6 9.2 23V10.8z" fill="${a}"/><path d="M24 5.5v37.1C15.2 38.6 9.2 32.6 9.2 23V10.8z" fill="#fff" opacity=".16"/>${mid}</svg>`;
  }
  function star5(cx, cy, r) {
    const pts = [];
    for (let i = 0; i < 10; i++) { const a = (Math.PI / 5) * i - Math.PI / 2, k = i % 2 ? r * 0.44 : r; pts.push(`${R(cx + k * Math.cos(a))},${R(cy + k * Math.sin(a))}`); }
    return pts.join(" ");
  }

  // ---------- otiladigan narsalar: butun holati va tekkandagi izi ----------
  const PROPS = {
    tomato: G(`<circle cx="24" cy="28" r="17" fill="#d9291c"/><path d="M8 24a17 17 0 0132 0c-4-6-9-8-16-8S12 18 8 24z" fill="#f0503f"/><ellipse cx="16.5" cy="24" rx="4.5" ry="3" fill="#ff9d8c" transform="rotate(-28 16.5 24)"/><path d="M24 15c-5-1.5-9 0-11 3 4 .5 6 0 8-1 .5 3 1.5 5 3 7 1.5-2 2.5-4 3-7 2 1 4 1.5 8 1-2-3-6-4.5-11-3z" fill="#2f9e44"/><path d="M23 16c0-4 1-7 4-9" fill="none" stroke="#2b8a3e" stroke-width="3" stroke-linecap="round"/>`),
    egg: G(`<path d="M24 5c8 0 14.5 12 14.5 22A14.5 15 0 0124 43 14.5 15 0 019.5 27C9.5 17 16 5 24 5z" fill="#fbeedb"/><path d="M24 5c8 0 14.5 12 14.5 22 0 3-1 6-2.5 8.5C35 21 30 10 20 6c1.3-.7 2.6-1 4-1z" fill="#e8d2b0"/><ellipse cx="18" cy="18" rx="3.5" ry="6" fill="#fff" transform="rotate(18 18 18)"/>`),
    rose: G(`<path d="M24 26c0 8-1 13-3 19" fill="none" stroke="#2b8a3e" stroke-width="3.2" stroke-linecap="round"/><path d="M23 36c4-5 9-5 12-3-2 5-7 6-12 3zM22 40c-4-4-8-4-11-1 3 4 7 4 11 1z" fill="#37b24d"/><path d="M12 15c0-6 5-12 12-12s12 6 12 12c0 8-5 14-12 14S12 23 12 15z" fill="#c2183a"/><path d="M12 15c4 1 7 4 9 8 1-6 6-10 15-8 0 8-5 14-12 14S12 23 12 15z" fill="#e6294f"/><path d="M17 11c1-4 4-6 7-6s7 3 7 7-3 6-6 6-5-2-5-4 2-4 4-4 3 1 3 3" fill="none" stroke="#ff8fa6" stroke-width="2.2" stroke-linecap="round"/>`),
    kiss: G(`<path d="M3 23c6-3 9-9 15-9 3 0 4.5 2 6 2s3-2 6-2c6 0 9 6 15 9-6 9-12 14-21 14S9 32 3 23z" fill="#e01e4f"/><path d="M3 23c7 0 12 2.5 21 2.5S38 23 45 23c-6 9-12 14-21 14S9 32 3 23z" fill="#b80f3a"/><path d="M8 23c5-.5 11 1 16 1s11-1.5 16-1c-5 2.5-10 3.5-16 3.5S13 25.5 8 23z" fill="#5c0619"/><path d="M14 19c2-2 4-2.5 6-2" fill="none" stroke="#ff8fae" stroke-width="2.4" stroke-linecap="round"/>`),
    tea: G(`<path d="M7 21h34c0 11-6 18-13 18h-8C13 39 7 32 7 21z" fill="#f8fbff"/><path d="M7 21h34c-.1 2-.3 3.8-.8 5.5H7.8C7.3 24.8 7.1 23 7 21z" fill="#2456b8"/><path d="M13 23.7l2.5-1.5 2.5 1.5-2.5 1.5zM21.5 23.7l2.5-1.5 2.5 1.5-2.5 1.5zM30 23.7l2.5-1.5 2.5 1.5-2.5 1.5z" fill="#fff"/><path d="M20 39h8l1.5 4h-11z" fill="#dbe6f5"/><ellipse cx="24" cy="21" rx="17" ry="4" fill="#cfe0f5"/><ellipse cx="24" cy="21.3" rx="14" ry="2.9" fill="#a8762a"/><path d="M17 15c-2-3 2-4 0-8M25 14c-2-3 2-5 0-9M33 15c-2-3 2-4 0-8" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" opacity=".85"/>`),
    crown: BIG.crown,
  };
  const SPLATS = {
    tomato: G(`<path d="M24 5c3 5 6 3 10 1 0 5 2 6 7 7-3 4-2 6 4 9-6 2-6 4-4 9-5 0-7 2-8 8-4-3-6-2-9 5-2-6-5-7-9-4-1-6-3-7-8-7 2-5 2-7-4-10 5-2 6-5 4-9 5 0 6-2 6-7 4 3 8 3 11-2z" fill="#d9291c"/><path d="M22 14c5-2 11 2 12 8s-3 11-9 11-11-4-11-10c0-5 3-7.5 8-9z" fill="#f0503f"/><g fill="#ffe08a"><ellipse cx="20" cy="22" rx="1.6" ry="2.4"/><ellipse cx="27" cy="19" rx="1.6" ry="2.4" transform="rotate(30 27 19)"/><ellipse cx="28" cy="27" rx="1.6" ry="2.4" transform="rotate(-30 28 27)"/></g><path d="M16 40v5M33 36v7" stroke="#d9291c" stroke-width="3.4" stroke-linecap="round"/>`),
    egg: G(`<path d="M24 6c5 0 6 4 11 4s7 5 5 9 5 7 3 12-8 3-11 7-9 3-12 1-8 2-11-3 0-8-3-12 1-8 5-9 6-9 13-9z" fill="#fffdf4"/><path d="M24 6c5 0 6 4 11 4s7 5 5 9 5 7 3 12-8 3-11 7c2-6 5-10 3-16S30 10 18 9c1.7-1.8 3.5-3 6-3z" fill="#ece4d0"/><circle cx="23" cy="24" r="8.5" fill="#ffb81f"/><ellipse cx="20" cy="21" rx="3" ry="2" fill="#ffe08a" transform="rotate(-30 20 21)"/><path d="M15 37v7M31 36v8" stroke="#fffdf4" stroke-width="3.6" stroke-linecap="round"/>`),
  };
  const HEART = `<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 21C5 15.5 2 12 2 8a5.2 5.2 0 0110-2 5.2 5.2 0 0110 2c0 4-3 7.5-10 13z" fill="#ff4f7b"/></svg>`;
  // Birinchi o'yinda qayerni bosishni ko'rsatadigan barmoq.
  const FINGER = `<svg viewBox="0 0 48 60" aria-hidden="true"><path d="M17 31V8.5a4.5 4.5 0 019 0V26l12.5 3c3.6.9 5.5 3.6 5 7.2l-1.7 11.5c-.7 4.7-4 7.3-8.7 7.3H25c-3.3 0-5.6-1.3-7.6-3.9L6.8 38c-2.6-3.5 1.2-8 5-5.5z" fill="#fff" stroke="#3a2200" stroke-width="2.6" stroke-linejoin="round"/><path d="M26 26v7M32 28v6M38 30v5" stroke="#c9b9a0" stroke-width="2.2" stroke-linecap="round"/></svg>`;

  // ---------- botlar yuzi: oltita qahramon (kod bilan chizilgan, o'zimizniki) ----------
  const FACE_CACHE = {};
  const eyes = (x1, x2, y, brow, c) => `<g fill="#2a1a12"><circle cx="${x1}" cy="${y}" r="1.9"/><circle cx="${x2}" cy="${y}" r="1.9"/></g>
    <g fill="#fff"><circle cx="${x1 + 0.7}" cy="${y - 0.7}" r=".6"/><circle cx="${x2 + 0.7}" cy="${y - 0.7}" r=".6"/></g>
    <path d="M${x1 - 3.4} ${y - 4.4}q3.4 ${brow} 6.6 .4M${x2 - 3.2} ${y - 4}q3.3 ${brow - 0.4} 6.6 -.4" fill="none" stroke="${c}" stroke-width="1.7" stroke-linecap="round"/>`;
  const doppi = `<path d="M16.5 21.5C16 12 22.5 6.5 32 6.5S48 12 47.5 21.5C38 18.3 26 18.3 16.5 21.5z" fill="#14213f"/>
    <path d="M16.5 21.5c9.5-3.2 21.5-3.2 31 0l-.3-3c-9.5-3-21-3-30.4 0z" fill="#f4e6c4"/>
    <g fill="#f4e6c4"><path d="M24 15.5c-1.8-2.6.4-5.3 2.6-4.3-1 1-.4 3-2.6 4.3z"/><path d="M32 14.3c-1.9-2.5 0-5.3 2.3-4.5-.9 1.2-.2 3.2-2.3 4.5z"/><path d="M40.5 15.7c-2.2-2-.8-4.9 1.5-4.5-.7 1.2.4 3-1.5 4.5z"/></g>`;
  function man(o) {
    return `<path d="M8 64c1-12 10-17 24-17s23 5 24 17z" fill="${o.wear}"/><path d="M25 40h14v8q-7 6-14 0z" fill="${o.shade}"/>
      <path d="M24.5 47.5L32 57l7.5-9.5 3 2L33.5 62h-3L21.5 49.5z" fill="${o.trim}"/>
      <ellipse cx="17.3" cy="30" rx="3" ry="4.2" fill="${o.shade}"/><ellipse cx="46.7" cy="30" rx="3" ry="4.2" fill="${o.shade}"/>
      <path d="M18 23c0-9 6-14 14-14s14 5 14 14v8c0 8.5-7 14.5-14 14.5S18 39.5 18 31z" fill="${o.skin}"/>
      ${o.beard ? `<path d="M18 30c0 10 6 17.5 14 17.5S46 40 46 30c-1.5 5-4 6.5-6.5 6.7-2.5-1.7-12.5-1.7-15 0C22 36.5 19.5 35 18 30z" fill="${o.hair}"/>` : ""}
      <path d="M16.8 28c-1.8-13 5-20 15.2-20s17 7 15.2 20l-2.7-6c-6-2.2-19-2.2-25 0z" fill="${o.hair}"/>
      ${o.cap ? doppi : `<path d="M17 21c2-10 9-14 16-13 8 .5 13 5 14 13-4-3-8-5-13-5.5-1 2-3 3-5 3 .5-1 .5-2 0-3-4 .5-9 2.5-12 5.5z" fill="${o.hair}"/>`}
      ${eyes(26, 38, 29, -2.6, o.hair)}
      <path d="M32 29.5q-2 4.5 0.5 5" fill="none" stroke="${o.shade}" stroke-width="1.6" stroke-linecap="round"/>
      ${o.must ? `<path d="M25.5 38.3q3.5-3.3 6.5-1.3 3-2 6.5 1.3-3.5.8-6.5-.3-3 1.1-6.5.3z" fill="${o.hair}"/>` : ""}
      <path d="M27.5 ${o.must ? 40 : 38.8}q4.5 ${o.grin || 3.6} 9 0${o.teeth ? "z" : ""}" fill="${o.teeth ? "#fff" : "none"}" stroke="#8d4a35" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>`;
  }
  function woman(o) {
    return `${o.scarf ? `<path d="M12 40C9 17 19 5 32 5s23 12 20 35c-1 9-5 13-9 16H21c-4-3-8-7-9-16z" fill="${o.scarf}"/>` : `<path d="M13 47C9 20 18 6.5 32 6.5S55 20 51 47c-3 4-7 4-9 3H22c-2 1-6 1-9-3z" fill="${o.hair}"/>`}
      <path d="M9 64c1-11 10-16 23-16s22 5 23 16z" fill="${o.wear}"/><path d="M26 41h12v8q-6 5-12 0z" fill="${o.shade}"/>
      <path d="M18.5 25c0-8.5 6-13.5 13.5-13.5S45.5 16.5 45.5 25v6c0 8.5-6.5 14.5-13.5 14.5S18.5 39.5 18.5 31z" fill="${o.skin}"/>
      ${o.scarf ? `<path d="M17 30C15 15 23 8.5 32 8.5S49 15 47 30c-2.5-9-7.5-13.5-15-13.5S19.5 21 17 30z" fill="${o.scarf}"/><path d="M18.5 23.5c3-6.5 7.5-9.5 13.5-9.5s10.5 3 13.5 9.5" fill="none" stroke="${o.trim}" stroke-width="2" stroke-dasharray="2.5 2.5"/><path d="M21 47q11 8 22 0l2 5q-13 8-26 0z" fill="${o.scarf}"/>`
        : `<path d="M17.5 31C15 15 23 9 32 9s17 6 14.5 22c-1.5-7-4-11.5-9-14-4 4-12 6-16.5 6.5-2 2-3 4.5-3.5 7.5z" fill="${o.hair}"/>`}
      ${eyes(26.2, 37.8, 29.5, -3, o.hair)}
      <path d="M22.6 28.3l-1.7-1.1M41.4 28.3l1.7-1.1" stroke="#2a1a12" stroke-width="1.3" stroke-linecap="round"/>
      <g fill="#ef8f7f" opacity=".45"><circle cx="22.8" cy="34.5" r="2.6"/><circle cx="41.2" cy="34.5" r="2.6"/></g>
      <path d="M32 30.5q-1.4 3.6.6 4" fill="none" stroke="${o.shade}" stroke-width="1.5" stroke-linecap="round"/>
      <path d="M28 38.6q4-1.5 8 0-1.6 3.4-4 3.4t-4-3.4z" fill="#c8374a"/>
      ${o.ear ? `<g fill="${o.ear}"><circle cx="18" cy="37.5" r="1.7"/><circle cx="46" cy="37.5" r="1.7"/></g>` : ""}`;
  }
  const FACES = {
    Anvar: () => man({ skin: "#eabb8c", shade: "#cf9a68", hair: "#2b2019", wear: "#1f6f8b", trim: "#f4e6c4", cap: true, must: true }),
    Jasur: () => man({ skin: "#f0c79c", shade: "#d6a376", hair: "#3a2618", wear: "#c2410c", trim: "#ffe2b8", teeth: true, grin: 5 }),
    Bekzod: () => man({ skin: "#dba878", shade: "#bd8757", hair: "#1c1511", wear: "#3f6212", trim: "#ecfccb", cap: true, beard: true }),
    Dilnoza: () => woman({ skin: "#f4cda6", shade: "#dcaa80", hair: "#2a1b14", wear: "#be185d", trim: "#fff", ear: "#ffc93c" }),
    Malika: () => woman({ skin: "#efc299", shade: "#d49d70", hair: "#2a1b14", wear: "#6d28d9", trim: "#ffe39a", scarf: "#0e9aa7" }),
    Nodira: () => woman({ skin: "#f2c8a0", shade: "#d8a478", hair: "#6b3a1c", wear: "#0f766e", trim: "#fff", ear: "#e2e8f0" }),
  };
  function botFace(name) {
    if (!FACES[name]) return "";
    return (FACE_CACHE[name] = FACE_CACHE[name] || `<svg class="bf" viewBox="0 0 64 64" aria-hidden="true">${FACES[name]()}</svg>`);
  }

  // `url('...')` dagi rasmni keshga yuklaydi; yuklanmasa ham va'da tugaydi.
  const load = (url) => new Promise((ok) => {
    const im = new Image();
    im.onload = im.onerror = ok;
    im.src = url.slice(5, -2);
  });

  window.ART = {
    TABLES, BACKS, MASCOTS, ICONS, star8,
    icon: (k) => ICONS[k] || "",
    big: (k) => BIG[k] || "",
    prop: (k) => PROPS[k] || "",
    splat: (k) => SPLATS[k] || "",
    HEART, FINGER, leagueBadge,
    logo, logoBadge, botFace,
    mascot: (k) => MASCOTS[k] || MASCOTS.tulki,
    tableUrl: (id, v) => `url('assets/tables/${known(TABLES, id, "firuza")}${v ? "-v" : ""}.webp?v=${ART_V}')`,
    backUrl: (id) => `url('assets/backs/${known(BACKS, id, "girih")}.webp?v=${ART_V}')`,
    // Yonboshlab yotgan karta orqasi (chap va o'ng raqiblar uchun).
    backUrlH: (id) => `url('assets/backs/${known(BACKS, id, "girih")}-h.webp?v=${ART_V}')`,
    // Kichik nusxalar (5–19 KB): do'kon va sovg'a suratchalari, stolda esa to'liq rasm yetib kelguncha
    // uning ostida turadi. Sekin internetda ham stol va kartalar darhol ko'rinadi.
    tableThumb: (id) => `url('assets/tables/${known(TABLES, id, "firuza")}-s.webp?v=${ART_V}')`,
    backThumb: (id, h) => `url('assets/backs/${known(BACKS, id, "girih")}${h ? "-hs" : "-s"}.webp?v=${ART_V}')`,
    // Tanlangan stol va karta orqasini CSS o'zgaruvchilariga yozadi.
    apply(tableId, backId) {
      const st = document.documentElement.style;
      st.setProperty("--table-bg", this.tableUrl(tableId));
      st.setProperty("--table-bg-s", this.tableThumb(tableId));
      st.setProperty("--table-bg-v", this.tableUrl(tableId, true));
      // Tik ekranda stol rasmi bo'yiga yetmaydi: tepasi va pasti shu movut rangida.
      const tp = TABLES.find((x) => x.id === (tableId || "firuza")) || TABLES[0];
      st.setProperty("--felt1", tp.felt[1]);
      st.setProperty("--felt2", tp.felt[2]);
      st.setProperty("--back-bg", `${this.backUrl(backId)}, ${this.backThumb(backId)}`);
      st.setProperty("--back-bg-h", `${this.backUrlH(backId)}, ${this.backThumb(backId, true)}`);
      const now = `${tableId} ${backId}`;
      if (this.skin === now) return;
      Object.assign(this, { skin: now, table: tableId, back: backId });
      // Suratchalar darhol: bosh sahifadan tez o'yinga kirgan odam ham tayyor stolni ko'radi.
      [this.tableThumb(tableId), this.backThumb(backId), this.backThumb(backId, true)].forEach(load);
      if (this.warmed) this.warm();
    },
    // Tanlangan stol va karta orqasi oldindan yuklanadi: o'yinga kirganda bo'sh fon ko'rinmasin.
    // Tik nusxa faqat tor oynada kerak (telefon tik tursa ham ilova yotiq chiziladi).
    // Qaytadi: hammasi yuklangach (yoki yuklanmasligi ma'lum bo'lgach) tugaydigan va'da.
    warm() {
      this.warmed = true;
      const port = document.documentElement.classList.contains("port");
      return Promise.all([this.backUrl(this.back), this.backUrlH(this.back), this.tableUrl(this.table, port)].map(load));
    },
  };
})();
