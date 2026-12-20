# KartaXona server

Rust’da yoziladigan o‘yin serveri, Telegram bot va qoidalar dvigateli. Qaror: [TZ K15 va 18-bo‘lim](../outputs/KartaXona-TZ.md).

## Tuzilma

| Papka | Vazifa | Holat |
|---|---|---|
| [crates/core](crates/core/README.md) | O‘yin qoidalari va bot: Bura, Durak | Tayyor, testlar bilan. Bura 2×2 qoldi |
| [crates/server](crates/server/README.md) | Axum + WebSocket: kirish, stollar, navbat, taymer, botlar, qayta ulanish | Tayyor, testlar bilan. Tikish 5-bosqichda |
| crates/bot | Teloxide: /start, til, Mini App tugmasi, taklif havolalari, Stars to‘lovi | Rejada |
| migrations | PostgreSQL: hisoblar, tanga daftari, liga, turnir | Rejada |

## Qurilish holati

| Bosqich | Natija | Holat |
|---|---|---|
| 1 | Bura qoidalari va seriya, testlar | Bajarildi |
| 2 | Bot uchun yurish tanlash (Bura, Durak) | Bajarildi |
| 2a | Bura 2×2 | Navbatda |
| 3 | Durak qoidalari (ustiga tashlash, o‘tkazish) | Bajarildi |
| 4 | Server: stol yaratish, qo‘shilish, WebSocket, holat versiyasi, qayta ulanish | Bajarildi |
| 5 | Tanga daftari: bonus, tikish muzlatish, bank, komissiya, aynan bir marta yozish | Navbatda |
| 6 | Telegram bot va Mini App kirishi (initData tekshiruvi) | initData tekshiruvi bajarildi, bot navbatda |
| 7 | Mini App: dizayn prototipini serverga ulash | Navbatda |
| 8 | Ligalar va mavsumlar | Navbatda |
| 9 | Turnirlar: tizim va foydalanuvchi turnirlari | Navbatda |
| 10 | Stars xaridi: tanga, Premium, turnir chiptasi | Navbatda |
| 11 | Render + Neon’ga joylashtirish, UptimeRobot | Docker va qo‘llanma tayyor: [DEPLOY.md](DEPLOY.md) |

## Ishga tushirish

Rust 1.87 yoki yangisi kerak.

```bash
cd server
cargo test
DEV_LOGIN=1 cargo run -p kartaxona-server   # http://localhost:8080/health
```

Joylashtirish: [DEPLOY.md](DEPLOY.md).

## Qoidalar

- Server hakam: kartani tarqatish, yurishni tekshirish va tanga hisobi faqat serverda.
- Har bir o‘yinchiga faqat o‘z qo‘li yuboriladi. Bot boshqalarning kartasini ko‘rmaydi.
- Tokenlar va parollar kodda ham, chatda ham saqlanmaydi. Ular hosting sozlamalarida turadi.
- Tanga haqiqiy pulga yoki Stars’ga qaytarilmaydi (TZ K16, K19).
