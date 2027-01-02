# Mafia Rust

Nom va logotipdan tashqari kuzatilgan Mafia botiga mos loyiha. **Ishlab chiqilmoqda; to‘liq tayyor yoki birga-bir tekshirilgan mahsulot deb hisoblanmaydi.**

## Hozir ishlaydigan qatlamlar

- 34 rol katalogi va batafsil kartalar; `city.rs` ichida ularning server mexanizmi. Tungi ustuvorlik va ayrim boshlang‘ich sozlamalar manbada ochiq emas, shuning uchun hali referensga to‘liq moslik tasdiqlanmagan.
- PostgreSQLda saqlanadigan Mafia xonalari, maxfiy rol ko‘rinishlari, tanlovlar, bosqich taymerlari, qayta ulanish va bir martalik yakunlash. 5–25 kishilik Mini App xonalari; eski `engine.rs` 4 rolli sinov prototipi alohida qolgan.
- Telegram Mini App kirishi, shaxsiy sessiya, profil, ism/til, reyting, inventar, 13 yutuq, kunlik bonus, do‘kon, rol xaridi, SC/olmos almashtirish, o‘tkazma, sovg‘a va VIP sovg‘asi. Balans serverda ikki tomonlama ledger bilan boshqariladi.
- Liga/mavsum, oilalar, haftalik TOP va mukofotlar, referral bosqichlari, opt-in/rozilikli juftliklar, Savdogar savdosi va guruh boshqaruvi uchun SQL/API. Bunker ssenariy/karta/vakolat katalogi bilan xonalarga ulangan; to‘liq original deck kutilmoqda.
- Mini App profil/do‘kon/xona/reyting va boshqaruv ekranlari. Boshqa ko‘rsatilgan bo‘limlarning ayrimlari hali serverga ulanmagan; quyidagi holat jadvalini ko‘ring.
- **Ega va cheklangan admin paneli:** admin tayinlash, har bir ruxsatni alohida berish/olish, hisobni bloklash/ochish, balans/inventar/VIP, xonadan bitta odamni chiqarish yoki xonani bekor qilish, yangi xonalar sozlamalari, do‘kon narxi/savdo holati, to‘lov ro‘yxati va o‘zgarmas audit jurnali.
- Alohida Telegram boti: real profil/do‘kon/bonus/juftlik javoblari, to‘liq rol kartalari, HTTPS Mini App tugmasi, /group, inbox/outbox va identity guard. Klassik guruh Mafia/Bunker partiyalari ham shu snapshot/engine orqali ishlaydi; rol kartalari faqat shaxsiy chatga yuboriladi.

## Ishga tushirish

Windowsda `.env.example` dan `.env.local` yarating va qiymatlarni kiriting. `./scripts/start-mafia.ps1` faylni xavfsiz KEY=value sifatida o‘qib serverni ishga tushiradi; mavjud jarayon environment qiymatlari ustun. Oddiy `cargo run` `.env` fayllarini avtomatik yuklamaydi. Faqat alohida Mafia bot tokeni va bazasidan foydalaning.

```powershell
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo run -p mafia-server
```

Windows MSVC linkeri bo‘lmasa tekshirilgan toolchain: `cargo +stable-x86_64-pc-windows-gnu ...`, PATHda `C:/msys64/ucrt64/bin` bo‘lsin.

- `MAFIA_DATABASE_URL`: yangi Mafia PostgreSQL bazasi. SQL faqat `mafia` sxemasini boshqaradi.
- `MAFIA_RUN_MIGRATIONS=true`: 0001–0017 sxemalarini qo‘llash. Keyingi oddiy ishga tushirishda false.
- `MAFIA_BOT_TOKEN` va `MAFIA_EXPECTED_BOT_ID`: yangi bot identitysi. Reference va KartaXona IDlari rad etiladi.
- `MAFIA_OWNER_IDS`: ega Telegram IDlari, vergul bilan. Buni faqat server egasi sozlaydi. Brauzer orqali o‘zini ega qilib olish mumkin emas.
- `MAFIA_BOT_ENABLED=false`: Telegram polling sukutda o‘chiq.
- `MAFIA_ROOMS_ENABLED=false`: yangi xona va harakatlar hamda taymer worker’i sukutda o‘chiq; mahalliy xona sinovida true. Oldingi xona tarixini ko‘rish va chiqish saqlanadi.
- `MAFIA_PAYMENTS_ENABLED=false`: haqiqiy Stars invoice yaratish sukutda o‘chiq. Yoqilganda yangi bot worker va `MAFIA_SUPPORT_USERNAME` talab qilinadi.
- `MAFIA_MINI_APP_URL`: yangi Mafia Mini Appning HTTPS manzili; bot kabinet tugmasi uchun.
- `MAFIA_STATIC_DIR=web`: Mini App statik fayllari.
- Lokal HTTP: `127.0.0.1:8090`. Docker: `BIND_ADDRESS=0.0.0.0`, statik fayllar `/app/web`ga ko‘chiriladi.

