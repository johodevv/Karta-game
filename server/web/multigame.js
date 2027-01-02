// Shared, DOM-independent UI rules. Card game state remains authoritative on the server.
(() => {
  "use strict";
  const games = Object.freeze([
    { id: "bura", symbol: "♠", cards: true }, { id: "durak", symbol: "♥", cards: true },
    { id: "chess", symbol: "♞", cards: false }, { id: "checkers", symbol: "⛀", cards: false },
    { id: "billiards", symbol: "❽", cards: false }, { id: "mafia", symbol: "◈", cards: false },
  ]);
  const strings = {
    uz: { hub: "O‘yinlar", choose: "Bugun nimani o‘ynaymiz?", bura: "Bura", durak: "Durak", chess: "Shaxmat", checkers: "Shashka", billiards: "Billiard", mafia: "Mafia", cardHint: "Onlayn · Bot · Do‘stlar", pending: "Ulanmoqda", pendingInfo: "Bu o‘yin serveri hali ulanmagan. Hozir Bura va Durakni o‘ynashingiz mumkin.", orientation: "Qanday o‘ynaysiz?", orientationHint: "Tanlov saqlanadi. Keyin sozlamalardan o‘zgartirasiz.", portrait: "Tik ekran", landscape: "Yotiq ekran", rotate: "Telefonni aylantiring", rotateHint: "Ekran tanlangan holatga kelganda davom etadi.", create: "Yangi stol yaratish", friendHint: "Yangi stol oching yoki do‘stingiz yuborgan kod bilan kiring.", sound: "Ovoz", chat: "Chat", mic: "Mikrofon", micUnavailable: "Bu stolda ovozli suhbat yoqilmagan.", back: "O‘yinlarga", battle: "Viloyatlar jangi", battleHint: "Hududingiz uchun o‘ynang", friends: "Do‘st bilan", bot: "Bot bilan", online: "Onlayn", hand: "Qo‘lingizdagi kartalar", drag: "Ko‘p kartani surib ko‘ring", entryHint: "O‘yin usulini tanlang", shop: "Do‘kon", league: "Liga", tours: "Turnirlar" },
    ru: { hub: "Игры", choose: "Во что сыграем сегодня?", bura: "Бура", durak: "Дурак", chess: "Шахматы", checkers: "Шашки", billiards: "Бильярд", mafia: "Мафия", cardHint: "Онлайн · Бот · Друзья", pending: "Скоро", pendingInfo: "Сервер этой игры ещё не подключён. Сейчас доступны Бура и Дурак.", orientation: "Как вам удобнее играть?", orientationHint: "Выбор сохранится. Его можно изменить в настройках.", portrait: "Вертикально", landscape: "Горизонтально", rotate: "Поверните телефон", rotateHint: "Игра продолжится в выбранной ориентации.", create: "Создать новый стол", friendHint: "Создайте стол или введите код приглашения друга.", sound: "Звук", chat: "Чат", mic: "Микрофон", micUnavailable: "На этом столе голосовой чат выключен.", back: "К играм", battle: "Битва регионов", battleHint: "Играйте за свой регион", friends: "С другом", bot: "С ботом", online: "Онлайн", hand: "Ваши карты", drag: "Листайте большую руку", entryHint: "Выберите режим игры", shop: "Магазин", league: "Лига", tours: "Турниры" },
    en: { hub: "Games", choose: "What shall we play today?", bura: "Bura", durak: "Durak", chess: "Chess", checkers: "Checkers", billiards: "Billiards", mafia: "Mafia", cardHint: "Online · Bot · Friends", pending: "Coming soon", pendingInfo: "This game server is not connected yet. Bura and Durak are available now.", orientation: "How do you prefer to play?", orientationHint: "Your choice is saved. Change it later in Settings.", portrait: "Portrait", landscape: "Landscape", rotate: "Rotate your phone", rotateHint: "Continue when the screen matches your preference.", create: "Create a new table", friendHint: "Create a table or enter your friend’s invitation code.", sound: "Sound", chat: "Chat", mic: "Microphone", micUnavailable: "Voice chat is not enabled at this table.", back: "All games", battle: "Battle of regions", battleHint: "Play for your region", friends: "With a friend", bot: "With a bot", online: "Online", hand: "Your cards", drag: "Swipe to browse a large hand", entryHint: "Choose a game mode", shop: "Shop", league: "League", tours: "Tournaments" },
  };
  const enabled = () => window.KARTAXONA_PLATFORM !== "yandex";
  Object.assign(strings.uz, { pending: "Tez kunda", pendingInfo: "Bu o‘yin tez kunda ochiladi. Hozir Bura yoki Durakni tanlashingiz mumkin." });
  Object.assign(strings.ru, { pendingInfo: "Эта игра скоро появится. Сейчас можно играть в Буру и Дурака." });
  Object.assign(strings.en, { pendingInfo: "This game is coming soon. You can play Bura or Durak now." });
  Object.assign(strings.uz, { practice: "Bepul mashq", openTables: "Ochiq stollar", privateRoom: "Xususiy xona" });
  Object.assign(strings.ru, { practice: "Бесплатная тренировка", openTables: "Открытые столы", privateRoom: "Приватная комната" });
  Object.assign(strings.en, { practice: "Free practice", openTables: "Open tables", privateRoom: "Private room" });
  const validOrientation = x => x === "portrait" || x === "landscape";
  let orientation = null;
  try { const value = JSON.parse(localStorage.getItem("kx.orientation")); if (validOrientation(value)) orientation = value; } catch { /* private browsing */ }
  function setOrientation(value) {
    if (!validOrientation(value)) return false;
    orientation = value;
    try { localStorage.setItem("kx.orientation", JSON.stringify(value)); } catch { /* still remembered for this session */ }
    return true;
  }
  function handLayout(n, cardWidth, available, portrait) {
    const width = Math.max(cardWidth + 8, available);
    const step = n > 1 ? (portrait ? Math.min(cardWidth * .62, Math.max(27, (width - cardWidth - 8) / (n - 1))) : Math.min(cardWidth * .76, (width - cardWidth - 8) / (n - 1))) : 0;
    const span = cardWidth + Math.max(0, n - 1) * step + 8;
    return { step, span, overflow: Math.max(0, span - width), deg: n > 1 ? Math.min(portrait ? 2 : 4, 22 / n) : 0 };
  }
  const api = { games, enabled, strings, text: (lang, key) => (strings[lang] || strings.en)[key] || strings.en[key] || key,
    orientation: () => orientation, setOrientation, validOrientation, handLayout };
  window.KXMulti = Object.freeze(api);
})();
