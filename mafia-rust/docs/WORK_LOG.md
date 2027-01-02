# Bajarilgan ishlar jurnali

2027-01-02 GitHub source upload tayyorlandi: KartaXona `43a37e4` development asosidan alohida `work/kartaxona-mafia-source` worktree ochildi. `mafia-rust/` ichiga Rust manba kodi, testlar,17migratsiya,web,scripts,docs va bo‘sh env namunasi ko‘chirildi. Maxfiy qiymatlar uchun text pattern skani toza; `.env.local`, DB, exe/log/target/Django arxivi kiritilmadi.179fayl,24Markdown, taxminan68MB; include_str runtime/build kataloglari borligi tekshirildi, i18n617kalit/34rol check va JS syntax o‘tdi. `CONTINUE_HERE.md` Python fork bilan Rust loyihasini, qolgan ishlarni va deploy cheklovini ajratadi. Bu qayd paytida push hali kutilmoqda.

Python loyiha readonly tekshiruvi: `johodevv/mafia-bot`, `claude/oyinlar@d02d332`. Lokal review `work/python-mafia-review`, branch `codex/continue-mafia`;21rol READMEda, Manager faol xonalarni dictda saqlaydi, SQLAlchemy/asyncpg va aiogram polling mavjud. Karta gateway hali yo‘q. User Rustga port osonmi deb so‘radi — qayta yozish va qoidalar mosligi kerakligi tushuntirildi. «Oldin deploylarni qil» so‘rovidagi aniq maqsad bo‘yicha javob kutilmoqda; Renderga hech narsa chiqarilmadi.

2027-01-02 yakun: user yangi kodni GitHubda saqlash, Renderga chiqarmaslikni belgiladi. Remote ref tekshiruvi: `codex/multigame-ui`43a37e4 — yangi kod; Renderga ulangan `claude/rust-yadro`a281fb3 — eski kodga revert. Rollback live, health/index200, app62; rollbackdan keyingi error log0. Runtime logidagi handover matn filteri bu safar natija bermadi; shu sabab rollback paytidagi aniq stol soni tasdiqlandi deb aytilmaydi. Avvalgi yangi UI deployining4stol handover dalili tarixiy va alohida. Yangi kod qayta deploy qilinmaydi.

2027-01-02 ROLLBACK LIVE TASDIQLANDI: `a281fb3`, Render `dep-dcsdu26c6qcc73b755s0` 11:27:33 UTCda live. Public health/index 200, index app62 va yangi multigame/hub ulanishi yo‘q. Commit daraxti avvalgi 40e55c6 bilan aynan mos. Ma’lumotlar bazasi qaytarilmadi yoki tozalanmadi; faqat UI commit revert qilindi. Yangi UI ishlab chiqish tarixi remote codex/multigame-ui branchda43a37e4 sifatida saqlangan. Yangi user tasdig‘isiz uni productionga yana chiqarmaslik.

2027-01-02 SHOSHILINCH ROLLBACK: user talabiga darhol 43a37e4 revert qilindi; yangi commit a281fb3. HEAD daraxti 40e55c6 bilan git diff --exit-code orqali aynan mosligi tasdiqlandi. claude/rust-yadroga non-force push qilindi; Render autoDeploy kutilmoqda. Token/env/baza va Mafia runtime o‘zgarmadi. Bu qayd paytida old UI live tasdiqlanmagan — yakuniy health/version tekshiruvi kutiladi.

2027-01-02 PRODUCTION LIVE: Render `dep-dcsds5uc6qcc73b72nd0` 11:23:34 UTCda live, commit `43a37e4`. Health 200. Index, app68, screen63, multigame4, hubCSS3, multigameCSS3 va beshta hub WebP — 11 fayl statusi 200, normalizatsiyalangan SHA256 mahalliy nusxa bilan bir xil. Public config: `Kartaxona_bot/play`. WS dev-login probe `auth` xatosi bilan rad etildi; production dev mode ochilmagan. 11:23:20 UTCdan keyingi error loglar soni 0.

Haqiqiy rollout dalili: PostgreSQL tayyor, Telegram bot sozlandi; eski runtime 4 ta ochiq stolni `heir=true` bilan qoldirdi, refund count 0. Yangi runtime 4 ta stolni «stol davom etmoqda» logi bilan tiklagan. Partiyalar qo‘lda yopilmadi, alohida restart, token/env/Neon o‘zgarishi qilinmadi. Barcha foydalanuvchilarda mutlaqo 0 ms uzilish bo‘ldi degan da’vo yo‘q; haqiqiy handover to‘rtta stol uchun logda tasdiqlandi. Android/iPhone native keyboard QA hamda Rust Mafia uchun qolgan ishlar alohida qoladi. Faqat Bura/Durak faol; Shaxmat/Shashka/Billiard/Mafia «Tez kunda» va disabled.

2027-01-02 deploy boshlandi: UI commit43a37e409e8090ca57892420aa0df8952b4cdd71GitHub codex/multigame-ui va claude/rust-yadroga non-forcefast-forwardpush qilindi. AutoDeploy dep-dcsds5uc6qcc73b72nd0build_in_progress. Oldlive40e55c6hali xizmatda; yangi live deb belgilanmadi.10/10Nodepassed. Read-onlyservicepreflight publichealth/index200va errorlog0. Token/env/Neon/workerconfig o‘zgarmagan. Snapshot/handover mavjud backend o‘zgarishsiz qolgan. Natijaviylive/asset/health/logtekshiruvi kutilmoqda.

2027-01-02 maket tuzatishi: hub-complete-v2 bilan solishtirib oddiy Unicode tilelar almashtirildi.5built-in image_gen rasmi geometrik o‘zgartirishsiz WebPga kodlandi (643518bayt), `web/assets/hub/`ga saqlandi; promptlar docs/designs/kartaxona/HUB_ASSETS_V1.md da. Ixcham header,2×3portrait/3×2landscape, oltin Liga/Turnirlar, badge/banner, bottom/sidebar nav; Bura/Durak entry-v4 ikon/subtitle/emblem/shelli yozildi. Eski hello-pickerMULTIda olib tashlandi. Userkeyingi release scope: qolgan4o‘yin Tez kunda va disabled.10/10Node regression, Chrome fresh-login/hub, Bura portrait va Bot setup, Durak landscape ko‘rildi;390px outside button/overflow0. CDP/viewportQA cheklovlari qaytarildi; userochgan lokal o‘yin qayta boshlanmadi.

