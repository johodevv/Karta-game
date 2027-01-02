// Ekran: ilova doim yotiq (egasining talabi, 2026-12-21). Telefon tik tursa, butun ilova 90° burib
// chiziladi, o'yinchi telefonni yotqizadi (avto-burilish o'chiq bo'lsa ham o'ynash mumkin). Telefon
// o'zi yotiq bo'lsa, oddiy chiziladi va Telegram yo'nalishni qulflaydi. Telegram'da to'liq ekran:
// tepadagi qora sarlavha yo'qoladi, o'rnida Telegram tugmalari uchun xavfsiz chegara qoladi.
//
// Burilgan holatda body: kengligi = ekran balandligi, transform: translateX(W) rotate(90deg).
// Ichki (ilova) nuqta (x, y) ekranda (W - y, x) da; teskarisi: x = Y, y = W - X.
// fx.js va app.js koordinatalarni KXV.rect / KXV.pt orqali oladi.
(() => {
  "use strict";
  const TG = window.Telegram && window.Telegram.WebApp;
  const tg = TG && (TG.initData || (TG.platform && TG.platform !== "unknown")) ? TG : null;
  const q = new URLSearchParams(location.search);
  const ua = navigator.userAgent || "";
  const phone = tg ? /^(android|ios)$/.test(tg.platform) : /Android|iPhone|iPod/i.test(ua) && matchMedia("(pointer: coarse)").matches;
  const multi = !!window.KXMulti && KXMulti.enabled();
  const allowRot = !multi && (q.get("rot") === "1" || (q.get("rot") !== "0" && phone));
  const v8 = !!(tg && tg.isVersionAtLeast && tg.isVersionAtLeast("8.0"));
  const html = document.documentElement;
  const st = html.style;

  const V = { rot: false, W: innerWidth, H: innerHeight, w: innerWidth, h: innerHeight, th: 100, tw: 69, ch: 130, cw: 89, z: 1, iw: innerWidth };

  // Karta o'lchamlari (butun piksel: chetlari tiniq). t: stol o'rtasida, c: qo'lda. app.js ham shulardan hisoblaydi.
  const RATIO = 1.454;
  function sizes(w, h) {
    const land = w >= h;
    const ch = Math.round(land ? Math.min(0.39 * h, 0.165 * w, 190) : Math.min(0.35 * w, 0.26 * h, 175));
    const th = Math.round(land ? Math.min(0.3 * h, 0.135 * w, 155) : Math.min(0.29 * w, 0.2 * h, 150));
    Object.assign(V, { ch, th, cw: Math.round(ch / RATIO), tw: Math.round(th / RATIO) });
    for (const k of ["ch", "cw", "th", "tw"]) st.setProperty("--" + k, V[k] + "px");
  }

  // Telegram xavfsiz chegaralari. sys: tizim paneli va kesiklar (butun chet bo'ylab);
  // tg: Telegram'ning to'liq ekrandagi tugmalari (faqat tepa burchaklarda turadi).
  function insets() {
    const a = (tg && tg.safeAreaInset) || {};
    const c = (tg && tg.contentSafeAreaInset) || {};
    const k = ["top", "right", "bottom", "left"];
    const sys = {}, all = {};
    for (const n of k) { sys[n] = a[n] || 0; all[n] = (a[n] || 0) + (c[n] || 0); }
    return { sys, all };
  }

  let locked = false;
  let keyboardBase = null;
  html.classList.toggle("kx-multi", multi);
  function editing() { return /^(INPUT|TEXTAREA)$/.test(document.activeElement && document.activeElement.tagName); }
  function visualSize() {
    if (!multi) return;
    const vv = window.visualViewport;
    const visible = vv ? vv.height : innerHeight;
    const base = keyboardBase && keyboardBase.W === innerWidth ? keyboardBase.H : innerHeight;
    st.setProperty("--keyboard-inset", Math.max(0, base - visible - (vv ? vv.offsetTop : 0)) + "px");
    st.setProperty("--visual-height", visible + "px");
  }
  function layout() {
    const W = innerWidth, H = multi && editing() && keyboardBase && keyboardBase.W === innerWidth ? keyboardBase.H : innerHeight;
    if (!W || !H) return;
    const rot = allowRot && H > W * 1.05;
    const w = rot ? H : W, h = rot ? W : H;
    Object.assign(V, { rot, W, H, w, h });
    html.classList.toggle("rot", rot);
    html.classList.toggle("land", w >= h);
    html.classList.toggle("port", w < h);
    html.classList.toggle("short", w >= h && h <= 420);
    html.classList.toggle("low", w >= h && h <= 340);
    html.classList.toggle("narrow", w <= 520);
    html.classList.toggle("tiny", w <= 350);
    st.setProperty("--appw", w + "px");
    st.setProperty("--apph", h + "px");
    st.setProperty("--rotx", W + "px");
    st.setProperty("--vw", w / 100 + "px");
    st.setProperty("--vh", h / 100 + "px");
    sizes(w, h);
    // Planshet va katta oyna: sahifa va oynalar kattaroq chiziladi (stol o'zi ekranga qarab o'lchanadi).
    V.z = w >= h ? Math.round(Math.max(1, Math.min(1.7, h / 540, w / 900)) * 20) / 20 : 1;
    st.setProperty("--z", V.z);
    html.classList.toggle("big", V.z > 1);
    const p = insets();
    // Burilganda ekranning o'ng cheti ilovaning tepasi, tepa cheti ilovaning chapi bo'ladi.
    const map = (q) => rot ? { t: q.right, r: q.bottom, b: q.left, l: q.top } : { t: q.top, r: q.right, b: q.bottom, l: q.left };
    const A = map(p.all), Y = map(p.sys);
    for (const e of ["t", "r", "b", "l"]) {
      st.setProperty("--sx-" + e, A[e] + "px");
      st.setProperty("--sy-" + e, Y[e] + "px");
    }
    // Foydali eni tor (kichik telefon): ustunlar ixchamroq chiziladi.
    V.iw = (w - A.l - A.r) / V.z;
    html.classList.toggle("slim", w >= h && V.iw < 660);
    // Telegram tugmalari ilovaning tepa burchaklarida: ular orasidagi yo'lakka sarlavha joylanadi.
    html.classList.toggle("tgtop", A.t > Y.t + 20);
    // Telefon haqiqatan yotiq: qulflaymiz, tasodifan tik bo'lib qolmasin.
    const preferred = multi ? KXMulti.orientation() : "landscape";
    const matches = preferred === "landscape" ? W > H : preferred === "portrait" && H >= W;
    if (v8 && locked && multi && !matches && tg.unlockOrientation) {
      try { tg.unlockOrientation(); locked = false; } catch { /* old client */ }
    }
    if (v8 && !rot && matches && !locked && tg.lockOrientation) {
      try { tg.lockOrientation(); locked = true; } catch { /* eski Telegram */ }
    }
    if (multi) {
      if (!editing()) keyboardBase = { W, H };
      visualSize();
      window.dispatchEvent(new Event("kx-orientation"));
    }
    window.dispatchEvent(new Event("kx-layout"));
  }

  // Ekran koordinatasi -> ilova koordinatasi.
  // Eski brauzerlar zoom ichidagi elementni kattalashtirilmagan o'lchamda qaytaradi: bir marta tekshirib, tuzatamiz.
  let oldZoom = null;
  function zoomFix(el) {
    if (V.z === 1 || !el.closest || !el.closest(".home,.page,.sheet")) return 1;
    if (oldZoom === null) {
      const d = document.createElement("div");
      d.style.cssText = "position:fixed;left:0;top:0;width:10px;height:10px;zoom:2;visibility:hidden";
      document.documentElement.appendChild(d);
      oldZoom = d.getBoundingClientRect().width < 15;
      d.remove();
    }
    return oldZoom ? V.z : 1;
  }
  function rect(el) {
    const b = el.getBoundingClientRect(), k = zoomFix(el);
    const r = { left: b.left * k, top: b.top * k, width: b.width * k, height: b.height * k };
    if (!V.rot) return r;
    return { left: r.top, top: V.W - r.left - r.width, width: r.height, height: r.width };
  }
  function pt(x, y) {
    return V.rot ? { x: y, y: V.W - x } : { x, y };
  }

  window.KXV = { V, rect, pt, layout, w: () => V.w, h: () => V.h };
  if (multi) {
    document.addEventListener("focusin", () => { if (editing()) keyboardBase = { W: V.W, H: V.H }; });
    document.addEventListener("focusout", () => setTimeout(() => { if (!editing()) { keyboardBase = null; layout(); } }, 120));
    if (window.visualViewport) window.visualViewport.addEventListener("resize", visualSize);
  }

  // Burilgan ilovada brauzer barmoq bilan surishni tanimaydi (sahifa 90° burilgan):
  // ro'yxatlarni o'zimiz suramiz, qo'yib yuborilganda inersiya bilan sekinlashadi.
  (function touchScroll() {
    let el = null, last = null, vx = 0, vy = 0, lt = 0, moved = false, raf = 0;
    const canScroll = (e, ax) => {
      const cs = getComputedStyle(e);
      return ax === "y"
        ? /(auto|scroll)/.test(cs.overflowY) && e.scrollHeight > e.clientHeight + 1
        : /(auto|scroll)/.test(cs.overflowX) && e.scrollWidth > e.clientWidth + 1;
    };
    const find = (t, ax) => {
      for (let e = t; e && e !== document.body; e = e.parentElement) {
        if (e.classList && e.classList.contains("game")) return null;
        if (canScroll(e, ax)) return e;
      }
      return null;
    };
    addEventListener("touchstart", (ev) => {
      cancelAnimationFrame(raf);
      if (!V.rot || ev.touches.length !== 1) { el = null; return; }
      const t = ev.touches[0];
      last = pt(t.clientX, t.clientY); lt = performance.now(); vx = vy = 0; moved = false;
      el = ev.target;
    }, { passive: true, capture: true });
    addEventListener("touchmove", (ev) => {
      if (!V.rot || !el || ev.touches.length !== 1) return;
      const t = ev.touches[0];
      const q = pt(t.clientX, t.clientY);
      const dx = q.x - last.x, dy = q.y - last.y;
      if (!moved) {
        if (Math.hypot(dx, dy) < 6) return;
        const ax = Math.abs(dy) >= Math.abs(dx) ? "y" : "x";
        const s = find(el, ax);
        if (!s) { el = null; return; }
        el = s; el._ax = ax; moved = true;
      }
      const now = performance.now(), dt = Math.max(1, now - lt);
      if (el._ax === "y") { el.scrollTop -= dy; vy = 0.8 * vy + 0.2 * (-dy / dt); }
      else { el.scrollLeft -= dx; vx = 0.8 * vx + 0.2 * (-dx / dt); }
      last = q; lt = now;
      if (ev.cancelable) ev.preventDefault();
    }, { passive: false, capture: true });
    addEventListener("touchend", () => {
      if (!V.rot || !el || !moved) { el = null; return; }
      const s = el, ax = s._ax;
      let v = ax === "y" ? vy : vx, prev = performance.now();
      el = null;
      const step = (now) => {
        const dt = now - prev; prev = now;
        if (ax === "y") s.scrollTop += v * dt; else s.scrollLeft += v * dt;
        v *= Math.pow(0.995, dt);
        if (Math.abs(v) > 0.02) raf = requestAnimationFrame(step);
      };
      if (Math.abs(v) > 0.05) raf = requestAnimationFrame(step);
    }, { passive: true, capture: true });
  })();

  // Telegram sarlavhasi (qora qism) o'rniga to'liq ekran. Birinchi urinish
  // o'tmasa, o'yinchi ekranga birinchi tekkanda yana so'raladi.
  function full() {
    try { if (tg.expand) tg.expand(); if (!tg.isFullscreen) tg.requestFullscreen(); } catch { /* ruxsat yo'q */ }
  }
  if (v8 && phone) {
    full();
    let tries = 0;
    const again = () => {
      if (tg.isFullscreen || ++tries > 3) return removeEventListener("pointerdown", again, true);
      full();
    };
    addEventListener("pointerdown", again, true);
  }
  if (tg && tg.onEvent) {
    for (const e of ["viewportChanged", "fullscreenChanged", "safeAreaChanged", "contentSafeAreaChanged"]) tg.onEvent(e, layout);
  }
  addEventListener("resize", layout);
  addEventListener("orientationchange", () => setTimeout(layout, 120));
  layout();

  // ---------- serverga ulanish ----------
  // Ulanish dastur (app.js) hali yuklanayotgan paytda boshlanadi: sekin internetda bosh sahifa bir
  // soniyagacha tezroq chiqadi. app.js tayyor bo'lgach shu ulanishni va kelib bo'lgan javoblarni oladi.
  function initData() {
    if (tg && tg.initData) return tg.initData;
    if (window.KARTAXONA_PLATFORM === "yandex") { try { return localStorage.getItem("kx.yandex.token") || "yandex:new"; } catch { return "yandex:new"; } }
    const dev = q.get("dev");
    if (dev) {
      const [id, ...name] = dev.split(":");
      return `dev:${parseInt(id, 10) || 1}:${name.join(":") || "Mehmon"}`;
    }
    return "";
  }
  // Odam ilovada o'zi tanlagan til: bot ham unga shu tilda yozadi (tanlamagan bo'lsa o'zbekcha).
  function chosenLang() {
    try { return JSON.parse(localStorage.getItem("kx.lang")) || undefined; } catch { return undefined; }
  }
  function open() {
    // Bot tugmasi orqali ochilganda taklif qilgan do'st sahifa manzilida keladi (?ref=15).
    const ref = parseInt(q.get("ref") || "", 10);
    const s = new WebSocket(window.KARTAXONA_WS || (location.protocol === "https:" ? "wss://" : "ws://") + location.host + "/ws");
    s.early = [];
    s.onopen = () => s.send(JSON.stringify({ type: "hello", init_data: initData(), start: ref ? "ref_" + ref : undefined, lang: chosenLang() }));
    s.onmessage = (e) => s.early.push(e.data);
    return s;
  }
  let first = initData() ? open() : null;
  window.KXN = {
    initData,
    // Sahifa ochilganda boshlangan ulanish bir marta beriladi, keyin har safar yangisi.
    socket() { const s = first; first = null; return s && s.readyState <= 1 ? s : open(); },
  };
})();
