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
  const query = new URLSearchParams(location.search);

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
    tick() { voice({ f: 1200, dur: 0.035, vol: 0.12, type: "triangle" }); },
    error() { voice({ f: 170, to: 120, dur: 0.2, vol: 0.16, type: "sawtooth" }); },
    combo() { [659, 784, 988, 1319].forEach((f, i) => bell(f, i * 0.085, 0.17, 0.3)); voice({ noise: "bandpass", f: 900, to: 5200, dur: 0.5, vol: 0.16, rise: 0.3 }); },
  };
  function sfx(kind) { if (soundOn && !document.hidden && SOUNDS[kind]) SOUNDS[kind](); }

  if (window.FX) FX.onSound(sfx);

  // ---------- tillar ----------
  const LANGS = ["uz", "ru", "en"];
  function detectLang() {
    const saved = store.get("lang");
    if (LANGS.includes(saved)) return saved;
    const code = ((tg && tg.initDataUnsafe && tg.initDataUnsafe.user && tg.initDataUnsafe.user.language_code) || navigator.language || "").toLowerCase();
    if (!code || code.startsWith("uz")) return "uz";
    if (code.startsWith("ru")) return "ru";
    return "en";
  }
  let lang = detectLang();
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
  const cardSrc = (c) => `assets/cards/${c}.webp?v=${CARD_V}`;
  // Rasm hali yuklanmagan bo'lsa (sekin internet) ostida raqam va mast ko'rinadi: karta hech qachon oq bo'lmaydi.
  const cardImg = (c) => `<b class="ix${"HD".includes(suit(c)) ? " r" : ""}">${rank(c)}<i>${SUITS[suit(c)]}</i></b><i class="ix-c${"HD".includes(suit(c)) ? " r" : ""}">${SUITS[suit(c)]}</i><img src="${cardSrc(c)}" alt="" draggable="false" loading="eager" onerror="this.parentNode.classList.add('noimg')">`;
  // Hamma karta rasmlarini oldindan yuklab qo'yamiz (o'yin boshlanguncha keshda bo'lsin).
  // Karta rasmlari bosh sahifa chiqqandan keyin (yoki stolga kirganda) fonda yuklanadi:
  // birinchi ekran ular bilan raqobatlashmasin. Bir marta.
  function preloadCards() {
    if (window.__kxCards) return;
    const keep = (window.__kxCards = []);
    for (const r of RANKS) for (const su of "SHDC") { const im = new Image(); im.decoding = "async"; im.src = cardSrc(r + su); keep.push(im); }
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
    conn: "connecting",
    authError: null,
    config: { bot: null, app: null },
    table: null,
    leftCode: null,
    screen: "home",
    game: store.get("game") === "durak" ? "durak" : "bura",
    setup: Object.assign({ players: 2, penalty_limit: 12, closed_discards: false, passing: false, mode: "friends" }, store.get("setup") || {}),
    openList: null,
    sel: [],
    busy: null,
    lastReq: 0,
    modal: null,
    pendingJoin: null,
    deadlineAt: 0,
    deadlineTotal: 0,
    deadlineKey: "",
    wallet: null,
    history: null,
    admin: null,      // "owner" | "admin" | null
    panel: null,      // server yuborgan admin panel holati
    adminTab: "stats",
    found: null,      // admin qidiruv natijasi
    tasks: null,
    league: null,
    leagueGame: "bura",
    form: {},         // kiritish maydonlari (qayta chizishda yo'qolmasin)
    tours: null,      // turnirlar ro'yxati
    tour: null,       // ochiq turnir (batafsil)
    tourId: null,
    tourSet: store.get("tourSet") || { game: "bura", size: 8, fee: 0, delay: 15, official: false },
    shop: null,       // do'kon ro'yxati
    profile: null,    // daraja, tajriba, tanlangan bezaklar
    shopTab: "table",
    lastXp: null,     // oxirgi o'yin tajribasi (natija oynasi uchun)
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
  const fmt = (n) => String(Math.abs(n)).replace(/\B(?=(\d{3})+(?!\d))/g, "\u202f");
  const short = (n) => (n >= 1e6 ? n / 1e6 + "M" : n >= 1000 ? n / 1000 + "K" : String(n));
  const coin = (n, cls) => `<span class="coins ${cls || ""}"><i class="coin"></i>${n < 0 ? "−" : ""}${fmt(n)}</span>`;
  function setWallet(w) {
    S.wallet = w ? Object.assign({}, w, { at: Date.now() }) : null;
  }
  const balance = () => (S.wallet ? S.wallet.balance : 0);
  function dailyLeft() {
    const w = S.wallet;
    if (!w || w.daily_ready) return "";
    const s = Math.max(0, w.daily_in_s - Math.floor((Date.now() - w.at) / 1000));
    return t("hm", { h: Math.floor(s / 3600), m: Math.floor((s % 3600) / 60) });
  }

  // ---------- ulanish ----------
  let ws = null;
  let retry = 0;
  let retryTimer = 0;
  let lastMsgAt = 0;
  let inviteUsed = false;

  function initData() {
    if (tg && tg.initData) return tg.initData;
    const dev = query.get("dev");
    if (dev) {
      const [id, ...name] = dev.split(":");
      return `dev:${parseInt(id, 10) || 1}:${name.join(":") || "Mehmon"}`;
    }
    return "";
  }

  function connect() {
    clearTimeout(retryTimer);
    if (ws && (ws.readyState === WebSocket.OPEN || ws.readyState === WebSocket.CONNECTING)) return;
    S.conn = "connecting";
    render();
    const sock = new WebSocket((location.protocol === "https:" ? "wss://" : "ws://") + location.host + "/ws");
    ws = sock;
    sock.onopen = () => { lastMsgAt = Date.now(); sock.send(JSON.stringify({ type: "hello", init_data: initData() })); };
    sock.onmessage = (e) => {
      lastMsgAt = Date.now();
      let msg;
      try { msg = JSON.parse(e.data); } catch { return; }
      onMessage(msg);
    };
    sock.onclose = () => {
      if (ws !== sock) return;
      ws = null;
      S.conn = "closed";
      S.busy = null;
      if (S.authError) { render(); return; }
      const wait = Math.min(15000, 600 * 2 ** retry) + Math.random() * 400;
      retry = Math.min(retry + 1, 6);
      retryTimer = setTimeout(connect, wait);
      render();
    };
  }

  function send(msg) {
    if (!ws || ws.readyState !== WebSocket.OPEN) return false;
    // Majburiy kanalga qo'shilgach shu so'rov qayta yuboriladi.
    if (["create_table", "join_table", "join_tour"].includes(msg.type)) S.lastPlay = msg;
    ws.send(JSON.stringify(msg));
    return true;
  }

  setInterval(() => {
    if (!ws || ws.readyState !== WebSocket.OPEN) return;
    if (Date.now() - lastMsgAt > 70000) { ws.close(); return; }
    send({ type: "ping" });
  }, 30000);

  // «Onlayn» ro'yxati ochiq turganda yangi ochilgan stollar o'zi chiqib turadi.
  setInterval(() => {
    if (S.screen === "open" && (S.lobbyTab || "tables") === "tables" && !S.table && document.visibilityState === "visible") send({ type: "open_tables" });
  }, 4000);

  document.addEventListener("visibilitychange", () => {
    if (document.visibilityState === "visible" && !S.authError && (!ws || ws.readyState === WebSocket.CLOSED)) {
      retry = 0;
      connect();
    }
  });

  function joinTable(code, silent) {
    S.pendingJoin = { code, silent: !!silent };
    S.leftCode = null;
    send({ type: "join_table", code });
  }

  function onMessage(m) {
    switch (m.type) {
      case "welcome": {
        S.me = m.player;
        S.conn = "open";
        setWallet(m.wallet);
        S.admin = m.admin || null;
        retry = 0;
        const invite = !inviteUsed && (m.invite || cleanCode(query.get("join") || ""));
        inviteUsed = true;
        const resume = (S.table && S.table.code) || store.get("table");
        const tourInvite = !tourUsed && (m.tour || cleanTour(query.get("tour") || ""));
        tourUsed = true;
        if (invite) joinTable(invite, false);
        else if (resume) joinTable(resume, true);
        send({ type: "shop" });
        if (tourInvite) openTour(tourInvite);
        else if (S.screen === "tour" && S.tourId) send({ type: "tour", id: S.tourId });
        render();
        break;
      }
      case "tours": S.tours = (m.tours || []).map((x) => Object.assign(x, { _at: Date.now() })); render(); break;
      case "tour": onTour(m.tour); break;
      case "tour_match": onTourMatch(m); break;
      case "state": onState(m.table); break;
      case "tables": {
        const list = m.tables || [];
        // Ro'yxat o'zgarmagan bo'lsa qayta chizmaymiz: surilgan joy va bosish buzilmasin.
        if (JSON.stringify(list) !== JSON.stringify(S.openList)) { S.openList = list; render(); }
        break;
      }
      case "share_ready": onShareReady(m.id); break;
      case "left":
        if (S.table && S.table.code === m.code) clearTable();
        send({ type: "wallet" });
        render();
        break;
      case "wallet": {
        const src = m.gift && ($modal.querySelector('[data-act="daily-claim"]') || $modal.querySelector(".sheet"));
        const from = src ? KXV.rect(src) : null;
        setWallet(m.wallet);
        if (m.gift) { toast(t("gift_got", { n: fmt(m.gift) })); haptic("success"); sfx("coin"); if (m.wallet.daily_day === 1) send({ type: "shop" }); }
        render();
        if (from && window.FX) FX.coins(from, $app.querySelector("[data-bal]") || $modal.querySelector(".sheet"), 16);
        break;
      }
      case "balance":
        if (S.screen === "shop" && S.wallet && m.balance < S.wallet.balance) toast(t("bought"));
        // Stolga o'tirganda tikish yechiladi: buni aniq aytamiz.
        else if (S.table && S.table.stake && S.table.stage !== "finished" && S.wallet && m.balance < S.wallet.balance) toast(t("stake_held", { n: fmt(S.wallet.balance - m.balance) }));
        if (S.wallet) S.wallet.balance = m.balance; else setWallet({ balance: m.balance, daily_ready: false, daily_in_s: 0, daily_amount: 0 });
        render();
        break;
      case "history": S.history = m.entries || []; render(); break;
      case "admin":
        if (S.panel && m.channels.length > S.panel.channels.length) { S.form.chat = ""; S.form.reward = ""; }
        if (S.panel && m.admins.length !== S.panel.admins.length) S.found = null;
        S.panel = m;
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
      case "rating": {
        const c = m.change;
        const d = c.new - c.old;
        if (d) whenIdle(1200, () => toast(t("rating_changed", { d: (d > 0 ? "+" : "−") + Math.abs(d), r: c.new, l: t("lg_" + c.league) })));
        break;
      }
      case "tasks":
        S.tasks = m.tasks || [];
        S.quests = m.quests || [];
        S.questsAt = Date.now() + (m.quests_reset_s || 0) * 1000;
        S.questReady = S.quests.filter((q) => !q.claimed && q.progress >= q.goal).length;
        render();
        break;
      case "quest_ready":
        S.questReady = m.ready || 0;
        if (m.new && m.new.length) whenIdle(2200, () => { toast(t("quest_ready", { q: questTitle(m.new[0]) })); haptic("success"); });
        render();
        break;
      case "quest_done":
        if (S.wallet) S.wallet.balance = m.balance;
        toast(t("task_got", { n: fmt(m.reward) }));
        haptic("success");
        render();
        break;
      case "shop": S.shop = m.items || []; S.profile = m.profile; applySkins(); render(); break;
      case "profile": S.profile = m.profile; applySkins(); render(); break;
      case "xp": {
        const g = m.gain;
        S.profile = Object.assign({}, S.profile || {}, g.profile);
        S.lastXp = g;
        if (g.level_up) whenIdle(900, () => { toast(t("level_up", { l: g.profile.level, n: fmt(g.level_up) })); haptic("success"); });
        render();
        break;
      }
      case "chat": onChat(m); break;
      case "must_join":
        S.modal = { kind: "mustjoin", channels: m.channels || [] };
        haptic("medium");
        render();
        break;
      case "task_done":
        if (S.wallet) S.wallet.balance = m.balance;
        toast(t("task_got", { n: fmt(m.reward) }));
        haptic("success");
        render();
        break;
      case "error": onError(m); break;
      default: break;
    }
  }

  // ---------- turnirlar ----------
  let tourUsed = false;
  function cleanTour(s) {
    const m = String(s).toUpperCase().match(/(?:TOUR_|TOUR=)?([A-Z0-9]{8})\s*$/);
    return m ? m[1] : "";
  }
  function openTour(id) {
    S.screen = "tour";
    S.tourId = id;
    if (!S.tour || S.tour.id !== id) S.tour = null;
    send({ type: "tour", id });
    render();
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
    render();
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
  function tourLink(id) {
    const { bot, app } = S.config;
    if (bot && app) return `https://t.me/${bot}/${app}?startapp=tour_${id}`;
    if (bot) return `https://t.me/${bot}?start=tour_${id}`;
    return `${location.origin}${location.pathname}?tour=${id}`;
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
    if (tr.status === "registering") return `<span data-tour-left="${tr.id}">${esc(t("tour_starts", { t: leftText(tourLeft(tr)) }))}</span>`;
    if (tr.status === "running") {
      const cur = tr.rounds.findIndex((r) => r.some((m) => m.winner == null));
      return `${esc(t("tour_running"))} · ${esc(roundName(Math.max(0, cur), tr.rounds.length))}`;
    }
    if (tr.status === "finished") return esc(t("tour_champion", { name: tourName(tr, tr.champion) }));
    return esc(t("tour_cancelled"));
  }

  function toursScreen() {
    const list = S.tours;
    let body;
    if (!list) body = `<div class="empty"><div class="spinner" style="margin:0 auto"></div></div>`;
    else if (!list.length) body = `<div class="empty">${esc(t("tours_empty"))}</div>`;
    else body = `<div class="list">${list.map((x) => `<button class="row tour-row ${x.status}" data-act="tour-open" data-v="${esc(x.id)}">
        <div class="t-ico">${x.official ? "🏆" : "🎯"}</div>
        <div class="grow"><b>${esc(x.name)}</b>
        <small>${esc(gameName(x.game))} · ${esc(t("tour_players", { n: x.players.length, m: x.size }))} · ${statusLine(x)}</small></div>
        ${x.fee ? coin(x.fee, x.fee > balance() ? "poor" : "") : `<span class="badge green">${esc(t("tour_free"))}</span>`}
        ${x.official ? `<span class="badge gold">${esc(t("tour_official"))}</span>` : ""}</button>`).join("")}</div>`;
    return `<div class="screen wide">${backBar(t("tours"), `<button class="iconbtn" data-act="tours" aria-label="${esc(t("refresh"))}">${ART.icon("refresh")}</button>`)}
      <p class="tip">${esc(t("tours_hint"))}</p>${body}
      <button class="btn gold" data-act="tour-new">${esc(t("tour_new"))}</button></div>`;
  }

  function bracketHtml(tr) {
    const total = tr.rounds.length;
    const name = (id) => (id == null ? `<i class="muted">${esc(t("tour_tbd"))}</i>` : esc(tourName(tr, id)) + (id === S.me.id ? " ★" : ""));
    return `<div class="bracket">${tr.rounds.map((round, r) => `<div class="col"><div class="col-h">${esc(roundName(r, total))}</div>
      ${round.map((m) => `<div class="match ${m.code && m.winner == null ? "live" : ""}">
        ${[m.a, m.b].map((p) => `<div class="pl ${m.winner != null && p === m.winner ? "win" : m.winner != null && p != null ? "out" : ""}">${name(p)}</div>`).join("")}
        ${m.walkover && (m.a != null && m.b != null) ? `<span class="wo">${esc(t("tour_walkover"))}</span>` : ""}</div>`).join("")}</div>`).join("")}</div>`;
  }

  function tourScreen() {
    const tr = S.tour;
    if (!tr) return `<div class="screen">${backBar(t("tours"))}<div class="empty"><div class="spinner" style="margin:0 auto"></div></div></div>`;
    const joined = tr.players.some((p) => p.id === S.me.id);
    const creator = tr.creator === S.me.id;
    const btns = [];
    const mm = myMatch(tr);
    if (mm) btns.push(`<button class="btn gold big" data-act="join" data-v="${esc(mm.m.code)}">${esc(t("tour_play"))}</button>`);
    if (tr.status === "registering") {
      if (!joined) btns.push(`<button class="btn gold big" data-act="tour-join" ${tr.players.length >= tr.size || tr.fee > balance() ? "disabled" : ""}>${esc(t("tour_join"))}${tr.fee ? " · " + short(tr.fee) : ""}</button>`);
      btns.push(`<button class="btn" data-act="tour-invite">${esc(t("tour_invite"))}</button>`);
      const row = [];
      if (joined) row.push(`<button class="btn ghost" data-act="tour-leave">${esc(t("tour_leave"))}</button>`);
      if (creator || S.admin) {
        row.push(`<button class="btn ghost" data-act="tour-start" ${tr.players.length < 2 ? "disabled" : ""}>${esc(t("tour_start"))}</button>`);
        row.push(`<button class="btn ghost red-t" data-act="tour-cancel">${esc(t("tour_cancel"))}</button>`);
      }
      if (row.length) btns.push(`<div class="row2">${row.join("")}</div>`);
    }
    const head = `<div class="panel tour-head ${tr.status}">
      <div class="t-top"><span class="badge ${tr.official ? "gold" : ""}">${esc(t(tr.official ? "tour_official" : "tour_private"))}</span>
        <span class="muted small">${esc(gameName(tr.game))} · ${esc(t("tour_players", { n: tr.players.length, m: tr.size }))}</span></div>
      <div class="t-name">${esc(tr.name)}</div>
      <div class="t-status">${statusLine(tr)}${tr.status === "registering" ? ` <small class="muted">${esc(t("tour_starts_full"))}</small>` : ""}</div>
      <div class="t-money"><div><small class="muted">${esc(t("tour_fee"))}</small>${tr.fee ? coin(tr.fee) : `<b>${esc(t("tour_free"))}</b>`}</div>
        <div><small class="muted">${esc(t("tour_pool"))}</small>${coin(tr.pool + tr.bonus)}</div></div>
      ${joined && tr.status === "registering" ? `<div class="badge green">${esc(t("tour_you_in"))}</div>` : ""}
      <small class="muted">${esc(t("tour_by", { name: tr.creator_name }))}</small></div>`;
    const prizes = tr.payouts && tr.payouts.length
      ? `<div class="standings">${tr.payouts.map((p, i) => `<div class="st ${p[0] === S.me.id ? "self" : ""}"><span class="pl">${i === 0 ? "🥇" : i === 1 ? "🥈" : "🥉"}</span><span class="grow">${esc(tourName(tr, p[0]))}</span>${coin(p[1])}</div>`).join("")}</div>`
      : `<div class="muted small center">${esc(t("tour_prize_rule"))}</div>`;
    const body = tr.rounds.length ? `<div class="lbl muted small">${esc(t("tour_bracket"))}</div>${bracketHtml(tr)}`
      : `<div class="lbl muted small">${esc(t("tour_list"))}</div><div class="seats">${tr.players.map((p) => `<div class="seat filled"><div class="ava">${initial(p.name)}</div><div class="grow"><b>${esc(p.name)}${p.id === S.me.id ? ` (${esc(t("you"))})` : ""}</b></div></div>`).join("")}</div>`;
    return `<div class="screen wide">${backBar(t("tours"), `<button class="iconbtn" data-act="tour-refresh" aria-label="${esc(t("refresh"))}">${ART.icon("refresh")}</button>`)}
      <div class="two"><div class="list">${head}${btns.join("")}<div class="lbl muted small">${esc(t("tour_prizes"))}</div>${prizes}</div><div class="list">${body}</div></div></div>`;
  }

  function tourCreateSheet() {
    const s = S.tourSet;
    const fees = [0, 100, 500, 1000, 5000];
    const parts = [`<h2>${esc(t("tour_new"))}</h2>`];
    parts.push(`<div class="field"><div class="lbl">${esc(t("choose_game"))}</div>${seg("t_game", ["bura", "durak"], s.game, gameName, null, "topt")}</div>`);
    parts.push(`<div class="field"><div class="lbl">${esc(t("tour_size"))}</div>${seg("t_size", [4, 8, 16, 32], s.size, null, null, "topt")}</div>`);
    parts.push(`<div class="field"><div class="lbl">${esc(t("tour_fee"))}</div>${seg("t_fee", fees, s.fee, (v) => (v ? short(v) : t("tour_free")), (v) => v > balance() && !s.official, "topt")}</div>`);
    parts.push(`<div class="field grid3"><div class="lbl">${esc(t("tour_delay"))}</div>${seg("t_delay", [5, 15, 30, 60, 180, 720], s.delay, delayName, null, "topt")}</div>`);
    parts.push(`<div class="field"><div class="lbl">${esc(t("tour_name"))}</div>${input("tname", t("tour_name_ph"))}</div>`);
    if (S.admin) {
      parts.push(`<button class="toggle ${s.official ? "on" : ""}" data-act="topt" data-k="t_official" data-v="${s.official ? "0" : "1"}" role="switch" aria-checked="${s.official}">
        <span class="txt"><b>${esc(t("tour_official"))}</b><small>${esc(t("tour_official_hint"))}</small></span><span class="knob"></span></button>`);
      if (s.official) parts.push(`<div class="field"><div class="lbl">${esc(t("tour_bonus"))}</div>${input("tbonus", "0", "number")}</div>`);
    }
    parts.push(`<div class="muted small">${esc(t("tour_prize_rule"))}</div>`);
    parts.push(`<div class="btns"><button class="btn" data-act="close">${esc(t("back"))}</button><button class="btn gold" data-act="tour-create">${esc(t("tour_new"))}</button></div>`);
    return parts.join("");
  }

  function tourMatchSheet(m) {
    const left = Math.max(0, m.m.join_in_s - Math.floor((Date.now() - m.at) / 1000));
    return `<div class="result-hero">🏆 ${esc(t("tour_match_title"))}</div>
      <div class="center"><b>${esc(m.m.name)}</b></div>
      <div class="txt center" data-match-left>${esc(t("tour_match_text", { stage: roundName(m.m.round, m.m.rounds), name: m.m.opponent, s: left }))}</div>
      <div class="btns"><button class="btn" data-act="close">${esc(t("back"))}</button>
      <button class="btn gold" data-act="tour-go" data-v="${esc(m.m.code)}">${esc(t("tour_play"))}</button></div>`;
  }

  function onError(m) {
    if (m.code === "auth" && !S.me) {
      S.authError = m.message || t("e_auth");
      render();
      return;
    }
    if (S.busy && (m.req === undefined || m.req === S.busy.req)) S.busy = null;
    if (m.code === "stale" || m.code === "duplicate") { render(); return; }
    if (S.pendingJoin && m.req === undefined && ["not_found", "full", "started", "bot_table", "limit", "funds", "unavailable", "not_member"].includes(m.code)) {
      const silent = S.pendingJoin.silent;
      if (S.table && S.table.code === S.pendingJoin.code) clearTable();
      if (silent || S.pendingJoin.code === store.get("table")) store.del("table");
      S.pendingJoin = null;
      if (!silent && !(m.code === "not_member" && S.modal && S.modal.kind === "mustjoin")) toast(errText(m), true);
      render();
      return;
    }
    // Majburiy kanal oynasi o'zi tushuntiradi.
    if (m.code === "not_member" && S.modal && S.modal.kind === "mustjoin") { render(); return; }
    haptic("error");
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
    store.del("table");
    if (S.modal && (S.modal.kind === "result" || S.modal.kind === "leave")) S.modal = null;
    S.screen = "home";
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
    tbl._at = performance.now();
    const last = inbox.length ? inbox[inbox.length - 1].t : S.table;
    if (last && last.code !== tbl.code) flowReset();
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
    const prev = S.table && S.table.code === tbl.code ? S.table : null;
    if (S.pendingJoin && S.pendingJoin.code === tbl.code) S.pendingJoin = null;
    if (!prev) {
      S.sel = [];
      S.resultFor = null;
      S.queued = null;
      S.bubbles = {};
      S.streak = null;
    }
    S.table = tbl;
    S.shownAt = performance.now();
    S.tableAt = Date.now() - (S.shownAt - (tbl._at || S.shownAt));
    preloadCards();
    store.set("table", tbl.code);
    if (S.busy && (tbl.rev > S.busy.rev || tbl.your_req >= S.busy.req)) S.busy = null;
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

    // Tanlangan kartalar hali qo'lda bo'lsa qoladi.
    const hand = myHand(tbl);
    S.sel = S.sel.filter((c) => hand.includes(c));

    const mine = isMyTurn(tbl) && !(prev && isMyTurn(prev));
    if (mine) { haptic("turn"); sfx("turn"); }
    const over = tbl.stage === "finished" && S.resultFor !== tbl.code + tbl.rev;
    if (over) {
      if (!S.resultFor) gameOver(tbl);
      S.resultFor = tbl.code + tbl.rev;
    } else if (tbl.stage !== "finished") {
      S.resultFor = null;
      if (S.modal && S.modal.kind === "result") S.modal = null;
    }
    render();
    if (mine && window.FX) FX.nudge($app.querySelectorAll("[data-hand] .card:not(.sel)"));
  }
  function iWon(tbl) {
    if (tbl.you == null) return false;
    const v = durakView(tbl);
    if (v) return v.loser != null && v.loser !== tbl.you;
    const st = (buraView(tbl) || {}).standings || [];
    return !!st.length && st[0].seats.includes(tbl.you);
  }
  // O'yin tugadi (oxirgi qo'l ko'rsatilib bo'lgach): natija oynasi, g'alaba ohangi, konfetti va tangalar.
  function gameOver(tbl) {
    S.modal = { kind: "result", at: Date.now() };
    store.set("games", (store.get("games") || 0) + 1);
    const won = iWon(tbl);
    haptic(won ? "success" : "medium");
    setTimeout(() => { sfx(won ? "win" : "lose"); if (won && window.FX) FX.confetti(110); }, 150);
    const gain = tbl.result && tbl.you != null ? tbl.result[tbl.you] : 0;
    if (gain > 0 && window.FX) setTimeout(() => { const el = $modal.querySelector(".result-coins"); if (el) { FX.coins(el, null, 18); sfx("coin"); } }, 600);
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
  const initial = (name) => esc((name || "?").trim().charAt(0).toUpperCase() || "?");
  const gameName = (g) => t(g === "durak" ? "durak" : "bura");

  function inviteLink(code) {
    const { bot, app } = S.config;
    if (bot && app) return `https://t.me/${bot}/${app}?startapp=join_${code}`;
    if (bot) return `https://t.me/${bot}?start=join_${code}`;
    return `${location.origin}${location.pathname}?join=${code}`;
  }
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
  if (tg && tg.onEvent) tg.onEvent("shareMessageFailed", () => { const f = S.shareFallback; S.shareFallback = null; if (f) f(); });

  function cleanCode(s) {
    const m = String(s).toUpperCase().match(/(?:JOIN_|JOIN=)?([A-Z0-9]{6})\s*$/);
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
    const req = Math.max(tbl.your_req || 0, S.lastReq) + 1;
    S.lastReq = req;
    if (!send({ type: "action", code: tbl.code, rev: tbl.rev, req, move })) {
      toast(t("offline"), true);
      return;
    }
    S.busy = { req, rev: tbl.rev, cards: moveCards(move) };
    haptic("medium");
    const busy = S.busy;
    setTimeout(() => { if (S.busy === busy) { S.busy = null; render(); } }, 6000);
    render();
  }

  const moveCards = (m) => m.cards || (m.action && (m.action.attack || m.action.transfer || (m.action.beat && [m.action.beat.with]))) || [];

  // ---------- xabarlar ----------
  let toastTimer = 0;
  function toast(text, err) {
    $toast.textContent = text;
    $toast.className = "show" + (err ? " err" : "");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { $toast.className = ""; }, 2600);
  }

  // ---------- chizish ----------
  // Ekran HTML matni va uning belgisi. Belgi o'zgarmasa sahifada faqat farqi yangilanadi (dom.js).
  function view() {
    if (S.authError) return ["auth", authScreen()];
    if (!initData()) return ["tg", openInTelegram()];
    if (!S.me) return ["splash", splash()];
    const tbl = S.table;
    if (tbl && tbl.stage === "waiting") return ["wait:" + tbl.code, waitingRoom(tbl)];
    if (tbl) return ["game:" + tbl.code, gameScreen(tbl)];
    const f = { open: openTablesScreen, create: createScreen, shop: shopScreen, tasks: tasksScreen, league: leagueScreen, tours: toursScreen, tour: tourScreen, admin: S.admin && adminScreen }[S.screen];
    return f ? [S.screen, f()] : ["home", homeScreen()];
  }
  const netbar = () => (S.me && S.conn !== "open" ? `<div class="netbar" data-key="net">${esc(t("offline"))}</div>` : "");

  function render() {
    document.documentElement.lang = lang;
    let [id, html] = view();
    const game = id.startsWith("game:");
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
        if (be && bal != null && S.shownBal != null && S.shownBal !== bal) FX.countTo(be, S.shownBal, bal, fmt);
        if (bal != null) S.shownBal = bal;
      }
      if (ch === 2) $app.scrollTop = 0, window.scrollTo(0, 0);
    }
    if (S.table) comboAnnounce(S.table);
    renderModal();
    syncTelegram();
    tick();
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

  function splash() {
    return `<div class="splash">${ART.logo(LOGO)}<div class="spinner"></div><div class="muted">${esc(t("connecting"))}</div></div>`;
  }

  function authScreen() {
    return `<div class="splash">${ART.logo(LOGO)}<p class="muted">${esc(t("e_auth"))}</p>
      ${tg ? `<button class="btn gold" data-act="close-app" style="max-width:260px">${esc(t("back"))}</button>` : ""}</div>`;
  }

  function openInTelegram() {
    const bot = S.config.bot;
    return `<div class="splash">${ART.logo(LOGO)}<div class="tagline">Bura · Durak</div>
      <h2>${esc(t("open_tg_title"))}</h2><p class="muted" style="max-width:320px">${esc(t("open_tg_text"))}</p>
      ${bot ? `<a class="btn gold" style="max-width:260px;text-decoration:none" href="https://t.me/${esc(bot)}">${esc(t("open_bot"))}</a>` : ""}</div>`;
  }

  function langSwitch() {
    return `<div class="seg lang" role="group">${LANGS.map((l) => `<button class="${l === lang ? "on" : ""}" data-act="lang" data-v="${l}">${l.toUpperCase()}</button>`).join("")}</div>`;
  }

  const I = (k) => `<i class="ico">${ART.icon(k)}</i>`;
  const LOGO = ["tulki", "lochin", "minor", "qalqon"].includes(query.get("logo")) ? query.get("logo") : "qalqon";

  // Bosh sahifa: logo, ikki katta tugma, pastda dumaloq belgilar (Burkozel tartibida, o'z ko'rinishimiz).
  function homeScreen() {
    const scatter = [["AS", "left:-3%;top:16%;transform:rotate(-18deg)"], ["b", "left:6%;top:52%;transform:rotate(12deg)"],
      ["QH", "right:-2%;top:40%;transform:rotate(16deg)"], ["10D", "left:13%;bottom:-30%;transform:rotate(-8deg)"], ["KC", "right:13%;bottom:-32%;transform:rotate(9deg)"]]
      .map(([c, st]) => c === "b" ? `<i class="b" style="${st}"></i>` : `<i style="${st};background-image:url(assets/cards/${c}.webp?v=${CARD_V})"></i>`).join("");
    const game = (g, label) => `<button class="${S.game === g ? "on" : ""}" data-act="game" data-v="${g}">${esc(label)}</button>`;
    const it = (act, ico, label, extra) => `<div class="it"><button class="rbtn" data-act="${act}" aria-label="${esc(label)}">${ART.icon(ico)}${extra || ""}</button><span>${esc(label)}</span></div>`;
    const dailyDot = S.wallet && S.wallet.daily_ready ? `<span class="dot"></span>` : "";
    const questDot = S.questReady ? `<span class="dot"></span>` : "";
    return `<div class="home">
      <div class="scatter">${scatter}</div>
      <div class="home-top">
        <button class="who" data-act="shop" aria-label="${esc(t("profile"))}"><div class="ava" style="width:34px;height:34px;font-size:15px">${initial(S.me.name)}</div>
          <span><b>${esc(S.me.name)}</b>${S.profile ? `<small class="lvl">${esc(t("level"))} ${S.profile.level}</small>` : ""}</span></button>
        <div class="gamesw" role="group">${game("bura", t("bura"))}${game("durak", t("durak"))}</div>
        <div class="tr"><button class="chip" data-bal data-act="wallet" aria-label="${esc(t("wallet"))}">${S.wallet ? coin(S.wallet.balance) : "—"}<span class="plus" data-act="tasks" role="button" aria-label="${esc(t("tasks"))}">+</span></button>
          <button class="rbtn" data-act="settings" aria-label="${esc(t("settings"))}">${ART.icon("settings")}</button></div>
      </div>
      <div class="brand">${ART.logo(LOGO)}</div>
      <div class="main">
        <button class="pill gold" data-act="setup" data-v="bot">${I("bot")}${esc(t("play_bot"))}</button>
        <button class="pill" data-act="open-list">${I("users")}${esc(t("online"))}</button>
      </div>
      <p class="tip">${esc(t(S.game === "durak" ? "tip_durak" : "tip_bura"))}</p>
      <div class="icons">
        <div class="grp">${it("daily", "gift", t("calendar"), dailyDot)}${it("shop", "wallet", t("shop"))}${it("tours", "trophy", t("tours"))}${it("league", "league", t("league"))}${it("tasks", "tasks", t("tasks"), questDot)}${it("rules", "rules", t("rules"))}
          ${S.admin ? it("admin", "admin", t("admin_panel")) : ""}</div>
      </div>
    </div>`;
  }

  // Onlayn zal: chapda reyting, o'ngda ochiq stollar yoki turnirlar, pastda katta yashil «Stol ochish».
  function openTablesScreen() {
    const tab = S.lobbyTab || "tables";
    const list = S.openList;
    let body;
    if (tab === "tours") {
      const tl = S.tours;
      body = !tl ? `<div class="empty"><div class="spinner" style="margin:0 auto"></div></div>`
        : !tl.length ? `<div class="empty">${esc(t("tours_empty"))}</div>`
        : tl.map((x) => `<button class="trow tour-row ${x.status}" data-act="tour-open" data-v="${esc(x.id)}">
            <div class="ava" style="--ac1:#c8962e;--ac2:#5a3a10">${x.official ? "🏆" : "🎯"}</div>
            <div class="grow"><b>${esc(x.name)}</b><small>${esc(gameName(x.game))} · ${esc(t("tour_players", { n: x.players.length, m: x.size }))} · ${statusLine(x)}</small></div>
            ${x.fee ? `<span class="stake">${coin(x.fee, x.fee > balance() ? "poor" : "")}</span>` : `<span class="badge green">${esc(t("tour_free"))}</span>`}</button>`).join("");
    } else if (!list) body = `<div class="empty"><div class="spinner" style="margin:0 auto"></div></div>`;
    else if (!list.length) body = `<div class="empty">${esc(t("no_open"))}</div>`;
    else {
      body = list.map((x) => `<button class="trow" data-act="join" data-v="${esc(x.code)}">
        <div class="ava">${initial(x.host)}</div>
        <div class="grow"><b>${esc(x.host)}</b>
        <small><span class="seats-n">${ART.icon("users")} ${x.seated}/${x.players}</span> · ${esc(gameName(x.game))}${x.game === "bura" ? `${x.teams ? ` · <b class="gold">${esc(t("teams_short"))}</b>` : ""} · ${esc(t("limit", { n: x.penalty_limit }))}` : x.passing ? ` · ${esc(t("passing"))}` : ""}</small></div>
        <span class="stake">${x.stake ? coin(x.stake, x.stake > balance() ? "poor" : "") : `<span class="badge green">${esc(t("stake_free"))}</span>`}</span></button>`).join("");
    }
    const L = S.league && S.league.game === S.leagueGame ? S.league : null;
    let lg = `<div class="empty"><div class="spinner" style="margin:0 auto"></div></div>`;
    if (L) {
      const me = L.me;
      lg = `<button class="lg-mini" data-act="league" style="width:100%;text-align:left"><span class="ic">${LEAGUE_ICON[me.league]}</span>
          <span><b>${esc(t("lg_" + me.league))}</b><br><small class="muted">${me.games ? esc(t("lg_rank", { n: me.rank, g: me.games, w: me.wins })) : esc(t("lg_no_games"))}</small></span>
          <span class="r">${me.rating}</span></button>
        ${L.top.length ? L.top.map((r) => `<div class="lrow ${r.id === S.me.id ? "self" : ""}"><span class="rk">${r.rank}</span><span>${LEAGUE_ICON[r.league]}</span>
          <span class="nm">${esc(r.name)}</span><span class="pt">${r.rating}</span></div>`).join("") : `<div class="empty">${esc(t("lg_empty"))}</div>`}`;
    }
    const tabBtn = (k, label, act) => `<button class="${k ? "on" : ""}" data-act="${act}">${esc(label)}</button>`;
    return `<div class="lobby">
      <div class="topbar">
        <button class="rbtn" data-act="home" aria-label="${esc(t("back"))}">${ART.icon("back")}</button>
        <h2>${esc(t("online"))} · ${esc(gameName(S.game))}</h2>
        <button class="chip" data-bal data-act="wallet" aria-label="${esc(t("wallet"))}">${S.wallet ? coin(S.wallet.balance) : "—"}<span class="plus" data-act="tasks" role="button" aria-label="${esc(t("tasks"))}">+</span></button>
      </div>
      <div class="cols">
        <div class="frame col tb">
          <div class="tabs2">${tabBtn(tab === "tables", t("lobby_tables"), "lobby-tables")}${tabBtn(tab === "tours", t("tours"), "lobby-tours")}</div>
          <div class="body">${body}</div>
        </div>
        <div class="frame col lg">
          <div class="tabs2">${["bura", "durak"].map((g) => tabBtn(S.leagueGame === g, `${t("lobby_rating")} · ${gameName(g)}`, "lobby-lg-" + g)).join("")}</div>
          <div class="body">${lg}</div>
        </div>
      </div>
      <div class="foot">
        <button class="btn slim ghost lbl" data-act="${tab === "tours" ? "lobby-tours" : "open-list"}">${I("refresh")}<span>${esc(t("refresh"))}</span></button>
        <button class="btn slim ghost lbl" data-act="code">${I("key")}<span>${esc(t("join_code"))}</span></button>
        ${tab === "tours" ? `<button class="btn gold big" data-act="tour-new">${I("trophy")}${esc(t("tour_new"))}</button>`
          : `<button class="btn green big" data-act="setup" data-v="online">${I("plus")}${esc(t("create_title"))}</button>`}
      </div>
    </div>`;
  }

  // Stol ochish: bitta ekranda tikish surgichi, o'yinchilar soni, sozlamalar va «Yaratish».
  function playerCard(n, on) {
    const faces = Array.from({ length: n }, () => ART.icon("user")).join("");
    return `<button class="pcard ${on ? "on" : ""}" data-act="opt" data-k="players" data-v="${n}" aria-pressed="${on}">
      <span class="faces">${faces}</span><b>${esc(t("players_n", { n }))}</b></button>`;
  }
  function check(name, on, title, hint, off) {
    return `<button class="check ${on ? "on" : ""}" data-act="opt" data-k="${name}" data-v="${on ? "0" : "1"}" role="checkbox" aria-checked="${on}" ${off ? "disabled" : ""}>
      <span class="box"></span><span>${esc(title)}${hint ? `<small>${esc(hint)}</small>` : ""}</span></button>`;
  }
  function stakeSlider(current) {
    const bal = balance();
    const idx = Math.max(0, STAKES.indexOf(current));
    const pct = (idx / (STAKES.length - 1)) * 100;
    return `<div class="slider"><div class="sl-h">${esc(t("stake"))}: <b>${coin(current || STAKES[0])}</b></div><div class="ticks">${STAKES.map((v) => `<span class="${v === current ? "on" : v > bal ? "off" : ""}">${short(v)}</span>`).join("")}</div>
      <div class="track"><span class="fill" style="width:calc(${pct}% * .94 + 13px)"></span>${STAKES.map((v) => `<button class="${v === current ? "on" : ""}" data-act="opt" data-k="stake" data-v="${v}" ${v > bal ? "disabled" : ""} aria-label="${fmt(v)}"></button>`).join("")}</div></div>`;
  }
  function createScreen() {
    const s = S.setup;
    // Tanlangan tikish hamyondan katta bo'lsa, qurbi yetadigan eng kattasi olinadi.
    const affordable = STAKES.filter((v) => v <= balance());
    const stake = affordable.includes(s.stake) ? s.stake : affordable.length ? affordable.filter((v) => v <= (s.stake || 0)).pop() || affordable[0] : 0;
    const opts = [];
    if (S.game === "bura") opts.push(check("closed_discards", s.closed_discards, t("closed_discards"), t("closed_hint")));
    else opts.push(check("passing", s.passing, t("passing"), t("passing_hint")));
    if (S.game === "bura" && s.players === 4) opts.push(check("teams", s.teams, t("teams"), t("teams_hint")));
    opts.push(check("friends", s.mode === "friends", t("only_friends"), t("only_friends_hint")));
    const limit = S.game === "bura" ? `<div class="roundsel"><span class="lbl">${esc(t("penalty_limit"))}</span>${[6, 8, 12].map((n) => `<button class="${s.penalty_limit === n ? "on" : ""}" data-act="opt" data-k="penalty_limit" data-v="${n}">${n}</button>`).join("")}</div>` : `<span></span>`;
    return `<div class="create">
      <div class="title"><button class="rbtn" data-act="open-list" aria-label="${esc(t("back"))}">${ART.icon("back")}</button>
        <h2><span class="suits">♦<span class="k">♣</span></span>${esc(t("create_title"))} · ${esc(gameName(S.game))}<span class="suits">♥<span class="k">♠</span></span></h2>
        <button class="rbtn" data-act="rules" aria-label="${esc(t("rules"))}">?</button></div>
      <div class="grid">
        ${stakeSlider(stake)}
        <div class="pcards">${[2, 3, 4].map((n) => playerCard(n, s.players === n)).join("")}</div>
        <div class="checks">${opts.join("")}</div>
        <div class="bottom">${limit}${stake ? `<button class="btn green big" data-act="create">${esc(t("create"))} · ${short(stake)}</button>` : `<button class="btn gold big" data-act="tasks">${esc(t("get_coins"))}</button>`}</div>
      </div>
      <div class="muted small center">${esc(t("stake_hint"))}</div>
    </div>`;
  }

  function backBar(title, extra) {
    return `<div class="bar"><button class="iconbtn" data-act="home" aria-label="${esc(t("back"))}">${ART.icon("back")}</button><h2>${esc(title)}</h2>${extra || ""}</div>`;
  }

  function tasksScreen() {
    const list = S.tasks;
    let body;
    if (!list) body = `<div class="empty"><div class="spinner" style="margin:0 auto"></div></div>`;
    else if (!list.length) body = `<div class="empty">${esc(t("no_tasks"))}</div>`;
    else body = `<div class="list">${list.map((x) => `<div class="row task ${x.done ? "done" : ""}">
        <div class="grow"><b>${esc(x.title)}</b><small>${esc(t(x.kind === "channel" ? "task_channel" : "task_group"))} · ${coin(x.reward)}</small></div>
        ${x.done ? `<span class="badge green">${esc(t("task_done"))}</span>`
          : `<button class="btn slim" data-act="task-open" data-v="${esc(x.link)}">${esc(t(x.kind === "channel" ? "subscribe" : "join_group"))}</button>
             <button class="btn slim gold" data-act="task-check" data-v="${x.id}">${esc(t("check"))}</button>`}
      </div>`).join("")}</div>`;
    const cal = S.wallet ? `<button class="frame pad cal-mini" data-act="daily">${I("gift")}<span class="grow"><b>${esc(t("calendar"))}</b><br>
        <small class="muted">${esc(t("day_of", { n: S.wallet.daily_day }))}</small></span>
        ${S.wallet.daily_ready ? `<span class="btn slim green">+${fmt(S.wallet.daily_amount)}</span>` : `<span class="badge green">✓</span>`}</button>` : "";
    return `<div class="screen wide">${backBar(t("tasks"))}<div class="two"><div class="list">${cal}${questsBlock()}</div>
      <div class="list"><h3 class="sec">${esc(t("subs_title"))}</h3><p class="tip">${esc(t("tasks_hint"))}</p>${body}</div></div></div>`;
  }

  function questTitle(id) {
    const q = (S.quests || []).find((x) => x.id === id);
    return t("q_" + id, { n: q ? q.goal : "" });
  }
  function questLeft() {
    const s = Math.max(0, Math.floor(((S.questsAt || 0) - Date.now()) / 1000));
    return t("hm", { h: Math.floor(s / 3600), m: Math.floor((s % 3600) / 60) });
  }
  // Kundalik vazifalar: har kuni Toshkent vaqti bilan 00:00 da yangilanadi.
  function questsBlock() {
    const qs = S.quests;
    if (!qs) return "";
    const rows = qs.map((q) => {
      const ready = !q.claimed && q.progress >= q.goal;
      const pct = Math.round((100 * Math.min(q.progress, q.goal)) / q.goal);
      const act = q.claimed ? `<span class="badge green">✓</span>`
        : ready ? `<button class="btn slim gold" data-act="quest-claim" data-v="${esc(q.id)}">${esc(t("claim"))} +${short(q.reward)}</button>`
        : `<span class="qreward">${coin(q.reward)}</span>`;
      return `<div class="row quest ${q.claimed ? "done" : ready ? "ready" : ""} ${q.id === "all" ? "bonus" : ""}">
        <div class="grow"><b>${esc(t("q_" + q.id, { n: q.goal }))}</b>
          <div class="qbar"><i style="width:${pct}%"></i><span>${Math.min(q.progress, q.goal)}/${q.goal}</span></div></div>${act}</div>`;
    }).join("");
    return `<div class="quests"><div class="qhead"><h3 class="sec">${esc(t("daily_quests"))}</h3><small class="muted">${esc(t("quests_reset", { t: questLeft() }))}</small></div>${rows}</div>`;
  }

  // ---------- liga ----------
  const LEAGUE_ICON = { bronze: "🥉", silver: "🥈", gold: "🥇", platinum: "💠", diamond: "💎", master: "👑" };
  function leagueScreen() {
    const L = S.league;
    const tabs = `<div class="seg tabs">${["bura", "durak"].map((g) => `<button class="${S.leagueGame === g ? "on" : ""}" data-act="league-game" data-v="${g}">${esc(gameName(g))}</button>`).join("")}</div>`;
    if (!L || L.game !== S.leagueGame) return `<div class="screen">${backBar(t("league"))}${tabs}<div class="empty"><div class="spinner" style="margin:0 auto"></div></div></div>`;
    const me = L.me;
    const days = Math.max(1, Math.ceil(L.ends_in_s / 86400));
    const next = L.leagues.find((x) => x.from > me.rating);
    const card = `<div class="panel league-card"><div class="lg-icon">${LEAGUE_ICON[me.league]}</div>
      <div class="grow"><b>${esc(t("lg_" + me.league))}</b><div class="big-r">${me.rating}</div>
      <small class="muted">${me.games ? esc(t("lg_rank", { n: me.rank, g: me.games, w: me.wins })) : esc(t("lg_no_games"))}</small>
      ${next ? `<small class="muted">${esc(t("lg_next", { l: t("lg_" + next.league), n: next.from - me.rating }))}</small>` : ""}</div></div>`;
    const season = `<div class="muted small center">${esc(t("lg_season", { n: L.season, d: days }))}</div>`;
    const ladder = `<div class="ladder">${L.leagues.map((x) => `<div class="step ${x.league === me.league ? "on" : ""}"><span>${LEAGUE_ICON[x.league]}</span><b>${esc(t("lg_" + x.league))}</b><small>${x.from || ""}${x.from ? "+" : ""}</small>${x.reward ? coin(x.reward) : `<small class="muted">—</small>`}</div>`).join("")}</div>
      <div class="muted small center">${esc(t("lg_rules"))}</div>`;
    const top = L.top.length ? `<div class="list board">${L.top.map((r) => `<div class="row ${r.id === S.me.id ? "self" : ""}"><span class="rk">${r.rank}</span>
        <div class="grow"><b>${esc(r.name)}</b><small>${LEAGUE_ICON[r.league]} ${esc(t("lg_" + r.league))} · ${esc(t("lg_gw", { g: r.games, w: r.wins }))}</small></div><span class="cnt">${r.rating}</span></div>`).join("")}</div>`
      : `<div class="empty">${esc(t("lg_empty"))}</div>`;
    return `<div class="screen wide">${backBar(t("league"))}${tabs}<div class="two"><div class="list">${card}${season}${ladder}</div>
      <div class="frame pad list"><div class="lbl muted small">${esc(t("lg_top"))}</div>${top}</div></div></div>`;
  }

  // ---------- admin panel ----------
  function input(name, placeholder, type) {
    return `<input class="code-input small-input" data-bind="${name}" type="${type || "text"}" value="${esc(S.form[name] || "")}" placeholder="${esc(placeholder)}" autocomplete="off" spellcheck="false">`;
  }

  function adminScreen() {
    const p = S.panel;
    const tabs = ["stats", "admins", "channels"];
    const head = `<div class="seg tabs" role="tablist">${tabs.map((k) => `<button class="${S.adminTab === k ? "on" : ""}" data-act="admin-tab" data-v="${k}">${esc(t("adm_" + k))}</button>`).join("")}</div>`;
    let body = `<div class="empty"><div class="spinner" style="margin:0 auto"></div></div>`;
    if (p && S.adminTab === "stats") body = adminStats(p.stats);
    else if (p && S.adminTab === "admins") body = adminAdmins(p);
    else if (p) body = adminChannels(p.channels);
    return `<div class="screen wide admin">${backBar(t("admin_panel"), `<button class="iconbtn" data-act="admin" aria-label="${esc(t("refresh"))}">${ART.icon("refresh")}</button>`)}${head}${body}</div>`;
  }

  function adminStats(s) {
    const tile = (k, v, isCoin) => `<div class="tile-stat"><div class="v">${isCoin ? coin(v) : fmt(v)}</div><div class="k">${esc(t("st_" + k))}</div></div>`;
    return `<div class="stats">
      ${tile("online", s.online)}${tile("tables", s.tables)}
      ${tile("players", s.players)}${tile("players_new_24h", s.players_new_24h)}
      ${tile("active_24h", s.active_24h)}${tile("active_7d", s.active_7d)}
      ${tile("games_24h", s.games_24h)}${tile("games_total", s.games_total)}
      ${tile("stake_games_24h", s.stake_games_24h)}${tile("tasks_24h", s.tasks_24h)}
      ${tile("commission_24h", s.commission_24h, true)}${tile("commission_total", s.commission_total, true)}
      ${tile("coins_wallets", s.coins_wallets, true)}${tile("coins_held", s.coins_held, true)}
      ${tile("minted_total", s.minted_total, true)}${tile("tasks_total", s.tasks_total)}
    </div>`;
  }

  function personLine(x) {
    return `<b>${esc(x.name)}</b><small>${x.username ? "@" + esc(x.username) + " · " : ""}ID ${x.id}</small>`;
  }

  function adminAdmins(p) {
    const owner = p.role === "owner";
    const list = p.admins.map((a) => `<div class="row"><div class="grow">${personLine(a)}</div>
      ${a.owner ? `<span class="badge gold">${esc(t("owner"))}</span>` : owner ? `<button class="btn slim red" data-act="admin-remove" data-v="${a.id}">${esc(t("remove"))}</button>` : `<span class="badge">${esc(t("admin"))}</span>`}</div>`).join("");
    let add;
    if (owner) {
      const found = S.found == null ? "" : !S.found.length ? `<div class="muted small center">${esc(t("not_found_player"))}</div>`
        : S.found.map((x) => `<div class="row"><div class="grow">${personLine(x)}</div>
            ${p.admins.some((a) => a.id === x.id) ? `<span class="badge">${esc(t("admin"))}</span>` : `<button class="btn slim gold" data-act="admin-add" data-v="${x.id}">${esc(t("make_admin"))}</button>`}
            <button class="btn slim green" data-act="gift" data-v="${x.id}">${esc(t("gift_btn"))}</button>
            <button class="btn slim red" data-act="chat-ban" data-v="${x.id}">${esc(t("chat_ban"))}</button><button class="btn slim" data-act="chat-unban" data-v="${x.id}">${esc(t("chat_unban"))}</button></div>`).join("");
      add = `<div class="panel"><div class="lbl">${esc(t("players_title"))}</div>
        <div class="inline">${input("q", t("find_hint"))}<button class="btn slim gold" data-act="admin-find">${esc(t("find"))}</button></div>
        <div class="muted small">${esc(t("add_admin_hint"))}</div>
        <div class="inline">${input("gift", t("gift_amount"), "number")}</div>
        <div class="muted small">${esc(t("gift_hint"))}</div>${found}</div>`;
    } else {
      add = `<div class="muted small center">${esc(t("owner_only"))}</div>`;
    }
    return `${add}<div class="list">${list}</div>`;
  }

  function adminChannels(list) {
    const rows = list.length ? list.map((c) => `<div class="row ${c.active ? "" : "off"}">
        <div class="grow"><b>${esc(c.title)}</b><small>${esc(t(c.kind === "channel" ? "task_channel" : "task_group"))} · ${c.username ? "@" + esc(c.username) : esc(c.link)} · ${esc(t("claimed", { n: c.claimed }))}</small>
        <div class="inline">${coin(c.reward)}
          <button class="btn slim" data-act="ch-reward" data-v="${c.id}">${esc(t("change"))}</button>
          <button class="btn slim ${c.required ? "gold" : ""}" data-act="ch-required" data-v="${c.id}">${esc(t(c.required ? "required_on" : "required_off"))}</button>
          <button class="btn slim ${c.active ? "red" : "green"}" data-act="ch-toggle" data-v="${c.id}">${esc(t(c.active ? "disable" : "enable"))}</button></div></div>
      </div>`).join("") : `<div class="empty">${esc(t("no_channels"))}</div>`;
    return `<div class="panel"><div class="lbl">${esc(t("add_channel"))}</div>
      ${input("chat", "@kanal / t.me/kanal")}
      <div class="inline">${input("reward", t("reward"), "number")}<button class="btn slim gold" data-act="ch-add">${esc(t("add"))}</button></div>
      <div class="muted small">${esc(t("add_channel_hint"))}</div></div>
      <div class="list">${rows}</div>`;
  }

  function seatBadges(s) {
    const out = [];
    if (s.bot) out.push(`<span class="badge">BOT</span>`);
    else if (s.autopilot) out.push(`<span class="badge red">${esc(t("autopilot"))}</span>`);
    else if (!s.connected) out.push(`<span class="badge red">${esc(t("offline_badge"))}</span>`);
    return out.join(" ");
  }

  function waitingRoom(tbl) {
    // Sheriklikda bo'sh o'rinni bosib o'sha juftga o'tiladi (sanoq boshlanmaguncha).
    const canMove = tbl.teams && tbl.you != null && tbl.start_in_ms == null && !tbl.tour;
    const seat = (s, i) => s
      ? `<div class="wseat ${i === tbl.you ? "you" : ""}"><div class="ava ${s.bot ? "bot" : ""}">${initial(s.name)}</div><div class="nm">${esc(i === tbl.you ? t("you") : s.name)}</div>${seatBadges(s)}</div>`
      : canMove
        ? `<button class="wseat empty move" data-act="move-seat" data-v="${i}"><div class="ava">+</div><div class="nm">${esc(t("move_here"))}</div></button>`
        : `<div class="wseat empty"><div class="ava">?</div><div class="nm muted">${esc(t("empty_seat"))}<span class="dots"></span></div></div>`;
    const seats = tbl.teams
      ? [0, 1].map((k) => `<div class="team ${tbl.you != null && tbl.you % 2 === k ? "mine" : ""}"><div class="tname">${esc(t("team_n", { n: k + 1 }))}</div>
          <div class="tseats">${seat(tbl.seats[k], k)}${seat(tbl.seats[k + 2], k + 2)}</div></div>`).join(`<div class="vs">VS</div>`)
      : tbl.seats.map(seat).join("");
    const opts = tbl.game === "bura"
      ? `${tbl.teams ? t("teams") + " · " : ""}${t("limit", { n: tbl.penalty_limit })}${tbl.closed_discards ? " · " + t("closed_discards") : ""}`
      : (tbl.passing ? t("passing") : "");
    return `<div class="waitroom">
      <div class="topbar"><button class="rbtn" data-act="leave" aria-label="${esc(t("leave"))}">${ART.icon("back")}</button>
        <h2><span class="suits">♦<span class="k">♣</span></span> ${esc(t(tbl.start_in_ms != null ? "table_full" : "waiting_players"))} <span class="suits">♥<span class="k">♠</span></span></h2>
        <span style="width:44px"></span></div>
      <div class="muted small">${esc(gameName(tbl.game))} · ${tbl.players} ${esc(t("players").toLowerCase())}${opts ? " · " + esc(opts) : ""}</div>
      <div class="seats-row ${tbl.teams ? "teams" : ""}">${seats}</div>
      ${canMove && tbl.seats.some((x) => !x) ? `<div class="muted small">${esc(t("pick_team_hint"))}</div>` : ""}
      ${tbl.start_in_ms != null ? `<div class="startcount"><small>${esc(t("starts_in"))}</small><b data-start-count class="beat">${Math.max(1, Math.ceil(tbl.start_in_ms / 1000))}</b><small class="muted">${esc(t("starts_in_hint"))}</small></div>` : ""}
      ${tbl.start_in_ms != null ? "" : `<div class="acts">
        <div class="frame codebox"><div class="muted small">${esc(t("table_code"))}</div><div class="big">${esc(tbl.code)}</div></div>
        ${tbl.tour ? `<div class="frame pad center tour-wait" data-tour-wait>🏆 ${esc(t("tour_wait_opp", { s: tourWaitLeft(tbl) }))}</div>`
          : `<button class="btn green big" data-act="invite">${I("share")}${esc(t("invite"))}</button>`}
      </div>`}
      ${tbl.stake ? `<div class="chip">${esc(t("stake"))}: ${coin(tbl.stake)} · ${esc(t("pot"))}: ${coin(tbl.stake * tbl.players)}</div>` : ""}
    </div>`;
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
    if (p && p.bot && ART.botFace) { const f = ART.botFace(name); if (f) return f; }
    return `${initial(name)}${p && p.photo ? `<img class="ph" src="${esc(p.photo)}" alt="" referrerpolicy="no-referrer" draggable="false" onerror="this.remove()">` : ""}`;
  }
  function faceColor(name) {
    let h = 7;
    for (const ch of String(name || "?")) h = (h * 31 + ch.codePointAt(0)) >>> 0;
    const c = FACE[h % FACE.length];
    return `--ac1:${c[0]};--ac2:${c[1]}`;
  }
  function face(p, cls, style) {
    return `<div class="ava ${p && p.bot ? "bot" : ""} ${cls || ""}" style="${p && p.bot ? "" : faceColor(p && p.name)}${style ? ";" + style : ""}"><span class="fc">${faceInner(p)}</span></div>`;
  }

  // Stoldagi yuz: atrofida vaqt halqasi, burchagida holat belgisi.
  function avatar(tbl, i, extra, marks) {
    const s = tbl.seats[i] || {};
    const pending = tbl.stage === "playing" && (tbl.pending || []).includes(i);
    const timed = pending && tbl.deadline_ms != null;
    const off = !s.bot && !s.connected;
    const mark = s.autopilot ? `<span class="mk bad" title="${esc(t("autopilot"))}">${ART.icon("bot")}</span>`
      : off ? `<span class="mk bad" title="${esc(t("offline_badge"))}">${ART.icon("nowifi")}</span>` : "";
    return `<div class="ava ${s.bot ? "bot" : ""} ${pending ? "turn" : ""} ${timed ? "ring" : ""} ${off || s.autopilot ? "off" : ""} ${extra || ""}" style="${s.bot ? "" : faceColor(s.name)}" ${timed ? "data-timer" : ""}>
      <span class="fc">${faceInner(s)}</span>${mark}${marks || ""}</div>`;
  }

  // Raqiblar joyi: 1 raqib tepada, 2 raqib chap va o'ngda, 3 raqib chap, tepa, o'ng.
  const POS = { 1: ["top"], 2: ["left", "right"], 3: ["left", "top", "right"] };
  // meta: { out, partner, count (karta soni ko'rsatilsinmi), role ("def" | "atk" | "take" | "done"), pen ("4/12") }.
  function opponent(tbl, i, counts, meta, pos) {
    const s = tbl.seats[i];
    const k = Math.min(counts, 8);
    const fan = k ? `<div class="ofan ${pos}" data-key="f${i}" data-fan="${i}">${`<i class="card back"></i>`.repeat(k)}</div>` : "";
    const think = tbl.stage === "playing" && (tbl.pending || []).includes(i) ? `<span class="think" aria-hidden="true"><i></i><i></i><i></i></span>` : "";
    const marks = (meta.partner ? `<span class="mk ok" title="${esc(t("partner"))}">${ART.icon("hands")}</span>` : "")
      + (meta.count && counts > 0 ? `<span class="cnt">${counts}</span>` : "") + roleMark(meta.role)
      + (meta.pen ? `<span class="pen" title="${esc(t("penalty"))}">${meta.pen}</span>` : "") + think;
    return `${fan}<div class="opp ${pos}${meta.partner ? " partner" : ""}" data-key="s${i}" data-seat="${i}" data-n="${counts}" data-act="seat" data-v="${i}">${avatar(tbl, i, meta.out ? "gone" : "", marks)}
      <div class="name">${meta.out ? `<b class="outb">${esc(t("out"))}</b> ` : ""}${esc(s.name)}</div></div>`;
  }
  // Durak: kim hujumda, kim himoyada — so'z emas, belgi.
  function roleMark(role) {
    if (!role) return "";
    const ico = { def: "shield", atk: "sword", take: "down", done: "check" }[role];
    return `<span class="mk role ${role}" title="${esc(t({ def: "role_defend", atk: "role_attack", take: "role_taking", done: "d_bito" }[role]))}">${ART.icon(ico)}</span>`;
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
    obst.push(M, { l: side.l, r: side.r, t: G.b - 118, b: G.b });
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
      <div class="g-corner tl"><button class="rbtn" data-act="leave" aria-label="${esc(t("pause_title"))}">${ART.icon("menu")}</button></div>
      <div class="g-corner tr">
        <div class="deckbox"><div class="pile ${o.stock ? "" : "empty"}"><div class="card tc" data-key="tc${trump}">${cardImg(trump)}</div>${o.stock ? `<i class="card back st"></i><b class="num" title="${esc(t("deck"))}">${o.stock}</b>` : ""}</div></div>
        <div class="trump-suit ${red ? "r" : "k"}" title="${esc(t("trump"))}">${SUITS[suit(trump)]}</div></div>
      ${opps.map((i, k) => opponent(tbl, i, o.counts[i] || 0, o.meta(i), pos[k] || "top")).join("")}
      <div class="felt" data-act="unsel" ${o.felt ? `style="${o.felt}"` : ""}>${o.board}</div>
      ${o.me}
      ${canChat ? `<button class="rbtn say" data-act="chat-open" aria-label="${esc(t("chat"))}">${ART.icon("smile")}</button>` : ""}
      ${bubbles(tbl, opps, pos)}
      ${S.chatOpen ? chatPanel() : ""}
      <div class="side">${o.status}${o.chip || (o.hint ? `<div class="hint ${(store.get("games") || 0) > 2 ? "late" : ""}">${esc(o.hint)}</div>` : "")}${o.main || ""}</div>
      ${o.hand}
    </div>`;
  }

  // Navbat belgisi faqat menga: boshqalar yurayotganda ularning yuzidagi halqa va nuqtalar ko'rsatadi.
  function statusPill(tbl) {
    if (!isMyTurn(tbl)) return "";
    return `<div class="status mine"><span class="dot"></span>${esc(t("your_turn"))}<b data-countdown data-live></b></div>`;
  }

  function tableCard(c, cls, style) {
    return `<div class="card tcard ${cls || ""}" data-key="t:${c}" data-c="${c}"${style ? ` style="${style}"` : ""}>${cardImg(c)}</div>`;
  }
  function backCard(key, cls, style) { return `<div class="card tcard back ${cls || ""}" data-key="t:${key}" data-c="${key}"${style ? ` style="${style}"` : ""}></div>`; }

  // Qo'l yelpig'ichi: har kartaning joyi transform bilan beriladi. Karta ketsa yoki kelsa qolganlari
  // silliq suriladi (faqat GPU ishlaydi, sahifa qayta joylashtirilmaydi).
  function handHtml(cards, opts) {
    const n = cards.length, cw = KXV.V.cw;
    const avail = S.geo ? S.geo.hw : KXV.w() * 0.55;
    const step = n > 1 ? Math.min(cw * 0.76, (avail - cw - 8) / (n - 1)) : 0;
    const mid = (n - 1) / 2, deg = n > 1 ? Math.min(4, 22 / n) : 0;
    // Yoy chuqurligi chegaralangan: ko'p kartada chetdagilar pastga tushib ketmaydi.
    const depth = cw * Math.min(0.16, 0.012 * mid * mid);
    return `<div class="hand ${opts.wait ? "wait" : ""}" data-hand>${cards.map((c, i) => {
      const k = i - mid, u = mid ? k / mid : 0;
      const on = S.sel.includes(c), sent = !!S.busy && S.busy.cards.includes(c);
      const cls = `${sent ? "sent" : on ? "sel" : ""} ${opts.dim && opts.dim(c) ? "dim" : ""} ${opts.can && opts.can(c) ? "can" : ""} ${suit(c) === opts.trump ? "trump" : ""}`;
      return `<button class="card ${cls}" data-key="h:${c}" data-act="card" data-v="${c}" aria-pressed="${on}" style="--x:${(k * step).toFixed(1)}px;--y:${(u * u * depth).toFixed(1)}px;--rot:${(k * deg).toFixed(2)}deg">${cardImg(c)}</button>`;
    }).join("")}</div>`;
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
    }

    // Karta bosiladi (tanlanadi), keyin stolga suriladi, stol bosiladi yoki o'ngdagi tugma bosiladi.
    let hint = "", chip = "", can = null;
    if (mine) {
      if (!trick) {
        hint = d.combination_lead && d.combination_lead.seat === you ? t("combo_auto_you") : t("b_lead_hint");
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
    return tableFrame(tbl, {
      trump: d.trump_card, stock: d.stock, counts: d.hand_counts, meta, felt, board, hint, chip, sum: g.last_deal && d.finished,
      lineText: t("deal_n", { n: g.deal_no }) + " · " + (d.teams ? t("teams_short") + " · " : "") + t("limit", { n: tbl.penalty_limit }),
      status: statusPill(tbl),
      me: meBar(tbl, `<div class="r big"><b data-pts>${d.my_points}</b><small>${esc(t("points").toLowerCase())}</small></div>${you != null ? `<div class="r"><small>${esc(t("penalty").toLowerCase())}</small><b>${g.penalties[you]}/${tbl.penalty_limit}</b></div>` : ""}`),
      hand: handHtml(hand, { trump: trumpSuit, wait: !mine, can }),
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
        return p._c ? tableCard(p._c[c], type, st) : backCard(`x${id}:${p.seat}:${c}`, type, st);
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
    o.role = "attack";
    if (empty) {
      if (you !== v.attacker) { o.role = "idle"; return o; }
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
  function durakFit(n) {
    const { tw, th } = KXV.V;
    const size = n <= 3 ? 3 : n <= 4 ? 4 : 6; // o'lcham har kartada sakramasin
    let top = null;
    for (let r = 1; r <= 3; r++) {
      const cols = Math.ceil(size / r);
      const f = place(tw * (cols * 1.3 + (cols - 1) * 0.16) + 8, th * (r * 1.22 + (r - 1) * 0.08) + 8);
      if (!top || f.s > top.s + 0.04) top = { ...f, cols };
    }
    return { cols: Math.min(n, top.cols), css: `--tw:${Math.round(tw * top.s)}px;--th:${Math.round(th * top.s)}px;--ox:${top.ox}px;--oy:${top.oy}px` };
  }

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
    const n = v.table.length;
    if (n) {
      const f = durakFit(n), rows = Math.ceil(n / f.cols);
      felt = f.css;
      board = `<div class="board" style="--rows:${rows}">${v.table.map((p, i) => {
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
        hint = t("d_attack_hint");
        dim = S.sel.length ? (c) => rank(c) !== rank(S.sel[0]) : null;
        if (o.canAttack(S.sel)) chip = pc("gold", "d-attack", t("d_attack") + cnt);
      } else {
        hint = o.room > 0 && v.hand.some(o.fits) ? t("d_throw_hint") : "";
        dim = (c) => !o.fits(c) || o.room <= 0;
        if (o.room > 0 && o.canAttack(S.sel)) chip = pc("gold", "d-attack", t("d_throw") + cnt);
        if (o.canDone && !S.busy) main = `<button class="btn green big" data-act="d-done">${esc(t(v.taking ? "d_enough" : "d_bito"))}</button>`;
      }
    } else if (o.role === "defend" && o.open) {
      hint = targets.length > 1 ? t("d_pick_target") : v.hand.some(o.canBeat) || o.transferRank ? t("d_defend_hint") : t("d_cant_beat");
      dim = (c) => !o.canBeat(c) && !(o.transferRank && rank(c) === o.transferRank);
      if (S.sel.length === 1 && targets.length === 1) chip = pc("green", "d-beat", t("d_beat"));
      else if (o.canTransfer && o.canTransfer(S.sel)) chip = pc("dark", "d-transfer", t("d_transfer"));
      if (o.canTake && !S.busy) main = `<button class="btn red big" data-act="d-take">${esc(t("d_take"))}</button>`;
    }

    const myRole = you == null ? "" : role(you);
    const myTurn = isMyTurn(tbl);
    S.dimFn = o.lead ? null : dim;
    S.oopsMsg = o.role === "defend" ? t("oops_beat") : o.lead ? t("oops_lead") : t("oops_throw");
    return tableFrame(tbl, {
      trump: v.trump_card, stock: v.stock, counts: v.hand_counts, meta, felt, board, chip, main,
      lineText: t("limit", { n: v.limit }) + (v.passing ? " · " + t("passing") : ""),
      status: statusPill(tbl), hint: myTurn ? hint : "",
      me: meBar(tbl, v.out[you] ? `<div class="r"><b>${esc(t("out"))}</b></div>` : `<div class="r big"><b>${v.hand.length}</b><small>${esc(t("cards_n"))}</small></div>${myRole === "def" || myRole === "atk" ? `<div class="r"><small>${esc(t(myRole === "def" ? "role_defend" : "role_attack"))}</small></div>` : ""}`, roleMark(myRole)),
      hand: handHtml(hand, { trump: trumpSuit, dim: myTurn ? dim : null, wait: !myTurn }),
    });
  }

  // ---------- tajriba, kalendar, do'kon, chat ----------
  function xpBar(g) {
    const p = (g && g.profile) || S.profile;
    if (!p) return "";
    const span = Math.max(1, p.next_xp - p.level_xp);
    const pct = Math.min(100, Math.max(0, ((p.xp - p.level_xp) / span) * 100));
    return `<div class="xpbar"><span class="lv">${esc(t("level"))}<b>${p.level}</b></span>
      <span class="bar"><i style="width:${pct.toFixed(1)}%"></i><em>${fmt(p.xp)} / ${fmt(p.next_xp)} XP</em></span>
      <span class="lv">${esc(t("level"))}<b>${p.level + 1}</b></span>${g && g.gained ? `<span class="gain">${esc(t("xp_gain", { n: g.gained }))}</span>` : ""}</div>`;
  }

  function calendarSheet() {
    const w = S.wallet;
    if (!w) return `<div class="spinner" style="margin:8px auto"></div>`;
    const cur = w.daily_ready ? w.daily_day : w.daily_day - 1 || 30;
    const days = (w.calendar || []).map((n, i) => {
      const d = i + 1;
      const big = d % 7 === 0 || d === 30;
      const st = d < w.daily_day || (!w.daily_ready && d === cur) ? "got" : d === w.daily_day && w.daily_ready ? "now" : "";
      return `<div class="cday ${st} ${big ? "big" : ""}"><small>${esc(t("day_n", { n: d }))}</small>${d === 30 ? `<i class="cback"></i>` : `<i class="coin"></i>`}<b>${short(n)}</b></div>`;
    }).join("");
    return `<h2>${esc(t("calendar"))}</h2>
      <div class="cal-top"><span class="badge gold">${esc(t("day_of", { n: w.daily_ready ? w.daily_day : cur }))}</span>
        ${w.daily_ready ? `<button class="btn green" data-act="daily-claim">${I("gift")}${esc(t("claim"))} +${fmt(w.daily_amount)}</button>`
          : `<span class="muted small">${esc(t("claimed_today", { time: dailyLeft() }))}</span>`}</div>
      <div class="cal">${days}</div>
      <div class="muted small center">${esc(t("cal_note"))}</div>`;
  }

  function shopScreen() {
    const p = S.profile;
    const items = (S.shop || []).filter((x) => x.kind === S.shopTab);
    const eq = p ? (S.shopTab === "table" ? p.table : p.back) : "";
    const preview = (x) => S.shopTab === "table"
      ? `<i class="pv tbl" style="background-image:${ART.tableUrl(skinId(x.id))}"></i>`
      : `<i class="pv bk" style="background-image:${ART.backUrl(skinId(x.id))}"></i>`;
    const btn = (x) => x.id === eq ? `<span class="btn slim ghost on">${esc(t("equipped"))}</span>`
      : x.owned ? `<button class="btn slim green" data-act="equip" data-v="${x.id}">${esc(t("equip"))}</button>`
      : x.price ? `<button class="btn slim gold" data-act="buy" data-v="${x.id}" ${x.price > balance() ? "disabled" : ""}><i class="coin"></i>${short(x.price)}</button>`
      : `<span class="btn slim ghost" title="${esc(t("reward_only_hint"))}">${esc(t("reward_only"))}</span>`;
    const grid = !S.shop ? `<div class="empty"><div class="spinner" style="margin:0 auto"></div></div>`
      : `<div class="sgrid">${items.map((x) => `<div class="sitem ${x.id === eq ? "on" : ""}">${preview(x)}<b>${esc(ART.itemName(x.id))}</b>${btn(x)}</div>`).join("")}</div>`;
    const prof = p ? `<div class="frame pad prof"><div class="ava" style="width:56px;height:56px;font-size:24px">${initial(S.me.name)}</div>
        <div class="grow"><b>${esc(S.me.name)}</b>${xpBar(null)}<small class="muted">${esc(t("xp_left", { n: fmt(Math.max(0, p.next_xp - p.xp)) }))}</small></div></div>` : "";
    return `<div class="screen wide">
      <div class="topbar"><button class="rbtn" data-act="home" aria-label="${esc(t("back"))}">${ART.icon("back")}</button>
        <h2><span class="suits">♦<span class="k">♣</span></span> ${esc(t("shop"))} <span class="suits">♥<span class="k">♠</span></span></h2>
        <button class="chip" data-bal data-act="wallet">${S.wallet ? coin(S.wallet.balance) : "—"}</button></div>
      ${prof}
      <div class="tabs2" style="padding:0">${["table", "back"].map((k) => `<button class="${S.shopTab === k ? "on" : ""}" data-act="shop-tab" data-v="${k}">${esc(t(k === "table" ? "tab_tables" : "tab_backs"))}</button>`).join("")}</div>
      ${grid}
      <div class="muted small center">${esc(t("coins_note"))}</div>
    </div>`;
  }

  function sayChat(text) {
    const tbl = S.table;
    if (!tbl) return;
    send({ type: "chat", code: tbl.code, text });
    S.chatOpen = false;
    render();
  }
  function onChat(m) {
    if (!S.table || S.table.code !== m.code || S.chatOff) return;
    const txt = /^p:\d$/.test(m.text) ? t("p" + m.text.slice(2)) : m.text;
    S.bubbles[m.seat] = { text: txt, until: Date.now() + 4500 };
    haptic("light");
    sfx("chat");
    render();
    setTimeout(() => { const b = S.bubbles[m.seat]; if (b && b.until <= Date.now()) { delete S.bubbles[m.seat]; render(); } }, 4600);
  }
  function bubbles(tbl, opps, pos) {
    if (S.chatOff) return "";
    const now = Date.now();
    return Object.entries(S.bubbles).filter(([, b]) => b.until > now).map(([seat, b]) => {
      const i = Number(seat);
      const k = opps.indexOf(i);
      const where = i === tbl.you ? "me" : pos[k] || "top";
      return `<div class="bubble at-${where}">${esc(b.text)}</div>`;
    }).join("");
  }
  const EMOJI = ["😀", "😎", "😮", "😢", "😡", "👍", "👏", "🔥"];
  function chatPanel() {
    return `<div class="chatp frame">
      <div class="phr">${Array.from({ length: 8 }, (_, i) => `<button class="btn slim ghost" data-act="chat-say" data-v="p:${i}">${esc(t("p" + i))}</button>`).join("")}</div>
      <div class="emo">${EMOJI.map((e) => `<button data-act="chat-say" data-v="${e}">${e}</button>`).join("")}</div>
      <div class="inline"><input class="code-input small-input" data-chat-input maxlength="100" placeholder="${esc(t("chat_ph"))}" autocomplete="off">
        <button class="btn slim gold" data-act="chat-send">${esc(t("send"))}</button></div>
      <button class="link" data-act="chat-off">${esc(t("chat_off"))}</button></div>`;
  }

  // ---------- modal oynalar ----------
  function renderModal() {
    const m = S.modal;
    if (!m) { KXD.update($modal, "", ""); return; }
    let body = "";
    if (m.kind === "setup") body = setupSheet();
    else if (m.kind === "code") body = codeSheet();
    else if (m.kind === "settings") body = settingsSheet();
    else if (m.kind === "rules") {
      const g = (S.table && S.table.game) || S.game;
      body = `<h2>${esc(t("rules"))}: ${esc(gameName(g))}</h2><div class="txt">${esc(t(g === "durak" ? "rules_durak" : "rules_bura"))}</div>
      <button class="btn" data-act="${S.table && S.table.stage === "playing" ? "leave" : "close"}">${esc(t("back"))}</button>`;
    }
    else if (m.kind === "leave") body = `<h2>${esc(t("pause_title"))}</h2>${S.tableLine ? `<div class="muted small center">${esc(S.tableLine)}</div>` : ""}
      <button class="btn gold" data-act="close">${I("back")}${esc(t("resume"))}</button>
      <div class="btns"><button class="btn" data-act="rules">${I("rules")}${esc(t("rules"))}</button>
        <button class="btn" data-act="sound">${I(soundOn ? "sound" : "mute")}${esc(t(soundOn ? "sound_on" : "sound_off"))}</button></div>
      <div class="txt small muted center">${esc(t("leave_confirm"))}</div>
      <button class="btn red" data-act="leave-yes">${I("close")}${esc(t("to_menu"))}</button>`;
    else if (m.kind === "result") body = resultSheet();
    else if (m.kind === "mustjoin") body = `<div class="result-hero">📣</div><h2 class="center">${esc(t("must_join_title"))}</h2>
      <div class="txt small center muted">${esc(t("must_join_text"))}</div>
      <div class="list">${m.channels.map((x) => `<div class="row task"><div class="ava">${ART.icon(x.kind === "channel" ? "share" : "users")}</div>
        <div class="grow"><b>${esc(x.title)}</b><small>${esc(t(x.kind === "channel" ? "task_channel" : "task_group"))}</small></div>
        <button class="btn slim green" data-act="task-open" data-v="${esc(x.link)}">${esc(t(x.kind === "channel" ? "subscribe" : "join_group"))}</button></div>`).join("")}</div>
      <button class="btn gold big" data-act="must-recheck">${esc(t("must_join_check"))}</button>
      <button class="btn" data-act="close">${esc(t("back"))}</button>`;
    else if (m.kind === "wallet") body = walletSheet();
    else if (m.kind === "calendar") body = calendarSheet();
    else if (m.kind === "tournew") body = tourCreateSheet();
    else if (m.kind === "tourmatch") body = tourMatchSheet(m);
    const dismiss = m.kind === "result" ? "" : `data-act="backdrop"`;
    const size = m.kind === "leave" ? " small" : ["rules", "wallet", "calendar"].includes(m.kind) ? " wide" : "";
    const x = m.kind === "result" || m.kind === "leave" ? "" : `<button class="rbtn x" data-act="close" aria-label="${esc(t("back"))}">${ART.icon("close")}</button>`;
    const fresh = KXD.update($modal, `<div class="backdrop" ${dismiss}><div class="sheet${size}" role="dialog" aria-modal="true">${x}${body}</div></div>`, m.kind) === 2;
    if (fresh && m.kind === "code") {
      const inp = $modal.querySelector("input");
      setTimeout(() => inp && inp.focus(), 60);
    }
  }

  // Sozlamalar: til, ovoz, qoidalar, kod bilan kirish (bosh sahifada bitta tugma).
  function settingsSheet() {
    return `<h2>${esc(t("settings"))}</h2>
      <div class="field"><div class="lbl">${esc(t("lang_btn"))}</div>${langSwitch()}</div>
      <button class="toggle ${soundOn ? "on" : ""}" data-act="sound" role="switch" aria-checked="${soundOn}">
        <span class="txt"><b>${esc(t("sound"))}</b></span><span class="knob"></span></button>
      <div class="btns"><button class="btn" data-act="rules">${I("rules")}${esc(t("rules"))}</button>
        <button class="btn" data-act="code">${I("key")}${esc(t("join_code"))}</button></div>`;
  }

  function seg(name, values, current, label, off, actName) {
    return `<div class="seg" role="group">${values.map((v) => `<button class="${String(v) === String(current) ? "on" : ""}" data-act="${actName || "opt"}" data-k="${name}" data-v="${v}" ${off && off(v) ? "disabled" : ""}>${esc(label ? label(v) : v)}</button>`).join("")}</div>`;
  }
  function toggle(name, on, title, hint) {
    return `<button class="toggle ${on ? "on" : ""}" data-act="opt" data-k="${name}" data-v="${on ? "0" : "1"}" role="switch" aria-checked="${on}">
      <span class="txt"><b>${esc(title)}</b><small>${esc(hint)}</small></span><span class="knob"></span></button>`;
  }

  // Bot bilan tez o'yin: ixcham oyna (o'yinchilar, sozlama, «O'ynash»).
  function setupSheet() {
    const s = S.setup;
    const opts = S.game === "bura"
      ? `<div class="roundsel" style="justify-content:center"><span class="lbl">${esc(t("penalty_limit"))}</span>${[6, 8, 12].map((n) => `<button class="${s.penalty_limit === n ? "on" : ""}" data-act="opt" data-k="penalty_limit" data-v="${n}">${n}</button>`).join("")}</div>
         ${check("closed_discards", s.closed_discards, t("closed_discards"), t("closed_hint"))}
         ${s.players === 4 ? check("teams", s.teams, t("teams"), t("teams_hint")) : ""}`
      : check("passing", s.passing, t("passing"), t("passing_hint"));
    return `<h2>${esc(t("quick_game"))} · ${esc(gameName(S.game))}</h2>
      <div class="lbl muted small center">${esc(t("players"))}</div>
      <div class="pcards" style="justify-content:center">${[2, 3, 4].map((n) => playerCard(n, s.players === n)).join("")}</div>
      ${opts}
      <button class="btn green big" data-act="create">${esc(t("play"))}</button>`;
  }

  function codeSheet() {
    return `<h2>${esc(t("join_code"))}</h2>
      <div class="field"><label for="code">${esc(t("enter_code"))}</label>
      <input id="code" class="code-input" maxlength="64" autocomplete="off" autocapitalize="characters" spellcheck="false" inputmode="text" placeholder="AB23CD"></div>
      <div class="btns"><button class="btn" data-act="close">${esc(t("back"))}</button><button class="btn gold" data-act="code-join">${esc(t("join"))}</button></div>`;
  }

  function resultSheet() {
    const tbl = S.table;
    if (!tbl) return "";
    let hero = "";
    let list = "";
    if (tbl.game === "bura") {
      const g = buraView(tbl);
      const st = (g && g.standings) || [];
      const mine = st.find((x) => x.seats.includes(tbl.you));
      hero = mine ? (mine.place === 1 ? t(tbl.teams ? "team_won" : "won_title") : tbl.teams ? t("team_lost") : t("you_place", { n: mine.place })) : t("result_title");
      S.resultWin = !!mine && mine.place === 1;
      list = st.map((x) => x.seats.map((i) => `<div class="st ${i === tbl.you ? "self" : ""}"><span class="pl">${x.place}</span>
        <span class="grow">${esc(seatName(tbl, i))}</span><span class="badge">${g.penalties[i]}/${tbl.penalty_limit}</span></div>`).join("")).join("");
    } else {
      const v = durakView(tbl);
      if (v) {
        if (v.loser == null) hero = t("draw");
        else if (v.loser === tbl.you) hero = t("you_lost_durak");
        else {
          hero = t("you_not_durak");
          list = `<div class="st"><span class="grow">${esc(t("durak_loser", { name: seatName(tbl, v.loser) }))}</span></div>`;
        }
      }
    }
    let coins = "";
    const bv = tbl.game === "bura" ? buraView(tbl) : null;
    const mySt = bv && bv.standings ? bv.standings.find((x) => x.seats.includes(tbl.you)) : null;
    const myPlace = mySt ? mySt.place : 1;
    if (tbl.stake && tbl.you != null) {
      const d = tbl.result ? tbl.result[tbl.you] : undefined;
      coins = d == null ? `<div class="center muted small">${esc(t(tbl.result ? "result_none" : "result_pending"))}</div>`
        : `<div class="result-coins ${d > 0 ? "win" : d < 0 ? "lose" : ""}"><div class="delta ${d > 0 ? "up" : d < 0 ? "down" : ""}">${d > 0 ? "+" : ""}${coin(d)}</div>
            <small>${esc(t(d > 0 ? (myPlace > 1 ? "res_share" : "res_won") : d < 0 ? "res_lost" : "res_back", { pot: fmt(tbl.stake * tbl.players), n: myPlace }))}${S.wallet ? " · " + esc(t("res_balance")) + ": " + fmt(S.wallet.balance) : ""}</small></div>`;
    }
    if (tbl.tour) {
      const won = tbl.tour.walkover && tbl.you != null && tbl.seats[tbl.you];
      const note = tbl.tour.walkover ? t(won ? "tour_won_walkover" : "tour_lost_walkover") : t("tour_result_next");
      return `<div class="result-hero">${esc(tbl.tour.walkover ? "🏆" : hero)}</div>
        ${list ? `<div class="standings">${list}</div>` : ""}
        <div class="center muted small">${esc(note)}</div>
        <button class="btn gold" data-act="tour-back" data-v="${esc(tbl.tour.id)}">${esc(t("tour_back"))}</button>`;
    }
    const humans = tbl.seats.filter((s) => s && !s.bot);
    const ready = humans.filter((s) => s.ready).length;
    const meReady = tbl.you != null && tbl.seats[tbl.you] && tbl.seats[tbl.you].ready;
    const poor = tbl.stake > balance() && !meReady;
    const win = tbl.game === "bura" ? S.resultWin : (durakView(tbl) || {}).loser !== tbl.you;
    coins = xpBar(S.lastXp) + coins;
    return `<div class="result-hero ${win ? "" : "lose"}"><span class="suits">♦<span class="k">♣</span></span>${esc(hero)}<span class="suits">♥<span class="k">♠</span></span></div>${coins}
      ${list ? `<div class="standings">${list}</div>` : ""}
      ${poor ? `<div class="center small" style="color:var(--red)">${esc(t("e_funds"))}</div>` : ""}
      ${humans.length > 1 ? `<div class="center muted small">${esc(t("ready_n", { n: ready, m: humans.length }))}</div>` : ""}
      <div class="btns"><button class="btn" data-act="leave-yes">${esc(t("home"))}</button>
      <button class="btn gold" data-act="ready" ${meReady || poor ? "disabled" : ""}>${esc(t("play_again"))}${tbl.stake ? " · " + short(tbl.stake) : ""}</button></div>`;
  }

  function walletSheet() {
    const w = S.wallet;
    const h = S.history;
    const rows = !h ? `<div class="spinner" style="margin:8px auto"></div>`
      : !h.length ? `<div class="muted small center">${esc(t("no_history"))}</div>`
      : h.map((e) => `<div class="st"><span class="grow">${esc(t("h_" + e.kind))}${e.table ? ` <small class="muted">${esc(e.table)}</small>` : ""}</span>
          <span class="delta ${e.amount > 0 ? "up" : "down"}">${e.amount > 0 ? "+" : ""}${coin(e.amount)}</span></div>`).join("");
    return `<h2>${esc(t("wallet"))}</h2>
      <div class="center result-hero">${w ? coin(w.balance) : "—"}</div>
      ${w ? (w.daily_ready ? `<button class="btn green" data-act="daily">${I("gift")}${esc(t("calendar"))}: +${fmt(w.daily_amount)}</button>`
        : `<div class="center muted small">${esc(t("daily_wait", { time: dailyLeft() }))}</div>`) : ""}
      <div class="lbl muted small">${esc(t("history"))}</div>
      <div class="standings hist">${rows}</div>
      <div class="muted small center">${esc(t("coins_note"))}</div>
      <button class="btn" data-act="close">${esc(t("back"))}</button>`;
  }

  // ---------- Telegram tugmalari ----------
  let backBound = false;
  function syncTelegram() {
    if (!tg) return;
    try {
      const deep = !!S.table || S.screen !== "home" || !!S.modal;
      if (tg.BackButton) {
        if (!backBound) { tg.BackButton.onClick(onBack); backBound = true; }
        if (deep) tg.BackButton.show(); else tg.BackButton.hide();
      }
      if (S.table && S.table.stage === "playing") tg.enableClosingConfirmation && tg.enableClosingConfirmation();
      else tg.disableClosingConfirmation && tg.disableClosingConfirmation();
    } catch { /* eski versiya */ }
  }
  function onBack() {
    if (S.modal && S.modal.kind !== "result") { S.modal = null; render(); return; }
    if (S.table) { S.modal = { kind: "leave" }; render(); return; }
    if (S.screen === "create") { handlers["open-list"](); return; }
    S.screen = "home";
    render();
  }

  // ---------- bosishlar ----------
  const handlers = {
    lang(v) { lang = v; store.set("lang", v); render(); },
    game(v) { S.game = v; store.set("game", v); haptic("select"); render(); },
    setup(v) {
      if (v === "bot") S.modal = { kind: "setup", mode: "bot" };
      else { S.modal = null; S.screen = "create"; }
      render();
    },
    "move-seat"(v) {
      if (!S.table) return;
      haptic("select");
      send({ type: "move_seat", code: S.table.code, seat: parseInt(v, 10) });
    },
    opt(v, el) {
      const k = el.dataset.k;
      if (k === "friends") S.setup.mode = v === "1" ? "friends" : "public";
      else S.setup[k] = k === "players" || k === "penalty_limit" || k === "stake" ? parseInt(v, 10) : k === "mode" ? v : v === "1";
      store.set("setup", S.setup);
      haptic("select");
      render();
    },
    create() {
      const mode = S.modal && S.modal.mode === "bot" ? "bot" : S.setup.mode === "friends" ? "friends" : "public";
      const s = S.setup;
      const msg = { type: "create_table", game: S.game, mode, players: s.players };
      if (S.game === "bura") Object.assign(msg, { penalty_limit: s.penalty_limit, closed_discards: s.closed_discards, teams: s.players === 4 && !!s.teams });
      else msg.passing = s.passing;
      if (mode !== "bot") {
        // Onlayn stol tekin bo'lmaydi: ekranda ko'ringan tikish yuboriladi.
        const affordable = STAKES.filter((v) => v <= balance());
        const stake = affordable.includes(s.stake) ? s.stake : affordable.filter((v) => v <= (s.stake || 0)).pop() || affordable[0];
        if (!stake) { S.screen = "tasks"; S.tasks = null; send({ type: "tasks" }); render(); return; }
        msg.stake = stake;
      }
      S.modal = null;
      S.leftCode = null;
      if (S.screen === "create") S.screen = "open";
      if (!send(msg)) toast(t("offline"), true);
      render();
    },
    "open-list"() {
      S.screen = "open"; S.lobbyTab = "tables"; S.openList = null;
      send({ type: "open_tables" });
      if (!S.league || S.league.game !== S.leagueGame) send({ type: "league", game: S.leagueGame });
      render();
    },
    "lobby-tables"() { handlers["open-list"](); },
    "lobby-tours"() { S.lobbyTab = "tours"; send({ type: "tours" }); render(); },
    "lobby-lg-bura"() { S.leagueGame = "bura"; send({ type: "league", game: "bura" }); render(); },
    "lobby-lg-durak"() { S.leagueGame = "durak"; send({ type: "league", game: "durak" }); render(); },
    sound() { soundOn = !soundOn; store.set("sound", soundOn); if (soundOn) sfx("coin"); render(); },
    "lang-next"() { handlers.lang(LANGS[(LANGS.indexOf(lang) + 1) % LANGS.length]); },
    home() { S.screen = "home"; render(); },
    code() { S.modal = { kind: "code" }; render(); },
    "code-join"() {
      const inp = $modal.querySelector("input");
      const code = cleanCode(inp ? inp.value : "");
      if (!code) { toast(t("e_not_found"), true); return; }
      S.modal = null;
      joinTable(code, false);
      render();
    },
    join(v) { joinTable(v, false); },
    rules() { S.modal = { kind: "rules" }; render(); },
    settings() { S.modal = { kind: "settings" }; render(); },
    league() { S.screen = "league"; send({ type: "league", game: S.leagueGame }); render(); },
    "league-game"(v) { S.leagueGame = v; send({ type: "league", game: v }); render(); },
    tasks() { S.screen = "tasks"; S.tasks = null; send({ type: "tasks" }); render(); },
    "must-recheck"() {
      S.modal = null;
      if (S.lastPlay) {
        if (S.lastPlay.type === "join_table") joinTable(S.lastPlay.code);
        else send(S.lastPlay);
      }
      haptic("light");
      render();
    },
    "task-open"(v) {
      if (tg && tg.openTelegramLink && /^https:\/\/t\.me\//.test(v)) tg.openTelegramLink(v);
      else window.open(v, "_blank", "noopener");
    },
    "quest-claim"(v) { send({ type: "claim_quest", id: v }); haptic("light"); },
    "task-check"(v) { send({ type: "check_task", id: parseInt(v, 10) }); haptic("light"); },
    admin() { S.screen = "admin"; send({ type: "admin" }); render(); },
    "admin-tab"(v) { S.adminTab = v; render(); },
    "admin-find"() {
      const q = (S.form.q || "").trim();
      if (q) send({ type: "admin_find", query: q });
    },
    "admin-add"(v) { send({ type: "admin_add", player: parseInt(v, 10) }); },
    // Ega tanlagan o'yinchiga tanga beradi (miqdor yuqoridagi maydondan, tasdiq bilan).
    gift(v) {
      const amount = parseInt(S.form.gift, 10);
      const who = (S.found || []).find((x) => String(x.id) === v);
      if (!(amount >= 1 && amount <= 1e9) || !who) { toast(t("gift_amount_bad"), true); return; }
      if (!confirm(t("gift_confirm", { n: fmt(amount), name: who.name }))) return;
      const nonce = Array.from(crypto.getRandomValues(new Uint8Array(12)), (b) => b.toString(16).padStart(2, "0")).join("");
      send({ type: "admin_gift", player: who.id, amount, nonce });
    },
    "admin-remove"(v) {
      const a = S.panel && S.panel.admins.find((x) => String(x.id) === v);
      if (a && confirm(t("remove_confirm", { name: a.name }))) send({ type: "admin_remove", player: a.id });
    },
    "ch-add"() {
      const chat = (S.form.chat || "").trim();
      const reward = parseInt(S.form.reward, 10);
      if (!chat || !(reward >= 0)) { toast(t("fill_fields"), true); return; }
      send({ type: "admin_add_channel", chat, reward });
    },
    "ch-required"(v) {
      const c = S.panel && S.panel.channels.find((x) => String(x.id) === String(v));
      if (c) send({ type: "admin_set_channel", id: c.id, active: c.active, reward: c.reward, required: !c.required });
    },
    "ch-toggle"(v) {
      const c = S.panel.channels.find((x) => String(x.id) === v);
      if (c) send({ type: "admin_set_channel", id: c.id, active: !c.active, reward: c.reward });
    },
    "ch-reward"(v) {
      const c = S.panel.channels.find((x) => String(x.id) === v);
      if (!c) return;
      const n = parseInt(prompt(t("reward"), String(c.reward)) || "", 10);
      if (n >= 0) send({ type: "admin_set_channel", id: c.id, active: c.active, reward: n });
    },
    tours() { S.screen = "tours"; send({ type: "tours" }); render(); },
    "tour-open"(v) { openTour(v); },
    "tour-refresh"() { if (S.tourId) send({ type: "tour", id: S.tourId }); },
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
    "tour-cancel"() { if (S.tourId && confirm(t("tour_cancel_confirm"))) send({ type: "cancel_tour", id: S.tourId }); },
    "tour-invite"() {
      const tr = S.tour;
      if (!tr) return;
      const link = tourLink(tr.id);
      const text = t("tour_invite_text", { name: tr.name, game: gameName(tr.game), n: tr.players.length, m: tr.size });
      shareInvite({ tour: tr.id, title: t("tour_invite_title"), text, button: t("tour_invite_btn") }, () => {
        if (tg && tg.openTelegramLink && S.config.bot) tg.openTelegramLink(`https://t.me/share/url?url=${enc(link)}&text=${enc(text)}`);
        else if (navigator.share) navigator.share({ title: "KartaXona", text, url: link }).catch(() => {});
        else copy(link);
      });
    },
    "tour-go"(v) {
      const tbl = S.table;
      S.modal = null;
      // Tugagan turnir stolidan chiqib, yangi o'yinga o'tamiz.
      if (tbl && tbl.code !== v && tbl.stage !== "playing") { send({ type: "leave", code: tbl.code }); S.leftCode = tbl.code; clearTable(); }
      joinTable(v, false);
      render();
    },
    "tour-back"(v) {
      const tbl = S.table;
      S.modal = null;
      if (tbl) { send({ type: "leave", code: tbl.code }); S.leftCode = tbl.code; }
      clearTable();
      openTour(v);
    },
    wallet() { S.modal = { kind: "wallet" }; S.history = null; send({ type: "history" }); render(); },
    daily() { S.modal = { kind: "calendar" }; render(); },
    "daily-claim"() { send({ type: "claim_daily" }); haptic("light"); },
    shop() { S.screen = "shop"; send({ type: "shop" }); render(); },
    "shop-tab"(v) { S.shopTab = v; render(); },
    buy(v) {
      const it = (S.shop || []).find((x) => x.id === v);
      if (!it || !it.price) return;
      if (it.price > balance()) { toast(t("e_funds"), true); return; }
      if (confirm(`${ART.itemName(v)}: ${fmt(it.price)}?`)) send({ type: "buy", item: v });
    },
    equip(v) { send({ type: "equip", item: v }); haptic("select"); },
    "chat-open"() { S.chatOpen = !S.chatOpen; render(); },
    "chat-say"(v) { sayChat(v); },
    "chat-send"() {
      const inp = $app.querySelector("[data-chat-input]");
      const v = inp ? inp.value.trim() : "";
      if (v) sayChat(v);
    },
    "chat-off"() { S.chatOff = !S.chatOff; store.set("chatOff", S.chatOff); if (S.chatOff) S.chatOpen = false; render(); },
    "chat-ban"(v) { send({ type: "admin_chat_ban", player: parseInt(v, 10), banned: true }); toast(t("chat_ban_done")); },
    "chat-unban"(v) { send({ type: "admin_chat_ban", player: parseInt(v, 10), banned: false }); toast(t("chat_ban_done")); },
    close() { S.modal = null; render(); },
    backdrop(v, el, ev) { if (ev.target === el) { S.modal = null; render(); } },
    leave() {
      if (S.table && S.table.stage === "playing") { S.modal = { kind: "leave" }; render(); } else handlers["leave-yes"]();
    },
    "leave-yes"() {
      const tbl = S.table;
      S.modal = null;
      if (tbl) { send({ type: "leave", code: tbl.code }); S.leftCode = tbl.code; }
      clearTable();
      render();
    },
    ready() { if (S.table) send({ type: "ready", code: S.table.code }); haptic("light"); },
    invite() {
      const tbl = S.table;
      if (!tbl) return;
      const link = inviteLink(tbl.code);
      const seated = tbl.seats.filter(Boolean).length;
      const text = t("invite_text", {
        game: gameName(tbl.game), stake: fmt(tbl.stake || 0), pot: fmt((tbl.stake || 0) * tbl.players),
        free: Math.max(1, tbl.players - seated), hook: t(tbl.game === "durak" ? "invite_hook_durak" : "invite_hook_bura"),
      });
      const title = t("invite_title", { game: gameName(tbl.game) });
      // Kod «👇 bosing» qatoridan oldin: oxirgi qator tugmaga ishora qiladi.
      const lines = text.split("\n"), last = lines.pop();
      const full = `${lines.join("\n")}\n${t("invite_code", { code: tbl.code })}\n\n${last}`;
      shareInvite({ code: tbl.code, title, text: full, button: t("invite_btn") }, () => {
        if (tg && tg.openTelegramLink && S.config.bot) {
          tg.openTelegramLink(`https://t.me/share/url?url=${enc(link)}&text=${enc(text)}`);
        } else if (navigator.share) {
          navigator.share({ title: "KartaXona", text, url: link }).catch(() => {});
        } else {
          copy(link);
        }
      });
    },
    "close-app"() { try { tg.close(); } catch { /* */ } },
    card(v) { onCard(v); },
    // Stol o'rtasini bosish: tanlov tayyor bo'lsa yuradi (Bura ham, Durak ham), chala bo'lsa
    // nima yetishmasligini aytadi; navbat bo'lmasa tanlov olinadi.
    unsel() {
      if (flowSkip()) return;
      if (!S.sel.length) return;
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
    "d-take"() { act({ game: "durak", action: "take" }); S.sel = []; },
    "d-done"() { act({ game: "durak", action: "done" }); S.sel = []; },
    "d-beat"() {
      const v = durakView(S.table);
      const o = v && durakOptions(S.table, v);
      if (!o || !o.targetsFor || S.sel.length !== 1) return;
      const targets = o.targetsFor(S.sel[0]);
      if (targets.length === 1) beat(S.sel[0], targets[0]);
      else toast(t("d_pick_target"));
    },
  };

  function beat(card, attack) {
    if (!card || !attack) return;
    act({ game: "durak", action: { beat: { attack, with: card } } });
    S.sel = [];
  }

  function onCard(c) {
    const tbl = S.table;
    if (!tbl || S.busy) return;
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
        if (S.sel.length && suit(S.sel[0]) === suit(c)) S.sel.push(c);
        else S.sel = b.deal.hand.filter((x) => suit(x) === suit(c)).slice(0, 4);
      } else {
        const k = trick.plays[0].count;
        if (S.sel.length >= k) S.sel.shift();
        S.sel.push(c);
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
      if (S.sel.length && rank(S.sel[0]) !== rank(c)) S.sel = [];
      S.sel.push(c);
    } else {
      S.sel.push(c);
    }
    render();
  }

  async function copy(text) {
    try { await navigator.clipboard.writeText(text); toast(t("copied")); } catch { prompt("", text); }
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
  let noClickUntil = 0;
  // true: yurish yuborildi (yoki navbatga qo'yildi); aks holda karta qo'lga qaytadi.
  function dropCard(c, x, y) {
    const tbl = S.table;
    if (!tbl || S.busy) return false;
    if (!isMyTurn(tbl)) {
      // Oldingi qo'l hali ko'rsatilyapti, lekin keyingi yurish meniki: tezroq o'tamiz, karta tanlangan bo'lib turadi.
      const next = inbox.length ? inbox[inbox.length - 1].t : null;
      if (next && isMyTurn(next)) { S.sel = [c]; if (!flowSkip()) render(); return false; }
      oops(t("oops_wait"));
      return false;
    }
    const v = durakView(tbl);
    if (v) {
      const o = durakOptions(tbl, v);
      if (o.role === "defend" && o.targetsFor) {
        const under = document.elementFromPoint(x, y);
        const pair = under && under.closest(".pair");
        const targets = o.targetsFor(c);
        const tgt = pair && targets.includes(pair.dataset.attack) ? pair.dataset.attack : targets.length === 1 ? targets[0] : null;
        if (tgt) { beat(c, tgt); return true; }
        const pass = S.sel.includes(c) ? S.sel.slice() : [c];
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
    return true;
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
    const el = ev.target.closest(".hand .card");
    if (!el || !S.table || S.busy || S.queued || drag) return;
    const p = KXV.pt(ev.clientX, ev.clientY);
    drag = { el, c: el.dataset.v, x: p.x, y: p.y, id: ev.pointerId, moved: false };
  });
  document.addEventListener("pointermove", (ev) => {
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

  document.addEventListener("click", (ev) => {
    if (Date.now() < noClickUntil) return;
    const el = ev.target.closest("[data-act]");
    if (!el || el.disabled) return;
    const fn = handlers[el.dataset.act];
    if (fn) fn(el.dataset.v, el, ev);
  });
  document.addEventListener("input", (ev) => {
    const k = ev.target.dataset && ev.target.dataset.bind;
    if (k) S.form[k] = ev.target.value;
  });
  document.addEventListener("keydown", (ev) => {
    if (ev.key === "Enter" && S.modal && S.modal.kind === "code") handlers["code-join"]();
    if (ev.key === "Escape" && S.modal && S.modal.kind !== "result") { S.modal = null; render(); }
  });

  // Ekran o'lchami o'zgardi (telefon aylandi, Telegram paneli ochildi): stol qayta o'lchanadi.
  let resizeTimer = 0;
  window.addEventListener("kx-layout", () => { clearTimeout(resizeTimer); resizeTimer = setTimeout(() => { S.geo = null; if (S.table) render(); }, 60); });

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
    const w = $app.querySelector("[data-tour-wait]");
    if (w && S.table && S.table.tour) w.textContent = "🏆 " + t("tour_wait_opp", { s: tourWaitLeft(S.table) });
    const ml = $modal.querySelector("[data-match-left]");
    if (ml && S.modal && S.modal.kind === "tourmatch") {
      const m = S.modal;
      const s = Math.max(0, m.m.join_in_s - Math.floor((Date.now() - m.at) / 1000));
      ml.textContent = t("tour_match_text", { stage: roundName(m.m.round, m.m.rounds), name: m.m.opponent, s });
    }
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
    fetch("api/config").then((r) => (r.ok ? r.json() : {})).then((c) => {
      S.config = { bot: c.bot || null, app: c.app || null };
      render();
    }).catch(() => {});
    render();
    if (initData()) connect();
    const later = () => setTimeout(() => (window.requestIdleCallback || setTimeout)(preloadCards), 1200);
    if (document.readyState === "complete") later(); else addEventListener("load", later, { once: true });
  }
  // Faqat mahalliy sinov (?dev=...) uchun: skrinshot skriptlari holatni ko'ra oladi.
  if (query.get("dev")) window.KX_DEBUG = { S, render, busy: flowBusy };
  boot();
})();