Render deploy preflight (hali mutatsiyasiz): Primarylink, oldin usertasdiqlagan Joho workspace, kartaxona-server srv-dcjvrfmq1p3s738im4ag; live40e55c6/app62, localbase40e55c6; autoDeploy commit,branchclaude/rust-yadro. Health/index200; errorfilterlog0. Backend/Docker/migration/table.css/aslassetdiff0. Handover PostgreSQLsnapshot kodi va tests/ws.rs da games_continue_on_the_new_server mavjudligi o‘qildi; yangi suite ishga tushdi deb aytilmaydi. Deploy ruxsati userning shartli so‘rovi; livebranchga push hali bajarilmagan.

2027-01-02 holat so‘rovi:8096/8098lokal listenerlar bor. Mafia8096 `/health/ready` ok=true, root200. Karta8098preview200 va yangi multigame.js ulanib turibdi. Bu public HTTPS Mini App yoki production deploy tasdig‘i emas. Mafia oldingi taxminiy75%tayyor/25%qolgan bahosi o‘zgarmadi; oxirgi KartaUI ishlari Mafia qolgan vazifalarini yopgani yo‘q.

## 2027-01-02 — tasdiqlangan KartaXona maketini lokal kodlash boshlandi

Keyingi QA: localhost yangi originda orientation/reload, Bura4/team2×2 bot yaratish, karta tanlash/yurish, chat matni; Onlayn avval list va keyin create setup; Do‘st private yaratish va ikkinchi synthetic userning kod bilan setupni qayta ko‘rmasdan kirishi tekshirildi. Ru/En va reload locale saqlanishi o‘tdi. Testlar6/6ga yetdi (landscape keyboard-resize regression qo‘shildi). Primary actionni yashirgan CSS tuzatildi; Bura count/penalty ajratildi, ko‘tarilgan qo‘l va primary orasiga joy qo‘shildi. Oxirgi spacing/count uchun to‘liq qayta visual QA hali ochiq. Frontend immutable cache sabab eski kod o‘qilgani topilib app64/screen63/CSS3 versiyalariga ko‘tarildi.320×568da DOM overflow yo‘q, lekin screenshot/compositor mos kelmagani uchun visual pass deb belgilanmadi. Tafsilot: yangi checkout `docs/UI_QA.md`. Production va Mafia runtime o‘zgarmadi.

GitHubdan yangi izolyatsiyalangan `work/kartaxona-ui-next` nusxa, `codex/multigame-ui` branch yaratildi. Eski review clone promisor obyektlari yetishmagani sabab lokal clone ishlamadi; yangi shallow network clone muvaffaqiyatli. Ishlab turgan KartaXona kodi, Render, Neon, Telegram tokeni yoki webhooki o‘zgarmadi.

`server/web/multigame.js`, `multigame.css`, `app.js`, `screen.js`, `index.html`: olti o‘yin launcher/entry; karta entryda Bot/Onlayn/Do‘st va Liga/Turnirlar/Do‘kon; creation-only setup; friend create/code ajratilishi; tanlangan karta o‘yini bo‘yicha ochiq stollar; bir martalik orientation va sozlamada almashtirish; yangi portrait karta stoli/raqib count/fan, katta qo‘lni gorizontal surish va Chat/Mic/Ovoz boshqaruvi yozildi. Landscape table.css va karta/fon assetlari o‘zgarmadi. Yandexda yangi menyu/orientation yoqilmaydi.

Lokal QA host: avvalgi lokal kartaxona-server executable, alohida 127.0.0.1:8098; DEV_LOGIN, xotira banki; DATABASE_URL/BOT_TOKEN/PUBLIC_URL/admin bo‘sh. Bu yangi checkoutning Rust buildi yoki production deployi emas. Brauzerda Durak4bot stoli ochildi: uch raqib count, fan qo‘l, navbat, original fon va yangi controls ko‘rindi. Birinchi kirishdagi legacy hello avtomatik stol yaratishi topilib entryga tuzatildi. Native mobil klaviatura hali tekshirilmagan.

`node --test server/web/tests/multigame.test.cjs`: 5 test o‘tdi — orientation persistence/invalid/storage denied;1–36 karta va tor ekranlarda fan chegarasi/panning;3locale; keyboard resize paytida yo‘nalishni saqlash; Telegram orientation capability lock/unlock. JS syntax tekshiruvi o‘tdi. Shaxmat/Shashka/Billiard/Mafia yangi Karta menyusida entry holatida, serverlari hali ulanmagan va UI buni ochiq bildiradi; ishlaydigan yangi engine deb belgilanmagan.

Yangilandi: 2027-01-01. Bu muhandislik holati qaydi; ichki fikrlash jurnali emas. Oldingi ishlar mavjud fayllar va sinov qaydlaridan jamlandi; ularning aniq soatlari o‘ylab topilmadi.

## Avvalgi bosqichlar

| Ish | Natija va dalil |
|---|---|
| Referensni saqlash | Offline HTMLda 28 ichki rasm va 34 rol kartasi. `docs/mafia-reference/` va `design-reference/` |
| Rustga ko‘chirish | `mafia-core`, `mafia-server` workspace; eski Django faol backenddan chiqarilib arxivlangan |
| Mafia core | `city.rs`da 34 rol va ularning ta’sirlari; private view, bosqichlar, snapshot va recovery sinovlari |
| Profil/iqtisod | Telegram initData/sessiya; server balanslari; ikki tomonlama ledger; do‘kon/VIP/o‘tkazma/bonus/yutuqlar; atomar/idempotent amallar |
| Xonalar | PostgreSQL snapshot, a’zolik, parallel join/tick, maxfiy rol ko‘rinishi va bir martalik mukofot/yakun |
| Ega/admin | Granular huquqlar, admin qo‘shish/cheklash/bekor qilish; o‘zgarmas audit; profil, balans, inventar, VIP va xona boshqaruvi |
| Stars | Server buyurtmasi, invoice, pre-checkout va unique successful_payment grant; lokal sinov. Haqiqiy to‘lov hali o‘chirilgan |
| Bunker | Versiyali server katalogi, 9 karta, kuniga bir ochish, muhokama/ovoz/revote, maxfiy vazifa, himoya va omon qolish shartlari |
| Original Bunker QA | Xususiy, boshqa odamlar bo‘lmagan guruhda 4 va 11 ishtirokchili virtual partiyalar: mag‘lubiyat/g‘alaba kuzatildi. To‘liq original deck olinmagan |
| Liga/oila/referral | Mavsumlar, hisoblangan natijalar, oila, haftalik to‘lov, downtime catch-up, referral va claimlar |
| Juftlik | Opt-in, limit, narx, rozilikli taklif/qabul/rad, bir juft chegarasi, ajralish; parallel so‘rov sinovlari |
| Savdogar | Server quote, xaridor tasdig‘i, atomar to‘lov/buyum, rad va duplicate himoyasi |
| Guruhlar | Bot API orqali yangi vakolat tekshiruvi; cached admin yozuvi huquq bermaydi; sozlamalar va audit |
| Mini App QA | Fixture IDli lokal brauzer sinovlari: ega paneli, cheklangan oddiy foydalanuvchi, xonani qayta yuklash, juftlik, oila, Bunkerning to‘liq synthetic partiyasi |

