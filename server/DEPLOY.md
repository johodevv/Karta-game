# Joylashtirish: Render + Neon + UptimeRobot

Server Docker obrazi sifatida Render’da ishlaydi. Baza Neon’da (PostgreSQL), 5-bosqichdan boshlab ishlatiladi. UptimeRobot `/health` manzilini tekshirib turadi va bepul Render xizmati uxlab qolmaydi.

## Holat (2026-12-21)

| Qism | Holat |
|---|---|
| Render | Ishlayapti: `https://kartaxona-server.onrender.com` (xizmat `kartaxona-server`, Frankfurt, free, Docker). `/health` 200, WebSocket 101 |
| Neon | Loyiha `kartaxona` (`odd-hat-27740973`), Frankfurt, PostgreSQL 17, baza `kartaxona`, rol `kartaxona_app`. Render’da `DATABASE_URL` sifatida saqlangan |
| UptimeRobot | `KartaXona server /health`: har 5 daqiqada `"ok":true` kalit so‘zini tekshiradi, 5 daqiqa ishlamasa egasining pochtasiga xabar |
| Mini App | Server o‘zi beradi: `https://kartaxona-server.onrender.com/` |
| `BOT_TOKEN` | Egasi Render’ga kiritgan. Bot @Kartaxona_bot ishlayapti (webhook, menyu tugmasi) |
| `MINI_APP_NAME` | `play`: taklif havolasi `t.me/Kartaxona_bot/play?startapp=join_KOD` |
| `ADMIN_IDS` | Egasining Telegram raqami. Admin panelni ochish uchun Render’da kerak |
| Tanga daftari | Neon’da. Jadvallar server ishga tushganda migratsiya bilan yaratiladi; `/health` da `"ledger":"postgres"`. Migratsiyalar: tanga daftari, admin panel, liga, turnirlar |
| Redis | Ochilmadi, quyida sababi |

Render GitHub’ga ulangan: `claude/rust-yadro` branchidagi `server/` papkasiga tushgan har bir commit avtomatik deploy qilinadi. PR qo‘shilgach Render’da branch `main` ga almashtiriladi.

## Render: veb-xizmat

| Sozlama | Qiymat |
|---|---|
| Turi | Web Service, runtime `docker` |
| Repo | `johodevv/Karta-game` |
| Branch | `main` (hozircha `claude/rust-yadro`, PR qo‘shilgach `main` ga almashtiriladi) |
| Root Directory | `server` |
| Dockerfile | `./Dockerfile` |
| Health Check Path | `/health` |
| Region | Frankfurt (O‘zbekistonga eng yaqin) |
| Plan | Free |

Muhit o‘zgaruvchilari (Render → xizmat → Environment):

| Nomi | Qiymat | Kim kiritadi |
|---|---|---|
| `BOT_TOKEN` | @BotFather bergan token | Egasi o‘zi, faqat Render sozlamasida |
| `DATABASE_URL` | Neon ulanish satri | Neon’dan, Render sozlamasida |
| `MINI_APP_NAME` | @BotFather `/newapp` dagi qisqa nom | ixtiyoriy, bir bosishda stolga taklif uchun |
| `ADMIN_IDS` | Egalarning Telegram raqamlari, vergul bilan | admin panel uchun |
| `TURN_TIMEOUT_SECS` | `30` | ixtiyoriy |
| `TOUR_JOIN_SECS` | `180` | ixtiyoriy: turnir o‘yiniga kelish vaqti |
| `RUST_LOG` | `info,tower_http=warn` | ixtiyoriy |

`DEV_LOGIN` ishchi serverda **yoqilmaydi**. `PORT` va `RENDER_EXTERNAL_URL` ni Render o‘zi beradi; server ochiq manzilni shundan oladi, `PUBLIC_URL` ni qo‘lda yozish shart emas.

Token haqida:

- Nomi aynan `BOT_TOKEN`, katta harflarda.
- Token chatga, kodga yoki repoga yozilmaydi. Tasodifan ochilib qolsa @BotFather → `/revoke` va yangisini Render’ga qo‘yish kerak.
- Claude Code muhitining «Environment variables» bo‘limi serverga ta’sir qilmaydi: u faqat Claude sessiyasi uchun. Server tokenni Render’dan oladi.

## Telegram bot