Ega Telegram orqali Mini Appga kirgach profil pastida «Ega paneli» chiqadi. Admin paneli berilgan ruxsatlar bilan cheklanadi. Ega huquqi oddiy admin tomonidan o‘zgartirilmaydi. Muhim o‘zgarishlar sabab va so‘rov kaliti bilan yoziladi, takroriy yuborish qayta pul qo‘shmaydi. Bloklashdan oldin faol xonadagi foydalanuvchini chiqarish kerak; bu qolgan o‘yinchilarning hisob-kitobini to‘xtatib qo‘yishdan saqlaydi.

## Tekshiruv va qolgan ish

Doimiy qaydlar: [barcha talablar](docs/USER_REQUESTS.md), [bajarilgan ishlar](docs/WORK_LOG.md), [qolgan vazifalar](docs/NEXT_STEPS.md). Barcha hujjatlar uchun [indeks](docs/PROJECT_NOTES.md).

[Holat jadvali](docs/IMPLEMENTATION_STATUS.md), [sinovlar](docs/RUST_VALIDATION.md), [boshqaruv ruxsatlari](docs/ADMINISTRATION.md), [arxitektura](docs/ARCHITECTURE.md).

Hali tugallanmagan: Bunkerning to‘liq original katalogi, klassik Telegram guruhining to‘liq haqiqiy partiya QA si, Stars tarmoq/refund QA, haqiqiy ovozli qurilma QA, bezaklarni vizual solishtirish va to‘liq til variantlari. Majburiy obuna, broadcast navbati va premium guruh xaridi/2x mukofoti yozilgan va lokal SQL sinovidan o‘tgan. Original yopiq admin/ega paneli ko‘rilmagan. Yangi @Davragame_bot bilan /start, profil, rollar ro‘yxati va Komissar kartasi Telegramda tekshirildi. Neon va deploy tekshiruvi bajarilmagan. `gameplay_ready=false` yakuniy tayyorlik belgisi sifatida saqlanadi.

[Offline referens](docs/mafia-reference/MAFIA_BOT_TOLIQ_TOPLAM.html): 28 rasm va 34 rol kartalari. [Kartalar](docs/mafia-reference/role_cards.json), [katalog](docs/mafia-reference/catalog.json), [qaydlar](docs/mafia-reference/NOTES.md).

Mahalliy integration testlar faqat `postgresql://kx_test@127.0.0.1:55439/mafia_rust_20261231` fixture bazasiga ulanadi. `scripts/qa-preview.cjs` faqat localhost uchun soxta Telegram identifikatorli UI sinov vositasi; productionga chiqarilmaydi.

Lokal tekshiruvni takrorlash: PATHda Cargo va MSYS2 bo‘lsin, yuqoridagi `MAFIA_TEST_DATABASE_URL`ni fixture bazasiga sozlang va `./scripts/verify.ps1`ni bajaring. Skript SQL testlari tasodifan skip bo‘lib ketmasligi uchun URLni tekshiradi. U localizatsiya, codec, JS syntax, format, workspace test, strict Clippy va executable buildni bajaradi. Haqiqiy Telegram va Linux/deploy QA alohida qoladi.

Til matnlari va tekshirish tartibi [LOCALIZATION.md](docs/LOCALIZATION.md)da. Generated `web/i18n.js` JSON bilan mosligi `python scripts/build-i18n.py --check` orqali tekshiriladi.

Eski Django fayllari `work/archives/django-before-rust-20261231/`da. Faol backend Rust. KartaXona productioniga push/deploy, qayta ishga tushirish yoki baza migratsiyasi qilinmadi. Telegram outbox yozuvi takrorlanmaydi, ammo tashqi send bilan DB belgilash orasidagi uzilish xabar takror yetishiga olib kelishi mumkin.


21 modul switch va 24 delegatsiya huquqi yozilgan. Ovozli WebSocket, xona matnli suhbati, iqtisodsiz virtual mashq partiyasi va Savdogarning private Telegram qabul/rad tugmalari lokal sinovlardan o‘tgan. Bunker yangi muhitda 4 ta kuzatilgan kasbli starter katalogidan foydalanadi; 17 kishilik to‘liq original deck hali yo‘q. Qaytarish holatlari va cheklovlari [REFUNDS.md](docs/REFUNDS.md)da.

Manba ZIP: `python scripts/package-source.py`. Joylash tartibi va hali kerakli real muhit tekshiruvlari: [DEPLOY_HANDOFF.md](docs/DEPLOY_HANDOFF.md). ZIP mavjudligi productionga tayyorlik yoki joylanganlik tasdig‘i emas.
