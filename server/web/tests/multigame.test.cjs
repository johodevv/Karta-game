const { test } = require('node:test');
const assert = require('node:assert/strict');
const vm = require('node:vm');
const fs = require('node:fs');
const path = require('node:path');
const source = fs.readFileSync(path.join(__dirname, '../multigame.js'), 'utf8');
const screen = fs.readFileSync(path.join(__dirname, '../screen.js'), 'utf8');
const app = fs.readFileSync(path.join(__dirname, '../app.js'), 'utf8');
// Exercise the real render functions without starting sockets or requiring a browser session.
function appFunction(name) {
  const start = app.indexOf(`  function ${name}(`);
  assert.ok(start >= 0, name);
  const end = app.indexOf('\n  function ', start + 1);
  return app.slice(start, end < 0 ? app.length : end);
}
function renderEnvironment() {
  const env = environment('portrait'), c = env.ctx;
  Object.assign(c, { lang: 'uz', S: { entryGame: 'bura', me: { name: 'QA' }, wallet: { balance: 5000 }, admin: false },
    KXV: { V: { w: 390, h: 844 } }, esc: value => String(value), t: key => key,
    cardSrc: card => `assets/cards/s/${card}.webp`, money: String, face: () => '<span class="ava">QA</span>',
    ART: { icon: key => `<svg data-icon="${key}"></svg>` } });
  c.mt = key => c.KXMulti.text(c.lang, key);
  for (const name of ['hubIcon', 'hubGameArt', 'hubHeader', 'hubNavigation', 'hubScreen', 'entryScreen']) vm.runInContext(appFunction(name), c);
  return c;
}

function environment(saved, unavailable = false) {
  const values = new Map(saved === undefined ? [] : [['kx.orientation', JSON.stringify(saved)]]);
  const listeners = {}, styles = {}, classes = new Set();
  const ctx = {
    URLSearchParams, Event, JSON, Math,
    innerWidth: 390, innerHeight: 844,
    location: { search: '', protocol: 'http:', host: '127.0.0.1' },
    navigator: { userAgent: 'Android' }, matchMedia: () => ({ matches: true }),
    localStorage: {
      getItem(k) { if (unavailable) throw Error('blocked'); return values.get(k) ?? null; },
      setItem(k, v) { if (unavailable) throw Error('blocked'); values.set(k, v); },
    },
    addEventListener: (name, fn) => { listeners[name] = fn; },
    removeEventListener() {}, dispatchEvent() {}, setTimeout: fn => fn(),
    document: {
      activeElement: null,
      documentElement: { style: { setProperty: (k, v) => { styles[k] = v; } }, classList: {
        toggle: (k, on) => on ? classes.add(k) : classes.delete(k), contains: k => classes.has(k),
      } },
      addEventListener: (name, fn) => { listeners[name] = fn; },
    },
  };
  ctx.window = ctx;
  vm.createContext(ctx); vm.runInContext(source, ctx);
  return { ctx, api: ctx.KXMulti, values, listeners, styles, classes };
}

test('orientation is asked once, persists, rejects invalid values and survives denied storage', () => {
  const env = environment();
  assert.equal(env.api.orientation(), null);
  assert.equal(env.api.setOrientation('portrait'), true);
  assert.equal(JSON.parse(env.values.get('kx.orientation')), 'portrait');
  assert.equal(environment('landscape').api.orientation(), 'landscape');
  assert.equal(environment('sideways').api.orientation(), null);
  assert.equal(env.api.setOrientation('sideways'), false);
  assert.equal(env.api.orientation(), 'portrait');
  const blocked = environment(undefined, true);
  assert.equal(blocked.api.setOrientation('landscape'), true);
  assert.equal(blocked.api.orientation(), 'landscape');
});

test('a 36-card portrait fan has readable exposure and both ends can be reached', () => {
  for (const width of [304, 339, 374, 414]) for (let n = 1; n <= 36; n++) {
    const g = environment().api.handLayout(n, 86, width, true);
    assert.ok(Number.isFinite(g.step) && g.step >= 0);
    if (n > 1) assert.ok(g.step >= 27);
    assert.ok(g.span <= width + g.overflow + .001);
    const first = -(n - 1) * g.step / 2 + g.overflow / 2;
    const last = (n - 1) * g.step / 2 - g.overflow / 2;
    assert.ok(first - 43 >= -width / 2 - .001);
    assert.ok(last + 43 <= width / 2 + .001);
  }
});

test('all six games have all three locales; only card engines are announced as available', () => {
  const { api, ctx } = environment();
  assert.equal(api.games.length, 6);
  assert.equal(api.games.filter(g => g.cards).length, 2);
  const keys = Object.keys(api.strings.uz).sort();
  for (const lang of ['ru', 'en']) assert.deepEqual(Object.keys(api.strings[lang]).sort(), keys);
  for (const game of api.games) for (const lang of ['uz', 'ru', 'en']) assert.notEqual(api.text(lang, game.id), '');
  ctx.KARTAXONA_PLATFORM = 'yandex';
  assert.equal(api.enabled(), false);
});

