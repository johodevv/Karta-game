# KartaXona: dizayn ishining holati

Bu fayl dizayn ishini qaysi seans qayerda to‘xtatganini ko‘rsatadi. Har bosqichdan keyin yangilanadi.

## 2026-12-21 · yangi dizayn, 1-qism

Tarmoq: `claude/project-thread-idi077` (asosi `claude/rust-yadro`). PR: https://github.com/johodevv/Karta-game/pull/5 (`claude/rust-yadro` ga, birlashtirilmagan, deploy qilinmagan).

Manba: `outputs/KartaXona-dizayn-reja.md` (egasining javoblari bilan) va 249 ta skrinshot. Skrinshotlar bo‘yicha eslatmalar: `outputs/skrinshot-eslatmalar.md`. Skrinshotlarning o‘zi repoga qo‘shilmagan.

### Qilingani

| Bosqich | Holat | Nima |
|---|---|---|
| 0. Dizayn asoslari | tayyor | `server/web/art.js`: logo (4 maskot varianti), dumaloq nishon, 8 stol, 8 karta orqasi, belgilar. Hammasi o‘zimiz chizgan SVG. Ko‘rish sahifasi: `/design.html` |
| 1. Bosh sahifa | tayyor | Logo, «Bot bilan o‘ynash», «Onlayn», Bura/6 krit almashtirgich, tanga chipi, pastda dumaloq tugmalar (qoidalar, til, kod, kunlik sovg‘a, turnirlar, liga, vazifalar, admin) |
| 2. Onlayn zal | tayyor | Ikki ustun: ochiq stollar yoki turnirlar, liga reytingi (Bura/6 krit). Pastda yangilash, kod bilan kirish, katta yashil «Stol ochish» |
| 3. Stol ochish | tayyor | Bitta ekran: tikish surgichi, o‘yinchilar soni kartochkalari, katakchalar, jarima 6/8/12, «Stol ochish». Bot uchun ixcham «Tez o‘yin» oynasi |
| 4. Bura stoli | tayyor | Yotiq, firuza stol va medalyon, 2–4 kishilik o‘rinlar, raqib kartalari chetdan chiqib turadi, dasta va kozir o‘ng tepada, harakat tugmasi o‘ng pastda |
| 5. 6 krit stoli | tayyor | Xuddi shu uslub, kartani sudrab tashlash (yopishda juftlik ustiga), xato yurishda qizil izoh |
| 6. Oynalar | tayyor | Kutish xonasi (o‘rinlar, stol kodi, chaqirish), natija, pauza («Menyu»), hamyon, qoidalar |
| 7. Qolgan ekranlar | qisman | Vazifalar, liga, turnir, admin yangi ranglar va tugmalarda, lekin tuzilmasi eski (tik ro‘yxat) |

Tik telefon: hamma ekran ishlaydi, stolda «Telefonni yotqizing» ko‘rsatmasi chiqadi.

Testlar: `cargo test` 99 ta, hammasi o‘tdi. Server kodi o‘zgarmagan, faqat `server/web`.

### Hozircha tanlangan narsalar (egasi o‘zgartirishi mumkin)

- Logo: 4-variant «Qalqon» (hozirgi bot logosidan: to‘q ko‘k, oltin, qalqon). Boshqasini ko‘rish: `?logo=tulki`, `?logo=lochin`, `?logo=minor`.
- Standart stol: «firuza», karta orqasi: «girih».
- Kalendarda kun o‘tkazib yuborilsa hisob to‘xtab turadi (egasi 2026-12-21 da aytgan).

### Keyingi ishlar

1. 7-bosqichni tugatish: vazifalar va kunlik mukofot oynasi, liga, turnir qavsi, admin panel yotiq uslubda.
2. 8-bosqich, server: bezaklar do‘koni (stol, karta orqasi, koloda), daraja va tajriba (XP), o‘yin ichidagi chat, 30 kunlik kalendar (o‘tkazib yuborilsa to‘xtab turadi). Narxlar egasi bilan kelishiladi.
3. 9-bosqich: do‘kon, profil, kalendar va chat ekranlari; tanlangan bezak stol va kartalarda (`ART.apply(stol, orqa)`).
4. 10-bosqich: tarqatish va uchish animatsiyalari, ovoz, eski Telegram va sekin telefonlarda tekshiruv, `requestFullscreen`/`lockOrientation`.
