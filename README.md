# KartaXona

Telegram Mini App uchun Bura va 6 Krit / Durak loyihasi.

Hozirgi holat — dizayn prototipi, texnik topshiriq, ilovalar tahlili va Rust’dagi o‘yin qoidalari dvigatelining birinchi qismi (Bura). Telegram bot, o‘yin serveri, jonli multiplayer va to‘lovlar hali ulanmagan. Qurilish holati [server/README.md](server/README.md) da.

## Ko‘rish

[Interaktiv dizayn](outputs/KartaXona-dizayn/index.html) faylini brauzerda oching. O‘yin telefonni yotiq tutib o‘ynaladi. Tik holatda aylantirish ko‘rsatmasi chiqadi.

Mahalliy HTTP server orqali ham ochish mumkin.

```powershell
python -m http.server 8765 --bind 127.0.0.1 --directory outputs/KartaXona-dizayn
```

Brauzerda http://127.0.0.1:8765 manzilini oching.

## Hujjatlar

- [Texnik topshiriq](outputs/KartaXona-TZ.md)
- [Suhbat va qarorlar tarixi](SUHBAT-VA-QARORLAR.md)
- [Loyiha papkasi qo‘llanmasi](LOYIHA-QOLLANMA.md)
- [Burkozel tahlili](outputs/Burkozel-tahlil.md)
- [Durak tahlili](outputs/Durak-tahlil.md)
- [Dizayn yo‘riqnomasi](outputs/KartaXona-dizayn/README.md)

## Ko‘rinish

![Bosh menyu](outputs/KartaXona-dizayn/desktop.png)
![O‘yin stoli](outputs/KartaXona-dizayn/oyin-stoli.png)

## Tuzilma

- outputs/KartaXona-dizayn — amaldagi Burkozel uslubidagi prototip, 36 ta SVG karta va fonlar.
- work/dizayn-qa — brauzer tekshiruvlari, dalillar va dizayn surati tarixi.
- work/dizayn-v1 — rad etilgan dastlabki ko‘rinish kodi.
- server — Rust: qoidalar dvigateli (crates/core), keyin server va bot.
- work/Dasta — dastlabki Python qoralamasi, yakuniy server emas.

BOSHLASH.html lokal papkada yo‘lko‘rsatkichni ochadi. Raqib ilovalarning telefon suratlari repodan olib tashlangan: ularda haqiqiy o‘yinchilarning ismlari va balanslari bor edi. Kuzatuv natijalari tahlil fayllarida yozilgan.

## Rejalashtirilgan texnologiyalar

Rust, Tokio, Axum, PostgreSQL, TypeScript va React. Hozirgi mustaqil prototip HTML/CSS/JavaScript’da.

## Grafik manbalar

Klassik SVG kartalar manbasi va mualliflari [assets/cards/SOURCE.md](outputs/KartaXona-dizayn/assets/cards/SOURCE.md) ichida. Yangi fonlarning yaratish promptlari [GENERATED-ASSETS.md](outputs/KartaXona-dizayn/assets/GENERATED-ASSETS.md) ichida. Uchinchi tomon grafikalarining asl manba va litsenziya yozuvlari saqlangan.