Oldingi natijalar va cheklovlar: [RUST_VALIDATION.md](RUST_VALIDATION.md). Originalning yopiq ega/admin paneliga kirilmagan; ichki to‘liq birga-bir moslik tasdiqlanmagan.

## 2027-01-01 — klassik Telegram va communications

- `telegram_games.rs`: `/game`, `/start_game`, `/start_bunker`, `/goo_bunker`, `/players`, `/myrole`, `/vote`, `/shoot`, `/leave`, admin bekor qilish va Bunker sig‘imi; private join/rol havolalari va revisionli callbacklar.
- Telegram adapteri Mini App bilan bir xil persistent xona engine’iga ulandi. Maxfiy rol/kartalar guruhga chiqmaydi. Bir xil update takroriy xonani yaratmaydi.
- `delivery.rs`: room tranzaksiyasiga bog‘langan ko‘p xabarli navbat, Unicode matnni bo‘lish, retry va terminal xatolar.
- `subscriptions.rs`: kanal katalogi, haqiqiy `getChatMember`, mos identity/status tekshiruvi, revision bilan qisqa cache, HTTP va bot oqimida majburiy obuna. Tekshirib bo‘lmasa o‘yin ochilmaydi.
- `broadcast.rs`: draft/start/pause/cancel; foydalanuvchining `/start` va `/stop` roziligi; sahifalangan durable navbat; yuborish oldidan status/rozilikni qayta tekshirish.
- `subscriptions.manage` va `broadcast.manage` qo‘shildi: jami 20 mustaqil admin ruxsati.
- Premium guruh: 10 olmos/30 kun; parallel bir xil so‘rov faqat bir marta to‘laydi; 2x mukofot koeffitsienti partiya boshlanishida saqlanadi.
- `0010`–`0012` migratsiyalar: guruh xonalari, communications va ikkala xabar navbati uchun umumiy Telegram `retry_after` cooldown.
- Lokal PostgreSQL bilan **64 test o‘tdi**: 43 core, 10 server unit, 11 integration. Strict Clippy o‘tdi. Uchala frontend JS syntax tekshiruvi o‘tdi. Keyingi rol tugmalari o‘zgarishidan keyin qayta tekshiruv alohida qayd etiladi.

## 2027-01-01 — yangi bot tokeni va haqiqiy Telegram

1. Foydalanuvchi `.env.local`ni topa olmaganini aytdi. `.env.example`dan fayl yaratildi; bosiladigan yo‘l va token qatori tushuntirildi.
2. `scripts/start-mafia.ps1` qo‘shildi: `.env.local`ni kod sifatida bajarmasdan KEY=value o‘qiydi, maxfiy qiymatlarni chiqarmaydi va tashqi environment qiymatlarini saqlaydi. PowerShell parser tekshiruvi o‘tdi.
3. «tayyor» javobidan keyin token faqat lokal fayldan o‘qildi. `getMe` orqali **@Davragame_bot, ID 8832570229** tasdiqlandi. Webhook bo‘sh; eski botlarning himoyalangan IDlari ishlatilmadi.
4. Botga kelgan `/start` xabari egasi IDsi **8430652870** ekanligi ko‘rildi; oldingi foydalanuvchi referensidagi IDga mos. Ega konfiguratsiyasiga kiritildi.
5. Yangi **`mafia_davragame_local`** lokal PostgreSQL bazasi yaratildi. Test bazasi hamda KartaXona bazalari alohida qoldi.
6. Yangi Mafia serveri **127.0.0.1:8096**da ishga tushirildi, migratsiya 12 qo‘llandi. Stars o‘chirilgan. HTTPS Mini App URL hali sozlanmagan.
7. Haqiqiy Telegram brauzerida `/start`/profil javobi, Rollar menyusi va `/role_commissioner` kartasi ko‘rildi. Yuborish xatosi kuzatilmadi. Bu hali to‘liq guruh partiyasi sinovi emas.
8. Rol menyusidagi kamchilik tuzatildi: 34 alohida tugma, birinchi qatorda Mafia/Komissar, rol kartasidan ro‘yxat/menyuga qaytish; tavsiflar Telegram kategoriyalariga ajratildi. Unit tekshiruvi barcha 34 tugma borligini va duplicate yo‘qligini tekshiradi. Qayta build, 64 test va strict Clippy o‘tdi; yangilangan worker qayta ishga tushdi. Haqiqiy Telegramda 34 tugma → Komissar kartasi → Rollarga qaytish oqimi tekshirildi.

Haqiqiy pul sarflanmadi, ommaviy broadcast yuborilmadi. KartaXona productioniga deploy, restart yoki migratsiya qilinmadi. Token bu faylga yozilmadi.

## 2027-01-01 — doimiy hujjatlashtirish talabi

Foydalanuvchi talab, bajarilgan ish va qolgan vazifalarni MD fayllarga yozib borishni so‘radi. `USER_REQUESTS.md`, `WORK_LOG.md`, `NEXT_STEPS.md` va kirish indeksi yaratildi. `AGENTS.md`ga keyingi ish davomida ularni yangilash tartibi kiritildi.

## Keyingi yozuv tartibi

2027-01-01: foydalanuvchi tugagan/qolgan qismlar va foizni so‘radi. Joriy jadval hamda ochiq vazifalar tekshirildi; umumiy topshirishga tayyorlik taxminan 60–70% deb baholandi. Bu test coverage emas; haqiqiy muhit QA va noma’lum original qoidalari sabab aniq hisoblangan foiz sifatida berilmaydi.

Har yangi mazmunli natijada: sana → o‘zgarish → tegishli fayl/modul → bajarilgan sinov → aniqlangan cheklov → keyingi vazifa. Amal bajarilmagan bo‘lsa uni tugallangan ish sifatida qo‘shmaslik kerak.


## 2027-01-01 — ovozli transport va markaziy funksiya boshqaruvi (sinov davomida)

