# Qabul holati

Ushbu jadval yozilgan kod, lokal sinov va haqiqiy muhitni ajratadi. «Lokal o‘tdi» production yoki original bilan to‘liq birga-bir moslikni anglatmaydi.

| Talab | Dalil | Hozirgi holat |
|---|---|---|
| Rust backend | Workspace build, strict Clippy | O‘tdi |
| 34 rol | 44 core test ichidagi rol/ustuvorlik/private view testlari | Lokal o‘tdi; barcha original o‘zaro ta’sirlar tasdiqlanmagan |
| To‘liq Mafia partiyasi | SQL test va HTTP orqali 1 inson + 4 virtual, terminal viewni qayta o‘qish | Lokal o‘tdi |
| Bunker partiyasi | SQL va HTTP orqali 1 inson + 3 virtual; lost/survived, final snapshot regressiyasi | Lokal o‘tdi; katalog 4 kuzatilgan kasb bilan cheklangan |
| Guruhsiz Mini App xonasi | Xona create/join/action/bots/get, profil/sessiya | Lokal o‘tdi; haqiqiy HTTPS Telegram initData QA qolgan |
| Ega/admin cheklovi | 24 granular huquq, audit, revoke/ordinary denial testlari | Lokal o‘tdi |
| Modulni o‘chirish | 21 switch, yangi amal bloklanadi, eski partiya va receipt saqlanadi | SQL va bonus brauzer sinovi o‘tdi |
| Matnli chat | Auditoriya, night privacy, slow mode, mute/delete, duplicate, ikki hisobdagi tarix | SQL/HTTP o‘tdi; brauzerda yuborish va ikkinchi hisobdagi tarix ko‘rildi |
| Ovoz | Haqiqiy lokal WS, kanal/ruxsat, mute, disconnect, codec/VAD/resampling | Lokal o‘tdi; ikki qurilma mikrofoni/HTTPS QA qolgan |
| Savdogar | HTTP va Telegram bitta tranzaksiya, private offer, forged buyer, duplicate | Lokal o‘tdi; haqiqiy Telegram partiyasida QA qolgan |
| Iqtisod | Ledger/parallel idempotency, real balansga practice ta’sir qilmaydi | Lokal o‘tdi |
| Stars/refund | Buyurtma/grant/reservation/parallel confirm/huquq | Lokal o‘tdi; real pul ishlatilmagan, haqiqiy test va operator reconciliation qolgan |
| Liga/oila/referral/juftlik | SQL race, consent, limit, claim va mukofot testlari | Lokal o‘tdi; original Taqdir qoidasi noma’lum |
| Obuna/broadcast/premium | SQL/Bot API javob validatsiyasi, navbat, opt-out, parallel xarid; group premium/expired settlement va o‘zgarmas boshlang‘ich koeffitsient | Lokal o‘tdi; boshqaruv shakllari brauzerda ochildi; haqiqiy kanal/guruh/operator QA qolgan |
| Baza recovery | Fixture dump → yangi DB, migration 17, ledger balansi va JSON holati | Oxirgi natija: 329 xona, 1032 profil; 0 nomutanosib operation/invalid JSON; production backup testi emas |
| Haqiqiy yangi bot | Identity/getMe, polling lock; oldingi /start/34 rol/karta | Asosiy private chat tekshirilgan; to‘liq guruh partiyasi qolgan |
| Lokal restart | Faol xona yo‘q oldindan tekshirildi; yangi 8096 runtime migration 17/ready ok | O‘tdi |
| Manba ZIP | 117 fayl, allowlist, credentials/baza/KartaXona excluded, manifest, ZIP CRC | Yangi locale/test/hujjatlar bilan qayta yig‘ilgan source handoff; production-ready tasdig‘i emas |
| Docker/Linux | Alohida davra-mafia:local-qa build urinishi | Host xotirasi bosimi sabab to‘xtatildi; image/smoke hali tasdiqlanmagan |
| Deploy | Alohida Blueprint va handoff | Git remote/HTTPS/production deploy hali yo‘q |
| Til variantlari | 617 source kalit, 34 rol, Mini App/Telegram private, profil tilini saqlash; storage ikki holati va brauzer reload | Asosiy oqim o‘tdi; dinamik event va ayrim fragmentlar qolgan |
| Original to‘liq vizual/hidden parity | Saqlangan ekranlar va faktlar | Yopiq panel/to‘liq katalog yo‘q; 100% moslik da’vosi yo‘q |
| Eski Django o‘chirish | Arxivga chiqarilgan | O‘chirish automatic policy tomonidan bloklandi; arxiv saqlanmoqda |

Sinov umumiy soni: **73** (44 core + 15 server unit + 14 integration). Oldingi 71/15 integration sanog‘i arifmetik xato bo‘lgan; joriy natija cargo chiqishidan qayta sanaldi. Alohida HTTP oqimi va Node locale/codec tekshiruvlari bu sonning ichiga qo‘shilmagan. Kengaytirilgan room testi o‘sha bitta test ichida uch muhitni tekshiradi. Qolgan ishlar NEXT_STEPS.md, joylash DEPLOY_HANDOFF.md da.
