# kartaxona-server

O‘yin serveri: Telegram orqali kirish, WebSocket, stollar, navbat taymeri, botlar, qayta ulanish va Telegram bot (webhook). Mini App fayllarini ham shu server beradi (`server/web`, [web/README.md](../../web/README.md)). Qoidalar `kartaxona-core` da, bu yerda faqat stol boshqaruvi.

## Tuzilma

| Fayl | Vazifa |
|---|---|
| `auth.rs` | Telegram `initData` imzosini tekshirish, sinov uchun `dev:` kirishi |
| `protocol.rs` | Mijoz va server xabarlari (JSON) |
| `table.rs` | Bitta stol: o‘rinlar, o‘yin, taymer, bot, ko‘rinish. Tarmoqsiz, to‘liq testlangan |
| `actor.rs` | Har stol alohida tokio vazifasi: buyruqlar navbat bilan bajariladi |
| `registry.rs` | Stol kodlari, ochiq stollar ro‘yxati |
| `handover.rs` | Server yangilanganda ochiq stollarni yangi nusxaga topshirish: o‘yinlar uzilmaydi |
| `ws.rs` | WebSocket ulanishi: kirish, cheklovlar, xabarlarni stolga uzatish |
| `telegram.rs` | Telegram bot: webhook o‘rnatish, buyruqlar menyusi, «O‘ynash» tugmasi, `/start join_KOD` taklifi |
| `bank.rs` | Tanga daftari: hamyon, muzlatilgan tikishlar, bank taqsimoti (Postgres yoki xotira) |
| `admin.rs` | Adminlar, statistika, obuna vazifalari |
| `league.rs` | Elo reyting, ligalar, 28 kunlik mavsumlar va mavsum mukofotlari |
| `tour.rs` | Turnirlar: qavs, sovrin, ro‘yxatdan o‘tish, o‘yin stollari, saqlash va tiklash |
| `hub.rs` | Ulangan o‘yinchilar: stoldan tashqari xabarlar (turnir chaqiruvi) |
| `friends.rs` | Do‘stlar: taklif havolasi va mukofoti, haftalik reyting, o‘zaro hisob, o‘yinchi kartochkasi |
| `social.rs` | Do‘stlar xabarlari: do‘st kirdi, mukofot, stolga chaqirish (ilovada yoki bot orqali), o‘yindan keyingi hisob |
| `config.rs` | Muhit o‘zgaruvchilarini o‘qish |
| `progress.rs`, `quests.rs` | Daraja va tajriba, 30 kunlik kalendar, bezaklar; kundalik vazifalar |
| `webjs.rs` | Telegram’ning `telegram-web-app.js` skripti nusxasi: ilova `telegram.org` ga bog‘liq bo‘lmasin |
| `app.rs`, `main.rs` | HTTP marshrutlar va ishga tushirish |

## Sozlama (muhit o‘zgaruvchilari)

| Nomi | Standart | Ma’nosi |
|---|---|---|
| `PORT` | 8080 | Tinglanadigan port. Render o‘zi beradi |
| `BIND` | 0.0.0.0 | Manzil |
| `BOT_TOKEN` | yo‘q | @BotFather tokeni. Faqat hosting sozlamasida saqlanadi. Yo‘q bo‘lsa Telegram orqali kirish o‘chiq |
| `GEMINI_API` | yo‘q | Faqat sinov uchun: soxta Gemini manzili. Kalitlar bu yerda emas, admin panelda qo‘shiladi |
| `DEV_LOGIN` | o‘chiq | `1` bo‘lsa `dev:7:Ism` bilan kirish mumkin. Faqat mahalliy sinov uchun |
| `TURN_TIMEOUT_SECS` | 30 | Yurish vaqti, 10–120 |
| `TOUR_JOIN_SECS` | 180 | Turnir o‘yiniga kelish vaqti, 5–900. Kelmagan texnik mag‘lub bo‘ladi |
| `MAX_TABLES` | 2000 | Bir vaqtdagi stollar chegarasi |
| `STATIC_DIR` | yo‘q (Docker’da `/app/web`) | Berilsa shu papka `/` da beriladi: Mini App fayllari |
| `PUBLIC_URL` | `RENDER_EXTERNAL_URL` | Serverning ochiq `https://` manzili. Bot webhook va Mini App tugmasi shu manzilga yo‘naltiriladi. Render’da o‘zi topiladi |
| `MINI_APP_NAME` | yo‘q | @BotFather `/newapp` da berilgan qisqa nom. Berilsa taklif havolasi `t.me/<bot>/<nom>?startapp=join_KOD` bo‘ladi va do‘st bir bosishda stolga tushadi |
| `TELEGRAM_API` | `https://api.telegram.org` | Bot API manzili. Faqat testlar uchun almashtiriladi |
| `ADMIN_IDS` | yo‘q | Egalarning Telegram raqamlari, vergul bilan. Ega admin panelni ochadi va boshqa adminlarni qo‘shadi |
| `DATABASE_URL` | yo‘q | PostgreSQL (Neon pooler). Yo‘q bo‘lsa tangalar xotirada va server qayta ishga tushsa yo‘qoladi |
| `RUST_LOG` | `info,tower_http=warn` | Jurnal darajasi |

Token nomi aynan `BOT_TOKEN`, katta harflarda. Bot `BOT_TOKEN` va ochiq manzil ikkalasi bo‘lganda yoqiladi.

### AI raqib kimning tangasiga o‘ynaydi

AI faqat «AI mening nomimdan o‘ynasin»ni yoqqan adminlar nomi, rasmi va **hamyoni** bilan o‘ynaydi («Ism AI», `Seat.ai_payer`). Stolda «AI» so‘zi o‘rnida ismdan keyin kichik robot belgisi turadi, bosilsa «AI raqib» chiqadi: tanga tikkan odam kim bilan o‘ynayotganini biladi. O‘yin boshlanganda tikish adminning hisobidan muzlaydi (`ai_stake`), AI yutsa garov adminga tushadi (`ai_gain`), yutqazsa odamga o‘tadi. Tikish chegarasi yo‘q. Hech bir adminning tangasi yetmasa o‘yin tikishsiz bo‘ladi. Shunday admin chaqirilsa (`call_friend`) va kelmasa, o‘rniga AI o‘tiradi (`stand_in`): ilovada bo‘lsa 10, bo‘lmasa 2 soniyada, do‘stlar stolida ham; admin keyin kirsa o‘z joyini oladi. v=44 gacha boshlangan o‘yinlarda AI tikishini server hisoblab beradi (`house`).

