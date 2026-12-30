/* Yandex adapter. Rendering remains in the original app. */
window.KARTAXONA_PLATFORM = "yandex";
window.KARTAXONA_WS = window.KARTAXONA_WS || "wss://kartaxona-server.onrender.com/ws";
window.KXY = (() => {
  let sdk, player, ready = false, running = false, wantsPlay = false, paused = false, cloudReadable = false, conflictToken = null, linked = false, cloudToken = null;
  // A test backend must never replace or restore the live backend's signed identity.
  // Keep the legacy unscoped save intact; it may belong to an earlier local SDK test.
  const cloudKey = "kartaxonaGuestToken_" + encodeURIComponent(window.KARTAXONA_WS);
  const read = key => { try { return localStorage.getItem(key); } catch { return null; } };
  const write = (key, value) => { try { localStorage.setItem(key, value); } catch {} };
  function sync() {
    const next = wantsPlay && !paused && !document.hidden && document.hasFocus();
    if (sdk && next !== running) { running = next; sdk.features.GameplayAPI?.[next ? "start" : "stop"](); }
    window.KXYAudio?.(paused || document.hidden || !document.hasFocus());
  }
  for (const name of ["focus", "blur", "visibilitychange"]) addEventListener(name, sync);
  const api = {
    async init() {
      sdk = await YaGames.init();
      const saved = read("kx.lang");
      if (!['"ru"', '"en"'].includes(saved)) write("kx.lang", JSON.stringify(sdk.environment.i18n.lang === "ru" ? "ru" : "en"));
      sdk.on?.("game_api_pause", () => { paused = true; sync(); });
      sdk.on?.("game_api_resume", () => { paused = false; sync(); });
      try {
        player = await sdk.getPlayer();
        const data = await player.getData([cloudKey]);
        cloudReadable = true;
        const cloud = data[cloudKey];
        cloudToken = cloud || null;
        const local = read("kx.yandex.token");
        if (/^yx1:-[0-9]+:[a-f0-9]{64}$/.test(cloud || "")) {
          if (local && local !== cloud) write("kx.yandex.guestBackup", local);
          write("kx.yandex.token", cloud);
        }
        const force = read("kx.yandex.forceGuest");
        if (force) { write("kx.yandex.token", force); cloudReadable = false; linked = false; }
        else linked = !!player.isAuthorized?.() && /^yx1:-[0-9]+:[a-f0-9]{64}$/.test(cloud || "");
      } catch (error) { console.warn("Cloud save unavailable; local progress retained", error); }
    },
    saveToken(token) {
      write("kx.yandex.token", token);
      if (player && cloudReadable && !conflictToken && token !== cloudToken) player.setData({ [cloudKey]: token }, true).then(() => { cloudToken = token; linked = !!player.isAuthorized?.(); }).catch(error => console.warn("Cloud save unavailable", error));
    },
    linked: () => linked,
    hasBackup: () => !!read("kx.yandex.guestBackup"),
    async authorize() {
      cloudReadable = false;
      if (!player?.isAuthorized?.()) await sdk.auth.openAuthDialog();
      const account = await sdk.getPlayer();
      if (!account.isAuthorized()) throw new Error("Authorization cancelled");
      const data = await account.getData([cloudKey]);
      const cloud = data[cloudKey];
      const local = read("kx.yandex.token");
      player = account;
      if (cloud && cloud !== local) {
        if (!/^yx1:-[0-9]+:[a-f0-9]{64}$/.test(cloud)) throw new Error("Invalid cloud save");
        conflictToken = cloud; cloudReadable = false;
        return { conflict: true };
      }
      if (!local) throw new Error("Guest session not ready");
      if (cloud !== local) await account.setData({ [cloudKey]: local }, true);
      cloudToken = local;
      try { localStorage.removeItem("kx.yandex.forceGuest"); } catch {}
      cloudReadable = true; linked = true;
      return { conflict: false };
    },
    useSaved() {
      if (!conflictToken) return;
      write("kx.yandex.guestBackup", read("kx.yandex.token"));
      try { localStorage.removeItem("kx.yandex.forceGuest"); } catch {}
      write("kx.yandex.token", conflictToken);
      location.reload();
    },
    restoreGuest() {
      const backup = read("kx.yandex.guestBackup");
      if (!backup) return;
      write("kx.yandex.forceGuest", backup);
      location.reload();
    },
    keepGuest() { cloudReadable = false; linked = false; },
    frame(playing, interactive) {
      wantsPlay = playing;
      if (sdk && interactive && !ready) { ready = true; sdk.features.LoadingAPI?.ready(); }
      sync();
    },
  };
  return api;
})();