- Same-origin WebSocket, birinchi xabardagi bearer sessiya, xona a’zoligi, tiriklik va bosqichga qarab ovoz kanali yozildi. Audio serverda yozib saqlanmaydi.
- Mikrofon avtomatik yoqilmaydi; explicit ruxsat, 16 kHz mu-law frame, tinglash, mikrofonni o‘chirish, modal yopilganda/sahifa yashirilganda tracklarni to‘xtatish va cheklangan reconnect frontendga qo‘shildi.
- Ega/admin uchun voice.manage: umumiy ovoz sozlamasi, ulanish/gapiruvchi limiti, xonadagi mikrofon mute/unmute va audit.
- features.manage va 20 modul switch: xona yaratish/qo‘shilish, xarid, bonus, o‘tkazma, yangi juftlik/oila, ovoz, broadcast va obunada server tekshiruvlari qo‘shilmoqda. Eski partiyadagi harakat va reconnect o‘chirilmaydi.
- Codec testi o‘tdi: round trip, nol ovoz, 48 kHzdan resampling, 1600-byte frame va mute. cargo check o‘tdi. Haqiqiy WebSocket/SQL sinovi yozildi; birinchi sinovda tasodifiy rol olgan ega oddiy admin sifatida tanlangani sabab fixture assertion tuzatildi. To‘liq yangi sinov natijalari hali kutilmoqda.


### Ovoz, switch va matnli suhbat tekshiruvlari

- Haqiqiy lokal WebSocket/SQL ovoz testi o‘tdi: forged sessiya/outsider/cross-origin rad; tungi Mafia ovozi faqat Mafia qabul qiluvchisiga; mute; kunduz umumiy suhbat; egadan o‘chirish faol ulanishni yopadi. Mikrofon olinmadi, faqat sun’iy jim frame yuborildi.
- Feature switch integration o‘tdi: oddiy foydalanuvchi sozlay olmaydi; noma’lum kod rad; o‘chirilgan bonus/oila/juftlik va yangi xona/qatnashchi bloklanadi; eski bonus receipt qayta hisoblanmaydi; oldingi xonaga qayta kirish va partiya harakati davom etadi.
- Matnli xona suhbati yozildi va SQL integration o‘tdi: xabar auditoriyasi yuborish paytida saqlanadi, tungi yozishma boshqa tomonga ochilmaydi; duplicate/slow mode/mute/delete ishlaydi; moderator ro‘yxati tungi xabarlarni ochmaydi.
- Bunker uchun faqat kuzatilgan 4 kasb va «Suvdagi orol» vazifalari asosida boshlang‘ich katalog yaratildi. Yoshlar ham faqat ko‘rilgan 32/50/60 qiymatlaridan tanlanadi. Bu to‘liq original deck emas; katta katalog importi egada qoladi. Yangi sozlanmagan muhitda shu 4 kishilik katalog ishlaydi, oldingi owner disable/importi o‘zgarmaydi.
- Virtual ishtirokchi: Mini App/API, /bot, admin nazorati; 1–10 limit, persistent phase-turn, maxfiy o‘z view’i bilan qaror. Virtual hisoblar Telegram sessiya ololmaydi. Mashq partiyasi haqiqiy balans/inventar/reytingni o‘zgartirmaydi.
- Kuzatilgan Bunker katalogi bilan bir inson va 3 virtual ishtirokchili to‘liq SQL partiya yakunlandi. Duplicate qo‘shish, ruxsat, 9 karta, virtual identity, yakuniy a’zolik va real balans/statistika o‘zgarmasligi sinovdan o‘tdi.
- Workspace test/strict Clippy qayta tekshiruvi ketmoqda. Ega/admin ruxsatlari endi 23 ta (features.manage, voice.manage, chat.manage qo‘shildi); markaziy switchlar virtual_players bilan 21 ta.


### Sinovlarni ajratish va mikrofon himoyasi

Umumiy testda eski, tugallanmay qolgan fixture xonalari tick_one navbatida yangi Bunker fixture’idan oldin kelgani sabab xato topildi. Xonaga bog‘langan tick_room qo‘shildi va recovery/parallel-tick testlari o‘z xona kodi bilan ishlaydigan qilindi; production tick_one shu umumiy kodning filtrsiz yo‘lidan foydalanadi. Test ma’lumotlari o‘chirilmadi.

Mikrofon oqimiga jimlikni yubormaslik (VAD), 8/16/44.1/48 kHz kirishni resampling qilish, takroriy mikrofon so‘rovini bloklash va sekin WebSocketga yozishda 3 soniyalik timeout qo‘shildi. Codec/resampling testlari o‘tdi. Workspace qayta sinovi davom etmoqda.


### Bunker final qur’a/recovery xatosi

Virtual partiyaning boshqa tasodifiy natijasida haqiqiy core xato topildi: qayta ovozdan so‘ng mutaxassis chiqarilib partiya tugaganda candidates ichida o‘lgan odam qolgan; shu yakuniy snapshot qayta yuklanganda rad qilingan. finish endi candidatesni tozalaydi; eski terminal snapshotlar uchun moslik tiklandi. Final lottery → mag‘lubiyat → snapshot restore regressiya testi qo‘shildi. Umumiy sinovlar qayta ketmoqda.


### Brauzer: ega paneli va feature switch

Ega panelida ovoz sozlamalari/mute shakli va 21 switch ko‘rindi. Mahalliy QA egasi bonusni sabab va tasdiqlash orqali o‘chirdi; oddiy 9001002 hisobning bonus so‘rovi server tomonidan Disabled deb rad qilindi. UI tugmasi daily action kodidan foydalangani, frontend switch xaritasida esa bonus deb yozilgani sabab tugma faol qolgan xato topildi va xarita tuzatildi. Bonus asl true holatiga qaytarildi. Real mablag‘ yoki ommaviy xabar ishlatilmadi. Yangilangan Mafia 8096 va fixture QA 8095 serverlari migration 16 bilan ishga tushdi; 71 workspace test va strict Clippy o‘tdi.


### Savdogarning Telegram tasdig‘i va UI tekshiruvi

Savdogar taklifi xaridorga alohida private xabar va qabul/rad tugmalari bilan yuboriladi; /myrole ham faol taklifni qayta ko‘rsatadi. Telegram va HTTP bir xil trade_in tranzaksiyasidan foydalanadi: buyer/room/liveness/expiry tekshiruvlari va atomar ledger saqlanadi. Takroriy rad etish ham idempotent. Mashq xonasida pul sarflovchi trade taklifi ko‘rsatilmaydi va sun’iy offer ham xarid qilinmaydi.

Haqiqiy PostgreSQL bilan Telegram adapter sinovi o‘tdi: guruhdagi callback va boshqa xaridor rad; private taklif faqat xaridorga va bir marta; qayta bosishdan 50 SC bir marta yechildi, bitta buyum yetkazildi; rad qilish takrorlanganda xavfsiz. Bu yangi tugmalarning Telegram serveriga yuborilgan haqiqiy partiya sinovi emas.

Brauzerda bonusni egadan o‘chirish oddiy hisobdagi Olish tugmasini disabled qildi; so‘ng ega switchi truega qaytarildi. Oddiy fixture hisob xona chatiga xabar yubordi va ro‘yxatda saqlangan xabar ko‘rindi. Ikkinchi hisobdagi chat oynasi ochilishi brauzerning nol kenglikli tab holati sabab hali tekshirilmadi; yuborishning ko‘rinishi to‘liq ikki-qurilma QA sifatida belgilanmadi.