1. @BotFather → `/newbot` (bot allaqachon bo‘lsa bu qadam kerak emas). Eski token ochilib qolgan bo‘lsa `/revoke` bilan yangilang.
2. Tokenni Render → `kartaxona-server` → Environment → `BOT_TOKEN` ga qo‘ying va saqlang. Render xizmatni qayta ishga tushiradi.
3. Server o‘zi: webhook’ni `https://kartaxona-server.onrender.com/telegram/webhook` ga o‘rnatadi, `/start` va `/help` buyruqlarini uch tilda yozadi, chat pastiga «KartaXona» Mini App tugmasini qo‘yadi. Qo‘lda `setWebhook` qilish kerak emas.
4. Tekshirish: Render jurnalida `Telegram bot sozlandi` qatori, `https://kartaxona-server.onrender.com/api/config` da bot nomi. Botga `/start` yozing: «🃏 O‘ynash» tugmasi chiqadi.
5. Ixtiyoriy: @BotFather → `/newapp` → botni tanlang, manzil `https://kartaxona-server.onrender.com/`, qisqa nom (masalan `play`). Shu nomni Render’ga `MINI_APP_NAME` qilib qo‘ying. Shunda taklif havolasi `t.me/<bot>/play?startapp=join_KOD` bo‘ladi va do‘st bosishi bilan to‘g‘ri stolga tushadi. Bo‘lmasa havola botga olib boradi va bot «Stolga qo‘shilish» tugmasini yuboradi.

Bot boshqa joyda (masalan polling bilan) ishlab turgan bo‘lsa uni to‘xtating: bitta token bilan webhook va polling birga ishlamaydi.

## Neon: baza

| Sozlama | Qiymat |
|---|---|
| Loyiha | `kartaxona` |
| Region | AWS Frankfurt (`aws-eu-central-1`) |
| Baza | `kartaxona` |
| Ulanish | pooler (`-pooler` li host), `sslmode=require` |

Server tanga daftarini shu bazada yuritadi (`DATABASE_URL`, pooler manzil). Migratsiyalar `crates/server/migrations` da, server ishga tushganda o‘zi bajaradi. Migratsiya sessiya qulfini ishlatadi, shuning uchun u pooler emas, to‘g‘ridan-to‘g‘ri manzil orqali ketadi (`-pooler.` olib tashlanadi). Port jadvallar tayyor bo‘lgandan keyin ochiladi. Baza 20 soniyada javob bermasa server balanslarsiz ochiladi va qayta urinaveradi (balans keyin o‘zi keladi). Migratsiya xato bersa port ochilmaydi: Render eski versiyani qoldiradi.

Jadvallar: `players`, `wallets`, `ledger` (har yozuv noyob kalit bilan, aynan bir marta), `escrows` (muzlatilgan tikishlar). Stollar xotirada; server yangilanganda (SIGTERM) `saved_tables` orqali yangi nusxaga o‘tadi, tikishlar muzlagancha qoladi. Yangi nusxa kutib turmagan bo‘lsa (`table_heirs`) tikishlar darhol qaytadi; server qulab tushgan bo‘lsa keyingi ishga tushishdan 2 daqiqa o‘tib qaytariladi.

