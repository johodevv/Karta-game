# KartaXona — tasdiqlangan maket implementatsiyasi

Yangilanish: maketga mos rasmli hub va entry-v4, legacy hello o‘chirilishi,4yangi o‘yin uchun ko‘rinadigan Tez kunda/disabled, eski Yandex mijoziga optional module regressiyasi —10/10Node test. Faqat Bura/Durak faol bo‘lgan cheklangan release foydalanuvchi tomonidan so‘raldi. Production hali ushbu qayd yozilgan paytda app62/commit40e55c6; yangi app68git push/deploy kutilmoqda. Rust backend, migratsiya, Dockerfile va gameplay rasmlari o‘zgarmadi.

2027-01-02. Lokal branch: `codex/multigame-ui`. Bu production deploy emas.

Frontend: `server/web/multigame.js`, `multigame.css`, mavjud `app.js`, `screen.js` va `index.html` integratsiyasi. Backend va karta/fon assetlari o‘zgarmadi. Mavjud `table.css` saqlandi; yangi table override faqat `html.port.kx-multi`da. Yandex yangi menyudan ajratilgan.

Ishlaydigan yo‘llar: hub → Bura/Durak → Bot (new setup) / Onlayn (mavjud list + yangi yaratish) / Do‘st (yangi private yoki kod).2/3/4 va Bura4team faqat creationda. Existing join serverdan kelgan parametrlar bilan davom etadi. Orientation birinchi kirishda saqlanadi, sozlamadan o‘zgaradi; native ekran CSS90° bilan soxtalashtirilmaydi. Haqiqiy Android/iPhone klaviaturasi yakuniy qabul sinovidan o‘tmagan.

Shaxmat/Shashka/Billiard/Mafia: menyu/entry mavjud, ularning server adapteri hali ulanmagan. Tugmalar foydalanuvchini mavjud bo‘lmagan o‘yinga kiritmaydi. Rust Mafia alohida loyiha sifatida mavjud; umumiy Karta autentifikatsiyasi va room bridge hali yozilmagan.

Lokal regressiya:

```powershell
node --test server/web/tests/multigame.test.cjs
node --check server/web/app.js
node --check server/web/screen.js
```

6test: orientation/reload/storage denied, barcha1–36karta va tor ekranlarda fan,3locale/availability, portrait/landscape keyboard resize, Telegram orientation lock/unlock. Bu desktop VM emulyatsiyasi; native mobil QA o‘rnini bosmaydi. Asosiy brauzer oqimlari va qolgan tekshiruvlar `docs/UI_QA.md`da.

Joriy UI QA host avval qurilgan lokal Rust executable bilan 127.0.0.1:8098, xotira banki, dev identifikatorlar orqali ochildi. Token/baza/webhook/Renderga ulanish yo‘q. Serverni xotira bankida restart qilish bu fixture progressini yo‘qotadi; productionga taalluqli emas. Yangilangan checkoutning alohida Rust buildi hali tasdiqlanmagan.

Asosiy talablar/qarorlar va qolgan ishlar asosiy Mafia workspace `docs/USER_REQUESTS.md`, `WORK_LOG.md`, `NEXT_STEPS.md`, `IMPLEMENTATION_STATUS.md`da yuritiladi.