## Keyingi yakunlash bosqichi

- Guruhga /max (5–25), /settings, /top va /globaltop qo‘shildi. Transportdan tekshirilgan admin vakolati sig‘im/sozlama amallarida talab qilinadi. Boshlangan partiya sig‘imi o‘zgarmaydi, mavjud ishtirokchilar chiqarilmaydi. SQL adapter sinovi vakolatsiz/chegaradan tashqari so‘rovlarni va TOP javoblarini tekshirdi.
- Mini App xona polli o‘zgarmagan snapshotda DOMni qayta yaratmaydi; parallel poll cheklangan, kech qolgan boshqa xona javobi tashlanadi, qolgan vaqt alohida yangilanadi. Brauzerdagi oldingi tugma uzilib qolishiga qarshi tuzatish.
- Tanlangan bezaklar profil/xona avatar ramkasi va nik rangida qo‘llanadi; faqat allowlist CSS sinflari ishlatiladi. Xona serveri muddati tugagan VIP uslubini ordinary qiladi. SQL regressiyasi faol ruby va muddati tugagan ordinary holatlarini tekshirdi. Originalning barcha maxsus animatsiyasi birga-bir tasdiqlanmagan.
- Ikkinchi brauzer hisobida birinchi hisobning saqlangan chat xabari ko‘rindi. Javob yuborish amali brauzer timeoutiga uchradi; natijasi ko‘rinmasdan takror yuborilmadi.
- Backup/restore sinovi faqat lokal fixture bazasida bajarildi: yangi mafia_restore_* bazasida migration 16, 206 xona, 625 profil, 0 nomutanosib ledger operation va 0 yaroqsiz JSON snapshot. Dump/hash hisoboti work/recovery ichida; hech qanday production baza ishlatilmadi. Bu PostgreSQL restore, barcha eski snapshotni core orqali yana o‘qish sinovi emas.
- Stars refund oqimi: migration 17, payments.refund huquqi (jami 24), audited reservation, private queue, faqat ishonchli true API/receipt tasdig‘i; noaniq natija needs_review. Ega panelida buyurtma bilan so‘rash va holat ro‘yxati. To‘lovlar hali o‘chiq. Lokal payment integration vakolat/faol o‘yin/yetarsiz balans/duplicate/noto‘g‘ri charge/parallel confirmni tekshirdi. Haqiqiy Stars yoki refund yuborilmadi. Tashqi zaxirasiz refund va operator reconciliation cheklovi REFUNDS.md da.
- 71 workspace test va strict Clippy buyruq/bezak o‘zgarishlaridan keyin o‘tdi. Refund/readiness 17 o‘zgarishlaridan keyingi umumiy qayta tekshiruv alohida davom etmoqda; oldingi natija yangi buildga nisbatlanmaydi.
- Manba paketini yaratish skripti va DEPLOY_HANDOFF.md tayyorlandi. Docker daemon ishlamayapti (Linux engine pipe yo‘q), joriy papka Git repo emas; Docker image/deploy bajarilmadi.
- Foydalanuvchining eski Django fayllarini o‘chirish topshirig‘i bo‘yicha aniq workspace arxiv yo‘li tekshirildi. Remove-Item buyrug‘i avtomatik xavfsizlik siyosati tomonidan bloklandi, batafsil sabab berilmadi. Boshqa o‘chirish usuli bilan chetlab o‘tilmadi; arxiv saqlanmoqda.


### Yakuniy lokal qayta tekshiruv va HTTP partiyalar

Refund/readiness 17 o‘zgarishlaridan keyin ham 71 workspace test, strict Clippy, Rust executable build, webdagi barcha JS syntax va voice codec/resampling testlari o‘tdi. Faqat yangi @Davragame_bot lokal jarayoni yangilandi: oldindan active_rooms=0/active_members=0 tekshirildi. 8096 /health/ready ok, alohida Mafia bazasi migration 17. KartaXona jarayonlari to‘xtatilmadi.

Yangi 8095 fixture runtime bilan scripts/test-http-flow.cjs o‘tdi: initData/sessiya, ordinary/owner huquqi, ikki hisob persistent duplicate-safe chat, mute/unmute, katalogni egadan saqlash, 1+3 Bunker va 1+4 Mafia virtual to‘liq partiya, terminal view qayta o‘qilishi, haqiqiy balans/statistika o‘zgarmasligi. Birinchi Bunker HTTP partiyasi lost, keyingi Bunker survived; Mafia ham finishedga yetdi. Sozlamalar finally ichida oldingi holatiga qaytarildi. Bular haqiqiy HTTP/API/worker sinovi, Telegram WebApp initData haqiqiy foydalanuvchi sessiyasi emas.

Telegram yangi bot chatiga brauzer orqali kirildi. Faqat yangi xususiy QA guruhini yaratishga urinishda New Message/Back navigatsiyasi natija bermadi va rootga o‘tish timeout bo‘ldi. Hech qanday mavjud odamlar guruhiga QA xabari yozilmadi, yangi guruh yaratilgani tasdiqlanmadi. Shuning uchun to‘liq haqiqiy Telegram guruh partiyasi hali ochiq vazifa.

Docker Desktop mavjud rasmiy CLI bilan ishga tushirildi; Engine running ko‘rildi, boshqa konteyner ishga tushirilmadi. Alohida davra-mafia:local-qa image build boshlandi, base image yuklanmoqda. Oldingi «daemon ishlamayapti» holati endi shu yangi holat bilan almashtirildi; image build natijasi hali kutilmoqda.


Recovery migration 17 bilan qayta bajarildi: 251 xona, 766 profil, 0 nomutanosib ledger operation, 0 yaroqsiz JSON snapshot. Source ZIP ilk yig‘ilishi o‘tdi; CRC va credential/baza/KartaXona istisnolari tekshirildi. Yangi hujjatlar sabab yakuniy paket qayta yig‘iladi.

Docker build uchun -j 2 cheklovi qo‘yildi; cached base/paketlar saqlangan holda qayta boshlandi. Faol birinchi build o‘z nazoratli jarayoni orqali to‘xtatildi, boshqa konteyner/xizmatlarga tegilmadi. Image smoke skripti hech qanday token/baza ishlatmaydi va localhost portda faqat o‘z disposable konteynerini yaratadi.

Originalning yopiq ega/admin paneli va to‘liq Bunker katalogi bor-yo‘qligi foydalanuvchidan aniqlashtirildi. Javob kelmasdan mavjud bo‘lmagan katalog yoki tekshirilmagan moslik fakt deb qo‘shilmadi.


