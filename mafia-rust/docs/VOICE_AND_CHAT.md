# Ovozli va matnli suhbat

## Ovoz

Xonadagi mavjud tugma modal ochadi. Tinglash va mikrofon alohida boshqariladi. Mikrofon dastlab o‘chiq; getUserMedia faqat tugma bosilganda chaqiriladi. Oyna yopilganda yoki sahifa yashirilganda capture tracklari to‘xtaydi. Qayta ulanish mikrofonni avtomatik qayta yoqmaydi.

HTTPS/localhost va AudioWorklet kerak. Aloqa shu serverning /api/v1/rooms/{code}/voice WebSocket endpointidan o‘tadi. Token URLga yozilmaydi; birinchi xabar bilan yuboriladi. Server sessiya, a’zolik, faol hisob, tiriklik, bosqich, obuna va mute holatini tekshiradi. Boshqa origin rad qilinadi. Lobby/kunduzda tiriklar; tunda faqat Mafia; Bunker ochish/muhokama/ovoz bosqichlarida tiriklar. Yakunda ulanish yopiladi. Audio fayl yoki yozuv saqlanmaydi.

16 kHz mono G.711 mu-law: 1600 byte/100 ms. Gapirilayotgan paytda oqim taxminan 128 kbit/s, bitta yo‘nalishda taxminan 57.6 MB/soat va protokol overhead. Jimlik client VAD bilan yuborilmaydi. Har bir tinglovchiga fan-out trafik qo‘shiladi. Bu Opus emas; bepul server uchun cheksiz sig‘im va’da qilinmaydi. Default 64 ulanish, har xonada bir vaqtda 2 gapiruvchi; ega limitlarni pasaytirishi yoki ovozni o‘chirishi mumkin. Kechikkan frame tashlanadi, navbat cheksiz o‘smaydi.

Frontend: web/voice.js, web/voice-worklet.js. Server: crates/mafia-server/src/voice.rs. Settings/mute: ega/admin voice.manage. Umumiy switch: features.manage → voice.

## Matnli suhbat

/api/v1/rooms/{code}/chat: GET — faqat o‘sha odam auditoriyasiga kirgan oxirgi 50 xabar, POST — tasdiqlangan sessiya va idempotency key. Yuboruvchi/kanaI/auditoriya serverda aniqlanadi. Yangi Mafia a’zosi oldin unga yuborilmagan tungi tarixni olmaydi. HTML matn sifatida escape qilinadi. Default 500 belgi, xabarlar oralig‘i 2 soniya. Ega o‘zgartiradi; chat.manage orqali mute va xabarni yashirish bor. Moderator umumiy ro‘yxatida maxfiy tungi xabarlar ko‘rsatilmaydi. Audio saqlanmaydi, lekin matnli xabarlar SQLda saqlanadi.

## Sinov chegarasi

Codec, haqiqiy lokal WebSocket va SQL privacy/moderatsiya sinovlari o‘tdi. Haqiqiy qurilma/mikrofon, HTTPS Telegram Mini App, Internetdagi sifat va server yuk sinovi hali alohida tekshiriladi. Ovoz ruxsatlari dizayni uchun [Axum WebSocket](https://docs.rs/axum/latest/axum/extract/ws/index.html) va [AudioWorklet](https://developer.mozilla.org/en-US/docs/Web/API/AudioWorkletNode) hujjatlari ko‘rildi.
