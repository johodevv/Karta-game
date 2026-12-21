// KartaXona effektlari: karta tarqatish, stolga uchish, olib ketish, g'alaba, tangalar, tugma to'lqini.
// Ishlash tartibi: render oldidan FX.capture() eski joylarni eslab qoladi, render keyin FX.play()
// yangi va yo'qolgan kartalarni topib, ularni Web Animations API bilan uchiradi.
// Hamma effekt pointer-events: none qatlamda, o'yin mantiqiga aralashmaydi.
(() => {
  "use strict";

  const reduced = () => window.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches;
  let layer = null;
  function fxLayer() {
    if (!layer || !layer.isConnected) {
      layer = document.createElement("div");
      layer.id = "fx";
      document.body.appendChild(layer);
    }
    return layer;
  }
  const center = (r) => ({ x: r.left + r.width / 2, y: r.top + r.height / 2 });
  const rectOf = (el) => { const r = el.getBoundingClientRect(); return { left: r.left, top: r.top, width: r.width, height: r.height }; };
  const visible = (r) => r && r.width > 0 && r.height > 0;
  // Uchib ketayotgan kartalar: kalit -> tugash vaqti. Render DOM ni almashtirsa ham uchish
  // shu ondagi joyidan davom etadi (getBoundingClientRect animatsiyadagi joyni beradi).
  const inflight = new Map();

  // ---------- holatni eslab qolish ----------
  function capture(root) {
    const game = root.querySelector(".game");
    if (!game) return null;
    const snap = { hand: new Map(), felt: new Map(), seats: new Map(), stackLive: !!root.querySelector(".stack:not(.past)") };
    for (const el of game.querySelectorAll(".hand .card[data-v]")) snap.hand.set(el.dataset.v, rectOf(el));
    for (const el of game.querySelectorAll(".felt [data-c]")) snap.felt.set(el.dataset.c, { rect: rectOf(el), html: el.outerHTML });
    for (const el of game.querySelectorAll("[data-seat]")) snap.seats.set(el.dataset.seat, { rect: rectOf(el), n: +el.dataset.n || 0 });
    return snap;
  }

  // Stolga birinchi kirganda: hamma kartalar kolodadan tarqatiladi.
  function empty(root) {
    const game = root.querySelector(".game");
    if (!game) return null;
    const snap = { hand: new Map(), felt: new Map(), seats: new Map(), stackLive: false };
    for (const el of game.querySelectorAll(".felt [data-c]")) snap.felt.set(el.dataset.c, { rect: rectOf(el), html: el.outerHTML });
    for (const el of game.querySelectorAll("[data-seat]")) snap.seats.set(el.dataset.seat, { rect: rectOf(el), n: 0 });
    return snap;
  }

  // ---------- uchiruvchi ----------
  // el: joyiga qo'yilgan haqiqiy element; from: boshlang'ich to'rtburchak.
  function flyIn(el, from, opts) {
    const to = el.getBoundingClientRect();
    if (!visible(from) || !visible(to)) return;
    const key = el.dataset.v || el.dataset.c;
    if (key) inflight.set(key, performance.now() + (opts.dur || 380) + (opts.delay || 0));
    const a = center(from), b = center(to);
    const s = Math.max(0.35, Math.min(1.6, from.width / to.width));
    const rot = opts.rot ?? 0;
    el.classList.remove("enter");
    el.animate([
      { transform: `translate(${a.x - b.x}px, ${a.y - b.y}px) scale(${s}) rotate(${rot}deg)`, opacity: opts.fade ? 0 : 1 },
      { offset: 0.75, transform: `translate(0, 0) scale(1.06) rotate(0deg)`, opacity: 1 },
      { transform: "none", opacity: 1 },
    ], { duration: opts.dur || 380, delay: opts.delay || 0, easing: "cubic-bezier(.2,.8,.25,1)", fill: "backwards" });
  }

  // Eski karta nusxasini eski joyida chizib, manzilga uchirib yo'qotadi.
  function flyOut(html, from, toRect, opts) {
    if (!visible(from)) return;
    const box = document.createElement("div");
    box.className = "fx-card";
    box.innerHTML = html;
    const el = box.firstElementChild;
    if (!el) return;
    el.classList.remove("enter", "target", "drop", "past");
    Object.assign(box.style, { left: from.left + "px", top: from.top + "px", width: from.width + "px", height: from.height + "px" });
    el.style.width = "100%"; el.style.height = "100%"; el.style.margin = "0";
    fxLayer().appendChild(box);
    const a = center(from);
    let dx, dy, s = 0.5;
    if (toRect) { const b = center(toRect); dx = b.x - a.x; dy = b.y - a.y; s = Math.max(0.3, Math.min(1, toRect.height / from.height)); }
    else { dx = innerWidth + from.width - a.x; dy = -from.height * 0.4; }
    const rot = opts.rot ?? (toRect ? 0 : 35);
    const anim = box.animate([
      { transform: "none", opacity: 1 },
      { offset: 0.2, transform: "translateY(-6px) scale(1.04)", opacity: 1 },
      { transform: `translate(${dx}px, ${dy}px) scale(${s}) rotate(${rot}deg)`, opacity: toRect ? 0.15 : 0.6 },
    ], { duration: opts.dur || 520, delay: opts.delay || 0, easing: "cubic-bezier(.5,0,.3,1)", fill: "both" });
    anim.onfinish = () => box.remove();
    setTimeout(() => box.remove(), (opts.dur || 520) + (opts.delay || 0) + 400);
  }

  // Yopiq karta: kolodadan raqibga tarqatish.
  function dealBack(from, toRect, delay, backSize) {
    if (!visible(from) || !visible(toRect)) return;
    const box = document.createElement("div");
    box.className = "fx-card";
    box.innerHTML = `<div class="card back"></div>`;
    const w = backSize.w, h = backSize.h;
    const a = center(from), b = center(toRect);
    Object.assign(box.style, { left: a.x - w / 2 + "px", top: a.y - h / 2 + "px", width: w + "px", height: h + "px" });
    box.firstElementChild.style.cssText = "width:100%;height:100%";
    fxLayer().appendChild(box);
    const anim = box.animate([
      { transform: "scale(.7) rotate(-12deg)", opacity: 0 },
      { offset: 0.15, opacity: 1 },
      { transform: `translate(${b.x - a.x}px, ${b.y - a.y}px) scale(.55) rotate(8deg)`, opacity: 0.2 },
    ], { duration: 420, delay, easing: "cubic-bezier(.3,.7,.3,1)", fill: "both" });
    anim.onfinish = () => box.remove();
    setTimeout(() => box.remove(), 420 + delay + 400);
  }

  let sweepTimer = 0;
  // ---------- asosiy: render keyingi farqlar ----------
  // ctx: { winnerSeat (Bura olgan o'yinchi), game }
  function play(root, snap, ctx) {
    if (!snap || reduced()) return;
    const game = root.querySelector(".game");
    if (!game) return;
    const seatRect = (seat) => {
      const el = game.querySelector(`[data-seat="${seat}"]`);
      return el ? rectOf(el) : snap.seats.get(String(seat))?.rect;
    };
    const deckEl = game.querySelector(".deckbox .pile") || game.querySelector(".deckbox");
    const deck = deckEl ? rectOf(deckEl) : null;
    const nowSeats = new Map();
    for (const el of game.querySelectorAll("[data-seat]")) nowSeats.set(el.dataset.seat, +el.dataset.n || 0);
    const lost = [], gained = [];
    let taker = null;
    for (const [k, n] of nowSeats) {
      const old = snap.seats.get(k);
      if (!old) continue;
      if (n < old.n) lost.push(k);
      if (n > old.n) gained.push({ k, d: n - old.n });
    }

    // Durakda stoldagi kartalarni olgan raqib (kartalari ko'paygan va stol bo'shagan).
    if (ctx.game === "durak" && snap.felt.size && !game.querySelector(".felt [data-c]")) taker = gained.find((g) => g.k !== String(ctx.you) && g.d >= snap.felt.size) || null;

    // 1. Stolga yangi tushgan kartalar: o'z qo'limdan yoki raqib joyidan uchib keladi.
    // 0. Oldingi renderda uchib turgan kartalar uchishni shu joyidan davom ettiradi.
    const now = performance.now();
    const resumed = new Set();
    for (const el of game.querySelectorAll(".hand .card[data-v], .felt [data-c]")) {
      const key = el.dataset.v || el.dataset.c;
      const end = inflight.get(key);
      if (!end || end <= now) continue;
      const was = snap.hand.get(key) || (snap.felt.get(key) || {}).rect;
      if (was) { flyIn(el, was, { dur: Math.max(140, end - now) }); resumed.add(key); }
    }
    for (const [k, end] of inflight) if (end <= now) inflight.delete(k);

    const felt = [...game.querySelectorAll(".felt [data-c]")];
    const newKeys = new Set();
    let flew = 0;
    for (const el of felt) {
      const key = el.dataset.c;
      newKeys.add(key);
      if (snap.felt.has(key) || resumed.has(key)) continue;
      const fromHand = snap.hand.get(key);
      const seat = el.closest("[data-seat-of]")?.dataset.seatOf ?? lost.find((k) => k !== String(ctx.you));
      const from = fromHand || (seat != null ? seatRect(seat) : null);
      if (from) { flyIn(el, from, { rot: fromHand ? 0 : -14, delay: flew * 60, fade: !fromHand }); flew++; }
    }

    // 2. Stoldan yo'qolgan kartalar: olgan o'yinchiga yoki chiqindiga (Durakda «Bito»).
    const gone = [...snap.felt.entries()].filter(([k]) => !newKeys.has(k));
    if (gone.length) {
      const handNow = new Map([...game.querySelectorAll(".hand .card[data-v]")].map((el) => [el.dataset.v, el]));
      gone.forEach(([key, v], i) => {
        const inHand = handNow.get(key);
        if (inHand) { flyIn(inHand, v.rect, { delay: i * 40, dur: 460 }); return; }
        let to = null;
        if (ctx.game === "durak" && taker) to = seatRect(taker.k);
        else if (ctx.game === "bura") return; // Bura: oldingi qo'l allaqachon olib ketilgan, shunchaki almashtiriladi
        flyOut(v.html, v.rect, to, { delay: i * 35, dur: to ? 480 : 560 });
      });
    }

    // 3. Qo'limga yangi kelgan kartalar: kolodadan tarqatiladi (olingan kartalar yuqorida uchadi).
    const handEls = [...game.querySelectorAll(".hand .card[data-v]")];
    const fresh = handEls.filter((el) => !snap.hand.has(el.dataset.v) && !snap.felt.has(el.dataset.v) && !resumed.has(el.dataset.v));
    if (deck && fresh.length && fresh.length < handEls.length + 1) {
      fresh.forEach((el, i) => flyIn(el, deck, { rot: -20, delay: 120 + i * 90, dur: 420 }));
    }
    // Raqiblarga ham kolodadan tarqatish (stoldan olmagan bo'lsa).
    if (deck) {
      const any = game.querySelector(".hand .card") || game.querySelector(".tcard");
      const size = any ? { w: any.offsetWidth * 0.8, h: any.offsetHeight * 0.8 } : { w: 50, h: 72 };
      let k = 0;
      for (const g of gained) {
        if (g.k === String(ctx.you) || g === taker) continue;
        const to = seatRect(g.k);
        for (let j = 0; j < Math.min(g.d, 6); j++) dealBack(deck, to, 120 + (k++) * 90, size);
      }
    }

    // 4. Bura: qo'l tugadi, kartalar g'olib tomonga supuriladi, stolda xira «oxirgi qo'l» qoladi.
    // Holat <html data-sweep> da turadi, shuning uchun keyingi render ham uni buzmaydi.
    if (game.querySelector(".stack.past") && snap.stackLive && ctx.winnerSeat != null) {
      const html = document.documentElement;
      const seat = ctx.winnerSeat;
      clearTimeout(sweepTimer);
      html.dataset.sweep = "show";
      sweepTimer = setTimeout(() => {
        const st = document.querySelector(".game .stack.past");
        if (st) {
          const to = (document.querySelector(`.game [data-seat="${seat}"]`) || st).getBoundingClientRect();
          flyOut(st.outerHTML, rectOf(st), to, { dur: 560, rot: 0 });
        }
        html.dataset.sweep = "hide";
        sweepTimer = setTimeout(() => { delete html.dataset.sweep; }, 560);
      }, flew ? 1500 : 1300); // hamma kim nima bilan kesganini ko'rib olsin (server ham shuncha kutadi)
    }
  }

  // ---------- konfetti va tangalar ----------
  const COLORS = ["#ffd36b", "#ff5fa8", "#4fd8ff", "#5ee68c", "#ffffff", "#ff8a3d", "#a78bfa"];
  function confetti(n) {
    if (reduced()) return;
    const L = fxLayer();
    const W = innerWidth, H = innerHeight;
    for (let i = 0; i < (n || 90); i++) {
      const p = document.createElement("i");
      p.className = "fx-conf";
      const w = 6 + Math.random() * 6;
      p.style.cssText = `left:${W / 2}px;top:${H * 0.35}px;width:${w}px;height:${w * (0.4 + Math.random())}px;background:${COLORS[i % COLORS.length]};border-radius:${Math.random() > 0.6 ? "50%" : "2px"}`;
      L.appendChild(p);
      const ang = Math.random() * Math.PI * 2;
      const v = 140 + Math.random() * Math.min(W, 520) * 0.55;
      const dx = Math.cos(ang) * v, dy = Math.sin(ang) * v * 0.7 - 120;
      const dur = 1400 + Math.random() * 1100;
      const a = p.animate([
        { transform: "translate(0,0) rotate(0) scale(.6)", opacity: 1 },
        { offset: 0.3, transform: `translate(${dx}px, ${dy}px) rotate(${Math.random() * 360}deg) scale(1)`, opacity: 1 },
        { transform: `translate(${dx * 1.2}px, ${dy + H * 0.8}px) rotate(${Math.random() * 900}deg) scale(1)`, opacity: 0 },
      ], { duration: dur, delay: Math.random() * 180, easing: "cubic-bezier(.15,.6,.4,1)", fill: "both" });
      a.onfinish = () => p.remove();
    }
  }

  // Tangalar fontani: from (element yoki to'rtburchak) dan to ga uchadi.
  function coins(from, to, n) {
    if (reduced()) return;
    const fr = from instanceof Element ? from.getBoundingClientRect() : from;
    const tr = to instanceof Element ? to.getBoundingClientRect() : to;
    if (!visible(fr)) return;
    const a = center(fr), b = tr && visible(tr) ? center(tr) : { x: a.x, y: -40 };
    const L = fxLayer();
    for (let i = 0; i < (n || 14); i++) {
      const c = document.createElement("i");
      c.className = "coin fx-coin";
      c.style.cssText = `left:${a.x - 11}px;top:${a.y - 11}px`;
      L.appendChild(c);
      const sx = (Math.random() - 0.5) * 160, sy = -40 - Math.random() * 110;
      const an = c.animate([
        { transform: "translate(0,0) scale(.4)", opacity: 0 },
        { offset: 0.12, opacity: 1 },
        { offset: 0.45, transform: `translate(${sx}px, ${sy}px) scale(1.1)`, opacity: 1 },
        { transform: `translate(${b.x - a.x}px, ${b.y - a.y}px) scale(.6)`, opacity: 0.9 },
      ], { duration: 950 + Math.random() * 250, delay: i * 45, easing: "cubic-bezier(.4,0,.2,1)", fill: "both" });
      an.onfinish = () => { c.remove(); if (i === 0 && to instanceof Element) bump(to); };
    }
  }
  function bump(el) {
    el.animate([{ transform: "scale(1)" }, { transform: "scale(1.18)" }, { transform: "scale(1)" }], { duration: 320, easing: "ease-out" });
  }

  // Raqam o'zgarsa sanab ko'rsatadi (tanga hisobi).
  function countTo(el, from, to, fmt) {
    if (reduced() || from === to) return;
    const t0 = performance.now(), dur = Math.min(1200, 300 + Math.abs(to - from) / 4);
    const node = [...el.childNodes].reverse().find((x) => x.nodeType === 3);
    if (!node) return;
    const step = (now) => {
      const k = Math.min(1, (now - t0) / dur);
      const e = 1 - Math.pow(1 - k, 3);
      node.nodeValue = fmt(Math.round(from + (to - from) * e));
      if (k < 1 && node.isConnected) requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
    bump(el);
  }

  // ---------- tugma to'lqini ----------
  const RIPPLE = ".btn, .pill, .pchip, .tabs2 button, .seg button, .gamesw button, .sitem .btn";
  document.addEventListener("pointerdown", (e) => {
    const b = e.target.closest && e.target.closest(RIPPLE);
    if (!b || b.disabled || reduced()) return;
    const r = b.getBoundingClientRect();
    const s = Math.max(r.width, r.height) * 2.2;
    const w = document.createElement("span");
    w.className = "ripple";
    w.style.cssText = `width:${s}px;height:${s}px;left:${e.clientX - r.left - s / 2}px;top:${e.clientY - r.top - s / 2}px`;
    b.appendChild(w);
    setTimeout(() => w.remove(), 650);
  }, { passive: true });

  window.FX = { capture, empty, play, confetti, coins, countTo, bump };
})();