AI kuchi har odamga moslanadi (`skill.rs`, jadval `ai_skill`): 0-100, Bura va Durak uchun alohida. Yangi odam 10 dan boshlaydi (AI oddiy botga teng, ba’zan adashadi), odamlar bilan tajribasi borlar darajasi va reytingiga qarab ko‘pi bilan 70 dan. Odam yutsa +10, yutqazsa −5 (ko‘p kishilik stolda kamroq). Bir nechta odam bo‘lsa eng kuchsiziga moslanadi. Katta tikishda pastlamaydi: 10 ming tangadan 40, 100 mingdan 70, 1 mln dan 100, admin tangasi tavakkal qilinmaydi. Ega admin panelda umumiy kuchni 5 darajada o‘zgartiradi (`Power`, `admin_ai_power`: juda oson, oson, moslashadi, kuchli, eng kuchli): moslangan kuchga −30, −15, 0, +25 qo‘shiladi yoki doim 100, moslashish qadami ham o‘zgaradi (odam 3/4, 3/5, 1/3, 1/5 ulush yutadigan joyda to‘xtaydi). Keyingi o‘yindan ishlaydi. Kuch faqat qancha o‘ylashini o‘zgartiradi (`Effort::of`), raqib kartasi hech qachon ko‘rilmaydi. Ochiq stollar ro‘yxatida (`TableSummary.ai`) va taklifda ham «AI» so‘zi o‘rnida robot belgisi; Telegram xabarida 🤖.

### Admin panel: «Jonli» va «Statistika»

`admin_live` ochiq stollar va ilovadagi odamlarni xotiradan qaytaradi (bazaga so‘rov yo‘q, kartalar ko‘rinmaydi); panel ochiq turganda 4 soniyada yangilanadi. `admin_insight` (`insight.rs`) oxirgi 7 kun, o‘yin turlari, eng faol 10 o‘yinchi va oxirgi 30 o‘yinni bazadan o‘qiydi. Ikkalasi ham faqat adminlarga.

### Xabar yozadigan AI

Egasi admin panelda («Adminlar» → «Xabar yozadigan AI kalitlari») 4 tagacha Google AI Studio kaliti qo‘shadi (`admin_ai_key_add`, `admin_ai_key_remove`). Kalit avval Google’dan tekshiriladi, keyin `ai_keys` jadvalida bot tokeni bilan shifrlangan holda turadi (AES-256-GCM); ilovaga faqat oxirgi 4 belgisi qaytadi. Bot tokeni almashsa kalitlar qaytadan qo‘shiladi. `writer.rs` kuniga bir marta 12 xil taklif matnini uch tilda yozdiradi, o‘yinchi ma’lumoti yuborilmaydi. Raqam, havola, pul yoki sovrin va’dasi bor matn olinmaydi. Kalit rad etilsa keyingisi olinadi, hech biri ishlamasa tayyor matnlar ketadi. Limit loyihaga beriladi: bitta loyihaning bir necha kaliti limitni ko‘paytirmaydi.

## Marshrutlar

| Yo‘l | Vazifa |
|---|---|
| `GET /health` | `{"ok":true,"version":"0.1.0","tables":N}`. UptimeRobot va Render tekshiruvi uchun |
| `GET /ws` | WebSocket |
| `GET /api/config` | `{"bot":"KartaXonaBot","app":null}`: Mini App taklif havolasini yasash uchun. Maxfiy narsa yo‘q. Sahifaning birinchi so‘rovi shu, server u bilan bo‘sh turganda uxlab qolgan bazani uyg‘otadi (`Bank::wake`); `/health` esa uyg‘otmaydi |
| `GET /telegram-web-app.js` | Telegram skriptining o‘zimizdagi nusxasi (6 soatda bir yangilanadi, `ETag`). Nusxa hali olinmagan bo‘lsa `telegram.org` ga yo‘naltiradi (307) |
| `POST /telegram/webhook` | Telegram yangilanishlari. `X-Telegram-Bot-Api-Secret-Token` sarlavhasi tekshiriladi, noto‘g‘ri bo‘lsa 401. Bot o‘chiq bo‘lsa 404 |
| `GET /` | `STATIC_DIR` bo‘lsa Mini App, bo‘lmasa qisqa matn |

Kesh: sahifa (`/`, `*.html`) va API har safar tekshiriladi (`no-cache`), versiyali fayllar (`?v=...`) bir yil keshlanadi (`immutable`), versiyasiz `/assets/` va `/fonts/` bir kun. Shuning uchun fayl mazmuni o‘zgarsa uning `?v=` raqami oshirilishi kerak (`index.html`, `CARD_V`, `ART_V`).

## Telegram bot

Server ishga tushganda (token va ochiq manzil bo‘lsa) Bot API’ga o‘zi sozlaydi, 5 martagacha qayta urinadi:

1. `getMe`: bot nomi (`/api/config` uchun).
2. `setWebhook`: `<PUBLIC_URL>/telegram/webhook`, maxfiy kalit tokendan hosil qilinadi (`sha256("kartaxona-webhook:" + token)` ning boshi), tokenning o‘zi yuborilmaydi.
3. `setMyCommands`: `/start`, `/top`, `/help`, o‘zbek (standart), rus va ingliz tillarida. Guruhlar uchun alohida ro‘yxat (`all_group_chats`): birinchisi `/oyna`.
4. `setChatMenuButton`: chat pastidagi «KartaXona» tugmasi Mini App’ni ochadi.

Shaxsiy chatda bot har xabarga javob beradi. Guruhda (bot qo‘shilgan bo‘lsa) faqat unga qaratilgan xabarga: `/start`, `/play`, `/help` (boshqa botga atalmagan), `@bot` deb chaqirish yoki matnda «kartaxona» so‘zi («start kartaxona bot»). Guruhdagi javob o‘sha xabarga bog‘lanadi, tugma esa havola: `t.me/<bot>/<MINI_APP>` (guruhda `web_app` tugmasi ishlamaydi). Botga guruhdagi oddiy xabarlar kelishi uchun u guruhda admin bo‘lishi yoki BotFather’da Privacy o‘chiq bo‘lishi kerak; buyruq va `@bot` chaqiruvi har holda keladi.

