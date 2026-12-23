// KartaXona effektlari: karta tashlash, qo'lni yig'ish, dastadan tarqatish, g'alaba, tangalar, tugma to'lqini.
//
// app.js har yangi holatdan oldin FX.capture() bilan joylarni eslab qoladi, chizgandan keyin FX.play()
// ikki holat farqini topib kartalarni uchiradi. Kim qachon yurishini flow.js belgilaydi: bu yerda faqat
// harakat bor, kutish yo'q. Faqat transform va opacity ishlatiladi (telefon GPU sida 60 kadr).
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
  // Ilova koordinatalari (screen.js: telefon tik bo'lsa ilova burilgan, ekran koordinatasi boshqa).
  const rectOf = (el) => (window.KXV ? KXV.rect(el) : el.getBoundingClientRect());
  const vw = () => (window.KXV ? KXV.w() : innerWidth);
  const vh = () => (window.KXV ? KXV.h() : innerHeight);
  const visible = (r) => r && r.width > 0 && r.height > 0;
  const center = (r) => ({ x: r.left + r.width / 2, y: r.top + r.height / 2 });
  // Ovoz: app.js beradi (tashlash, yig'ish, tarqatish karta haqiqatan tegkan paytda eshitiladi).
  let sound = () => {};
  const after = (ms, fn) => setTimeout(fn, Math.max(0, ms));

  // Kartaning markazi, asl o'lchami, burilishi va hozirgi transform qiymati (burilgan karta
  // to'rtburchagining markazi o'zinikidek).
  function geo(el) {
    const r = rectOf(el);
    const css = getComputedStyle(el).transform, m = css.match(/matrix\(([^,]+),\s*([^,]+)/);
    return { x: r.left + r.width / 2, y: r.top + r.height / 2, w: el.offsetWidth || r.width, h: el.offsetHeight || r.height, rot: m ? Math.atan2(+m[2], +m[1]) * 57.2958 : 0, css: css === "none" ? "" : css };
  }
  const geoRect = (r) => ({ x: r.left + r.width / 2, y: r.top + r.height / 2, w: r.width, h: r.height, rot: 0 });

  // ---------- holatni eslab qolish ----------
  function capture(root) {
    const game = root.querySelector(".game");
    if (!game) return null;
    const snap = { hand: new Map(), felt: new Map(), seats: new Map(), fans: new Map(), points: null };
    for (const el of game.querySelectorAll(".hand .card")) snap.hand.set(el.dataset.v, geo(el));
    for (const el of game.querySelectorAll(".felt .tcard")) snap.felt.set(el.dataset.c, { g: geo(el), el });
    for (const el of game.querySelectorAll("[data-seat]")) snap.seats.set(el.dataset.seat, +el.dataset.n || 0);
    for (const el of game.querySelectorAll("[data-fan]")) snap.fans.set(el.dataset.fan, geoRect(rectOf(el.lastElementChild || el)));
    const p = game.querySelector("[data-pts]");
    snap.points = p ? +p.textContent || 0 : null;
    return snap;
  }
  // Stolga endi kirildi: hamma qo'llar bo'sh deb olinadi (kartalar dastadan tarqatiladi).
  function empty(root) {
    const snap = capture(root);
    if (!snap) return null;
    snap.hand.clear();
    for (const k of snap.seats.keys()) snap.seats.set(k, 0);
    return snap;
  }

  // Uchuvchi quti: ichida bitta karta, hamma narsadan ustda.
  function fly(node, g) {
    const box = document.createElement("div");
    box.className = "fx-card";
    box.style.cssText = `left:${g.x - g.w / 2}px;top:${g.y - g.h / 2}px;width:${g.w}px;height:${g.h}px`;
    box.appendChild(node);
    fxLayer().appendChild(box);
    return box;
  }
  function backNode() {
    const d = document.createElement("div");
    d.className = "card back";
    return d;
  }
  // Animatsiya tugagach (yoki sahifa yashirilib, tugamay qolsa ham) quti olib tashlanadi.
  function done(box, anim, ms) {
    const end = () => box.remove();
    anim.onfinish = end;
    after(ms + 500, end);
  }
  function hideUntil(el, ms) {
    el.style.visibility = "hidden";
    after(ms, () => { el.style.visibility = ""; });
  }

  // ---------- stolga tashlash ----------
  // Karta ko'tarilib uchadi, biroz aylanadi va stolga «tashlanadi». Raqib kartasi yopiq uchib, havoda ochiladi.
  const FLY = 440, SLIDE = 300;
  function throwIn(el, to, from, o) {
    const delay = o.delay || 0, dur = FLY;
    const face = el.cloneNode(true);
    face.removeAttribute("data-c");
    face.className = "card" + (el.classList.contains("back") ? " back" : "");
    face.removeAttribute("style");
    let node = face;
    const flip = o.flip && !el.classList.contains("back");
    if (flip) {
      node = document.createElement("div");
      node.className = "flip3d";
      const f = document.createElement("div"), b = document.createElement("div");
      f.className = "fc"; b.className = "bc";
      f.appendChild(face); b.appendChild(backNode());
      node.append(f, b);
    }
    const box = fly(node, to);
    const dx = from.x - to.x, dy = from.y - to.y;
    const s0 = Math.max(0.4, Math.min(1.7, from.w / to.w));
    const spin = dx > 0 ? -9 : 9;
    // Tagiga kiradigan karta (yopgan javob): yonginaga tushadi, keyin ustki kartalar tagiga suriladi.
    const ox = o.under ? -to.w * 0.62 : 0, oy = o.under ? -to.h * 0.22 : 0;
    const land = `translate(${ox}px, ${oy}px)`;
    const anim = box.animate([
      { transform: `translate(${dx}px, ${dy}px) rotate(${from.rot}deg) scale(${s0})`, opacity: o.fade ? 0 : 1 },
      ...(o.fade ? [{ offset: 0.12, opacity: 1 }] : []),
      { offset: 0.5, transform: `translate(${dx * 0.32 + ox * 0.5}px, ${dy * 0.32 - to.h * 0.3}px) rotate(${spin}deg) scale(1.17)`, opacity: 1 },
      { offset: 0.86, transform: `${land} rotate(${to.rot + spin * 0.16}deg) scale(.965)` },
      { transform: `${land} rotate(${to.rot}deg) scale(1)`, opacity: 1 },
    ], { duration: dur, delay, easing: "cubic-bezier(.3,.6,.35,1)", fill: "both" });
    done(box, anim, dur + delay);
    if (flip) {
      node.animate([
        { transform: "perspective(900px) rotateY(180deg)" },
        { offset: 0.18, transform: "perspective(900px) rotateY(180deg)" },
        { offset: 0.62, transform: "perspective(900px) rotateY(0deg)" },
        { transform: "perspective(900px) rotateY(0deg)" },
      ], { duration: dur, delay, easing: "ease-in-out", fill: "both" });
    }
    hideUntil(el, dur + delay);
    if (o.under) {
      const b = to.css;
      el.animate([{ transform: `translate(${ox}px, ${oy}px) ${b}` }, { transform: b || "none" }],
        { duration: SLIDE, delay: dur + delay, easing: "cubic-bezier(.3,.6,.2,1)", fill: "backwards" });
    }
    after(delay + dur * 0.84, () => sound(o.under ? "drop" : o.cut ? "cut" : "card"));
    // Kesdi: karta tushgan joyda qisqa oltin chaqnash.
    if (o.cut) after(delay + dur * 0.84, () => flash(to));
  }

  // Kesish chaqnashi: bitta yengil qatlam, faqat masshtab va shaffoflik.
  function flash(g) {
    const d = document.createElement("i");
    const s = Math.max(g.w, g.h) * 1.7;
    d.className = "fx-flash";
    d.style.cssText = `left:${g.x - s / 2}px;top:${g.y - s / 2}px;width:${s}px;height:${s}px`;
    fxLayer().appendChild(d);
    done(d, d.animate([{ transform: "scale(.35)", opacity: 0.95 }, { transform: "scale(1)", opacity: 0 }], { duration: 380, easing: "ease-out", fill: "both" }), 380);
  }

  // ---------- qo'lga olish ----------
  // Dastadan: yopiq karta yarim yo'lgacha uchadi, ikkinchi yarmida haqiqiy karta ochilib qo'lga tushadi.
  function dealIn(el, to, deck, delay) {
    const dur = 400, half = dur / 2, b = to.css;
    const dx = deck.x - to.x, dy = deck.y - to.y;
    const s0 = deck.w / to.w;
    const mid = `translate(${dx * 0.42}px, ${dy * 0.42 - to.h * 0.08}px)`;
    const box = fly(backNode(), to);
    done(box, box.animate([
      { transform: `translate(${dx}px, ${dy}px) rotate(-14deg) scale(${s0})`, opacity: 0 },
      { offset: 0.1, opacity: 1 },
      { transform: `${mid} rotate(${to.rot}deg) scale(.86) perspective(900px) rotateY(88deg)`, opacity: 1 },
    ], { duration: half, delay, easing: "cubic-bezier(.4,.2,.8,.7)", fill: "both" }), half + delay);
    el.animate([
      { transform: `${mid} ${b} scale(.86) perspective(900px) rotateY(-88deg)`, opacity: 0 },
      { offset: 0.02, opacity: 1 },
      { transform: `${b} scale(1) perspective(900px) rotateY(0deg)`, opacity: 1 },
    ], { duration: half, delay: delay + half, easing: "cubic-bezier(.2,.6,.3,1)", fill: "backwards" });
    after(delay, () => sound("deal"));
  }
  // Stoldan qo'lga (Durakda oldim): karta stoldagi joyidan qo'ldagi joyiga uchadi.
  function takeIn(el, to, from, delay) {
    const b = to.css;
    el.animate([
      { transform: `translate(${from.x - to.x}px, ${from.y - to.y}px) ${b} scale(${from.w / to.w})` },
      { offset: 0.6, transform: `translate(${(from.x - to.x) * 0.1}px, ${(from.y - to.y) * 0.1 - 12}px) ${b} scale(1.05)` },
      { transform: b || "none" },
    ], { duration: 460, delay, easing: "cubic-bezier(.3,.6,.3,1)", fill: "backwards" });
  }
  // Surilgan karta qabul qilinmadi: qo'yib yuborilgan joydan qo'lga qaytadi.
  function back(el, r) {
    if (reduced() || !r || !el.isConnected) return;
    takeIn(el, geo(el), geoRect(r), 0);
  }
  // Raqibga dastadan yopiq karta. Yelpig'ichidagi yangi karta shu tekkanda paydo bo'ladi.
  function dealBack(deck, to, card, delay) {
    const dur = 380;
    const box = fly(backNode(), { ...deck });
    done(box, box.animate([
      { transform: "rotate(-14deg)", opacity: 0 },
      { offset: 0.12, opacity: 1 },
      { transform: `translate(${to.x - deck.x}px, ${to.y - deck.y}px) rotate(${to.w > to.h ? 90 : 0}deg) scale(${Math.min(to.w, to.h) / deck.w})`, opacity: 1 },
    ], { duration: dur, delay, easing: "cubic-bezier(.3,.6,.35,1)", fill: "both" }), dur + delay);
    if (card) card.animate([{ opacity: 0 }, { opacity: 0 }], { duration: delay + dur, fill: "none" });
    after(delay, () => sound("deal"));
  }

  // ---------- stoldan ketish ----------
  // Kartalar avval bir uyumga yig'iladi, keyin g'olibga (yoki «Bito» da chetga) ketadi.
  function sweep(cards, seat, o) {
    const cx = cards.reduce((s, c) => s + c.g.x, 0) / cards.length, cy = cards.reduce((s, c) => s + c.g.y, 0) / cards.length;
    const to = seat || { x: vw() + cards[0].g.w, y: cy - 30 };
    const dur = 500;
    cards.forEach((c, i) => {
      const g = c.g;
      c.el.style.cssText = "";
      c.el.className = "card" + (c.el.classList.contains("back") ? " back" : "");
      const box = fly(c.el, g);
      const tilt = ((i * 37) % 13) - 6;
      done(box, box.animate([
        { transform: `rotate(${g.rot}deg)`, opacity: 1 },
        { offset: 0.4, transform: `translate(${cx - g.x}px, ${cy - g.y}px) rotate(${tilt}deg) scale(.97)`, opacity: 1, easing: "cubic-bezier(.5,0,.7,.4)" },
        { transform: `translate(${to.x - g.x}px, ${to.y - g.y}px) rotate(${tilt + (seat ? 0 : 30)}deg) scale(${seat ? 0.32 : 0.8})`, opacity: seat ? 0.25 : 0.5 },
      ], { duration: dur, delay: i * 8, easing: "cubic-bezier(.3,.7,.4,1)", fill: "both" }), dur + i * 8);
    });
    after(dur * 0.35, () => sound("sweep"));
    if (seat && o && o.onArrive) after(dur * 0.9, o.onArrive);
  }

  // Sudrab qo'yilgan karta: uchish qo'ldan emas, qo'yilgan joydan boshlanadi.
  const drops = new Map();
  function noteDrop(key, rect) { if (key && rect) drops.set(key, { g: geoRect(rect), at: performance.now() }); }

  // ---------- asosiy: ikki holat farqi ----------
  // ctx: { you, won (kim oldi: raqam, null — «Bito», undefined — hech kim), deal, deck }
  // Avval hamma joy bir yo'la o'qiladi, keyin hammasi harakatga tushadi (jobs): o'qish va yozish
  // aralashsa brauzer har kartada sahifani qayta hisoblaydi, sekin telefonda bu qotish bo'lib ko'rinadi.
  function play(root, snap, ctx) {
    const game = root.querySelector(".game");
    if (!snap || !game || reduced()) return;
    const now = performance.now(), jobs = [];
    const seatEl = (i) => game.querySelector(`[data-seat="${i}"]`);
    const faceOf = (i) => { const el = seatEl(i); const f = el && (el.querySelector(".ava") || el); return f ? geoRect(rectOf(f)) : null; };
    const seats = [...game.querySelectorAll("[data-seat]")].map((el) => ({ i: el.dataset.seat, n: +el.dataset.n || 0 }));
    const lost = seats.find((s) => s.n < (snap.seats.get(s.i) ?? s.n) && s.i !== String(ctx.you));

    // 1. Stolga yangi tushgan kartalar: qo'limdan yoki raqib qo'lidan uchib keladi.
    const felt = [...game.querySelectorAll(".felt .tcard")];
    const onFelt = new Set();
    let flew = 0;
    for (const el of felt) {
      const key = el.dataset.c;
      onFelt.add(key);
      if (snap.felt.has(key)) continue;
      const d = drops.get(key);
      drops.delete(key);
      const mine = (d && now - d.at < 4000 && d.g) || snap.hand.get(key);
      const lay = el.closest("[data-seat-of]");
      const seat = lay ? lay.dataset.seatOf : lost && lost.i;
      const from = mine || snap.fans.get(seat) || (seat != null && faceOf(seat));
      if (!from) continue;
      const to = geo(el), o = {
        delay: flew++ * 70, fade: !mine, flip: !mine, under: !!lay && lay.classList.contains("under"),
        cut: lay ? lay.classList.contains("cut") : el.classList.contains("d"),
      };
      jobs.push(() => throwIn(el, to, from, o));
    }

    // 2. Stoldan ketgan kartalar: qo'limga (oldim), g'olibga yoki chetga.
    const gone = [...snap.felt].filter(([k]) => !onFelt.has(k));
    const hand = [...game.querySelectorAll(".hand .card")];
    if (gone.length && ctx.won !== undefined) {
      const inHand = new Map(hand.map((el) => [el.dataset.v, el]));
      const away = [];
      gone.forEach(([k, c], i) => { const h = inHand.get(k); if (h) { const to = geo(h); jobs.push(() => takeIn(h, to, c.g, i * 35)); } else away.push(c); });
      if (away.length) { const to = ctx.won != null ? faceOf(ctx.won) : null; jobs.push(() => sweep(away, to, { onArrive: ctx.onWon })); }
      else after(80, () => sound("sweep"));
    }

    // 3. Dastadan tarqatish: haqiqiy tartibda, birma-bir.
    if (ctx.deal) {
      const pile = game.querySelector(".deckbox .pile");
      const st = pile && (pile.querySelector(".st") || pile.querySelector(".tc"));
      const deck = st ? geoRect(rectOf(st)) : null;
      const fresh = hand.filter((el) => !snap.hand.has(el.dataset.v) && !snap.felt.has(el.dataset.v));
      const need = new Map(seats.map((s) => [+s.i, s.i === String(ctx.you) ? fresh.length : Math.max(0, s.n - (snap.seats.get(s.i) || 0))]));
      const order = dealOrder(need, ctx.deal, ctx.players);
      const step = KXF.dealStep(order.length);
      const num = game.querySelector(".deckbox .num");
      const fans = new Map();
      order.forEach((seat, k) => {
        const delay = 40 + k * step;
        if (num && num.firstChild) after(delay, () => { if (num.firstChild) num.firstChild.nodeValue = String(Math.max(0, ctx.deck - k - 1)); });
        if (!deck) return;
        if (seat === ctx.you) { const el = fresh.shift(); if (el) { const to = geo(el); jobs.push(() => dealIn(el, to, deck, delay)); } return; }
        const fan = game.querySelector(`[data-fan="${seat}"]`);
        if (!fans.has(seat)) fans.set(seat, fan ? [...fan.children].slice(-need.get(seat)) : []);
        const card = fans.get(seat).shift();
        const to = card ? geoRect(rectOf(card)) : faceOf(seat);
        if (to) jobs.push(() => dealBack(deck, to, card, delay));
      });
    }

    // 4. Ochkom oshdi: «+N» suzib chiqadi.
    const p = game.querySelector("[data-pts]");
    if (p && snap.points != null) {
      const d = (+p.textContent || 0) - snap.points;
      if (d > 0) after(ctx.won != null ? 430 : 0, () => pop(p, "+" + d));
    }
    for (const run of jobs) run();
  }

  // Navbat keldi: qo'ldagi kartalar to'lqin bo'lib bir ko'tarilib tushadi.
  const HAND = (up) => `translate(var(--x), var(--y)) rotate(var(--rot)) translateY(calc(var(--up) - ${up}px))`;
  function nudge(cards) {
    if (reduced()) return;
    [...cards].forEach((el, i) => el.animate([{ transform: HAND(0) }, { offset: 0.42, transform: HAND(13) }, { transform: HAND(0) }], { duration: 520, delay: i * 45, easing: "cubic-bezier(.3,1.4,.5,1)" }));
  }

  // Kim nechanchi bo'lib karta oladi. need: o'rin -> nechta. round: birma-bir aylanib, seat: har kim hammasini birdan.
  function dealOrder(need, deal, n) {
    const ring = Array.from({ length: n }, (_, k) => (deal.first + k) % n).filter((s) => need.get(s) > 0 && s !== deal.last);
    if (deal.last != null && need.get(deal.last) > 0) ring.push(deal.last);
    const left = new Map(need), out = [];
    if (deal.by === "seat") { for (const s of ring) for (let k = 0; k < left.get(s); k++) out.push(s); return out; }
    for (let more = true; more;) {
      more = false;
      for (const s of ring) if (left.get(s) > 0) { left.set(s, left.get(s) - 1); out.push(s); more = true; }
    }
    return out;
  }

  // Suzib chiqadigan yozuv («+14»).
  function pop(el, text, cls) {
    if (reduced() || !el.isConnected || document.querySelector("#modal-root .sheet")) return; // oyna ustiga chiqmaydi
    const g = geoRect(rectOf(el));
    const d = document.createElement("b");
    d.className = "fx-pop " + (cls || "");
    d.textContent = text;
    d.style.cssText = `left:${g.x}px;top:${g.y}px`;
    fxLayer().appendChild(d);
    done(d, d.animate([
      { transform: "translate(-50%, -50%) scale(.5)", opacity: 0 },
      { offset: 0.2, transform: "translate(-50%, -110%) scale(1.25)", opacity: 1 },
      { offset: 0.7, transform: "translate(-50%, -170%) scale(1)", opacity: 1 },
      { transform: "translate(-50%, -230%) scale(.9)", opacity: 0 },
    ], { duration: 1300, easing: "ease-out", fill: "both" }), 1300);
    bump(el);
  }

  // ---------- otish: bir o'yinchidan boshqasiga (pomidor, gul, choy va hokazo; rasmlari art.js da) ----------
  // mess: tekkan joyida pachoqlanib oqib tushadi. at: yuzning qayeriga tushadi (0 — markaz, -0.6 — boshga). hearts: yurakchalar.
  const THROW = {
    tomato: { spin: 640, hit: "splat", mess: true }, egg: { spin: 520, hit: "crack", mess: true },
    rose: { spin: 14, hit: "spark", hearts: 4 }, kiss: { spin: 0, hit: "kiss", hearts: 5 },
    tea: { spin: 0, hit: "cup", at: 0.42 }, crown: { spin: 0, hit: "spark", at: -0.62, stay: 3000 },
  };
  function throwItem(kind, fromEl, toEl, onHit) {
    const o = THROW[kind];
    if (!o || !window.ART || !fromEl || !toEl || !fromEl.isConnected || !toEl.isConnected) return;
    const a = center(rectOf(fromEl)), tr = rectOf(toEl), b = center(tr);
    if (!visible(tr)) return;
    b.y += (o.at || 0) * tr.height;
    const size = Math.round(Math.max(38, tr.height * 0.95));
    const put = (svg, p, s) => {
      const d = document.createElement("i");
      d.className = "fx-throw";
      d.innerHTML = svg;
      d.style.cssText = `left:${p.x - s / 2}px;top:${p.y - s / 2}px;width:${s}px;height:${s}px`;
      fxLayer().appendChild(d);
      return d;
    };
    const land = () => {
      sound(o.hit);
      if (onHit) onHit();
      const s = Math.round(size * (o.mess ? 1.75 : 1.1)), stay = o.stay || (o.mess ? 2300 : 1900);
      const d = put(o.mess ? ART.splat(kind) : ART.prop(kind), b, s);
      if (reduced()) { after(1200, () => d.remove()); return; }
      const slip = o.mess ? 16 : -6;
      done(d, d.animate([
        { transform: `scale(${o.mess ? 0.35 : 1.5})`, opacity: 1 },
        { offset: 0.07, transform: `scale(${o.mess ? 1.14 : 0.9})`, opacity: 1 },
        { offset: 0.14, transform: "scale(1)", opacity: 1 },
        { offset: 0.72, transform: `translateY(${slip * 0.45}px) scale(1)`, opacity: 1 },
        { transform: `translateY(${slip}px) scale(${o.mess ? 1.04 : 0.8})`, opacity: 0 },
      ], { duration: stay, easing: "ease-out", fill: "both" }), stay);
      for (let i = 0; i < (o.hearts || 0); i++) {
        const h = put(ART.HEART, { x: b.x + (i - (o.hearts - 1) / 2) * tr.width * 0.34, y: b.y }, 15 + (i % 3) * 4);
        const dx = (Math.random() - 0.5) * 26, up = -46 - Math.random() * 40;
        done(h, h.animate([
          { transform: "translate(0, 0) scale(.2)", opacity: 0 },
          { offset: 0.2, transform: `translate(${dx * 0.3}px, ${up * 0.25}px) scale(1.1)`, opacity: 1 },
          { transform: `translate(${dx}px, ${up}px) scale(.85)`, opacity: 0 },
        ], { duration: 1300, delay: i * 110, easing: "ease-out", fill: "both" }), 1300 + i * 110);
      }
      if (!toEl.isConnected) return;
      if (o.mess) toEl.animate([{ transform: "translateX(0)" }, { transform: "translateX(-7px) rotate(-6deg)" }, { transform: "translateX(6px) rotate(4deg)" }, { transform: "translateX(-3px) rotate(-2deg)" }, { transform: "translateX(0)" }], { duration: 380 });
      else after(60, () => bump(toEl));
    };
    if (reduced()) { land(); return; }
    // Yoy bo'ylab uchadi: masofa uzoq bo'lsa balandroq.
    const p = put(ART.prop(kind), a, size);
    const dx = b.x - a.x, dy = b.y - a.y, lift = Math.min(150, 46 + Math.hypot(dx, dy) * 0.24), dur = 640;
    const T = (k) => `translate(${dx * k}px, ${dy * k - 4 * lift * k * (1 - k)}px) rotate(${o.spin * k}deg) scale(${0.5 + 0.6 * Math.sin(Math.PI * Math.min(1, k * 0.8))})`;
    sound("whoosh");
    const an = p.animate(Array.from({ length: 13 }, (_, i) => ({ offset: i / 12, transform: T(i / 12), opacity: 1 })), { duration: dur, easing: "cubic-bezier(.3,.25,.65,.85)", fill: "both" });
    let hit = false;
    const end = () => { if (hit) return; hit = true; p.remove(); land(); };
    an.onfinish = end;
    after(dur + 400, end);
  }

  // ---------- konfetti va tangalar ----------
  const COLORS = ["#ffd36b", "#ff5fa8", "#4fd8ff", "#5ee68c", "#ffffff", "#ff8a3d", "#a78bfa"];
  const weak = (navigator.hardwareConcurrency || 8) <= 4 || (navigator.deviceMemory || 8) <= 3;
  function confetti(n) {
    if (reduced()) return;
    const L = document.createDocumentFragment();
    const W = vw(), H = vh();
    const count = Math.round((n || 90) * (weak ? 0.5 : 1));
    const list = [];
    for (let i = 0; i < count; i++) {
      const p = document.createElement("i");
      p.className = "fx-conf";
      const w = 6 + Math.random() * 6;
      p.style.cssText = `left:${W / 2}px;top:${H * 0.35}px;width:${w}px;height:${w * (0.4 + Math.random())}px;background:${COLORS[i % COLORS.length]};border-radius:${Math.random() > 0.6 ? "50%" : "2px"}`;
      L.appendChild(p);
      list.push(p);
    }
    fxLayer().appendChild(L);
    for (const p of list) {
      const ang = Math.random() * Math.PI * 2;
      const v = 140 + Math.random() * Math.min(W, 520) * 0.55;
      const dx = Math.cos(ang) * v, dy = Math.sin(ang) * v * 0.7 - 120;
      const dur = 1400 + Math.random() * 1100;
      done(p, p.animate([
        { transform: "translate(0,0) rotate(0) scale(.6)", opacity: 1 },
        { offset: 0.3, transform: `translate(${dx}px, ${dy}px) rotate(${Math.random() * 360}deg) scale(1)`, opacity: 1 },
        { transform: `translate(${dx * 1.2}px, ${dy + H * 0.8}px) rotate(${Math.random() * 900}deg) scale(1)`, opacity: 0 },
      ], { duration: dur, delay: Math.random() * 180, easing: "cubic-bezier(.15,.6,.4,1)", fill: "both" }), dur + 200);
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
      const dur = 950 + Math.random() * 250;
      const an = c.animate([
        { transform: "translate(0,0) scale(.4)", opacity: 0 },
        { offset: 0.12, opacity: 1 },
        { offset: 0.45, transform: `translate(${sx}px, ${sy}px) scale(1.1)`, opacity: 1 },
        { transform: `translate(${b.x - a.x}px, ${b.y - a.y}px) scale(.6)`, opacity: 0.9 },
      ], { duration: dur, delay: i * 45, easing: "cubic-bezier(.4,0,.2,1)", fill: "both" });
      done(c, an, dur + i * 45);
      if (i === 0 && to instanceof Element) after(dur, () => bump(to));
    }
  }
  function bump(el) {
    if (!el.isConnected || reduced()) return;
    el.animate([{ transform: "scale(1)" }, { transform: "scale(1.2)" }, { transform: "scale(1)" }], { duration: 320, easing: "ease-out" });
  }

  // Raqam o'zgarsa sanab ko'rsatadi (tanga hisobi).
  function countTo(el, from, to, fmt) {
    if (reduced() || from === to) return;
    const t0 = performance.now(), dur = Math.min(1200, 300 + Math.abs(to - from) / 4);
    const node = [...el.childNodes].reverse().find((x) => x.nodeType === 3);
    if (!node) return;
    const id = (el._cnt = (el._cnt || 0) + 1);
    const step = (now) => {
      if (el._cnt !== id) return;
      const k = Math.min(1, (now - t0) / dur);
      const e = 1 - Math.pow(1 - k, 3);
      node.nodeValue = fmt(Math.round(from + (to - from) * e));
      if (k < 1 && node.isConnected) requestAnimationFrame(step);
    };
    node.nodeValue = fmt(from);
    requestAnimationFrame(step);
    bump(el);
  }

  // ---------- tugma to'lqini ----------
  const RIPPLE = ".btn, .pchip, .tabs button, .gamesw button, .mode, .pcard";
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

  window.FX = { capture, empty, play, back, confetti, coins, countTo, bump, pop, throwItem, noteDrop, nudge, onSound(fn) { sound = fn; } };
})();
