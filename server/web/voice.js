// KartaXona: ovozli stol. Ovoz telefondan telefonga to'g'ridan-to'g'ri boradi (WebRTC), server faqat
// ulanish ma'lumotini uzatadi va suhbatni eshitmaydi.
//
// Stolga o'tirgan odam eshituvchi bo'lib kiradi, mikrofonga faqat tugma bosilganda ruxsat so'raladi.
// Yangi kirgan (raqami kattaroq) ulanish har bir suhbatdoshga o'zi taklif yuboradi, shuning uchun ikki
// taklif to'qnashmaydi. Mikrofon keyin yoqilganda qayta kelishish shart emas: yo'l boshidan ikki tomonlama.
(() => {
  "use strict";
  const RTC = window.RTCPeerConnection;
  const media = navigator.mediaDevices;
  // Vositachi (TURN) manzilini server suhbatga kirishda beradi: mobil internetda telefonlar bir-birini
  // to'g'ridan-to'g'ri topa olmaydi.
  let ice = [{ urls: ["stun:stun.cloudflare.com:3478", "stun:stun.l.google.com:19302"] }], relay = false, shy = false;
  // Begona odam bilan (ochiq stol) faqat vositachi orqali: telefonlar bir-birining IP manzilini ko'rmaydi.
  const conf = () => ({ iceServers: ice, iceTransportPolicy: shy && relay ? "relay" : "all" });
  const WAIT = 15000; // shuncha vaqtda ulanmasa yo'l yopiq deb hisoblanadi
  const REST = 60000; // mikrofon shuncha o'chiq tursa telefondan butunlay qo'yib yuboriladi
  const canTalk = !!(RTC && media && media.getUserMedia);

  // io: { send(msg), change(), talk(seat, on), note(what) }
  let io = null, code = null, me = 0, entered = false;
  let mic = false, asking = false, want = 0, stream = null, rest = 0, meter = null;
  const peers = new Map(); // raqam -> suhbatdosh
  const hushed = new Set(); // men ovozini o'chirgan o'rinlar

  const track = () => (stream ? stream.getAudioTracks()[0] || null : null);
  const mine = (p) => { if (p.way) p.way.sender.replaceTrack(track()).catch(() => {}); };
  const say = () => io.send({ type: "voice", code, on: true, mic });

  // ---------- suhbatdosh ----------
  function drop(id) {
    const p = peers.get(id);
    if (!p) return;
    peers.delete(id);
    clearTimeout(p.late);
    clearTimeout(p.flush);
    if (p.talking) io.talk(p.seat, false);
    p.pc.onicecandidate = p.pc.ontrack = p.pc.onconnectionstatechange = null;
    p.pc.close();
    p.audio.srcObject = null;
  }
  function add(id, seat) {
    const pc = new RTC(conf());
    const p = { id, pc, seat, mic: false, live: false, failed: false, tries: 0, out: [], inn: [], ways: [new Set(), new Set()], err: 0, job: Promise.resolve(), audio: new Audio() };
    p.audio.autoplay = true;
    p.audio.setAttribute("playsinline", "");
    peers.set(id, p);
    // Manzillar bittalab emas, to'plab yuboriladi.
    pc.onicecandidate = (e) => {
      if (!e.candidate || !e.candidate.candidate) return;
      p.ways[0].add(kind(e.candidate));
      p.out.push(e.candidate.toJSON());
      if (!p.flush) p.flush = setTimeout(() => { p.flush = 0; tell(p, { c: p.out.splice(0) }); }, 200);
    };
    pc.onicecandidateerror = (e) => { p.err = e.errorCode; };
    pc.ontrack = (e) => {
      p.audio.srcObject = new MediaStream([e.track]);
      hear(p);
      play(p);
    };
    pc.onconnectionstatechange = () => {
      const st = pc.connectionState;
      if (st === "connected") {
        clearTimeout(p.late);
        p.tries = 0;
        if (!p.live) { p.live = true; path(p).then((w) => io.note("connected", w)); }
        p.failed = false;
        io.change();
      } else if (st === "failed") again(p);
    };
    waitFor(p);
    return p;
  }
  // Yo'l turi: host (bitta tarmoq), srflx (to'g'ridan-to'g'ri), relay (vositachi).
  const kind = (c) => (/ typ (\w+)/.exec(c.candidate || "") || [])[1] || "";
  async function path(p) {
    try {
      const st = await p.pc.getStats();
      let w = "";
      st.forEach((x) => {
        if (x.type !== "transport" || !x.selectedCandidatePairId) return;
        const c = st.get(x.selectedCandidatePairId);
        w = `${st.get(c.localCandidateId).candidateType}>${st.get(c.remoteCandidateId).candidateType}`;
      });
      return w;
    } catch { return ""; }
  }
  const tell = (p, data) => { if (peers.get(p.id) === p) io.send({ type: "voice_signal", code, to: p.id, data: JSON.stringify(data) }); };
  function waitFor(p) {
    clearTimeout(p.late);
    p.late = setTimeout(() => { if (p.pc.connectionState !== "connected") again(p); }, WAIT);
  }
  // Ulanmadi yoki uzildi: taklif qilgan tomon yo'lni ikki marta qaytadan izlaydi.
  function again(p) {
    if (peers.get(p.id) !== p) return;
    clearTimeout(p.late);
    if (++p.tries > 2) {
      if (!p.failed) { p.failed = true; p.live = false; io.note("failed", `${[...p.ways[0]]}>${[...p.ways[1]]}${p.err ? " e" + p.err : ""}`); io.change(); }
      return;
    }
    if (me > p.id) offer(p, true);
    waitFor(p);
  }
  function offer(p, restart) {
    p.job = p.job.then(async () => {
      if (!p.way) { p.way = p.pc.addTransceiver("audio", { direction: "sendrecv" }); mine(p); }
      await p.pc.setLocalDescription(await p.pc.createOffer(restart ? { iceRestart: true } : undefined));
      tell(p, { d: p.pc.localDescription });
    }).catch(oops);
  }
  const oops = (e) => { if (window.KX_DEBUG) console.warn("ovoz:", e); };
  function signal(m) {
    const p = m.code === code && peers.get(m.from);
    if (!p) return;
    let x;
    try { x = JSON.parse(m.data); } catch { return; }
    p.job = p.job.then(async () => {
      const pc = p.pc;
      if (pc.signalingState === "closed") return;
      if (x.d) {
        await pc.setRemoteDescription(x.d);
        if (x.d.type === "offer") {
          if (!p.way) { p.way = pc.getTransceivers()[0]; p.way.direction = "sendrecv"; await p.way.sender.replaceTrack(track()); }
          await pc.setLocalDescription(await pc.createAnswer());
          tell(p, { d: pc.localDescription });
          waitFor(p);
        }
        for (const c of p.inn.splice(0)) await pc.addIceCandidate(c).catch(oops);
      }
      for (const c of x.c || []) {
        p.ways[1].add(kind(c));
        if (pc.remoteDescription) await pc.addIceCandidate(c).catch(oops); else p.inn.push(c);
      }
    }).catch(oops);
  }
  // Server mikrofoni o'chiq degan odam (shikoyat sabab jim qilingan ham) eshitilmaydi.
  function hear(p) { p.audio.muted = !p.mic || hushed.has(p.seat); }
  // Telefon ovozni bosishsiz boshlamasa keyingi bosishda boshlanadi.
  function play(p) { const r = p.audio.play(); if (r) r.catch(() => { p.still = true; }); }
  document.addEventListener("pointerdown", () => peers.forEach((p) => { if (p.still) { p.still = false; play(p); } }), true);

  function list(m) {
    if (m.code !== code || !entered) return;
    if (me !== m.me) { [...peers.keys()].forEach(drop); me = m.me; }
    const now = new Map(m.peers.filter((x) => x.id !== me).map((x) => [x.id, x]));
    [...peers.keys()].forEach((id) => { if (!now.has(id)) drop(id); });
    now.forEach((x, id) => {
      const p = peers.get(id) || add(id, x.seat), fresh = !p.known;
      p.known = true;
      if (p.seat !== x.seat && p.talking) { io.talk(p.seat, false); p.talking = false; }
      p.seat = x.seat;
      p.mic = x.mic;
      hear(p);
      if (fresh && me > id) offer(p);
    });
    io.change();
  }

  // ---------- mikrofon ----------
  function free() {
    clearTimeout(rest);
    rest = 0;
    if (meter) { meter.src.disconnect(); meter = null; }
    if (!stream) return;
    stream.getTracks().forEach((x) => { x.onended = null; x.stop(); });
    stream = null;
    peers.forEach(mine);
  }
  function hush() {
    mic = false;
    if (stream) {
      stream.getAudioTracks().forEach((x) => { x.enabled = false; });
      clearTimeout(rest);
      rest = setTimeout(free, REST);
    }
  }
  // Natija: "on", "off", "denied" (ruxsat yo'q), "unsupported" yoki "busy".
  async function toggle(ctx) {
    if (mic) { hush(); say(); io.change(); return "off"; }
    if (!canTalk) { io.note("unsupported"); return "unsupported"; }
    if (asking) return "busy";
    clearTimeout(rest);
    if (!track() || track().readyState !== "live") {
      const mark = ++want;
      asking = true;
      io.change();
      let got = null, err = null;
      try { got = await media.getUserMedia({ audio: { echoCancellation: true, noiseSuppression: true, autoGainControl: true } }); } catch (e) { err = e; }
      asking = false;
      if (mark !== want || !entered) { if (got) got.getTracks().forEach((x) => x.stop()); io.change(); return "busy"; }
      if (!got) {
        const no = err && (err.name === "NotFoundError" || err.name === "NotSupportedError");
        io.note(no ? "unsupported" : "denied");
        io.change();
        return no ? "unsupported" : "denied";
      }
      free();
      stream = got;
      track().onended = () => { free(); if (mic) { mic = false; say(); io.change(); } };
      listen(ctx);
      peers.forEach(mine);
    }
    mic = true;
    track().enabled = true;
    say();
    io.change();
    return "on";
  }
  // O'zim gapirayotganim ham ko'rinadi (mikrofon ishlayotgani bilinsin).
  function listen(ctx) {
    try {
      const src = ctx.createMediaStreamSource(stream), an = ctx.createAnalyser();
      an.fftSize = 512;
      src.connect(an);
      meter = { src, an, buf: new Uint8Array(an.fftSize) };
    } catch { meter = null; }
  }
  let mySeat = null, meTalking = false;
  function level() {
    if (!mic || !meter) return 0;
    meter.an.getByteTimeDomainData(meter.buf);
    let top = 0;
    for (const v of meter.buf) top = Math.max(top, Math.abs(v - 128));
    return top / 128;
  }
  // Kim gapiryapti: bir ovoz tugagach halqa darrov o'chib miltillamasin.
  setInterval(() => {
    if (!entered || document.hidden) return;
    const now = Date.now();
    peers.forEach((p) => {
      const r = p.live && p.mic && !hushed.has(p.seat) && p.way && p.way.receiver.getSynchronizationSources ? p.way.receiver.getSynchronizationSources()[0] : null;
      if (r && r.audioLevel > 0.012) p.at = now;
      const on = !!r && now - (p.at || 0) < 450;
      if (on !== !!p.talking) { p.talking = on; io.talk(p.seat, on); }
    });
    if (level() > 0.06) meTalking = now;
    const on = mic && now - (meTalking || 0) < 450;
    if (on !== level.on) { level.on = on; if (mySeat != null) io.talk(mySeat, on); }
  }, 120);

  // Ilova fonga ketdi: o'zi bilmagan holda gapirib turmasin. Ruxsat oynasi chiqib turgani hisobga olinmaydi.
  document.addEventListener("visibilitychange", () => {
    if (document.hidden && mic && !asking) { hush(); say(); io.change(); }
  });

  window.KXVoice = {
    canHear: !!RTC,
    canTalk,
    init(x) { io = x; },
    // Shu stol suhbatida bo'lish. Takror chaqirilsa hech narsa qilmaydi.
    enter(c, seat, open) {
      mySeat = seat;
      shy = !!open;
      if (!RTC || (entered && code === c)) return;
      if (code !== c) this.leave();
      code = c;
      entered = true;
      say();
    },
    leave() {
      if (!code) return;
      if (entered) io.send({ type: "voice", code, on: false });
      [...peers.keys()].forEach(drop);
      want++;
      mic = asking = entered = false;
      free();
      hushed.clear();
      if (mySeat != null) io.talk(mySeat, false);
      code = null;
      me = 0;
    },
    // Aloqa uzilib qayta ulandi: server oldingi ulanishni unutgan, stol holati kelishi bilan qayta kiriladi.
    lost() { entered = false; },
    servers(list) {
      ice = list;
      relay = list.some((x) => x.credential);
      peers.forEach((p) => { try { p.pc.setConfiguration(conf()); } catch (e) { oops(e); } });
    },
    list,
    signal,
    toggle,
    // Bo'shagan o'ringa kelgan yangi odam eshitiladi.
    seats(list) { list.forEach((s, i) => { if (!s) hushed.delete(i); }); },
    hush(seat) { if (!hushed.delete(seat)) hushed.add(seat); peers.forEach(hear); io.change(); },
    silenced() { if (mic) hush(); io.change(); },
    get on() { return entered; },
    get mic() { return mic; },
    get asking() { return asking; },
    hushed: (seat) => hushed.has(seat),
    talks(seat) { if (seat === mySeat) return !!level.on; const p = this.at(seat); return !!p && !!p.talking; },
    at(seat) { for (const p of peers.values()) if (p.seat === seat) return p; return null; },
    debug: () => ({ code, me, entered, mic, peers: [...peers.values()].map((p) => ({ id: p.id, seat: p.seat, mic: p.mic, live: p.live, ways: p.ways.map((w) => [...w]), failed: p.failed, state: p.pc.connectionState, muted: p.audio.muted, talking: !!p.talking, way: p.way && p.way.currentDirection })) }),
  };
})();
