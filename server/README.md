# KartaXona server

Rust’da yoziladigan o‘yin serveri, Telegram bot va qoidalar dvigateli. Qaror: [TZ K15 va 18-bo‘lim](../outputs/KartaXona-TZ.md).

## Tuzilma

| Papka | Vazifa | Holat |
|---|---|---|
| [crates/core](crates/core/README.md) | O‘yin qoidalari va bot: Bura, Durak | Tayyor, testlar bilan. Bura 2×2 qoldi |
| [crates/server](crates/server/README.md) | Axum + WebSocket: kirish, stollar, navbat, taymer, botlar, qayta ulanish. Telegram bot (webhook): /start, til, Mini App tugmasi, taklif havolalari | Tayyor, testlar bilan. Tanga tikish bor, Stars 10-bosqichda |
| [web](web/README.md) | Mini App: bosh menyu, stol ochish, kutish xonasi, Bura va 6 krit stoli, natija. Server o‘zi beradi | Tayyor: balans, kunlik sovg‘a, tikish, vazifalar, admin panel, liga, turnirlar. Yangi dizayn keyin |
| migrations | PostgreSQL: o‘yinchilar, hamyon, tanga daftari, muzlatilgan tikishlar | Tayyor: tanga daftari, adminlar, kanallar, o‘yinlar statistikasi, reyting va mavsumlar, turnirlar |

## Qurilish holati

| Bosqich | Natija | Holat |
|---|---|---|
| 1 | Bura qoidalari va seriya, testlar | Bajarildi |
| 2 | Bot uchun yurish tanlash (Bura, Durak) | Bajarildi |
| 2a | Bura 2×2 | Navbatda |
| 3 | Durak qoidalari (ustiga tashlash, o‘tkazish) | Bajarildi |
| 4 | Server: stol yaratish, qo‘shilish, WebSocket, holat versiyasi, qayta ulanish | Bajarildi |
| 5 | Tanga daftari: bonus, tikish muzlatish, bank, komissiya, aynan bir marta yozish | Tayyor |
| 6 | Telegram bot va Mini App kirishi (initData tekshiruvi) | Bajarildi: webhook, buyruqlar, «O‘ynash» tugmasi, `/start join_KOD` taklifi. Ishlashi uchun Render’ga `BOT_TOKEN` kerak |
| 7 | Mini App: dizayn prototipini serverga ulash | Bajarildi: Bura va 6 krit bot bilan va do‘stlar bilan to‘liq o‘ynaladi |
| 8 | Ligalar va mavsumlar | Bajarildi: Elo, 6 liga, 28 kunlik mavsum, mavsum mukofotlari |
| 9 | Turnirlar: tizim va foydalanuvchi turnirlari | Bajarildi: olimpiya tizimi, badal, sovrinlar, rasmiy va yopiq turnirlar |
| 10 | Stars xaridi: tanga, Premium, turnir chiptasi | Navbatda |
| 11 | Render + Neon’ga joylashtirish, UptimeRobot | Bajarildi: [DEPLOY.md](DEPLOY.md) |

## Ishga tushirish

Rust 1.87 yoki yangisi kerak.

```bash
cd server
cargo test
DEV_LOGIN=1 STATIC_DIR=web cargo run -p kartaxona-server
# http://localhost:8080/health, Mini App: http://localhost:8080/?dev=1:Ali
```

Joylashtirish: [DEPLOY.md](DEPLOY.md).

## Qoidalar

- Server hakam: kartani tarqatish, yurishni tekshirish va tanga hisobi faqat serverda.
- Har bir o‘yinchiga faqat o‘z qo‘li yuboriladi. Bot boshqalarning kartasini ko‘rmaydi.
- Tokenlar va parollar kodda ham, chatda ham saqlanmaydi. Ular hosting sozlamalarida turadi.
- Tanga haqiqiy pulga yoki Stars’ga qaytarilmaydi (TZ K16, K19).