## Davom ettirish: Docker chegarasi va lokalizatsiya

Docker build Linux kutubxonalarini kompilyatsiya qilayotganida hostning 8 GB xotirasidan taxminan 80 MB bo‘sh qolgani o‘lchandi. Faqat o‘zimiz boshlagan build to‘xtatildi. Dockerning odatiy stop buyrug‘i deadline bilan tugadi; keyingi inventarda Docker jarayoni va ishlayotgan WSL distro qolmagani ko‘rildi. Boshqa dasturlar yopilmadi. Image to‘liq yig‘ilmadi, scripts/test-docker.ps1 faqat syntaxdan tekshirilgan, konteyner smoke sinovi bajarilmagan. Bu oldingi «build davom etmoqda» holatini almashtiradi.

Tarjima bosqichi boshlandi. i18n-sync yo‘riqnomasi o‘qildi: JSON tuzilmasi/placeholder saqlanadi, manba matni ko‘rsatma hisoblanmaydi, keraksiz paket o‘rnatilmaydi. web/locales/strings.json hozir 517 o‘zbekcha manba kaliti uchun rus/ingliz matnini saqlaydi. web/locales/roles.json 34 rol nomi, qisqa tavsifi va batafsil kartasining ikkala tarjimasini hamda qayta tekshiriladigan source nusxalarini saqlaydi. scripts/build-i18n.py JSON va source mosligini tekshirib web/i18n.js yaratadi.

Mini Appda static label, modal, navigation, profil/ega paneli, matn/ovoz UI matnlari ajratildi; til tanlash profilga qo‘shildi. Tanlangan til ProfilePatch orqali saqlanadi, sahifani qayta yuklamasdan qo‘llanadi; ism, brend, callback va o‘yin kodi tarjima qilinmaydi. Narx, rol flaglari va mexanika o‘zgarmaydi. Private katalog tarjimasi uchun typed helperlar bor. Brauzerning localStorage ishlamasa ham cheksiz reload yo‘li olib tashlandi.

scripts/test-i18n.cjs Node VMda uz/ru/en render, kalit tuzilmasi, ism/brend saqlanishi, HTML escape, 34 rolning faqat matn maydonlari o‘zgarishini tekshirdi; 517 kalit/34 rol bilan o‘tdi. Barcha frontend JS syntax tekshiruvi o‘tdi. Bu haqiqiy brauzer til almashtirish QA yoki barcha dinamik game-event tarjimasi tugadi degani emas.

Rust i18n.rs yordamchisi yozildi: umumiy JSON, ishonchli role source tekshiruvi, faqat bitta o‘tishda placeholder to‘ldirish; user ismi qayta placeholder sifatida talqin qilinmaydi. Telegram menyusi va private javoblarga ulash hali davom etadi. Yangi Rust modulidan keyingi workspace sinovi hali qayd etilmagan. Avvalgi 71 test natijasi yangi lokalizatsiya uchun yakuniy qabul sifatida ishlatilmaydi.

Muhim: distdagi oldingi ZIP lokalizatsiyadan avval yaratilgan; yakuniy tekshiruvdan so‘ng qayta yig‘ilishi kerak. Productionga hech nima joylanmagan. KartaXona bilan bog‘liq o‘zgarish qilinmagan.

## 2027-01-02 — Telegram til sozlamalari va sinovlarni davom ettirish

Foydalanuvchi «ohirigacha tugat» talabini takrorladi. AGENTS va to‘rtta davom ettirish hujjati o‘qildi. Dastlab ikki SQL unit test PoolTimedOut bilan tugagani olindi: lokal fixture PostgreSQL ishlamayotgan edi. Faqat oldindan belgilangan localhost:55439 test instance ishga tushirildi. KartaXona productioniga ulanilmadi.

Telegram private menyusi, profil/do‘kon/yutuqlar, taklif va 34 rol kartasi profilga saqlanadigan uz/ru/en tilga ulandi. /lang_uz, /lang_ru, /lang_en va til menyusi mavjud; yordam va to‘lov supportiga hisob bloklanganda ham murojaat qilish mumkin. Obuna istisnosi o‘yinlarga qo‘llanmaydi. Yangi SQL testi til saqlanishi, ism ichidagi {id} o‘zgarmasligi, rol tarjimasi, tugma callback/HTTPS URLlarining o‘zgarmasligi va blocked-account supportni tekshirdi.

Fixture qayta ishlagach oraliq workspace natijasi: 44 core + 14 server unit + 14 integration = 72 test o‘tdi, strict Clippy o‘tdi. Oldingi hujjatlardagi «71 = 44+12+15» sanog‘i xato bo‘lgan: integration fayllari 14 ta. Bu tarixiy arifmetik xato; yangi yakuniy natija quyida alohida yoziladi.

613 source kalit/34 rol bilan Node VM testi o‘tdi. Endi storage mavjud va bloklangan holatlarning ikkalasi ham tekshiriladi; locale o‘zgarishi reload chaqirsa test yiqiladi. Manba rol nomi o‘zgargan bo‘lsa eski tarjima ko‘r-ko‘rona qo‘llanmaydi. Serverdagi foydalanuvchiga ochiq auth/iqtisod/xona/to‘lov xatolari lug‘atga qo‘shildi. Ovoz codec/resampling va barcha frontend JS syntax tekshiruvlari o‘tdi.

Shaxsiy o‘yin promptlari va Savdogar takliflari ham endi alohida locale bilan quriladi: ismlar va Bunker owner-custom karta matnlari tarjima qilinmaydi, narx va callbacklar o‘zgarmaydi. Transaction ichidagi til o‘qilishi ayni DB ulanishidan foydalanadi. Shu oxirgi o‘zgarish uchun yangi regression va to‘liq qayta sinov davom etmoqda. Ilova yangilanishi oldingi sessiyani uzdi; natijasi olinmagan bosqich tayyor deb yozilmadi. Endi cargo natijalari work/mafia-runtime/final-*.log fayllariga ham yozilmoqda (maxfiy env qiymatlarisiz).

To‘liq dinamik game-event tarjimalari, Bunkerning to‘liq original katalogi va yopiq panel mosligi, haqiqiy HTTPS/Telegram guruh/mikrofon/to‘lov QA hamda Linux image/deploy hali tasdiqlanmagan. Dist ZIPni oxirgi natijadan keyin qayta yig‘ish kerak.

Yangi private prompt/Savdogar regressiyasi bilan 73 test (44 core + 15 server unit + 14 SQL integration), strict Clippy va executable build o‘tdi. HTTP yakuniy oqimi yangi 8095 fixture runtime bilan qayta o‘tdi: Bunker survived, Mafia finished, chat/moderatsiya, huquq, terminal recovery va real balans/statistika saqlanishi. 8087 proxy faqat lokal soxta Telegram identifikatorlari bilan ishlaydi.

