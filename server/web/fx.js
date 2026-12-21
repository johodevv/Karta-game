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
  // Ilova koordinatalari (screen.js: telefon tik bo'lsa ilova burilgan, ekran koordinatasi boshqa).
  const rectOf = (el) => (window.KXV ? KXV.rect(el) : el.getBoundingClientRect());
  const vw = () => (window.KXV ? KXV.w() : innerWidth);
  const vh = () => (window.KXV ? KXV.h() : innerHeight);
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
    const to = rectOf(el);
    if (!visible(from) || !visible(to)) return;
    const key = el.dataset.v || el.dataset.c;
    const t0 = performance.now() + (opts.delay || 0);
    if (key) inflight.set(key, { start: t0, end: t0 + (opts.dur || 380), from, opts });
    const a = center(from), b = center(to);
    const s = Math.max(0.35, Math.min(1.6, from.width / to.width));
    const rot = opts.rot ?? 0;
    el.classList.remove("enter");
    const start = `translate(${a.x - b.x}px, ${a.y - b.y}px) scale(${s}) rotate(${rot}deg)`;
    el.animate([
      // pop: navbatini kutayotgan karta dasta ustida ko'rinmaydi, uchish boshida paydo bo'ladi.
      ...(opts.pop ? [{ transform: start, opacity: 0 }, { offset: 0.06, transform: start, opacity: 1 }] : [{ transform: start, opacity: opts.fade ? 0 : 1 }]),
      { offset: 0.75, transform: `translate(0, 0) scale(1.06) rotate(0deg)`, opacity: 1 },
      { transform: "none", opacity: 1 },
    ], { duration: opts.dur || 380, delay: opts.delay || 0, easing: "cubic-bezier(.2,.8,.25,1)", fill: "backwards" });
  }

  // Stolga tashlash: karta eng ustki qatlamda (qo'l va panellar ustidan) uchadi, biroz ko'tarilib
  // aylanadi va joyiga «tashlanadi»; haqiqiy karta qo'ngandan keyin ko'rinadi. Stol qatlami qo'l
  // ostida bo'lgani uchun haqiqiy elementni uchirsak, karta qo'l va boshqa kartalar tagidan chiqardi.
  const thrown = new Map(); // kalit -> { end, box }
  // Sudrab qo'yilgan karta: uchish qo'ldan emas, qo'yilgan joydan boshlanadi.
  const drops = new Map(); // kalit -> { rect, at }
  // Kesilgan qo'l ko'rsatilayotgan yoki karta tarqatilayotgan payt: o'yinchi kutadi.
  function busy() {
    const now = performance.now();
    if (document.documentElement.dataset.sweep === "show") return true;
    for (const f of inflight.values()) if (f.start > now) return true;
    return false;
  }
  function noteDrop(key, rect) { if (key && rect) drops.set(key, { rect, at: performance.now() }); }
  function throwIn(el, from, opts) {
    const key = el.dataset.c;
    const now = performance.now();
    const cur = key && thrown.get(key);
    if (cur && cur.end > now) {
      // Qayta chizildi: yangi element ham uchish tugaguncha yashirin, tagiga kirishi ham davom etadi.
      if (cur.off) { hideUntil(el, cur.slideAt - now); slideIn(el, cur.off, Math.max(0, cur.slideAt - now)); }
      else hideUntil(el, cur.end - now);
      return;
    }
    const to = rectOf(el);
    if (!visible(from) || !visible(to)) return;
    const dur = opts.dur || 460, delay = opts.delay || 0;
    const box = document.createElement("div");
    box.className = "fx-card fx-throw";
    // Raqib kartasi yopiq holda uchadi va havoda ochiladi (yopiq tashlashda ochilmaydi).
    const flip = !!opts.flip && !el.classList.contains("back");
    box.innerHTML = flip ? `<div class="flip3d"><div class="fc">${el.outerHTML}</div><div class="bc"><div class="card back"></div></div></div>` : el.outerHTML;
    const c = flip ? box.querySelector(".fc > .card") : box.firstElementChild;
    c.classList.remove("enter", "target", "drop", "a", "d");
    c.removeAttribute("data-c");
    // Yakuniy burilish: kartaning o'zi (Durak «d») va Bura qatlami (.lay) burilishi.
    const ang = (t) => { if (!t || t === "none") return 0; const m = t.match(/matrix\(([^,]+),\s*([^,]+)/); return m ? Math.round(Math.atan2(+m[2], +m[1]) * 1800 / Math.PI) / 10 : 0; };
    const lay = el.closest(".lay");
    const endRot = ang(getComputedStyle(el).transform) + (lay ? ang(getComputedStyle(lay).transform) : 0);
    // to: burilgan kartaning tashqi to'rtburchagi; asl o'lcham offset dan.
    const w = el.offsetWidth || to.width, h = el.offsetHeight || to.height;
    const b = center(to), a = center(from);
    Object.assign(box.style, { left: b.x - w / 2 + "px", top: b.y - h / 2 + "px", width: w + "px", height: h + "px" });
    c.style.cssText = "width:100%;height:100%;margin:0";
    if (flip) box.querySelector(".bc > .card").style.cssText = "width:100%;height:100%;margin:0";
    fxLayer().appendChild(box);
    const s0 = Math.max(0.35, Math.min(1.6, from.width / w));
    const spin = opts.rot ?? (a.x < b.x ? -10 : 10);
    const mx = (a.x - b.x) * 0.35, my = (a.y - b.y) * 0.35 - h * 0.35;
    // Tagiga kiradigan karta (Burada yopgan javob): yonginaga tushadi, keyin ustki kartalar tagiga suriladi.
    // Shunda u hech qachon ustki kartalar ustida ko'rinmaydi.
    const off = opts.under ? { x: -w * 0.55, y: -h * 0.3 } : null;
    const ox = off ? off.x : 0, oy = off ? off.y : 0;
    const end = now + dur + delay + (off ? SLIDE : 0);
    if (key) thrown.set(key, { end, box, off, slideAt: now + dur + delay });
    hideUntil(el, dur + delay);
    if (off) slideIn(el, off, dur + delay);
    const anim = box.animate([
      // faqat transform va opacity: telefon GPU sida silliq (filter har kadrda qayta chizilardi)
      { transform: `translate(${a.x - b.x}px, ${a.y - b.y}px) scale(${s0}) rotate(0deg)`, opacity: opts.fade ? 0 : 1 },
      { offset: 0.45, transform: `translate(${mx}px, ${my}px) scale(1.16) rotate(${spin}deg)`, opacity: 1 },
      { offset: 0.85, transform: `translate(${ox}px, ${oy}px) scale(.97) rotate(${endRot - (off ? 6 : 0)}deg)` },
      { transform: `translate(${ox}px, ${oy}px) scale(1) rotate(${endRot - (off ? 6 : 0)}deg)`, opacity: 1 },
    ], { duration: dur, delay, easing: "cubic-bezier(.25,.7,.3,1)", fill: "both" });
    if (flip) {
      box.firstElementChild.animate([
        { transform: "perspective(800px) rotateY(180deg)" },
        { offset: 0.2, transform: "perspective(800px) rotateY(180deg)" },
        { offset: 0.6, transform: "perspective(800px) rotateY(0deg)" },
        { transform: "perspective(800px) rotateY(0deg)" },
      ], { duration: dur, delay, easing: "ease-in-out", fill: "both" });
    }
    const done = () => { box.remove(); if (key && thrown.get(key)?.box === box) thrown.delete(key); };
    anim.onfinish = done;
    setTimeout(done, dur + delay + 300);
  }
  // Tagiga surilish: karta yonidan ustki kartalar ostiga kiradi (stol qatlamida, shuning uchun ular ostida).
  const SLIDE = 340;
  function slideIn(el, off, delay) {
    el.animate([
      { transform: `translate(${off.x}px, ${off.y}px) rotate(-6deg)` },
      { transform: "none" },
    ], { duration: SLIDE, delay, easing: "cubic-bezier(.3,.6,.2,1)", fill: "backwards" });
  }
  // Haqiqiy kartani uchish tugaguncha yashirish (render DOM ni almashtirsa ham, yangisi ham yashirinadi).
  function hideUntil(el, ms) {
    el.style.visibility = "hidden";
    setTimeout(() => { el.style.visibility = ""; }, Math.max(0, ms));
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
    else { dx = vw() + from.width - a.x; dy = -from.height * 0.4; }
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

    // Vaqtlar (Burkozeldagidek shoshilmasdan): kesilgan qo'l ko'rinib turadi, g'olibga yig'iladi,
    // shundan keyin dastadan qo'llar birin-ketin to'ldiriladi. Server ham shuncha kutadi (trick_pause).
    const sweeping = !!(game.querySelector(".stack.past") && snap.stackLive && ctx.winnerSeat != null);
    // Durakda stol tozalanishi va tarqatish tezroq: o'yin to'xtab qolgandek tuyulmasin (server pauzasi bilan bir xil).
    const durak = ctx.game === "durak";
    const SHOW = 1700, SWEEP = 460, STEP = durak ? 100 : 140, HOLD_D = durak ? 450 : 700; // SHOW: raqib nima tashlagani va nima bilan kesilgani ko'rinsin

    // 1. Stolga yangi tushgan kartalar: o'z qo'limdan yoki raqib joyidan uchib keladi.
    // 0. Oldingi renderda uchib turgan kartalar uchishni shu joyidan davom ettiradi.
    const now = performance.now();
    const resumed = new Set();
    for (const el of game.querySelectorAll(".felt [data-c]")) {
      const t = thrown.get(el.dataset.c);
      if (t && t.end > now) { hideUntil(el, t.end - now); resumed.add(el.dataset.c); }
    }
    for (const el of game.querySelectorAll(".hand .card[data-v]")) {
      const key = el.dataset.v;
      const f = inflight.get(key);
      if (!f || f.end <= now) continue;
      if (f.start > now) { flyIn(el, f.from, { ...f.opts, delay: f.start - now }); resumed.add(key); continue; } // hali navbati kelmagan
      const was = snap.hand.get(key) || (snap.felt.get(key) || {}).rect;
      if (was) { flyIn(el, was, { dur: Math.max(140, f.end - now) }); resumed.add(key); }
    }
    for (const [k, f] of inflight) if (f.end <= now) inflight.delete(k);

    const felt = [...game.querySelectorAll(".felt [data-c]")];
    const newKeys = new Set();
    let flew = 0;
    for (const el of felt) {
      const key = el.dataset.c;
      newKeys.add(key);
      if (snap.felt.has(key) || resumed.has(key)) continue;
      const dr = drops.get(key);
      const fromHand = (dr && now - dr.at < 3000 ? dr.rect : null) || snap.hand.get(key);
      drops.delete(key);
      const seat = el.closest("[data-seat-of]")?.dataset.seatOf ?? lost.find((k) => k !== String(ctx.you));
      const from = fromHand || (seat != null ? seatRect(seat) : null);
      const under = !!el.closest(".lay.under");
      if (from) { throwIn(el, from, { delay: flew * 60, fade: !fromHand, flip: !fromHand, under }); flew++; }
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
        flyOut(v.html, v.rect, to, { delay: HOLD_D + i * 35, dur: to ? 480 : 560 }); // avval nima yopilgani ko'rinib tursin
      });
    }

    // 3. Qo'limga yangi kelgan kartalar: kolodadan tarqatiladi (olingan kartalar yuqorida uchadi).
    const handEls = [...game.querySelectorAll(".hand .card[data-v]")];
    const fresh = handEls.filter((el) => !snap.hand.has(el.dataset.v) && !snap.felt.has(el.dataset.v) && !resumed.has(el.dataset.v));
    const showFor = SHOW + (flew ? 460 : 0);
    // Qachon tarqatiladi: Burada qo'l yig'ilgandan keyin, Durakda stol tozalangandan keyin.
    const dealAt = sweeping ? showFor + SWEEP + 80 : gone.length ? HOLD_D + 640 : 120;
    let k = 0;
    if (deck && fresh.length && fresh.length < handEls.length + 1) {
      fresh.forEach((el) => flyIn(el, deck, { rot: -20, delay: dealAt + (k++) * STEP, dur: 380, pop: true }));
    }
    // Raqiblarga ham kolodadan tarqatish (stoldan olmagan bo'lsa).
    if (deck) {
      const any = game.querySelector(".hand .card") || game.querySelector(".tcard");
      const size = any ? { w: any.offsetWidth * 0.8, h: any.offsetHeight * 0.8 } : { w: 50, h: 72 };
      for (const g of gained) {
        if (g.k === String(ctx.you) || g === taker) continue;
        const to = seatRect(g.k);
        for (let j = 0; j < Math.min(g.d, 6); j++) dealBack(deck, to, dealAt + (k++) * STEP, size);
      }
    }

    // 4. Bura: qo'l tugadi, kartalar g'olib tomonga supuriladi, stolda xira «oxirgi qo'l» qoladi.
    // Holat <html data-sweep> da turadi, shuning uchun keyingi render ham uni buzmaydi.
    if (sweeping) {
      const html = document.documentElement;
      const seat = ctx.winnerSeat;
      clearTimeout(sweepTimer);
      html.dataset.sweep = "show";
      sweepTimer = setTimeout(() => {
        const st = document.querySelector(".game .stack.past");
        if (st) {
          const to = rectOf(document.querySelector(`.game [data-seat="${seat}"]`) || st);
          flyOut(st.outerHTML, rectOf(st), to, { dur: SWEEP, rot: 0 });
        }
        html.dataset.sweep = "hide";
        sweepTimer = setTimeout(() => { delete html.dataset.sweep; }, SWEEP);
      }, showFor); // hamma kim nima bilan kesganini ko'rib olsin
    }
  }

  // ---------- konfetti va tangalar ----------
  const COLORS = ["#ffd36b", "#ff5fa8", "#4fd8ff", "#5ee68c", "#ffffff", "#ff8a3d", "#a78bfa"];
  function confetti(n) {
    if (reduced()) return;
    const L = fxLayer();
    const W = vw(), H = vh();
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
    const fr = from instanceof Element ? rectOf(from) : from;
    const tr = to instanceof Element ? rectOf(to) : to;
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
    const r = rectOf(b);
    const q = window.KXV ? KXV.pt(e.clientX, e.clientY) : { x: e.clientX, y: e.clientY };
    const s = Math.max(r.width, r.height) * 2.2;
    const w = document.createElement("span");
    w.className = "ripple";
    w.style.cssText = `width:${s}px;height:${s}px;left:${q.x - r.left - s / 2}px;top:${q.y - r.top - s / 2}px`;
    b.appendChild(w);
    setTimeout(() => w.remove(), 650);
  }, { passive: true });

  window.FX = { capture, empty, play, confetti, coins, countTo, bump, noteDrop, busy };
})();
