// KartaXona: o'yin ritmi.
//
// Server bitta xabarda «oxirgi karta tushdi, qo'l olindi, hamma dastadan to'ldirdi» deb yuboradi. Ekranda
// esa bular haqiqiy stoldagidek ketma-ket bo'lishi kerak: karta tushadi, kim nima bilan kesgani ko'rinib
// turadi, g'olib yig'ib oladi, keyin dastadan birma-bir tarqatiladi. steps() eski va yangi holatdan shu
// oraliq holatlarni tuzadi; app.js ularni navbat bilan chizadi, fx.js har ikki holat farqini uchiradi.
//
// Oraliq holatda `pending` bo'sh (hech kimning navbati emas), qolgan belgilar:
//   _look  — qo'l ko'rsatilyapti (stol bosilsa tezroq o'tadi);
//   _won   — kartalarni olgan o'rin (Durakda «Bito» bo'lsa null);
//   _deal  — tarqatish: kimdan boshlab, qanday tartibda;
//   _deck  — tarqatish boshidagi dasta soni.
// Vaqtlar serverdagi pauzalar bilan mos: crates/server/src/table.rs Timing (trick_pause, round_pause).
(() => {
  "use strict";
  const T = { fly: 460, look: 1700, sweep: 540, beat: 750, bito: 380, land: 420 };
  const same = (a, b) => !!a && !!b && a.length === b.length && a.every((x, i) => x === b[i]);
  const minus = (a, b) => a.filter((x) => !b.includes(x));

  // Tarqatish: har karta orasidagi vaqt (ko'p karta bo'lsa tezroq) va umumiy davomiylik.
  // Server ham shu formula bilan kutadi (table.rs deal_time).
  const dealStep = (n) => Math.min(140, 1260 / Math.max(1, n));
  const dealMs = (n) => (n > 0 ? Math.round(dealStep(n) * n) + T.land : 0);
  const gained = (from, to) => to.reduce((s, n, i) => s + Math.max(0, n - (from[i] || 0)), 0);

  const quiet = { pending: [], deadline_ms: null, combo_ms: null, result: null };

  function bura(P, N) {
    const n = N.play, b = n.deal;
    // Oldingi o'yin tugagan bo'lsa (qayta o'yin), bu yangi o'yin: birinchi tarqatish ham ko'rsatiladi.
    const p = P && P.stage === "playing" && P.play && P.play.game === "bura" ? P.play : null;
    // Yangi tarqatish: hammaga dastadan beriladi (o'yin o'rtasida qayta kirilsa emas).
    if (!b.trick && !b.last_trick && !b.finished && (!p || p.deal_no !== n.deal_no)) {
      const total = b.hand_counts.reduce((s, x) => s + x, 0);
      return [
        { t: { ...N, ...quiet, _deal: { first: b.turn, by: "round" }, _deck: b.stock + total, play: { ...n, deal: { ...b, combination_lead: null } } }, ms: dealMs(total) },
        { t: N, ms: 0 },
      ];
    }
    if (!p || p.deal_no !== n.deal_no) return null;
    const a = p.deal, lt = b.last_trick;
    if (b.trick || !lt || !a.trick || !same(a.trick.plays[0].cards, lt.plays[0].cards)) return null;
    // Qo'l yopildi: avval to'liq ko'rinadi, keyin yig'iladi, keyin to'ldiriladi.
    const hand_counts = a.hand_counts.slice();
    for (const x of lt.plays.slice(a.trick.plays.length)) hand_counts[x.seat] -= x.count;
    const mine = lt.plays.find((x) => x.seat === N.you);
    const hold = {
      ...b, hand: mine && mine.cards ? minus(a.hand, mine.cards) : a.hand, hand_counts, stock: a.stock,
      my_points: a.my_points, trick: lt, last_trick: null, finished: false, combination_lead: null,
    };
    const frame = (deal, more) => ({ ...N, ...quiet, stage: "playing", ...more, play: { ...n, last_deal: p.last_deal, standings: null, penalties: p.penalties, out: p.out, deal } });
    const out = [
      { t: frame(hold, { _look: true, _best: lt.best_seat }), ms: T.fly + T.look },
      { t: frame({ ...hold, trick: null, my_points: b.my_points }, { _won: lt.best_seat }), ms: T.sweep },
    ];
    const cards = gained(hand_counts, b.hand_counts);
    if (cards) out.push({ t: frame({ ...b, combination_lead: null }, { _deal: { first: lt.best_seat, by: "round" }, _deck: a.stock }), ms: dealMs(cards) });
    out.push({ t: N, ms: 0 });
    return out;
  }

  function durak(P, N) {
    const n = N.play, b = n.view;
    const a = P && P.stage === "playing" && P.play && P.play.game === "durak" ? P.play.view : null;
    const total = b.hand_counts.reduce((s, x) => s + x, 0);
    if (!b.rounds && !b.table.length && !b.finished && (!a || a.rounds)) {
      return [
        { t: { ...N, ...quiet, _deal: { first: b.attacker, by: "round" }, _deck: b.stock + total }, ms: dealMs(total) },
        { t: N, ms: 0 },
      ];
    }
    if (!a || b.rounds !== a.rounds + 1 || !b.last_table || !b.last_table.length) return null;
    // Raund tugadi: oxirgi karta ham ko'rinadi, keyin stol tozalanadi (Bito yoki olindi), keyin to'ldiriladi.
    const count = (tb) => tb.reduce((s, x) => s + 1 + (x.defense ? 1 : 0), 0);
    const onTable = b.last_table.flatMap((x) => [x.attack, x.defense].filter(Boolean));
    const more = count(b.last_table) - count(a.table); // hozir tushgan oxirgi karta(lar)
    const attacks = b.last_table.length - a.table.length;
    const hand_counts = a.hand_counts.slice();
    if (b.last_by != null && more > 0) hand_counts[b.last_by] -= more;
    const taker = b.last_taker;
    const hold = { ...a, table: b.last_table, hand: minus(a.hand, onTable), hand_counts, taking: taker != null, done: b.done.map(() => false), finished: false };
    const cleared = {
      ...hold, table: [], taking: false,
      hand: taker != null && taker === N.you ? hold.hand.concat(onTable) : hold.hand,
      hand_counts: hand_counts.map((x, i) => (i === taker ? x + onTable.length : x)),
    };
    const frame = (view, extra) => ({ ...N, ...quiet, stage: "playing", ...extra, play: { ...n, view } });
    const out = [
      { t: frame(hold, { _look: true, _hold: true }), ms: more > 0 ? T.fly + T.beat + (attacks > 1 ? 200 : 0) : T.bito },
      { t: frame(cleared, { _won: taker ?? null, _hold: true }), ms: T.sweep },
    ];
    const cards = gained(cleared.hand_counts, b.hand_counts);
    // Avval raundni boshlagan, oxirida himoyachi oladi (core/durak.rs end_round).
    const first = a.opener ?? a.attacker;
    if (cards) out.push({ t: frame({ ...b, table: [], finished: false }, { _deal: { first, last: a.defender === first ? null : a.defender, by: "seat" }, _deck: a.stock, _hold: true }), ms: dealMs(cards) });
    out.push({ t: N, ms: 0 });
    return out;
  }

  // Bitta yurish: karta qo'nguncha keyingisi kutadi (ikki karta bir vaqtda uchmaydi).
  function single(P, N) {
    const size = (t) => {
      const g = t && t.play;
      if (!g) return 0;
      if (g.game === "bura") return g.deal.trick ? g.deal.trick.plays.length : 0;
      return g.view.table.reduce((s, x) => s + 1 + (x.defense ? 1 : 0), 0);
    };
    return [{ t: N, ms: P && size(N) > size(P) ? T.fly : 0 }];
  }

  // P: ekrandagi holat (yoki null), N: serverdan kelgan yangi holat.
  function steps(P, N) {
    if (P && P.code !== N.code) P = null;
    let s = null;
    if (N.play && (N.stage === "playing" || N.stage === "finished")) s = N.play.game === "bura" ? bura(P, N) : durak(P, N);
    return s || single(P, N);
  }

  const api = { steps, dealStep, dealMs, T };
  if (typeof window !== "undefined") window.KXF = api;
  if (typeof module !== "undefined") module.exports = api;
})();