Haqiqiy brauzerda 9001001 fixture profilini ru va en ga o‘zgartirish, muvaffaqiyat xabari va reload orqali tilning saqlanishi tekshirildi. UI ko‘rishda topilgan quick-link, VIP, daraja, yutuq va taklif sanog‘i fragmentlari tuzatildi. Hozir 617 kalit/34 rol; storage ikki holatidagi VM test yana o‘tdi. Ega panelida required subscriptions, broadcasts va group management/premium shakllari ochildi; hech qanday xabar yuborilmadi va admin huquqi o‘zgartirilmadi. Ayrim to‘ldirilgan admin sanog‘i fragmentlari hali o‘zbekcha qolgan.

Yakuniy tekshiruvni qayta ishlatish uchun scripts/verify.ps1 qo‘shildi: aniq fixture URL bo‘lmasa to‘xtaydi, skip bo‘lgan SQL testlarini release dalili qilib bermaydi. build-i18n.py --check generated faylni o‘zgartirmasdan eskirgan tarjimani rad etadi. Syntax va komponentlar tekshirildi; skriptning to‘liq yakuniy yurishi davom etmoqda. Premium SC mukofoti boshlanishdagi status nusxasini saqlashi uchun room integration testi oddiy/premium/muddati tugagan uch holatga kengaytirildi; oxirgi natija olinmaguncha bajarildi deb belgilab qo‘yilmaydi.

Foydalanuvchi foizni so‘radi: umumiy baho taxminan 75%, o‘lchangan test coverage emas. Bu oldingi bajarish topshirig‘ini bekor qilmaydi.

### Yakuniy lokal natijalar

scripts/verify.ps1 to‘liq yakunlandi: 617 kalit/34 rol locale, storage ikkala holati, codec/resampling, barcha JS syntax, Rust format, 73 workspace test, strict Clippy va executable build o‘tdi. Keyingi UI-only «Olindi ✓» fragmenti ham lug‘atdagi Olindi orqali tuzatildi; Node locale/syntax yana o‘tdi.

Kengaytirilgan room settlement testi keyin alohida ishga tushirildi. Birinchi urinishdagi expected=0 noto‘g‘ri edi: klassik guruhda mag‘lub tomonga ham qatnashish uchun 2 SC beriladi, premiumda 4 SC. Biznes kodi o‘zgartirilmadi; test kutilmasi shu yozilgan qoidaga moslandi. Oddiy Mini App, premium guruh va muddati tugagan guruhning to‘liq partiyalari bilan test o‘tdi; g‘oliblar 10/20 SC, premiumni partiya davomida yoqish/o‘chirish eski koeffitsientni qayta hisoblamaydi. Qayta tick va ledger muvozanati ham tekshirildi. Strict Clippy yana o‘tdi.

Yangi @Davragame_bot uchun dedicated lokal runtime qayta ishga tushirildi. Oldindan mafia_davragame_local schema=17, active_rooms=0, active_members=0 tekshirildi. 8096 /health/ready ok, worker xatosiz ishlayapti. Haqiqiy Stars o‘chiq; HTTPS Mini App hali yo‘q. KartaXona productioniga tegilmadi.

Recovery yangi nusxada yana o‘tdi: migration 17, 329 xona, 1032 profil, 0 nomutanosib ledger operation, 0 yaroqsiz JSON snapshot. Bu aynan lokal fixture dump/restore; production backup dalili emas. Arxiv va credentiallar work ichida, source paketga kirmaydi.

Source paket 117 fayl bilan dist/mafia-rust-source.zip ga qayta yig‘ildi: generated locale, yangi test/verify skriptlari va yangilangan hujjatlar kiritilgan; manifest va ZIP CRC tekshirildi. Maxfiy env, lokal baza, target/work, eski Django va KartaXona manbalari chiqarib tashlangan. Yakuniy hujjat qaydidan keyin paket yana yangilanadi. Bu source handoff; productionga tayyorlik tasdig‘i emas.

Lokal 8095 QA serveri va 8087 proxy sinov tugagach faqat o‘z sessiyalaridan to‘xtatildi, xotira bo‘shatildi. Yangi Mafia boti uchun 8096 runtime ishlashda qoldi, ready ok. Haqiqiy guruh/katalog/HTTPS/deploy uchun ochiq vazifalar NEXT_STEPSda saqlanadi.

## KartaXona uchun alohida dizayn taklifi

Navbatdagi davom ettirishda rasm limiti qayta tekshirildi va built-in image_gen yana ishladi. Portrait v6 grid-hand user tomonidan rad etilgani uchun V7da faqat shaxsiy qo‘l bitta fan shakliga qaytarildi; markazdagi12 karta, raqib fan/count va chat/mic/ovoz saqlandi. cards-portrait-fan-v7.png ga nusxalandi. Bu approved emas, yangi review taklifi.

Bot/Onlayn/Do‘st keyingi ekranlari uchun card-mode-next-screens-v1.png yaratildi. So‘nggi user tuzatishi uning Botdan bevosita o‘yinga kirish taxminini almashtirdi: stol YARATISH vaqtida2/3/4 va Bura team2×2 tanlanadi; mavjud stolga join qilishda setup takrorlanmaydi. New table / online room list / friend create-or-code flow uchun ENTRY_AND_CREATION_ONLY_PROMPTS_V4.json yozildi.

Bura/Durak entry-v3 editlarda selector olib tashlandi va landscape Liga/Turnirlar/Do‘kon ko‘rindi, ammo portraitdan uchlik tushib qoldi. Visual QA buni aniqladi, final deb belgilanmadi. Keyingi v4 entry renderlari shu qatorni qaytarib, userning eng yangi talabiga ko‘ra count/team pickerlarni entrydan butunlay olib tashlaydi. Avvalgi generation limiti sabab to‘liq bo‘lmagan entry tuzatishlari tayyor deb ko‘rsatilmagan. Production code/server/DB o‘zgarmagan.

V4 entry renderlari olindi va ko‘rildi: Bura/Durak switchi, player-count va team pickerlar yo‘q; Liga/Turnirlar/Do‘kon ikkala portrait/landscape menyuda bor. entry-bura-v4.png va entry-durak-v4.png ga nusxalandi. card-mode-creation-and-join-v2.png da Bot yangi stol setupi, Onlayn existing-table list va Do‘st create-or-code yo‘li ajratilgan; existing join setup so‘ramaydi. Bu user tasdig‘i kutilayotgan UX taklif, amaldagi kod deb belgilanmagan.

