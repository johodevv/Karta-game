# Mafia Rust arxitekturasi

```text
mafiabot/
├── Cargo.toml / Cargo.lock
├── crates/mafia-core/src/
│   ├── catalog.rs          34 rol referensi va bot menyusi
│   ├── bunker.rs           Karta/vazifa ma’lumotidan ajratilgan Bunker mexanizmi
│   ├── city.rs             34 rolli holat mashinasi, maxfiy view, iqtisod effectlari
│   ├── city_tests.rs       Rol va recovery sinovlari
│   ├── shop.rs             Mahsulot/paket/yutuq katalogi
│   └── engine.rs           Eski 4 rolli mustaqil sinov prototipi
├── crates/mafia-server/
│   ├── src/
│   │   ├── main.rs         Identity/config, HTTP va alohida workerlar
│   │   ├── api.rs          Auth va ruxsatli REST endpointlar
│   │   ├── auth.rs         Telegram initData va server sessiyasi
│   │   ├── admin.rs        Ega, granular admin ruxsatlari, auditli amallar
│   │   ├── payments.rs     Server Stars buyurtma va tasdiqlangan to‘lov ledgeri
│   │   ├── profiles.rs     Profil va reyting
│   │   ├── economy.rs      Balans/ledger, do‘kon/o‘tkazma/VIP, idempotency
│   │   ├── rooms.rs        SQL lock, snapshot, timer, effect, final settlement va savdo
│   │   ├── room_game.rs    Mafia/Bunker adapteri va maxfiy view
│   │   ├── bunker_catalog.rs Versiyali ssenariy/kasb/karta/vazifa katalogi
│   │   ├── league.rs       Mavsum, oila, topshiriqlar, referral va haftalik settlement
│   │   ├── couples.rs      Opt-in, qidiruv quota/ledger, taklif/rozilik va ajralish
│   │   ├── groups.rs       Haqiqiy Telegram guruh vakolati va sozlamalar
│   │   ├── settings.rs     Liga/oila/juftlik konfiguratsiyasi
│   │   ├── telegram.rs     Izolyatsiyalangan Telegram menyu, profil va to‘lov worker’i
│   │   ├── telegram_games.rs Klassik guruh/private callback adapteri
│   │   ├── subscriptions.rs Majburiy obuna va revisionli a’zolik cache
│   │   ├── broadcast.rs    Qoralama, rozilik va xabar tarqatish navbati
│   │   ├── delivery.rs     Tranzaksiyali xabarlar, retry va umumiy cooldown
│   │   └── store.rs        Migratsiya va inbox/outbox
│   ├── migrations/         0001 asos; 0002 iqtisod; 0003 xona; 0004 admin; 0005 to‘lov; 0006 social; 0007 Bunker; 0008 savdo; 0009 guruh; 0010 Telegram xona; 0011 communications; 0012 cooldown
│   └── tests/              Haqiqiy lokal PG: postgres, economy, rooms, admin, payments, bunker, social, groups, trades, communications
├── web/                    index.html, style.css, app.js, admin.js, social.js
├── docs/mafia-reference/    Offline HTML, 34 karta, katalog, qaydlar
├── design-reference/       Original saqlangan ekranlar
├── scripts/                Referens builder va mahalliy QA proxy
└── work/archives/           Eski Django arxivi
```

HTTP → Telegram sessiyasini tekshirish → admin/ega ruxsati yoki xona a’zoligi → DB tranzaksiya → qator/foydalanuvchi locklari → core amal → iqtisod effectlari va snapshot birga commit.

Frontend balans yoki g‘olibni belgilamaydi. Barcha o‘yin snapshotlari ichki; API faqat viewer uchun `view()`ni beradi. Admin xonalar ro‘yxati ham yashirin rollar/snapshotlarni bermaydi. Bir nechta timer worker `FOR UPDATE SKIP LOCKED` bilan bir xonani ikki marta yechmaydi. Uzoq uzilishdan keyin bitta bosqich o‘tadi va navbatdagi bosqich uchun to‘liq yangi vaqt ajratiladi.

Ega identitysi faqat `MAFIA_OWNER_IDS`dan olinadi. Oddiy admin yozuvi owner huquqini yaratmaydi. Admin mutatsiyasi davomida uning ruxsat qatori locklanadi; bekor qilingan ruxsat keyingi so‘rovda rad qilinadi. Audit append-only, ledger har valyutada balanslangan. Mavjud KartaXona production alohida qoladi.

Bunkerning ssenariyga bog‘liq maxfiy vazifalari serverda tanlanadi; API faqat ssenariy nomi/matni va joriy ishorani beradi. To‘liq `tasks` lug‘ati yuborilmaydi. Xonaning versiyali katalogi va taymerlari yaratilganda muzlatiladi.


Yangi modullar: `voice.rs` — ruxsatli bounded WebSocket audio relay; `chat.rs` — saqlanadigan auditoriyali xona chati; `features.rs` — markaziy module switch; `robots.rs` — o‘z private viewidan qaror qiluvchi virtual mashq worker; `refunds.rs` — audited reservation va ehtiyotkor Stars refund navbati. Migratsiyalar 0013–0017. Frontend `voice.js`, `voice-worklet.js`, `chat.js` va ega/admin shakllari orqali ulanadi. Audio saqlanmaydi; matnli xabarlar bazada saqlanadi.