Guruhga yangi odam qo‘shilsa (`new_chat_members`, botlar hisobga olinmaydi) bot uni kutib oladi: o‘yin haqida qisqa tanishtiruv, boshlang‘ich sovg‘a (`WELCOME_BONUS`) va kundalik bonus, ikki tugma: «🃏 O‘ynash» (`t.me/<bot>/<MINI_APP>`) va «📜 Qoidalar» (`t.me/<bot>?start=help`, shaxsiy chatda to‘liq qoidalar). Har yangi kelgan odamga ismi bilan alohida xabar (bir xabarda ko‘pi bilan 10 ta), o‘z `language_code` i tilida. Kutib olish xabari 10 daqiqa turadi: keyingi odam kelganda eskirganlari o‘chiriladi, guruh to‘lib ketmaydi. «X qo‘shildi» va «X chiqib ketdi» xizmat yozuvlari ham o‘chiriladi (ikkalasi ham bot admin bo‘lib, xabar o‘chirish huquqi bo‘lsa).

Kutib olish va xizmat yozuvlarini o‘chirish faqat o‘z guruhimizda (admin panelga birinchi qo‘shilgan guruh). Begona guruhda bot faqat chaqirilganda gapiradi.

#### Guruhda o‘ynash (`grouptable.rs`)

- `/start` javobidagi «➕ Guruhga qo‘shish» (`t.me/<bot>?startgroup=oyna`) botni istalgan guruhga qo‘shadi, bot u yerga bitta salom yozadi.
- Guruhda `/oyna`: o‘yin va odamlar soni (Durak/Bura · 2, 3, 4), keyin tikish (100 dan 50 000 gacha) tugma bilan tanlanadi. Faqat yozgan odam tanlaydi (yashirin admin yozsa istalgan kishi). Ikki daqiqada tanlanmasa so‘rov o‘chadi.
- Tanlov xabarining o‘zi stolga aylanadi va shu bitta xabar yangilanib turadi: kim o‘tirgani, o‘yin ketayotgani, natija («🏆 Ali yutdi, +50 000») va «🔄 Yana o‘ynash». Yangi stol yangi xabar bilan ochiladi, natija joyida qoladi.
- Birinchi 60 soniya faqat shu guruh a’zolari o‘tiradi (`getChatMember`; xato `group_only`). Telegram aniq javob bermasa (bot admin emas) havolani bosgan odam kiritiladi. Keyin stol oddiy onlayn stol: zalda ko‘rinadi, o‘z guruhimizga e’lon chiqadi, AI kelishi mumkin.
- Chegaralar: guruhda bir vaqtda 3 ta stol, bir odamdan bitta kutayotgan stol, bir xil shartli ikkinchi stol ochilmaydi. Tangasi yetmagan odamga bosgan zahoti aytiladi.
- Hali hech kim o‘tirmagan stol 10 daqiqa turadi. Server yangilansa stol xabari bilan birga yangi nusxaga o‘tadi (`GroupLink`, stol yozuvida).

Shaxsiy chatdagi javoblar:

| Xabar | Javob |
|---|---|
| `/start` | Salomlashish va «🃏 O‘ynash» tugmasi (Mini App) |
| `/start join_AB23CD` | «Sizni AB23CD stoliga taklif qilishdi» va «Stolga qo‘shilish» tugmasi. Tugma Mini App’ni `?join=AB23CD` bilan ochadi |
| `/start ref_15`, `/start join_AB23CD_15` | Do‘st havolasi: sovg‘alar aytiladi, tugma manzilida `ref=15` ketadi |
| `/top` (guruhda ham) | Haftaning eng kuchli o‘yinchilari va so‘ragan odamning o‘rni. Guruhda ketma-ket so‘ralsa bir marta javob beradi |
| `/chaqir [matn]` (faqat o‘z guruhimizda: admin panelga birinchi qo‘shilgan guruh) | Ega yoki admin yozsa bot guruhdagilarni beshtadan belgilab chaqiradi, hisobini chaqirganning shaxsiy chatiga yozadi. A’zolar: guruhda ko‘ringanlar, guruh adminlari va o‘yinni ochganlardan guruhda borlari (Telegram botga to‘liq ro‘yxat bermaydi). Bot guruhda admin bo‘lishi kerak |
| `/oyna` (faqat guruhda) | O‘yin va tikishni tanlab stol ochish (yuqorida) |
| `/help` | Qisqa yordam va tugma |
| `/rules`, `/start help` | Bura va Durakning to‘liq qoidalari (Mini App’dagi matn) |
| Boshqa matn | «Tugmani bosing» degan eslatma |

Til Telegram’dagi `language_code` bo‘yicha: `ru` → rus, `uz` yoki noma’lum → o‘zbek, qolgani → ingliz. Xatolar jurnalga tokensiz yoziladi.

Telegram ba’zan javob bermay osilib qoladi, odam esa kutmasligi kerak:

- Odam javobini kutib turgan savollar (`getChatMember`, `getChat`) 2,5 soniyada javob bermasa yangi ulanish bilan qayta so‘raladi (`ask`). Taklif xabarining rasmlisi 3,2 soniyada chiqmasa rasmsizi tayyorlanadi, ikkalasi ilova kutadigan 5 soniyaga sig‘adi.
- Xabar yuborish faqat Telegram’ga umuman yetib bormagan bo‘lsa takrorlanadi (`call`), aks holda odamga ikki marta borib qolardi.
- Do‘stlar xabarlari va mukofot xabari fonda ketadi, chaqirish va ulashish ham alohida bajariladi (`aside`): shu paytda o‘yinchining yurishi, stoldan chiqishi yoki kirishi kutib turmaydi.

Bot xabarlaridagi o‘yinchi ismi `plain_name` dan o‘tadi: `@nom`, sayt manzili yoki `#teg` ko‘rinishidagi ismlar bosiladigan reklama havolasiga aylanmaydi.

## Protokol

Har xabar bitta JSON obyekt, `type` maydoni bilan. Xabar 16 KB dan oshmaydi.

### Kirish

Ulangandan keyin 10 soniya ichida birinchi xabar:

```json
{"type":"hello","init_data":"<Telegram.WebApp.initData>"}
```

Server imzoni bot tokeni bilan tekshiradi: `secret = HMAC_SHA256("WebAppData", token)`, `hash = HMAC_SHA256(secret, tartiblangan "kalit=qiymat" qatorlari)`. `auth_date` 24 soatdan eski yoki 60 soniyadan ko‘proq kelajakda bo‘lsa rad etiladi. Takroriy maydon, 8 KB dan uzun ma’lumot va 40 dan ortiq maydon rad etiladi. Javob:

```json
{"type":"welcome","player":{"id":15,"name":"Ali"},"invite":"AB23CD"}
```

`invite` — Mini App havolasidagi `startapp=join_AB23CD` dan olingan kod, bo‘lmasa `null`.

