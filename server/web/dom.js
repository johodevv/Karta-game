// KartaXona: sahifani boshidan chizmasdan yangilash.
//
// Ekranlar oddiy HTML matn bo'lib yig'iladi (app.js). Bu yerda yangi matn oldingisi bilan solishtiriladi
// va sahifada faqat o'zgargan joylar yangilanadi. Shuning uchun:
//  - animatsiyalar har xabarda qaytadan boshlanmaydi va uzilmaydi;
//  - ro'yxat surilgan joyida qoladi, yozilayotgan matn va fokus yo'qolmaydi;
//  - telefon har yurishda yuzlab elementni qayta yaratmaydi (qotishlarning asosiy sababi shu edi).
//
// Qoida: ro'yxatdagi bir xil elementlarga `data-key` beriladi (karta, o'rin). Kalitsizlar teg va birinchi
// klass bo'yicha tartib bilan moslanadi. Ichini JavaScript to'ldiradigan element `data-live` bilan
// belgilanadi: uning ichiga tegilmaydi. JavaScript qo'shgan klass, uslub va tugunlar saqlanadi.
(() => {
  "use strict";
  const real = new WeakMap(); // shablondagi tugun -> sahifadagi tugun
  const ours = new WeakSet(); // sahifadagi biz yaratgan tugunlar (qolganlari begona: to'lqin, izoh)
  const boxes = new WeakMap(); // idish -> { html, id, tree }

  function parse(html) {
    const t = document.createElement("template");
    t.innerHTML = html;
    return t.content;
  }
  function link(v, r) {
    real.set(v, r);
    ours.add(r);
    let b = r.firstChild;
    for (let a = v.firstChild; a && b; a = a.nextSibling, b = b.nextSibling) link(a, b);
  }
  function make(v) {
    const r = document.importNode(v, true);
    link(v, r);
    return r;
  }
  function sig(n) {
    if (n.nodeType !== 1) return "#" + n.nodeType;
    const k = n.getAttribute("data-key");
    return k != null ? "@" + k : n.nodeName + "." + (n.classList[0] || "");
  }

  function setClass(o, n, r) {
    for (const c of o.classList) if (!n.classList.contains(c)) r.classList.remove(c);
    for (const c of n.classList) if (!o.classList.contains(c)) r.classList.add(c);
  }
  function setStyle(o, n, r) {
    const a = o.style, b = n.style;
    for (const p of [...a]) if (!b.getPropertyValue(p)) r.style.removeProperty(p);
    for (const p of b) { const v = b.getPropertyValue(p); if (a.getPropertyValue(p) !== v) r.style.setProperty(p, v, b.getPropertyPriority(p)); }
  }
  function setAttrs(o, n, r) {
    for (const a of [...n.attributes]) {
      if (o.getAttribute(a.name) === a.value) continue;
      if (a.name === "class") setClass(o, n, r);
      else if (a.name === "style") setStyle(o, n, r);
      else {
        r.setAttribute(a.name, a.value);
        if (a.name === "value" && "value" in r && r.value !== a.value) r.value = a.value;
      }
    }
    for (const a of [...o.attributes]) {
      if (n.hasAttribute(a.name)) continue;
      if (a.name === "class") setClass(o, n, r);
      else if (a.name === "style") setStyle(o, n, r);
      else r.removeAttribute(a.name);
    }
  }

  function patch(o, n) {
    // Teng bo'lak: eski shablon bog'lanishlari bilan yangi daraxtda qoladi, sahifaga tegilmaydi.
    if (o.isEqualNode(n)) { n.parentNode.replaceChild(o, n); return; }
    const r = real.get(o);
    real.set(n, r);
    if (n.nodeType !== 1) { if (r.nodeValue !== n.nodeValue) r.nodeValue = n.nodeValue; return; }
    setAttrs(o, n, r);
    if (!n.hasAttribute("data-live")) kids(o, n, r);
  }

  function kids(ov, nv, parent) {
    const pool = new Map();
    let lost = false;
    for (const o of [...ov.childNodes]) {
      const r = real.get(o);
      if (!r || r.parentNode !== parent) { lost = true; continue; } // JavaScript almashtirib yuborgan
      const s = sig(o);
      const q = pool.get(s);
      if (q) q.push(o); else pool.set(s, [o]);
    }
    // textContent bilan yozilgan begona matn yangisi yoniga qo'shilib qolmasin.
    if (lost) for (const c of [...parent.childNodes]) if (c.nodeType === 3 && !ours.has(c)) c.remove();
    const plan = [...nv.childNodes].map((n) => {
      const q = pool.get(sig(n));
      return [n, q && q.length ? q.shift() : null];
    });
    // Avval keraksizlar olinadi: qolganlar o'z joyida qoladi va qayta qo'yilmaydi (animatsiyasi uzilmaydi).
    for (const q of pool.values()) for (const o of q) real.get(o).remove();
    let at = parent.firstChild;
    for (const [n, o] of plan) {
      while (at && !ours.has(at)) at = at.nextSibling;
      let r;
      if (o) { r = real.get(o); patch(o, n); } else r = make(n);
      if (r === at) at = at.nextSibling; else parent.insertBefore(r, at);
    }
  }

  // box ichini html ga keltiradi. id: ekran belgisi; u o'zgarsa boshidan chiziladi.
  // Qaytadi: 0 — o'zgarish yo'q, 1 — yangilandi, 2 — boshidan chizildi.
  function update(box, html, id) {
    const old = boxes.get(box);
    if (old && old.id === id && old.html === html) return 0;
    const tree = parse(html);
    boxes.set(box, { html, id, tree });
    if (!old || old.id !== id) {
      box.textContent = "";
      for (const n of [...tree.childNodes]) box.appendChild(make(n));
      return 2;
    }
    kids(old.tree, tree, box);
    return 1;
  }

  window.KXD = { update };
})();