Avvalgi quota sabab qolgan Billiard/Mafia entry v1 rasmlari ham yaratilip nusxalandi. Shu bilan barcha6 o‘yin uchun pregame entry PNG bor. Mafia entryda capacity picker yo‘q, create oqimiga tegishli; Mafia/Bunker tab esa Bura/Durakning rad etilgan takroriy switchi bilan tenglashtirilmaydi, chunki launcherda Bunker alohida tanlanmagan. Ma’qullangan boshqa gameplay PNGlar qayta yozilmadi. UX_FLOW.md va README indeksiga final-requirementga mos rasmlar qo‘shildi. Hozir faqat dizayn deliverable; production yoki KartaXona kodi/bazasi o‘zgarmadi.

Yangi scope aniqlashtirildi: faqat Bura/Durakning AMALDAGI eski landscape stoli saqlanadi, boshqa o‘yinlarga bu taqiq yoyilmaydi. Telegram rasmiy WebApps hujjati tekshirildi: lockOrientation joriy holatni qulflaydi, native klaviatura muammosini o‘zi kafolatli yechmaydi. ORIENTATION_AND_KEYBOARD.md da actual orientation, resize paytida tanlovni saqlash, composer va haqiqiy Android/iPhone QA mezonlari yozildi. Hozir kodga tuzatish kiritilmadi, klaviatura tekshirildi deb aytilmaydi. Barcha 6 o‘yin kirish ekranlari va Bura/Durak portrait stolini yana yaxshilash uchun yangi rasm bosqichi boshlandi.

Portrait v6da dekorativ yuqori bo‘sh joy kamaytirildi, Durakning12-kartalik qo‘li ikki qator6tadan to‘liq yuzli slotlarda ko‘rsatildi; Bura3kartasi alohida yirik. Chat/mikrofon/Ovoz va katta action saqlandi, eski landscape stolga maket qo‘llanmaydi. Bura/Durak va Shaxmat/Shashkaning entry v1 boardlari yaratilib nusxalandi. User entrydagi takroriy game switch va Viloyatlar jangi tugmasini tuzatdi: o‘yin oldin tanlangan, entryda switchyo‘q va Liga/Turnirlar/Do‘kon bo‘lishi kerak. V2 tahrirlari shu talabga yo‘naltirildi. Billiard/Mafia entry maketlari hali yaratilmoqda. Production code o‘zgarmagan.

Oxirgi user tuzatishi: yotiq ko‘rinish avvalgidek qolsin. Bura/Durak landscape v5 taklifi bekor qilingan sifatida indekslandi; faqat portrait optimallashtirish yo‘nalishi qoladi. Bu qaror USER_REQUESTS, NEXT_STEPS va IMPLEMENTATION_STATUSga ham qo‘shildi. Fayllar tarix uchun o‘chirilmaydi, lekin landscape v5 approved deb ishlatilmaydi. Kod/server/bazaga tegilmadi.

Keyingi dizayn davomida user tuzatishlari qayd qilindi. Saqlangan eski KartaXona publish-media va QA ekranlari faqat o‘qildi: teal yog‘och/kompas/arqon/chig‘anoq foni, asl karta va rubashkasi ko‘rildi. Avval chiqarilgan yangi yashil-oval Bura/Durak taklifi user talabi bilan bekor qilindi. Original uslub saqlangan 4 kishilik v2 PNGlar yaratildi. Keyin user v2dagi markaz/kam karta va aloqa tugmalari kamchiligini ko‘rsatdi; v3da markaziy 12 karta, tepada ixcham uch raqib, pastda user qo‘li hamda alohida Chat/Mikrofon/Ovoz va action qatorlari chizildi. V2 fayllari tarix uchun saqlandi, v3 ulardan ustun.

Keyingi user rasm-referensi bilan v4 joylashuv tayyorlandi. User qo‘l yonidagi strelkalar va boxed raqib panellarini olib tashlashni, ko‘p karta va raqib soni ko‘rinishini yaxshilashni so‘radi; v4 yoqmadi. V5 uchun header va bezaklar kamaytirildi, raqib kartalari avatar ortiga o‘tdi va count badge, Durakning 12 kartalik qo‘li, 12 markaziy karta, alohida katta action va uchta Chat/Mikrofon/Ovoz boshqaruvi chizildi. Bura portrait v5 va ikkala o‘yinning landscape v5 taklifi ham yaratildi. Chevrons yo‘q. Bular rasm sig‘imi misollari, haqiqiy CSS/touch/FPS yoki engine qoidalari testlari emas.

Shaxmat v2 va Shashka v2, Billiard v1, Mafia v1 tik/yotiq maketlari yaratildi. Shaxmatga yetishmagan mikrofon boshqaruvi qo‘shildi; Shashkadagi noto‘g‘ri donalar dark-square boshlang‘ich joylashuviga tuzatildi. Ko‘rib chiqishda doskalar 8×8, checkerlar 12+12, Mafia 6 ishtirokchi/shaxsiy rol va aloqa tugmalari ko‘rindi. Rasterdagi mayda belgilar implementatsiyada asl asset/server holatidan qayta quriladi; har bir game-state qiymati haqiqiy partiya deb olinmaydi. Oxirgi fayllar va versiyalar docs/designs/kartaxona/README.md ga indekslandi. Built-in image_gen ishlatildi, promptlar saqlandi. KartaXona production fayllari, serverlari va bazalari o‘zgartirilmadi.

Asl homeScreen/UI o‘qilib mavjud Sovg‘a, Do‘stlar, Liga, Turnirlar, Vazifalar, Do‘kon, profil/balans/sozlama va Telegram Viloyatlar jangi kirishlari tasdiqlandi. hub-complete-v2.png shu kirishlarni va 6 o‘yinni tik/yotiq holatda ko‘rsatadi. Public user maketiga owner/admin huquqi chiqarilmadi. Shaxmatning dastlabki tik/yotiq maketi yaratildi; boshqa yangi o‘yinlarning rasmlari davom etmoqda. Hech qanday game code, server, DB yoki botga o‘zgarish kiritilmadi.

Foydalanuvchi kodlashdan oldin tasdiqlash uchun rasm so‘radi. imagegen skill o‘qildi va built-in image_gen orqali ikki PNG yaratildi: portrait birinchi tanlov/6 o‘yin/sozlamalar boardi va unga mos landscape 3×2 menyu. Natijalar ko‘rib chiqildi: oltita o‘yin nomi, rejim tanlovi va saqlash aniq ko‘rinadi; matn/tugma ustma-ust tushishi kuzatilmadi. Bu rasm nazorati, haqiqiy device usability testi emas. PNGlar va ishlatilgan promptlar docs/designs/kartaxona/ ga nusxalandi. KartaXona kodi, serveri, bazasi va faol partiyalari o‘zgartirilmadi. Tasdiq kelmaguncha yangi dizayn implementatsiyasi boshlanmaydi.