`hello` da ixtiyoriy `start` ham bor: bot tugmasi bilan ochilganda Telegram `start_param` bermaydi, shuning uchun mijoz sahifa manzilidagi `ref` ni `ref_15` ko‘rinishida shu yerda yuboradi.

### Do‘st taklifi

- Havola: `ref_<raqam>`, `join_<kod>_<raqam>` yoki `tour_<id>_<raqam>`. Taklif faqat hali bironta o‘yin tugatmagan odam uchun va bir marta yoziladi.
- Mukofot havola bosilganda emas, do‘st 3 ta o‘yinni **oxirigacha o‘zi** o‘ynagach beriladi (chiqib ketgan yoki o‘rnini bot boshqargan o‘yin sanalmaydi): ikkalasiga 3 000 tangadan, taklif qilganga 3, 5, 10 va 20 do‘st uchun qo‘shimcha (5 va 20 da sotilmaydigan bezak). Daftarda `friend` turi, kalitlar `ref:<do‘st>`, `refnew:<do‘st>`, `refstep:<men>:<n>` — ikki marta berilmaydi.
- Haftalik reyting: odamlar bilan o‘yinda g‘alaba 3, mag‘lubiyat 1, botni yutish 1 ochko. Hafta dushanba 00:00 (Toshkent) da yangilanadi, tanga berilmaydi.

### Mijoz → server

| `type` | Maydonlar | Ma’nosi |
|---|---|---|
| `create_table` | `game`: `bura`/`durak`, `players` 2–4, `mode`: `bot`/`friends`/`public`, `penalty_limit` 6/8/12, `closed_discards`, `passing`, `stake`: 100/500/1 000/5 000/10 000/50 000/100 000/500 000/1 mln/5 mln/10 mln/50 mln/100 mln | Stol ochish. Ochgan o‘yinchi darhol o‘tiradi. Bot stolida tikish yo‘q (tekin mashq); onlayn stol (`friends`, `public`) faqat tikish bilan ochiladi |
| `claim_daily` | — | 30 kunlik kalendar: navbatdagi kun mukofoti (Toshkent kuni bo‘yicha bir marta, 00:00 da yangilanadi). Kun o‘tkazib yuborilsa hisob to‘xtab turadi, 30-kuni `back:tun` bezagi ham beriladi. `wallet` qaytadi (`daily_day`, `calendar`) |
| `shop` | — | Bezaklar ro‘yxati (`items`: `id`, `kind`, `price`, `owned`) va `profile` (`xp`, `level`, `level_xp`, `next_xp`, `table`, `back`) |
| `buy` | `item` | Bezak sotib olish (bir marta yechiladi). `balance` va yangi `shop` qaytadi |
| `equip` | `item` | O‘yinchida bor bezakni tanlash. `profile` qaytadi |
| `chat` | `code`, `text` | Stoldagi chat: `p:0`–`p:7` tayyor iboralar, `t:<narsa>:<o‘rin>` raqibga otiladigan narsa (`tomato`, `egg`, `rose`, `kiss`, `tea`, `crown`), smaylik yoki 100 belgigacha matn. Soniyasiga bitta, so‘kinishlar yulduzcha. Stolga `chat` (`code`, `seat`, `name`, `text`) |
| `admin_chat_ban` | `player`, `banned` | Admin: chat taqiqi |
| `wallet` | — | Hamyonni qayta so‘rash |
| `history` | — | Oxirgi 30 ta yozuv |
| `tasks` | — | Obuna vazifalari (faol kanal va guruhlar) va bugungi kundalik vazifalar |
| `icon_added` | — | O‘yin belgisi telefon ekraniga qo‘yildi: 1 000 tanga, faqat bir marta (`task_done`, `id` 0) |
| `claim_quest` | `id` | Bajarilgan kundalik vazifa mukofotini olish (kuniga bir marta). Bajarilmagan bo‘lsa faqat `tasks` qaytadi |
| `check_task` | `id` | Obunani Telegram orqali tekshirish; a’zo bo‘lsa mukofot bir marta |
| `admin` | — | Admin panel: statistika, adminlar, kanallar (faqat admin) |
| `admin_find` | `query` | O‘yinchi qidirish: ID, `@username` yoki ism |
| `admin_add`, `admin_remove` | `player` | Admin qo‘shish/olib tashlash (faqat ega) |
| `admin_gift` | `player`, `amount`, `nonce` | Faqat ega: tanlangan o‘yinchiga tanga berish (1 dan 1 000 000 000 gacha). Daftarda `gift` turi, kalit `gift:<ega>:<nonce>` — bir bosish ikki marta berilmaydi. O‘yinchi avval botni ochgan bo‘lishi kerak. Javob `gifted`, o‘yinchiga `balance` |
| `admin_add_channel` | `chat`, `reward` | Kanal yoki guruh qo‘shish (`@nom`, `t.me/nom`, `-100…`). Bot kanalda admin, guruhda a’zo bo‘lishi kerak |
| `admin_set_channel` | `id`, `active`, `reward`, `required`? | Kanalni yoqish/o‘chirish, mukofotni o‘zgartirish, majburiy qilish (`required` berilmasa o‘zgarmaydi) |
| `league` | `game` | Mavsum reytingi: o‘z o‘rni va eng yaxshi 50 |
| `tours` | — | Turnirlar: rasmiylar va o‘zingiz qatnashgan yoki ochganlar |
| `tour` | `id` | Bitta turnir (taklif havolasidagi ID bilan ham) |
| `create_tour` | `game`, `size` 4/8/16/32, `fee` 0/100/500/1000/5000, `delay_min` 5/15/30/60/180/720, `name`, `official`, `bonus` | Turnir ochish. Yopiq turnirni ochgan o‘zi birinchi qatnashchi (badal muzlatiladi). `official` va `bonus` (≤1 000 000) faqat admin |
| `join_tour`, `leave_tour` | `id` | Ro‘yxatga yozilish (badal muzlatiladi) yoki chiqish (qaytadi). Faqat boshlanguncha |
| `start_tour`, `cancel_tour` | `id` | Ochgan yoki admin: kutmasdan boshlash (kamida 2 kishi) yoki bekor qilish (badallar qaytadi) |
| `join_table` | `code` | Kod bilan kirish yoki o‘z o‘rniga qaytish |
| `open_tables` | — | `public` stollar ro‘yxati |
| `share_invite` | `title`, `text`, `button`, `code` yoki `tour` (ikkalasi ham bo‘lmasa `ref_<men>` havolasi), `pic`: `invite`/`win` | Tugmali taklif xabarini tayyorlash (`savePreparedInlineMessage`). `pic` bo‘lsa rasmli xabar (`assets/share/<nom>.jpg`), Telegram qabul qilmasa oddiysi. Tugma havolasiga taklif qilgan raqami qo‘shiladi. Javob `share_ready` |
| `friends` | — | Do‘stlar ekrani: taklif qilinganlar, bosqich mukofotlari, haftalik reyting va o‘zaro hisob |
| `call_friend` | `player`, `code` | Do‘stni o‘zim o‘tirgan, hali boshlanmagan stolga chaqirish. Javob `called`: `online`, `telegram` yoki `no`. Ilovadagi do‘stga 20 soniyada, bot orqali 3 daqiqada bir marta |
| `set_calls` | `on` | Do‘stlar meni o‘yinga chaqira oladimi |
| `card` | `code`, `seat` | Stoldagi raqib kartochkasi: daraja, o‘yinlar, liga, o‘zaro hisob |
| `me` | `game` | O‘z kartochkam: javob `card`, `code` bo‘sh |
| `action` | `code`, `rev`, `req`, `move` | Yurish |
| `ready` | `code` | O‘yin tugagach «yana o‘ynaymiz» |
| `leave` | `code` | Stoldan chiqish. Qayta ulangandan keyin stolga qaytmasdan ham ishlaydi; stol yo‘q bo‘lsa ham javob `left` |
| `ping` | — | `pong` qaytadi |