test('real portrait is never CSS-rotated and keyboard resize keeps its orientation', () => {
  const env = environment('portrait');
  vm.runInContext(screen, env.ctx);
  assert.equal(env.ctx.KXV.V.rot, false);
  assert.ok(env.classes.has('port'));
  env.ctx.document.activeElement = { tagName: 'INPUT' };
  env.listeners.focusin();
  env.ctx.innerHeight = 290; env.listeners.resize();
  assert.equal(env.ctx.KXV.h(), 844);
  assert.ok(env.classes.has('port'));
  assert.equal(env.styles['--keyboard-inset'], '554px');
  assert.equal(env.api.orientation(), 'portrait');
  env.ctx.document.activeElement = null; env.ctx.innerHeight = 844;
  env.listeners.focusout();
  assert.equal(env.ctx.KXV.h(), 844);
  assert.equal(env.styles['--keyboard-inset'], '0px');
});

test('Telegram unlocks when preference changes, then locks only the actual matching orientation', () => {
  const env = environment('portrait'); let locks = 0, unlocks = 0;
  env.ctx.Telegram = { WebApp: { platform: 'android', isVersionAtLeast: () => true, isFullscreen: true,
    lockOrientation: () => locks++, unlockOrientation: () => unlocks++ } };
  vm.runInContext(screen, env.ctx);
  assert.equal(locks, 1);
  env.api.setOrientation('landscape'); env.ctx.KXV.layout();
  assert.equal(unlocks, 1); assert.equal(locks, 1);
  env.ctx.innerWidth = 844; env.ctx.innerHeight = 390; env.ctx.KXV.layout();
  assert.equal(locks, 2); assert.ok(env.classes.has('land'));
  assert.equal(env.ctx.KXV.V.rot, false);
});

test('landscape keyboard resize does not change preference, rotate the UI or lose table coordinates', () => {
  const env = environment('landscape');
  env.ctx.innerWidth = 844; env.ctx.innerHeight = 390;
  vm.runInContext(screen, env.ctx);
  env.ctx.document.activeElement = { tagName: 'INPUT' }; env.listeners.focusin();
  env.ctx.innerHeight = 165; env.listeners.resize();
  assert.ok(env.classes.has('land')); assert.equal(env.ctx.KXV.V.rot, false);
  assert.equal(env.ctx.KXV.h(), 390); assert.equal(env.styles['--keyboard-inset'], '225px');
  assert.equal(env.api.orientation(), 'landscape');
  assert.equal(env.ctx.KXV.pt(150, 120).x, 150);
  assert.equal(env.ctx.KXV.pt(150, 120).y, 120);
});

test('hub keeps the six illustrated games and explicitly disables the four coming-soon games', () => {
  const c = renderEnvironment(), html = c.hubScreen();
  assert.equal((html.match(/class="kx-game /g) || []).length, 6);
  assert.equal((html.match(/\bdisabled\b/g) || []).length, 4);
  for (const game of ['chess', 'checkers', 'billiards', 'mafia']) {
    assert.ok(html.includes(`assets/hub/${game}-v1.webp`));
    assert.ok(html.includes(`disabled data-v="${game}"`));
  }
  assert.ok(html.includes('Tez kunda'));
  for (const act of ['battle', 'league', 'tours', 'daily', 'tasks', 'shop', 'friends', 'profile', 'settings']) assert.ok(html.includes(`data-act="${act}"`));
});

test('Bura and Durak entry have the reference artwork and modes, without asking for game or capacity again', () => {
  const c = renderEnvironment();
  for (const game of ['bura', 'durak']) {
    c.S.entryGame = game; const html = c.entryScreen();
    assert.ok(html.includes(`data-entry-game="${game}"`));
    assert.ok(html.includes('kx-card-fan'));
    for (const act of ['play-bot', 'open-list', 'friend-mode', 'league', 'tours', 'shop']) assert.ok(html.includes(`data-act="${act}"`));
    assert.ok(!html.includes('data-k="players"'));
    assert.ok(!html.includes('data-k="teams"'));
    assert.ok(!html.includes('data-act="game"'));
    assert.ok(!html.includes('kx-emblem'));
  }
});

test('a fresh multigame user lands on the hub without the legacy Bura/Durak welcome picker', () => {
  const c = environment('portrait').ctx;
  Object.assign(c, { MULTI: true, YANDEX: false, S: { live: true, fresh: true, screen: 'home', table: null, modal: null, battle: null }, btLive: () => false });
  vm.runInContext(appFunction('askRegion'), c);
  c.askRegion(); assert.equal(c.S.fresh, false); assert.equal(c.S.modal, null);
  c.MULTI = false; c.S.fresh = true; c.askRegion(); assert.equal(c.S.modal.kind, 'hello');
});

test('older Yandex clients can still render a hand without loading the new multigame module', () => {
  const c = { MULTI: false, S: { sel: [], geo: null, busy: null }, KXV: { V: { cw: 86, w: 844, h: 390 }, w: () => 844 },
    noImg: () => '', cardImg: card => card, suit: card => card.at(-1), esc: String };
  vm.createContext(c); vm.runInContext(appFunction('handHtml'), c);
  const html = c.handHtml(['AS', 'KH'], {});
  assert.equal((html.match(/data-act="card"/g) || []).length, 2);
  assert.ok(!html.includes('NaN'));
  assert.ok(html.includes('data-overflow="0"'));
});