Bepul reja chegarasi ([hujjat](https://neon.com/docs/introduction/plans)): loyihaga oyiga 100 CU-soat, ya’ni 0,25 CU bilan 400 soat; tugasa baza keyingi oygacha to‘xtaydi. Baza 5 daqiqa so‘rovsiz qolsa uxlaydi va hisoblanmaydi, shuning uchun server uni bekorga bezovta qilmaydi: fon vazifalari bazaga faqat kerak paytda murojaat qiladi. 2026-12-23 holati: 3,25 kunda 6 CU-soat, oyiga ~56. O‘yinchilar kechayu kunduz kiradigan bo‘lsa oyiga 180 CU-soat kerak bo‘ladi: unda Launch rejasi (ishlatilganiga to‘lanadi, 0,106 $/CU-soat, ko‘pi bilan ~19 $/oy). Sarf Neon konsolidagi Projects sahifasida ko‘rinadi.

Tekshirish: `select sum(balance) from wallets` + muzlatilgan + komissiya = berilgan bonuslar yig‘indisi (`Bank::audit`).

## Redis

Hozir kerak emas. Server bitta nusxada ishlaydi va stol holatini o‘zi xotirada saqlaydi. Redis serverni bir nechta nusxaga ko‘paytirganda (stollarni nusxalar orasida taqsimlash, umumiy tezlik cheklovi) qo‘shiladi. Render’ning bepul Key Value xizmati diskka yozmaydi, shuning uchun tanga kabi muhim ma’lumot baribir PostgreSQL’da turadi.

## UptimeRobot

| Sozlama | Qiymat |
|---|---|
| Turi | HTTP(s), yoki `"ok":true` kalit so‘zi bilan Keyword |
| URL | `https://<xizmat>.onrender.com/health` |
| Interval | 5 daqiqa |

Bepul Render xizmati 15 daqiqa so‘rovsiz qolsa uxlaydi. 5 daqiqalik tekshiruv uni uyg‘oq ushlaydi. Bepul reja oyiga 750 soat beradi, bitta xizmat uchun bu yetadi.

Kuzatuvchi har doim ham qutqarmaydi. 2026-12-24 kuni 00:05 UTC da Render bepul nusxani o‘zi to‘xtatdi ([hujjat](https://render.com/docs/free): bepul xizmat istalgan payt qayta ishga tushirilishi mumkin) va o‘rniga yangisini ko‘tarmadi. UptimeRobot so‘rovlariga `502` va `X-Render-Routing: no-deploy` qaytib turdi, server 04:28 da kelgan oddiy so‘rovdan keyingina yondi: 4 soat 23 daqiqa o‘chiq turgan. Render bu haqda xabar bermagan, sababi aniq emas.

- «DOWN» xati kelsa: `/health` manzilini brauzerda oching, server 20 soniyacha ichida yonadi.
- Avtomatik tiklash: quyidagi «Qo‘riqchi».
- Doimiy yechim: uxlamaydigan pullik reja (eng arzoni oyiga 7 $, 0,5 CPU va 512 MB, [narxlar](https://render.com/pricing)). Sozlamalar va manzil o‘zgarmaydi.

## Qo‘riqchi: server o‘chib qolsa o‘zi yonadi

`main` branchidagi `.github/workflows/qoriqchi.yml` (GitHub Actions) har 5 daqiqada `/health` ni so‘raydi:

1. Javob bersa hech narsa qilmaydi.
2. Bermasa 3 daqiqa oddiy so‘rovlar bilan uyg‘otadi. 2026-12-24 kechasi serverni aynan shunday bitta so‘rov 18 soniyada uyg‘otgan, UptimeRobot so‘rovlari esa 4 soat uyg‘ota olmagan.
3. Uyg‘onmasa Render’ning Deploy Hook havolasiga buyruq beradi: Render ulangan branchning oxirgi kodini qayta yig‘ib joylaydi. 6 soatda 3 muvaffaqiyatsiz urinishdan keyin to‘xtab turadi, bepul yig‘ish daqiqalari tugab qolmasin.

| Sozlama | Qiymat |
|---|---|
| GitHub → Settings → Secrets and variables → Actions | `RENDER_DEPLOY_HOOK` = Render → xizmat → Settings → Deploy → Deploy Hook. Egasi o‘zi qo‘yadi, chatga va kodga yozilmaydi |
| Qo‘lda ishga tushirish | GitHub → Actions → «Server qo'riqchisi» → Run workflow. «Qayta joylansin» belgisi qo‘yilsa server ishlab tursa ham qayta joylanadi (havolani sinash uchun) |

Bilib qo‘yish kerak: GitHub jadvalni aniq daqiqasida ishlatishga kafolat bermaydi, ba’zan kechiktiradi yoki tashlab ketadi; ommaviy repoda 60 kun hech narsa o‘zgarmasa jadvalni o‘chirib qo‘yadi (Actions → Enable workflow), jadval faqat `main` dagi faylda ishlaydi ([hujjat](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#schedule)).

## Cheklovlar

- Yangilanishda o‘yinlar uzilmaydi: ochiq stollar yangi nusxada o‘sha joyidan davom etadi, o‘yinchi bir soniyacha to‘xtashni sezadi xolos (`crates/server/README.md`, «Yangilanishda o‘yinlar uzilmaydi»). Istisno: v=30 dan v=31 ga birinchi o‘tish. v=30 buni bilmaydi, o‘sha paytdagi o‘yinlar to‘xtaydi va tikishlar egalariga qaytadi.
- Orqaga qaytarish (Render → Rollback) ishlaydi. v=30 ga qaytarilsa o‘yinlar to‘xtaydi, tikishlar darhol qaytadi; v=30 yangi jadvallarni tanimaydi va jurnalga «migratsiya bajarilmadi» deb yozib turadi, bu o‘yinga xalaqit bermaydi.
- Bepul Render’da bitta nusxa, 512 MB xotira. Boshlanishiga yetadi.

## Mahalliy tekshiruv

```bash
cd server
docker build -t kartaxona-server .
docker run --rm -p 8080:10000 -e PORT=10000 -e DEV_LOGIN=1 kartaxona-server
curl localhost:8080/health
```