`move` ko‘rinishi:

```json
{"game":"bura","cards":["AS","10S"]}
{"game":"durak","action":{"attack":["8H"]}}
{"game":"durak","action":{"beat":{"attack":"8H","with":"10H"}}}
{"game":"durak","action":{"transfer":["8C"]}}
{"game":"durak","action":"take"}
{"game":"durak","action":"done"}
```

- `rev` — mijoz ko‘rgan holat raqami. Mos kelmasa `stale` xatosi va yangi holat keladi.
- `req` — mijoz har yurishda oshiradigan raqam. Oldingisidan katta bo‘lmasa `duplicate` qaytadi va yurish ikkinchi marta bajarilmaydi. Qabul qilingan oxirgi raqam holatda `your_req` bo‘lib keladi.

### Server → mijoz

| `type` | Ma’nosi |
|---|---|
| `welcome` | Kirish muvaffaqiyatli. `wallet`: `balance`, `daily_amount`, `daily_ready`, `daily_in_s` (daftar ishlamasa `null`). `new`: birinchi kirish. `ref`: do‘st taklifi va mukofotgacha qolgan o‘yinlar (`from`, `games`, `goal`, `reward`). `web`: serverdagi Mini App versiyasi (`index.html` dagi `app.js?v=`); eski sahifa ochiq qolgan bo‘lsa mijoz bir marta o‘zi yangilanadi |
| `friends` | `invited`, `pending`, `steps`, `list` (haftalik ochko bo‘yicha, o‘zim ham: `me`), `week_left_s`, `calls` |
| `friend_joined` | Havolam bilan yangi o‘yinchi kirdi: `who`, `goal`, `reward` |
| `ref_progress` | Taklif qilingan o‘yinchiga: `games`/`goal`; mukofot berilganda `balance` |
| `friend_reward` | Taklif qilganga mukofot: `who`, `reward`, `count`, `steps` (ochilgan bosqichlar), `balance` |
| `friend_call` | Do‘st meni stoliga chaqiryapti: `from`, `code`, `game`, `players`, `stake` |
| `called` | `call_friend` javobi: `player`, `how` |
| `card` | O‘yinchi kartochkasi: `seat`, `name`, `photo`, `level`, `games`, `wins`, `best`, `league`, `rating`, `score` |
| `game_done` | O‘yin tugadi: `games`, `wins`, `streak`, `best`, `points` (haftalik ochko), ikki do‘st o‘yinida `score` |
| `wallet` | Hamyon; kunlik sovg‘a berilgan bo‘lsa `gift` |
| `tasks` | `tasks`: `id`, `kind`, `title`, `link`, `reward`, `done`; `quests`: `id`, `goal`, `progress`, `reward`, `claimed`; `quests_reset_s`; `icon`: `reward`, `done` |
| `quest_done` | `id`, `reward`, `balance` |
| `quest_ready` | `ready` (olinmagan mukofotlar soni), `new` (shu o‘yin bilan bajarilganlar). Kirishda (agar bor bo‘lsa) va o‘yin tugaganda |
| `task_done` | `id`, `reward`, `balance` |
| `must_join` | `channels` (vazifa ko‘rinishida) | O‘ynash uchun avval shu majburiy kanal/guruhlarga qo‘shilish kerak; ketidan `not_member` xatosi |
| `admin` | `role` (`owner`/`admin`), `stats`, `admins`, `channels` |
| `players` | Qidiruv natijasi |
| `balance` | Stolda balans o‘zgardi: tikish muzlatildi, qaytdi yoki yutuq tushdi |
| `history` | `entries`: `kind` (`welcome`, `daily`, `stake`, `refund`, `win`, `prize`, `season`, `level`, `quest`, `task`, `icon`, `friend`, `gift`, `shop`), `amount`, `balance`, `table`, `at` |
| `league` | `game`, `season`, `ends_in_s`, `leagues`, `me`, `top` |
| `rating` | O‘yin tugagach `xp` (`gain`: `gained`, `profile`, yangi darajada `level_up` va `balance`). Tikishli o‘yindan keyin reyting o‘zgarishi: `change` (`old`, `new`, `league`) |
| `tours` | `tours`: turnirlar ro‘yxati |
| `tour` | `tour`: turnir holati. Qatnashchilarga har o‘zgarishda o‘zi keladi |
| `tour_match` | Navbatdagi turnir o‘yiningiz tayyor: `tour`, `name`, `round`, `rounds`, `code` (stol), `opponent`, `join_in_s` |
| `state` | Stol holati (`table`), har o‘zgarishda |
| `tables` | Ochiq stollar (`host`, `photo`, `seated`…) va hozir ilovadagi odamlar soni `online` |
| `share_ready` | `id` | Tayyor taklif xabari, Mini App uni `Telegram.WebApp.shareMessage(id)` bilan yuboradi. `null` bo‘lsa oddiy ulashish havolasi ishlatiladi |
| `error` | `code`, `message`, ba’zan `req` |
| `left` | Stoldan chiqdingiz yoki stol yopildi |
| `pong` | `ping` javobi |

