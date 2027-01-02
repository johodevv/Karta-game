// KartaXona Mini App mijozi. Qurish bosqichi yo'q: oddiy JavaScript.
// Server hakam: mijoz faqat ko'rsatadi va yurish so'rovini yuboradi.
// Protokol: crates/server/README.md.
(() => {
  "use strict";

  // telegram-web-app.js oddiy brauzerda ham WebApp obyektini yaratadi: haqiqiy Telegram'ni ajratamiz.
  const TG = window.Telegram && window.Telegram.WebApp;
  const tg = TG && (TG.initData || (TG.platform && TG.platform !== "unknown")) ? TG : null;
  const $app = document.getElementById("app");
  const $modal = document.getElementById("modal-root");
  const $toast = document.getElementById("toast");
  const $banner = document.getElementById("banner");
  const query = new URLSearchParams(location.search);
  const BUILD = (/[?&]v=(\w+)/.exec((document.currentScript && document.currentScript.src) || "") || [])[1]; // sahifa versiyasi (index.html)

  // ---------- kichik yordamchilar ----------
  const store = {
    get(k) { try { return JSON.parse(localStorage.getItem("kx." + k)); } catch { return null; } },
    set(k, v) { try { localStorage.setItem("kx." + k, JSON.stringify(v)); } catch { /* maxfiy rejim */ } },
    del(k) { try { localStorage.removeItem("kx." + k); } catch { /* */ } },
  };
  const esc = (s) => String(s ?? "").replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
  const enc = encodeURIComponent;
  const haptic = (kind) => {
    try {
      const h = tg && tg.HapticFeedback;
      if (!h) return;
      if (kind === "select") h.selectionChanged();
      else if (kind === "turn" || kind === "success" || kind === "error") h.notificationOccurred(kind === "turn" ? "success" : kind);
      else h.impactOccurred(kind || "light");
    } catch { /* eski Telegram */ }
  };

  // ---------- ovoz: hammasi shu yerda WebAudio bilan yasaladi (fayl yo'q) ----------
  let audio = null, hiss = null, master = null;
  window.KXYAudio = paused => { if (audio) { if (paused) audio.suspend(); else if (soundOn) audio.resume().catch(() => {}); } };
  let soundOn = store.get("sound") !== false;
  function ac() {
    if (!audio) {
      const A = window.AudioContext || window.webkitAudioContext;
      if (!A) return null;
      audio = new A();
      master = audio.createGain();
      master.gain.value = 0.55;
      master.connect(audio.destination);
      // Bir soniyalik shovqin: kartaning shitirlashi va stolga urilishi shundan kesib olinadi.
      hiss = audio.createBuffer(1, audio.sampleRate, audio.sampleRate);
      const d = hiss.getChannelData(0);
      for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
    }
    if (audio.state === "suspended" && !document.hidden) audio.resume();
    return audio;
  }
  // Telefon ovozni faqat barmoq tekkandan keyin yoqadi: birinchi bosishda tayyorlab qo'yamiz.
  addEventListener("pointerdown", function un() {
    try { if (!soundOn || !ac() || audio.state === "running") removeEventListener("pointerdown", un, true); } catch { /* ovozsiz brauzer */ }
  }, true);
  // Bitta tovush: osc (to'lqin) yoki shovqin (f0 dan f1 ga suriladigan filtr orqali), tez ko'tarilib so'nadi.
  function voice(o) {
    try {
      const a = ac();
      if (!a) return;
      const t0 = a.currentTime + 0.005 + (o.at || 0), end = t0 + o.dur;
      const g = a.createGain();
      g.gain.setValueAtTime(0.0001, t0);
      g.gain.linearRampToValueAtTime(o.vol, t0 + Math.min(o.rise || 0.004, o.dur / 3));
      g.gain.exponentialRampToValueAtTime(0.0001, end);
      let src, pitch;
      if (o.noise) {
        src = a.createBufferSource();
        src.buffer = hiss;
        const f = a.createBiquadFilter();
        f.type = o.noise;
        f.Q.value = o.q || 0.8;
        pitch = f.frequency;
        src.connect(f).connect(g);
      } else {
        src = a.createOscillator();
        src.type = o.type || "sine";
        pitch = src.frequency;
        src.connect(g);
      }
      pitch.setValueAtTime(o.f, t0);
      if (o.to) pitch.exponentialRampToValueAtTime(o.to, end);
      g.connect(master);
      if (o.noise) src.start(t0, Math.random() * (0.95 - o.dur)); else src.start(t0);
      src.stop(end + 0.02);
    } catch { /* ovozsiz brauzer */ }
  }
  const bell = (f, at, vol, dur) => { voice({ f, at, vol, dur }); voice({ f: f * 2.01, at, vol: vol * 0.35, dur: dur * 0.6 }); };
  const SOUNDS = {
    // karta: qog'oz shitirlashi va stolga tegishi
    card() { voice({ noise: "bandpass", f: 3400, to: 1300, dur: 0.06, vol: 0.5 }); voice({ f: 165, to: 70, dur: 0.075, vol: 0.4 }); },
    // kesdi: qattiqroq «shap»
    cut() { voice({ noise: "bandpass", f: 2700, to: 700, dur: 0.09, vol: 0.95, q: 0.6 }); voice({ f: 220, to: 55, dur: 0.14, vol: 0.75 }); voice({ noise: "highpass", f: 5200, dur: 0.03, vol: 0.2 }); },
    drop() { voice({ noise: "bandpass", f: 1900, to: 700, dur: 0.1, vol: 0.32 }); voice({ f: 120, to: 60, dur: 0.05, vol: 0.14 }); },
    deal() { voice({ noise: "bandpass", f: 4300, to: 2100, dur: 0.05, vol: 0.3, q: 1.1 }); },
    sweep() { voice({ noise: "bandpass", f: 700, to: 2600, dur: 0.28, vol: 0.32, q: 0.6, rise: 0.09 }); },
    hit() { voice({ noise: "lowpass", f: 2200, to: 260, dur: 0.16, vol: 0.7 }); voice({ f: 340, to: 80, dur: 0.17, vol: 0.4 }); },
    turn() { bell(660, 0, 0.16, 0.22); bell(990, 0.11, 0.15, 0.3); },
    win() { [523, 659, 784, 1047].forEach((f, i) => bell(f, i * 0.11, 0.17, 0.35)); [1047, 1319, 1568].forEach((f) => bell(f, 0.5, 0.1, 0.9)); },
    lose() { [392, 330, 262].forEach((f, i) => voice({ f, at: i * 0.17, dur: 0.34, vol: 0.16, type: "triangle", rise: 0.02 })); },
    coin() { voice({ f: 988, dur: 0.08, vol: 0.09, type: "square" }); voice({ f: 1319, at: 0.07, dur: 0.2, vol: 0.09, type: "square" }); },
    chat() { bell(740, 0, 0.12, 0.12); },
    tick() { voice({ f: 1200, dur: 0.04, vol: 0.3, type: "triangle" }); },
    error() { voice({ f: 170, to: 120, dur: 0.2, vol: 0.16, type: "sawtooth" }); },
    // otilgan narsalar: uchishi, pachoqlanishi, bo'sa, gul va toj
    whoosh() { voice({ noise: "bandpass", f: 500, to: 2100, dur: 0.26, vol: 0.22, q: 0.7, rise: 0.1 }); },
    splat() { voice({ noise: "lowpass", f: 1900, to: 180, dur: 0.22, vol: 0.95 }); voice({ f: 210, to: 52, dur: 0.16, vol: 0.5 }); voice({ noise: "bandpass", f: 900, to: 300, at: 0.09, dur: 0.12, vol: 0.4 }); },
    crack() { voice({ noise: "highpass", f: 3400, dur: 0.035, vol: 0.5 }); voice({ noise: "lowpass", f: 1500, to: 220, at: 0.03, dur: 0.2, vol: 0.7 }); },
    kiss() { voice({ f: 520, to: 1500, dur: 0.07, vol: 0.2 }); voice({ noise: "bandpass", f: 2600, to: 5200, at: 0.06, dur: 0.05, vol: 0.35 }); bell(1175, 0.16, 0.1, 0.3); },
    cup() { bell(2093, 0, 0.12, 0.22); bell(2637, 0.07, 0.08, 0.3); voice({ f: 300, to: 140, dur: 0.06, vol: 0.25 }); },
    spark() { [1047, 1319, 1568, 2093].forEach((f, i) => bell(f, i * 0.06, 0.1, 0.32)); },
    call() { [784, 1047, 784, 1047].forEach((f, i) => bell(f, i * 0.16, 0.16, 0.24)); },
    combo() { [659, 784, 988, 1319].forEach((f, i) => bell(f, i * 0.085, 0.17, 0.3)); voice({ noise: "bandpass", f: 900, to: 5200, dur: 0.5, vol: 0.16, rise: 0.3 }); },
  };
  function sfx(kind) { if (soundOn && !document.hidden && SOUNDS[kind]) SOUNDS[kind](); }

  if (window.FX) FX.onSound(sfx);

  // ---------- tillar ----------
  const YANDEX = window.KARTAXONA_PLATFORM === "yandex";
  const MULTI = !!window.KXMulti && KXMulti.enabled();
  const mt = key => esc(KXMulti.text(lang, key));
  function syncOrientationPrompt() {
    if (!MULTI) return;
    let prompt = document.getElementById("kx-rotate");
    const want = KXMulti.orientation();
    const mobile = tg ? /^(android|ios)$/.test(tg.platform) : matchMedia("(pointer: coarse)").matches;
    const mismatch = want && (want === "portrait") !== (KXV.V.h > KXV.V.w);
    if (!prompt && mobile && mismatch) {
      prompt = document.createElement("div"); prompt.id = "kx-rotate";
      prompt.setAttribute("role", "dialog"); prompt.setAttribute("aria-modal", "true");
      document.body.appendChild(prompt);
    }
    if (prompt) {
      prompt.hidden = !(mobile && mismatch);
      if (!prompt.hidden) prompt.innerHTML = `<i class="kx-phone ${want}" aria-hidden="true"></i><h2>${mt("rotate")}</h2><p>${mt("rotateHint")}</p><button data-act="orientation" data-v="${want === "portrait" ? "landscape" : "portrait"}">${mt(want === "portrait" ? "landscape" : "portrait")}</button>`;
    }
  }
  const LANGS = YANDEX ? ["ru", "en"] : ["uz", "ru", "en"];
  function detectLang() {
    const saved = store.get("lang");
    if (LANGS.includes(saved)) return saved;
    const code = ((tg && tg.initDataUnsafe && tg.initDataUnsafe.user && tg.initDataUnsafe.user.language_code) || navigator.language || "").toLowerCase();
    return code.startsWith("ru") ? "ru" : YANDEX ? "en" : "uz";
  }
  let lang = detectLang();
  const YX_TEXT = {
    en: { name:"Choose a nickname", hint:"Use 2–24 characters. Your real name is not required.", save:"Save", rename:"Change nickname", auth:"Save to Yandex account", benefit:"Continue with your coins, level and items on another device. Signing in is optional.", saved:"Progress linked to Yandex", failed:"Could not save. Please try again.", conflict:"This account already has saved progress", conflictHint:"Choose which game to continue. Coins will not be combined. Your guest game stays on this device.", load:"Load saved game", cancel:"Continue as guest", backup:"Restore guest game", wait:"Saving…" },
    ru: { name:"Выберите никнейм", hint:"От 2 до 24 символов. Настоящее имя не требуется.", save:"Сохранить", rename:"Изменить никнейм", auth:"Сохранить в аккаунт Яндекса", benefit:"Продолжайте с монетами, уровнем и предметами на другом устройстве. Вход необязателен.", saved:"Прогресс привязан к Яндексу", failed:"Не удалось сохранить. Попробуйте ещё раз.", conflict:"В аккаунте уже есть прогресс", conflictHint:"Выберите игру для продолжения. Монеты не суммируются. Гостевая игра останется на этом устройстве.", load:"Загрузить сохранённую игру", cancel:"Продолжить как гость", backup:"Вернуться к гостевой игре", wait:"Сохраняем…" }
  };
  const yxt = k => YX_TEXT[lang === "ru" ? "ru" : "en"][k];

  function t(key, vars) {
    const D = window.I18N || {};
    let s = (D[lang] && D[lang][key]) ?? (D.en && D.en[key]) ?? key;
    if (vars) s = s.replace(/\{(\w+)\}/g, (_, k) => (vars[k] ?? ""));
    return s;
  }

  // ---------- kartalar ----------
  const SUITS = { S: "♠", H: "♥", D: "♦", C: "♣" };
  const RANKS = ["6", "7", "8", "9", "10", "J", "Q", "K", "A"];
  const BURA_STRENGTH = { 6: 0, 7: 1, 8: 2, 9: 3, J: 4, Q: 5, K: 6, 10: 7, A: 8 };
  const rank = (c) => c.slice(0, -1);
  const suit = (c) => c.slice(-1);
  const durakRank = (c) => RANKS.indexOf(rank(c));
  const buraRank = (c) => BURA_STRENGTH[rank(c)];
  function sortHand(cards, trumpSuit, strength) {
    const order = ["S", "H", "C", "D"].filter((s) => s !== trumpSuit).concat(trumpSuit);
    return cards.slice().sort((a, b) => order.indexOf(suit(a)) - order.indexOf(suit(b)) || strength(a) - strength(b));
  }
  const CARD_V = "25"; // karta yuzlari o'zgarganda oshiriladi (kesh)
  // small: 144 px nusxa, bosh sahifa va qoidalardagi mayda kartalar uchun (to'liq rasm 4 marta og'ir).
  const cardSrc = (c, small) => `assets/cards/${faceKey(c, small)}.webp?v=${CARD_V}`;
  // Karta hech qachon oppoq bo'lmaydi: rasm hali yetib kelmagan (`noimg`) yoki yuklanmagan (`bad`) bo'lsa raqam va
  // mast turadi. Rasm kelishi bilan ular olib tashlanadi, yuklanmagani esa yana bir necha marta so'raladi.
  const seen = new Set(), faceKey = (c, small) => (small ? "s/" : "") + c;
  const faceOf = (im) => im.tagName === "IMG" && (/assets\/cards\/([\w/]+)\.webp/.exec(im.src) || [])[1];
  document.addEventListener("load", (e) => {
    const c = faceOf(e.target);
    if (!c) return;
    seen.add(c);
    e.target.parentNode.classList.remove("noimg", "bad");
  }, true);
  document.addEventListener("error", (e) => {
    const im = e.target;
    if (!faceOf(im)) return;
    im.parentNode.classList.add("bad");
    im.tries = (im.tries || 0) + 1;
    if (im.tries < 6) setTimeout(() => { if (im.isConnected) im.src = im.src; }, 1500 * im.tries);
  }, true);
  const noImg = (c, small) => (seen.has(faceKey(c, small)) ? "" : " noimg");
  const cardImg = (c, small) => `<b class="ix${"HD".includes(suit(c)) ? " r" : ""}">${rank(c)}<i>${SUITS[suit(c)]}</i></b><i class="ix-c${"HD".includes(suit(c)) ? " r" : ""}">${SUITS[suit(c)]}</i><img src="${cardSrc(c, small)}" alt="" draggable="false" loading="eager">`;
  const miniCard = (c, style) => `<i class="card${noImg(c, true)}"${style ? ` style="${style}"` : ""}>${cardImg(c, true)}</i>`;
  // O'yin rasmlari oldindan yuklab qo'yiladi: bosh sahifa chiqqandan keyin yoki stolga kirganda. Bir marta.
  // Avval stol va karta orqalari, keyin 36 ta karta yuzi uchtadan: ekranda turgan rasmlar navbat kutmasin.
  function preloadGame() {
    if (window.__kxCards) return;
    const keep = (window.__kxCards = []), rest = [];
    for (const r of RANKS) for (const su of "SHDC") rest.push(r + su);
    const next = () => {
      const c = rest.shift();
      if (!c) return;
      const im = new Image();
      im.decoding = "async";
      im.fetchPriority = "low";
      im.onload = () => { seen.add(c); next(); };
      im.onerror = next;
      im.src = cardSrc(c);
      keep.push(im);
    };
    const go = () => { if (!keep.length) for (let i = 0; i < 3; i++) next(); };
    ART.warm().then(go);
    setTimeout(go, 8000); // rasmlardan biri javobsiz osilib qolsa ham kutib o'tirilmaydi
  }

  // Bura: javob to'plami eng kuchli to'plamni yopadimi (core::bura::set_beats bilan bir xil).
  function buraBeats(a, d, trumpSuit) {
    return suit(a) === suit(d) ? buraRank(a) > buraRank(d) : suit(a) === trumpSuit;
  }
  // Javob kartalari qaysi kartani kesgani: kesilayotgan to'plam tartibida qaytadi (i-javob i-kartani kesadi).
  // Avval o'sha mastdagi eng yaqin kattaroq karta, bo'lmasa kozir. Hammasini kesolmasa null.
  function cutOrder(resp, best, trumpSuit) {
    if (!resp || !best || !resp.length || resp.length !== best.length) return null;
    let top = null, max = -1;
    const used = [], out = [];
    const go = (i, sum) => {
      if (i === best.length) { if (sum > max) { max = sum; top = out.slice(); } return; }
      for (let j = 0; j < resp.length; j++) {
        if (used[j] || !buraBeats(resp[j], best[i], trumpSuit)) continue;
        used[j] = true;
        out[i] = resp[j];
        go(i + 1, sum + (suit(resp[j]) === suit(best[i]) ? 100 - buraRank(resp[j]) + buraRank(best[i]) : 0));
        used[j] = false;
      }
    };
    go(0, 0);
    return top;
  }
  const setBeats = (resp, best, trumpSuit) => !!cutOrder(resp, best, trumpSuit);
  // Qo'ldagi kartalardan eng arzon kesadigan to'plam (kozir va ochkoli kartalar tejaladi). `must`: shu karta kirsin.
  function cheapestCut(hand, best, trumpSuit, must) {
    let top = null, min = Infinity;
    const k = best.length, pick = [];
    const go = (from) => {
      if (pick.length === k) {
        if (must && !pick.includes(must)) return;
        if (!cutOrder(pick, best, trumpSuit)) return;
        const cost = pick.reduce((n, c) => n + buraRank(c) + (suit(c) === trumpSuit ? 20 : 0), 0);
        if (cost < min) { min = cost; top = pick.slice(); }
        return;
      }
      for (let i = from; i < hand.length; i++) { pick.push(hand[i]); go(i + 1); pick.pop(); }
    };
    go(0);
    return top;
  }
  const durakBeats = (w, a, trumpSuit) => (suit(w) === suit(a) ? durakRank(w) > durakRank(a) : suit(w) === trumpSuit);

  // ---------- holat ----------
  const S = {
    me: null,
    live: false,      // server shu ochilishda meni tanidi (ungacha bosh sahifa xotiradan chizilgan bo'lishi mumkin)
    conn: "connecting",
    authError: null,
    config: store.get("cfg") || { bot: null, app: null },
    table: null,
    leftCode: null,
    screen: "home",
    entryGame: "bura",
    handPan: 0,
    game: store.get("game") === "durak" ? "durak" : "bura",
    setup: Object.assign({ players: 2, penalty_limit: 12, closed_discards: false, passing: false, teams: false, stake: 100 }, store.get("setup") || {}),
    priv: false,      // ochilayotgan stol faqat do'stlar uchun
    openList: null,
    online: 0,        // ilovadagi odamlar soni
    sel: [],
    busy: null,
    lastReq: 0,
    modal: null,
    pendingJoin: null,
    afterOpen: null,  // stol ochilgach: { share } yoki { call: o'yinchi }
    hold: null,       // raqib kutib turgan onlayn stol (men shu paytda bot bilan o'ynayapman)
    holdWait: null,   // qayta ulanganda shu stolga ham qaytamiz
    peek: false,      // oxirgi qo'l qayta ko'rsatilyapti
    deadlineAt: 0,
    deadlineTotal: 0,
    deadlineKey: "",
    wallet: null,
    history: null,
    admin: null,      // "owner" | "admin" | null
    panel: null,      // server yuborgan admin panel holati
    adminTab: "live",
    live_: null,      // admin: hozirgi stollar
    insight: null,    // admin: kunlar va o'yinchilar hisobi
    found: null,      // admin qidiruv natijasi
    tasks: null,
    league: null,
    leagueGame: store.get("game") === "durak" ? "durak" : "bura",
    form: { btop: "1000000", ball: "100000" }, // kiritish maydonlari
    tours: null,      // turnirlar ro'yxati
    tour: null,       // ochiq turnir (batafsil)
    tourId: null,
    tourSet: store.get("tourSet") || { game: "bura", size: 8, fee: 0, delay: 15, official: false },
    shop: null,       // do'kon ro'yxati
    profile: null,    // daraja, tajriba, tanlangan bezaklar
    shopTab: "table",
    tryOn: {},        // do'konda ko'rib turilgan bezak (tur bo'yicha)
    friends: null,    // do'stlar ekrani
    ref: null,        // meni kim taklif qilgan va mukofotgacha qolgan yo'l
    called: {},       // chaqirilgan do'stlar: raqam -> javob
    opened: {},       // ochib ko'rilgan kanallar (vazifa raqami)
    visit: null,      // kanalga ketgan: { task, at }; qaytganda obuna o'zi tekshiriladi
    icon: null,       // telefon ekranidagi belgi: "missed" | "unknown" | "added" | "unsupported"
    iconTask: null,   // uning mukofoti: { reward, done }
    iconAsk: 0,       // Telegram so'rab turibdi (qachon bosilgani)
    iconGot: false,   // mukofot shu ochilishda olindi (keyingi safar qator umuman chiqmaydi)
    news: 0,          // ko'rilmagan do'st xabarlari
    battle: undefined, // viloyatlar jangi (null: jang yo'q)
    btTab: "regions",
    btSel: null,      // xaritada yoki ro'yxatda belgilangan viloyat
    btWait: null,     // server javobi kutilayotgan tanlov
    btDays: 15,       // ega: yangi jang muddati
    fresh: false,     // birinchi marta jang havolasi bilan kirgan: avval viloyat, keyin o'yin tanlaydi
    card: null,       // mening kartochkam
    after: {},        // oxirgi tugagan o'yin: xp, rating, done, quests, ref (natija oynasi uchun)
    chatOff: !!store.get("chatOff"),
    chatOpen: false,
    bubbles: {},      // o'rin -> { text, until }
  };
  const skinId = (item) => String(item || "").split(":")[1];
  function applySkins() {
    if (window.ART && S.profile) ART.apply(skinId(S.profile.table), skinId(S.profile.back));
  }

  // ---------- tangalar ----------
  // Onlayn stol faqat tikish bilan (bot bilan mashq tekin). Server ham shu ro'yxatni tekshiradi (bank.rs STAKES).
  const STAKES = [100, 500, 1000, 5000, 10000, 50000, 100000, 500000, 1000000, 5000000, 10000000, 50000000, 100000000];
  const COMMISSION = 5; // foiz (bank.rs COMMISSION_PERCENT)
  const fmt = (n) => String(Math.abs(n)).replace(/\B(?=(\d{3})+(?!\d))/g, "\u202f");
  const cutNum = (n) => String(n < 10 ? Math.floor(n * 100) / 100 : n < 100 ? Math.floor(n * 10) / 10 : Math.floor(n));
  const short = (n) => (n >= 1e9 ? cutNum(n / 1e9) + "B" : n >= 1e6 ? cutNum(n / 1e6) + "M" : n >= 1000 ? cutNum(n / 1000) + "K" : String(n));
  // Hisob: tor ekranda katta sonlar qisqaradi, sarlavha sig'ib tursin.
  const money = (n) => (n >= (KXV.w() < 760 ? 1e6 : 1e8) ? short(n) : fmt(n));
  const coin = (n, cls, plus) => `<span class="coins ${cls || ""}"><i class="coin"></i>${n < 0 ? "−" : plus && n ? "+" : ""}${fmt(n)}</span>`;
  const coinShort = (n, cls) => `<span class="coins ${cls || ""}"><i class="coin"></i>${short(n)}</span>`;
  function setWallet(w) {
    S.wallet = w ? Object.assign({}, w, { at: Date.now() }) : null;
  }
  const balance = () => (S.wallet ? S.wallet.balance : 0);
  // Oltin a'zolik tugashigacha qolgan soniya.
  const goldLeft = () => (S.wallet && S.wallet.gold_left_s ? Math.max(0, S.wallet.gold_left_s - Math.floor((Date.now() - S.wallet.at) / 1000)) : 0);
  function setBalance(n) {
    if (S.wallet) S.wallet.balance = n; else setWallet({ balance: n, daily_ready: false, daily_in_s: 0, daily_amount: 0 });
  }
  // Qolgan vaqt: eng katta birlikning o'zi yetarli ("5 soat qoldi").
  const span = (s) => (s >= 172800 ? t("days_n", { n: Math.floor(s / 86400) }) : s >= 3600 ? t("hours_n", { n: Math.floor(s / 3600) }) : t("mins_n", { n: Math.max(1, Math.floor(s / 60)) }));
  function dailyLeft() {
    const w = S.wallet;
    return !w || w.daily_ready ? "" : span(Math.max(0, w.daily_in_s - Math.floor((Date.now() - w.at) / 1000)));
  }
  // Tanlangan tikish hamyondan katta bo'lsa, qurbi yetadigan eng yaqini olinadi (0 — tanga yetmaydi).
  function myStake() {
    const ok = STAKES.filter((v) => v <= balance());
    return ok.includes(S.setup.stake) ? S.setup.stake : ok.filter((v) => v <= (S.setup.stake || 0)).pop() || ok[0] || 0;
  }
  // Bank qanday bo'linadi (server table.rs qoidasi): Bura 3–4 kishida o'rinlar bo'yicha, Durakda qolganidan boshqa hammaga teng.
  function prizes(game, n, teams, stake) {
    const pot = Math.floor((stake * n * (100 - COMMISSION)) / 100);
    if (game === "durak") return [[Math.floor(pot / (n - 1)), n - 1]];
    if (teams) return [[Math.floor(pot / 2), 2]];
    return (n === 2 ? [100] : n === 3 ? [60, 40] : [50, 30, 20]).map((w) => [Math.floor((pot * w) / 100), 1]);
  }

  // ---------- ulanish ----------
  let ws = null;
  let retry = 0;
  let retryTimer = 0;
  let lastMsgAt = 0;
  let due = 0;          // yuborilgan xabarga shu paytgacha javob kelishi kerak
  let authFails = 0;
  let linkUsed = false;
  const outbox = [];    // server hali tanimay turib bosilgan tugmalar
  const born = Date.now();
  // Bundan qisqa uzilish (masalan server yangilanganda) ko'rsatilmaydi: o'yin o'z joyidan davom etadi.
  const SHORT_LOSS = 1200;
  // Server yangilandi, sahifa esa eskisi: yangi versiya bilan qayta ochiladi (har versiya uchun bir marta).
  // Stolda o'tirgan odam bezovta qilinmaydi: o'yini davom etadi, sahifa u stoldan chiqqanda yangilanadi.
  // Taklif havolasi shu ochilishda ishlatib bo'lingan bo'lsa ikkinchi marta ishlamaydi.
  let newWeb = "";
  try { linkUsed = !!sessionStorage.getItem("kx.again"); sessionStorage.removeItem("kx.again"); } catch { /* maxfiy rejim */ }
  function outdated(web) {
    if (!web || !BUILD || web === BUILD || store.get("web") === web) return false;
    if (S.table) { newWeb = web; return false; }
    store.set("web", web);
    if (linkUsed) { try { sessionStorage.setItem("kx.again", "1"); } catch { /* */ } }
    location.reload();
    return true;
  }

  function connect() {
    clearTimeout(retryTimer);
    if (ws && (ws.readyState === WebSocket.OPEN || ws.readyState === WebSocket.CONNECTING)) return;
    S.conn = "connecting";
    render();
    const sock = KXN.socket(); // salomlashishni o'zi yuboradi (screen.js)
    ws = sock;
    const take = (data) => {
      lastMsgAt = Date.now();
      due = 0;
      let msg;
      try { msg = JSON.parse(data); } catch { return; }
      onMessage(msg);
      if (ON_HOME.includes(msg.type)) remember();
    };
    lastMsgAt = Date.now();
    due = lastMsgAt + Math.min(40000, 9000 * 2 ** retry); // ulanishning o'zi ham osilib qolishi mumkin
    sock.onmessage = (e) => { if (ws === sock) take(e.data); };
    sock.onclose = () => {
      if (ws !== sock) return;
      ws = null;
      due = 0;
      S.conn = "closed";
      if (S.busy) S.busy.lost = true;
      if (S.authError) { render(); return; }
      if (!S.lostAt) { S.lostAt = Date.now(); setTimeout(render, SHORT_LOSS + 50); }
      // Avval tez-tez (server yangilanganda uzilish bir soniyacha bo'ladi), keyin tobora siyrakroq.
      const wait = [0, 400, 700, 1400, 3000, 6000, 12000][retry] + Math.random() * 400;
      retry = Math.min(retry + 1, 6);
      retryTimer = setTimeout(connect, wait);
      if (!S.me && (retry > 1 || Date.now() - born > 6000)) toast(t("offline"), true); // hali kirmagan odam ham nega kutayotganini biladi
      render();
    };
    sock.early.splice(0).forEach(take); // dastur yuklanguncha kelgan javoblar
  }

  // Server javobiga shuncha vaqt beriladi: yurish xotirada bajariladi, qolganlari bazaga, ba'zilari Telegram'ga boradi.
  const patience = (type) => (type === "ping" ? 4000 : type === "action" ? 5000 : ["share_invite", "check_task", "call_friend", "admin_add_channel", "admin_set_channel", "admin_ai_key_add"].includes(type) ? 22000 : 12000);
  function later(msg) {
    const key = JSON.stringify(msg);
    if (!outbox.some((x) => x.key === key)) outbox.push({ key, msg, at: Date.now() });
  }
  function send(msg) {
    // Bosh sahifa xotiradan chizilgan, server hali tanimagan: bosilgani navbatda turadi va kirish bilan yuboriladi.
    if (!S.live && S.me) {
      if (msg.type !== "ping") later(msg);
      return true;
    }
    if (!ws || ws.readyState !== WebSocket.OPEN || S.conn !== "open") {
      // Aloqa endigina uzildi yoki server hali tanimadi: bosilgani navbatda turadi va kirish bilan yuboriladi
      // (yurishniki: settleBusy).
      if (!S.lostAt || Date.now() - S.lostAt > 10000 || msg.type === "ping" || msg.type === "action") return false;
      later(msg);
      return true;
    }
    // Majburiy kanalga qo'shilgach shu so'rov qayta yuboriladi.
    if (["create_table", "create_yandex_table", "join_table", "join_tour", "ready"].includes(msg.type)) S.lastPlay = msg;
    ws.send(JSON.stringify(msg));
    if (!due) due = Date.now() + patience(msg.type);
    return true;
  }

  // Telefon tarmoqni almashtirganda yoki signal yo'qolganda soket uzoq vaqt «ochiq» ko'rinib turadi, aslida esa
  // o'lik: o'yin qotib qolardi. Javob vaqtida kelmasa uni tashlab, darhol yangisini ochamiz.
  function hangUp() {
    const sock = ws;
    if (!sock) return;
    sock.onclose();
    try { sock.close(); } catch { /* */ }
  }
  // Ulanish tirikmi: javob ms ichida kelishi kerak.
  function check(ms) {
    if (!ws || ws.readyState !== WebSocket.OPEN || !S.live) return;
    due = 0;
    send({ type: "ping" });
    due = Date.now() + ms;
  }
  setInterval(() => {
    if (document.hidden || !ws) return; // fonda turgan ilova qaytganda tekshiriladi
    if (due && Date.now() > due) { hangUp(); return; }
    // O'yinda raqib yurishini kutayotganda ham aloqa tez-tez tekshiriladi.
    const quiet = !S.table ? 25000 : S.table.stage === "playing" ? 6000 : 12000;
    if (!due && ws.readyState === WebSocket.OPEN && Date.now() - lastMsgAt > quiet) send({ type: "ping" });
  }, 1000);
  function reconnect(ms) {
    if (S.authError || !KXN.initData()) return;
    if (!ws || ws.readyState === WebSocket.CLOSED) { retry = 0; connect(); } else check(ms);
  }
  addEventListener("online", () => reconnect(2500));
  addEventListener("offline", () => check(1500));

  // ---------- darhol ochilish ----------
  // Oxirgi ko'rilgan bosh sahifa telefonda saqlanadi va ilova ochilishi bilan chiziladi, server javobi kutilmaydi.
  // Faqat ko'rsatish uchun: javob kelgach hammasi yangilanadi, har bir amalni esa server tekshiradi.
  const ON_HOME = ["welcome", "wallet", "balance", "shop", "profile", "xp", "friends", "ref_progress", "friend_reward", "quest_done", "task_done", "battle", "battle_win", "battle_prize"];
  const owner = () => String((tg && tg.initDataUnsafe && tg.initDataUnsafe.user && tg.initDataUnsafe.user.id) || query.get("dev") || "");
  let saveTimer = 0;
  function remember() {
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      if (!S.live || !S.me || !S.wallet) return;
      const f = S.friends || (store.get("home") || {}).friends;
      store.set("home", { build: BUILD, owner: owner(), me: S.me, wallet: S.wallet, profile: S.profile, admin: S.admin, ref: S.ref, battle: S.battle || null, friends: f && Object.assign({}, f, { list: f.list.slice(0, 30) }) });
    }, 1000);
  }
  function recall() {
    const h = store.get("home");
    // Havola bilan kirgan yoki o'yiniga qaytayotgan odam bosh sahifaga emas, stolga boradi.
    if (!h || !h.me || !h.wallet || typeof h.wallet.balance !== "number" || h.build !== BUILD || h.owner !== owner() || store.get("table")
      || startParam() || ["join", "tour", "go"].some((k) => query.get(k))) return;
    const f = h.friends, b = h.battle;
    if (b && Date.now() < b.at + (b.finished ? 86400 : b.ends_in_s) * 1000) S.battle = b;
    Object.assign(S, { me: h.me, wallet: h.wallet, profile: h.profile, admin: h.admin, ref: h.ref, friends: f && Date.now() < f.at + f.week_left_s * 1000 ? f : null });
    try {
      applySkins();
      render();
      setTimeout(render, 2600); // hali ulanmagan bo'lsa yozuv chiqadi
    } catch {
      Object.assign(S, { me: null, wallet: null, profile: null, admin: null, ref: null, friends: null, battle: undefined });
      store.del("home");
    }
  }

  // Bot nomi: taklif havolasi shundan yasaladi. Javob kelmay qolsa yoki server endigina yonib uni hali
  // bilmasa kirishda yana so'raladi, bungacha oxirgi ma'lum nom ishlaydi.
  function askConfig(asked) {
    if (YANDEX) return;
    (asked || fetch("api/config").then((r) => (r.ok ? r.json() : {}))).then((c) => {
      if (!c.bot) return;
      S.config = { bot: c.bot, app: c.app || null };
      store.set("cfg", S.config);
      render();
    }).catch(() => {});
  }

  // Zal ochiq turganda yangi stollar o'zi chiqib turadi; bosh sahifada faqat ularning soni yangilanadi.
  let lobbyTick = 0;
  setInterval(() => {
    lobbyTick++;
    if (S.table || document.hidden || !S.live) return;
    // Jonli stollar o'zi yangilanib turadi, unutib qoldirilsa besh daqiqadan keyin to'xtaydi.
    if (S.screen === "admin" && S.adminTab === "live" && Date.now() - (S.adminAt || 0) < 300000) send({ type: "admin_live" });
    if (S.screen === "open" && S.lobbyTab === "people") { if (lobbyTick % 2 === 0) send({ type: "people" }); } else if ((S.screen === "open" && S.lobbyTab !== "tours") || (S.screen === "home" && lobbyTick % 4 === 0)) send({ type: "open_tables" });
    // Jang ekrani ochiq turganda ochkolar jonli yangilanadi, unutib qoldirilganda esa besh daqiqadan keyin to'xtaydi.
    // Muddat o'tgan bo'lsa natija so'raladi (server jangni yarim daqiqa ichida yopadi).
    const btOver = btLive() && Date.now() > S.battle.at + S.battle.ends_in_s * 1000 + 3000;
    if (btLive() && lobbyTick % 5 === 0 && (btOver || (S.screen === "battle" && Date.now() - S.btAt < 300000))) send({ type: "battle" });
  }, 4000);

  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState !== "visible") return;
    reconnect(3500);
    backToApp();
  });
  if (tg && tg.onEvent) {
    tg.onEvent("activated", () => { reconnect(3500); backToApp(); });
    tg.onEvent("homeScreenAdded", iconDone);
  }

  // Kanaldan qaytdi: vazifa (yoki o'yin uchun majburiy obuna) tugma bosilmasdan tekshiriladi.
  // Hali qo'shilmagan bo'lsa xato chiqmaydi, «Tekshirish» tugmasi turaveradi.
  function backToApp() {
    if (S.iconAsk && Date.now() - S.iconAsk > 1500) checkIcon();
    const v = S.visit;
    if (!v || Date.now() - v.at < 1500) return;
    S.visit = null;
    setTimeout(() => {
      if (v.task) { S.quiet = Date.now(); if (!send({ type: "check_task", id: v.task })) S.quiet = 0; }
      else if (S.gate) checkJoin(true);
    }, 700);
  }

  // Majburiy guruhga qo'shilmagan odam: bu oyna hamma narsaning ustida turadi va faqat server a'zoligini
  // tasdiqlagach yopiladi. Ketayotgan o'yin va uning natijasi to'silmaydi, keyingisi esa boshlanmaydi.
  function askGroup(m) {
    const old = S.gate;
    const g = { start: !!m.start, channels: m.channels || [], unseen: !!m.unseen, play: !m.entry || !!(old && old.play), now: !m.entry || !!(old && old.now) };
    // «Qo'shildim» bosilgan edi: topilmagani shu oynaning o'zida aytiladi.
    const asked = old && old.busy;
    // START bosildi, endi guruh so'raladi: bu xato emas, keyingi qadam.
    const step = !!old && old.start && !g.start;
    g.no = !step && (!!(old && old.no) || asked === "tap");
    if (g.no && asked === "tap") haptic("error"); else if (!old) haptic(m.entry ? "light" : "medium");
    S.gate = g;
    if (g.start && !S.config.bot) askConfig();
    render();
  }
  function gateOn() {
    const g = S.gate;
    return !!g && (g.now || !(S.table && ["playing", "finished"].includes(S.table.stage)));
  }
  function checkJoin(quiet) {
    const g = S.gate;
    if (!g || g.busy) return;
    g.busy = quiet ? "auto" : "tap";
    if (!send({ type: "check_join" })) g.busy = null;
    // Javob yo'qolsa tugma qulflanib qolmaydi.
    setTimeout(() => { if (S.gate === g && g.busy) { g.busy = null; render(); } }, 8000);
    render();
  }
  function joined() {
    const g = S.gate;
    S.gate = null;
    if (!g) return;
    haptic("success");
    // Mukofoti ham shu yerda.
    g.channels.filter((c) => c.reward).forEach((c) => { S.quiet = Date.now(); send({ type: "check_task", id: c.id }); });
    if (g.play && S.lastPlay) {
      if (S.lastPlay.type === "join_table") joinTable(S.lastPlay.code);
      else send(S.lastPlay);
    }
    render();
  }

  function joinTable(code, silent) {
    S.pendingJoin = { code, silent: !!silent };
    S.leftCode = null;
    send({ type: "join_table", code });
  }

  // Ochiq ekran ma'lumotini (qayta) so'rash.
  const ADMIN_ASK = { live: { type: "admin_live" }, stats: { type: "admin_insight" }, ads: { type: "admin_sources" } };
  function refresh() {
    S.adminAt = Date.now();
    const q = { open: [{ type: "open_tables" }, { type: "league", game: S.leagueGame }], tasks: [{ type: "tasks" }], league: [{ type: "league", game: S.leagueGame }],
      tours: [{ type: "tours" }], tour: S.tourId ? [{ type: "tour", id: S.tourId }] : [], shop: [{ type: "shop" }], friends: [{ type: "friends" }], admin: [{ type: "admin" }].concat(ADMIN_ASK[S.adminTab] || []), battle: [{ type: "battle" }] }[S.screen];
    (q || [{ type: "open_tables" }, { type: "friends" }].concat(S.battle ? [{ type: "battle" }] : [])).forEach(send);
  }
  function go(screen) {
    if (YANDEX && screen === "battle") screen = "home";
    S.modal = null;
    // Jang ketyapti, viloyat esa tanlanmagan: xarita emas, avval sodda tanlash oynasi chiqadi.
    if (screen === "battle" && btLive() && !S.battle.me) {
      if (S.screen === "battle") S.screen = "home";
      pickRegion(true);
    } else S.screen = screen;
    if (S.screen === "battle") { S.btAt = Date.now(); S.btSel = null; }
    if (!YANDEX) askRegion();
    refresh();
    render();
  }

  function onMessage(m) {
    switch (m.type) {
      case "yandex_profile":
        if (m.name && S.me && !S.yandexNamed && S.table) { location.reload(); return; }
        S.yandexNamed = !!m.name;
        if (m.name && S.me) { S.me.name = m.name; S.fresh = false; S.modal = null; }
        S.yandexNameBusy = false;
        render();
        break;
      case "yandex_session":
        if (window.KXY) KXY.saveToken(m.token);
        else try { localStorage.setItem("kx.yandex.token", m.token); } catch {}
        break;
      case "welcome":
      {
        if (outdated(m.web)) return;
        S.me = m.player;
        S.live = true;
        S.conn = "open";
        S.lostAt = 0;
        // Daftar bir zum javob bermagan bo'lsa server balansni tayyor bo'lishi bilan o'zi yuboradi.
        S.walletLate = !m.wallet;
        if (m.wallet || !S.wallet) setWallet(m.wallet);
        S.admin = m.admin || null;
        S.voiceMode = m.voice || "off";
        if (V) V.lost();
        S.ref = m.ref || null;
        if (!YANDEX && !S.config.bot) askConfig();
        retry = authFails = 0;
        const first = !linkUsed;
        linkUsed = true;
        const join = first && (m.invite || cleanCode(query.get("join") || ""));
        const tour = first && (m.tour || cleanTour(query.get("tour") || ""));
        const resume = (S.table && S.table.code) || store.get("table");
        const hold = (S.hold && S.hold.code) || store.get("hold");
        if (join) { joinTable(join, false); store.del("hold"); }
        else if (resume) {
          joinTable(resume, true);
          S.holdWait = hold && hold !== resume ? hold : null;
          if (S.holdWait) send({ type: "join_table", code: hold });
        }
        send({ type: "shop" });
        const battle = first && !tour && (m.battle || query.get("go") === "viloyat");
        // Birinchi marta kirgan: kim chaqirgani va qaysi o'yin (taklif havolasida darhol stol ochiladi,
        // jang havolasida esa avval viloyat tanlanadi).
        const hello = m.new && !join && !tour;
        S.fresh = S.fresh || !!hello;
        if (tour) openTour(tour);
        else if (battle) go("battle");
        else if (first && (query.get("go") === "friends" || startParam() === "friends")) go("friends");
        else if (first && query.get("go") === "onlayn" && !join && !resume) handlers["open-list"]();
        else refresh();
        // Jang bor-yo'qligi keyingi xabarda keladi; kelmay qolsa ham yangi odam kutib olinadi.
        if (S.fresh) setTimeout(() => { askRegion(true); render(); }, 2500);
        // Kirishni kutib turgan tugmalar. Uzoq kutilgani bajarilmaydi: odam allaqachon boshqa ishda.
        S.opening = outbox.some((x) => ["create_table", "create_yandex_table"].includes(x.msg.type) && Date.now() - x.at < 10000) ? Date.now() : 0;
        if (first) setTimeout(checkIcon, 2500);
        outbox.splice(0).forEach((x) => { if (Date.now() - x.at < 10000) send(x.msg); });
        render();
        break;
      }
      case "live": S.live_ = m; if (S.screen === "admin") render(); break;
      case "insight": S.insight = m; if (S.screen === "admin") render(); break;
      case "people": S.people = m.list || []; render(); break;
      case "tours": S.tours = (m.tours || []).map((x) => Object.assign(x, { _at: Date.now() })); render(); break;
      case "tour": onTour(m.tour); break;
      case "tour_match": onTourMatch(m); break;
      case "tour_soon": onTourSoon(m); break;
      case "state": onState(m.table); break;
      case "voice": if (V) V.list(m); break;
      case "voice_ice": if (V) V.servers(m.servers); break;
      case "voice_signal": if (V) V.signal(m); break;
      case "voice_ban": if (V) V.silenced(); S.voiceBan = Date.now() + m.left_s * 1000; toast(t("vo_ban", { h: Math.max(1, Math.ceil(m.left_s / 3600)) }), true); break;
      case "voice_reported": toast(t("vo_reported")); break;
      case "tables": S.openList = m.tables || []; S.online = m.online || 0; render(); break;
      case "share_ready": onShareReady(m.id); break;
      case "left":
        if (S.hold && S.hold.code === m.code) { S.hold = null; store.del("hold"); }
        if (S.table && S.table.code === m.code) clearTable();
        send({ type: "wallet" });
        render();
        break;
      case "wallet": {
        const src = m.gift && ($modal.querySelector('[data-act="daily-claim"]') || $modal.querySelector(".sheet"));
        const from = src ? KXV.rect(src) : null;
        setWallet(m.wallet);
        if (S.walletLate) { S.walletLate = false; send({ type: "shop" }); refresh(); }
        if (m.gift) { toast(t("gift_got", { n: fmt(m.gift) })); haptic("success"); sfx("coin"); if (m.wallet.daily_day === 1) send({ type: "shop" }); }
        render();
        if (from && window.FX) FX.coins(from, $app.querySelector("[data-bal]") || $modal.querySelector(".sheet"), 16);
        break;
      }
      case "balance":
        if (S.buying && S.wallet && m.balance < S.wallet.balance) { S.buying = null; toast(t("bought")); haptic("success"); sfx("spark"); }
        setBalance(m.balance);
        render();
        break;
      case "history": S.history = m.entries || []; render(); break;
      case "admin":
        if (S.panel && m.channels.length > S.panel.channels.length) wipe("chat", "reward");
        if (S.panel && m.admins.length !== S.panel.admins.length) S.found = null;
        if (S.panel && (m.ai_keys || []).length > (S.panel.ai_keys || []).length) { wipe("ai_key"); toast(t("task_done")); }
        S.keySent = false;
        fillInsta(m);
        // Admin yozib turgan bo'lsa tegilmaydi, saqlangan bo'lsa «Bajarildi».
        for (const k of ["ai_wait", "ai_yandex_wait", "ai_idle"]) {
          const now = String(m[k + "_s"]), sent = S.aiSent && S.aiSent.k === k;
          if (sent && String(S.aiSent.n) === now) toast(t("task_done"));
          if (!S.panel || sent || S.form[k] === String(S.panel[k + "_s"])) S.form[k] = now;
        }
        S.aiSent = null;
        S.panel = m;
        render();
        break;
      case "sources":
        if (S.ads && m.sources.length > S.ads.length) wipe("ad");
        S.ads = m.sources;
        render();
        break;
      case "players": S.found = m.players || []; render(); break;
      case "gifted": {
        const who = (S.found || []).find((x) => x.id === m.player);
        toast(t("gift_done", { n: fmt(m.amount), name: who ? who.name : "ID " + m.player, b: fmt(m.balance) }));
        haptic("success");
        break;
      }
      case "league": S.league = m; render(); break;
      case "rating":
        S.after.rating = m.change;
        if (S.league && S.league.game === m.change.game) S.league = null;
        render();
        break;
      case "tasks":
        S.tasks = m.tasks || [];
        S.quests = m.quests || [];
        S.questsAt = Date.now() + (m.quests_reset_s || 0) * 1000;
        S.questReady = S.quests.filter((q) => !q.claimed && q.progress >= q.goal).length;
        S.iconTask = m.icon || null;
        if (S.iconOffer) offerIcon(true);
        render();
        break;
      case "quest_ready":
        S.questReady = m.ready || 0;
        // Natija oynasida mukofot miqdori ko'rinishi uchun ro'yxat ham kerak.
        if (m.new && m.new.length) { S.after.quests = m.new; send({ type: "tasks" }); }
        render();
        break;
      case "quest_done":
      case "task_done":
        setBalance(m.balance);
        if (m.type === "quest_done") S.after.quests = (S.after.quests || []).filter((q) => q !== m.id);
        toast(t("task_got", { n: fmt(m.reward) }));
        haptic("success");
        sfx("coin");
        render();
        break;
      case "shop": S.shop = m.items || []; S.profile = m.profile; applySkins(); render(); break;
      case "profile": S.profile = m.profile; applySkins(); render(); break;
      case "xp":
        S.profile = Object.assign({}, S.profile || {}, m.gain.profile);
        S.after.xp = m.gain;
        if (m.gain.level_up && !S.table) toast(t("level_up", { l: m.gain.profile.level, n: fmt(m.gain.level_up) }));
        render();
        break;
      case "game_done": S.after.done = m; send({ type: "friends" }); render(); break;
      case "chat": onChat(m); break;
      case "must_join":
        askGroup(m);
        break;
      case "join_ok": joined(); break;
      case "friends": S.friends = Object.assign(m, { at: Date.now() }); render(); break;
      case "ref_progress":
        if (m.balance != null) setBalance(m.balance);
        if (!m.left) S.ref = null; else if (S.ref) Object.assign(S.ref, { games: m.games, reward: m.left, first: 0 });
        S.after.ref = m;
        render();
        break;
      case "friend_joined":
        S.news++;
        sfx("spark");
        banner({ who: m.who, title: t("fr_joined", { name: m.who.name }), sub: `${t("fr_after")} ${coin(m.first)}`, act: S.table ? null : ["friends", "", t("friends")] });
        send({ type: "friends" });
        render();
        break;
      case "friend_first":
        S.news++;
        setBalance(m.balance);
        sfx("win");
        banner({ who: m.who, title: t("fr_paid", { name: nick(m.who.name) }), sub: coin(m.reward, "", true), act: S.table ? null : ["friends", "", t("friends")] });
        if (window.FX && !S.table) FX.coins($banner, $app.querySelector("[data-bal]"), 10);
        send({ type: "friends" });
        render();
        break;
      case "friend_reward": {
        S.news++;
        setBalance(m.balance);
        const extra = (m.steps || []).reduce((n, x) => n + x.coins, 0);
        sfx("win");
        haptic("success");
        if (m.gold) send({ type: "wallet" });
        banner({ who: m.who, title: m.gold ? t("gold_got") : t("fr_paid", { name: nick(m.who.name) }), sub: `${coin(m.reward + extra)}${extra ? ` · ${t("fr_n", { n: m.count })}` : ""}`, act: S.table ? null : ["friends", "", t("friends")], ms: 7000 });
        if (window.FX && !S.table) { FX.confetti(70); FX.coins($banner, $app.querySelector("[data-bal]"), 14); }
        send({ type: "friends" });
        if ((m.steps || []).some((x) => x.item)) send({ type: "shop" });
        render();
        break;
      }
      case "battle": onBattle(m.battle); break;
      case "battle_win":
        if (YANDEX) break;
        S.after.battle = m;
        if (m.region && S.battle && S.battle.me) S.battle.me.wins = m.wins;
        render();
        break;
      case "battle_prize":
        if (YANDEX) break;
        setBalance(m.balance);
        sfx("win");
        haptic("success");
        banner({ ico: rgIcon(m.region), title: t("bt_won", { r: rg(m.region) }), sub: [m.reward ? coin(m.reward, "", true) : "", m.top ? esc(itemName("back:toj")) : "", m.gold ? `${esc(t("gold_t"))}: ${esc(t("days_n", { n: m.gold }))}` : ""].filter(Boolean).join(" · "), act: S.table ? null : ["battle", "", t("bt_results")], ms: 9000 });
        if (window.FX && !S.table) { FX.confetti(120); FX.coins($banner, $app.querySelector("[data-bal]"), 18); }
        if (m.top) send({ type: "shop" });
        if (m.gold) send({ type: "wallet" });
        send({ type: "battle" });
        render();
        break;
      case "friend_call": onFriendCall(m); break;
      case "called":
        S.called[m.player] = m.how;
        if (m.how === "no") { toast(t("call_no")); handlers.invite(); } else toast(t({ online: "call_ok", busy: "call_busy", away: "call_away", ai: "call_ai" }[m.how] || "call_tg"));
        if (m.how === "busy" || m.how === "away") delete S.called[m.player];
        render();
        break;
      case "card":
        if (!m.code) S.card = m;
        else if (S.modal && S.modal.kind === "player" && S.modal.seat === m.seat && S.table && S.table.code === m.code) S.modal.data = m;
        render();
        break;
      case "error": S.yandexNameBusy = false; onError(m); break;
      default: break;
    }
  }

  // ---------- do'stlar ----------
  const startParam = () => (tg && tg.initDataUnsafe && tg.initDataUnsafe.start_param) || "";
  function onFriendCall(m) {
    // Tikishli o'yin ketayotganda bezovta qilinmaydi.
    if (S.table && S.table.stage === "playing" && S.table.mode !== "bot") return;
    if (S.table && S.table.code === m.code) return;
    // Yangi odam birinchi o'yinini tanlayapti: AI taklifi oynani to'sib qo'ymaydi.
    if (!m.from.id && S.modal && S.modal.kind === "hello") return;
    haptic("turn");
    sfx("call");
    // AI (raqami 0) har safar boshqacha gap bilan chaqiradi.
    const ai = !m.from.id && / AI$/.test(m.from.name), name = bare({ ai }, nick(m.from.name, 14));
    const says = m.from.id ? [t("fr_calls", { name })] : t("ai_says", { name }).split("|");
    const title = says[Math.floor(Math.random() * says.length)];
    banner({ who: m.from, title, html: ai ? esc(title).replace(esc(name), () => esc(name) + robot()) : "", sub: `${esc(gameName(m.game))} · ${coin(m.stake)}${m.voice ? ` · ${ART.icon("mic")}${esc(t("vo_short"))}` : ""}`, act: ["answer-call", m.code, t("join")], ms: 15000 });
  }
  const friendList = () => ((S.friends && S.friends.list) || []).filter((x) => !x.me);
  // Yopiq stol ochiladi (saqlangan sozlamalar bilan), keyin do'st chaqiriladi yoki ulashish oynasi chiqadi.
  function friendTable(after) {
    if (!myStake()) { noCoins(); return; }
    if (MULTI && !S.table) { S.priv = true; go("create"); S.createAfter = after; return; }
    S.afterOpen = after;
    createTable("friends");
  }
  function noCoins() {
    toast(t("e_funds"), true);
    go("tasks");
  }
  function createTable(mode, game = S.game) {
    if (S.opening && Date.now() - S.opening < 3000) return; // ikki marta bosildi
    S.opening = Date.now();
    const s = S.setup;
    const msg = { type: window.KARTAXONA_PLATFORM === "yandex" ? "create_yandex_table" : "create_table", game, mode, players: s.players };
    if (game === "bura") Object.assign(msg, { penalty_limit: s.penalty_limit, closed_discards: s.closed_discards, teams: s.players === 4 && !!s.teams });
    else msg.passing = s.passing;
    if (S.voiceNew && canVoice(mode)) msg.voice = true;
    // Onlayn stol tekin bo'lmaydi: ekranda ko'ringan tikish yuboriladi.
    if (mode !== "bot") {
      msg.stake = myStake();
      if (!msg.stake) { S.opening = 0; noCoins(); return; }
    }
    S.modal = null;
    S.leftCode = null;
    if (!send(msg)) { S.opening = 0; toast(t("offline"), true); }
    render();
  }

  // ---------- ovozli stol ----------
  const V = window.KXVoice;
  // Bu ilovada va shu turdagi stolda gaplashib o'ynash mumkinmi (ochiq stol faqat ikki kishilik).
  const canVoice = (mode) => !!V && V.canHear && (S.voiceMode === "all" ? mode !== "bot" : S.voiceMode === "friends" && mode === "friends");
  if (V) V.init({
    send: (msg) => { if (S.live && S.conn === "open") send(msg); },
    change: () => { if (S.table) render(); },
    talk(seat, on) { document.querySelectorAll(`[data-seat="${seat}"] .ava, [data-key="w${seat}"] .ava`).forEach((el) => el.classList.toggle("talk", on)); },
    note: (what, ways = "") => { if (S.table && S.live && S.conn === "open") send({ type: "voice_note", code: S.table.code, what, ways, on: (tg && tg.platform) || "web" }); },
  });
  // Stol o'zgargan zahoti: ovozli stolda eshituvchi bo'lib kiriladi, boshqasidan chiqiladi.
  function syncVoice() {
    if (!V) return;
    const tbl = S.table;
    if (!tbl || !tbl.voice || tbl.you == null || store.get("voiceOff")) { V.leave(); return; }
    if (S.conn !== "open" || !S.live) return;
    V.enter(tbl.code, tbl.you, tbl.mode === "public");
    V.seats(tbl.seats);
    if (S.voiceTold !== tbl.code && tbl.seats.filter(Boolean).length > 1) { S.voiceTold = tbl.code; toast(t("vo_hint")); }
  }
  function micButton(tbl) {
    if (!V || !tbl.voice || tbl.you == null) return "";
    const on = V.mic, deaf = !!store.get("voiceOff");
    return `<button class="rbtn mic ${on ? "live" : ""} ${V.asking ? "wait" : ""}" data-act="mic" aria-pressed="${on}" aria-label="${esc(t(on ? "vo_mute" : "vo_talk"))}">${ART.icon(on ? "mic" : deaf ? "mute" : "micoff")}</button>`;
  }
  // Suhbatdoshning yuzidagi belgi: mikrofoni yoqiq, men o'chirganman yoki ovoz yetib kelmayapti.
  function voiceMark(tbl, i) {
    const p = V && tbl.voice && V.at(i);
    if (!p || !(p.mic || p.failed)) return "";
    const k = V.hushed(i) ? "micoff" : p.failed ? "nowifi" : "mic";
    return `<span class="mk vo ${k === "mic" ? "" : "bad2"}" title="${esc(t(k === "mic" ? "vo_talks" : k === "micoff" ? "vo_hushed" : "vo_failed"))}">${ART.icon(k)}</span>`;
  }

  let bannerTimer = 0;
  // Do'stdan xabar: yuz (yoki tayyor belgi `ico`), gap va bitta tugma, tepadan tushadi. sub: tayyor HTML.
  function banner(o) {
    if (S.table && S.table.stage === "playing" && !o.act) { toast(o.title); return; } // o'yin ustini yopmaydi
    $banner.innerHTML = `${o.ico || (o.pic ? Big(o.pic) : face(o.who))}<div class="grow"><b class="cut">${o.html || esc(o.title)}</b><small>${o.sub}</small></div>
      ${o.act ? `<button class="btn slim green" data-act="${o.act[0]}" data-v="${esc(o.act[1])}">${esc(o.act[2])}</button>` : ""}`;
    $banner.className = "show";
    placeBanner();
    clearTimeout(bannerTimer);
    bannerTimer = setTimeout(hideBanner, o.ms || 5000);
  }
  // Bosh sahifada xabar logotip va o'yin tanlash qatorini to'liq yopadi (yarim yopilgan yozuv qolmasin),
  // boshqa ekranlarda sarlavha o'rnida turadi (app.css).
  function placeBanner() {
    if ($banner.className !== "show") return;
    const row = !S.table && $app.querySelector(".home .brand-row"), r = row && KXV.rect(row);
    $banner.style.cssText = r && r.width ? `left:${(r.left + r.width / 2).toFixed(1)}px;top:${(r.top + r.height / 2 - $banner.offsetHeight / 2).toFixed(1)}px;width:${Math.min(r.width, 640).toFixed(1)}px` : "";
  }
  function hideBanner() { clearTimeout(bannerTimer); $banner.className = ""; }

  // ---------- turnirlar ----------
  function cleanTour(s) {
    const x = String(s).toUpperCase();
    const m = x.match(/TOUR[_=]([A-Z0-9]{8})(?![A-Z0-9])/) || x.match(/([A-Z0-9]{8})\s*$/);
    return m ? m[1] : "";
  }
  function openTour(id) {
    S.tourId = id;
    if (!S.tour || S.tour.id !== id) S.tour = null;
    go("tour");
  }
  function onTour(tour) {
    tour._at = Date.now();
    const prev = S.tour && S.tour.id === tour.id ? S.tour : null;
    if (S.tours) {
      const i = S.tours.findIndex((x) => x.id === tour.id);
      if (i >= 0) S.tours[i] = tour; else if (S.screen === "tours") S.tours.unshift(tour);
    }
    // Yangi ochilgan turnir darhol ko'rsatiladi.
    if (S.pendingTour && tour.creator === S.me.id) { S.pendingTour = false; S.screen = "tour"; S.tourId = tour.id; }
    if (S.tourId === tour.id) S.tour = tour;
    // O'tib ketgan o'yin chaqiruvi yopiladi.
    if (S.modal && S.modal.kind === "tourmatch" && S.modal.m.tour === tour.id) {
      const live = tour.rounds.some((r) => r.some((x) => x.code === S.modal.m.code && x.winner == null));
      if (!live) S.modal = null;
    }
    if (prev && prev.status !== "finished" && tour.status === "finished") {
      const mine = (tour.payouts || []).find((p) => p[0] === S.me.id);
      if (mine) { toast(t("tour_prize_got", { n: fmt(mine[1]) })); haptic("success"); }
    }
    render();
  }
  function onTourMatch(m) {
    haptic("turn");
    S.lastMatch = m;
    if (S.table && S.table.code === m.code) return;
    S.modal = { kind: "tourmatch", m, at: Date.now() };
    // Bo'sh odam o'z o'yiniga o'zi kiradi: tugmani bosmay qolib yutqazib qo'ymasin.
    if (!enterMatch()) render();
  }
  function enterMatch() {
    const m = S.modal;
    if (!m || m.kind !== "tourmatch" || document.hidden) return false;
    if (S.table && S.table.stage === "playing" && S.table.mode !== "bot") return false;
    if (Date.now() - m.at > m.m.join_in_s * 1000) return false;
    toast(t("tour_match_title"));
    handlers["tour-go"](m.m.code);
    return true;
  }
  document.addEventListener("visibilitychange", () => { if (!document.hidden) enterMatch(); });
  // Yozilgan turnir hozir boshlanadi.
  function onTourSoon(m) {
    haptic("turn");
    sfx("call");
    if (S.screen === "tour" && S.tourId === m.tour && !S.table) return; // sanoq shu ekranning o'zida
    banner({ pic: "trophy", title: t("tour_soon", { name: m.name }), sub: esc(t("tour_starts", { t: leftText(m.in_s) })), act: ["tour-open", m.tour, t("join")], ms: Math.max(4000, Math.min(m.in_s * 1000, 15000)) });
  }
  function roundName(r, total) {
    const left = total - r;
    return left === 1 ? t("tour_r_final") : left === 2 ? t("tour_r_semi") : left === 3 ? t("tour_r_quarter") : t("tour_r_n", { n: r + 1 });
  }
  function delayName(min) {
    return min >= 60 ? t("tour_hour", { n: min / 60 }) : t("tour_min", { n: min });
  }
  function leftText(s) {
    if (s <= 0) return "0:00";
    const h = Math.floor(s / 3600), m = Math.floor((s % 3600) / 60), sec = s % 60;
    return h ? `${h}:${String(m).padStart(2, "0")}:${String(sec).padStart(2, "0")}` : `${m}:${String(sec).padStart(2, "0")}`;
  }
  function tourWaitLeft(tbl) {
    return Math.max(0, tbl.tour.join_in_s - Math.floor((Date.now() - (S.tableAt || Date.now())) / 1000));
  }
  function tourLeft(tr) {
    return Math.max(0, tr.starts_in_s - Math.floor((Date.now() - (tr._at || Date.now())) / 1000));
  }
  // Havola: Telegram'da Mini App (yoki bot), oddiy brauzerda shu sahifa. Oxirida mening raqamim: kim chaqirgani shundan bilinadi.
  function appLink(kind, id) {
    if (YANDEX) return "https://games.yandex.com/app/694443";
    const { bot, app } = S.config;
    const me = S.me ? S.me.id : "";
    const v = id ? `${kind}_${id}_${me}` : `${kind}_${me}`; // id yo'q: umumiy taklif (ref) yoki viloyatlar jangi
    if (bot && app) return `https://t.me/${bot}/${app}?startapp=${v}`;
    if (bot) return `https://t.me/${bot}?start=${v}`;
    return `${location.origin}${location.pathname}?${id ? `${kind}=${id}&` : kind === "ref" ? "" : `go=${kind}&`}ref=${me}`;
  }
  const tourName = (tr, id) => { const p = tr.players.find((x) => x.id === id); return p ? p.name : t("tour_tbd"); };
  function myMatch(tr) {
    if (tr.status !== "running") return null;
    for (let r = 0; r < tr.rounds.length; r++) {
      for (const m of tr.rounds[r]) {
        if (m.code && m.winner == null && (m.a === S.me.id || m.b === S.me.id)) return { m, r };
      }
    }
    return null;
  }
  function statusLine(tr) {
    if (tr.status === "registering") return `<span data-tour-left="${tr.id}" data-live>${esc(t("tour_starts", { t: leftText(tourLeft(tr)) }))}</span>`;
    if (tr.status === "running") {
      const cur = tr.rounds.findIndex((r) => r.some((m) => m.winner == null));
      return `${esc(t("tour_running"))} · ${esc(roundName(Math.max(0, cur), tr.rounds.length))}`;
    }
    if (tr.status === "finished") return esc(t("tour_champion", { name: tourName(tr, tr.champion) }));
    return esc(t((tr.rounds || []).length ? "tour_nobody" : "tour_cancelled"));
  }

  const spin = () => `<div class="empty"><div class="spinner"></div></div>`;
  function toursScreen() {
    const list = S.tours;
    const body = !list ? spin() : !list.length
      ? `<div class="empty"><i class="art">${ART.big("trophy")}</i>${esc(t("tours_empty"))}</div>` : tourRows(list);
    const step = (ico, text) => `<div class="row"><i class="big-ico">${ART.big(ico)}</i><b class="grow">${esc(text)}</b></div>`;
    return `<div class="page">${head(t("tours"))}
      <div class="cols"><div class="panel col w2"><div class="scroll">${body}</div></div>
        <div class="panel col"><div class="scroll">${step("tasks", t("tour_s1"))}${step("swords", t("tour_s2"))}${step("coins", t("tour_s3"))}</div>
          <div class="col-foot"><button class="btn gold big" data-act="tour-new">${I("plus")}${esc(t("tour_new"))}</button></div></div></div></div>`;
  }
  function tourRows(list) {
    return list.map((x) => `<button class="row tour-row ${x.status}" data-key="t${esc(x.id)}" data-act="tour-open" data-v="${esc(x.id)}">
        <i class="big-ico">${ART.big(x.official ? "trophy" : "league")}</i>
        <div class="grow"><b class="cut">${esc(x.name)}</b><small>${esc(gameName(x.game))} · ${x.players.length}/${x.size} · ${statusLine(x)}</small></div>
        ${x.fee ? coinShort(x.fee, x.fee > balance() ? "poor" : "") : `<span class="badge green">${esc(t("tour_free"))}</span>`}</button>`).join("");
  }

  function bracketHtml(tr) {
    const total = tr.rounds.length;
    const name = (id) => (id == null ? `<i class="muted">—</i>` : esc(nick(tourName(tr, id), 14)) + (id === S.me.id ? " ★" : ""));
    return `<div class="bracket">${tr.rounds.map((round, r) => `<div class="bcol"><div class="col-h">${esc(roundName(r, total))}</div>
      <div class="ms">${round.map((m) => `<div class="match ${m.code && m.winner == null ? "live" : ""}">
        ${[m.a, m.b].map((p) => `<div class="pl ${m.winner != null && p === m.winner ? "win" : m.winner != null && p != null ? "out" : ""}">${name(p)}</div>`).join("")}
        ${m.void && m.a != null ? `<span class="wo">${esc(t("tour_void"))}</span>` : m.walkover && (m.a != null && m.b != null) ? `<span class="wo">${esc(t("tour_walkover"))}</span>` : ""}</div>`).join("")}</div></div>`).join("")}</div>`;
  }

  function tourScreen() {
    const tr = S.tour;
    if (!tr) return `<div class="page">${head(t("tours"), { back: "tours" })}${spin()}</div>`;
    const joined = tr.players.some((p) => p.id === S.me.id);
    const creator = tr.creator === S.me.id;
    const btns = [];
    const mm = myMatch(tr);
    if (mm) btns.push(`<button class="btn green big" data-act="join" data-v="${esc(mm.m.code)}">${esc(t("tour_play"))}</button>`);
    if (tr.status === "registering") {
      if (!joined) btns.push(`<button class="btn green big" data-act="tour-join" ${tr.players.length >= tr.size || tr.fee > balance() ? "disabled" : ""}>${esc(t("tour_join"))}${tr.fee ? ` · <i class="coin"></i>${short(tr.fee)}` : ""}</button>`);
      btns.push(`<button class="btn ${joined ? "gold" : ""}" data-act="tour-invite">${I("share")}${esc(t("tour_invite"))}</button>`);
      const row = [];
      if (creator || S.admin) {
        row.push(`<button class="btn ghost" data-act="tour-start" ${tr.players.length < 2 || tourLeft(tr) <= 10 ? "disabled" : ""}>${esc(t("tour_start"))}</button>`);
        row.push(`<button class="btn ghost red-t" data-act="tour-cancel">${esc(t("tour_cancel"))}</button>`);
      }
      if (joined) row.push(`<button class="btn ghost" data-act="tour-leave">${esc(t("tour_leave"))}</button>`);
      if (row.length) btns.push(`<div class="btns">${row.join("")}</div>`);
    }
    const medal = (i) => `<span class="medal ${i ? "m" + Math.min(i + 1, 3) : ""}">${i + 1}</span>`;
    const pay = tr.payouts && tr.payouts.length;
    const share = tr.size <= 2 ? [100] : tr.size <= 4 ? [70, 30] : [50, 25, 12.5, 12.5];
    // Qo'shimcha sovrin butunlay chempionga, badallar o'rinlarga bo'linadi (tour.rs).
    const pool = tr.pool + tr.bonus;
    const prizesHtml = pay ? tr.payouts.map((p, i) => `<div class="row ${p[0] === S.me.id ? "self" : ""}">${medal(i)}<b class="grow cut">${esc(p[0] === S.me.id ? t("you") : nick(tourName(tr, p[0]), 14))}</b>${coin(p[1])}</div>`).join("")
      : pool ? `<div class="ladder">${share.map((w, i) => Math.floor((tr.pool * w) / 100) + (i ? 0 : tr.bonus)).map((n, i) => (n ? `<div class="st">${medal(i)}${coinShort(n)}</div>` : "")).join("")}</div>` : "";
    const info = `<div class="center small"><b>${esc(gameName(tr.game))} · ${esc(t("tour_players", { n: tr.players.length, m: tr.size }))}</b><br>${statusLine(tr)}</div>
      <div class="t-money"><div><small>${esc(t("tour_fee"))}</small>${tr.fee ? coin(tr.fee) : `<b>${esc(t("tour_free"))}</b>`}</div>
        <div><small>${esc(t("tour_pool"))}</small>${coin(pool)}</div></div>${prizesHtml}`;
    const body = tr.rounds.length ? bracketHtml(tr)
      : tr.players.map((p) => `<div class="row ${p.id === S.me.id ? "self" : ""}">${face(p, "xs")}<b class="grow cut">${esc(p.name)}</b></div>`).join("");
    return `<div class="page">${head(tr.name, { back: "tours" })}
      <div class="cols"><div class="panel col"><div class="scroll">${info}</div>${btns.length ? `<div class="col-foot">${btns.join("")}</div>` : ""}</div>
        <div class="panel col w2"><div class="scroll"><div class="sec">${esc(t(tr.rounds.length ? "tour_bracket" : "tour_list"))}</div>${body}</div></div></div></div>`;
  }

  function tourCreateSheet() {
    const s = S.tourSet;
    const fees = [0, 100, 500, 1000, 5000];
    const f = (label, body, cls) => `<div class="field ${cls || ""}"><div class="lbl">${esc(t(label))}</div>${body}</div>`;
    return `<h2>${esc(t("tour_new"))}</h2>
      <div class="two"><div class="body">${seg("t_game", ["bura", "durak"], s.game, gameName, null, "topt")}
          ${f("tour_size", seg("t_size", [4, 8, 16, 32], s.size, null, null, "topt"))}
          ${f("tour_fee", seg("t_fee", fees, s.fee, (v) => (v ? short(v) : "0"), (v) => v > balance() && !s.official, "topt"))}</div>
        <div class="body">${f("tour_delay", seg("t_delay", [5, 15, 30, 60, 180, 720], s.delay, delayName, null, "topt"), "grid3")}
          ${input("tname", t("tour_name"))}
          ${S.admin ? toggle("t_official", s.official, t("tour_official"), "", "topt") : ""}
          ${S.admin && s.official ? input("tbonus", t("tour_bonus"), "number") : ""}</div></div>
      <button class="btn gold big" data-act="tour-create">${esc(t("tour_new"))}</button>`;
  }

  function matchText(m) {
    const s = Math.max(0, m.m.join_in_s - Math.floor((Date.now() - m.at) / 1000));
    return t("tour_match_text", { stage: roundName(m.m.round, m.m.rounds), name: m.m.opponent, s });
  }
  function tourMatchSheet(m) {
    return `<i class="art">${ART.big("trophy")}</i><h2>${esc(t("tour_match_title"))}</h2>
      <div class="center"><b>${esc(m.m.name)}</b></div>
      <div class="txt center" data-match-left data-live>${esc(matchText(m))}</div>
      <button class="btn green big" data-act="tour-go" data-v="${esc(m.m.code)}">${esc(t("tour_play"))}</button>`;
  }

  function onError(m) {
    // Kirish ma'lumoti eskirgan bo'lsa (ilova bir kundan ortiq ochiq turgan) qayta ulanish ham foyda bermaydi.
    if (m.code === "auth" && (!S.live || ++authFails > 1)) {
      S.authError = m.message || t("e_auth");
      render();
      return;
    }
    if (S.busy && (m.req === undefined || m.req === S.busy.req)) S.busy = null;
    if (S.btWait) { S.btWait = null; send({ type: "battle" }); } // jang shu orada tugagan bo'lishi mumkin
    S.instaSent = null;
    if (S.keySent) {
      S.keySent = false;
      if (m.code === "bad_request") { toast(lang === "uz" && m.message ? m.message.charAt(0).toUpperCase() + m.message.slice(1) : t("adm_key_no"), true); return; }
    }
    if (m.code === "stale" || m.code === "duplicate") { render(); return; }
    // Boshlangan o'yini bor: server uni o'sha stolga qaytaradi, holati shu xabar ortidan keladi.
    if (m.code === "in_game") {
      S.pendingJoin = S.leftCode = S.afterOpen = null;
      S.opening = 0;
      toast(errText(m), true);
      render();
      return;
    }
    if (S.pendingJoin && m.req === undefined && ["not_found", "full", "started", "bot_table", "limit", "funds", "unavailable", "not_member", "group_only"].includes(m.code)) {
      const silent = S.pendingJoin.silent;
      if (S.table && S.table.code === S.pendingJoin.code) clearTable();
      if (silent || S.pendingJoin.code === store.get("table")) store.del("table");
      S.pendingJoin = null;
      S.afterOpen = null;
      if (!silent && !(m.code === "not_member" && S.gate)) toast(errText(m), true);
      // Taklif yoki guruhdagi e'lon bilan kelgan, joy esa band: boshqa ochiq stollarni ko'rsatamiz.
      if (!silent && !S.table && !S.modal && ["not_found", "full", "started"].includes(m.code)) { handlers["open-list"](); return; }
      if (!YANDEX) askRegion(); // stol topilmadi: bosh sahifada qolgan odamdan viloyati so'raladi
      render();
      return;
    }
    // Kutib turgan stol yopilib qolgan: bot o'yini davom etadi.
    if (S.holdWait && !S.pendingJoin && m.req === undefined && ["not_found", "full", "started", "limit", "funds", "unavailable", "not_member", "group_only"].includes(m.code)) {
      const shown = S.table && S.table.code === S.holdWait;
      S.holdWait = S.hold = null;
      store.del("hold");
      if (shown) clearTable();
      render();
      return;
    }
    // Majburiy kanal oynasi o'zi tushuntiradi.
    if (m.code === "not_member" && S.gate) { S.afterOpen = null; S.opening = 0; render(); return; }
    if (m.code === "not_member" && Date.now() - (S.quiet || 0) < 8000) { S.quiet = 0; render(); return; }
    haptic("error");
    S.afterOpen = null;
    S.opening = 0;
    S.buying = null;
    // Admin xatolari server matni bilan (sababi aniq ko'rinsin).
    const raw = ["admin", "tour", "tours"].includes(S.screen) && ["bad_request", "not_found", "forbidden", "unavailable", "limit", "started", "full"].includes(m.code);
    toast(raw && m.message ? m.message.charAt(0).toUpperCase() + m.message.slice(1) : errText(m), true);
    render();
  }

  function errText(m) {
    if (m.code === "illegal" && lang === "uz" && m.message) {
      return m.message.charAt(0).toUpperCase() + m.message.slice(1) + ".";
    }
    const key = "e_" + m.code;
    const s = t(key);
    return s === key ? (m.message || m.code) : s;
  }

  function clearTable() {
    flowReset();
    afterFlow = [];
    S.queued = null;
    S.table = null;
    S.sel = [];
    S.busy = null;
    S.over = S.paid = S.peek = false;
    S.chatOpen = false;
    store.del("table");
    if (S.modal && ["result", "leave", "player"].includes(S.modal.kind)) S.modal = null;
    syncVoice();
    const h = S.hold;
    if (h) { S.hold = null; store.del("hold"); showState(h); return; } // bot o'yini tugadi: kutish xonasiga qaytamiz
    if (newWeb) setTimeout(renew, 600);
    if (S.me && S.conn === "open") refresh();
    offerIcon();
  }

  // Stoldan chiqilgach sahifa yangi versiyaga o'tadi: «chiqdim» xabari yetib borgach va odam bosh sahifada bo'sh turganda.
  function renew() {
    if (!newWeb || S.table) return;
    if (S.screen !== "home" || S.modal || S.opening || S.conn !== "open") setTimeout(renew, 1000);
    else outdated(newWeb);
  }

  // ---------- bot yozishiga ruxsat ----------
  // Havola bilan to'g'ri ilovaga kirgan odam botda START bosmagan: ruxsat bermaguncha bot unga yozolmaydi.
  // Telegram'ning o'z oynasi bosh sahifa bo'sh turganda chiqadi, rad etsa uch kundan keyin yana.
  const ASK_WRITE = 3 * 86400e3;
  let calm = 0;
  setInterval(() => {
    if (!tg || !tg.requestWriteAccess || !tg.isVersionAtLeast("6.9")) return;
    const u = tg.initDataUnsafe && tg.initDataUnsafe.user;
    const free = u && !u.allows_write_to_pm && !S.gate && S.live && S.conn === "open" && S.screen === "home" && !S.modal && !S.table && !S.pendingJoin && !document.hidden;
    calm = free ? calm + 1 : 0;
    if (calm < 3 || Date.now() - (store.get("write_ask") || 0) < ASK_WRITE) return;
    calm = 0;
    store.set("write_ask", Date.now());
    try { tg.requestWriteAccess((ok) => { if (ok) u.allows_write_to_pm = true; }); } catch { /* bu Telegram'da yo'q */ }
  }, 2000);

  // ---------- telefon ekranidagi belgi ----------
  // Telegram (8.0 dan) o'yin belgisini telefon ekraniga qo'yib beradi: keyin oddiy ilovadek bir bosishda ochiladi.
  // Qo'yilganini Telegram aytadi; ayta olmaydigan telefonlarda ("unknown") so'rovdan qaytishning o'zi yetarli.
  const iconAble = () => ["missed", "unknown", "added"].includes(S.icon);
  function checkIcon() {
    if (!tg || !tg.checkHomeScreenStatus || !tg.isVersionAtLeast("8.0")) return;
    const asked = S.iconAsk;
    S.iconAsk = 0;
    try {
      tg.checkHomeScreenStatus((st) => {
        S.icon = st;
        if (asked && (st === "added" || st === "unknown")) iconDone(); else render();
      });
    } catch { /* bu Telegram'da yo'q */ }
  }
  function iconDone() {
    S.icon = "added";
    S.iconAsk = 0;
    S.iconGot = true;
    if (!S.iconTask || !S.iconTask.done) send({ type: "icon_added" });
    render();
  }
  // Uchinchi o'yindan keyin, bosh sahifaga qaytganda bir marta taklif qilinadi (keyin Vazifalarda turadi).
  function offerIcon(fresh) {
    if (!["missed", "unknown"].includes(S.icon) || (store.get("games") || 0) < 3 || store.get("iconAsked")) return;
    if (!fresh) { S.iconOffer = true; send({ type: "tasks" }); return; }
    S.iconOffer = false;
    if (!S.iconTask || S.iconTask.done || S.table || S.modal || S.screen !== "home") return;
    store.set("iconAsked", 1);
    banner({ pic: "phone", title: t("icon_t"), sub: coin(S.iconTask.reward), act: ["icon-add", "", t("add")], ms: 10000 });
  }

  // ---------- raqib kutayotganda bot bilan o'ynab turish ----------
  // Onlayn stol orqada ochiq turadi (S.hold). Stol to'lishi bilan bot o'yini yopiladi va
  // onlayn stolning 5 soniyalik sanog'i ko'rsatiladi.
  const seated = (tbl) => tbl.seats.filter(Boolean).length;
  function onHold(tbl) {
    const more = S.hold && seated(tbl) > seated(S.hold);
    tbl._at = performance.now();
    S.hold = tbl;
    if (tbl.stage === "waiting" && tbl.start_in_ms == null) {
      if (more) { sfx("call"); haptic("light"); }
      render();
      return;
    }
    S.hold = null;
    store.del("hold");
    quitTable();
    onState(tbl);
    sfx("call");
    haptic("success");
  }
  // Boshqa onlayn stolga o'tilsa kutib turgani bo'shatiladi (tikishi qaytadi).
  function dropHold() {
    if (!S.hold) return;
    send({ type: "leave", code: S.hold.code });
    S.hold = null;
    store.del("hold");
  }

  // ---------- o'yin ritmi ----------
  // Serverdan kelgan holatlar shu navbatga tushadi va ketma-ket ko'rsatiladi (oraliq holatlarni flow.js tuzadi):
  // karta tushadi, qo'l ko'rinib turadi, yig'iladi, tarqatiladi. S.table — ekrandagi holat.
  const inbox = [];
  let flowTimer = 0;
  let afterFlow = []; // ko'rsatish tugagach bajariladigan ishlar (reyting va tajriba xabarlari oldinroq chiqib ketmasin)
  const flowBusy = () => !!flowTimer || inbox.length > 0;
  function flowReset() { clearTimeout(flowTimer); flowTimer = 0; inbox.length = 0; }
  function onState(tbl) {
    if (S.leftCode && tbl.code === S.leftCode) return;
    if (S.pendingJoin && S.pendingJoin.code === tbl.code) S.pendingJoin = null;
    if ((S.hold && S.hold.code === tbl.code) || S.holdWait === tbl.code) {
      S.holdWait = null;
      if (S.table && S.table.code !== tbl.code && S.table.mode === "bot") { onHold(tbl); return; }
      S.hold = null;
    }
    // Yangi o'yin boshlandi: oldingi natijalar (tajriba, reyting, seriya) tozalanadi.
    if (tbl.stage !== "finished") S.after = {};
    tbl._at = performance.now();
    const last = inbox.length ? inbox[inbox.length - 1].t : S.table;
    if (last && last.code !== tbl.code) flowReset();
    // Raqib chiqib ketdi yoki uzoq javob bermayapti: o'rnida bot yuradi, qolganlar buni bilsin.
    if (last && last.code === tbl.code && tbl.stage === "playing") tbl.seats.forEach((p, i) => {
      const was = last.seats[i];
      if (i !== tbl.you && p && p.autopilot && !p.bot && was && !was.autopilot) toast(t("bot_for", { name: nick(p.name) }));
    });
    if (document.hidden) { flowReset(); inbox.push({ t: tbl, ms: 0 }); }
    else inbox.push(...KXF.steps(last, tbl));
    if (!flowTimer) flowNext();
  }
  function flowNext() {
    flowTimer = 0;
    while (inbox.length) {
      const s = inbox.shift();
      showState(s.t);
      // Orqada qolib ketsak (tarmoq uzilib qaytgan bo'lsa) tezroq ko'rsatamiz.
      const ms = s.ms * (inbox.length > 5 ? 0.35 : 1);
      if (ms) { flowTimer = setTimeout(flowNext, ms); return; }
    }
    // Navbatda turgan yurish: ko'rsatish tugashi bilan yuboriladi.
    const q = S.queued;
    if (q) { S.queued = null; S.sel = []; act(q); }
    const list = afterFlow;
    afterFlow = [];
    list.forEach((fn) => fn());
  }
  // Ko'rsatish tugagach (yoki hozir hech narsa ko'rsatilmayotgan bo'lsa ms dan keyin).
  function whenIdle(ms, fn) {
    if (flowBusy()) afterFlow.push(() => setTimeout(fn, ms)); else setTimeout(fn, ms);
  }
  // Stol bosildi: ko'rsatib turilgan qo'l kutmasdan yig'iladi.
  function flowSkip() {
    if (!flowTimer || !S.table || !S.table._look || performance.now() - S.shownAt < 700) return false;
    clearTimeout(flowTimer);
    flowNext();
    return true;
  }
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden || !flowBusy()) return;
    // Ilova yopildi: oxirgi holatga o'tamiz (qaytganda eski animatsiyalar o'ynamaydi).
    clearTimeout(flowTimer);
    flowTimer = 0;
    if (inbox.length) inbox.splice(0, inbox.length - 1);
    if (inbox.length) inbox[0].ms = 0;
    flowNext();
  });

  function showState(tbl) {
    endPeek();
    const prev = S.table && S.table.code === tbl.code ? S.table : null;
    if (!prev) {
      if (tbl.mode !== "bot") dropHold();
      else if (S.table && S.table.stage === "waiting" && S.table.mode !== "bot" && S.table.you != null) { S.hold = S.table; store.set("hold", S.hold.code); }
      S.sel = [];
      S.over = S.paid = false;
      S.queued = null;
      S.bubbles = {};
      S.called = {};
      S.opening = 0;
      S.fresh = false; // o'ynashni boshladi: kutib olish oynasi endi kerak emas
      S.taught = 0;
      if (S.modal && S.modal.kind !== "tourmatch") S.modal = null;
      hideBanner();
      if (toastTimer && !$toast.classList.contains("err")) nextToast(); // oldingi ekranning xabari raqibni to'smasin
    }
    S.table = tbl;
    S.shownAt = performance.now();
    S.tableAt = Date.now() - (S.shownAt - (tbl._at || S.shownAt));
    preloadGame();
    store.set("table", tbl.code);
    settleBusy(tbl);
    S.lastReq = Math.max(S.lastReq, tbl.your_req || 0);

    // Taymer: bir yurish uchun to'liq vaqtni eslab qolamiz.
    const key = tbl.rev + ":" + (tbl.pending || []).join(",");
    if (tbl.deadline_ms != null) {
      S.deadlineAt = tbl._at + tbl.deadline_ms;
      if (key !== S.deadlineKey || !S.deadlineTotal) S.deadlineTotal = Math.max(S.deadlineAt - S.shownAt, 1000);
    } else {
      S.deadlineAt = 0;
    }
    S.deadlineKey = key;
    // Onlayn stol to'ldi: o'yin boshlanishigacha sanoq.
    S.startAt = tbl.stage === "waiting" && tbl.start_in_ms != null ? tbl._at + tbl.start_in_ms : 0;

    // Tanlangan kartalar hali qo'lda va hozir yurib bo'ladigan bo'lsa qoladi.
    const hand = myHand(tbl);
    S.sel = S.sel.filter((c) => hand.includes(c));
    if (S.sel.length && isMyTurn(tbl)) S.sel = playableSel(tbl);

    syncVoice();
    // Qayta o'yin tikishsiz bo'ldi (kutish xonasida bu sanoq ostida yozib turiladi).
    if (prev && prev.stage === "finished" && prev.stake > 0 && !tbl.stake && withAi(tbl)) toast(t("ai_free"));
    const mine = isMyTurn(tbl) && !(prev && isMyTurn(prev));
    if (mine) { haptic("turn"); sfx("turn"); }
    if (tbl.stage === "finished") {
      if (!S.over) { S.over = true; gameOver(tbl); }
      // Bank biroz keyin, alohida holatda bo'linadi: tangalar shunda uchadi.
      if (tbl.result && !S.paid) { S.paid = true; payday(tbl); }
      if (prev && prev.stage === "finished" && tbl.seats.some((s, i) => s && !s.bot && i !== tbl.you && s.ready && prev.seats[i] && !prev.seats[i].ready)) { sfx("call"); haptic("medium"); }
    } else {
      S.over = S.paid = false;
      if (S.modal && S.modal.kind === "result") S.modal = null;
    }
    render();
    // Do'st bilan stol ochildi: darhol ulashish oynasi yoki tanlangan do'stga chaqiruv.
    if (S.afterOpen && tbl.stage === "waiting") {
      const a = S.afterOpen;
      S.afterOpen = null;
      if (a.call) send({ type: "call_friend", player: a.call, code: tbl.code });
      else if (a.share) handlers.invite();
    }
    botMood(prev, tbl);
    if (mine && window.FX) FX.nudge($app.querySelectorAll("[data-hand] .card:not(.sel)"));
  }

  // Yakuniy o'rinlar, birinchisidan boshlab: [stol o'rni, joyi]. O'yin tugaguncha chiqib ketgan yutmaydi, garchi
  // o'rnidagi bot birinchi bo'lsa ham: u oxirida turadi, qolganlar bir pog'ona ko'tariladi (serverda outcome() ham shunday).
  function places(tbl) {
    const g = buraView(tbl), v = durakView(tbl), quit = tbl.quit || [], out = [];
    const all = tbl.seats.map((_, i) => i);
    const groups = g ? (g.standings || []).map((x) => x.seats) : !v ? [] : v.loser == null ? [all] : [all.filter((i) => i !== v.loser), [v.loser]];
    let place = 1;
    for (const x of groups.map((grp) => grp.filter((i) => !quit.includes(i))).concat([quit])) {
      for (const i of x) out.push([i, place]);
      place += x.length;
    }
    return groups.length ? out : [];
  }
  // Men uchun yakun: "win", "share" (Burada 2–3-o'rin, bankdan ulush), "draw" yoki "lose".
  function outcome(tbl) {
    if (tbl.you == null) return "lose";
    const v = durakView(tbl);
    if (v && v.loser == null) return "draw";
    const mine = places(tbl).find((x) => x[0] === tbl.you);
    if (mine && mine[1] === 1) return "win";
    return tbl.result && tbl.result[tbl.you] > 0 ? "share" : "lose";
  }
  // O'yin tugadi (oxirgi qo'l ko'rsatilib bo'lgach): natija oynasi, g'alaba ohangi va konfetti.
  function gameOver(tbl) {
    S.modal = { kind: "result", at: performance.now() };
    S.chatOpen = false;
    document.querySelectorAll(".fx-pop").forEach((x) => x.remove());
    store.set("games", (store.get("games") || 0) + 1);
    const won = outcome(tbl) === "win";
    haptic(won ? "success" : "medium");
    setTimeout(() => { sfx(won ? "win" : "lose"); if (won && window.FX) FX.confetti(110); }, 150);
  }
  function payday(tbl) {
    const gain = tbl.you != null ? tbl.result[tbl.you] : 0;
    if (!(gain > 0) || !window.FX) return;
    const wait = S.modal && S.modal.at ? 650 - (performance.now() - S.modal.at) : 0;
    setTimeout(() => { const el = $modal.querySelector(".prize .delta"); if (el) { FX.coins(el, $modal.querySelector("[data-bal2]"), 18); sfx("coin"); } }, Math.max(80, wait));
  }

  // ---------- stol ma'lumotlaridan foydali qiymatlar ----------
  const buraView = (tbl) => (tbl && tbl.play && tbl.play.game === "bura" ? tbl.play : null);
  const durakView = (tbl) => (tbl && tbl.play && tbl.play.game === "durak" ? tbl.play.view : null);
  function myHand(tbl) {
    const b = buraView(tbl);
    if (b) return b.deal.hand;
    const d = durakView(tbl);
    return d ? d.hand : [];
  }
  function isMyTurn(tbl) {
    if (!tbl || tbl.you == null || tbl.stage !== "playing") return false;
    return (tbl.pending || []).includes(tbl.you);
  }
  const seatName = (tbl, i) => {
    if (i === tbl.you) return t("you");
    const s = tbl.seats[i];
    return s ? s.name : "—";
  };
  // Tor joyda uzun ismning faqat birinchi so'zi (kesilgan yozuv chiqmasin).
  // AI raqibning ismi «AI» bilan tugaydi: ism qisqarsa ham shu qismi qoladi.
  const nick = (name, max = 12) => {
    const s = String(name || "").trim();
    if ([...s].length <= max) return s;
    return s.endsWith(" AI") ? s.split(/\s+/)[0] + " AI" : s.split(/\s+/)[0];
  };
  // Uzun ism kesilib qolmasin: eni shu shriftning o'zida o'lchanadi (`--em`), CSS harfni joyga qarab biroz kichraytiradi.
  const ems = new Map();
  let ruler = null;
  // Shrift ism chizilgandan keyin yetib kelsa eni boshqacha chiqadi: qayta o'lchanadi (yozuv kesilib qolmasin).
  if (document.fonts && document.fonts.addEventListener) document.fonts.addEventListener("loadingdone", () => { ems.clear(); render(); });
  const emOf = (name) => {
    if (!ems.has(name)) {
      if (!ruler) {
        ruler = document.createElement("canvas").getContext("2d");
        ruler.font = `600 100px ${getComputedStyle(document.documentElement).getPropertyValue("--sans")}`;
      }
      ems.set(name, Math.max(1, ruler.measureText(name).width / 100 + 0.05).toFixed(2));
    }
    return ems.get(name);
  };
  const sized = (name) => ` style="--em:${emOf(name)}"`;
  // Ro'yxat qatoridagi ism: kichik ekranda faqat birinchi so'z, baribir sig'masa harfi kichrayadi.
  const rowName = (name, max, ai) => {
    const s = { ai }, n = nick(name, KXV.w() < 700 ? 12 : max);
    return `<i${seatSized(s, n)}>${seatHtml(s, n)}</i>`;
  };
  // AI raqib ismidan keyin «AI» o'rnida kichik robot turadi (bosilsa «AI raqib» deb chiqadi).
  const bare = (s, name) => s && s.ai ? String(name).replace(/ AI$/, "") : name;
  const robot = () => `<i class="aim" title="${esc(t("ai_opp"))}">${ART.icon("bot")}</i>`;
  const seatHtml = (s, name) => esc(bare(s, name)) + (s && s.ai ? robot() : "");
  const seatSized = (s, name) => sized(bare(s, name) + (s && s.ai ? " M" : ""));
  // Birinchi belgi: emoji bilan boshlangan ism ham buzilmaydi.
  const initial = (name) => esc(([...String(name || "").trim()][0] || "?").toUpperCase());
  const gameName = (g) => t(g === "durak" ? "durak" : "bura");

  // Taklif: Telegram 8.0+ da bot tayyorlagan tugmali xabar (`shareMessage`) — tugma
  // stolni darhol ochadi. Eski Telegram yoki xato bo'lsa oddiy ulashish havolasi.
  let shareWait = null;
  function shareInvite(req, fallback) {
    const can = tg && typeof tg.shareMessage === "function" && tg.isVersionAtLeast && tg.isVersionAtLeast("8.0") && S.config.bot;
    if (!can || !send({ type: "share_invite", ...req })) { fallback(); return; }
    clearTimeout(shareWait && shareWait.timer);
    shareWait = { fallback, timer: setTimeout(() => { const w = shareWait; shareWait = null; if (w) w.fallback(); }, 5000) };
  }
  function onShareReady(id) {
    const w = shareWait;
    shareWait = null;
    if (!w) return;
    clearTimeout(w.timer);
    if (!id) { w.fallback(); return; }
    S.shareFallback = w.fallback;
    try { tg.shareMessage(id); } catch { w.fallback(); }
  }
  // Odam oynani o'zi yopgan bo'lsa (USER_DECLINED) ikkinchi oyna ochilmaydi; haqiqiy xatoda oddiy havola chiqadi.
  if (tg && tg.onEvent) tg.onEvent("shareMessageFailed", (e) => {
    const f = S.shareFallback;
    S.shareFallback = null;
    if (f && (!e || e.error !== "USER_DECLINED")) f();
  });
  function shareLink(link, text) {
    if (tg && tg.openTelegramLink && S.config.bot) tg.openTelegramLink(`https://t.me/share/url?url=${enc(link)}&text=${enc(text)}`);
    else if (navigator.share) navigator.share({ title: "KartaXona", text, url: link }).catch(() => {});
    else copy(link);
  }

  function cleanCode(s) {
    const x = String(s).toUpperCase();
    const m = x.match(/JOIN[_=]([A-Z0-9]{6})(?![A-Z0-9])/) || x.match(/([A-Z0-9]{6})\s*$/);
    return m ? m[1] : "";
  }

  // ---------- yurish yuborish ----------
  function act(move) {
    const tbl = S.table;
    if (!tbl || S.busy) return;
    // Qo'l ko'rsatilayotganda yoki kartalar tarqatilayotganda yurish navbatda turadi va
    // ko'rsatish tugashi bilan o'zi yuboriladi (o'yinchi kutib turishi shart emas).
    if (flowBusy()) {
      S.queued = move;
      haptic("light");
      flowSkip();
      return true; // tanlov ko'rinib turadi
    }
    // Menda kombinatsiya (Moskva va boshqalar): e'loni chiqyapti, server uni o'zi to'liq yuradi. Shoshib
    // tashlangan bitta karta uni buzmaydi, qo'lda qoladi.
    const g = move.cards && buraView(tbl);
    if (g && g.deal.combination_lead && g.deal.combination_lead.seat === tbl.you && !sameSet(move.cards, comboCards(g.deal.hand, suit(g.deal.trump_card)))) {
      S.sel = [];
      render();
      return;
    }
    const req = Math.max(tbl.your_req || 0, S.lastReq) + 1;
    S.lastReq = req;
    const msg = { type: "action", code: tbl.code, rev: tbl.rev, req, move };
    // Aloqa uzilib turgan bo'lsa karta qo'ldan chiqib kutadi: qayta ulanish bilan yurish o'zi yuboriladi.
    const lost = !!(S.pendingJoin && S.pendingJoin.code === tbl.code) || !send(msg);
    S.busy = { req, rev: tbl.rev, cards: moveCards(move), msg, play: JSON.stringify(tbl.play), at: Date.now(), lost };
    haptic("medium");
    // Ikki marta o'zi yurdi: barmoq ko'rsatgich boshqa kerak emas.
    if (!store.get("tut") && ++S.taught >= 2) store.set("tut", 1);
    // Javob kelmasa karta qo'lga qaytadi. Aloqa uzilgan bo'lsa qayta ulanish kutiladi: yurish o'zi qayta yuboriladi.
    const busy = S.busy;
    const free = () => {
      if (S.busy !== busy) return;
      if (Date.now() - busy.at < (S.conn === "open" ? 5900 : 20000)) { setTimeout(free, 500); return; }
      S.busy = null;
      render();
    };
    setTimeout(free, 6000);
    render();
  }
  // Yangi holat keldi: yurish qabul qilindimi. Aloqa uzilib yo'lda qolgan bo'lsa va stolda hech narsa
  // o'zgarmagan bo'lsa qayta yuboriladi (raqami o'sha: server bitta yurishni ikki marta bajarmaydi).
  function settleBusy(tbl) {
    const b = S.busy;
    if (!b) return;
    if (b.lost && b.msg.code === tbl.code && (tbl.your_req || 0) < b.req && isMyTurn(tbl) && JSON.stringify(tbl.play) === b.play) {
      b.lost = false;
      b.at = Date.now();
      b.rev = b.msg.rev = tbl.rev;
      if (send(b.msg)) return;
    }
    if (b.lost || tbl.rev > b.rev || tbl.your_req >= b.req) S.busy = null;
  }

  const moveCards = (m) => m.cards || (m.action && (m.action.attack || m.action.transfer || (m.action.beat && [m.action.beat.with]))) || [];

  // ---------- xabarlar ----------
  // Xabarlar navbat bilan chiqadi (biri ikkinchisini yopib yubormaydi), xato esa darhol.
  const toasts = [];
  let toastTimer = 0;
  function toast(text, err) {
    if (!text) return;
    if (err) toasts.length = 0;
    else if (toasts.some((x) => x.text === text) || (toastTimer && $toast.textContent === text)) return;
    toasts.push({ text, err });
    if (err || !toastTimer) nextToast();
  }
  function nextToast() {
    clearTimeout(toastTimer);
    toastTimer = 0;
    const x = toasts.shift();
    document.body.classList.toggle("told", !!x); // xabar sahifa sarlavhasi o'rnida turadi
    if (!x) { $toast.className = ""; return; }
    $toast.textContent = x.text;
    $toast.className = "show" + (x.err ? " err" : "");
    toastTimer = setTimeout(nextToast, toasts.length ? 1800 : 2600);
  }

  // ---------- chizish ----------
  // Ekran HTML matni va uning belgisi. Belgi o'zgarmasa sahifada faqat farqi yangilanadi (dom.js).
  function view() {
    if (S.authError) return ["auth", authScreen()];
    if (!KXN.initData()) return ["tg", openInTelegram()];
    if (!S.me) return ["splash", splash()];
    const tbl = S.table;
    if (tbl && tbl.stage === "waiting") return ["wait:" + tbl.code, waitingRoom(tbl)];
    if (tbl) return ["game:" + tbl.code, gameScreen(tbl)];
    const f = { entry: entryScreen, friendmode: friendModeScreen, open: lobbyScreen, create: createScreen, shop: shopScreen, tasks: tasksScreen, league: leagueScreen, tours: toursScreen, tour: tourScreen, friends: friendsScreen, battle: battleScreen, admin: S.admin && adminScreen }[S.screen];
    return f ? [S.screen, f()] : ["home", homeScreen()];
  }
  const netbar = () => {
    // Birinchi ulanish odatda bir zumda bo'ladi: yozuv faqat cho'zilsa yoki tugma bosib kutilsa chiqadi.
    const lost = S.live || retry > 0;
    const off = !!S.me && !S.authError && S.conn !== "open" && (lost ? Date.now() - S.lostAt > SHORT_LOSS : outbox.length > 0 || Date.now() - born > 2500);
    document.body.classList.toggle("off", off);
    return off ? `<div class="netbar ${lost ? "" : "soft"}" data-key="net">${esc(t(lost ? "offline" : "connecting"))}</div>` : "";
  };

  function render() {
    document.documentElement.lang = lang;
    let [id, html] = view();
    document.documentElement.classList.toggle("kx-hub-open", MULTI && ["home", "entry"].includes(id));
    const game = id.startsWith("game:");
    if (id === "splash" && !S.drawnOnce) return; // sahifadagi ochilish ekrani o'z holicha turadi (animatsiyasi uzilmaydi)
    S.drawnOnce = true;
    document.documentElement.classList.toggle("sub", !game && !["home", "splash", "auth", "tg"].includes(id)); // ro'yxatli ekranlarda fon to'qroq
    // Kartalar faqat stol holati o'zgarganda uchadi; tanlash va shunga o'xshash yangilanishlar yengil.
    const moved = game && S.drawn !== S.table;
    const snap = moved && window.FX ? FX.capture($app) : null;
    S.drawn = game ? S.table : null;
    const ch = KXD.update($app, html + netbar(), id);
    if (ch) {
      // Stol birinchi marta (yoki ekran o'zgarganda) o'lchanadi va shu zahoti aniq o'lcham bilan yangilanadi.
      if (game && measure(S.table)) { [id, html] = view(); KXD.update($app, html + netbar(), id); }
      if (window.FX) {
        if (moved) {
          const base = snap || (S.table._deal ? FX.empty($app) : null);
          if (base) FX.play($app, base, fxCtx(S.table));
        }
        if (ch === 2 && $app.firstElementChild) $app.firstElementChild.classList.add("scr-in");
        // Tanga hisobi o'zgarsa sanab ko'rsatiladi.
        const bal = S.wallet ? S.wallet.balance : null;
        const be = $app.querySelector("[data-bal] .coins");
        if (be && bal != null && S.shownBal != null && S.shownBal !== bal) FX.countTo(be, S.shownBal, bal, money);
        if (bal != null) S.shownBal = bal;
      }
      if (ch === 2) $app.scrollTop = 0, window.scrollTo(0, 0);
    }
    if (S.table) comboAnnounce(S.table);
    placeBanner();
    renderModal();
    syncTelegram();
    tick();
    syncOrientationPrompt();
    if (window.KXY) KXY.frame(!!(S.table && S.table.stage === "playing" && !S.modal && S.conn === "open"), S.live && S.screen !== "splash");
  }

  // Kimdadir kombinatsiya bo'lsa (server `combination_lead` yuboradi), ikkala tomonga ham
  // katta ogohlantirish chiqadi. Server qo'l ko'rsatib bo'lingach `combo_warn_ms` (~2 s) ogohlantiradi,
  // keyin kartalarni o'zi yuradi: e'lon shu oraliqda turadi va kartalar yurilganda yo'qoladi.
  // Stol o'rtasida keyin «★ Bura» yozuvi qoladi.
  let comboTimer = 0;

  // Bura kombinatsiyalari (server qoidasi bilan bir xil, core/bura/deal.rs Combination::of):
  // Bura — to'rtta kozir, Molodka — kozir bo'lmagan bir mastdan to'rt karta,
  // Moskva — kozir tuzi bor uch tuz, tuz va o'nliklar — to'rttalasi A yoki 10.
  function comboOf(hand, trumpSuit) {
    if (!hand || hand.length !== 4) return null;
    if (hand.every((c) => suit(c) === trumpSuit)) return "four_trumps";
    if (hand.every((c) => suit(c) === suit(hand[0]))) return "molodka";
    const aces = hand.filter((c) => rank(c) === "A");
    if (aces.length >= 3 && aces.some((c) => suit(c) === trumpSuit)) return "three_aces";
    if (hand.every((c) => rank(c) === "A" || rank(c) === "10")) return "aces_and_tens";
    return null;
  }

  // Kombinatsiya bilan birga tashlanadigan kartalar (core Combination::cards bilan bir xil):
  // Moskvada tuzlar, qolganlarida butun qo'l. Har xil mastda bo'lsa ham bitta yurish.
  function comboCards(hand, trumpSuit) {
    const k = comboOf(hand, trumpSuit);
    if (!k) return null;
    return k === "three_aces" ? hand.filter((c) => rank(c) === "A") : hand.slice();
  }
  const sameSet = (a, b) => !!a && !!b && a.length === b.length && a.every((c) => b.includes(c));

  // Kombinatsiya chiqqanda stol ustida katta e'lon: raqib yurganda ham, o'zimizda bo'lganda ham.
  // Har bir holat bir marta ko'rsatiladi.
  function comboAnnounce(tbl) {
    const g = buraView(tbl);
    const d = g && tbl.stage === "playing" ? g.deal : null;
    const c = d && !d.finished && !d.trick ? d.combination_lead : null;
    if (!c) {
      if (S.comboKey) { S.comboKey = null; clearTimeout(comboTimer); document.querySelectorAll(".combo-banner").forEach((x) => x.remove()); }
      return;
    }
    const key = `${tbl.code}:${g.deal_no}:${c.seat}:${c.kind}:${d.stock}:${d.hand_counts.join(",")}`;
    if (S.comboKey === key) return;
    S.comboKey = key;
    const mine = c.seat === tbl.you;
    const sub = mine ? t("combo_auto_you") : t("combo_auto", { name: seatName(tbl, c.seat) });
    const left = tbl.combo_ms != null ? tbl.combo_ms - (performance.now() - tbl._at) : 2200;
    const warn = tbl.combo_warn_ms != null ? tbl.combo_warn_ms : 2200;
    clearTimeout(comboTimer);
    comboTimer = setTimeout(() => { if (S.comboKey === key) comboBanner(c.kind, sub, mine, warn + 1500); }, Math.max(0, left - warn));
  }

  function comboBanner(combo, sub, mine, ms) {
    document.querySelectorAll(".combo-banner").forEach((x) => x.remove());
    const el = document.createElement("div");
    el.className = "combo-banner" + (mine ? " mine" : "");
    if (ms) el.style.animationDuration = ms / 1000 + "s";
    el.innerHTML = `<div class="cb-in"><div class="cb-star">★</div><div class="cb-name">${esc(t(combo))}</div>
      <div class="cb-what">${esc(t(combo + "_d"))}</div><div class="cb-sub">${esc(sub)}</div></div>`;
    document.body.appendChild(el);
    sfx("combo");
    haptic("success");
    setTimeout(() => el.remove(), ms || 2300);
  }

  // Effektlar uchun: kim oldi, kimdan boshlab tarqatiladi (flow.js belgilari).
  function fxCtx(tbl) {
    return {
      you: tbl.you, players: tbl.seats.length, won: tbl._won, deal: tbl._deal, deck: tbl._deck,
      onWon() { const a = $app.querySelector(`[data-seat="${tbl._won}"] .ava`); if (a) { a.classList.remove("pop"); void a.offsetWidth; a.classList.add("pop"); } },
    };
  }

  const SPLASH = $app.innerHTML; // ochilish ekrani index.html da: dastur yuklanguncha ham ko'rinadi
  const splash = () => SPLASH;

  function authScreen() {
    return `<div class="splash">${ART.logo(LOGO)}<p class="muted">${esc(t("e_auth"))}</p>
      ${tg ? `<button class="btn gold" data-act="close-app" style="max-width:260px">${esc(t("back"))}</button>` : ""}</div>`;
  }

  function openInTelegram() {
    const bot = S.config.bot;
    return `<div class="splash">${ART.logo(LOGO)}<h2>${esc(t("open_tg_title"))}</h2>
      ${bot ? `<a class="btn gold big" style="max-width:260px;text-decoration:none" href="https://t.me/${esc(bot)}">${esc(t("open_bot"))}</a>` : ""}</div>`;
  }

  const I = (k) => `<i class="ico">${ART.icon(k)}</i>`;
  const Big = (k, cls) => `<i class="big-ico ${cls || ""}">${ART.big(k)}</i>`;
  const lgIcon = (k) => `<i class="lg">${ART.leagueBadge(k)}</i>`;
  const LOGO = ["tulki", "lochin", "minor", "qalqon"].includes(query.get("logo")) ? query.get("logo") : "qalqon";

  // ---------- ekran bo'laklari ----------
  // Hisob: bosilsa hamyon, yashil «+» esa tanga topish (vazifalar).
  const balChip = () => `<button class="chip" data-bal data-act="wallet" aria-label="${esc(t("wallet"))}"><span class="coins"><i class="coin"></i>${S.wallet ? money(S.wallet.balance) : "—"}</span><span class="plus" data-act="tasks" role="button" aria-label="${esc(t("get_coins"))}">+</span></button>`;
  // Sarlavha: orqaga, nom (yoki yorliqlar), hisob. To'liq ekranda Telegram tugmalari orasidagi yo'lakda turadi.
  function head(title, o = {}) {
    return `<div class="head"><button class="rbtn" data-act="${o.back || "home"}" aria-label="${esc(t("back"))}">${ART.icon("back")}</button>
      ${o.mid || `<h2>${esc(title)}</h2>`}${o.extra || ""}${o.bal === false ? "" : balChip()}</div>`;
  }
  const gameTabs = (cur, act) => `<div class="tabs" role="group">${["bura", "durak"].map((g) => `<button class="${cur === g ? "on" : ""}" data-act="${act}" data-v="${g}">${esc(gameName(g))}</button>`).join("")}</div>`;
  function rankMark(n) { return n <= 3 ? `<span class="medal ${n > 1 ? "m" + n : ""}">${n}</span>` : `<span class="rk">${n}</span>`; }
  function xpPart(p) { return p ? Math.min(1, Math.max(0, (p.xp - p.level_xp) / Math.max(1, p.next_xp - p.level_xp))) : 0; }
  function bar(part, text, cls) { return `<span class="pbar ${cls || ""}"><i style="transform:scaleX(${part.toFixed(3)})"></i>${text ? `<span>${esc(text)}</span>` : ""}</span>`; }
  function pips(n, goal) { return `<span class="pips">${Array.from({ length: goal }, (_, i) => `<i class="${i < n ? "on" : ""}"></i>`).join("")}</span>`; }

  // ---------- bosh sahifa ----------
  // Tepada men va hisobim, o'rtada o'yin tanlash va uchta katta tugma, pastda bo'limlar. O'ngda (joy bo'lsa) do'stlar.
  function homeScreen() {
    if (MULTI) return hubScreen();
    const p = S.profile, s = S.setup;
    const sw = (g) => `<button class="${S.game === g ? "on" : ""}" data-act="game" data-v="${g}">${esc(gameName(g))}</button>`;
    const dk = (act, ico, label, dot, cls) => YANDEX && ["tasks"].includes(act) ? "" : `<button class="dk" data-act="${act}"><i class="${cls || ""}">${ART.big(ico)}${dot ? `<span class="dot">${dot === true ? "" : dot}</span>` : ""}</i><span>${esc(label)}</span></button>`;
    const daily = S.wallet && S.wallet.daily_ready;
    const seats = `${s.players}${S.game === "bura" && s.players === 4 && s.teams ? " · 2×2" : ""}`;
    const tune = (v, text) => `<span class="tune" role="button" data-act="setup" data-v="${v}" aria-label="${esc(t("settings"))}">${text}${ART.icon("settings")}</span>`;
    const open = S.openList || [];
    const hosts = open.length ? `<span class="faces">${open.slice(0, 3).map((x) => face({ name: x.host, photo: x.photo })).join("")}</span>` : `<i class="deco">${ART.big("swords")}</i>`;
    const side = KXV.V.iw >= 660 ? friendsSide() : "";
    const fan = ["AS", "KH", "QD"].map((c) => miniCard(c)).join("");
    return `<div class="home">
      <div class="home-top">
        <button class="who" data-act="profile" aria-label="${esc(t("profile"))}"><span class="lvring" style="--xp:${xpPart(p).toFixed(2)}">${face(S.me)}<em>${p ? p.level : 1}</em></span><span class="nm"><b>${esc(nick(S.me.name, 17))}</b></span></button>
        <div class="end">${balChip()}<button class="rbtn" data-act="settings" aria-label="${esc(t("settings"))}">${ART.icon("settings")}</button></div>
      </div>
      <div class="home-mid"><div class="hero">
        <div class="brand-row">${!YANDEX && S.battle ? battleBox() : S.ref && !side ? refBox() : `<div class="brand">${ART.logo(LOGO)}</div>`}<div class="gamesw" role="group">${sw("bura")}${sw("durak")}</div></div>
        <div class="modes">
          <button class="mode m-bot shine" data-act="play-bot"><span class="fan">${fan}</span><b>${esc(t("m_bot"))}</b><small>${esc(t("m_free"))}</small>${tune("bot", `${ART.icon("user")}${seats}`)}</button>
          <button class="mode m-net" data-act="open-list">${hosts}<b>${esc(t("online"))}</b><small>${open.length ? `<i class="live"></i>${esc(t("m_open", { n: open.length }))}` : S.online >= 5 ? `<i class="live"></i>${esc(t("m_people", { n: fmt(S.online) }))}` : esc(t("m_net"))}</small></button>
          <button class="mode m-fr" data-act="play-friend"><i class="deco">${ART.big("friends")}</i><b>${esc(t("m_friend"))}</b><small>${coinShort(myStake() || STAKES[0])}</small>${tune("friends", `${ART.icon("user")}${seats}`)}</button>
        </div></div>${side}</div>
      <div class="dock">${dk("daily", "gift", t("d_gift"), daily, daily ? "wig" : "")}${dk("friends", "friends", t("friends"), S.news || false)}${dk("league", "league", t("league"))}${dk("tours", "trophy", t("tours"))}${dk("tasks", "tasks", t("tasks"), S.questReady || false)}${dk("shop", "shop", t("shop"))}${S.admin ? dk("admin", "admin", t("admin")) : ""}</div>
    </div>`;
  }
  function orientationOptions() {
    return `<div class="kx-orientation">${["portrait", "landscape"].map(value => `<button class="${KXMulti.orientation() === value ? "on" : ""}" data-act="orientation" data-v="${value}" aria-pressed="${KXMulti.orientation() === value}"><i class="kx-phone ${value}" aria-hidden="true"></i><b>${mt(value)}</b></button>`).join("")}</div>`;
  }
  function hubScreen() {
    const arrow = hubIcon("arrow");
    const tile = g => {
      return `<button class="kx-game ${g.id}" ${g.cards ? 'data-act="game-entry"' : 'disabled'} data-v="${g.id}" aria-label="${mt(g.id)}${g.cards ? "" : ` · ${mt("pending")}`}"><span class="kx-game-art">${hubGameArt(g)}</span><span class="kx-game-caption"><span class="kx-game-label"><b>${mt(g.id)}</b>${g.cards ? "" : `<small>${mt("pending")}</small>`}</span>${g.cards ? arrow : ""}</span></button>`;
    };
    const action = (act, icon, label) => `<button data-act="${act}">${hubIcon(icon)}<b>${esc(label)}</b></button>`;
    return `<div class="kx-hub">${hubHeader()}${hubNavigation()}
      <div class="kx-hub-main"><h1>${mt("hub")}</h1><button class="kx-battle" data-act="battle"><span class="kx-battle-text"><b>${mt("battle")}</b><small>${mt("battleHint")}</small></span>${arrow}</button>
        <div class="kx-games">${KXMulti.games.map(tile).join("")}</div><div class="kx-hub-actions"><div class="kx-competitions">${action("league", "medal", t("league"))}${action("tours", "trophy", t("tours"))}</div><div class="kx-hub-utilities">${action("daily", "gift", t("d_gift"))}${action("tasks", "tasks", t("tasks"))}${action("shop", "cart", t("shop"))}</div></div>
      </div></div>`;
  }
  function hubGameArt(g) {
    return g.cards ? `<span class="kx-card-fan" aria-hidden="true">${(g.id === "bura" ? ["AS", "KH", "QD", "JC"] : ["6C", "7S", "8D", "9H", "AS"]).map((card, i, all) => `<img src="${cardSrc(card, true)}" alt="" draggable="false" style="--fan-i:${i};--fan-mid:${(all.length - 1) / 2}">`).join("")}</span>` : `<img src="assets/hub/${g.id}-v1.webp" alt="" width="1672" height="941" decoding="async" draggable="false">`;
  }
  function hubHeader() {
    return `<header class="kx-hub-header"><button class="kx-brand" data-act="home" aria-label="KartaXona">${hubIcon("cards")}<b>KartaXona</b></button><button class="kx-display" data-act="settings">${hubIcon("rotate")}<span>${mt(KXV.V.w >= KXV.V.h ? "landscape" : "portrait")}</span></button><div class="kx-hub-account"><button class="kx-hub-balance" data-act="wallet" aria-label="${esc(t("wallet"))}">${hubIcon("coins")}<span data-bal><span class="coins">${S.wallet ? money(S.wallet.balance) : "—"}</span></span></button><button class="kx-hub-avatar" data-act="profile" aria-label="${esc(t("profile"))}: ${esc(S.me.name)}">${face(S.me)}</button></div></header>`;
  }
  function hubNavigation() {
    const nav = [["home", "cards", KXMulti.text(lang, "hub")], ["friends", "users", t("friends")], ["profile", "user", t("profile")], ["settings", "settings", t("settings")]].concat(S.admin ? [["admin", "admin", t("admin")]] : []);
    return `<nav class="kx-hub-nav" aria-label="${mt("hub")}">${nav.map(([act, icon, label]) => `<button data-act="${act}" ${act === "home" ? 'class="on" aria-current="page"' : ""}>${hubIcon(icon)}<span>${esc(label)}</span></button>`).join("")}</nav>`;
  }
  function hubIcon(name) {
    const paths = {
      cards: '<rect x="8" y="3" width="12" height="17" rx="2" transform="rotate(12 14 12)"/><path d="M7 5l-3 1 2 16 11-1M4 8l-2 1 4 12"/><path d="M13 8l-3 4h6l-3-4zm0 4v3"/>',
      cart: '<path d="M2 4h3l3 12h11l3-9H6M10 20h.01M18 20h.01"/><circle cx="10" cy="20" r="1"/><circle cx="18" cy="20" r="1"/>',
      medal: '<circle cx="12" cy="9" r="6"/><path d="M8 14l-3 8 5-2 2 2 2-8M16 14l3 8-4-2"/><path d="M12 5.5l1 2 2 .4-1.5 1.5.4 2.1-1.9-1-1.9 1 .4-2.1L9 7.9l2-.4z"/>',
      coins: '<ellipse cx="12" cy="6" rx="8" ry="3"/><path d="M4 6v4c0 4 16 4 16 0V6M4 11v4c0 4 16 4 16 0v-4M4 16v3c0 4 16 4 16 0v-3"/>',
      arrow: '<path d="M5 12h14M13 6l6 6-6 6"/>',
    };
    return paths[name] ? `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${paths[name]}</svg>` : ART.icon(name);
  }
  function entryScreen() {
    const game = KXMulti.games.find(g => g.id === S.entryGame) || KXMulti.games[0];
    const mode = (act, key, icon, hint) => `<button class="kx-entry-mode" data-act="${act}" ${game.cards ? "" : "disabled"}><span class="kx-mode-icon">${hubIcon(icon)}</span><span class="kx-mode-text"><b>${mt(key)}</b><small>${mt(hint)}</small></span><span class="kx-mode-arrow">${hubIcon("arrow")}</span></button>`;
    return `<div class="kx-hub kx-game-entry" data-entry-game="${game.id}">${hubHeader()}${hubNavigation()}<section class="kx-entry-main"><div class="kx-entry-toolbar"><button data-act="home" aria-label="${mt("back")}">${hubIcon("back")}</button><h1>${mt(game.id)}</h1><button data-act="settings" aria-label="${esc(t("settings"))}">${hubIcon("settings")}</button></div>
      <div class="kx-entry-cover ${game.id}">${hubGameArt(game)}</div><div class="kx-entry-modes">${mode("play-bot", "bot", "bot", "practice")}${mode("open-list", "online", "globe", "openTables")}${mode("friend-mode", "friends", "users", "privateRoom")}</div>
      ${game.cards ? `<nav class="kx-entry-shortcuts">${[["league", "medal"], ["tours", "trophy"], ["shop", "bag"]].map(([key, icon]) => `<button data-act="${key}">${hubIcon(icon)}<b>${mt(key)}</b></button>`).join("")}</nav>` : `<p class="kx-pending" role="status">${mt("pendingInfo")}</p>`}</section></div>`;
  }
  function friendModeScreen() {
    return `<div class="page">${head(t("m_friend"), { back: "entry-back" })}<div class="panel col"><p>${mt("friendHint")}</p><button class="btn gold big" data-act="setup" data-v="friends">${mt("create")}</button><button class="btn big" data-act="code">${esc(t("join_code"))}</button></div></div>`;
  }
  // Taklif bilan kelganga: birinchi o'yindan keyin va shart bajarilganda qancha tanga.
  const refText = (r) => (r.first ? t("ref_box1", { a: coin(r.first), n: r.goal, c: coin(r.reward - r.first) }) : t("ref_box", { n: r.goal, c: coin(r.reward) }));
  const inviteCoin = () => `${I("share")}${esc(t("fr_one"))} · <i class="coin"></i>+${short(refReward())}`;
  function refBox() {
    const r = S.ref;
    return `<button class="refbox" data-act="friends">${face(r.from, "xs")}<span class="grow"><b>${refText(r)}</b>${pips(r.games, r.goal)}</span></button>`;
  }
  // O'ng ustun: do'stlar bor bo'lsa haftalik uchtalik va mening o'rnim, bo'lmasa taklif.
  function friendsSide() {
    const list = (S.friends && S.friends.list) || [];
    let body;
    if (list.length > 1) {
      // Qatorlar soni ekran bo'yiga qarab: ustun yuqoridagi va pastdagi qatorlarga tegmaydi.
      const n = Math.max(1, Math.min(4, Math.floor((KXV.h() / KXV.V.z - 200 - (S.ref ? 62 : 0)) / 44)));
      const me = list.findIndex((x) => x.me), all = list.map((x, i) => [x, i]);
      const show = me < n ? all.slice(0, n) : all.slice(0, n - 1).concat([all[me]]);
      body = `<div class="sec">${esc(t("fr_week_h"))}</div>` + show.map(([x, i]) => `<button class="row ${x.me ? "self" : ""}" data-key="s${x.id}" data-act="friends">${rankMark(i + 1)}${face(x, "xs")}<b class="grow cut fitc">${rowName(x.me ? t("you") : x.name, 12)}</b><span class="val">${x.points}</span></button>`).join("");
    } else body = `<div class="pitch">${S.ref && KXV.h() < 400 ? "" : `<i class="art">${ART.big("gift")}</i>`}<span>${esc(t("fr_both"))}</span>${coin(refReward())}</div>`;
    return `<div class="panel side-fr">${S.ref ? refBox() : ""}${body}<button class="btn gold" data-act="invite-me">${I("share")}${esc(t("fr_invite"))}</button></div>`;
  }
  const refReward = () => (S.friends && S.friends.reward) || 3000;
  const refGoal = () => (S.friends && S.friends.goal) || 3;

  // ---------- do'stlar ----------
  // Oltin a'zolik: har 5 do'stga 30 kun. Nechta do'st yig'ilgani nuqtalarda.
  function goldBox(f) {
    if (!f.gold_every) return "";
    const n = f.invited % f.gold_every, left = goldLeft();
    return `<div class="goldbox ${left ? "on" : ""}">${face(Object.assign({}, S.me, { gold: true }))}<div class="grow"><b><span class="cut">${esc(t("gold_t"))}</span><em>${left ? "✓ " : ""}${esc(t("days_n", { n: left ? Math.ceil(left / 86400) : f.gold_days }))}</em></b><small>${esc(t("gold_d"))}</small><span class="gp">${pips(n, f.gold_every)}<i>${n}/${f.gold_every}</i></span></div></div>`;
  }
  // Kim ko'p do'st olib kelgani: faqat o'ynagan do'stlar, oxirgi 30 kun.
  function inviterRows(f) {
    const rows = f.inviters || [];
    return `<div class="sec">${esc(t("fr_refs_h"))}<small>${esc(t("days_n", { n: 30 }))}</small></div>${rows.length ? rows.map((x, i) => `<div class="row lr ${x.me ? "self" : ""}" data-key="r${i}">${rankMark(i + 1)}${face(x, "xs")}<b class="grow cut fitc">${rowName(x.me ? t("you") : x.name, 22)}</b><span class="val p-n">${ART.icon("users")}${x.count}</span></div>`).join("") : `<div class="empty"><i class="art">${ART.big("crown")}</i>${esc(t("fr_refs_empty"))}</div>`}`;
  }
  function friendsScreen() {
    const f = S.friends;
    if (!f) return `<div class="page">${head(t("friends"))}${spin()}</div>`;
    const next = f.steps.find((x) => x.n > f.invited);
    const steps = f.steps.map((x) => {
      const id = x.item && skinId(x.item), kind = String(x.item || "").split(":")[0];
      const pic = !x.item ? ART.big("coins") : kind === "back" ? `<i class="bk" style="background-image:${ART.backThumb(id)}"></i>` : `<i class="tb" style="background-image:${ART.tableThumb(id)}"></i>`;
      return `<div class="step ${x.n <= f.invited ? "got" : x === next ? "next" : ""}"><b>${ART.icon("users")}${x.n}</b><span class="gift-i">${pic}</span>${coinShort(x.coins)}</div>`;
    }).join("");
    // Mukofoti hali olinmagan do'st: o'z qatorida nechta o'yin qolgani ko'rinadi.
    const wait = (x) => { const p = f.pending.find((y) => y.id === x.id); return p ? `<span class="tw">${pips(p.games, f.goal)}${coinShort(p.left)}</span>` : ""; };
    const list = f.list.length > 1 ? f.list.map((x, i) => `<div class="row frow ${x.me ? "self" : ""}" data-key="f${x.id}">${rankMark(i + 1)}${face(x, "", "", x.online && !x.me)}
        <div class="grow"><b class="cut fitc">${rowName(x.me ? t("you") : x.name, 18)}</b><small>${esc(t("lvl", { n: x.level }))}${x.me || !(x.wins + x.losses) ? "" : `<span class="vs-n">${ART.icon("sword")}${x.wins}:${x.losses}</span>`}${wait(x)}</small></div>
        <span class="val">${x.points}</span>${x.me ? "" : `<button class="btn slim call ${x.online ? "green" : ""}" data-act="call" data-v="${x.id}" aria-label="${esc(t("call"))}">${I("sword")}<span>${esc(t("call"))}</span></button>`}</div>`).join("")
      : `<div class="empty"><i class="art">${ART.big("crown")}</i>${esc(t("fr_empty"))}</div>`;
    return `<div class="page">${head(t("friends"))}
      <div class="cols"><div class="panel col"><div class="scroll">
          <div class="both"><span class="faces">${face(S.me)}${face({ name: "?" }, "q")}</span><small>${esc(t("fr_rule", { a: fmt(f.first), n: f.goal, c: fmt(f.reward - f.first) }))}</small>${coin(f.reward, "", true)}</div>
          ${S.ref ? refBox() : ""}
          ${goldBox(f)}
          <div class="sec">${esc(t("fr_steps"))}<small>${esc(t("fr_n", { n: f.invited }))}</small></div><div class="steps">${steps}</div></div>
          <div class="col-foot"><button class="btn green big shine" data-act="invite-me">${I("share")}${esc(t("fr_invite"))}</button></div></div>
        <div class="panel col w2"><div class="tabs">${["week", "refs"].map((k) => `<button class="${(S.frTab || "week") === k ? "on" : ""}" data-act="fr-tab" data-v="${k}">${esc(t("fr_" + k))}</button>`).join("")}</div>
          <div class="scroll">${S.frTab === "refs" ? inviterRows(f) : `<div class="sec">${esc(t("fr_friends"))}<small>${esc(t("left", { t: span(Math.max(0, f.week_left_s - Math.floor((Date.now() - f.at) / 1000))) }))}</small></div>${list}`}</div></div></div></div>`;
  }

  // ---------- viloyatlar jangi ----------
  // Har g'alaba o'yinchi tanlagan viloyatga bitta ochko. Hamma hisob serverda (battle.rs), bu yerda faqat ko'rsatiladi.
  const rg = (id) => t("rg_" + id);
  const rgIcon = (id) => `<i class="rg-i">${ART.region(id)}</i>`;
  // Tor joyda nom ikki qatorga bo'linadi (Qoraqal-pog‘iston, Toshkent viloyati): `--ep` — eng uzun bo'lagining eni.
  const rgName = (id) => {
    const n = rg(id), long = /^(\S{7})(\S{6,})$/.exec(n), parts = long ? [long[1] + "-", long[2]] : n.split(" ");
    return `<i style="--em:${emOf(n)};--ep:${Math.max(...parts.map(emOf))}">${long ? `${esc(long[1])}&shy;${esc(long[2])}` : esc(n)}</i>`;
  };
  const btLive = () => !YANDEX && !!S.battle && !S.battle.finished;
  // Viloyatning o'rni; ochkosi bo'lmasa 0.
  const btPlace = (id) => { const i = S.battle.regions.findIndex((x) => x.id === id); return i >= 0 && S.battle.regions[i].wins ? i + 1 : 0; };
  function btLeft() {
    const s = Math.max(0, S.battle.ends_in_s - Math.floor((Date.now() - S.battle.at) / 1000));
    return s > 86400 ? t("days_n", { n: Math.ceil(s / 86400) }) : span(s);
  }
  function onBattle(b) {
    if (YANDEX) { S.battle = null; return; }
    if (b && b.finished && !b.winner) b = null; // hech kim ochko olmagan jangning natijasi ham yo'q
    if (b) b.at = Date.now();
    S.battle = b;
    const wait = S.btWait, sheet = S.modal && S.modal.kind === "region" ? S.modal : null;
    S.btWait = null;
    if (sheet && (!btLive() || b.me)) S.modal = sheet.prev || null; // tanlandi yoki jang tugadi: oyna yopiladi
    if (wait && b && b.me && b.me.region === wait) {
      toast(t("bt_moved", { r: rg(wait) }));
      haptic("success");
      sfx("spark");
      if (window.FX) FX.confetti(70);
      S.btSel = null;
      if (S.after.battle && !S.after.battle.region) S.after.battle = { region: wait, picked: true };
      if (S.fresh && !S.table) { S.fresh = false; if (!MULTI) S.modal = { kind: "hello" }; }
      else if (sheet && sheet.map && !S.table && !S.modal) return go("battle");
    } else if (S.screen === "battle" && btLive() && !b.me && !S.modal && !S.table) return go("battle"); // havoladan kirgan
    if (!YANDEX) askRegion();
    render();
  }
  // Oldingi jangda tanlagan viloyatim: belgilab qo'yiladi, bir bosishda qo'shiladi.
  const lastRegion = () => (S.battle && !S.battle.me && S.battle.last) || null;
  // Shu jangda tanlash oynasi bu akkauntga necha marta va oxirgi marta qachon ko'rsatilgani.
  const asked = () => { const x = store.get("rgAsk"); return x && x.who === S.me.id && S.battle && x.id === S.battle.id ? x : null; };
  let askedNow = null; // shu kirishda oynasi chiqqan jang: «Keyinroq» bosgan odamga darhol qayta chiqmaydi
  // Bosh sahifaga kirgan zahoti: jang ketyapti, viloyat esa tanlanmagan bo'lsa tanlash oynasi chiqadi. «Keyinroq»
  // bosilsa ertasiga yana, jami uch marta; banner esa doim turadi. Yangi kelgan odamga «Xush kelibsiz» shundan keyin.
  function askRegion(late) {
    if (YANDEX) return;
    if (!S.live || S.table || S.pendingJoin || Date.now() - (S.opening || 0) < 8000 || S.modal || S.screen !== "home") return;
    const b = S.battle;
    if (S.fresh && b === undefined && !late) return; // jang bor-yo'qligi hali aytilmagan
    if (btLive() && !b.me && askedNow !== b.id) {
      const was = asked();
      if (!was || (was.n < 3 && Date.now() - was.at > 20 * 3600000)) return pickRegion();
    }
    if (S.fresh) { S.fresh = false; if (!MULTI) S.modal = { kind: "hello" }; }
  }
  // Tanlash oynasi. `map`: odam jangni o'zi ochgan, tanlagach xaritani ko'radi.
  function pickRegion(map) {
    const was = asked(), id = S.battle && S.battle.id;
    if (id) { store.set("rgAsk", { who: S.me.id, id, n: was ? was.n + 1 : 1, at: Date.now() }); askedNow = id; }
    S.btSel = lastRegion();
    S.modal = { kind: "region", prev: S.modal, map };
  }
  // Bosh sahifadagi banner: tanlanmagan bo'lsa chaqiriq, tanlangan bo'lsa viloyatimning o'rni, tugaganda g'olib.
  function battleBox() {
    const b = S.battle, r = b.winner || (b.me && b.me.region), place = r && btPlace(r);
    const sub = b.winner ? t("bt_winner", { r: rg(r) }) : r ? rg(r) + (place ? " · " + t("bt_place", { n: place }) : "") : t("bt_pick");
    return `<button class="btbox shine" data-act="battle"><i class="pic ${r ? "" : "wig"}">${r ? ART.region(r) : ART.big("swords")}</i>
      <span class="grow"><b>${esc(t("battle"))}</b><small class="cut">${esc(sub)}</small></span><span class="bt-time">${esc(b.finished ? t("bt_results") : btLeft())}</span></button>`;
  }
  const joinBtn = (r) => `<button class="btn green big ${r ? "shine" : ""}" data-act="bt-join" ${r && !S.btWait ? "" : "disabled"}>${r ? `${rgIcon(r)}<span class="cut">${esc(t("bt_join", { r: rg(r) }))}</span>` : esc(t("bt_pick"))}</button>`;
  const regionGrid = () => `<div class="rgrid">${Object.keys(ART.MAP).sort((x, y) => rg(x).localeCompare(rg(y), lang)).map((k) => `<button class="${k === S.btSel ? "on" : ""}" data-key="p${k}" data-act="bt-pick" data-v="${k}" aria-pressed="${k === S.btSel}">${rgIcon(k)}<b class="grow cut fitc">${rgName(k)}</b></button>`).join("")}</div>`;
  function regionSheet() {
    const top = S.battle && S.battle.top_prize;
    return `<h2>${esc(t("bt_pick"))}</h2><div class="center small bt-sub">${esc(t("bt_sub"))}${top ? `. ${esc(t("bt_win", { n: fmt(top) }))}` : ""}</div><div class="body rgw">${regionGrid()}</div>
      <div class="btns bt-ask"><button class="btn ghost big" data-act="ask-no">${esc(t("bt_later"))}</button>${joinBtn(S.btSel)}</div>`;
  }
  // Xarita: rang — viloyatning kuchi (yetakchi oltin, ochkosizi to'q), bayroqcha — qaysi viloyatligi.
  const HEAT = ["#6b5233", "#8f6a2c", "#b38427", "#d9a229", "#ffc93c"];
  function battleMap(b, cur) {
    const M = ART.MAP, keys = Object.keys(M), max = b.regions[0].wins, mine = b.me && b.me.region;
    const won = {};
    for (const x of b.regions) won[x.id] = x.wins;
    const heat = (w) => HEAT[!w ? 0 : w === max ? 4 : 1 + Math.min(2, Math.floor((w / max) * 3))];
    const line = (cls, k) => `<path class="ol ${cls}" d="${M[k].d}"/>`;
    const land = `<svg viewBox="0 0 1000 655" aria-hidden="true"><g class="under" transform="translate(0 11)">${keys.map((k) => `<path d="${M[k].d}"/>`).join("")}</g>
      ${keys.map((k) => `<path class="rgn" data-key="r${k}" data-act="bt-pick" data-v="${k}" fill="${heat(won[k])}" d="${M[k].d}"/>`).join("")}
      ${mine ? line("mine", mine) : ""}${cur && cur !== mine ? line("cur", cur) : ""}
      ${keys.filter((k) => M[k].at).map((k) => `<path class="ln" d="M${M[k].at.join(" ")}L${M[k].c.join(" ")}"/>`).join("")}</svg>`;
    const flags = keys.map((k) => {
      const [x, y] = M[k].at || M[k].c, place = btPlace(k);
      return `<button class="mk ${k === cur ? "on" : ""} ${place === 1 ? "lead" : ""}" data-key="m${k}" data-act="bt-pick" data-v="${k}" style="left:${(x / 10).toFixed(1)}%;top:${(y / 6.55).toFixed(1)}%" aria-label="${esc(rg(k))}">${ART.region(k)}${place === 1 ? `<i class="crown">${ART.big("crown")}</i>` : place && place <= 3 ? `<span class="medal m${place}">${place}</span>` : ""}</button>`;
    }).join("");
    const c = cur && b.regions.find((x) => x.id === cur), place = c && btPlace(cur);
    const info = c ? `<div class="bt-info">${rgIcon(cur)}<span><b>${esc(rg(cur))}</b><small>${place ? `${esc(t("bt_place", { n: place }))} · ` : ""}${esc(t("bt_wins", { n: fmt(c.wins) }))}</small><small>${esc(t("bt_people", { n: fmt(c.players) }))}</small></span></div>` : "";
    const vip = (n) => (n ? `<em class="vip">${ART.big("crown")}${esc(t("days_n", { n }))}</em>` : "");
    const prize = `<div class="bt-prize">${b.finished ? "" : `<small>${esc(t("bt_prizes"))}</small>`}<div><b>TOP ${b.top_n}</b>${coinShort(b.top_prize)}<i class="bk" style="background-image:${ART.backThumb("toj")}"></i>${vip(b.gold_top)}</div>${b.all_prize || b.gold_all ? `<div><b>${esc(t("bt_others"))}</b>${b.all_prize ? coinShort(b.all_prize) : ""}${vip(b.gold_all)}</div>` : ""}</div>`;
    return `<div class="bt-map"><div class="bt-in">${land}${flags}</div>${info}${prize}</div>`;
  }
  function battleScreen() {
    const b = S.battle;
    const top = head(t("battle"), { bal: false, extra: `${btLive() ? `<span class="bt-time">${esc(KXV.V.iw < 660 ? btLeft() : t("left", { t: btLeft() }))}</span>` : ""}<button class="rbtn" data-act="bt-help" aria-label="${esc(t("rules"))}">${ART.icon("help")}</button>` });
    if (!b) return `<div class="page">${top}${b === undefined ? spin() : `<div class="empty"><i class="art">${ART.big("swords")}</i>${esc(t("bt_none"))}</div>`}</div>`;
    const me = b.me, first = b.regions[0];
    const cur = S.btSel || b.winner || (me && me.region) || (first.wins ? first.id : null);
    const pick = !me && !b.finished; // tanlash paytida ro'yxat muhimroq: tor ekranda unga ko'proq joy
    let side;
    if (pick) side = `<div class="bt-h"><b>${esc(t("bt_pick"))}</b><small class="bt-sub">${esc(t("bt_sub"))}</small></div><div class="scroll">${regionGrid()}</div><div class="col-foot">${joinBtn(S.btSel)}</div>`;
    else {
      const tab = S.btTab, tb = (k, label) => `<button class="${tab === k ? "on" : ""}" data-act="bt-tab" data-v="${k}">${esc(label)}</button>`;
      const win = b.winner ? `<div class="mybest">${rgIcon(b.winner)}<span class="grow"><b>${esc(t("bt_winner", { r: rg(b.winner) }))}</b></span>${Big("trophy")}</div>` : "";
      // Hali ochkom bo'lmasa boshqa viloyatni belgilab unga o'tsa bo'ladi.
      const move = me && !b.finished && !me.wins && S.btSel && S.btSel !== me.region;
      const foot = b.finished ? "" : `<div class="col-foot">${move ? joinBtn(S.btSel) : `<div class="btns"><button class="btn green big shine" data-act="open-list">${esc(t("play"))}</button><button class="btn gold big bt-call" data-act="bt-share">${I("share")}<span>${esc(t("bt_call"))}</span></button></div>`}</div>`;
      side = `<div class="tabs">${tb("regions", t("bt_regions"))}${tb("fighters", t("bt_fighters"))}</div><div class="scroll" data-key="${tab}">${win}${tab === "fighters" ? fighters(b) : regionRows(b, cur)}</div>${foot}`;
    }
    return `<div class="page fit bt">${top}<div class="cols"><div class="panel col ${pick && KXV.V.iw < 700 ? "" : "w2"}">${battleMap(b, cur)}</div><div class="panel col">${side}</div></div></div>`;
  }
  function regionRows(b, cur) {
    return b.regions.map((x, i) => `<button class="row rgr ${b.me && x.id === b.me.region ? "self" : ""} ${x.id === cur ? "cur" : ""}" data-key="g${x.id}" data-act="bt-pick" data-v="${x.id}">${x.wins ? rankMark(i + 1) : `<span class="rk">–</span>`}${rgIcon(x.id)}<b class="grow cut fitc">${rgName(x.id)}</b><span class="val">${fmt(x.wins)}</span></button>`).join("");
  }
  // Viloyatimning eng kuchlilari (tugagan jangda g'olib viloyatniki) va TOP 5 gacha yo'lim.
  function fighters(b) {
    const me = b.me, own = me && b.top_of === me.region, fifth = own && b.top[b.top_n - 1];
    const goal = Math.max(b.min_wins, fifth ? fifth.wins + 1 : 0);
    const inTop = me && me.place && me.place <= b.top_n && me.wins >= b.min_wins;
    const card = me && !b.finished ? `<div class="mybest"><span class="grow"><b>${esc(t("bt_wins", { n: me.wins }))}</b><small class="small">${esc(inTop ? t("bt_in_top", { m: b.top_n }) : t("bt_need", { m: b.top_n, n: Math.max(1, goal - me.wins) }))}</small>${inTop ? "" : bar(Math.min(1, me.wins / goal), `${me.wins}/${goal}`, "gold")}</span>${me.place ? rankMark(me.place) : ""}</div>` : "";
    const rows = b.top.map((x, i) => `<div class="row ${x.id === S.me.id ? "self" : ""}" data-key="w${x.id}">${rankMark(i + 1)}${face(x, "xs")}<b class="grow cut fitc">${rowName(x.id === S.me.id ? t("you") : x.name, 18)}</b><span class="val">${x.wins}</span></div>${i === b.top_n - 1 && b.top.length > b.top_n ? `<div class="bt-line" data-key="line">TOP ${b.top_n}</div>` : ""}`).join("");
    return card + (rows || `<div class="empty">${esc(t("bt_empty"))}</div>`);
  }
  // Ega: jangni boshlash yoki to'xtatish va Instagram uchun havola.
  function adminBattle() {
    const b = S.battle, link = S.config.bot ? `https://t.me/${S.config.bot}?start=viloyat` : "";
    const share = link ? `<div class="box"><div class="lbl">${esc(t("adm_bt_link"))}</div><button class="row" data-act="copy-text" data-v="${esc(link)}"><b class="grow cut">${esc(link)}</b>${I("copy")}</button></div>` : "";
    if (btLive()) {
      const n = b.regions.reduce((a, x) => a + x.players, 0), w = b.regions.reduce((a, x) => a + x.wins, 0);
      return `<div class="row fw">${Big("swords")}<div class="grow"><b>${esc(t("left", { t: btLeft() }))}</b><small>${esc(t("adm_bt_sum", { n: fmt(n), w: fmt(w) }))} · TOP ${b.top_n}: ${coinShort(b.top_prize)} · ${esc(t("bt_others"))}: ${coinShort(b.all_prize)}</small></div>
        <button class="btn slim red" data-act="bt-stop">${esc(t("adm_bt_stop"))}</button></div>${share}`;
    }
    return `<div class="box"><div class="lbl">${esc(t("adm_bt_days"))}</div>${seg("bt_days", [3, 7, 15, 30], S.btDays, (n) => t("days_n", { n }), null, "bt-days")}
      <div class="row2"><div class="field"><div class="lbl">${esc(t("adm_bt_top"))}</div>${input("btop", "1000000", "number")}</div><div class="field"><div class="lbl">${esc(t("adm_bt_all"))}</div>${input("ball", "100000", "number")}</div></div>
      <button class="btn green big" data-act="bt-start">${esc(t("adm_bt_go"))}</button></div>${share}`;
  }

  // ---------- onlayn zal ----------
  function tableRow(x) {
    const poor = x.stake > balance();
    // Faqat odatdagidan farq qiladigan shartlar yoziladi.
    const what = [gameName(x.game), x.teams && t("teams_short"), x.game === "bura" && x.penalty_limit !== 12 && t("limit", { n: x.penalty_limit }), x.closed_discards && t("closed_discards"), x.passing && t("passing")].filter(Boolean).join(" · ");
    return `<button class="row trow" data-key="${esc(x.code)}" data-act="join" data-v="${esc(x.code)}">${face({ name: x.host, photo: x.photo })}
      <div class="grow"><b class="cut fitc">${rowName(x.host, 26, x.ai)}</b><span class="meta"><span class="seats-n">${ART.icon("users")}${x.seated}/${x.players}</span>${x.voice ? `<span class="vo-n">${ART.icon("mic")}${esc(t("vo_short"))}</span>` : ""}${esc(what)}</span></div>
      ${x.stake ? coinShort(x.stake, poor ? "poor" : "") : ""}<span class="go">${ART.icon("play")}</span></button>`;
  }
  function boardRows(L, max) {
    return L.top.map((r) => `<div class="row lr ${r.id === S.me.id ? "self" : ""}" data-key="b${r.id}">${rankMark(r.rank)}${face(r, "xs")}<b class="grow cut fitc">${rowName(r.id === S.me.id ? t("you") : r.name, max)}</b>${lgIcon(r.league)}<span class="val">${r.rating}</span></div>`).join("");
  }
  // Hozir ilovada turganlar: bir bosishda ochiq stol ochilib, shu odam chaqiriladi.
  function peopleRows() {
    const list = S.people;
    if (!list) return spin();
    if (!list.length) return `<div class="empty"><i class="art">${ART.big("crown")}</i>${esc(t("people_empty"))}<button class="btn green slim" data-act="invite-me">${I("share")}${esc(t("fr_invite"))}</button></div>`;
    return list.map((x) => `<div class="row frow ${x.busy ? "busy" : ""}" data-key="p${x.id}">${face(x, "", "", true)}
        <div class="grow"><b class="cut fitc">${rowName(x.name, 20)}</b><small class="p-rt">${lgIcon(x.league)}${x.rating}</small></div>
        ${x.busy ? `<span class="small muted">${esc(t("is_playing"))}</span>` : `<button class="btn slim call green" data-act="call-any" data-v="${x.id}" aria-label="${esc(t("call"))}">${I("sword")}<span>${esc(t("call"))}</span></button>`}</div>`).join("");
  }
  function lobbyScreen() {
    const tab = S.lobbyTab === "tours" || S.lobbyTab === "people" ? S.lobbyTab : "tables";
    const list = MULTI && S.openList ? S.openList.filter(x => x.game === S.game) : S.openList, tl = S.tours;
    const body = tab === "tours"
      ? !tl ? spin() : tl.length ? tourRows(tl) : `<div class="empty"><i class="art">${ART.big("trophy")}</i>${esc(t("tours_empty"))}</div>`
      : tab === "people" ? peopleRows() : !list ? spin() : list.length ? list.map(tableRow).join("") : `<div class="empty"><i class="art">${ART.big("swords")}</i>${esc(t("no_open"))}</div>`;
    const L = S.league && S.league.game === S.leagueGame ? S.league : null;
    const lg = !L ? spin() : `<button class="mybest" data-act="league">${lgIcon(L.me.league)}<span class="grow"><b>${esc(t("lg_" + L.me.league))}</b><small class="small">${L.me.games ? esc(t("lg_rank", { n: L.me.rank })) : esc(t("lg_no_games"))}</small></span><span class="val">${L.me.rating}</span></button>${boardRows(L, 12)}`;
    const tb = (k, label, n) => `<button class="${tab === k ? "on" : ""}" data-act="lobby-tab" data-v="${k}">${esc(label)}${n ? ` · ${n}` : ""}</button>`;
    return `<div class="page fit lobby">${head(t("online"), { extra: S.online >= 5 ? `<span class="online"><i></i>${fmt(S.online)}</span>` : "" })}
      <div class="cols"><div class="panel col w2"><div class="tabs">${tb("tables", t("lobby_tables"), list && list.length)}${tb("people", t("lobby_people"))}${tb("tours", t("tours"))}</div><div class="scroll">${body}</div></div>
        <div class="panel col"><div class="tabs">${["bura", "durak"].map((g) => `<button class="${S.leagueGame === g ? "on" : ""}" data-act="league-game" data-v="${g}">${esc(gameName(g))}</button>`).join("")}</div><div class="scroll">${lg}</div></div></div>
      <div class="foot"><button class="btn slim ghost" data-act="code">${I("key")}<span>${esc(t("join_code"))}</span></button>
        ${tab === "tours" ? `<button class="btn gold big" data-act="tour-new">${I("plus")}${esc(t("tour_new"))}</button>` : `<button class="btn green big" data-act="setup" data-v="online">${I("plus")}${esc(t("create"))}</button>`}</div></div>`;
  }

  // ---------- stol ochish ----------
  function playerCard(n, on) {
    return `<button class="pcard ${on ? "on" : ""}" data-act="opt" data-k="players" data-v="${n}" aria-pressed="${on}">
      <span class="faces">${ART.icon("user").repeat(n)}</span><b>${esc(t("players_n", { n }))}</b></button>`;
  }
  const playerCards = () => `<div class="pcards">${[2, 3, 4].map((n) => playerCard(n, S.setup.players === n)).join("")}</div>`;
  function stakeSlider(current) {
    const bal = balance();
    const idx = Math.max(0, STAKES.indexOf(current));
    const part = (idx / (STAKES.length - 1)).toFixed(4);
    return `<div class="slider"><div class="sl-h"><span>${esc(t("stake"))}</span>${coin(current || STAKES[0])}</div>
      <div class="track"><span class="fill" style="width:calc((100% - 30px) * ${part} + 15px)"></span>${STAKES.map((v) => `<button class="${v === current ? "on" : ""}" data-act="opt" data-k="stake" data-v="${v}" ${v > bal ? "disabled" : ""} aria-label="${fmt(v)}"></button>`).join("")}</div>
      <div class="ticks">${STAKES.map((v, i) => `<span class="${v === current ? "on" : v > bal ? "off" : ""}${idx % 2 && Math.abs(i - idx) === 1 ? " hid" : ""}">${short(v)}</span>`).join("")}</div></div>`;
  }
  function limitRow() {
    return S.game === "bura" ? `<div class="limit"><span>${esc(t("penalty_limit"))}</span>${seg("penalty_limit", [6, 8, 12], S.setup.penalty_limit)}</div>` : "";
  }
  function gameOpts() {
    const s = S.setup;
    return (S.game === "bura" ? (s.players === 4 ? toggle("teams", s.teams, t("teams"), t("teams_hint")) : "") + toggle("closed_discards", s.closed_discards, t("closed_discards"), t("closed_hint"))
      : toggle("passing", s.passing, t("passing"), t("passing_hint")));
  }
  function createScreen() {
    const s = S.setup, stake = myStake();
    const pay = prizes(S.game, s.players, S.game === "bura" && s.players === 4 && s.teams, stake || STAKES[0]);
    return `<div class="page">${head("", { back: S.priv ? (MULTI ? "friend-mode" : "home") : "open-list", mid: `<div class="mid">${MULTI ? esc(gameName(S.game)) : gameTabs(S.game, "game")}</div>`, extra: `<button class="rbtn" data-act="rules" aria-label="${esc(t("rules"))}">${ART.icon("help")}</button>` })}
      <div class="cols create"><div class="panel col">${stakeSlider(stake)}${playerCards()}${limitRow()}</div>
        <div class="panel col"><div class="opts">${toggle("priv", S.priv, t("only_friends"), t("only_friends_hint"))}${canVoice("friends") ? toggle("voice", !!S.voiceNew && canVoice(S.priv ? "friends" : "public"), t("vo_table"), t("vo_table_hint")) : ""}${gameOpts()}</div>
          <div class="col-foot"><div class="pays"><span>${esc(t("prizes_t"))}</span>${pay.map(([c, k], i) => `<span class="pay">${k > 1 ? `<b>${k}×</b>` : pay.length > 1 ? rankMark(i + 1) : ""}${coinShort(c)}</span>`).join("")}</div>
          ${stake ? `<button class="btn green big" data-act="create">${esc(t(S.priv ? "create_call" : "create"))} · <i class="coin"></i>${short(stake)}</button>` : `<div class="btns"><button class="btn green big" data-act="invite-me">${inviteCoin()}</button><button class="btn gold big" data-act="tasks">${esc(t("get_coins"))}</button></div>`}</div></div></div></div>`;
  }

  // ---------- vazifalar ----------
  // Instagram sahifamiz: tanga obuna uchun emas, sahifani ochgani uchun bir marta. Nomni admin yozadi.
  function instaRow(x) {
    return `<div class="row ${x.done ? "done" : ""}" data-key="insta">${Big("camera")}<div class="grow"><b>${esc(t("insta_t"))}</b>${x.reward ? `<small>${coin(x.reward)}</small>` : ""}</div>
        ${x.done ? `<span class="badge green">✓</span>` : S.opened[x.id] && x.reward ? `<button class="btn slim gold" data-act="task-check" data-v="${x.id}">${esc(t("claim"))}</button>` : `<button class="btn slim green" data-act="task-open" data-v="${x.id}" data-k="${esc(x.link)}">${esc(t("open"))}</button>`}</div>`;
  }
  function tasksScreen() {
    const page = (S.tasks || []).find((x) => x.kind === "instagram");
    const list = S.tasks && S.tasks.filter((x) => x !== page);
    // Kanal vazifalari bo'lmasa bo'limning o'zi ham chiqmaydi.
    const subs = !list ? spin() : !list.length ? "" : `<div class="sec">${esc(t("subs_title"))}</div>` + list.map((x) => `<div class="row ${x.done ? "done" : ""}" data-key="k${x.id}">${Big(x.kind === "channel" ? "bolt" : "friends")}
        <div class="grow"><b class="cut2">${esc(x.title)}</b><small>${coin(x.reward)}</small></div>
        ${x.done ? `<span class="badge green">✓</span>` : S.opened[x.id] ? `<button class="btn slim gold" data-act="task-check" data-v="${x.id}">${esc(t("check"))}</button>` : `<button class="btn slim green" data-act="task-open" data-v="${x.id}" data-k="${esc(x.link)}">${esc(t("join_group"))}</button>`}</div>`).join("");
    const w = S.wallet;
    const gift = w ? `<button class="row ${w.daily_ready ? "hot" : ""}" data-act="daily">${Big("gift")}<div class="grow"><b>${esc(t("calendar"))}</b><small>${w.daily_ready ? esc(t("day_of", { n: w.daily_day })) : esc(t("in_t", { t: dailyLeft() }))}</small></div>
        ${w.daily_ready ? `<span class="btn slim green">+${fmt(w.daily_amount)}</span>` : `<span class="badge green">✓</span>`}</button>` : "";
    // Eng kichik tikishga ham tanga yetmasa: do'st chaqirish birinchi turadi va darhol havolani ochadi.
    const poor = w && !myStake();
    const inv = `<button class="row ${poor ? "hot" : ""}" data-act="${poor ? "invite-me" : "friends"}">${Big("friends")}<div class="grow"><b>${esc(t("fr_invite"))}</b><small>${esc(t("fr_both"))}</small></div>${coin(refReward())}</button>`;
    const ic = S.iconTask;
    const icon = ic && (ic.done ? S.iconGot : iconAble()) ? `<div class="row ${ic.done ? "done" : ""}" data-key="icon">${Big("phone")}<div class="grow"><b>${esc(t("icon_t"))}</b><small>${coin(ic.reward)}</small></div>
        ${ic.done ? `<span class="badge green">✓</span>` : `<button class="btn slim green" data-act="icon-add">${esc(t("add"))}</button>`}</div>` : "";
    return `<div class="page">${head(t("tasks"))}<div class="cols"><div class="panel col"><div class="scroll">${questsBlock()}</div></div>
      <div class="panel col"><div class="scroll">${poor ? inv + gift : gift + inv}${icon}${page ? instaRow(page) : ""}${subs}</div></div></div></div>`;
  }
  // Kundalik vazifalar: har kuni Toshkent vaqti bilan 00:00 da yangilanadi.
  function questTitle(id) {
    const q = (S.quests || []).find((x) => x.id === id);
    return t("q_" + id, { n: q ? q.goal : "" });
  }
  function questsBlock() {
    const qs = S.quests;
    if (!qs) return spin();
    const left = span(Math.max(0, Math.floor(((S.questsAt || 0) - Date.now()) / 1000)));
    return `<div class="sec">${esc(t("daily_quests"))}<small>${esc(t("left", { t: left }))}</small></div>` + qs.map((q) => {
      const n = Math.min(q.progress, q.goal), ready = !q.claimed && n >= q.goal;
      return `<div class="row quest ${q.claimed ? "done" : ready ? "ready" : ""} ${q.id === "all" ? "bonus" : ""}" data-key="q${q.id}">
        <div class="grow"><b>${esc(t("q_" + q.id, { n: q.goal }))}</b>${bar(n / q.goal, `${n}/${q.goal}`, ready ? "gold" : "")}</div>
        ${q.claimed ? `<span class="badge green">✓</span>` : ready ? `<button class="btn slim green" data-act="quest-claim" data-v="${esc(q.id)}">+${short(q.reward)}</button>` : coinShort(q.reward)}</div>`;
    }).join("");
  }

  // ---------- liga ----------
  function leagueScreen() {
    const L = S.league && S.league.game === S.leagueGame ? S.league : null;
    const top = head("", { mid: `<div class="mid">${gameTabs(S.leagueGame, "league-game")}</div>`, extra: `<button class="rbtn" data-act="lg-help" aria-label="${esc(t("rules"))}">${ART.icon("help")}</button>` });
    if (!L) return `<div class="page">${top}${spin()}</div>`;
    const me = L.me;
    const days = Math.max(1, Math.ceil(L.ends_in_s / 86400));
    const cur = L.leagues.filter((x) => x.from <= me.rating).pop() || L.leagues[0];
    const next = L.leagues.find((x) => x.from > me.rating);
    const from = cur.from || (next ? next.from - 200 : 0);
    const card = `<div class="lcard">${lgIcon(me.league)}<div class="grow"><h3>${esc(t("lg_" + me.league))}<span class="val">${me.rating}</span></h3>
      ${next ? bar(Math.min(1, Math.max(0, (me.rating - from) / Math.max(1, next.from - from))), "", "gold") : ""}
      <small class="small muted">${me.games ? [t("lg_rank", { n: me.rank }), next && t("lg_next", { l: t("lg_" + next.league), n: next.from - me.rating })].filter(Boolean).map(esc).join(" · ") : esc(t("lg_no_games"))}</small></div></div>`;
    const ladder = `<div class="ladder">${L.leagues.map((x) => `<div class="st ${x.league === me.league ? "on" : ""}">${lgIcon(x.league)}<span>${esc(t("lg_" + x.league))}</span><small>${x.from ? x.from + "+" : "0+"}</small>${x.reward ? coinShort(x.reward) : `<small>—</small>`}</div>`).join("")}</div>`;
    return `<div class="page">${top}<div class="cols"><div class="panel col"><div class="scroll">${card}<div class="sec">${esc(t("lg_rewards"))}<small>${esc(t("left", { t: t("days_n", { n: days }) }))}</small></div>${ladder}</div></div>
      <div class="panel col"><div class="scroll"><div class="sec">${esc(t("lg_top"))}</div>${L.top.length ? boardRows(L, KXV.V.iw < 660 ? 10 : 20) : `<div class="empty"><i class="art">${ART.big("crown")}</i>${esc(t("lg_empty"))}</div>`}</div></div></div></div>`;
  }

  // ---------- admin panel ----------
  function input(name, placeholder, type) {
    return `<input class="code-input small-input" data-bind="${name}" type="${type || "text"}" value="${esc(S.form[name] || "")}" placeholder="${esc(placeholder)}" autocomplete="off" spellcheck="false">`;
  }

  // Maydonni bo'shatish. Yozilgan matn sahifaning o'zida turadi: qayta chizishning o'zi uni o'chirmaydi.
  function wipe(...names) {
    for (const k of names) {
      S.form[k] = "";
      const el = $app.querySelector(`[data-bind="${k}"]`);
      if (el) el.value = "";
    }
  }

  function adminScreen() {
    const p = S.panel;
    const mid = `<div class="mid"><div class="tabs" role="tablist">${["live", "stats", "admins", "channels", "ads"].concat(p && p.role === "owner" ? "battle" : []).map((k) => `<button class="${S.adminTab === k ? "on" : ""}" data-key="${k}" data-act="admin-tab" data-v="${k}">${esc(t("adm_" + k))}</button>`).join("")}</div></div>`;
    const body = !p ? spin() : S.adminTab === "live" ? adminLive() : S.adminTab === "stats" ? adminStats(p.stats) : S.adminTab === "admins" ? adminAdmins(p) : S.adminTab === "battle" ? adminBattle() : S.adminTab === "ads" ? adminAds() : adminChannels(p.channels);
    return `<div class="page adm">${head("", { mid, bal: false, extra: `<button class="rbtn" data-act="admin" aria-label="${esc(t("refresh"))}">${ART.icon("refresh")}</button>` })}
      <div class="cols"><div class="panel col"><div class="scroll">${body}</div></div></div></div>`;
  }

  const tile = (v, k) => `<div class="tile"><div class="v">${v}</div><div class="k">${esc(k)}</div></div>`;
  const kindName = (game, mode) => `${gameName(game)} · ${t("lv_" + mode)}`;

  // Hozir kim qayerda o'ynayapti: avval o'yin ketayotgan stollar, keyin kutayotganlari, oxirida stolsiz turganlar.
  function adminLive() {
    const L = S.live_;
    if (!L) return spin();
    const seat = (s) => !s ? `<span class="lseat none">${esc(t("lv_free_seat"))}</span>`
      : `<span class="lseat ${s.id == null ? "ai" : s.online && !s.left ? "on" : "off"}"${s.id == null ? "" : ` title="ID ${s.id}"`}><u></u>${s.ai ? seatHtml(s, s.name) : esc(s.id == null ? t("bot") : s.name)}</span>`;
    const people = L.free.length + L.tables.reduce((n, x) => n + x.seats.filter((s) => s && s.id != null && s.online && !s.left).length, 0);
    const rows = L.tables.map((x) => `<div class="row fw ltable" data-key="lt${x.code}"><div class="grow"><b>${esc(x.tour ? `${gameName(x.game)} · ${t("lv_tour")}` : kindName(x.game, x.mode))}</b><small>${esc(x.code)} · ${esc(t("lv_min", { n: Math.floor(x.open_s / 60) }))}</small></div>
        ${x.stake ? coin(x.stake) : ""}<span class="badge ${x.stage === "playing" ? "green" : ""}">${esc(t("lv_" + x.stage))}</span>
        <div class="lseats">${x.seats.map(seat).join("")}</div></div>`).join("") || `<div class="empty">${esc(t("lv_empty"))}</div>`;
    const free = L.free.length ? `<div class="sec">${esc(t("lv_idle"))}</div><div class="lseats">${L.free.map((p) => seat({ ...p, online: true })).join("")}</div>` : "";
    return `<div class="stats">${tile(fmt(people), t("st_online"))}${tile(fmt(L.tables.filter((x) => x.stage === "playing").length), t("lv_going"))}${tile(fmt(L.tables.filter((x) => x.stage === "waiting").length), t("lv_waits"))}</div>${rows}${free}`;
  }

  const aiList = (names) => esc(names).replace(/ AI(?=,|$)/g, () => robot());
  const dayName = (sec) => { const d = new Date((sec + 5 * 3600) * 1000); return `${String(d.getUTCDate()).padStart(2, "0")}.${String(d.getUTCMonth() + 1).padStart(2, "0")}`; };
  const hourName = (sec) => { const d = new Date((sec + 5 * 3600) * 1000); return `${String(d.getUTCHours()).padStart(2, "0")}:${String(d.getUTCMinutes()).padStart(2, "0")}`; };
  const profit = (n) => `<span class="delta ${n >= 0 ? "up" : "down"}">${coin(n, "", true)}</span>`;
  function adminStats(s) {
    const now = `<div class="stats">${["players", "players_new_24h", "active_24h", "active_7d", "invited", "invited_active", "games_24h", "games_total", "stake_games_24h", "tasks_24h", "tasks_total"].map((k) => tile(fmt(s[k] || 0), t("st_" + k))).join("")}
      ${["commission_24h", "commission_total", "coins_wallets", "coins_held", "minted_total"].map((k) => tile(coin(s[k]), t("st_" + k))).join("")}</div>`;
    const I = S.insight;
    if (!I) return now + spin();
    const G = I.members;
    const group = G ? `<div class="sec">${esc(t("in_group"))}</div><div class="stats">${["played", "inside", "outside"].concat(G.unsure ? "unsure" : []).map((k) => tile(fmt(G[k]), t("in_g_" + k))).join("")}</div>${G.outside ? `<p class="muted small">${esc(t("in_g_note"))}</p>` : ""}` : "";
    const cols = ["fresh", "played", "games", "staked", "with_ai"];
    const days = `<div class="sec">${esc(t("in_days"))}</div><div class="dtable"><table><thead><tr><th></th>${cols.concat("commission", "ai_profit").map((k) => `<th>${esc(t("in_" + k))}</th>`).join("")}</tr></thead>
      <tbody>${I.days.map((d, i) => `<tr><td>${esc(i ? dayName(d.day) : t("in_today"))}</td>${cols.map((k) => `<td>${fmt(d[k])}</td>`).join("")}<td>${coin(d.commission)}</td><td>${profit(d.ai_profit)}</td></tr>`).join("")}</tbody></table></div>`;
    const kinds = I.kinds.length ? `<div class="sec">${esc(t("in_kinds"))}</div><div class="stats">${I.kinds.map((k) => tile(fmt(k.games), kindName(k.game, k.mode))).join("")}</div>` : "";
    const top = I.top.length ? `<div class="sec">${esc(t("in_top"))}</div>${I.top.map((p, i) => `<div class="row" data-key="tp${p.id}"><span class="val">${i + 1}</span><div class="grow">${personLine(p)}</div><small>${esc(t("in_n_games", { n: fmt(p.games) }))}</small>${coin(p.balance)}</div>`).join("")}` : "";
    const recent = I.recent.length ? `<div class="sec">${esc(t("in_recent"))}</div>${I.recent.map((g) => `<div class="row"><div class="grow"><b class="cut">${aiList(g.who) || "—"}</b><small>${esc(dayName(g.at))} ${esc(hourName(g.at))} · ${esc(kindName(g.game, g.mode))}${g.won ? ` · ${aiList(t("in_won", { n: g.won }))}` : ""}</small></div>${g.stake ? coin(g.stake) : ""}</div>`).join("")}` : "";
    return days + group + now + kinds + top + recent;
  }

  function personLine(x) {
    return `<b>${esc(x.name)}</b><small>${x.username ? "@" + esc(x.username) + " · " : ""}ID ${x.id}</small>`;
  }

  const POWERS = ["easiest", "easy", "normal", "strong", "max"];
  function adminAdmins(p) {
    const owner = p.role === "owner";
    // Har bir admin faqat o'z ismi va rasmini AI raqibga beradi.
    const me = p.admins.find((a) => a.id === S.me.id);
    const ai = me ? `<div class="row fw"><div class="grow"><b>${esc(t("adm_ai"))}</b><small>${esc(t("adm_ai_hint", { name: nick(S.me.name, 14) }))}</small>${me.coins != null && me.coins < 1000 ? `<small class="warn">${esc(t("adm_ai_low"))}</small>` : ""}</div>
      <button class="btn slim ${me.ai ? "green" : ""}" data-act="ai-face" data-v="${me.ai ? 0 : 1}">${esc(t(me.ai ? "ai_on" : "ai_off"))}</button></div>` : "";
    const plays = p.admins.some((a) => a.ai);
    const wait = !owner ? "" : ["ai_wait", "ai_yandex_wait", "ai_idle"].map((k) => `<div class="box"><div class="lbl">${esc(t("adm_" + k))}</div>
      <div class="inline">${input(k, t("adm_" + k), "number")}<button class="btn slim gold" data-act="ai-time" data-v="${k}">${esc(t("save"))}</button></div>
      <div class="muted small">${esc(t(plays || k === "ai_idle" ? `adm_${k}_hint` : "adm_ai_none"))}</div></div>`).join("");
    // AI kuchi: − pasaytiradi, + kuchaytiradi.
    const pw = POWERS.indexOf(p.ai_power);
    const power = pw < 0 || !(owner || (me && me.ai)) ? "" : `<div class="box" data-key="aipower"><div class="lbl">${esc(t("adm_power"))}</div>
      <div class="power"><button class="btn slim" data-act="ai-power" data-v="${POWERS[pw - 1] || ""}" aria-label="${esc(t("adm_power_less"))}" ${pw ? "" : "disabled"}>−</button>
        <div class="grow"><b>${esc(t("adm_power_" + p.ai_power))}</b><span class="bars">${POWERS.map((_, i) => `<i class="${i <= pw ? "on" : ""}"></i>`).join("")}</span></div>
        <button class="btn slim" data-act="ai-power" data-v="${POWERS[pw + 1] || ""}" aria-label="${esc(t("adm_power_more"))}" ${pw < POWERS.length - 1 ? "" : "disabled"}>+</button></div>
      <div class="muted small">${esc(t(`adm_power_${p.ai_power}_hint`))}</div><div class="muted small">${esc(t("adm_power_mine"))}</div></div>`;
    const rooms = !owner ? "" : ["rooms", "calls", "announce"].map((k) => { const on = k === "announce" ? p.announce : p["ai_" + k]; return `<div class="row fw" data-key="ai${k}"><div class="grow"><b>${esc(t("adm_ai_" + k))}</b><small>${esc(t(`adm_ai_${k}_hint`))}</small></div>
      <button class="btn slim ${on ? "green" : ""}" data-act="ai-set" data-k="${k}" data-v="${on ? 0 : 1}">${esc(t(on ? "ai_on" : "ai_off"))}</button></div>`; }).join("");
    const vo = !owner || !p.voice ? "" : `<div class="box" data-key="aivoice"><div class="lbl">${esc(t("vo_table"))}</div>${seg("voice", ["off", "friends", "all"], p.voice, (k) => t("vo_mode_" + k), null, "voice-mode")}<div class="muted small">${esc(t("vo_mode_hint"))}</div></div>`;
    // Kalitning o'zi serverdan qaytmaydi, faqat oxirgi 4 belgisi ko'rinadi.
    const keys = !owner || !p.ai_keys ? "" : `<div class="box"><div class="lbl">${esc(t("adm_key"))} · ${p.ai_keys.length}/4</div>
      ${p.ai_keys.map((k, i) => `<div class="inline" data-key="aikey${k.id}"><div class="grow"><b>${i + 1}. ••••${esc(k.tail)}</b> <span class="badge ${k.bad ? "red" : "gold"}">${esc(t(k.bad ? "adm_key_bad" : "adm_key_ok"))}</span></div>
        <button class="btn slim red" data-act="ai-key-del" data-v="${k.id}">${esc(t("remove"))}</button></div>`).join("")}
      ${p.ai_keys.length < 4 ? `<div class="inline">${input("ai_key", t("adm_key_ph"), "password")}<button class="btn slim gold" data-act="ai-key-add">${esc(t("adm_key_add"))}</button></div>` : ""}
      <div class="muted small">${esc(p.ai_texts ? t("adm_key_done", { n: p.ai_texts, s: p.ai_sample || "" }) : t("adm_key_hint"))}</div></div>`;
    const list = power + wait + vo + keys + rooms + ai + p.admins.map((a) => `<div class="row"><div class="grow">${personLine(a)}</div>${a.coins != null ? `<span class="badge">AI${a.power ? " · " + esc(t("adm_power_" + a.power)) : ""}</span>${coin(a.coins)}` : ""}
      ${a.owner ? `<span class="badge gold">${esc(t("owner"))}</span>` : owner ? `<button class="btn slim red" data-act="admin-remove" data-v="${a.id}">${esc(t("remove"))}</button>` : `<span class="badge">${esc(t("admin"))}</span>`}</div>`).join("");
    if (!owner) return `<div class="muted small center">${esc(t("owner_only"))}</div>${list}`;
    const found = S.found == null ? "" : !S.found.length ? `<div class="muted small center">${esc(t("not_found_player"))}</div>`
      : S.found.map((x) => `<div class="row fw"><div class="grow">${personLine(x)}</div><div class="inline">
          <button class="btn slim green" data-act="gift" data-v="${x.id}">${esc(t("gift_btn"))}</button>
          ${p.admins.some((a) => a.id === x.id) ? `<span class="badge">${esc(t("admin"))}</span>` : `<button class="btn slim gold" data-act="admin-add" data-v="${x.id}">${esc(t("make_admin"))}</button>`}
          <button class="btn slim red" data-act="chat-ban" data-v="${x.id}">${esc(t("chat_ban"))}</button><button class="btn slim" data-act="chat-unban" data-v="${x.id}">${esc(t("chat_unban"))}</button></div></div>`).join("");
    return `<div class="box"><div class="lbl">${esc(t("players_title"))}</div>
        <div class="inline">${input("q", t("find_hint"))}<button class="btn slim gold" data-act="admin-find">${esc(t("find"))}</button></div>
        <div class="muted small">${esc(t("add_admin_hint"))}</div>${found}</div><div class="sec">${esc(t("adm_admins"))}</div>${list}`;
  }

  // Instagram maydonlari serverdagi qiymatni ko'rsatadi; admin yozib turgan bo'lsa tegilmaydi.
  function fillInsta(m) {
    const of = (p) => (p && p.channels.find((c) => c.kind === "instagram")) || { username: "", reward: 1000 };
    const was = of(S.panel), now = of(m), saved = S.instaSent === now.reward;
    for (const [f, k] of [["insta", "username"], ["insta_reward", "reward"]]) {
      if (saved || S.form[f] === undefined || S.form[f] === String(was[k])) S.form[f] = String(now[k]);
    }
    if (saved) toast(t("task_done"));
    S.instaSent = null;
  }
  function adminInstagram(c) {
    return `<div class="box"><div class="lbl">${esc(t("adm_insta"))}${c ? ` · ${esc(t("claimed", { n: c.claimed }))}` : ""}</div>
      <div class="inline">${input("insta", "@nom / instagram.com/nom")}${input("insta_reward", t("reward"), "number")}<button class="btn slim gold" data-act="insta-save">${esc(t("save"))}</button>
        ${c ? `<button class="btn slim ${c.active ? "red" : "green"}" data-act="ch-toggle" data-v="${c.id}">${esc(t(c.active ? "disable" : "enable"))}</button>` : ""}</div>
      <div class="muted small">${esc(t("adm_insta_hint"))}</div></div>`;
  }

  function adminChannels(all) {
    const page = all.find((c) => c.kind === "instagram"), list = all.filter((c) => c !== page);
    const rows = list.length ? list.map((c) => `<div class="row fw ${c.active ? "" : "off"}"><div class="grow"><b class="cut">${esc(c.title)}</b><small>${esc(t(c.kind === "channel" ? "task_channel" : "task_group"))} · ${c.username ? "@" + esc(c.username) : esc(c.link)} · ${esc(t("claimed", { n: c.claimed }))}</small></div>
        <div class="inline"><button class="btn slim" data-act="ch-reward" data-v="${c.id}"><i class="coin"></i>${short(c.reward)}</button>
          <button class="btn slim ${c.required ? "gold" : ""}" data-act="ch-required" data-v="${c.id}">${esc(t(c.required ? "required_on" : "required_off"))}</button>
          <button class="btn slim ${c.active ? "red" : "green"}" data-act="ch-toggle" data-v="${c.id}">${esc(t(c.active ? "disable" : "enable"))}</button></div></div>`).join("") : `<div class="empty">${esc(t("no_channels"))}</div>`;
    return `<div class="box"><div class="lbl">${esc(t("add_channel"))}</div>
      <div class="inline">${input("chat", "@kanal / t.me/kanal")}${input("reward", t("reward"), "number")}<button class="btn slim gold" data-act="ch-add">${esc(t("add"))}</button></div>
      <div class="muted small">${esc(t("add_channel_hint"))}</div></div>${rows}${adminInstagram(page)}`;
  }

  // Reklama: har kanalga alohida havola, ostida undan kelganlar hisobi.
  function adminAds() {
    const bot = S.config.bot;
    const rows = !S.ads ? spin() : S.ads.map((x) => `<div class="row fw" data-key="ad${x.id}"><div class="grow"><b class="cut">${esc(x.name)}</b><small>${esc(t("ads_nums", { a: fmt(x.came), b: fmt(x.fresh), c: fmt(x.played) }))}</small></div>
        <div class="inline">${bot ? `<button class="btn slim gold" data-act="copy-text" data-v="${esc(`https://t.me/${bot}?start=k_${x.code}`)}">${I("copy")}${esc(t("ads_copy"))}</button>` : ""}
          <button class="btn slim red" data-act="ad-remove" data-v="${x.id}">${esc(t("remove"))}</button></div></div>`).join("") || `<div class="empty">${esc(t("ads_empty"))}</div>`;
    return `<div class="box"><div class="lbl">${esc(t("ads_new"))}</div>
      <div class="inline">${input("ad", t("ads_name"))}<button class="btn slim gold" data-act="ad-add">${esc(t("ads_get"))}</button></div>
      <div class="muted small">${esc(t("ads_hint"))}</div></div>${rows}`;
  }

  // ---------- kutish xonasi ----------
  // Hech kim kelmasa AI necha soniyadan keyin o'tiradi.
  const aiLeft = (tbl) => Math.max(1, Math.ceil((tbl._at + tbl.ai_in_ms - performance.now()) / 1000));
  function waitingRoom(tbl) {
    // Sheriklikda bo'sh o'rinni bosib o'sha juftga o'tiladi (sanoq boshlanmaguncha).
    const counting = tbl.start_in_ms != null;
    const canMove = tbl.teams && tbl.you != null && !counting && !tbl.tour;
    const called = (s, i) => i === tbl.you ? t("you") : nick(s.name, 10);
    const seat = (s, i) => s ? `<div class="wseat ${i === tbl.you ? "you" : ""}" data-key="w${i}">${face(s, V && tbl.voice && V.talks(i) ? "pop-in talk" : "pop-in")}<div class="nm"${seatSized(s, called(s, i))}>${seatHtml(s, called(s, i))}</div>${!s.bot && !s.connected ? `<span class="badge red">${esc(t("offline_badge"))}</span>` : ""}</div>`
      : canMove ? `<button class="wseat free move" data-key="m${i}" data-act="move-seat" data-v="${i}"><div class="ava none"><span class="fc">+</span></div><div class="nm">${esc(t("move_here"))}</div></button>`
        : `<div class="wseat free" data-key="e${i}"><div class="ava none"><span class="fc">?</span></div><div class="nm">…</div></div>`;
    const seats = tbl.teams
      ? [0, 1].map((k) => `<div class="team ${tbl.you != null && tbl.you % 2 === k ? "mine" : ""}"><div class="tname">${esc(t("team_n", { n: k + 1 }))}</div>
          <div class="tseats">${seat(tbl.seats[k], k)}${seat(tbl.seats[k + 2], k + 2)}</div></div>`).join(`<div class="vs">VS</div>`)
      : tbl.seats.map(seat).join("");
    const opts = [gameName(tbl.game), tbl.teams && t("teams_short"), tbl.game === "bura" && t("limit", { n: tbl.penalty_limit }), tbl.closed_discards && t("closed_discards"), tbl.passing && t("passing")].filter(Boolean);
    const ai = withAi(tbl);
    const alone = tbl.you != null && !counting && !tbl.tour && tbl.seats.filter(Boolean).length === 1;
    const main = `<div class="seats-row ${tbl.teams ? "teams" : ""}">${seats}</div>
      ${counting ? `<div class="startcount"><b data-start-count data-live class="beat">${Math.max(1, Math.ceil(tbl.start_in_ms / 1000))}</b></div>` : `<div class="wmeta">${opts.map((x) => `<span>${esc(x)}</span>`).join("")}</div>`}
      ${tbl.ai_in_ms != null ? `<div class="muted small center" data-ai-in data-live>${esc(t("ai_in", { s: aiLeft(tbl) }))}</div>` : ""}
      ${tbl.friendly ? `<div class="muted small center">${esc(t("ai_free"))}</div>` : tbl.stake ? `<div class="potline"><span>${esc(t("pot"))}</span>${coin(tbl.stake * tbl.players)}</div>` : ""}
      ${counting && ai && tbl.you != null ? `<button class="btn ghost slim" data-act="no-ai">${I("friends")}${esc(t("wait_human"))}</button>` : ""}
      ${counting || tbl.tour || tbl.you == null ? "" : `<button class="btn ghost slim" data-act="wait-bot">${I("play")}${esc(t("wait_bot"))}</button>`}
      ${alone && canVoice(tbl.mode) ? toggle("voice", !!tbl.voice, t("vo_table"), t("vo_table_hint"), "voice-table") : tbl.voice ? `<div class="voline">${micButton(tbl)}<span>${esc(t(V && V.mic ? "vo_on" : "vo_tap"))}</span></div>` : ""}`;
    const fr = tbl.tour || counting ? [] : friendList().slice().sort((a, b) => b.online - a.online || b.points - a.points).slice(0, 12);
    const side = tbl.tour ? `<i class="art-l">${ART.big("trophy")}</i><div class="center" data-tour-wait data-live>${esc(t("tour_wait_opp", { s: tourWaitLeft(tbl) }))}</div>`
      : `${fr.length ? `<div class="callrow">${fr.map((x) => { const how = S.called[x.id]; return `<button class="fcall ${how ? "sent" : ""}" data-key="c${x.id}" data-act="call" data-v="${x.id}">${face(x, "", "", x.online)}<span class="cut"${sized(nick(x.name, 8))}>${esc(nick(x.name, 8))}</span><em>${esc(how === "…" ? "…" : how && how !== "no" ? "✓" : t("call"))}</em></button>`; }).join("")}</div>` : `<i class="art-l">${ART.big("friends")}</i>`}
        <button class="btn green big shine" data-act="invite">${I("share")}${esc(t("invite"))}</button>
        <button class="codebox" data-act="copy-code">${esc(t("code"))}<b>${esc(tbl.code)}</b>${ART.icon("copy")}</button>`;
    return `<div class="page wait">${head(t(counting ? "table_full" : "waiting_players"), { back: "leave" })}
      <div class="cols"><div class="panel col ${counting ? "" : "w2"}">${main}</div>${counting ? "" : `<div class="panel col">${side}</div>`}</div></div>`;
  }

  // Raqiblar: o'zimdan keyingi o'rindan boshlab, soat yo'nalishida.
  function opponentSeats(tbl) {
    const n = tbl.seats.length;
    const me = tbl.you ?? -1;
    const order = [];
    for (let k = 1; k <= n; k++) {
      const i = (me + k + n) % n;
      if (i !== me && tbl.seats[i]) order.push(i);
    }
    return order;
  }

  // Yuz: Telegram rasmi, botda chizilgan qahramon, bo'lmasa bosh harf (rangi ismdan, doim bir xil).
  const FACE = [["#f59e0b", "#b45309"], ["#22c55e", "#166534"], ["#38bdf8", "#1e40af"], ["#a78bfa", "#5b21b6"], ["#fb7185", "#9f1239"], ["#2dd4bf", "#115e59"], ["#f472b6", "#9d174d"], ["#facc15", "#a16207"]];
  function faceInner(p) {
    const name = (p && p.name) || "?";
    if (p && p.bot && !p.ai && ART.botFace) { const f = ART.botFace(name); if (f) return f; }
    return `${initial(name)}${p && p.photo ? `<img class="ph" src="${esc(p.photo)}" alt="" referrerpolicy="no-referrer" draggable="false" onerror="this.remove()">` : ""}`;
  }
  function faceColor(name) {
    let h = 7;
    for (const ch of String(name || "?")) h = (h * 31 + ch.codePointAt(0)) >>> 0;
    const c = FACE[h % FACE.length];
    return `--ac1:${c[0]};--ac2:${c[1]}`;
  }
  // Oltin a'zo: yuzi oltin ramkada. O'zimniki hamyondan (darhol yangilanadi).
  const isGold = (p) => !!p && (p === S.me ? goldLeft() > 0 : !!p.gold);
  function face(p, cls, style, on) {
    const bot = p && p.bot && !p.ai;
    return `<div class="ava ${bot ? "bot" : ""} ${isGold(p) ? "gold" : ""} ${cls || ""}" style="${bot ? "" : faceColor(p && p.name)}${style ? ";" + style : ""}"><span class="fc">${faceInner(p)}</span>${on ? `<i class="on"></i>` : ""}</div>`;
  }

  // Stoldagi yuz: atrofida vaqt halqasi, burchagida holat belgisi.
  function avatar(tbl, i, extra, marks) {
    const s = tbl.seats[i] || {};
    const pending = tbl.stage === "playing" && (tbl.pending || []).includes(i);
    const timed = pending && tbl.deadline_ms != null;
    const off = !s.bot && !s.connected;
    const mark = s.autopilot ? `<span class="mk bad" title="${esc(t("autopilot"))}">${ART.icon("bot")}</span>`
      : off ? `<span class="mk bad" title="${esc(t("offline_badge"))}">${ART.icon("nowifi")}</span>` : "";
    return `<div class="ava ${s.bot && !s.ai ? "bot" : ""} ${s.gold ? "gold" : ""} ${pending ? "turn" : ""} ${timed ? "ring" : ""} ${off || s.autopilot ? "off" : ""} ${V && tbl.voice && V.talks(i) ? "talk" : ""} ${extra || ""}" style="${s.bot && !s.ai ? "" : faceColor(s.name)}" ${timed ? "data-timer" : ""}>
      <span class="fc">${faceInner(s)}</span>${mark}${marks || ""}</div>`;
  }

  // Raqiblar joyi: 1 raqib tepada, 2 raqib chap va o'ngda, 3 raqib chap, tepa, o'ng.
  const POS = { 1: ["top"], 2: ["left", "right"], 3: ["left", "top", "right"] };
  // meta: { out, partner, count (karta soni ko'rsatilsinmi), role ("def" | "atk" | "take" | "done"), pen ("4/12") }.
  function opponent(tbl, i, counts, meta, pos) {
    const s = tbl.seats[i];
    const k = Math.min(counts, 8);
    const fan = k ? `<div class="ofan ${pos}" data-key="f${i}" data-fan="${i}">${`<i class="card back"></i>`.repeat(k)}</div>` : "";
    const think = tbl.stage === "playing" && (tbl.pending || []).includes(i) && (s.bot || s.connected) ? `<span class="think" aria-hidden="true"><i></i><i></i><i></i></span>` : "";
    const marks = (meta.partner ? `<span class="mk ok" title="${esc(t("partner"))}">${ART.icon("hands")}</span>` : "")
      + ((meta.count || MULTI && KXV.V.w < KXV.V.h) && counts > 0 ? `<span class="cnt">${counts}</span>` : "") + roleMark(meta.out ? (tbl.game === "durak" ? "free" : "lost") : meta.role)
      + (meta.pen ? `<span class="pen" title="${esc(t("penalty"))}">${meta.pen}</span>` : "") + voiceMark(tbl, i) + think;
    return `${fan}<div class="opp ${pos}${meta.partner ? " partner" : ""}" data-key="s${i}" data-seat="${i}" data-n="${counts}" data-act="seat" data-v="${i}">${avatar(tbl, i, meta.out ? "gone" : "", marks)}
      <div class="name"${seatSized(s, nick(s.name, 11))}>${seatHtml(s, nick(s.name, 11))}</div></div>`;
  }
  // Kim hujumda, kim himoyada, kim o'yindan chiqdi — so'z emas, belgi.
  function roleMark(role) {
    if (!role) return "";
    const ico = { def: "shield", atk: "sword", take: "down", done: "check", free: "check", lost: "close" }[role];
    return `<span class="mk role ${role}" title="${esc(t({ def: "role_defend", atk: "role_attack", take: "role_taking", done: "d_bito", free: "out", lost: "out" }[role]))}">${ART.icon(ico)}</span>`;
  }

  // ---------- stol geometriyasi ----------
  // Raqiblar, o'z ma'lumotim va qo'l joyi o'yin davomida o'zgarmaydi: bir marta o'lchanadi (ekran
  // o'lchami yoki stol o'zgarsa yana). Har yurishda sahifani o'lchash telefonda qotishga olib kelardi.
  S.geo = null;
  function measure(tbl) {
    const g = $app.querySelector(".game");
    if (!g) return false;
    const key = `${tbl.code}|${KXV.w()}x${KXV.h()}|${tbl.players}|${document.documentElement.className}`;
    if (S.geo && S.geo.key === key) return false;
    const box = (e) => { const r = KXV.rect(e); return { l: r.left, t: r.top, r: r.left + r.width, b: r.top + r.height }; };
    const G = box(g), F = box(g.querySelector(".felt")), H = box(g.querySelector(".hand")), M = g.querySelector(".me") ? box(g.querySelector(".me")) : { l: 0, t: G.b, r: 0, b: G.b };
    const side = box(g.querySelector(".side"));
    const obst = [...g.querySelectorAll(".opp .ava, .opp .name, .ofan, .g-corner > *, .say")].map(box).filter((r) => r.r > r.l);
    obst.push(M, { l: side.l, r: side.r, t: G.b - (document.documentElement.classList.contains("low") ? 130 : 118), b: G.b });
    S.geo = { key, cx: (F.l + F.r) / 2, cy: (F.t + F.b) / 2, t: F.t - 6, b: F.b, obst, hw: H.r - H.l };
    return true;
  }
  // Markazdan siljitish variantlari, yaqinidan boshlab: yonga ko'proq, pastga ozroq.
  const SHIFTS = [];
  for (let x = -84; x <= 84; x += 6) for (let y = -10; y <= 25; y += 5) SHIFTS.push([x, y]);
  SHIFTS.sort((a, b) => Math.abs(a[0]) + Math.abs(a[1]) * 1.5 - Math.abs(b[0]) - Math.abs(b[1]) * 1.5);
  // w × h o'lchamli to'plam raqiblar va yozuvlarga tegmay qanday ko'paytma bilan va qayerda sig'adi.
  function place(w, h) {
    const q = S.geo;
    if (!q) return { s: 1, ox: 0, oy: 0 };
    const PAD = 5;
    const ok = (k, [x, y]) => {
      const l = q.cx + x - (w * k) / 2 - PAD, r = q.cx + x + (w * k) / 2 + PAD, tp = q.cy + y - (h * k) / 2, b = q.cy + y + (h * k) / 2;
      return tp >= q.t && b <= q.b && !q.obst.some((o) => l < o.r && r > o.l && tp - PAD < o.b && b + PAD > o.t);
    };
    const best = (shifts) => {
      let lo = 0.42, hi = 1, at = shifts[0];
      const full = shifts.find((v) => ok(1, v));
      if (full) return { s: 1, ox: full[0], oy: full[1] };
      for (let i = 0; i < 8; i++) { const m = (lo + hi) / 2, v = shifts.find((v) => ok(m, v)); if (v) { lo = m; at = v; } else hi = m; }
      return { s: lo, ox: at[0], oy: at[1] };
    };
    // Farqi sezilmasa markazning o'zi.
    const c = best(SHIFTS.slice(0, 1));
    if (c.s === 1) return c;
    const m = best(SHIFTS);
    return m.s > c.s + 0.04 ? m : c;
  }

  // Stol ramkasi: burchaklar, raqiblar, markaz, o'zim, tugmalar va qo'l.
  function tableFrame(tbl, o) {
    S.tableLine = `${gameName(tbl.game)} · ${o.lineText || ""}`;
    const opps = opponentSeats(tbl);
    const pos = POS[Math.min(opps.length, 3)] || [];
    const trump = o.trump;
    const red = suit(trump) === "H" || suit(trump) === "D";
    const canChat = tbl.you != null && tbl.seats.some((x, i) => i !== tbl.you && x);
    return `<div class="game ${tbl.game}${o.sum ? " sum" : ""}">
      <div class="g-corner tl"><button class="rbtn" data-act="leave" aria-label="${esc(t("pause_title"))}">${ART.icon("menu")}</button>${S.hold ? `<button class="holdpill" data-act="leave" aria-label="${esc(t("waiting_players"))}"><i class="spin"></i><b>${seated(S.hold)}/${S.hold.players}</b></button>` : ""}</div>
      <div class="g-corner tr">
        <div class="deckbox"><div class="pile ${o.stock ? "" : "empty"}"><div class="card tc${noImg(trump)}" data-key="tc${trump}">${cardImg(trump)}</div>${o.stock ? `<i class="card back st"></i><b class="num" title="${esc(t("deck"))}">${o.stock}</b>` : ""}</div></div>
        <div class="trump-suit ${red ? "r" : "k"}" title="${esc(t("trump"))}">${SUITS[suit(trump)]}</div></div>
      ${opps.map((i, k) => opponent(tbl, i, o.counts[i] || 0, o.meta(i), pos[k] || "top")).join("")}
      <div class="felt" data-act="unsel" ${o.felt ? `style="${o.felt}"` : ""}>${o.board}</div>
      ${o.me}
      ${micButton(tbl)}
      ${canChat ? `<button class="rbtn say" data-act="chat-open" aria-label="${esc(t("chat"))}">${ART.icon("smile")}</button>` : ""}
      ${MULTI ? `<div class="kx-table-tools"><button data-act="chat-open" ${canChat && !S.chatOff ? "" : "disabled"} aria-label="${mt("chat")}">${ART.icon("smile")}<span>${mt("chat")}</span></button><button data-act="${tbl.voice && V ? "mic" : "mic-unavailable"}" aria-pressed="${!!(V && V.mic)}">${ART.icon(V && V.mic ? "mic" : "micoff")}<span>${mt("mic")}</span></button><button data-act="table-sound" aria-pressed="${soundOn && !store.get("voiceOff")}">${ART.icon(soundOn && !store.get("voiceOff") ? "sound" : "mute")}<span>${mt("sound")}</span></button></div>` : ""}
      ${bubbles(tbl, opps, pos)}
      ${!tutor(tbl) ? "" : o.chip && !o.tip ? finger("felt") : o.main && !o.tip ? finger("main") : ""}
      ${S.chatOpen ? chatPanel() : ""}
      <div class="side">${o.status}${o.chip || (o.hint ? `<div class="hint ${(store.get("games") || 0) > 2 ? "late" : ""}">${esc(o.hint)}</div>` : "")}${o.main || ""}</div>
      ${o.hand}
    </div>`;
  }

  // Birinchi o'yin: barmoq qayerni bosishni ko'rsatadi: karta, keyin stol (yurib bo'lmasa tugma).
  // Ikki marta o'zi yurgach boshqa chiqmaydi.
  const tutor = (tbl) => !store.get("tut") && !S.busy && !S.modal && !S.chatOpen && !S.peek && isMyTurn(tbl);
  const finger = (at, style) => `<i class="coach at-${at}" data-key="coach-${at}"${style ? ` style="${style}"` : ""}>${ART.FINGER}</i>`;

  // Navbat belgisi faqat menga: boshqalar yurayotganda ularning yuzidagi halqa va nuqtalar ko'rsatadi.
  function statusPill(tbl) {
    if (!isMyTurn(tbl)) return "";
    return `<div class="status mine"><span class="pulse"></span>${esc(t("your_turn"))}<b data-countdown data-live></b></div>`;
  }

  function tableCard(c, cls, style) {
    return `<div class="card tcard ${cls || ""}${noImg(c)}" data-key="t:${c}" data-c="${c}"${style ? ` style="${style}"` : ""}>${cardImg(c)}</div>`;
  }
  function backCard(key, cls, style) { return `<div class="card tcard back ${cls || ""}" data-key="t:${key}" data-c="${key}"${style ? ` style="${style}"` : ""}></div>`; }

  // Qo'l yelpig'ichi: har kartaning joyi transform bilan beriladi. Karta ketsa yoki kelsa qolganlari
  // silliq suriladi (faqat GPU ishlaydi, sahifa qayta joylashtirilmaydi).
  function handHtml(cards, opts) {
    const n = cards.length, cw = KXV.V.cw;
    const avail = S.geo ? S.geo.hw : KXV.w() * 0.55;
    const portrait = MULTI && KXV.V.w < KXV.V.h;
    const geometry = MULTI ? KXMulti.handLayout(n, cw, portrait ? KXV.w() - 16 : avail, portrait) : { overflow: 0, deg: n > 1 ? Math.min(4, 22 / n) : 0 };
    const step = portrait ? geometry.step : n > 1 ? Math.min(cw * .76, (avail - cw - 8) / (n - 1)) : 0;
    const mid = (n - 1) / 2, deg = geometry.deg;
    S.handPan = Math.max(-geometry.overflow / 2, Math.min(geometry.overflow / 2, S.handPan || 0));
    // Yoy chuqurligi chegaralangan: ko'p kartada chetdagilar pastga tushib ketmaydi.
    const depth = cw * Math.min(0.16, 0.012 * mid * mid);
    const tip = cards.indexOf(opts.tip);
    return `<div class="hand ${opts.wait ? "wait" : ""}" data-hand data-overflow="${portrait ? geometry.overflow : 0}" aria-label="${portrait ? mt("hand") : ""}">${cards.map((c, i) => {
      const k = i - mid, u = mid ? k / mid : 0;
      const on = S.sel.includes(c), sent = !!S.busy && S.busy.cards.includes(c);
      const cls = `${sent ? "sent" : on ? "sel" : ""} ${opts.dim && opts.dim(c) ? "dim" : ""} ${opts.can && opts.can(c) ? "can" : ""} ${suit(c) === opts.trump ? "trump" : ""}${noImg(c)}`;
      return `<button class="card ${cls}" data-key="h:${c}" data-act="card" data-v="${c}" aria-label="${esc(c)}" aria-pressed="${on}" style="--x:${(k * step + (portrait ? S.handPan : 0)).toFixed(1)}px;--y:${(u * u * depth).toFixed(1)}px;--rot:${(k * deg).toFixed(2)}deg">${cardImg(c)}</button>`;
    }).join("")}${tip < 0 ? "" : finger("hand", `--x:${((tip - mid) * step).toFixed(1)}px`)}</div>`;
  }

  // O'zim: yuz (vaqt halqasi bilan) va ikki-uch qator hisob.
  function meBar(tbl, rows, marks) {
    const i = tbl.you;
    if (i == null) return "";
    const pot = tbl.stake ? `<div class="r"><i class="coin"></i><b>${short(tbl.stake * tbl.players)}</b></div>` : "";
    return `<div class="me" data-key="s${i}" data-seat="${i}" data-n="${myHand(tbl).length}">${avatar(tbl, i, "", marks)}<div class="mi">${rows}${pot}</div></div>`;
  }

  function gameScreen(tbl) { return tbl.game === "bura" ? buraScreen(tbl) : durakScreen(tbl); }

  // ---------- Bura ----------
  function buraScreen(tbl) {
    const g = buraView(tbl);
    if (!g) return splash();
    const d = g.deal;
    const trumpSuit = suit(d.trump_card);
    const you = tbl.you;
    const mine = isMyTurn(tbl) && !d.finished;
    const hand = sortHand(d.hand, trumpSuit, buraRank);
    const trick = d.trick;

    const meta = (i) => ({ out: g.out[i], partner: d.teams && you != null && i === (you + 2) % 4, pen: g.out[i] ? "" : `${g.penalties[i]}/${tbl.penalty_limit}` });

    let board = "", felt = "";
    if (g.last_deal && d.finished) board = dealSummary(tbl, g);
    else if (trick) {
      const f = buraFit(trick.plays[0].count, g.out.filter((x) => !x).length, !!trick.combination);
      felt = f.css;
      board = (trick.combination ? `<div class="combo">★ ${esc(t(trick.combination))}</div>` : "") + buraStack(tbl, trick, trumpSuit, f.k);
    } else if (S.peek && d.last_trick) {
      const lt = d.last_trick, f = buraFit(lt.plays[0].count, lt.plays.length, true);
      felt = f.css;
      board = peekTag(tbl, lt.best_seat) + buraStack(tbl, lt, trumpSuit, f.k);
    }

    // Karta bosiladi (tanlanadi), keyin stolga suriladi, stol bosiladi yoki o'ngdagi tugma bosiladi.
    let hint = "", chip = "", can = null;
    if (mine) {
      if (!trick) {
        if (!d.combination_lead) hint = t(peekTip(tbl) ? "peek_hint" : "b_lead_hint"); // kombinatsiyada katta e'lonning o'zi yetadi
        if (buraReady(tbl) && !S.busy) chip = `<button class="pchip gold" data-act="bura-play">${esc(t("b_lead"))}${S.sel.length > 1 ? ` · ${S.sel.length}` : ""}</button>`;
      } else {
        const k = trick.plays[0].count;
        const best = bestCards(trick);
        const cuts = best && S.sel.length === k && setBeats(S.sel, best, trumpSuit);
        const canCut = best ? hand.filter((c) => cheapestCut(d.hand, best, trumpSuit, c)) : [];
        can = (c) => canCut.includes(c);
        hint = canCut.length ? t("b_can_cut") : t("b_cant_cut", { k });
        if (buraReady(tbl) && !S.busy) chip = `<button class="pchip ${cuts ? "green" : "dark"}" data-act="bura-play">${esc(t(cuts ? "b_cut" : "b_cover"))}</button>`;
        else if (S.sel.length) hint = `${S.sel.length}/${k}`;
      }
    }
    S.dimFn = null;
    const rest = hand.filter((c) => !S.sel.includes(c));
    const tip = tutor(tbl) && !chip ? (can && rest.find(can)) || rest[Math.floor(rest.length / 2)] : null;
    return tableFrame(tbl, {
      trump: d.trump_card, stock: d.stock, counts: d.hand_counts, meta, felt, board, hint, chip, sum: g.last_deal && d.finished,
      lineText: t("deal_n", { n: g.deal_no }) + " · " + (d.teams ? t("teams_short") + " · " : "") + t("limit", { n: tbl.penalty_limit }),
      status: statusPill(tbl),
      me: meBar(tbl, `<div class="r big"><b data-pts>${d.my_points}</b><small>${esc(t("points").toLowerCase())}</small></div>${you != null ? `<div class="r"><small>${esc(t("penalty").toLowerCase())}</small><b>${g.penalties[you]}/${tbl.penalty_limit}</b></div>` : ""}`),
      hand: handHtml(hand, { trump: trumpSuit, wait: !mine, can, tip }), tip,
    });
  }

  // Hozir eng kuchli to'plam (javob shuni kesishi kerak).
  function bestCards(trick) {
    const p = trick.plays.find((x) => x.seat === trick.best_seat);
    return p && p.cards;
  }

  // Ustun shakli: «a» — kesgan karta o'ngga-pastga siljib yotadi, «b» — ko'p qavatda pastga ketma-ket.
  // Ikkalasida ham tagidagi kartaning raqami va masti ochiq qoladi. Qaysi biri yirikroq sig'sa o'sha olinadi.
  // Qavat soni o'yinchilar soniga qarab oldindan hisoblanadi: qo'l davomida kartalar o'lchami sakramaydi.
  function buraFit(n, layers, combo) {
    const { tw, th } = KXV.V;
    const m = Math.max(1, layers) - 1;
    const [a, b] = [["a", 0.38, 0.17], ["b", 0.15, 0.41]].map(([k, dx, dy]) => ({
      k, dx, dy, ...place(tw * (n * (1 + m * dx) + (n - 1) * 0.1) + th * 0.08 + 10, th * (1 + m * dy) + tw * 0.08 + 8 + (combo ? 52 : 0)),
    }));
    const o = b.s > a.s + 0.03 ? b : a;
    const w = Math.round(tw * o.s), h = Math.round(th * o.s);
    return { k: o.k, css: `--tw:${w}px;--th:${h}px;--dx:${Math.round(w * o.dx)}px;--dy:${Math.round(h * o.dy)}px;--ox:${o.ox}px;--oy:${o.oy}px` };
  }

  // Yurish markazda, har karta alohida ustun: kesgan karta aynan o'zi kesgan kartaning ustiga tushadi,
  // yopgan (kesolmagan) javob tagiga kiradi va xiraroq turadi. Eng ustki qavat — hozir olayotgan o'yinchi.
  function buraStack(tbl, trick, trumpSuit, kind) {
    const [lead, ...rest] = trick.plays;
    let best = lead.cards;
    const over = [], under = [];
    for (const p of rest) {
      const cut = cutOrder(p.cards, best, trumpSuit);
      if (cut) { best = cut; over.push(p); p._c = cut; } else { under.push(p); p._c = p.cards; }
    }
    lead._c = lead.cards;
    const m = trick.plays.length, u = under.length;
    const id = (lead.cards || []).join("");
    const level = (p) => (p === lead ? u : over.includes(p) ? u + 1 + over.indexOf(p) : u - 1 - under.indexOf(p));
    const lay = trick.plays.map((p) => {
      const k = level(p);
      const type = k < u ? "under" : k === m - 1 ? "win" : "beaten";
      const cards = Array.from({ length: p.count }, (_, c) => {
        const st = `--c:${c};--k:${k};z-index:${2 * k + 1}`;
        if (!p._c) return backCard(`x${id}:${p.seat}:${c}`, type, st);
        // Yopiq tashlashda o'zim yopgan karta ham orqasi bilan yotadi: raqiblar ko'radigan stol bilan bir xil.
        return tbl.closed_discards && type === "under" ? backCard(p._c[c], type, st) : tableCard(p._c[c], type, st);
      }).join("");
      const by = tbl.players > 2 ? `<span class="by" data-key="by${p.seat}" style="--k:${k};z-index:${2 * k + 2};${tbl.seats[p.seat] && tbl.seats[p.seat].bot ? "" : faceColor(tbl.seats[p.seat] && tbl.seats[p.seat].name)}">${faceInner(tbl.seats[p.seat])}</span>` : "";
      return `<div class="lay ${type}${k > u ? " cut" : ""}" data-key="l${p.seat}" data-seat-of="${p.seat}" title="${esc(seatName(tbl, p.seat))}">${cards}${by}</div>`;
    });
    return `<div class="stack k-${kind}" data-key="st:${id}:${lead.seat}" style="--n:${lead.count};--m:${m}">${lay.join("")}</div>`;
  }

  // Bura: tanlangan kartalar bilan hozir yurish mumkinmi.
  function buraReady(tbl) {
    const b = buraView(tbl);
    if (!b || !isMyTurn(tbl) || b.deal.finished || !S.sel.length) return false;
    const trick = b.deal.trick;
    if (!trick) return (S.sel.length <= 4 && S.sel.every((c) => suit(c) === suit(S.sel[0]))) || sameSet(S.sel, comboCards(b.deal.hand, suit(b.deal.trump_card)));
    return S.sel.length === trick.plays[0].count;
  }

  // Navbatni kutayotganda oldindan tanlangan kartalar: yurish menga o'tganda to'g'ri kelmaydigani tushib qoladi.
  // Aks holda yurish tugmasi chiqmay, ortiqcha kartani qo'lda bekor qilishga to'g'ri kelardi.
  function playableSel(tbl) {
    const b = buraView(tbl);
    if (b) {
      const trick = b.deal.trick;
      return (trick ? S.sel.length <= trick.plays[0].count : buraReady(tbl)) ? S.sel : [];
    }
    const o = durakOptions(tbl, durakView(tbl));
    if (o.lead) return o.canAttack(S.sel) ? S.sel : [];
    if (o.fits) return S.sel.filter(o.fits).slice(0, Math.max(0, o.room));
    if (o.open) return (S.sel.length === 1 && o.canBeat(S.sel[0])) || (o.canTransfer && o.canTransfer(S.sel)) ? S.sel : [];
    return S.sel;
  }

  function dealSummary(tbl, g) {
    const r = g.last_deal;
    const teams = g.deal.teams && r.points.length === 4;
    const row = (i) => (r.points[i] == null || !tbl.seats[i]) ? "" : `<div class="st ${i === tbl.you ? "self" : ""}">${face(tbl.seats[i], "xs")}
      <div class="grow">${esc(seatName(tbl, i))}</div><b class="p">${r.points[i]}</b>
      <span class="badge ${r.penalties_added[i] ? "red" : "green"}">+${r.penalties_added[i] || 0}</span></div>`;
    // Sheriklikda har juft birga, umumiy ochkosi bilan.
    const body = teams
      ? [0, 1].map((k) => `<div class="tm">${row(k)}${row(k + 2)}<div class="sum">${(r.points[k] || 0) + (r.points[k + 2] || 0)}</div></div>`).join("")
      : r.points.map((_, i) => row(i)).join("");
    return `<div class="panel dealsum" data-key="ds${g.deal_no}"><div class="dh"><span></span><small>${esc(t("points").toLowerCase())}</small><small>${esc(t("penalty").toLowerCase())}</small></div><div class="standings">${body}</div></div>`;
  }

  // ---------- Durak ----------
  function nextActive(v, seat) {
    const n = v.out.length;
    let s = (seat + 1) % n;
    while (v.out[s] && s !== seat) s = (s + 1) % n;
    return s;
  }

  const throwsIn = (v, seat) => !v.throwers || v.throwers.includes(seat);

  function durakOptions(tbl, v) {
    const you = tbl.you;
    const o = { role: "none" };
    if (you == null || v.finished || v.out[you] || tbl.stage !== "playing" || tbl._hold || tbl._deal) return o;
    const empty = v.table.length === 0;
    const allBeaten = v.table.every((p) => p.defense);
    const trumpSuit = suit(v.trump_card);
    const onTable = new Set(v.table.flatMap((p) => [p.attack, p.defense].filter(Boolean).map(rank)));
    if (you === v.defender) {
      o.role = "defend";
      if (empty || v.taking) return o;
      const open = v.table.filter((p) => !p.defense).map((p) => p.attack);
      o.open = open;
      o.canBeat = (c) => open.some((a) => durakBeats(c, a, trumpSuit));
      o.targetsFor = (c) => open.filter((a) => durakBeats(c, a, trumpSuit));
      o.canTake = !allBeaten;
      const noDefence = v.table.every((p) => !p.defense);
      if (v.passing && noDefence) {
        const r = rank(v.table[0].attack);
        const to = nextActive(v, you);
        o.transferRank = r;
        o.canTransfer = (sel) => sel.length > 0 && sel.every((c) => rank(c) === r)
          && v.table.length + sel.length <= v.cap && v.hand_counts[to] >= v.table.length + sel.length;
      }
      return o;
    }
    // Himoyachiga faqat ikki yonidagi tashlaydi: to'rt kishida qarshisidagi kutadi.
    if (empty ? you !== v.attacker : !throwsIn(v, you)) { o.role = "idle"; return o; }
    o.role = "attack";
    if (empty) {
      o.lead = true;
      o.canAttack = (sel) => sel.length > 0 && sel.every((c) => rank(c) === rank(sel[0])) && sel.length <= v.limit;
      return o;
    }
    o.room = v.limit - v.table.length;
    o.fits = (c) => onTable.has(rank(c));
    o.canAttack = (sel) => sel.length > 0 && sel.every(o.fits) && sel.length <= o.room;
    o.canDone = (v.taking || allBeaten) && !v.done[you] && v.hand.length > 0;
    return o;
  }

  // Juftlar bir, ikki yoki uch qatorda: qaysi joylashuvda karta yirikroq bo'lsa o'sha.
  function durakFit(n, tag) {
    const { tw, th } = KXV.V;
    const size = n <= 3 ? 3 : n <= 4 ? 4 : 6; // o'lcham har kartada sakramasin
    let top = null;
    for (let r = 1; r <= 3; r++) {
      const cols = Math.ceil(size / r);
      const f = place(tw * (cols * 1.3 + (cols - 1) * 0.16) + 8, th * (r * 1.22 + (r - 1) * 0.08) + 8 + (tag ? 52 : 0));
      if (!top || f.s > top.s + 0.04) top = { ...f, cols };
    }
    return { cols: Math.min(n, top.cols), css: `--tw:${Math.round(tw * top.s)}px;--th:${Math.round(th * top.s)}px;--ox:${top.ox}px;--oy:${top.oy}px` };
  }

  // Qayta ko'rsatilgan qo'l ustidagi belgi: olgan o'yinchining yuzi (Durakda hech kim olmasa «Bito»).
  const peekTag = (tbl, seat) => `<div class="combo peek">${seat == null ? "" : face(tbl.seats[seat], "xs")}<span>${esc(t(seat == null ? "d_bito" : seat === tbl.you ? "you_took" : "took"))}</span></div>`;
  // Bu imkoniyat borligini birinchi o'yinlarda, bo'sh stolda bir necha marta aytamiz.
  const peekTip = (tbl) => { const n = store.get("games") || 0; return n > 0 && n < 6 && !store.get("peeked") && !!lastHand(tbl); };

  function durakScreen(tbl) {
    const v = durakView(tbl);
    if (!v) return splash();
    const trumpSuit = suit(v.trump_card);
    const you = tbl.you;
    const o = durakOptions(tbl, v);
    const hand = sortHand(v.hand, trumpSuit, durakRank);

    const role = (i) => (v.finished || v.out[i] ? "" : i === v.defender ? (v.taking ? "take" : "def") : v.done[i] ? "done" : i === v.attacker ? "atk" : "");
    const meta = (i) => ({ out: v.out[i], role: role(i), count: true });

    // Himoyada bitta karta tanlangan bo'lsa, u yopa oladigan stol kartalari belgilanadi.
    let targets = [];
    if (o.role === "defend" && o.targetsFor && S.sel.length === 1) targets = o.targetsFor(S.sel[0]);
    let board = "", felt = "";
    const again = S.peek ? lastHand(tbl) : null;
    const pairs = again || v.table, n = pairs.length;
    if (n) {
      const f = durakFit(n, !!again), rows = Math.ceil(n / f.cols);
      felt = f.css;
      board = `${again ? peekTag(tbl, v.last_taker) : ""}<div class="board" style="--rows:${rows}">${pairs.map((p, i) => {
        const isT = targets.includes(p.attack);
        const row = Math.floor(i / f.cols), inRow = Math.min(f.cols, n - row * f.cols);
        return `<div class="pair ${isT ? "target" : ""}" data-key="p:${p.attack}" data-attack="${p.attack}" ${isT ? `data-act="target" data-v="${p.attack}"` : ""} style="--c:${i % f.cols - (inRow - 1) / 2};--w:${row - (rows - 1) / 2}">
          ${tableCard(p.attack, p.defense ? "a beaten" : "a")}${p.defense ? tableCard(p.defense, "d") : ""}</div>`;
      }).join("")}</div>`;
    }

    // Asosiy tugma bitta («Olaman» yoki «Bito»). Hujum, qo'shish va yopish karta tanlab stolga suriladi,
    // stol bosiladi yoki kichik tugma bosiladi.
    let hint = "", chip = "", main = "", dim = null;
    const pc = (cls, act, label) => S.busy ? "" : `<button class="pchip ${cls}" data-act="${act}">${esc(label)}</button>`;
    const cnt = S.sel.length > 1 ? ` · ${S.sel.length}` : "";
    if (o.role === "attack") {
      if (o.lead) {
        hint = t(peekTip(tbl) ? "peek_hint" : "d_attack_hint");
        dim = S.sel.length ? (c) => rank(c) !== rank(S.sel[0]) : null;
        if (o.canAttack(S.sel)) chip = pc("gold", "d-attack", t("d_attack") + cnt);
      } else {
        hint = o.room > 0 && v.hand.some(o.fits) ? t("d_throw_hint") : "";
        dim = (c) => !o.fits(c) || o.room <= 0;
        if (o.room > 0 && o.canAttack(S.sel)) chip = pc("gold", "d-attack", t("d_throw") + cnt);
        if (o.canDone && !S.busy) main = `<button class="btn green big" data-act="d-done">${esc(t(v.taking ? "d_enough" : "d_bito"))}</button>`;
      }
    } else if (o.role === "defend" && o.open) {
      const some = v.hand.some(o.canBeat);
      hint = targets.length > 1 ? t("d_pick_target") : some || o.transferRank ? t("d_defend_hint") : t("d_cant_beat");
      dim = (c) => !o.canBeat(c) && !(o.transferRank && rank(c) === o.transferRank);
      // Shu qiymatdagi kozir ikkalasiga ham yaraydi: o'yinchi o'zi tanlaydi.
      const pass = !!o.canTransfer && o.canTransfer(S.sel), one = S.sel.length === 1 && targets.length === 1;
      // Karta tanlanmagan bo'lsa ham «Urish» ko'rinib turadi: yolg'iz «Olaman» «urib bo'lmaydi» degandek tuyulardi.
      if (one || (some && !S.sel.length)) chip = pc(pass ? "green two" : "green", "d-beat", t("d_beat"));
      if (pass) chip += pc(one ? "dark two" : "dark", "d-transfer", t("d_transfer"));
      // Hammasini yopib bo'ladigan bo'lsa «Olaman» ko'zga tashlanmaydi: asosiy yo'l kartani urish.
      const can = o.open.every((a) => v.hand.some((c) => durakBeats(c, a, trumpSuit)));
      if (o.canTake && !S.busy) main = `<button class="btn ${can ? "ghost" : "red"} big" data-act="d-take">${esc(t("d_take"))}</button>`;
    }

    if (!main) S.mainAt = 0; else if (!S.mainAt) S.mainAt = Date.now();
    const tip = tutor(tbl) && (!chip || !S.sel.length) ? hand.find((c) => !S.sel.includes(c) && !(dim && dim(c))) : null;
    const myRole = you == null ? "" : role(you);
    const myTurn = isMyTurn(tbl);
    S.dimFn = o.lead ? null : dim;
    S.oopsMsg = o.role === "defend" ? t("oops_beat") : o.lead ? t("oops_lead") : t("oops_throw");
    return tableFrame(tbl, {
      trump: v.trump_card, stock: v.stock, counts: v.hand_counts, meta, felt, board, chip, main,
      tip,
      lineText: t("limit", { n: v.limit }) + (v.passing ? " · " + t("passing") : ""),
      status: statusPill(tbl), hint: myTurn ? hint : "",
      me: meBar(tbl, v.out[you] ? `<div class="r"><b class="w">${esc(t("out"))}</b></div>` : `<div class="r big"><b>${v.hand.length}</b><small>${esc(t("cards_n"))}</small></div>${myRole === "def" || myRole === "atk" ? `<div class="r"><small>${esc(t(myRole === "def" ? "role_defend" : "role_attack"))}</small></div>` : ""}`, roleMark(myRole)),
      hand: handHtml(hand, { trump: trumpSuit, dim: myTurn ? dim : null, wait: !myTurn, tip }),
    });
  }

  // ---------- stoldagi suhbat va otiladigan narsalar ----------
  function sayChat(text) {
    const tbl = S.table;
    if (!tbl) return;
    // Server soniyasiga bitta xabar oladi: tez bosilgani jim o'tkazib yuboriladi.
    if (Date.now() - (S.saidAt || 0) < 1100) { haptic("light"); return; }
    S.saidAt = Date.now();
    send({ type: "chat", code: tbl.code, text });
    S.chatOpen = false;
    render();
  }
  const THROWS = ["rose", "kiss", "tea", "crown", "tomato", "egg"];
  function onChat(m) {
    if (!S.table || S.table.code !== m.code || S.chatOff) return;
    const thrown = /^t:(\w+):(\d)$/.exec(m.text);
    if (thrown) { throwAt(m.seat, thrown[1], +thrown[2]); return; }
    bubble(m.seat, /^p:\d$/.test(m.text) ? t("p" + m.text.slice(2)) : m.text);
  }
  function bubble(seat, text, quiet) {
    S.bubbles[seat] = { text, until: Date.now() + 4200 };
    if (!quiet) haptic("light");
    sfx("chat");
    render();
    setTimeout(() => { const b = S.bubbles[seat]; if (b && b.until <= Date.now()) { delete S.bubbles[seat]; render(); } }, 4300);
  }
  const seatFace = (i) => $app.querySelector(`.game [data-seat="${i}"] .ava`);
  function throwAt(from, item, to) {
    const a = seatFace(from), b = seatFace(to);
    if (!a || !b || !window.FX || !ART.prop(item)) return;
    FX.throwItem(item, a, b, () => { if (S.table && to === S.table.you) haptic("medium"); });
    // Bot ham javob beradi: pomidorga jahli chiqadi, gulga xursand bo'ladi.
    const tbl = S.table, s = tbl.seats[to];
    if (!s || !s.bot || from !== tbl.you) return;
    const nice = ["rose", "kiss", "tea", "crown"].includes(item), r = Math.random();
    setTimeout(() => {
      if (S.table !== tbl && (!S.table || S.table.code !== tbl.code)) return;
      if (r < 0.4) { const x = nice ? (r < 0.2 ? "rose" : "tea") : item; const p = seatFace(to), q = seatFace(from); if (p && q) FX.throwItem(x, p, q, () => haptic("medium")); }
      else bubble(to, nice ? ["😍", "🥰", t("p3")][Math.floor(r * 10) % 3] : ["😡", "😱", "🙈"][Math.floor(r * 10) % 3], true);
    }, 1500 + r * 900);
  }
  const withAi = (tbl) => tbl.seats.some((s) => s && s.ai);
  // Bot jonliroq: boshida salomlashadi, yirik qo'lni olsa yoki boy bersa ba'zan his-tuyg'usini ko'rsatadi.
  function botMood(prev, tbl) {
    if (!(tbl.mode === "bot" || withAi(tbl)) || S.chatOff || document.hidden) return;
    const bots = tbl.seats.map((s, i) => (s && s.bot ? i : -1)).filter((i) => i >= 0);
    if (!bots.length) return;
    const pick = bots[Math.floor(Math.random() * bots.length)];
    const say = (seat, text, ms) => {
      if (Date.now() - (S.moodAt || 0) < 9000) return;
      S.moodAt = Date.now();
      setTimeout(() => { if (S.table && S.table.code === tbl.code && S.table.stage === "playing") bubble(seat, text, true); }, ms);
    };
    if (!prev && tbl.stage === "playing") { S.moodAt = 0; say(pick, t("p7"), 1600); return; }
    if (tbl._won == null || Math.random() > 0.22) return;
    const trick = prev && buraView(prev) && buraView(prev).deal.trick;
    const pts = trick ? trick.plays.reduce((n, p) => n + (p.cards || []).reduce((k, c) => k + ({ A: 11, 10: 10, K: 4, Q: 3, J: 2 }[rank(c)] || 0), 0), 0) : 12;
    if (pts < 12) return;
    const won = bots.includes(tbl._won);
    say(won ? tbl._won : pick, won ? ["😎", "😄", "💪"][pts % 3] : ["😮", "😢", "🤔"][pts % 3], 500);
  }
  const onlyEmoji = (s) => !/[\p{L}\p{N}]/u.test(s) && [...s].length <= 4;
  function bubbles(tbl, opps, pos) {
    if (S.chatOff) return "";
    const now = Date.now();
    return Object.entries(S.bubbles).filter(([, b]) => b.until > now).map(([seat, b]) => {
      const i = Number(seat);
      const where = i === tbl.you ? "me" : pos[opps.indexOf(i)] || "top";
      return `<div class="bubble at-${where} ${onlyEmoji(b.text) ? "emo" : ""}" data-key="bb${i}${esc(b.text)}">${esc(b.text)}</div>`;
    }).join("");
  }
  const EMOJI = ["😀", "😎", "😮", "😢", "😡", "👍", "👏", "🔥"];
  function chatPanel() {
    return `<div class="chatp panel">
      ${MULTI ? `<div class="inline"><b class="grow">${mt("chat")}</b><button class="rbtn" data-act="chat-open" aria-label="${esc(t("close"))}">${ART.icon("close")}</button></div>` : ""}
      <div class="emo">${EMOJI.map((e) => `<button data-act="chat-say" data-v="${e}">${e}</button>`).join("")}</div>
      <div class="phr">${Array.from({ length: 8 }, (_, i) => `<button data-act="chat-say" data-v="p:${i}">${esc(t("p" + i))}</button>`).join("")}</div>
      <div class="inline"><input class="code-input small-input" data-chat-input maxlength="100" placeholder="${esc(t("chat_ph"))}" autocomplete="off">
        <button class="btn slim gold" data-act="chat-send" aria-label="${esc(t("send"))}">${I("send")}</button></div></div>`;
  }

  // ---------- do'kon ----------
  const itemName = (id) => t("it_" + String(id).replace(/[:-]/g, "_"));
  function shopScreen() {
    const p = S.profile, kind = S.shopTab;
    const mid = `<div class="mid"><div class="tabs">${["table", "back"].map((k) => `<button class="${kind === k ? "on" : ""}" data-act="shop-tab" data-v="${k}">${esc(t(k === "table" ? "tab_tables" : "tab_backs"))}</button>`).join("")}</div></div>`;
    if (!S.shop || !p) return `<div class="page">${head("", { mid })}${spin()}</div>`;
    const eq = kind === "table" ? p.table : p.back;
    const items = S.shop.filter((x) => x.kind === kind);
    const cur = items.find((x) => x.id === S.tryOn[kind]) || items.find((x) => x.id === eq) || items[0];
    // Chapda tanlangan bezak haqiqiy stoldagidek: stol yuzasi, karta orqasi va yuzi birga.
    const table = kind === "table" ? cur.id : p.table, back = kind === "back" ? cur.id : p.back;
    const bg = `style="background-image:${ART.backUrl(skinId(back))},${ART.backThumb(skinId(back))}"`;
    const deck = kind === "back" ? `<i class="card back" ${bg}></i>`.repeat(4) : `<i class="card back" ${bg}></i>`.repeat(2) + ["KS", "AH"].map((c) => `<i class="card${noImg(c)}">${cardImg(c)}</i>`).join("");
    // Sotilmaydigan bezak qayerdan olinadi: amal, belgi va izoh.
    const step = ((S.friends && S.friends.steps) || []).find((x) => x.item === cur.id);
    const from = { "back:tun": ["daily", "gift", t("how_daily")], "back:toj": ["battle", "swords", t("how_battle")] }[cur.id] || ["friends", "friends", t("how_friends", { n: step ? step.n : 20 })];
    const btn = cur.id === eq ? `<span class="btn ghost">${I("check")}${esc(t("equipped"))}</span>`
      : cur.owned ? `<button class="btn green" data-act="equip" data-v="${cur.id}">${esc(t("equip"))}</button>`
      : cur.price ? `<button class="btn gold" data-act="buy" data-v="${cur.id}"><i class="coin"></i>${fmt(cur.price)}</button>`
      : `<button class="btn" data-act="${from[0]}">${Big(from[1])}${esc(t("reward_only"))}</button>`;
    const how = cur.owned || cur.price ? "" : from[2];
    const grid = items.map((x) => `<button class="sitem ${x === cur ? "on" : ""}" data-key="i${x.id}" data-act="try" data-v="${x.id}">
        <i class="pv" style="background-image:${kind === "table" ? ART.tableThumb(skinId(x.id)) : ART.backThumb(skinId(x.id))}"></i>${esc(itemName(x.id))}
        ${x.id === eq ? `<span class="eq">${ART.icon("check")}</span>` : ""}${x.owned ? "" : x.price ? coinShort(x.price, x.price > balance() ? "poor" : "") : `<span class="own">${esc(t("reward_only"))}</span>`}</button>`).join("");
    return `<div class="page">${head("", { mid })}<div class="cols">
      <div class="try" style="background-image:${ART.tableUrl(skinId(table))},${ART.tableThumb(skinId(table))}"><div class="deck">${deck}</div>
        <div class="bar2"><h3>${esc(itemName(cur.id))}${how ? `<small>${esc(how)}</small>` : ""}</h3>${btn}</div></div>
      <div class="panel col"><div class="scroll"><div class="sgrid ${kind === "back" ? "backs" : ""}">${grid}</div></div></div></div></div>`;
  }

  // ---------- oynalar ----------
  // kind -> { cls: kenglik, html, lock: tashqarisi bosilsa yopilmaydi, x: false — yopish belgisi yo'q }
  function sheet(m) {
    if (m.kind === "yx-name") return { lock:true, x:S.yandexNamed !== true ? false : undefined, html:`<h2>${esc(yxt("name"))}</h2><div class="body"><p>${esc(yxt("hint"))}</p><input type="text" autocomplete="nickname" maxlength="24" data-bind="yx_name" aria-label="${esc(yxt("name"))}" value="${esc(S.form.yx_name || "")}"><button class="btn gold" data-act="yx-name-save" ${S.yandexNameBusy ? "disabled" : ""}>${esc(yxt(S.yandexNameBusy ? "wait" : "save"))}</button></div>` };
    if (m.kind === "yx-conflict") return { lock:true,x:false,html:`<h2>${esc(yxt("conflict"))}</h2><div class="body"><p>${esc(yxt("conflictHint"))}</p><div class="btns"><button class="btn gold" data-act="yx-use-saved">${esc(yxt("load"))}</button><button class="btn" data-act="yx-keep-guest">${esc(yxt("cancel"))}</button></div></div>` };

    switch (m.kind) {
      case "orientation": return { lock: true, x: false, html: `<h2>${mt("orientation")}</h2><p>${mt("orientationHint")}</p>${orientationOptions()}` };
      case "setup": return { html: setupSheet() };
      case "code": return { cls: "small", html: codeSheet() };
      case "settings": return { html: settingsSheet() };
      case "rules": return { cls: "wide", html: rulesSheet(m) };
      case "leave": return { cls: "small", x: false, html: menuSheet() };
      case "result": return { cls: "wide res " + (S.table ? outcome(S.table) : ""), lock: true, x: false, html: resultSheet() };
      case "mustjoin": return { lock: true, x: false, html: mustJoinSheet(m) };
      case "wallet": return { cls: "wide", html: walletSheet() };
      case "calendar": return { cls: "wide", html: calendarSheet() };
      case "tournew": return { cls: "wide", html: tourCreateSheet() };
      case "tourmatch": return { html: tourMatchSheet(m) };
      case "ask": return { cls: "small", x: false, html: askSheet(m) };
      case "player": return { cls: "pcardv", back: "clear", html: playerSheet(m) };
      case "profile": return { cls: "pcardv", html: profileSheet() };
      case "hello": return { x: false, lock: true, html: helloSheet() };
      case "region": return { cls: "wide", x: false, html: regionSheet() };
      case "info": return { cls: m.wide ? "wide" : "", html: `<h2>${esc(m.title)}</h2><div class="body"><div class="txt">${esc(m.text)}</div></div>` };
      default: return { html: "" };
    }
  }
  function renderModal() {
    const m = YANDEX && S.live && S.yandexNamed === false ? { kind:"yx-name" } : gateOn() ? Object.assign({ kind: "mustjoin" }, S.gate) : MULTI && S.me && !S.table && !KXMulti.orientation() ? { kind: "orientation" } : S.modal;
    if (!m) { KXD.update($modal, "", ""); return; }
    const o = sheet(m);
    const x = o.x === false ? "" : `<button class="rbtn x" data-act="close" aria-label="${esc(t("close"))}">${ART.icon("close")}</button>`;
    const fresh = KXD.update($modal, `<div class="backdrop ${o.back || ""}" ${o.lock ? "" : `data-act="backdrop"`}><div class="sheet ${o.cls || ""}" role="dialog" aria-modal="true">${x}${o.html}</div></div>`, m.kind) === 2;
    if (fresh && (m.kind === "yx-name" || m.kind === "code" || (m.kind === "ask" && m.input))) {
      const inp = $modal.querySelector("input");
      setTimeout(() => inp && inp.focus(), 60);
    }
  }
  // Ha/yo'q savoli (yoki bitta son so'rash) ilovaning o'z oynasida; javobdan keyin oldingi oynaga qaytadi.
  function ask(o, fn) {
    S.modal = Object.assign({ kind: "ask", prev: S.modal, fn }, o);
    if (o.input) S.form.ask = o.input.value || "";
    render();
  }
  function askSheet(m) {
    return `${m.art ? `<i class="art">${m.art}</i>` : ""}<h2>${esc(m.title)}</h2>${m.html ? `<div class="center">${m.html}</div>` : ""}
      ${m.input ? input("ask", m.input.hint || "", "number") : ""}
      <div class="btns"><button class="btn ghost" data-act="ask-no">${esc(t("back"))}</button><button class="btn ${m.cls || "gold"}" data-act="ask-yes">${esc(m.yes)}</button></div>`;
  }

  function langSwitch() {
    return `<div class="tabs" role="group">${LANGS.map((l) => `<button class="${l === lang ? "on" : ""}" data-act="lang" data-v="${l}">${{ uz: "O‘zbek", ru: "Русский", en: "English" }[l]}</button>`).join("")}</div>`;
  }
  function settingsSheet() {
    const f = S.friends;
    return `<h2>${esc(t("settings"))}</h2><div class="body">${langSwitch()}
      ${toggle("sound", soundOn, t("sound"), "", "sound")}${toggle("chat", !S.chatOff, t("chat"), "", "chat-off")}
      ${f ? toggle("calls", f.calls, t("fr_calls_on"), "", "calls") : ""}${MULTI ? `<div class="kx-settings-orientation"><h3>${mt("orientation")}</h3>${orientationOptions()}</div>` : ""}</div>
      <div class="btns"><button class="btn" data-act="rules">${I("rules")}${esc(t("rules"))}</button><button class="btn" data-act="code">${I("key")}${esc(t("join_code"))}</button></div>`;
  }

  function seg(name, values, current, label, off, actName) {
    return `<div class="tabs" role="group">${values.map((v) => `<button class="${String(v) === String(current) ? "on" : ""}" data-act="${actName || "opt"}" data-k="${name}" data-v="${v}" ${off && off(v) ? "disabled" : ""}>${esc(label ? label(v) : v)}</button>`).join("")}</div>`;
  }
  function toggle(name, on, title, hint, actName) {
    return `<button class="toggle ${on ? "on" : ""}" data-act="${actName || "opt"}" data-k="${name}" data-v="${on ? "0" : "1"}" role="switch" aria-checked="${!!on}">
      <span class="grow"><b>${esc(title)}</b>${hint ? `<small>${esc(hint)}</small>` : ""}</span><span class="knob"></span></button>`;
  }

  // Bot bilan o'yin sozlamasi: saqlanadi, keyingi safar bir bosishda shu bilan boshlanadi.
  function setupSheet() {
    return `<h2>${esc(t("m_bot"))} · ${esc(gameName(S.game))}</h2><div class="body">${playerCards()}${limitRow()}${gameOpts()}</div>
      <button class="btn green big" data-act="${MULTI ? "start-bot" : "play-bot"}">${I("play")}${esc(t("play"))}</button>`;
  }

  function codeSheet() {
    return `<h2><label for="code">${esc(t("enter_code"))}</label></h2>
      <input id="code" class="code-input" maxlength="400" autocomplete="off" autocapitalize="characters" spellcheck="false" inputmode="text" placeholder="AB23CD">
      <button class="btn gold big" data-act="code-join">${esc(t("join"))}</button>`;
  }

  function menuSheet() {
    const online = S.table && S.table.mode !== "bot";
    return `<h2>${esc(t("pause_title"))}</h2>${S.tableLine ? `<div class="muted small center">${esc(S.tableLine)}</div>` : ""}
      <button class="btn green" data-act="close">${I("play")}${esc(t("resume"))}</button>
      <div class="btns"><button class="btn ghost" data-act="rules">${I("rules")}${esc(t("rules"))}</button>
        <button class="btn ghost" data-act="sound">${I(soundOn ? "sound" : "mute")}${esc(t("sound"))}</button></div>
      ${S.table && S.table.voice && V ? toggle("voice-hear", !store.get("voiceOff"), t("vo_hear"), "", "voice-hear") : ""}
      <button class="btn ghost red-t" data-act="leave-yes">${I("close")}${esc(t(S.hold ? "to_wait" : "to_menu"))}</button>${online ? `<div class="small muted center">${esc(t("leave_note"))}</div>` : ""}`;
  }

  function mustJoinSheet(m) {
    if (m.start) {
      return `<h2>${esc(t("must_start_title"))}</h2><div class="center">${esc(t("must_start_text"))}</div>
      ${m.no ? `<div class="small center gwarn">${esc(t("must_start_no"))}</div>` : ""}
      <button class="btn green big shine" data-act="must-start" ${m.busy ? "disabled" : ""}>${I("play")}${esc(m.busy ? t("must_join_busy") : t("must_start_btn"))}</button>
      ${m.no ? `<button class="btn gold big" data-act="must-recheck" ${m.busy ? "disabled" : ""}>${esc(t("must_start_check"))}</button>` : ""}`;
    }
    return `<h2>${esc(t("must_join_title"))}</h2><div class="body">${m.channels.map((x) => `<div class="row">${Big(x.kind === "channel" ? "bolt" : "friends")}
        <b class="grow cut2">${esc(x.title)}</b><button class="btn slim green" data-act="task-open" data-v="" data-k="${esc(x.link)}">${esc(t("join_group"))}</button></div>`).join("")}</div>
      ${m.no ? `<div class="small center gwarn">${esc(t(m.unseen ? "must_join_unseen" : "must_join_no"))}</div>` : ""}
      <button class="btn gold big" data-act="must-recheck" ${m.busy ? "disabled" : ""}>${esc(t(m.busy ? "must_join_busy" : "must_join_check"))}</button>`;
  }

  // Yangi kelgan odam: kim chaqirgani, sovg'a va qaysi o'yin. Tanlasa bot bilan birinchi o'yin boshlanadi.
  function helloSheet() {
    const r = S.ref;
    const g = (id, cards, cls) => `<button class="mode ${cls}" data-act="hello-pick" data-v="${id}"><span class="fan">${cards.map((c) => miniCard(c)).join("")}</span><b>${esc(gameName(id))}</b><small>${esc(t("hello_" + id))}</small></button>`;
    return `${r ? `<div class="center" style="display:grid;justify-items:center;gap:5px">${face(r.from, "lg-a")}<h2>${esc(t("hello_ref", { name: r.from.name }))}</h2><div class="small">${refText(r)}</div></div>`
      : `<h2>${esc(t("hello_title", { name: S.me.name }))}</h2><div class="center small">${esc(t("hello_gift"))} ${coin(balance())}</div>`}
      <div class="pick">${g("bura", ["AS", "10S", "KS"], "m-bot")}${g("durak", ["6H", "7D", "AC"], "m-fr")}</div>`;
  }

  // ---------- kunlik sovg'a ----------
  function calendarSheet() {
    const w = S.wallet;
    if (!w || !w.calendar) return `<h2>${esc(t("calendar"))}</h2>${spin()}`;
    const done = w.daily_ready ? w.daily_day - 1 : w.daily_day - 1 || 30; // olingan kunlar
    const cur = w.daily_ready ? w.daily_day : done;
    const start = Math.min(Math.floor((cur - 1) / 7) * 7, 23);
    const days = w.calendar.slice(start, start + 7).map((n, i) => {
      const d = start + i + 1, big = d % 7 === 0 || d === 30;
      const st = d <= done ? "got" : d === cur && w.daily_ready ? "now" : "";
      const pic = d === 30 ? `<i class="bk" style="background-image:${ART.backThumb("tun")}"></i>` : big ? ART.big("gift") : `<i class="coin"></i>`;
      return `<div class="wday ${st} ${big ? "big" : ""}"><span>${esc(t("day_n", { n: d }))}</span><span class="pic">${pic}</span><b>${short(n * (goldLeft() ? 2 : 1))}</b></div>`;
    }).join("");
    return `<h2>${esc(t("calendar"))}${goldLeft() ? `<span class="x2">×2</span>` : ""}</h2><div class="week">${days}</div>${bar(done / 30, `${done}/30`, "gold")}
      ${w.daily_ready ? `<button class="btn green big shine" data-act="daily-claim">${esc(t("claim"))} · <i class="coin"></i>+${fmt(w.daily_amount)}</button>`
        : `<div class="center muted">${esc(t("claimed_today", { time: dailyLeft() }))}</div>`}`;
  }

  // ---------- hamyon ----------
  function walletSheet() {
    const w = S.wallet, h = S.history;
    const rows = !h ? spin() : !h.length ? `<div class="empty">${esc(t("no_history"))}</div>`
      : h.map((e) => `<div class="st"><span class="grow cut">${esc(t("h_" + e.kind))}</span><span class="delta ${e.amount > 0 ? "up" : "down"}">${coin(e.amount, "", true)}</span></div>`).join("");
    return `<h2>${esc(t("wallet"))}</h2><div class="two"><div style="justify-content:center"><div class="center bigbal">${w ? coin(w.balance) : "—"}</div>
        ${w && w.daily_ready ? `<button class="btn green" data-act="daily">${Big("gift")}+${fmt(w.daily_amount)}</button>` : ""}
        <button class="btn gold" data-act="tasks">${Big("tasks")}${esc(t("get_coins"))}</button>
        <button class="btn" data-act="friends">${Big("friends")}${esc(t("fr_invite"))}</button></div>
      <div><div class="sec">${esc(t("history"))}</div><div class="body"><div class="standings">${rows}</div></div></div></div>
      <div class="muted small center">${esc(t("coins_note"))}</div>`;
  }

  // ---------- qoidalar: rasm va bitta gap ----------
  function mini(cards, marks) {
    const w = 41, step = cards.length > 3 ? 21 : 27;
    return `<span class="mini" style="width:${w + step * (cards.length - 1) + 4}px">${cards.map((c, i) => { const [id, dy] = Array.isArray(c) ? c : [c, 0]; return miniCard(id, `left:${i * step}px;top:${dy}px`); }).join("")}${(marks || []).map(([i, s]) => `<em style="left:${i * step + 8}px">${s}</em>`).join("")}</span>`;
  }
  function rulesSheet(m) {
    const g = m.game || (S.table && S.table.game) || S.game;
    const r = (pic, k) => `<div class="rule">${pic}<div><b>${esc(t(k))}</b><p>${esc(t(k + "_d"))}</p></div></div>`;
    const four = g === "bura"
      ? [r(mini(["9S", "KS"]), "r_b1"), r(mini(["10H", ["AH", 9]]), "r_b2"), r(mini(["AD", "10C", "KH"], [[0, 11], [1, 10], [2, 4]]), "r_b3"), r(mini(["7C", "9C", "QC", "AC"]), "r_b4")]
      : [r(mini(["7S", "7D"]), "r_d1"), r(mini(["7S", ["JS", 9]]), "r_d2"), r(mini(["JC", "7H"]), "r_d3"), r(mini(["6D"]), "r_d4")];
    return `<div class="rules-h">${gameTabs(g, "rules-game")}</div><div class="body">${m.more ? `<div class="txt">${esc(t(g === "durak" ? "rules_durak" : "rules_bura"))}</div>`
      : `<div class="rules-g">${four.join("")}</div><button class="link center" data-act="rules-more">${esc(t("rules_more"))}</button>`}</div>`;
  }

  // ---------- o'yinchi kartochkalari ----------
  function cardBody(p, d) {
    const nums = d ? `<div class="nums"><div><b>${fmt(d.games)}</b>${esc(t("c_games"))}</div><div><b>${d.games ? Math.round((100 * d.wins) / d.games) : 0}%</b>${esc(t("c_wins"))}</div><div><b>${d.best}</b>${esc(t("c_best"))}</div></div>` : "";
    const line = d ? `${lgIcon(d.league)}${esc(t("lg_" + d.league))} ${d.rating} · ${esc(t("lvl", { n: d.level }))}` : p.bot ? esc(t(p.ai ? "ai_opp" : "bot")) : "…";
    return `<div class="top">${face(p, "lg-a")}<div class="grow"><h3 class="cut">${seatHtml(p, p.name)}</h3><small>${line}</small></div></div>${nums}`;
  }
  function playerSheet(m) {
    const s = S.table && S.table.seats[m.seat];
    if (!s) return "";
    const d = m.data;
    const duel = d && d.score && d.score[0] + d.score[1] ? `<div class="duel">${face(S.me, "xs")}<b>${d.score[0]} : ${d.score[1]}</b>${face(s, "xs")}</div>` : "";
    return `${cardBody(s, d)}${duel}${S.table.you != null && !S.chatOff ? `<div class="throws">${THROWS.map((k) => `<button data-act="throw" data-v="${k}" aria-label="${esc(t("th_" + k))}">${ART.prop(k)}</button>`).join("")}</div>` : ""}${voiceTools(m.seat)}`;
  }
  // Suhbatdosh: ovozini o'zim uchun o'chirish va so'kingani uchun shikoyat.
  function voiceTools(i) {
    const p = V && S.table.voice && V.at(i);
    if (!p) return "";
    return `<div class="btns"><button class="btn slim" data-act="vo-hush" data-v="${i}">${I(V.hushed(i) ? "sound" : "mute")}${esc(t(V.hushed(i) ? "vo_unhush" : "vo_hush"))}</button>
      <button class="btn slim red" data-act="vo-report" data-v="${i}">${esc(t("vo_report"))}</button></div>`;
  }
  function profileSheet() {
    const p = S.profile;
    const ya = !YANDEX ? "" : `<div class="body"><button class="btn" data-act="yx-name">${esc(yxt("rename"))}</button><p>${esc(yxt("benefit"))}</p>${KXY.linked() ? `<p>${esc(yxt("saved"))}</p>` : `<button class="btn gold" data-act="yx-auth" ${S.yandexAuthBusy ? "disabled" : ""}>${esc(yxt(S.yandexAuthBusy ? "wait" : "auth"))}</button>`}${KXY.hasBackup() ? `<button class="btn" data-act="yx-restore">${esc(yxt("backup"))}</button>` : ""}</div>`;
    return `${ya}${cardBody(S.me, S.card)}${p ? `${bar(xpPart(p), t("xp_of", { a: fmt(p.xp - p.level_xp), b: fmt(p.next_xp - p.level_xp), l: p.level + 1 }), "xp")}` : ""}
      <div class="btns"><button class="btn" data-act="league">${Big("league")}${esc(t("league"))}</button><button class="btn" data-act="shop">${Big("shop")}${esc(t("shop"))}</button></div>`;
  }

  // ---------- natija ----------
  // G'alaba kubogi: katta va yaltiroq (alohida rasm, stol ochilganda oldindan yuklanadi).
  const CUP = `<img class="cup" src="assets/cup.svg?v=1" alt="" draggable="false">`;
  function resultSheet() {
    const tbl = S.table;
    if (!tbl) return "";
    const end = outcome(tbl), you = tbl.you, a = S.after;
    const g = buraView(tbl), v = durakView(tbl);
    const order = places(tbl), quit = tbl.quit || [];
    const mine = order.find((x) => x[0] === you);
    const title = !mine ? t("result_title")
      : v ? t({ win: "you_not_durak", lose: "you_lost_durak", draw: "draw" }[end])
        : tbl.teams ? t(end === "win" ? "team_won" : "team_lost") : mine[1] === 1 ? t("won_title") : tbl.seats.length > 2 ? t("you_place", { n: mine[1] }) : t("lost_title");
    const art = end === "win" ? CUP : end === "share" ? ART.big("coins") : v && end === "lose" ? ART.big("jester") : ART.big("swords");
    const rows = order.map(([i, place]) => {
      const s = tbl.seats[i], d = tbl.result && tbl.result[i], name = s && (i === you ? t("you") : nick(s.name, 14));
      return s ? `<div class="st ${i === you ? "self" : ""}" data-key="r${i}">${v ? "" : rankMark(place)}${face(s, "xs")}<span class="grow cut fitc"><i${seatSized(s, name)}>${seatHtml(s, name)}</i></span>
        ${quit.includes(i) ? `<span class="badge red">${esc(t("offline_badge"))}</span>` : g ? `<span class="badge ${g.penalties[i] >= tbl.penalty_limit ? "red" : ""}">${g.penalties[i]}/${tbl.penalty_limit}</span>` : place > 1 ? `<span class="badge red">${esc(t("durak"))}</span>` : `<span class="badge green">✓</span>`}
        ${d ? `<span class="delta ${d > 0 ? "up" : "down"}">${d > 0 ? "+" : "−"}${short(Math.abs(d))}</span>` : ""}</div>` : "";
    }).join("");

    // Tikish natijasi. Bank bir zumda hisoblanadi, shu orada joyi band turadi (oyna sakramaydi).
    const got = tbl.stake && you != null ? (tbl.result ? tbl.result[you] : undefined) : null;
    const prize = got === null ? "" : got === undefined && !tbl.result ? `<div class="prize"><div class="delta">…</div></div>`
      : `<div class="prize ${got > 0 ? "win" : got < 0 ? "lose" : ""}"><div class="delta ${got > 0 ? "up" : got < 0 ? "down" : ""}">${coin(got || 0, "", true)}</div>
        <small><i class="coin"></i><span data-bal2>${fmt(balance())}</span></small></div>`;

    // Shu o'yin bergan hamma narsa bir joyda, kichik belgilar bilan (ketma-ket chiqadigan xabarlar o'rniga).
    const facts = [];
    const fact = (ico, text, cls) => facts.push(`<span class="fact ${cls || ""}">${ico}${text}</span>`);
    if (a.xp) fact(ART.big("bolt"), `<b>+${a.xp.gained}</b>XP`);
    if (a.xp && a.xp.level_up) fact(ART.big("crown"), `${esc(t("lvl", { n: a.xp.profile.level }))}<b>+${short(a.xp.level_up)}</b>`, "up");
    if (a.rating && a.rating.new !== a.rating.old) { const d = a.rating.new - a.rating.old; fact(ART.leagueBadge(a.rating.league), `${a.rating.new}<b>${d > 0 ? "+" : "−"}${Math.abs(d)}</b>`, d > 0 ? "up" : "down"); }
    if (a.battle) {
      const r = a.battle.region, pic = r ? ART.region(r) : ART.big("swords");
      if (!r) facts.push(`<span class="fact" data-key="bt">${pic}${esc(t("battle"))}<button class="btn slim green" data-act="bt-choose">${esc(t("bt_choose"))}</button></span>`);
      else if (a.battle.picked) fact(pic, esc(rg(r)) + I("check"), "up");
      else fact(pic, `${esc(rg(r))}<b>+1</b>${a.battle.place ? esc(t("bt_place", { n: a.battle.place })) : ""}`, "up");
      // Viloyatim ortda: oldingi o'ringacha necha ochko va bir bosishda yordamga chaqirish.
      if (r && a.battle.ahead) facts.push(`<span class="fact" data-key="bt2">${ART.big("swords")}${t("bt_ahead", { p: a.battle.place - 1, n: a.battle.ahead })}<button class="btn slim green" data-act="bt-share">${esc(t("call"))}</button></span>`);
    }
    if (a.done && a.done.streak > 1) fact(ART.big("fire"), `${esc(t("streak"))}<b>${a.done.streak}</b>`);
    if (a.done && a.done.points && friendList().length) fact(ART.big("friends"), `${esc(t("week"))}<b>+${a.done.points}</b>`);
    if (a.ref) { if (a.ref.balance != null) fact(ART.big("gift"), `${esc(t("fr_gift"))}<b>+${short(a.ref.reward)}</b>`, "up"); else fact(ART.big("gift"), `${esc(t("fr_gift"))}<b>${a.ref.games}/${a.ref.goal}</b>`); }
    for (const id of (a.quests || []).slice(0, 2)) {
      const q = (S.quests || []).find((x) => x.id === id);
      facts.push(`<span class="fact" data-key="q${id}">${ART.big("tasks")}${esc(questTitle(id))}<button class="btn slim green" data-act="quest-claim" data-v="${esc(id)}">+${q ? short(q.reward) : ""}</button></span>`);
    }
    const other = tbl.seats.findIndex((s, i) => s && i !== you && !s.bot);
    const duel = a.done && a.done.score && other >= 0 ? `<div class="duel">${face(tbl.seats[you], "xs")}<b>${a.done.score[0]} : ${a.done.score[1]}</b>${face(tbl.seats[other], "xs")}</div>` : "";

    const hero = `<div class="hero"><i class="art">${art}</i><div class="ht"><h2>${esc(title)}</h2>${tbl.tour ? "" : prize}</div></div>`;
    if (tbl.tour) {
      const note = tbl.tour.walkover ? t(you != null && tbl.seats[you] ? "tour_won_walkover" : "tour_lost_walkover") : t("tour_result_next");
      return `${hero}<div class="standings">${rows}</div><div class="center muted small">${esc(note)}</div>
        <button class="btn gold big" data-act="tour-back" data-v="${esc(tbl.tour.id)}">${esc(t("tour_back"))}</button>`;
    }
    const humans = tbl.seats.filter((s) => s && !s.bot);
    const ready = humans.filter((s) => s.ready).length;
    const meReady = you != null && tbl.seats[you] && tbl.seats[you].ready;
    const poor = tbl.stake > balance() && !meReady;
    // Raqib revanshga tayyor bo'lsa uning yuzi tugmada ko'rinadi.
    const eager = meReady ? [] : tbl.seats.filter((s, i) => s && !s.bot && i !== you && s.ready);
    const again = poor ? `<button class="btn gold big" data-act="leave-tasks">${esc(t("get_coins"))}</button>`
      : `<button class="btn green big ${eager.length ? "eager" : ""}" data-act="ready" ${meReady ? "disabled" : ""}>${meReady && humans.length > 1 ? esc(t("ready_n", { n: ready, m: humans.length })) : (eager.length ? `<span class="faces">${eager.map((s) => face(s, "xs")).join("")}</span>` : I("refresh")) + esc(t("play_again"))}${tbl.stake && !meReady ? ` · <i class="coin"></i>${short(tbl.stake)}` : ""}</button>`;
    return `<div class="two"><div>${hero}${facts.length ? `<div class="facts">${facts.join("")}</div>` : ""}</div><div><div class="standings">${rows}</div>${duel}</div></div>
      <div class="btns"><button class="btn ghost big sq" data-act="leave-yes" aria-label="${esc(t("home"))}">${I("home")}</button>
        ${poor ? `<button class="btn green big" data-act="invite-me">${inviteCoin()}</button>` : end === "win" ? `<button class="btn gold big" data-act="share-win">${I("share")}${esc(t("share_win"))}</button>` : ""}${again}</div>`;
  }

  // ---------- Telegram tugmalari ----------
  let backBound = false;
  function syncTelegram() {
    if (!tg) return;
    try {
      const deep = !gateOn() && (!!S.table || S.screen !== "home" || !!S.modal);
      if (tg.BackButton) {
        if (!backBound) { tg.BackButton.onClick(onBack); backBound = true; }
        if (deep) tg.BackButton.show(); else tg.BackButton.hide();
      }
      if (S.table && S.table.stage === "playing") tg.enableClosingConfirmation && tg.enableClosingConfirmation();
      else tg.disableClosingConfirmation && tg.disableClosingConfirmation();
    } catch { /* eski versiya */ }
  }
  function onBack() {
    if (gateOn()) return; // guruhga qo'shilmaguncha yopilmaydi
    if (S.modal && ["ask", "region"].includes(S.modal.kind)) { handlers["ask-no"](); return; }
    if (S.modal && !["result", "hello"].includes(S.modal.kind)) { S.modal = null; render(); return; }
    if (S.chatOpen) { S.chatOpen = false; render(); return; }
    if (S.table) { handlers.leave(); return; }
    if (S.screen === "create" && !S.priv) { handlers["open-list"](); return; }
    if (S.screen === "tour") { handlers.tours(); return; }
    if (MULTI && ["open", "friendmode", "create"].includes(S.screen)) { go("entry"); return; }
    go("home");
  }

  // ---------- bosishlar ----------
  const handlers = {
    "game-entry"(v) {
      const game = KXMulti.games.find(g => g.id === v);
      if (!MULTI || !game) return;
      S.entryGame = v;
      if (game.cards) { S.game = S.leagueGame = v; store.set("game", v); }
      go("entry");
    },
    "entry-back"() { go("entry"); },
    "friend-mode"() { go("friendmode"); },
    orientation(v) { if (KXMulti.setOrientation(v)) { if (S.modal && S.modal.kind === "orientation") S.modal = null; KXV.layout(); render(); } },
    "mic-unavailable"() { toast(KXMulti.text(lang, "micUnavailable")); },
    "table-sound"() { const on = !(soundOn && !store.get("voiceOff")); soundOn = on; store.set("sound", on); if (on) store.del("voiceOff"); else store.set("voiceOff", 1); syncVoice(); render(); },
    "start-bot"() { haptic("light"); createTable("bot"); },
    lang(v) { lang = v; store.set("lang", v); render(); },
    game(v) { S.game = S.leagueGame = v; store.set("game", v); haptic("select"); render(); },
    // Bot uchun sozlama oynada, tikishli stol uchun alohida ekranda.
    setup(v) {
      S.createAfter = null;
      if (v === "bot") { S.modal = { kind: "setup" }; render(); return; }
      S.priv = v === "friends";
      go("create");
    },
    "play-bot"() { haptic("light"); if (MULTI) { S.modal = { kind: "setup" }; render(); } else createTable("bot"); },
    // «Odam kutaman»: AI joyini bo'shatadi va bu stolga boshqa kelmaydi.
    "no-ai"() { if (S.table) { haptic("light"); send({ type: "allow_ai", code: S.table.code, on: false }); } },
    "wait-bot"() { if (S.table && S.table.stage === "waiting") { haptic("light"); if (MULTI) { S.game = S.table.game; S.modal = { kind: "setup" }; render(); } else createTable("bot", S.table.game); } },
    // Do'st bilan: yopiq stol bir bosishda ochiladi. Do'stlari yo'q bo'lsa ulashish oynasi ham o'zi chiqadi.
    "play-friend"() { haptic("light"); if (MULTI) go("friendmode"); else friendTable(friendList().length ? null : { share: true }); },
    create() {
      S.afterOpen = S.createAfter || (S.priv && !friendList().length ? { share: true } : null);
      S.createAfter = null;
      createTable(S.priv ? "friends" : "public");
    },
    "move-seat"(v) {
      if (!S.table) return;
      haptic("select");
      send({ type: "move_seat", code: S.table.code, seat: parseInt(v, 10) });
    },
    opt(v, el) {
      const k = el.dataset.k;
      haptic("select");
      if (k === "priv") { S.priv = v === "1"; render(); return; }
      // Ovoz faqat do'stlarga ochiq bo'lsa (admin panel), tugma do'stlar stoliga o'tkazadi: aks holda u ko'rinmay qolardi.
      if (k === "voice") { S.voiceNew = v === "1"; if (S.voiceNew && !canVoice(S.priv ? "friends" : "public")) S.priv = true; render(); return; }
      S.setup[k] = ["players", "penalty_limit", "stake"].includes(k) ? parseInt(v, 10) : v === "1";
      store.set("setup", S.setup);
      render();
    },

    // ---------- ekranlar ----------
    home() { go("home"); },
    "open-list"() { S.lobbyTab = "tables"; go("open"); },
    "fr-tab"(v) { S.frTab = v; render(); },
    "lobby-tab"(v) { S.lobbyTab = v; send({ type: v === "tours" || v === "people" ? v : "open_tables" }); render(); },
    league() { go("league"); },
    "league-game"(v) { S.leagueGame = v; send({ type: "league", game: v }); render(); },
    "lg-help"() { S.modal = { kind: "info", title: t("league"), text: t("lg_rules") }; render(); },
    tasks() { go("tasks"); },
    shop() { go("shop"); },
    friends() { S.news = 0; go("friends"); },
    admin() { go("admin"); },
    tours() { go("tours"); },
    settings() { S.modal = { kind: "settings" }; render(); },
    "yx-name"() { S.form.yx_name = S.me.name; S.modal={kind:"yx-name"}; render(); },
    "yx-name-save"() {
      const name=(S.form.yx_name || "").trim();
      if ([...name].length < 2 || [...name].length > 24) { toast(yxt("hint"),true); return; }
      S.yandexNameBusy = send({type:"yandex_set_name",name}); render();
    },
    async "yx-auth"() {
      if (S.yandexAuthBusy) return;
      S.yandexAuthBusy=true; render();
      try { const result=await KXY.authorize(); if (result.conflict) S.modal={kind:"yx-conflict"}; else toast(yxt("saved")); }
      catch { toast(yxt("failed"),true); }
      finally { S.yandexAuthBusy=false; render(); }
    },
    "yx-use-saved"() { KXY.useSaved(); },
    "yx-keep-guest"() { KXY.keepGuest(); S.modal={kind:"profile"}; render(); },
    "yx-restore"() { KXY.restoreGuest(); },
    profile() { S.modal = { kind: "profile" }; send({ type: "me", game: S.game }); render(); },
    wallet() { S.modal = { kind: "wallet" }; S.history = null; send({ type: "history" }); render(); },
    daily() { S.modal = { kind: "calendar" }; render(); },
    "daily-claim"() { send({ type: "claim_daily" }); haptic("light"); },
    "hello-pick"(v) {
      S.modal = null;
      if (MULTI) { handlers["game-entry"](v); return; }
      S.screen = "home"; // birinchi o'yindan keyin bosh sahifaga tushadi
      handlers.game(v);
      S.setup.players = 2;
      store.set("setup", S.setup);
      createTable("bot");
    },

    // ---------- sozlamalar ----------
    sound() { soundOn = !soundOn; store.set("sound", soundOn); if (soundOn) sfx("coin"); render(); },
    "chat-off"() { S.chatOff = !S.chatOff; store.set("chatOff", S.chatOff); if (S.chatOff) S.chatOpen = false; render(); },
    calls() {
      if (!S.friends) return;
      S.friends.calls = !S.friends.calls;
      send({ type: "set_calls", on: S.friends.calls });
      render();
    },
    rules() { S.modal = { kind: "rules" }; render(); },
    "rules-game"(v) { S.modal = { kind: "rules", game: v }; render(); },
    "rules-more"() { S.modal = Object.assign({}, S.modal, { more: true }); render(); },

    // ---------- viloyatlar jangi ----------
    battle() { hideBanner(); go("battle"); },
    "bt-tab"(v) { S.btTab = v; render(); },
    "bt-pick"(v) { S.btSel = v; haptic("select"); render(); },
    "bt-choose"() { pickRegion(); haptic("light"); render(); },
    "bt-join"() {
      if (!S.btSel || S.btWait) return;
      S.btWait = S.btSel;
      if (!send({ type: "battle_join", region: S.btSel })) { S.btWait = null; toast(t("offline"), true); }
      haptic("light");
      render();
    },
    "bt-help"() {
      const b = S.battle || { top_n: 5, min_wins: 10, top_prize: 1000000, all_prize: 100000, gold_top: 30, gold_all: 7 };
      S.modal = { kind: "info", wide: true, title: t("battle"), text: t("bt_rules", { m: b.top_n, w: b.min_wins, a: fmt(b.top_prize), b: fmt(b.all_prize), g: b.gold_top, h: b.gold_all }) };
      render();
    },
    "bt-share"() {
      const me = S.battle && S.battle.me, near = S.table && S.after.battle;
      const text = near && near.ahead ? t("bt_share_near", { r: rg(near.region), p: near.place - 1, n: near.ahead }) : me ? t("bt_share", { r: rg(me.region) }) : t("bt_share_any");
      shareInvite({ battle: true, title: t("bt_share_title"), text, button: t("bt_share_btn"), pic: "viloyat" }, () => shareLink(appLink("viloyat"), text));
    },

    // ---------- do'stlar ----------
    // Umumiy taklif: havolamda mening raqamim bor, kelgan do'st shu orqali bog'lanadi.
    "invite-me"() {
      const text = t("ref_text", { n: fmt(refReward()) });
      shareInvite({ title: t("ref_title"), text, button: t("ref_btn"), pic: "invite" }, () => shareLink(appLink("ref"), text));
    },
    call(v) {
      const id = parseInt(v, 10), tbl = S.table;
      haptic("light");
      if (!tbl) { S.setup.players = 2; friendTable({ call: id }); return; }
      if (tbl.stage !== "waiting" || S.called[id] === "…") return;
      S.called[id] = "…";
      send({ type: "call_friend", player: id, code: tbl.code });
      render();
    },
    // Do'st bo'lmagan odam ochiq stolga chaqiriladi: u kelmasa ham boshqa odam o'tirishi mumkin.
    "call-any"(v) {
      haptic("light");
      if (S.table) return;
      if (!myStake()) { noCoins(); return; }
      S.setup.players = 2;
      if (MULTI) { S.priv = false; go("create"); S.createAfter = { call: parseInt(v, 10) }; return; }
      S.afterOpen = { call: parseInt(v, 10) };
      createTable("public");
    },
    "answer-call"(v) {
      hideBanner();
      if (S.hold && S.hold.code === v) { quitTable(); render(); return; }
      dropHold();
      if (S.table && S.table.code !== v) quitTable();
      S.modal = null;
      joinTable(v, false);
      render();
    },
    invite() {
      const tbl = S.table;
      if (!tbl) return;
      const seated = tbl.seats.filter(Boolean).length;
      const text = t("invite_text", {
        game: gameName(tbl.game), stake: fmt(tbl.stake || 0), pot: fmt((tbl.stake || 0) * tbl.players),
        free: Math.max(1, tbl.players - seated), hook: t(tbl.game === "durak" ? "invite_hook_durak" : "invite_hook_bura"),
      });
      // Kod «👇 bosing» qatoridan oldin: oxirgi qator tugmaga ishora qiladi.
      const lines = text.split("\n"), last = lines.pop();
      const full = `${lines.join("\n")}\n${tbl.voice ? t("vo_share") + "\n" : ""}${t("invite_code", { code: tbl.code })}\n\n${last}`;
      shareInvite({ code: tbl.code, title: t("invite_title", { game: gameName(tbl.game) }), text: full, button: t("invite_btn"), pic: "invite" },
        () => shareLink(appLink("join", tbl.code), text));
    },
    "copy-code"() { if (S.table) { haptic("light"); copy(S.table.code); } },
    // G'alaba: natija va chaqiriq do'stga (yoki guruhga) bitta tugma bilan ketadi.
    "share-win"() {
      const tbl = S.table;
      if (!tbl) return;
      const got = tbl.result && tbl.you != null ? tbl.result[tbl.you] : 0;
      const streak = S.after.done && S.after.done.streak > 1 ? "\n" + t("win_streak", { n: S.after.done.streak }) : "";
      const text = t(got > 0 ? "win_text" : "win_text_free", { game: gameName(tbl.game), n: fmt(got) }) + streak + "\n" + t("win_call");
      shareInvite({ title: t("win_title"), text, button: t("win_btn"), pic: "win" }, () => shareLink(appLink("ref"), text));
    },
    seat(v) {
      const i = parseInt(v, 10), s = S.table && S.table.seats[i];
      if (!s) return;
      haptic("light");
      S.modal = { kind: "player", seat: i };
      if (!s.bot) send({ type: "card", code: S.table.code, seat: i });
      render();
    },
    throw(v) {
      const m = S.modal;
      if (!m || m.kind !== "player") return;
      S.modal = null;
      sayChat(`t:${v}:${m.seat}`);
      render();
    },

    // ---------- stolga kirish va chiqish ----------
    code() { S.modal = { kind: "code" }; render(); },
    "code-join"() {
      const inp = $modal.querySelector("input");
      const code = cleanCode(inp ? inp.value : "");
      if (!code) { toast(t("e_not_found"), true); return; }
      S.modal = null;
      joinTable(code, false);
      render();
    },
    join(v) {
      haptic("light");
      const x = (S.openList || []).find((o) => o.code === v);
      // Birinchi marta: ovozli stol nimaligi kirishdan oldin aytiladi, keyin belgisining o'zi yetadi.
      if (x && x.voice && !store.get("voiceOk")) {
        ask({ title: t("vo_table"), html: esc(t("vo_ask")), yes: t("join"), cls: "green" }, () => { store.set("voiceOk", 1); joinTable(v, false); });
        return;
      }
      joinTable(v, false);
    },
    async mic() {
      if (!V || !S.table) return;
      haptic("select");
      if (store.get("voiceOff")) { store.del("voiceOff"); syncVoice(); render(); return; }
      if (!V.mic && S.voiceBan > Date.now()) { toast(t("vo_ban", { h: Math.max(1, Math.ceil((S.voiceBan - Date.now()) / 3600000)) }), true); return; }
      const r = await V.toggle(ac());
      if (r === "denied") toast(t("vo_denied"), true);
      else if (r === "unsupported") toast(t("vo_unsupported"), true);
    },
    "voice-hear"() { if (store.get("voiceOff")) store.del("voiceOff"); else store.set("voiceOff", 1); syncVoice(); render(); },
    "voice-table"(v) { haptic("select"); if (S.table) send({ type: "voice_table", code: S.table.code, on: v === "1" }); },
    "vo-hush"(v) { V.hush(+v); },
    "vo-report"(v) {
      const s = S.table && S.table.seats[+v];
      if (!s) return;
      ask({ title: t("vo_report"), html: esc(t("vo_report_q", { name: nick(s.name) })), yes: t("vo_report"), cls: "red" }, () => { if (!V.hushed(+v)) V.hush(+v); if (S.table) send({ type: "voice_report", code: S.table.code, seat: +v }); });
    },
    "voice-mode"(v) { haptic("select"); send({ type: "admin_voice", mode: v }); },
    leave() {
      if (S.table && S.table.stage === "playing") { S.modal = { kind: "leave" }; render(); } else handlers["leave-yes"]();
    },
    "leave-yes"() { quitTable(); if (!YANDEX) askRegion(); render(); },
    "leave-tasks"() { quitTable(); go("tasks"); },
    ready() { if (S.table) send({ type: "ready", code: S.table.code }); haptic("light"); },
    // Avval Telegram'ning o'z oynasi (ilovadan chiqmasdan ruxsat beradi), o'tmasa bot chati ochiladi.
    "must-start"() {
      const g = S.gate;
      if (!g) return;
      haptic("light");
      const chat = () => {
        if (!S.config.bot) { askConfig(); return; }
        S.visit = { task: null, at: Date.now() };
        const link = `https://t.me/${S.config.bot}?start=play`;
        if (tg && tg.openTelegramLink) tg.openTelegramLink(link); else window.open(link, "_blank", "noopener");
        if (S.gate) S.gate.no = true;
        render();
      };
      if (g.no || !tg || !tg.requestWriteAccess || !tg.isVersionAtLeast("6.9")) { chat(); return; }
      try {
        tg.requestWriteAccess((ok) => {
          const u = tg.initDataUnsafe && tg.initDataUnsafe.user;
          if (ok && u) u.allows_write_to_pm = true;
          if (ok) checkJoin(false); else if (S.gate) { S.gate.no = true; render(); }
        });
      } catch { chat(); }
    },
    "must-recheck"() { haptic("light"); checkJoin(false); },
    // Kanal yoki sahifa ochiladi; odam qaytib kelganda mukofoti o'zi tekshiriladi (backToApp).
    "task-open"(v, el) {
      const link = el.dataset.k;
      S.visit = { task: v ? parseInt(v, 10) : null, at: Date.now() };
      if (v) S.opened[v] = true;
      if (tg && tg.openTelegramLink && /^https:\/\/t\.me\//.test(link)) tg.openTelegramLink(link);
      else if (tg && tg.openLink) tg.openLink(link);
      else window.open(link, "_blank", "noopener");
      render();
    },
    "icon-add"() {
      hideBanner();
      haptic("light");
      if (S.icon === "added") { iconDone(); return; }
      S.iconAsk = Date.now();
      try { tg.addToHomeScreen(); } catch { S.iconAsk = 0; }
    },
    "quest-claim"(v) { send({ type: "claim_quest", id: v }); haptic("light"); },
    "task-check"(v) { send({ type: "check_task", id: parseInt(v, 10) }); haptic("light"); },

    // ---------- do'kon ----------
    "shop-tab"(v) { S.shopTab = v; render(); },
    try(v) { S.tryOn[S.shopTab] = v; haptic("select"); render(); },
    buy(v) {
      const it = (S.shop || []).find((x) => x.id === v);
      if (!it || !it.price) return;
      if (it.price > balance()) { toast(t("e_funds"), true); return; }
      ask({ title: itemName(v), html: coin(it.price), yes: t("buy") }, () => {
        S.buying = v;
        if (!send({ type: "buy", item: v })) { S.buying = null; toast(t("offline"), true); }
      });
    },
    equip(v) { send({ type: "equip", item: v }); haptic("select"); },

    // ---------- turnirlar ----------
    "tour-open"(v) { openTour(v); },
    "tour-new"() { S.form.tname = ""; S.form.tbonus = ""; S.modal = { kind: "tournew" }; render(); },
    topt(v, el) {
      const k = el.dataset.k.slice(2);
      S.tourSet[k] = k === "game" ? v : k === "official" ? v === "1" : parseInt(v, 10);
      store.set("tourSet", S.tourSet);
      haptic("select");
      render();
    },
    "tour-create"() {
      const s = S.tourSet;
      const msg = { type: "create_tour", game: s.game, size: s.size, fee: s.fee, delay_min: s.delay };
      const name = (S.form.tname || "").trim();
      if (name) msg.name = name;
      if (S.admin && s.official) {
        msg.official = true;
        const b = parseInt(S.form.tbonus || "0", 10);
        if (b > 0) msg.bonus = b;
      }
      S.pendingTour = true;
      S.modal = null;
      if (!send(msg)) toast(t("offline"), true);
      render();
    },
    "tour-join"() { if (S.tourId) { send({ type: "join_tour", id: S.tourId }); haptic("light"); } },
    "tour-leave"() { if (S.tourId) send({ type: "leave_tour", id: S.tourId }); },
    "tour-start"() { if (S.tourId) send({ type: "start_tour", id: S.tourId }); },
    "tour-cancel"() {
      const id = S.tourId;
      if (id) ask({ title: t("tour_cancel_confirm"), yes: t("tour_cancel"), cls: "red" }, () => send({ type: "cancel_tour", id }));
    },
    "tour-invite"() {
      const tr = S.tour;
      if (!tr) return;
      const text = t("tour_invite_text", { name: tr.name, game: gameName(tr.game), n: tr.players.length, m: tr.size });
      shareInvite({ tour: tr.id, title: t("tour_invite_title"), text, button: t("tour_invite_btn"), pic: "invite" }, () => shareLink(appLink("tour", tr.id), text));
    },
    "tour-go"(v) {
      // Tugagan turnir stolidan chiqib, yangi o'yinga o'tamiz.
      dropHold();
      if (S.table && S.table.code !== v && (S.table.stage !== "playing" || S.table.mode === "bot")) quitTable();
      S.modal = null;
      joinTable(v, false);
      render();
    },
    "tour-back"(v) { quitTable(); openTour(v); },

    // ---------- admin ----------
    "admin-tab"(v) {
      S.adminTab = v;
      S.adminAt = Date.now();
      if (v === "battle") send({ type: "battle" });
      if (ADMIN_ASK[v]) send(ADMIN_ASK[v]);
      render();
    },
    "ad-add"() {
      const name = (S.form.ad || "").trim();
      if (!name) { toast(t("ads_name"), true); return; }
      if ((S.ads || []).some((x) => x.name.toLowerCase() === name.toLowerCase())) { toast(t("ads_same"), true); return; }
      send({ type: "admin_add_source", name });
    },
    "ad-remove"(v) {
      const x = (S.ads || []).find((a) => String(a.id) === v);
      if (x) ask({ title: t("ads_del_q", { name: x.name }), html: esc(t("ads_del_d")), yes: t("remove"), cls: "red" }, () => send({ type: "admin_remove_source", id: x.id }));
    },
    "bt-days"(v) { S.btDays = parseInt(v, 10); haptic("select"); render(); },
    "bt-start"() {
      const a = parseInt(S.form.btop, 10), b = parseInt(S.form.ball, 10), days = S.btDays;
      if (![a, b].every((n) => n >= 0 && n <= 1e7)) { toast(t("adm_bt_bad"), true); return; }
      ask({ title: t("adm_bt_go_q", { n: days }), html: esc(t("adm_bt_go_d", { a: fmt(a), b: fmt(b) })), yes: t("adm_bt_go"), cls: "green" }, () => send({ type: "admin_battle_start", days, top_prize: a, all_prize: b }));
    },
    "bt-stop"() { ask({ title: t("adm_bt_stop_q"), yes: t("adm_bt_stop"), cls: "red" }, () => send({ type: "admin_battle_stop" })); },
    "copy-text"(v) { haptic("light"); copy(v); },
    "admin-find"() {
      const q = (S.form.q || "").trim();
      if (q) send({ type: "admin_find", query: q });
    },
    "ai-time"(k) {
      const n = parseInt(S.form[k], 10);
      if (!((n === 0 && (k === "ai_wait" || k === "ai_yandex_wait")) || (n >= 5 && n <= 600))) { toast(t(`adm_${k}_hint`), true); return; }
      S.aiSent = send({ type: "admin_" + k, seconds: n }) ? { k, n } : null;
    },
    "ai-key-add"() {
      const key = (S.form.ai_key || "").trim();
      if (key.length < 20) { toast(t("adm_key_ph"), true); return; }
      if (send({ type: "admin_ai_key_add", key })) S.keySent = true;
    },
    "ai-key-del"(v) { ask({ title: t("adm_key_del_q"), yes: t("remove"), cls: "red" }, () => send({ type: "admin_ai_key_remove", id: parseInt(v, 10) })); },
    "ai-set"(v, el) { haptic("select"); send({ type: (el.dataset.k === "announce" ? "admin_" : "admin_ai_") + el.dataset.k, on: v === "1" }); },
    "ai-power"(v) { if (!v) return; haptic("select"); send({ type: "admin_ai_power", power: v }); },
    "ai-face"(v) { haptic("select"); send({ type: "admin_ai_face", on: v === "1" }); },
    "admin-add"(v) { send({ type: "admin_add", player: parseInt(v, 10) }); },
    // Ega tanlagan o'yinchiga tanga beradi: avval miqdor, keyin aniq son bilan tasdiq.
    gift(v) {
      const who = (S.found || []).find((x) => String(x.id) === v);
      if (!who) return;
      ask({ title: who.name, html: esc(t("gift_amount")), input: { hint: t("gift_amount"), value: "" }, yes: t("next") }, (raw) => {
        const amount = parseInt(raw, 10);
        if (!(amount >= 1 && amount <= 1e9)) { toast(t("gift_amount_bad"), true); return; }
        ask({ title: t("gift_confirm", { n: fmt(amount), name: who.name }), yes: t("gift_btn"), cls: "green" }, () => {
          const nonce = Array.from(crypto.getRandomValues(new Uint8Array(12)), (b) => b.toString(16).padStart(2, "0")).join("");
          send({ type: "admin_gift", player: who.id, amount, nonce });
        });
      });
    },
    "admin-remove"(v) {
      const a = S.panel && S.panel.admins.find((x) => String(x.id) === v);
      if (a) ask({ title: t("remove_confirm", { name: a.name }), yes: t("remove"), cls: "red" }, () => send({ type: "admin_remove", player: a.id }));
    },
    "chat-ban"(v) { send({ type: "admin_chat_ban", player: parseInt(v, 10), banned: true }); toast(t("chat_ban_done")); },
    "chat-unban"(v) { send({ type: "admin_chat_ban", player: parseInt(v, 10), banned: false }); toast(t("chat_ban_done")); },
    "ch-add"() {
      const chat = (S.form.chat || "").trim();
      const reward = parseInt(S.form.reward, 10);
      if (!chat || !(reward >= 0)) { toast(t("fill_fields"), true); return; }
      send({ type: "admin_add_channel", chat, reward });
    },
    "insta-save"() {
      const name = (S.form.insta || "").trim();
      const reward = parseInt(S.form.insta_reward, 10);
      if (!name || !(reward >= 0)) { toast(t("fill_fields"), true); return; }
      // Javob kelganda shu miqdor bilan solishtiriladi: «Bajarildi» faqat chindan saqlanganda chiqadi.
      S.instaSent = send({ type: "admin_set_instagram", name, reward }) ? reward : null;
    },
    "ch-required"(v) {
      const c = channel(v);
      if (c) send({ type: "admin_set_channel", id: c.id, active: c.active, reward: c.reward, required: !c.required });
    },
    "ch-toggle"(v) {
      const c = channel(v);
      if (c) send({ type: "admin_set_channel", id: c.id, active: !c.active, reward: c.reward });
    },
    "ch-reward"(v) {
      const c = channel(v);
      if (c) ask({ title: c.title, html: esc(t("reward")), input: { hint: t("reward"), value: String(c.reward) }, yes: t("save") }, (raw) => {
        const n = parseInt(raw, 10);
        if (n >= 0) send({ type: "admin_set_channel", id: c.id, active: c.active, reward: n });
      });
    },

    // ---------- suhbat ----------
    "chat-open"() { S.chatOpen = !S.chatOpen; render(); },
    "chat-say"(v) { sayChat(v); },
    "chat-send"() {
      const inp = $app.querySelector("[data-chat-input]");
      const v = inp ? inp.value.trim() : "";
      if (v) sayChat(v);
    },

    // ---------- oynalar ----------
    close() { S.modal = null; render(); },
    backdrop(v, el, ev) { if (ev.target === el) { S.modal = (S.modal && S.modal.prev) || null; askRegion(); render(); } },
    "ask-no"() { S.modal = (S.modal && S.modal.prev) || null; askRegion(); render(); },
    "ask-yes"() {
      const m = S.modal;
      if (!m || m.kind !== "ask") return;
      S.modal = m.prev || null;
      haptic("light");
      m.fn(m.input ? S.form.ask : true);
      render();
    },
    "close-app"() { try { tg.close(); } catch { /* */ } },

    // ---------- stol ----------
    card(v) { onCard(v); },
    // Stol o'rtasini bosish: tanlov tayyor bo'lsa yuradi (Bura ham, Durak ham), chala bo'lsa
    // nima yetishmasligini aytadi; navbat bo'lmasa tanlov olinadi.
    unsel() {
      if (flowSkip()) return;
      if (!S.sel.length) { peek(); return; }
      const chip = !S.busy && document.querySelector(".game .side .pchip[data-act]");
      if (chip && handlers[chip.dataset.act]) { haptic("light"); handlers[chip.dataset.act](); return; }
      const hint = document.querySelector(".game .side .hint");
      if (S.table && isMyTurn(S.table) && hint && hint.textContent.trim()) { toast(hint.textContent.trim()); return; }
      S.sel = []; render();
    },
    target(v) { beat(S.sel[0], v); },
    "bura-play"() { if (S.sel.length && !act({ game: "bura", cards: S.sel.slice() })) S.sel = []; },
    "d-attack"() { if (S.sel.length && !act({ game: "durak", action: { attack: S.sel.slice() } })) S.sel = []; },
    "d-transfer"() { if (S.sel.length && !act({ game: "durak", action: { transfer: S.sel.slice() } })) S.sel = []; },
    "d-take"() { if (tooSoon()) return; act({ game: "durak", action: "take" }); S.sel = []; },
    "d-done"() { if (tooSoon()) return; act({ game: "durak", action: "done" }); S.sel = []; },
    "d-beat"() {
      const v = durakView(S.table);
      const o = v && durakOptions(S.table, v);
      if (!o || !o.targetsFor || S.busy) return;
      if (!S.sel.length) {
        // Tanlanmagan: eng arzon mos karta ko'tariladi, yana bir bosish bilan uradi.
        const tr = suit(v.trump_card), cost = (c) => durakRank(c) + (suit(c) === tr ? 100 : 0);
        const c = v.hand.filter(o.canBeat).sort((x, y) => cost(x) - cost(y))[0];
        if (c) { S.sel = [c]; haptic("select"); render(); }
        return;
      }
      if (S.sel.length !== 1) return;
      const targets = o.targetsFor(S.sel[0]);
      if (targets.length === 1) beat(S.sel[0], targets[0]);
      else toast(t("d_pick_target"));
    },
  };

  // «Olaman» va «Bito» yurish tugmasi turgan joyda chiqadi: ikki marta tez bosilgan barmoq uni bosib yubormasin.
  const tooSoon = () => Date.now() - (S.mainAt || 0) < 500;

  const channel = (v) => S.panel && S.panel.channels.find((x) => String(x.id) === String(v));
  // Stoldan chiqish (o'yin ketayotgan bo'lsa o'rnimda bot qoladi).
  function quitTable() {
    const tbl = S.table;
    S.modal = null;
    if (tbl) { send({ type: "leave", code: tbl.code }); S.leftCode = tbl.code; }
    clearTable();
  }

  function beat(card, attack) {
    if (!card || !attack) return;
    act({ game: "durak", action: { beat: { attack, with: card } } });
    S.sel = [];
  }

  // Bo'sh stol bosilsa oxirgi qo'l qayta ko'rinadi: kim nima bilan kesgan va kim olgan. O'zi yopiladi.
  let peekTimer = 0;
  function lastHand(tbl) {
    if (!tbl || tbl.stage !== "playing") return null;
    const b = buraView(tbl), v = durakView(tbl);
    if (b) return !b.deal.trick && !b.deal.finished && !b.deal.combination_lead ? b.deal.last_trick : null;
    return v && !v.table.length && !v.finished && v.last_table && v.last_table.length ? v.last_table : null;
  }
  function peek() {
    if (S.peek) { endPeek(); return; }
    if (flowBusy() || S.busy || !lastHand(S.table)) return;
    S.peek = true;
    store.set("peeked", 1);
    haptic("light");
    render();
    peekTimer = setTimeout(endPeek, 3000);
  }
  function endPeek() {
    if (!S.peek) return;
    clearTimeout(peekTimer);
    S.peek = false;
    render();
  }

  function onCard(c) {
    const tbl = S.table;
    if (!tbl || S.busy) return;
    if (S.peek) { clearTimeout(peekTimer); S.peek = false; }
    if (S.dimFn && S.dimFn(c) && !S.sel.includes(c)) { oops(S.oopsMsg); return; }
    haptic("select");
    const i = S.sel.indexOf(c);
    const b = buraView(tbl);
    // Bosish faqat tanlaydi yoki tanlovni bekor qiladi; yurish stolga surish yoki o'ng pastdagi tugma bilan.
    if (i >= 0) { S.sel.splice(i, 1); render(); return; }
    if (b) {
      const trick = b.deal.trick;
      if (!trick) {
        // Kombinatsiya (Moskva, to'rt konca, Molodka, Bura): uning kartalari birdan tanlanadi.
        const combo = isMyTurn(tbl) ? comboCards(b.deal.hand, suit(b.deal.trump_card)) : null;
        if (combo && combo.includes(c) && !S.sel.length) { S.sel = combo.slice(); render(); return; }
        // Yurish: bosilgan mastdagi hamma kartalar birdan tanlanadi (keyin keraksizini bosib olib tashlaysiz).
        if (S.sel.length && S.sel.every((x) => suit(x) === suit(c))) S.sel.push(c);
        else S.sel = b.deal.hand.filter((x) => suit(x) === suit(c)).slice(0, 4);
      } else {
        const k = trick.plays[0].count;
        S.sel = S.sel.concat(c).slice(-k);
      }
      render();
      return;
    }
    const v = durakView(tbl);
    if (!v) return;
    const o = durakOptions(tbl, v);
    if (o.role === "defend") {
      const transferable = o.transferRank && rank(c) === o.transferRank;
      const sameRankSel = S.sel.length && S.sel.every((x) => rank(x) === rank(c)) && transferable;
      S.sel = sameRankSel ? S.sel.concat(c) : [c];
    } else if (o.lead) {
      S.sel = S.sel.filter((x) => rank(x) === rank(c)).concat(c);
    } else {
      S.sel.push(c);
    }
    render();
  }

  async function copy(text) {
    let ok = false;
    try { await navigator.clipboard.writeText(text); ok = true; } catch {
      // Eski WebView: vaqtinchalik maydon orqali.
      const a = document.createElement("textarea");
      a.value = text;
      a.style.cssText = "position:fixed;opacity:0";
      document.body.appendChild(a);
      a.select();
      try { ok = document.execCommand("copy"); } catch { /* */ }
      a.remove();
    }
    toast(ok ? t("copied") : text);
  }

  // Xato yurish izohi: stol markazida qisqa qizil yozuv.
  function oops(text) {
    haptic("error");
    sfx("error");
    const g = $app.querySelector(".game");
    if (!g) { toast(text, true); return; }
    const old = g.querySelector(".oops");
    if (old) old.remove();
    const d = document.createElement("div");
    d.className = "oops";
    d.textContent = text;
    g.appendChild(d);
    setTimeout(() => d.remove(), 1700);
  }

  // Kartani stolga sudrab tashlash (bosish ham ishlaydi).
  let drag = null;
  let pan = null;
  let noClickUntil = 0;
  // true: yurish yuborildi (yoki navbatga qo'yildi); aks holda karta qo'lga qaytadi.
  function dropCard(c, x, y) {
    const tbl = S.table;
    if (!tbl || S.busy) return false;
    if (!isMyTurn(tbl)) {
      // Oldingi qo'l hali ko'rsatilyapti, lekin keyingi yurish meniki: tezroq o'tamiz, karta tanlangan bo'lib turadi.
      const next = inbox.length ? inbox[inbox.length - 1].t : null;
      if (next && isMyTurn(next)) { S.sel = [c]; if (!flowSkip()) render(); return false; }
      const w = durakView(tbl);
      oops(t(w && w.table.length && tbl.you !== w.defender && !w.out[tbl.you] && !throwsIn(w, tbl.you) ? "oops_side" : "oops_wait"));
      return false;
    }
    const v = durakView(tbl);
    if (v) {
      const o = durakOptions(tbl, v);
      if (o.role === "defend" && o.targetsFor) {
        const under = document.elementFromPoint(x, y);
        const pair = under && under.closest(".pair");
        const targets = o.targetsFor(c);
        const pass = S.sel.includes(c) ? S.sel.slice() : [c];
        const onPair = pair && targets.includes(pair.dataset.attack);
        // Yopish ham, o'tkazish ham mumkin: kartaning ustiga qo'yilsa yopadi, yoniga qo'yilsa ikki tugma chiqadi.
        if (!onPair && targets.length && o.canTransfer && o.canTransfer(pass)) { S.sel = pass; render(); return false; }
        const tgt = onPair ? pair.dataset.attack : targets.length === 1 ? targets[0] : null;
        if (tgt) { beat(c, tgt); return true; }
        if (o.canTransfer && o.canTransfer(pass)) { act({ game: "durak", action: { transfer: pass } }); S.sel = []; return true; }
        if (targets.length > 1) { S.sel = [c]; render(); toast(t("d_pick_target")); return false; }
        oops(t("oops_beat"));
        return false;
      }
      if (!o.canAttack) { oops(t("oops_wait")); return false; }
      const sel = S.sel.includes(c) ? S.sel.slice() : o.lead && S.sel.length && rank(S.sel[0]) !== rank(c) ? [c] : S.sel.concat(c);
      if (o.canAttack(sel)) { act({ game: "durak", action: { attack: sel } }); S.sel = []; return true; }
      oops(o.lead ? t("oops_lead") : t("oops_throw"));
      return false;
    }
    const b = buraView(tbl);
    if (!b || b.deal.finished) return false;
    const trick = b.deal.trick;
    const k = trick ? trick.plays[0].count : 0;
    // Tanlovdagi karta surilsa butun tanlov yuriladi; boshqa karta surilsa faqat o'zi (javobda yetishmagani qo'shiladi).
    const combo = !trick ? comboCards(b.deal.hand, suit(b.deal.trump_card)) : null;
    let cards = S.sel.includes(c) ? S.sel.slice() : !trick ? (combo && combo.includes(c) && !S.sel.length ? combo.slice() : [c]) : S.sel.concat(c).slice(-k);
    if (!trick && cards.some((x) => suit(x) !== suit(cards[0])) && !sameSet(cards, combo)) cards = [c];
    if (trick && cards.length !== k) { S.sel = cards; render(); toast(t("b_reply_hint", { k })); return false; }
    S.sel = cards;
    handlers["bura-play"]();
    return !!(S.busy || S.queued); // kombinatsiya e'loni paytida yurish ketmaydi: karta qo'lga qaytadi
  }
  function endDrag(ok, ev) {
    const d = drag;
    drag = null;
    if (!d || !d.moved) return;
    noClickUntil = Date.now() + 350;
    d.ghost.remove();
    if (!ok) d.el.style.visibility = "";
    for (const p of $app.querySelectorAll(".pair.drop")) p.classList.remove("drop");
    const hand = $app.querySelector("[data-hand]");
    if (!ok || !hand) return;
    if (KXV.pt(ev.clientX, ev.clientY).y > KXV.rect(hand).top + 10) { d.el.style.visibility = ""; if (window.FX) FX.back(d.el, d.last); return; }
    // Karta qo'yilgan joydan stolga «tashlanadi» (fx.js), qo'lga qaytib chiqmaydi.
    if (dropCard(d.c, ev.clientX, ev.clientY)) {
      if (window.FX) FX.noteDrop(d.c, d.last);
      setTimeout(() => { d.el.style.visibility = ""; }, 1500); // server rad etsa karta qo'lda qoladi
    } else {
      d.el.style.visibility = "";
      if (window.FX) FX.back(d.el, d.last);
    }
  }
  document.addEventListener("pointerdown", (ev) => {
    // Yangi barmoq tegdi, demak oldingi surish tugagan (qo'yib yuborilgani kelmay qolgan bo'lsa ham).
    if (drag && ev.isPrimary) endDrag(false, ev);
    const el = ev.target.closest(".hand .card");
    const hand = ev.target.closest("[data-hand]");
    if (MULTI && KXV.V.w < KXV.V.h && hand && Number(hand.dataset.overflow) > 0 && ev.isPrimary) {
      pan = { id: ev.pointerId, x: ev.clientX, y: ev.clientY, start: S.handPan, limit: Number(hand.dataset.overflow) / 2, active: false };
    }
    if (!el || !S.table || S.busy || S.queued || drag) return;
    const p = KXV.pt(ev.clientX, ev.clientY);
    drag = { el, c: el.dataset.v, x: p.x, y: p.y, id: ev.pointerId, moved: false };
  });
  document.addEventListener("pointermove", (ev) => {
    if (pan && ev.pointerId === pan.id) {
      const dx = ev.clientX - pan.x, dy = ev.clientY - pan.y;
      if (!pan.active && Math.abs(dx) > 12 && Math.abs(dx) > Math.abs(dy) * 1.25 && !(drag && drag.moved)) { pan.active = true; drag = null; }
      if (pan.active) { ev.preventDefault(); S.handPan = Math.max(-pan.limit, Math.min(pan.limit, pan.start + dx)); noClickUntil = Date.now() + 350; render(); return; }
    }
    const d = drag;
    if (!d || ev.pointerId !== d.id) return;
    const p = KXV.pt(ev.clientX, ev.clientY);
    const dx = p.x - d.x;
    const dy = p.y - d.y;
    if (!d.moved) {
      if (dy > -10 || Math.hypot(dx, dy) < 16) return;
      if (!document.body.contains(d.el)) { drag = null; return; }
      d.moved = true;
      const r = KXV.rect(d.el);
      d.ox = d.x - r.left;
      d.oy = d.y - r.top;
      d.ghost = d.el.cloneNode(true);
      d.ghost.className = "card drag";
      d.ghost.removeAttribute("style");
      d.w = d.el.offsetWidth; d.h = d.el.offsetHeight;
      document.body.appendChild(d.ghost);
      d.el.style.visibility = "hidden";
      haptic("light");
    }
    // Karta barmoqdan biroz yuqorida: nima surilayotgani ko'rinib turadi.
    d.last = { left: p.x - d.ox, top: p.y - d.oy - 14, width: d.w, height: d.h };
    d.ghost.style.transform = `translate(${d.last.left}px, ${d.last.top}px) scale(1.06)`;
    const under = document.elementFromPoint(ev.clientX, ev.clientY);
    const pair = under && under.closest(".pair");
    for (const p of $app.querySelectorAll(".pair.drop")) if (p !== pair) p.classList.remove("drop");
    if (pair) pair.classList.add("drop");
  });
  document.addEventListener("pointerup", (ev) => { if (drag && ev.pointerId === drag.id) endDrag(true, ev); });
  document.addEventListener("pointercancel", (ev) => { if (drag && ev.pointerId === drag.id) endDrag(false, ev); });
  const stopPan = ev => { if (pan && pan.id === ev.pointerId) { if (pan.active) noClickUntil = Date.now() + 350; pan = null; } };
  document.addEventListener("pointerup", stopPan);
  document.addEventListener("pointercancel", stopPan);

  document.addEventListener("click", (ev) => {
    if (Date.now() < noClickUntil) return;
    const el = ev.target.closest("[data-act]");
    if (!el || el.disabled) return;
    if (YANDEX && ["tasks", "subscribe", "add-home", "task-open"].includes(el.dataset.act)) return;
    const fn = handlers[el.dataset.act];
    if (fn) fn(el.dataset.v, el, ev);
  });
  document.addEventListener("input", (ev) => {
    const k = ev.target.dataset && ev.target.dataset.bind;
    if (k) S.form[k] = ev.target.value;
  });
  document.addEventListener("keydown", (ev) => {
    if (ev.key === "Enter") {
      const act = S.modal && { code: "code-join", ask: "ask-yes" }[S.modal.kind];
      if (act) handlers[act]();
      else if (ev.target.matches && ev.target.matches("[data-chat-input]")) handlers["chat-send"]();
      else if (ev.target.dataset && ev.target.dataset.bind === "q") handlers["admin-find"]();
      else if (ev.target.dataset && ev.target.dataset.bind === "ad") handlers["ad-add"]();
    }
    if (ev.key === "Escape" && (S.modal || S.chatOpen)) onBack();
  });

  // Ekran o'lchami o'zgardi (telefon aylandi, Telegram paneli ochildi): stol qayta o'lchanadi.
  let resizeTimer = 0;
  window.addEventListener("kx-layout", () => { clearTimeout(resizeTimer); resizeTimer = setTimeout(() => { S.geo = null; if (S.table || MULTI && S.me && ["home", "entry"].includes(S.screen)) render(); }, 60); });
  window.addEventListener("kx-orientation", syncOrientationPrompt);

  // ---------- taymer ----------
  function tick() {
    const left = S.deadlineAt ? Math.max(0, S.deadlineAt - performance.now()) : 0;
    const p = S.deadlineTotal ? Math.min(1, left / S.deadlineTotal) : 0;
    for (const el of $app.querySelectorAll("[data-timer]")) {
      el.style.setProperty("--p", p.toFixed(3));
      el.classList.toggle("urgent", left < 8000);
    }
    // Vaqtni yuz atrofidagi halqa ko'rsatadi; soniyalar faqat oxirgi o'n soniyada chiqadi.
    const txt = S.deadlineAt && left < 10500 ? String(Math.ceil(left / 1000)) : "";
    for (const el of $app.querySelectorAll("[data-countdown]")) el.textContent = txt;
    // Yurishimga besh soniya qoldi: har soniya «tik».
    const sec = left > 0 && left < 5000 && isMyTurn(S.table) && !S.busy ? Math.ceil(left / 1000) : 0;
    if (sec && sec !== S.lastSec) { sfx("tick"); haptic("light"); }
    S.lastSec = sec;
    // Turnir taymerlari.
    for (const el of $app.querySelectorAll("[data-tour-left]")) {
      const id = el.dataset.tourLeft;
      const tr = (S.tour && S.tour.id === id && S.tour) || (S.tours || []).find((x) => x.id === id);
      if (tr) el.textContent = t("tour_starts", { t: leftText(tourLeft(tr)) });
    }
    const sc = $app.querySelector("[data-start-count]");
    if (sc && S.startAt) {
      const n = Math.max(1, Math.ceil((S.startAt - performance.now()) / 1000));
      if (sc.textContent !== String(n)) {
        sc.textContent = String(n);
        sc.classList.remove("beat"); void sc.offsetWidth; sc.classList.add("beat");
        sfx("chat"); haptic("light");
      }
    }
    const ai = $app.querySelector("[data-ai-in]");
    if (ai && S.table && S.table.ai_in_ms != null) ai.textContent = t("ai_in", { s: aiLeft(S.table) });
    const w = $app.querySelector("[data-tour-wait]");
    if (w && S.table && S.table.tour) w.textContent = t("tour_wait_opp", { s: tourWaitLeft(S.table) });
    const ml = $modal.querySelector("[data-match-left]");
    if (ml && S.modal && S.modal.kind === "tourmatch") ml.textContent = matchText(S.modal);
  }
  setInterval(tick, 250);

  // ---------- ishga tushirish ----------
  function boot() {
    if (window.ART) ART.apply("firuza", "girih");
    if (tg) {
      try {
        tg.ready();
        tg.expand();
        tg.setHeaderColor && tg.setHeaderColor("#160e08");
        tg.setBackgroundColor && tg.setBackgroundColor("#160e08");
        tg.setBottomBarColor && tg.setBottomBarColor("#160e08");
        tg.disableVerticalSwipes && tg.disableVerticalSwipes();
      } catch { /* eski Telegram */ }
    }
    askConfig(window.KX_CFG);
    recall();
    render();
    if (KXN.initData()) connect();
    // Fon rasmi dasturdan keyin yuklanadi (u bilan internetni talashmasin) va silliq paydo bo'ladi.
    const html = document.documentElement, bg = new Image();
    bg.onload = bg.onerror = () => html.classList.add("bgon");
    bg.src = html.classList.contains("port") ? "assets/bg-v.webp" : "assets/bg.webp";
    // Stol va kartalar bosh sahifa to'liq chiqqandan keyin: o'yinga kirganda tayyor turadi.
    const later = () => setTimeout(() => (window.requestIdleCallback || setTimeout)(preloadGame), 400);
    if (document.readyState === "complete") later(); else addEventListener("load", later, { once: true });
  }
  window.KX_ON = true; // ilova ishga tushdi (index.html dagi himoya shunga qaraydi)
  // Faqat mahalliy sinov (?dev=...) uchun: skrinshot skriptlari holatni ko'ra oladi.
  if (query.get("dev")) window.KX_DEBUG = { S, render, busy: flowBusy };
  boot();
})();
