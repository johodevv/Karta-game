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
  const cardName = (c) => rank(c) + SUITS[suit(c)];
  function sortHand(cards, trumpSuit, strength) {
    const order = ["S", "H", "C", "D"].filter((s) => s !== trumpSuit).concat(trumpSuit);
    return cards.slice().sort((a, b) => order.indexOf(suit(a)) - order.indexOf(suit(b)) || strength(a) - strength(b));
  }
  const cardImg = (c) => `<img src="assets/cards/${c}.webp" alt="${cardName(c)}" draggable="false" loading="eager">`;

  // Bura: javob to'plami eng kuchli to'plamni yopadimi (core::bura::set_beats bilan bir xil).
  function buraBeats(a, d, trumpSuit) {
    return suit(a) === suit(d) ? buraRank(a) > buraRank(d) : suit(a) === trumpSuit;
  }
  function setBeats(resp, best, trumpSuit) {
    if (resp.length !== best.length || !resp.length) return false;
    const used = resp.map(() => false);
    const go = (i) => {
      if (i === best.length) return true;
      for (let j = 0; j < resp.length; j++) {
        if (!used[j] && buraBeats(resp[j], best[i], trumpSuit)) {
          used[j] = true;
          if (go(i + 1)) return true;
          used[j] = false;
        }
      }
      return false;
    };
    return go(0);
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
    target: null,
    busy: null,
    lastReq: 0,
    modal: null,
    pendingJoin: null,
    deadlineAt: 0,
    deadlineTotal: 0,
    deadlineKey: "",
    seen: new Set(),
    resultShownRev: -1,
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
  };

  // ---------- tangalar ----------
  const STAKES = [0, 100, 500, 1000, 5000, 10000];
  const fmt = (n) => String(Math.abs(n)).replace(/\B(?=(\d{3})+(?!\d))/g, "\u202f");
  const short = (n) => (n >= 1000 ? n / 1000 + "K" : String(n));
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
    ws.send(JSON.stringify(msg));
    return true;
  }

  setInterval(() => {
    if (!ws || ws.readyState !== WebSocket.OPEN) return;
    if (Date.now() - lastMsgAt > 70000) { ws.close(); return; }
    send({ type: "ping" });
  }, 30000);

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
        if (tourInvite) openTour(tourInvite);
        else if (S.screen === "tour" && S.tourId) send({ type: "tour", id: S.tourId });
        render();
        break;
      }
      case "tours": S.tours = (m.tours || []).map((x) => Object.assign(x, { _at: Date.now() })); render(); break;
      case "tour": onTour(m.tour); break;
      case "tour_match": onTourMatch(m); break;
      case "state": onState(m.table); break;
      case "tables": S.openList = m.tables || []; render(); break;
      case "left":
        if (S.table && S.table.code === m.code) clearTable();
        send({ type: "wallet" });
        render();
        break;
      case "wallet":
        setWallet(m.wallet);
        if (m.gift) { toast(t("gift_got", { n: fmt(m.gift) })); haptic("success"); }
        render();
        break;
      case "balance":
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
      case "league": S.league = m; render(); break;
      case "rating": {
        const c = m.change;
        const d = c.new - c.old;
        if (d) setTimeout(() => toast(t("rating_changed", { d: (d > 0 ? "+" : "−") + Math.abs(d), r: c.new, l: t("lg_" + c.league) })), 1200);
        break;
      }
      case "tasks": S.tasks = m.tasks || []; render(); break;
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
    return `<div class="screen">${backBar(t("tours"), `<button class="iconbtn" data-act="tours" aria-label="${esc(t("refresh"))}">↻</button>`)}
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
      ? `<div class="standings">${tr.payouts.map((p, i) => `<div class="st ${p[0] === S.me.id ? "me" : ""}"><span class="pl">${i === 0 ? "🥇" : i === 1 ? "🥈" : "🥉"}</span><span class="grow">${esc(tourName(tr, p[0]))}</span>${coin(p[1])}</div>`).join("")}</div>`
      : `<div class="muted small center">${esc(t("tour_prize_rule"))}</div>`;
    const body = tr.rounds.length ? `<div class="lbl muted small">${esc(t("tour_bracket"))}</div>${bracketHtml(tr)}`
      : `<div class="lbl muted small">${esc(t("tour_list"))}</div><div class="seats">${tr.players.map((p) => `<div class="seat filled"><div class="ava">${initial(p.name)}</div><div class="grow"><b>${esc(p.name)}${p.id === S.me.id ? ` (${esc(t("you"))})` : ""}</b></div></div>`).join("")}</div>`;
    return `<div class="screen">${backBar(t("tours"), `<button class="iconbtn" data-act="tour-refresh" aria-label="${esc(t("refresh"))}">↻</button>`)}
      ${head}${btns.join("")}<div class="lbl muted small">${esc(t("tour_prizes"))}</div>${prizes}${body}</div>`;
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
    if (S.pendingJoin && m.req === undefined && ["not_found", "full", "started", "bot_table", "limit", "funds", "unavailable"].includes(m.code)) {
      const silent = S.pendingJoin.silent;
      if (S.table && S.table.code === S.pendingJoin.code) clearTable();
      if (silent || S.pendingJoin.code === store.get("table")) store.del("table");
      S.pendingJoin = null;
      if (!silent) toast(errText(m), true);
      render();
      return;
    }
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
    S.table = null;
    S.sel = [];
    S.target = null;
    S.busy = null;
    store.del("table");
    if (S.modal && (S.modal.kind === "result" || S.modal.kind === "leave")) S.modal = null;
    S.screen = "home";
  }

  function onState(tbl) {
    if (S.leftCode && tbl.code === S.leftCode) return;
    const prev = S.table;
    if (S.pendingJoin && S.pendingJoin.code === tbl.code) S.pendingJoin = null;
    if (!prev || prev.code !== tbl.code) {
      S.sel = [];
      S.target = null;
      S.seen = new Set();
      S.resultShownRev = -1;
    }
    S.table = tbl;
    S.tableAt = Date.now();
    store.set("table", tbl.code);
    if (S.busy && (tbl.rev > S.busy.rev || tbl.your_req >= S.busy.req)) S.busy = null;
    S.lastReq = Math.max(S.lastReq, tbl.your_req || 0);

    // Taymer: bir yurish uchun to'liq vaqtni eslab qolamiz.
    const key = tbl.rev + ":" + (tbl.pending || []).join(",");
    if (tbl.deadline_ms != null) {
      if (key !== S.deadlineKey || !S.deadlineTotal) S.deadlineTotal = Math.max(tbl.deadline_ms, 1000);
      S.deadlineAt = performance.now() + tbl.deadline_ms;
    } else {
      S.deadlineAt = 0;
    }
    S.deadlineKey = key;

    // Tanlangan kartalar hali qo'lda bo'lsa qoladi.
    const hand = myHand(tbl);
    S.sel = S.sel.filter((c) => hand.includes(c));
    if (S.target && !(durakView(tbl) && durakView(tbl).table.some((p) => p.attack === S.target && !p.defense))) S.target = null;

    const wasMine = prev && prev.code === tbl.code && isMyTurn(prev);
    if (isMyTurn(tbl) && !wasMine) haptic("turn");

    if (tbl.stage === "finished" && S.resultShownRev < 0) {
      S.resultShownRev = tbl.rev;
      S.modal = { kind: "result" };
      haptic("success");
    }
    if (tbl.stage !== "finished") {
      S.resultShownRev = -1;
      if (S.modal && S.modal.kind === "result") S.modal = null;
    }
    render();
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
    if ((tbl.pending || []).includes(tbl.you)) return true;
    const b = buraView(tbl);
    return !!(b && !b.deal.finished && b.deal.combination_claimant === tbl.you);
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
  function cleanCode(s) {
    const m = String(s).toUpperCase().match(/(?:JOIN_|JOIN=)?([A-Z0-9]{6})\s*$/);
    return m ? m[1] : "";
  }

  // ---------- yurish yuborish ----------
  function act(move) {
    const tbl = S.table;
    if (!tbl || S.busy) return;
    const req = Math.max(tbl.your_req || 0, S.lastReq) + 1;
    S.lastReq = req;
    if (!send({ type: "action", code: tbl.code, rev: tbl.rev, req, move })) {
      toast(t("offline"), true);
      return;
    }
    S.busy = { req, rev: tbl.rev };
    haptic("medium");
    const busy = S.busy;
    setTimeout(() => { if (S.busy === busy) { S.busy = null; render(); } }, 6000);
    render();
  }

  // ---------- xabarlar ----------
  let toastTimer = 0;
  function toast(text, err) {
    $toast.textContent = text;
    $toast.className = "show" + (err ? " err" : "");
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { $toast.className = ""; }, 2600);
  }

  // ---------- chizish ----------
  function render() {
    document.documentElement.lang = lang;
    let html;
    if (S.authError) html = authScreen();
    else if (!initData()) html = openInTelegram();
    else if (!S.me) html = splash();
    else if (S.table && S.table.stage === "waiting") html = waitingRoom(S.table);
    else if (S.table) html = gameScreen(S.table);
    else if (S.screen === "open") html = openTablesScreen();
    else if (S.screen === "tasks") html = tasksScreen();
    else if (S.screen === "league") html = leagueScreen();
    else if (S.screen === "tours") html = toursScreen();
    else if (S.screen === "tour") html = tourScreen();
    else if (S.screen === "admin" && S.admin) html = adminScreen();
    else html = homeScreen();
    if (S.me && S.conn !== "open") html += `<div class="netbar">${esc(t("offline"))}</div>`;
    $app.innerHTML = html;
    afterRender();
    renderModal();
    syncTelegram();
    tick();
  }

  function splash() {
    return `<div class="splash"><div class="logo">KartaXona</div><div class="spinner"></div><div class="muted">${esc(t("connecting"))}</div></div>`;
  }

  function authScreen() {
    return `<div class="splash"><div class="logo">KartaXona</div><p class="muted">${esc(t("e_auth"))}</p>
      ${tg ? `<button class="btn gold" data-act="close-app" style="max-width:260px">${esc(t("back"))}</button>` : ""}</div>`;
  }

  function openInTelegram() {
    const bot = S.config.bot;
    return `<div class="splash"><div class="logo">KartaXona</div><div class="tagline">Bura · 6 krit</div>
      <h2>${esc(t("open_tg_title"))}</h2><p class="muted" style="max-width:320px">${esc(t("open_tg_text"))}</p>
      ${bot ? `<a class="btn gold" style="max-width:260px;text-decoration:none" href="https://t.me/${esc(bot)}">${esc(t("open_bot"))}</a>` : ""}</div>`;
  }

  function langSwitch() {
    return `<div class="seg lang" role="group">${LANGS.map((l) => `<button class="${l === lang ? "on" : ""}" data-act="lang" data-v="${l}">${l.toUpperCase()}</button>`).join("")}</div>`;
  }

  function homeScreen() {
    const fan = (cards) => `<span class="fan">${cards.map((c) => `<img src="assets/cards/${c}.webp" alt="">`).join("")}</span>`;
    return `<div class="screen">
      <div class="home-head"><div class="hello">${esc(t("hello", { name: S.me.name }))}</div>
        <button class="chip" data-act="wallet" aria-label="${esc(t("wallet"))}">${S.wallet ? coin(S.wallet.balance) : "—"}</button>${langSwitch()}</div>
      ${S.wallet && S.wallet.daily_ready ? `<button class="btn green slim gift" data-act="daily">${esc(t("daily_ready", { n: fmt(S.wallet.daily_amount) }))}</button>` : ""}
      <div class="brand"><div class="logo">KartaXona</div><div class="tagline">Bura · 6 krit</div></div>
      <div class="lbl muted small center">${esc(t("choose_game"))}</div>
      <div class="games">
        <button class="tile ${S.game === "bura" ? "on" : ""}" data-act="game" data-v="bura">${fan(["AS", "10S", "KS"])}<b>${esc(t("bura"))}</b><span>${esc(t("bura_desc"))}</span></button>
        <button class="tile ${S.game === "durak" ? "on" : ""}" data-act="game" data-v="durak">${fan(["6H", "QD", "AC"])}<b>${esc(t("durak"))}</b><span>${esc(t("durak_desc"))}</span></button>
      </div>
      <div class="menu">
        <button class="btn gold big" data-act="setup" data-v="bot">${esc(t("play_bot"))}</button>
        <div class="row2">
          <button class="btn" data-act="setup" data-v="friends">${esc(t("play_friends"))}</button>
          <button class="btn" data-act="open-list">${esc(t("open_tables"))}</button>
        </div>
        <button class="btn ghost" data-act="code">${esc(t("join_code"))}</button>
        <button class="btn tours-btn" data-act="tours">🏆 ${esc(t("tours"))}</button>
        <div class="row2">
          <button class="btn ghost" data-act="league">${esc(t("league"))}</button>
          <button class="btn ghost" data-act="tasks">${esc(t("tasks"))}</button>
          ${S.admin ? `<button class="btn ghost" data-act="admin">${esc(t("admin_panel"))}</button>` : ""}
        </div>
      </div>
      <p class="tip">${esc(t(S.game === "durak" ? "tip_durak" : "tip_bura"))}</p>
      <div class="foot"><button class="link" data-act="rules">${esc(t("rules"))}</button></div>
    </div>`;
  }

  function openTablesScreen() {
    const list = S.openList;
    let body;
    if (!list) body = `<div class="empty"><div class="spinner" style="margin:0 auto"></div></div>`;
    else if (!list.length) body = `<div class="empty">${esc(t("no_open"))}</div>`;
    else {
      body = `<div class="list">${list.map((x) => `<button class="row" data-act="join" data-v="${esc(x.code)}">
        <div class="grow"><b>${esc(gameName(x.game))}${x.game === "bura" ? ` · ${esc(t("limit", { n: x.penalty_limit }))}` : x.passing ? ` · ${esc(t("passing"))}` : ""}</b>
        <small>${esc(t("host", { name: x.host }))} · ${esc(x.code)}</small></div>
        ${x.stake ? coin(x.stake, x.stake > balance() ? "poor" : "") : ""}<span class="cnt">${x.seated}/${x.players}</span></button>`).join("")}</div>`;
    }
    return `<div class="screen">
      <div class="bar"><button class="iconbtn" data-act="home" aria-label="${esc(t("back"))}">‹</button><h2>${esc(t("open_tables"))}</h2>
      <button class="iconbtn" data-act="open-list" aria-label="${esc(t("refresh"))}">↻</button></div>
      ${body}
      <button class="btn gold" data-act="setup" data-v="public">${esc(t("create"))}</button>
    </div>`;
  }

  function backBar(title, extra) {
    return `<div class="bar"><button class="iconbtn" data-act="home" aria-label="${esc(t("back"))}">‹</button><h2>${esc(title)}</h2>${extra || ""}</div>`;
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
    return `<div class="screen">${backBar(t("tasks"))}<p class="tip">${esc(t("tasks_hint"))}</p>${body}</div>`;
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
    const top = L.top.length ? `<div class="list board">${L.top.map((r) => `<div class="row ${r.id === S.me.id ? "me" : ""}"><span class="rk">${r.rank}</span>
        <div class="grow"><b>${esc(r.name)}</b><small>${LEAGUE_ICON[r.league]} ${esc(t("lg_" + r.league))} · ${esc(t("lg_gw", { g: r.games, w: r.wins }))}</small></div><span class="cnt">${r.rating}</span></div>`).join("")}</div>`
      : `<div class="empty">${esc(t("lg_empty"))}</div>`;
    return `<div class="screen">${backBar(t("league"))}${tabs}${card}${season}${ladder}<div class="lbl muted small">${esc(t("lg_top"))}</div>${top}</div>`;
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
    return `<div class="screen admin">${backBar(t("admin_panel"), `<button class="iconbtn" data-act="admin" aria-label="${esc(t("refresh"))}">↻</button>`)}${head}${body}</div>`;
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
            ${p.admins.some((a) => a.id === x.id) ? `<span class="badge">${esc(t("admin"))}</span>` : `<button class="btn slim gold" data-act="admin-add" data-v="${x.id}">${esc(t("make_admin"))}</button>`}</div>`).join("");
      add = `<div class="panel"><div class="lbl">${esc(t("add_admin"))}</div>
        <div class="inline">${input("q", t("find_hint"))}<button class="btn slim gold" data-act="admin-find">${esc(t("find"))}</button></div>
        <div class="muted small">${esc(t("add_admin_hint"))}</div>${found}</div>`;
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
    const seats = tbl.seats.map((s, i) => s
      ? `<div class="seat filled"><div class="ava ${s.bot ? "bot" : ""}">${initial(s.name)}</div><div class="grow"><b>${esc(i === tbl.you ? `${s.name} (${t("you")})` : s.name)}</b> ${seatBadges(s)}</div></div>`
      : `<div class="seat"><div class="ava gone">?</div><div class="grow muted">${esc(t("empty_seat"))}<span class="dots"></span></div></div>`).join("");
    const opts = tbl.game === "bura"
      ? `${t("limit", { n: tbl.penalty_limit })}${tbl.closed_discards ? " · " + t("closed_discards") : ""}`
      : (tbl.passing ? t("passing") : "");
    return `<div class="screen">
      <div class="bar"><button class="iconbtn" data-act="leave" aria-label="${esc(t("leave"))}">‹</button><h2>${esc(t("waiting_title"))}</h2></div>
      <div class="panel codebox"><div class="muted small">${esc(t("table_code"))}</div><div class="big">${esc(tbl.code)}</div>
        <div class="muted small">${esc(gameName(tbl.game))} · ${tbl.players} ${esc(t("players").toLowerCase())}${opts ? " · " + esc(opts) : ""}</div>
        ${tbl.stake ? `<div class="small">${esc(t("stake"))}: ${coin(tbl.stake)} · ${esc(t("pot"))}: ${coin(tbl.stake * tbl.players)}</div>` : ""}</div>
      ${tbl.tour ? `<div class="panel center tour-wait" data-tour-wait>🏆 ${esc(t("tour_wait_opp", { s: tourWaitLeft(tbl) }))}</div>`
        : `<button class="btn gold big" data-act="invite">${esc(t("invite"))}</button>`}
      <div class="seats">${seats}</div>
      <button class="btn ghost" data-act="leave" style="margin-top:auto">${esc(t("leave"))}</button>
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

  function avatar(tbl, i, extra) {
    const s = tbl.seats[i];
    const pending = (tbl.pending || []).includes(i);
    const timed = pending && tbl.deadline_ms != null;
    const cls = ["ava", s && s.bot ? "bot" : "", pending ? "turn" : "", timed ? "ring" : "", extra || ""].join(" ");
    return `<div class="${cls}" ${timed ? "data-timer" : ""}>${initial(s && s.name)}</div>`;
  }

  function minis(n) {
    const k = Math.min(n, 6);
    return `<span class="minis">${Array.from({ length: k }, () => `<i class="mini back"></i>`).join("")}</span>`;
  }

  function opponent(tbl, i, counts, meta) {
    const s = tbl.seats[i];
    const out = meta.out;
    return `<div class="opp">${avatar(tbl, i, out ? "gone" : "")}
      <div class="col"><div class="name">${esc(s.name)}</div>
      <div class="meta">${counts > 0 ? `${minis(counts)}<span class="num">${counts}</span>` : ""}${meta.badges || ""}${seatBadges(s)}</div></div></div>`;
  }

  function topBar(tbl, info, trump, stock) {
    const opps = opponentSeats(tbl).map((i) => opponent(tbl, i, info.counts[i] || 0, info.meta(i))).join("");
    return `<div class="g-top">
      <button class="iconbtn" data-act="leave" aria-label="${esc(t("leave"))}">‹</button>
      <div class="info"><b>${esc(gameName(tbl.game))}</b>${tbl.stake ? " " + coin(tbl.stake * tbl.players, "pot") : ""}<br>${info.line}</div>
      <div class="opps">${opps}</div>
      <div class="trumpbox"><div class="stock"><b>${stock}</b>${esc(t("deck"))}</div>
        <div class="tc" title="${esc(t("trump"))}"><div class="card">${cardImg(trump)}</div></div></div>
    </div>`;
  }

  function statusPill(tbl, extra) {
    if (tbl.stage === "finished") return `<div class="status">${esc(t("result_title"))}</div>`;
    if (extra) return `<div class="status">${esc(extra)}</div>`;
    if (isMyTurn(tbl)) return `<div class="status mine"><span class="dot"></span>${esc(S.busy ? t("sending") : t("your_turn"))} <span data-countdown></span></div>`;
    const p = (tbl.pending || []).filter((i) => i !== tbl.you);
    if (!p.length) return "";
    return `<div class="status">${esc(t("waiting_for", { name: p.map((i) => seatName(tbl, i)).join(", ") }))} <span data-countdown></span></div>`;
  }

  // Yangi paydo bo'lgan kartalarga animatsiya.
  function fresh(key) {
    S.nextSeen.add(key);
    return S.seen.has(key) ? "" : " enter";
  }

  function tableCard(c, cls) {
    return `<div class="card tcard ${cls || ""}${fresh("t:" + c)}">${cardImg(c)}</div>`;
  }
  function backCard() { return `<div class="card tcard back"></div>`; }

  function handHtml(cards, opts) {
    const wait = opts.wait ? " wait" : "";
    return `<div class="hand${wait}" data-hand>${cards.map((c) => {
      const cls = ["card", S.sel.includes(c) ? "sel" : "", opts.dim && opts.dim(c) ? "dim" : "", suit(c) === opts.trump ? "trump" : ""].join(" ");
      return `<button class="${cls}${fresh("h:" + c)}" data-act="card" data-v="${c}" aria-pressed="${S.sel.includes(c)}">${cardImg(c)}</button>`;
    }).join("")}</div>`;
  }

  function meBar(tbl, right) {
    const i = tbl.you;
    if (i == null) return "";
    const s = tbl.seats[i];
    return `<div class="mebar">${avatar(tbl, i)}<div class="grow"><b>${esc(s ? s.name : t("you"))}</b><br>${right.left || ""}</div>
      <div class="score">${right.score || ""}</div></div>`;
  }

  function gameScreen(tbl) {
    S.nextSeen = new Set();
    const html = tbl.game === "bura" ? buraScreen(tbl) : durakScreen(tbl);
    S.seen = S.nextSeen;
    return html;
  }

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

    const info = {
      counts: d.hand_counts,
      line: esc(t("deal_n", { n: g.deal_no })) + " · " + esc(t("limit", { n: tbl.penalty_limit })),
      meta: (i) => ({
        out: g.out[i],
        badges: g.out[i] ? `<span class="badge red">${esc(t("out"))}</span>` : `<span class="badge" title="${esc(t("penalty"))}">${g.penalties[i]}/${tbl.penalty_limit}</span>`,
      }),
    };

    let board = "";
    let caption = "";
    if (g.last_deal && d.finished) {
      board = dealSummary(tbl, g);
    } else if (trick) {
      board = `<div class="board">${trick.plays.map((p) => buraPlay(tbl, p, trick.best_seat)).join("")}</div>`;
      if (trick.combination) caption = `<div class="combo">★ ${esc(t(trick.combination))}</div>`;
    } else if (d.last_trick) {
      const lt = d.last_trick;
      board = `<div class="board past">${lt.plays.map((p) => buraPlay(tbl, p, lt.best_seat, true)).join("")}</div>`;
      caption = `<div class="combo">${esc(t("last_trick", { name: seatName(tbl, lt.best_seat) }))}</div>`;
    }

    // Tugmalar va maslahat
    let hint = "";
    let actions = "";
    if (mine) {
      if (!trick) {
        const ok = S.sel.length >= 1 && S.sel.every((c) => suit(c) === suit(S.sel[0]));
        hint = d.combination_claimant === you && d.turn !== you ? t("b_combo") : t("b_lead_hint");
        actions = `<button class="btn gold" data-act="bura-play" ${ok && !S.busy ? "" : "disabled"}>${esc(t("b_lead"))}${S.sel.length ? " · " + S.sel.length : ""}</button>`;
      } else {
        const k = trick.plays[0].count;
        const best = trick.plays.find((p) => p.seat === trick.best_seat);
        const beats = best && best.cards && S.sel.length === k && setBeats(S.sel, best.cards, trumpSuit);
        hint = t("b_reply_hint", { k });
        const sub = S.sel.length === k ? `<span class="sub">${esc(t(beats ? "b_beats" : "b_discards"))}</span>` : "";
        actions = `<button class="btn ${beats ? "green" : "gold"}" data-act="bura-play" ${S.sel.length === k && !S.busy ? "" : "disabled"}>${esc(t("b_reply"))} ${S.sel.length}/${k} ${sub}</button>`;
      }
    }
    const pts = `${esc(t("points"))}: <b>${d.my_points}</b>`;
    const pen = you != null ? `${esc(t("penalty"))}: <b>${g.penalties[you]}</b>/${tbl.penalty_limit}` : "";

    return `<div class="game bura">
      ${topBar(tbl, info, d.trump_card, d.stock)}
      <div class="felt">${statusPill(tbl)}${board}${caption}</div>
      <div class="controls">
        ${meBar(tbl, { left: pts, score: pen })}
        <div class="hint">${esc(hint)}</div>
        <div class="actions">${actions}</div>
      </div>
      ${handHtml(hand, { trump: trumpSuit, wait: !mine })}
    </div>`;
  }

  function buraPlay(tbl, p, bestSeat, past) {
    const cards = p.cards ? p.cards.map((c) => tableCard(c)).join("") : Array.from({ length: p.count }, backCard).join("");
    const cls = p.seat === bestSeat ? "win" : "lose";
    return `<div class="play ${past ? "" : cls}"><div class="cards">${cards}</div><div class="who">${esc(seatName(tbl, p.seat))}</div></div>`;
  }

  function dealSummary(tbl, g) {
    const r = g.last_deal;
    const rows = r.points.map((p, i) => (p == null || !tbl.seats[i]) ? "" : `<div class="st ${i === tbl.you ? "me" : ""}">
      <div class="grow">${esc(seatName(tbl, i))}${r.last_trick_winner === i ? " ★" : ""}</div>
      <div>${p} ${esc(t("points").toLowerCase())}</div>
      <div class="badge ${r.penalties_added[i] ? "red" : "green"}">+${r.penalties_added[i] || 0}</div></div>`).join("");
    return `<div class="panel" style="min-width:min(320px,88vw)"><h3 class="center" style="margin-bottom:8px">${esc(t("deal_over"))}</h3><div class="standings">${rows}</div></div>`;
  }

  // ---------- 6 krit (durak) ----------
  function nextActive(v, seat) {
    const n = v.out.length;
    let s = (seat + 1) % n;
    while (v.out[s] && s !== seat) s = (s + 1) % n;
    return s;
  }

  function durakOptions(tbl, v) {
    const you = tbl.you;
    const o = { role: "none" };
    if (you == null || v.finished || v.out[you] || tbl.stage !== "playing") return o;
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
    o.canDone = (v.taking || allBeaten) && !v.done[you];
    return o;
  }

  function durakScreen(tbl) {
    const v = durakView(tbl);
    if (!v) return splash();
    const trumpSuit = suit(v.trump_card);
    const you = tbl.you;
    const o = durakOptions(tbl, v);
    const hand = sortHand(v.hand, trumpSuit, durakRank);

    const info = {
      counts: v.hand_counts,
      line: esc(t("limit", { n: v.limit })) + (v.passing ? " · " + esc(t("passing")) : ""),
      meta: (i) => {
        let b = "";
        if (v.out[i]) b = `<span class="badge green">${esc(t("out"))}</span>`;
        else if (i === v.defender) b = `<span class="badge red">${esc(t("role_defend"))}</span>`;
        else if (i === v.attacker) b = `<span class="badge gold">${esc(t("role_attack"))}</span>`;
        if (v.done[i] && !v.out[i] && i !== v.defender) b += ` <span class="badge">✓</span>`;
        return { out: v.out[i], badges: b };
      },
    };

    // Himoyada bitta karta tanlangan bo'lsa, u yopa oladigan stol kartalari belgilanadi.
    let targets = [];
    if (o.role === "defend" && o.targetsFor && S.sel.length === 1) targets = o.targetsFor(S.sel[0]);
    const pairs = v.table.map((p) => {
      const isT = targets.includes(p.attack);
      return `<div class="pair${isT ? " target" : ""}" ${isT ? `data-act="target" data-v="${p.attack}"` : ""}>
        ${tableCard(p.attack, "a")}${p.defense ? tableCard(p.defense, "d") : ""}</div>`;
    }).join("");
    const board = v.table.length ? `<div class="board">${pairs}</div>` : "";

    let hint = "";
    const btns = [];
    const dis = (ok) => (ok && !S.busy ? "" : "disabled");
    let dim = null;
    if (o.role === "attack") {
      if (o.lead) {
        hint = t("d_attack_hint");
        dim = S.sel.length ? (c) => rank(c) !== rank(S.sel[0]) : null;
        btns.push(`<button class="btn gold" data-act="d-attack" ${dis(o.canAttack(S.sel))}>${esc(t("d_attack"))}${S.sel.length ? " · " + S.sel.length : ""}</button>`);
      } else {
        hint = o.room > 0 ? t("d_throw_hint", { done: t(v.taking ? "d_enough" : "d_bito") }) : "";
        dim = (c) => !o.fits(c) || o.room <= 0;
        if (o.room > 0) btns.push(`<button class="btn gold" data-act="d-attack" ${dis(o.canAttack(S.sel))}>${esc(t("d_throw"))}${S.sel.length ? " · " + S.sel.length : ""}</button>`);
        if (o.canDone) btns.push(`<button class="btn green" data-act="d-done" ${dis(true)}>${esc(t(v.taking ? "d_enough" : "d_bito"))}</button>`);
      }
    } else if (o.role === "defend" && o.open) {
      hint = targets.length > 1 ? t("d_pick_target") : t("d_defend_hint");
      dim = (c) => !o.canBeat(c) && !(o.transferRank && rank(c) === o.transferRank);
      const one = S.sel.length === 1 && targets.length >= 1;
      btns.push(`<button class="btn gold" data-act="d-beat" ${dis(one)}>${esc(t("d_beat"))}</button>`);
      if (o.canTransfer && o.canTransfer(S.sel)) btns.push(`<button class="btn" data-act="d-transfer" ${dis(true)}>${esc(t("d_transfer"))}</button>`);
      if (o.canTake) btns.push(`<button class="btn red" data-act="d-take" ${dis(true)}>${esc(t("d_take"))}</button>`);
    }

    const taking = v.taking ? t("d_taking", { name: seatName(tbl, v.defender) }) : "";
    const role = you == null ? "" : v.out[you] ? t("out") : you === v.defender ? t("role_defend") : you === v.attacker ? t("role_attack") : "";
    const left = role ? `<span class="badge ${you === v.defender ? "red" : "gold"}">${esc(role)}</span>` : "";
    const score = `${v.table.length}/${v.limit}`;
    const myTurn = isMyTurn(tbl);

    return `<div class="game durak">
      ${topBar(tbl, info, v.trump_card, v.stock)}
      <div class="felt">${statusPill(tbl, taking && !myTurn ? taking : "")}${board}</div>
      <div class="controls">
        ${meBar(tbl, { left, score: `<b>${score}</b>` })}
        <div class="hint">${esc(hint)}</div>
        <div class="actions">${btns.join("")}</div>
      </div>
      ${handHtml(hand, { trump: trumpSuit, dim, wait: !btns.length })}
    </div>`;
  }

  // ---------- modal oynalar ----------
  function renderModal() {
    const m = S.modal;
    const key = m ? m.kind + (m.kind === "setup" ? ":" + m.mode : "") : "";
    // Kirish maydoni bor oynani har safar qayta chizmaymiz (fokus yo'qolmasin).
    if (m && (m.kind === "code" || m.kind === "tournew") && $modal.dataset.key === key && !m.dirty) return;
    if (m) m.dirty = false;
    $modal.dataset.key = key;
    if (!m) { $modal.innerHTML = ""; return; }
    let body = "";
    if (m.kind === "setup") body = setupSheet(m.mode);
    else if (m.kind === "code") body = codeSheet();
    else if (m.kind === "rules") body = `<h2>${esc(t("rules"))}: ${esc(gameName(S.game))}</h2><div class="txt">${esc(t(S.game === "durak" ? "rules_durak" : "rules_bura"))}</div>
      <button class="btn" data-act="close">${esc(t("back"))}</button>`;
    else if (m.kind === "leave") body = `<h2>${esc(t("leave"))}?</h2><div class="txt">${esc(t("leave_confirm"))}</div>
      <div class="btns"><button class="btn" data-act="close">${esc(t("stay"))}</button><button class="btn red" data-act="leave-yes">${esc(t("leave"))}</button></div>`;
    else if (m.kind === "result") body = resultSheet();
    else if (m.kind === "wallet") body = walletSheet();
    else if (m.kind === "tournew") body = tourCreateSheet();
    else if (m.kind === "tourmatch") body = tourMatchSheet(m);
    const dismiss = m.kind === "result" ? "" : `data-act="backdrop"`;
    $modal.innerHTML = `<div class="backdrop" ${dismiss}><div class="sheet" role="dialog" aria-modal="true">${body}</div></div>`;
    if (m.kind === "code") {
      const inp = $modal.querySelector("input");
      setTimeout(() => inp && inp.focus(), 60);
    }
  }

  function seg(name, values, current, label, off, actName) {
    return `<div class="seg" role="group">${values.map((v) => `<button class="${String(v) === String(current) ? "on" : ""}" data-act="${actName || "opt"}" data-k="${name}" data-v="${v}" ${off && off(v) ? "disabled" : ""}>${esc(label ? label(v) : v)}</button>`).join("")}</div>`;
  }
  function toggle(name, on, title, hint) {
    return `<button class="toggle ${on ? "on" : ""}" data-act="opt" data-k="${name}" data-v="${on ? "0" : "1"}" role="switch" aria-checked="${on}">
      <span class="txt"><b>${esc(title)}</b><small>${esc(hint)}</small></span><span class="knob"></span></button>`;
  }

  function setupSheet(mode) {
    const s = S.setup;
    const parts = [`<h2>${esc(gameName(S.game))} · ${esc(t(mode === "bot" ? "play_bot" : mode === "public" ? "open_tables" : "play_friends"))}</h2>`];
    parts.push(`<div class="field"><div class="lbl">${esc(t("players"))}</div>${seg("players", [2, 3, 4], s.players)}</div>`);
    if (S.game === "bura") {
      parts.push(`<div class="field"><div class="lbl">${esc(t("penalty_limit"))}</div>${seg("penalty_limit", [6, 8, 12], s.penalty_limit)}</div>`);
      parts.push(toggle("closed_discards", s.closed_discards, t("closed_discards"), t("closed_hint")));
    } else {
      parts.push(toggle("passing", s.passing, t("passing"), t("passing_hint")));
    }
    if (mode !== "bot") {
      const cur = mode === "public" ? "public" : s.mode;
      parts.push(`<div class="field"><div class="lbl">${esc(t("who_joins"))}</div>${seg("mode", ["friends", "public"], cur, (v) => t("mode_" + v))}</div>`);
      const stake = s.stake > balance() ? 0 : s.stake || 0;
      parts.push(`<div class="field"><div class="lbl">${esc(t("stake"))}</div>${seg("stake", STAKES, stake, (v) => (v ? short(v) : t("stake_free")), (v) => v > balance())}
        <div class="muted small">${esc(t("stake_hint"))}</div></div>`);
    }
    parts.push(`<div class="btns"><button class="btn" data-act="close">${esc(t("back"))}</button><button class="btn gold" data-act="create">${esc(t("create"))}</button></div>`);
    return parts.join("");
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
      hero = mine ? (mine.place === 1 ? t("you_won") : t("you_place", { n: mine.place })) : t("result_title");
      list = st.map((x) => x.seats.map((i) => `<div class="st ${i === tbl.you ? "me" : ""}"><span class="pl">${x.place}</span>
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
    if (tbl.stake && tbl.you != null) {
      const d = tbl.result ? tbl.result[tbl.you] : undefined;
      coins = d == null ? `<div class="center muted small">${esc(t(tbl.result ? "result_none" : "result_pending"))}</div>`
        : `<div class="center delta ${d > 0 ? "up" : d < 0 ? "down" : ""}">${d > 0 ? "+" : ""}${coin(d)}</div>`;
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
    return `<div class="result-hero">${esc(hero)}</div>${coins}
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
      ${w ? (w.daily_ready ? `<button class="btn green" data-act="daily">${esc(t("daily_ready", { n: fmt(w.daily_amount) }))}</button>`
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
    S.screen = "home";
    render();
  }

  // ---------- bosishlar ----------
  const handlers = {
    lang(v) { lang = v; store.set("lang", v); render(); },
    game(v) { S.game = v; store.set("game", v); haptic("select"); render(); },
    setup(v) { S.modal = { kind: "setup", mode: v }; render(); },
    opt(v, el) {
      const k = el.dataset.k;
      S.setup[k] = k === "players" || k === "penalty_limit" || k === "stake" ? parseInt(v, 10) : k === "mode" ? v : v === "1";
      if (k === "mode" && S.modal && S.modal.mode === "public") S.modal.mode = "friends";
      store.set("setup", S.setup);
      haptic("select");
      render();
    },
    create() {
      const mode = S.modal.mode === "bot" ? "bot" : S.modal.mode === "public" ? "public" : S.setup.mode;
      const s = S.setup;
      const msg = { type: "create_table", game: S.game, mode, players: s.players };
      if (S.game === "bura") Object.assign(msg, { penalty_limit: s.penalty_limit, closed_discards: s.closed_discards });
      else msg.passing = s.passing;
      if (mode !== "bot" && s.stake && s.stake <= balance()) msg.stake = s.stake;
      S.modal = null;
      S.leftCode = null;
      if (!send(msg)) toast(t("offline"), true);
      render();
    },
    "open-list"() { S.screen = "open"; S.openList = null; send({ type: "open_tables" }); render(); },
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
    league() { S.screen = "league"; send({ type: "league", game: S.leagueGame }); render(); },
    "league-game"(v) { S.leagueGame = v; send({ type: "league", game: v }); render(); },
    tasks() { S.screen = "tasks"; S.tasks = null; send({ type: "tasks" }); render(); },
    "task-open"(v) {
      if (tg && tg.openTelegramLink && /^https:\/\/t\.me\//.test(v)) tg.openTelegramLink(v);
      else window.open(v, "_blank", "noopener");
    },
    "task-check"(v) { send({ type: "check_task", id: parseInt(v, 10) }); haptic("light"); },
    admin() { S.screen = "admin"; send({ type: "admin" }); render(); },
    "admin-tab"(v) { S.adminTab = v; render(); },
    "admin-find"() {
      const q = (S.form.q || "").trim();
      if (q) send({ type: "admin_find", query: q });
    },
    "admin-add"(v) { send({ type: "admin_add", player: parseInt(v, 10) }); },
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
      if (S.modal) S.modal.dirty = true;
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
      if (tg && tg.openTelegramLink && S.config.bot) tg.openTelegramLink(`https://t.me/share/url?url=${enc(link)}&text=${enc(text)}`);
      else if (navigator.share) navigator.share({ title: "KartaXona", text, url: link }).catch(() => {});
      else copy(link);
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
    daily() { send({ type: "claim_daily" }); haptic("light"); if (S.modal && S.modal.kind === "wallet") send({ type: "history" }); },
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
      const text = t("invite_text", { game: gameName(tbl.game), seated: tbl.seats.filter(Boolean).length, players: tbl.players });
      if (tg && tg.openTelegramLink && S.config.bot) {
        tg.openTelegramLink(`https://t.me/share/url?url=${enc(link)}&text=${enc(text)}`);
      } else if (navigator.share) {
        navigator.share({ title: "KartaXona", text, url: link }).catch(() => {});
      } else {
        copy(link);
      }
    },
    "close-app"() { try { tg.close(); } catch { /* */ } },
    card(v) { onCard(v); },
    target(v) { beat(S.sel[0], v); },
    "bura-play"() { if (S.sel.length) { act({ game: "bura", cards: S.sel.slice() }); S.sel = []; } },
    "d-attack"() { if (S.sel.length) { act({ game: "durak", action: { attack: S.sel.slice() } }); S.sel = []; } },
    "d-transfer"() { if (S.sel.length) { act({ game: "durak", action: { transfer: S.sel.slice() } }); S.sel = []; } },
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
    haptic("select");
    const i = S.sel.indexOf(c);
    if (i >= 0) { S.sel.splice(i, 1); render(); return; }
    const b = buraView(tbl);
    if (b) {
      const trick = b.deal.trick;
      if (!trick) {
        // Yurishda faqat bir mast: boshqa mast bosilsa tanlov yangidan boshlanadi.
        if (S.sel.length && suit(S.sel[0]) !== suit(c)) S.sel = [];
        if (S.sel.length >= 4) S.sel.shift();
      } else {
        const k = trick.plays[0].count;
        if (S.sel.length >= k) S.sel.shift();
      }
      S.sel.push(c);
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

  document.addEventListener("click", (ev) => {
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

  // ---------- chizilgandan keyin: qo'l kartalari ustma-ust joylashuvi ----------
  function afterRender() {
    const hand = $app.querySelector("[data-hand]");
    if (!hand) return;
    const cards = hand.querySelectorAll(".card");
    const n = cards.length;
    if (!n) return;
    const cw = cards[0].getBoundingClientRect().width || 60;
    const avail = hand.clientWidth - 16;
    const step = n > 1 ? Math.min(cw + 6, (avail - cw) / (n - 1)) : cw;
    const ov = Math.max(step, Math.min(cw * 0.22, 16)) - cw;
    hand.style.setProperty("--ov", ov.toFixed(1) + "px");
    hand.style.justifyContent = (n - 1) * (cw + ov) + cw > avail ? "flex-start" : "center";
  }
  let resizeTimer = 0;
  window.addEventListener("resize", () => { clearTimeout(resizeTimer); resizeTimer = setTimeout(afterRender, 80); });

  // ---------- taymer ----------
  function tick() {
    const left = S.deadlineAt ? Math.max(0, S.deadlineAt - performance.now()) : 0;
    const p = S.deadlineTotal ? Math.min(1, left / S.deadlineTotal) : 0;
    for (const el of $app.querySelectorAll("[data-timer]")) {
      el.style.setProperty("--p", p.toFixed(3));
      el.classList.toggle("urgent", left < 8000);
    }
    const txt = S.deadlineAt ? Math.ceil(left / 1000) + "s" : "";
    for (const el of $app.querySelectorAll("[data-countdown]")) el.textContent = txt;
    // Turnir taymerlari.
    for (const el of $app.querySelectorAll("[data-tour-left]")) {
      const id = el.dataset.tourLeft;
      const tr = (S.tour && S.tour.id === id && S.tour) || (S.tours || []).find((x) => x.id === id);
      if (tr) el.textContent = t("tour_starts", { t: leftText(tourLeft(tr)) });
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
  }
  boot();
})();