Xato kodlari: `auth`, `not_found`, `full`, `started`, `not_seated`, `stale`, `duplicate`, `illegal`, `bad_request`, `limit`, `bot_table`, `not_finished`, `unavailable`, `funds` (tanga yetmaydi), `forbidden` (admin emas), `not_member` (obuna topilmadi). `welcome` da adminlar uchun `admin`: `owner` yoki `admin`.

`welcome` da taklif havolasidan `tour` (`startapp=tour_ID`) ham keladi.

Stol holatida `stake` va tugagan o‘yinda `result`: har o‘rin uchun sof o‘zgarish (masalan `[450, -500]`), tikmaganlar `null`.

### Stol holati

```json
{
  "code": "AB23CD", "game": "bura", "players": 2, "mode": "friends",
  "penalty_limit": 12, "closed_discards": false, "passing": false,
  "stage": "playing", "rev": 17,
  "seats": [{"name":"Ali","bot":false,"autopilot":false,"connected":true,"ready":false}, null],
  "you": 0, "your_req": 4, "pending": [1], "deadline_ms": 27400,
  "play": {"game":"bura", "...": "..."}
}
```

- `stage`: `waiting`, `playing`, `finished`.
- `pending` — kimning yurishi kutilmoqda, `deadline_ms` — unga qolgan vaqt.
- `start_in_ms` — onlayn stol to‘ldi, o‘yin shuncha millisekunddan keyin boshlanadi (5 s sanoq). Shu orada kimdir chiqsa maydon yo‘qoladi va stol yana o‘yinchi kutadi.
- `game` — o‘yin turi (sozlama), `play` — o‘yin holati. Ular alohida kalitlar: avval ikkalasi `game` deb chiqib, JSON’da bitta kalit ikki marta takrorlanardi.
- `play` Bura uchun: `deal_no`, `penalties`, `draw_debt`, `out` (seriyadan chiqqanlar), `deal` (o‘z qo‘li, boshqalarning karta soni, kozir, dasta, joriy yurish `trick`, oxirgi olingan yurish `last_trick`), `last_deal` (oxirgi tarqatish ochkolari va jarimalari), `standings` (tugaganda). Barcha o‘rin raqamlari stol o‘rinlari.
- `play` Durak uchun: `view` (o‘z qo‘li, stol juftliklari, hujumchi, himoyachi, chegara, `taking`, `done`, `out`, `loser`).
- Boshqa o‘yinchining qo‘li hech qachon yuborilmaydi. Yopiq tashlashda yutmagan kartalar ham yashiriladi.

## Stol qoidalari

| Holat | Server nima qiladi |
|---|---|
| Stol to‘ldi | Onlayn stolda 5 soniyalik sanoq (`Timing::start_countdown`), bot stolida darhol boshlanadi |
| Bot stoli | Qolgan o‘rinlar botlar bilan to‘ladi, boshqa odam kira olmaydi |
| Yurish vaqti tugadi | Server xavfsiz yurish qiladi: Bura’da eng arzon kartalar, Durak’da himoyachi oladi, hujumchilar «tamom» deydi |
| Ketma-ket 2 marta vaqt tugadi | O‘rinni bot boshqaradi (`autopilot`). O‘yinchi yurishi yoki qaytib kirishi bilan o‘chadi |
| Ulanish uzildi | O‘rin saqlanadi, `connected: false`. `join_table` bilan qaytiladi |
| O‘yin paytida `leave` | O‘rin botga o‘tadi. Kutish paytida o‘rin bo‘shaydi |
| O‘yin tugadi | Hamma qolganlar `ready` bossa yangi o‘yin. Chiqib ketganlar o‘rni bo‘shaydi, bot stolida yangi bot keladi |
| Stolda odam qolmadi yoki 10 daqiqa hech kim ulanmadi | Stol yopiladi |
| Kutish xonasida o‘yinchining ulanishi uzildi (ilovani yopdi) | Stol darhol ochiq ro‘yxatdan yashiriladi (hech kim ulanmagan bo‘lsa). 2 daqiqada qaytsa o‘rni saqlanadi; qaytmasa o‘rnidan chiqariladi va tikishi qaytadi (`Timing::wait_grace`). Odam qolmasa stol yopiladi. Ochgan odam ketsa ro‘yxatda qolgan birinchi odam nomi ko‘rinadi |

Pauzalar (`Timing`, mijozdagi `web/flow.js` bilan bir xil bo‘lishi shart): bot yurishidan oldin 0,9–1,6 s; Bura’da qo‘l yopilgach 2,7 s (karta tushadi, kim nima bilan kesgani ko‘rinadi, g‘olib yig‘adi) va dastadan har karta uchun 0,14 s; tarqatishlar orasida 2,9 s; Durak’da raund tugagach 0,95 s va dastadan to‘ldirish.

## Tanga daftari (`src/bank.rs`)

- Birinchi kirishda 5000 tanga (kalit `welcome:<id>`), kunlik sovg‘a 500 (`daily:<id>:<kun>`).
- Tikish o‘yinchi stolga o‘tirganda (yoki «yana o‘ynaymiz» bosganda) muzlatiladi. O‘yin boshlanmasdan yoki tugagach chiqsa qaytadi. O‘yin paytida chiqqan yoki uzilib qaytmagan yutqazadi.
- G‘olib bankni oladi, 5% komissiya. Bir nechta g‘olib teng bo‘ladi; komissiya pastga yaxlitlanadi, bo‘linmagan qoldiq komissiyaga. Durak: «durak» bo‘lmaganlar bo‘lishadi, durang bo‘lsa hamma tikishi qaytadi. Bura: 1-o‘rin. Chiqib ketganlar o‘rniga keyingi o‘rin oladi.
- Har yozuv noyob kalit bilan: takroriy so‘rov ikki marta yozilmaydi. Taqsimot `select … for update` bilan, ikki marta bajarilmaydi.
- Stol yopilsa uning muzlatilgan tikishlari qaytadi. O‘chayotgan server yangi tikish qabul qilmaydi; stollarini yangi nusxaga topshirsa tikishlar muzlagancha o‘tadi, topshiradigan nusxa bo‘lmasa egalariga qaytadi (pastda).
- Kirish paytida baza javob bermasa `welcome.wallet` `null` bo‘ladi, balans tayyor bo‘lishi bilan `wallet` xabari o‘zi keladi.
- Tangalar pulga yoki Stars’ga almashtirilmaydi (TZ K16, K19).
- Baza o‘zgarishlari (`migrations/`) faqat qo‘shadi, eskisini o‘chirmaydi. Server o‘zi bilmagan yangi migratsiyani ko‘rsa ham ishlaydi (`migrator`), shuning uchun yangi versiyadan oldingisiga qaytish mumkin. 2026-12-23 da ikkala yo‘nalish sinab ko‘rildi: v30 → yangi va yangi → v30 → yangi, o‘yin o‘rtasida, tangalar yig‘indisi mos keldi.

## Kundalik vazifalar (`src/quests.rs`)

- Har kuni Toshkent vaqti bilan 00:00 da yangidan boshlanadi (kunlik sovg‘a ham shu vaqtda).
- O‘yin tugaganda har bir odam uchun hisob oshadi (`quest_days` jadvali): o‘yinlar, g‘alabalar, Burada va Durakda g‘alaba, odamlar bilan o‘yin. Bot bilan o‘yin ham sanaladi: mukofot kuniga bir marta, shuning uchun cheklangan.
- Vazifalar (sinov uchun, egasi bilan kelishiladi): 3 ta o‘yin — 300; 3 ta g‘alaba — 1 000; Burada g‘alaba — 300; Durakda g‘alaba — 300; odamlar bilan bitta o‘yin — 500; hammasini bajarish — 1 000. Kuniga jami 3 400.
- Mukofotni o‘yinchi «Olish» bilan oladi: `quest` yozuvi, kalit `quest:<o‘yinchi>:<kun>:<vazifa>`.

## Admin panel (`src/admin.rs`)

- Egalar `ADMIN_IDS` dan; ular adminlarni qo‘shadi va olib tashlaydi (`admins` jadvali). Egani panel orqali o‘chirib bo‘lmaydi.
- Statistika: o‘yinchilar (jami, yangi, faol), o‘yinlar (`games` jadvali, har tugagan o‘yin), tangalar (hamyonlarda, muzlatilgan, komissiya, berilgan bonuslar), obunalar, hozir onlayn va ochiq stollar.
- Kanal va guruhlar (`channels`): admin manzil va mukofotni kiritadi, server `getChat` va `getChatMember` bilan tekshiradi. O‘yinchi «Tekshirish» bosganda bot uning a’zoligini tekshiradi; mukofot daftarga `task:<kanal>:<o‘yinchi>` kaliti bilan bir marta yoziladi. Admin kanalni «Majburiy» qilsa (`channels.required`), o‘yinchi stol ochish, bo‘sh stolga o‘tirish va turnirga yozilishdan oldin unga a’zo bo‘lishi kerak (`must_join`). A’zolik kirishda oldindan tekshirib qo‘yiladi (`missing_channels`), shuning uchun stol ochilganda Telegram kutilmaydi. Tasdig‘i 15 daqiqa eslab qolinadi; Telegram xato bersa o‘yinchi to‘xtatilmaydi va bir daqiqadan keyin qayta tekshiriladi; egalar (`ADMIN_IDS`) va boshlangan o‘yinga qaytish tekshirilmaydi.

## Liga (`src/league.rs`)

- Reytingga faqat odamlar bilan tikishli o‘yinlar kiradi (bot va tekin o‘yin kirmaydi). Bura va Durak alohida.
- Elo, K=32, boshlanishi 1000. Ko‘p kishilik o‘yinda har g‘olib har mag‘lubga qarshi, o‘rtachasi olinadi.
- Bir juftlik kuniga 5 o‘yingacha hisoblanadi (o‘zaro reyting oshirishga qarshi).
- Ligalar: Bronza <1100, Kumush <1200, Oltin <1300, Platina <1400, Olmos <1550, Usta 1550+.
- Mavsum 28 kun (birinchisi 2026-12-21 dushanba, UTC). Oxirida kamida 5 o‘yin o‘ynaganlarga liga mukofoti: 0 / 1000 / 2500 / 5000 / 10000 / 20000, eng yaxshi uchtalikka yana 10000 / 5000 / 2500. Mukofot kaliti `season:<mavsum>:<o‘yin>:<o‘yinchi>`, bir marta.
- Keyingi mavsum `1000 + (reyting − 1000) / 2` dan boshlanadi. Oxirgi 3 mavsum server ishga tushganda va mavsum almashganda yopiladi (`season_worker`), oradagi vaqtda baza bezovta qilinmaydi.

## Turnirlar (`src/tour.rs`)

- Olimpiya tizimi: yutqazgan chiqadi. 4/8/16/32 o‘rin, Bura (2 kishi, 6 jarima ochko) yoki Durak (2 kishi, o‘tkazishsiz).
- Istalgan o‘yinchi yopiq turnir ochadi (bir vaqtda 2 tagacha) va `startapp=tour_ID` havolasi bilan chaqiradi. Admin rasmiy turnir ochadi: hammaga ko‘rinadi, chempionga qo‘shimcha sovrin qo‘yish mumkin (daftarda `prize`, kalit `prize:<id>`).
- Badal ro‘yxatga yozilganda muzlatiladi (`escrows`, `table_uid = tour:<id>`). Chiqsa yoki turnir bekor qilinsa qaytadi. Bu badallar server qayta ishga tushganda qaytarilmaydi: ular turnir bilan qoladi.
- Boshlanish vaqti kelganda yoki o‘rinlar to‘lganda boshlanadi; 2 kishidan kam bo‘lsa bekor qilinadi. Juftliklar tasodifiy; o‘rin soni ikkining darajasigacha to‘ldiriladi, bo‘sh o‘ringa tushgan keyingi bosqichga o‘tadi.
- Har juftlikka alohida stol ochiladi, unga faqat o‘sha ikkisi o‘tira oladi. O‘yinchiga ilovada `tour_match`, ilova yopiq bo‘lsa Telegram xabari (o‘ynash tugmasi bilan) boradi. `TOUR_JOIN_SECS` ichida kelmagan texnik mag‘lub; ikkalasi ham kelmasa birinchi o‘yinchi o‘tadi. Durang bo‘lsa o‘yin qayta o‘ynaladi, 3 marta durangdan keyin birinchi o‘yinchi o‘tadi. Turnir stolida «yana o‘ynash» yo‘q.
- Sovrin: badallar banki minus 5% komissiya. 2 kishi: hammasi g‘olibga. 4 o‘rin: 70/30. 8 va undan ko‘p: 50/25/12,5/12,5 (yarim finalda yutqazganlar). Yaxlitlash qoldig‘i chempionga.
- Holat `tournaments` jadvalida JSON. Server qayta ishga tushsa davom etayotgan turnirlar tiklanadi, uzilgan o‘yinlar qaytadan ochiladi.

## Cheklovlar

- Bitta ulanish bir vaqtda 4 tagacha stolda.
- O‘rtacha 10 xabar/soniya, 30 tagacha portlash. Ko‘p oshirilsa ulanish uziladi.
- Server har 25 soniyada ping yuboradi. 75 soniya hech narsa kelmasa ulanish yopiladi.
- Mijoz xabarlarni o‘qimay qolsa (navbat 256 dan oshsa) ulanish yopiladi. Mijoz qayta ulanib to‘liq holatni oladi.

## Yangilanishda o‘yinlar uzilmaydi (`src/handover.rs`)

Render avval yangi nusxani ishga tushiradi, keyin eskisiga SIGTERM yuboradi.

1. Yangi nusxa portni jadvallar tayyor bo‘lgandan keyin ochadi va stollarni kutayotganini yozib qo‘yadi (`table_heirs`, 3 daqiqa). Jadvallarini yangilay olmagan nusxa umuman ochilmaydi: Render eskisini qoldiradi. Baza o‘chiq bo‘lsa 20 soniyadan keyin balanslarsiz ochiladi.
2. SIGTERM olgan nusxa yangi xabarlarni bajarmaydi, hamma stolni to‘liq holati bilan (qo‘llar, dasta, jarimalar, o‘rinlar, natija) `saved_tables` ga yozadi va o‘chadi. Tikishlar muzlagancha qoladi.
3. Yangi nusxa stollarni har soniyada yig‘ib oladi; o‘yinchi ulangan zahoti so‘ralsa o‘sha stol darhol olinadi (`Registry::find`). Har stol faqat bir marta beriladi, tikishlari shu so‘rovning o‘zida yangi nusxaga o‘tadi. Taymerlar boshidan sanaladi, 8 soniyagacha (`Timing::return_time`) hech kim «uzilgan» deb ko‘rsatilmaydi.
4. Mijoz bir soniyacha uzilishni ko‘rsatmaydi va yo‘lda qolgan yurishni qayta yuboradi.

Kutib turgan nusxa bo‘lmasa (server shunchaki to‘xtadi yoki v=30 ga qaytarildi) faqat tikishsiz bot o‘yinlari yoziladi, tikishlar darhol egalariga qaytadi. 15 daqiqadan eski, notanish ko‘rinishdagi yoki tikishi qaytarib bo‘lingan stol davom ettirilmaydi. Turnir o‘yinlari yozilmaydi: ularni turnir xizmati qayta ochadi.

Stol holatiga maydon qo‘shilsa `#[serde(default)]` kerak, maydon ma’nosi o‘zgarsa `SAVE_FORMAT` oshiriladi. `tests/data/stol-*.json` namunalari buni tekshirib turadi.

## Hozircha yo‘q

- Stars bilan turnir chiptasi (10-bosqich).
- Server qulasa (SIGTERM’siz o‘chsa) ochiq stollar yo‘qoladi, muzlatilgan tikishlar qaytariladi.
- Kuzatuvchi rejimi.

## Ishga tushirish va test

```bash
cd server
DEV_LOGIN=1 cargo run -p kartaxona-server
# boshqa oynada
curl localhost:8080/health
cargo test
```

Testlar:

- `src/table.rs` — stol to‘lishi, chiqish, eskirgan va takroriy yurish, yashirin qo‘llar, 72 ta to‘liq o‘yin (Bura va Durak, 2–4 kishi), taymer va avtopilot, qayta o‘yin, seriyadan chiqqan o‘yinchi ko‘rinishi.
- `src/table.rs` (yangilanish) — har yurishdan keyin stol «boshqa serverda» davom ettiriladi: qo‘llar, dasta, navbat va ko‘rinish o‘zgarmaydi (Bura va Durak, 2–4 kishi, juftlik, bot, kutish xonasi). Eski ko‘rinishda saqlangan stollar o‘qiladi.
- `tests/ws.rs` (yangilanish) — ikki server nusxasi: tikishli o‘yin, kutish xonasi, bot o‘yini, yo‘lda qolgan yurish, natija va revansh; topshiradigan nusxa yo‘q holat; PostgreSQL’da har sinov alohida sxemada.
- `src/auth.rs` — imzo, eskirgan va soxta ma’lumot, takroriy maydon, `dev:` faqat yoqilganda.
- `tests/ws.rs` — haqiqiy WebSocket: kirish, `/health`, stol ochish, ochiq ro‘yxat, qo‘shilish, yurish, `stale`, `duplicate`, `illegal`, chiqish, bot stoli, qayta ulanish.
- `tests/bank.rs` — bonuslar, muzlatish, tanga yetmasligi, taqsimot, durang, qaytarish, bir vaqtdagi so‘rovlar, `audit` tengligi. `TEST_DATABASE_URL` berilsa xuddi shu ssenariylar PostgreSQL’da ham.
- `tests/ws.rs` (tangalar) — kirish bonusi, kunlik sovg‘a, tikishli stol, `funds`, chiqqan o‘yinchi bankni yo‘qotishi, «yana o‘ynaymiz» tikishi.
- `tests/bank.rs` (admin) — admin qo‘shish, qidiruv, kanal qo‘shish va yangilash, mukofot bir marta, statistika.
- `tests/ws.rs` (admin) — ega va admin huquqlari, qidiruv, statistika.
- `tests/bank.rs` va `src/friends.rs` (do‘stlar) — taklif bir marta yozilishi, ikkala tomonga mukofot, bosqichlar, haftalik reyting, o‘zaro hisob.
- `tests/static_cache.rs` — kesh qoidalari va Telegram skriptining o‘zimizdagi nusxasi (`ETag`, 304, nusxa yo‘qligida 307).
- `tests/telegram.rs` (kanallar) — soxta Bot API bilan: bot admin bo‘lmagan kanal rad etiladi, a’zo mukofot oladi, a’zo bo‘lmagan `not_member`.
- `tests/telegram.rs` (osilgan aloqa) — soxta Bot API javob bermay turganda: kirish va stoldan chiqish kutmaydi, stol ochish va taklif 4–5 soniyadan oshmaydi, a’zolik bir marta so‘raladi.
- `tests/telegram.rs` — soxta Bot API serveri bilan: sozlash chaqiruvlari tartibi, webhook manzili va maxfiy kaliti, `/api/config`, noto‘g‘ri kalitga 401, `/start join_KOD` javobidagi Mini App havolasi; token yo‘q bo‘lsa webhook o‘chiq.

Mini App’ni mahalliy ko‘rish:

```bash
cd server
DEV_LOGIN=1 STATIC_DIR=web cargo run -p kartaxona-server
# brauzerda: http://localhost:8080/?dev=1:Ali  (ikkinchi o‘yinchi: ?dev=2:Vali)
```
