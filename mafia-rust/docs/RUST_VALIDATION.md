# Rust tekshiruv natijalari

2027-01-01 UTC. Bu hujjat yozilgan kodning tekshiruvlarini qayd qiladi, original botga to‘liq moslikni tasdiqlamaydi.

## O‘tgan tekshiruvlar

- 34 rolli city engine va eski prototip bilan 33 core testi o‘tdi. Grinch o‘g‘irlagan himoya shu tunda faollashmasligi va Skip oldingi hujumni bekor qilishi uchun alohida regression test bor.
- Bunker core uchun 9 qo‘shimcha test o‘tdi: kartalar maxfiyligi, kuniga bitta karta, auto-reveal, yashirin ovoz, tenglik → revote → qur’a, eng arzon mos himoya va tur/o‘yin limiti, mutaxassis yoki jins yo‘qolishidagi mag‘lubiyat, to‘liq sintetik partiya va snapshot tiklash. Faqat ochiq qoidalar tekshirildi; original karta katalogi hali berilmagan.
- Auth/API/Telegram shell: 5 tarmoqsiz test.
- Haqiqiy mahalliy PostgreSQL: inbox/outbox, iqtisod, xonalar, boshqaruv, Stars, Bunker, ijtimoiy modullar, guruhlar va Savdogar uchun 9 integration test. Ular ichida ko‘plab atomarlik, balans, ruxsat va parallel so‘rov tekshiruvlari bor.
- Owner/admin: oddiy odamning o‘zini ega qilish urinishlari rad; admin o‘z ruxsatini oshira olmaydi; ruxsat bekor bo‘lishi eski bearer sessiyada ham kuchga kiradi; economy.manage users.read’ni yashirincha bermaydi; duplicate balans tuzatishi bir marta; yetarli bo‘lmagan debet to‘liq rollback; ban sessiyani bekor qiladi; audit UPDATE/DELETE rad.
- Xonalar: parallel join/tick, maxfiy rol filtri, boshlash huquqi, current revision, bir martalik himoya sarfi va yakun, minimal vaqt/faollik mukofoti, balanslangan ledger. Bitta o‘yinchini admin chiqarishi qolgan lobby a’zolarini chiqarmaydi.
- `node --check web/app.js`, `node --check web/admin.js`: o‘tdi.
- Oldingi bosqichda butun workspace bo‘yicha 59 test o‘tdi: 43 core, 7 auth/API/Telegram/guruh unit, 9 haqiqiy lokal PostgreSQL integration. Ssenariyga bog‘liq vazifa o‘zgarishidan keyin Bunker integration yana o‘tdi; strict Clippy butun workspace/all-targets uchun o‘tdi. Uchala JS fayl syntax tekshiruvi ham o‘tdi.

## Stars integratsiya sinovi

Boshqa payer, valyuta yoki summa rad qilindi. Parallel va takroriy tasdiq bitta grant berdi. Bir charge IDni ikkinchi orderga ishlatish rollback bo‘ldi. Checkoutdan keyin bloklangan hisobga to‘langan paket yetkazildi, hisob ochilmadi. Public HTTP fulfillment endpoint yo‘q. Haqiqiy Telegramga invoice so‘rovi yuborilmadi; aktivatsiya sukutda o‘chiq. Asos: [Telegram Stars](https://core.telegram.org/bots/payments-stars), [Bot API](https://core.telegram.org/bots/api#createinvoicelink).

## Brauzerdagi kuzatilgan QA

Mahalliy Rust 127.0.0.1:8095 va faqat mahalliy fixture proxy 127.0.0.1:8087. Telegram SDK o‘rniga o‘zimizning soxta ID/token bilan initData fixture qo‘yildi; haqiqiy botga so‘rov yuborilmadi.

Ega paneli ochildi, admin ruxsat checkboxlari va xonalar sozlamalari ko‘rindi, hisob ID orqali izlandi, soxta 9001001 hisobiga 25 virtual SC qo‘shildi va audit yozuvi ko‘rindi. Oddiy 9001002 hisobida ega paneli yo‘q. Yopiq Mafia xonasi yaratildi va kod bilan ikkinchi fixture hisob kirdi. Non-owner start tugmasi tuzatilib qayta yuklash bilan tekshirildi: oddiy odamda tugma yo‘q. To‘liq sahifa qayta yuklangach «Jonli»ga kirish ayni xona kodi va 2/5 qatnashchini bazadan tikladi. Ega panelining mustaqil balans/VIP va o‘yin boshqaruvi shakllari ham ochildi. Maxsus rol harakatlari shakllari faol partiyada yakuniy browser sinovidan o‘tkazilishi kerak.

Barcha SQL testlar qat’iy `postgresql://kx_test@127.0.0.1:55439/mafia_rust_20261231` fixture URLini tekshiradi. Neon/KartaXona bazasi ishlatilmagan.

## Chegaralar

Oldingi fixture bosqichida haqiqiy Telegram tokeni ishlatilmagan; yangi bot sinovi pastdagi Davragame bo‘limida qayd etilgan. Original Bunkerning 4 va 11 kishilik xususiy virtual partiyalari oxirigacha kuzatildi (mag‘lubiyat va g‘alaba); yopiq admin/ega ichki ekranlari ko‘rilmagan. Bunker server va Mini Appga ulangan, lekin original deck qisman. Stars invoice/SDK tarmog‘i, refund, ovozli transport, klassik Telegram guruh partiyasi, Docker build va deploy tasdiqlanmagan. Frontendning hamma bo‘limi hali ishlamaydi.

Offline HTML referens: 28 ichki rasm, 34 karta; oxirgi generator hajmi 4 592 513 bayt. `card_verified=true` karta matni ko‘rilganini, `mechanics_verified=false` amaldagi o‘zaro ta’sirlar hali solishtirilmaganini bildiradi.


## Liga, juftliklar, guruhlar va Savdogar

Juftlik testlari: opt-in yo‘q hisob rad, 3 bepul qidiruv, bir kalit bilan parallel keyingi pulli qidiruvda bitta olmos, nomzod bo‘lmagan IDga taklif rad, boshqa hisob qabul qila olmaydi, ikki parallel qabuldan bitta juftlik. Oila testlari: eski natija yangi oilaga ko‘chmaydi, rahbar almashadi, admin nom/yopish ishlaydi. Claim bir marta. Referral 25 SC qayta login bilan takrorlanmaydi. Haftalik parallel to‘lov bitta mukofot; ledger balanslangan.

Guruh testlari: cached admin yozuvi o‘zi ruxsat bermaydi; groups.manage berilishi/olib qo‘yilishi har so‘rovda kuchga kiradi; audit bir marta; boshqa users.read huquqi avtomatik berilmaydi. Savdogar: mablag‘siz xarid rollback, begonaga rad, parallel qabulda bir yechim va buyum, seller narx +5 SC, rad etilgan taklif keyin sotilmaydi.

Brauzer: 9001001 va 9001003 fixture hisoblari opt-in, taklif va qabul orqali juftlik tuzdi. Oila yaratildi, ikkinchi hisob kirdi, ega panelidan nom yangilandi va yangi nom ikkinchi hisobda ko‘rindi. Ega Bunker 35/45/35/20 taymerlarini va liga limit/narx shakllarini ko‘rdi. Bular localhost fixture, haqiqiy Telegram foydalanuvchilari emas.

Bunker browser QA: ega panelidan aniq «synthetic local QA» katalog saqlandi. 9001005–9001008 xususiy CF7BF1BC xonasiga kirdi; 4/4 da avtomatik boshlandi; to‘qqiz shaxsiy karta, boshqalarning faqat ochiq kartalari ko‘rindi. 9001008 vakolatini ochdi; qayta yuklagach ayni karta va xona tiklandi, ikkinchi ochish tugmalari yo‘q edi. Ega katalogni null/o‘chiq holatga qaytarganidan keyin boshlangan xona davom etdi. Xona egasi muhokamadan erta ovozga o‘tdi.

CF7BF1BC brauzer sinovi to‘liq tugadi: birinchi va ikkinchi turda yashirin ovoz saqlandi, ikki tirik ishtirokchi bilan Survived yakuni keldi. Sahifa qayta yuklangach 9001005 profilida 1 o‘yin, 1 g‘alaba, 10 XP, 1 ball va 1 yutuq ko‘rindi. SC mukofoti olinmadi: faqat ikki distinct hisob mazmunli tanlov qildi, 4 faol tanlov sharti bajarilmadi. Bu oddiy statistika va hisoblanadigan liga/mukofot o‘rtasidagi farqni ham tekshiradi. Browser synthetic katalogi keyin null/o‘chiq holatga qaytarildi; original to‘liq katalog deb qoldirilmadi. Ega auditida ikkala o‘zgarish saqlandi.


## Davragame va communications yangilanishi

64 test: 43 core, 10 server unit, 11 lokal PostgreSQL integration. Kanal revision cache invalidatsiyasi, obuna Bot API yo‘q bo‘lsa fail-closed, broadcast draft/huquq/pauza/opt-out/cancel, Unicode uzun xabarlar, parallel premium xaridi va bot retry_after umumiy backoff tekshirildi. Strict Clippy va uchala JS fayl syntax tekshiruvi o‘tdi.

Yangi bot @Davragame_bot, ID 8832570229: getMe va bo‘sh webhook tasdiqlandi. Alohida lokal mafia_davragame_local bazasi yaratildi; owner ID 8430652870. /start/profil, Rollar va /role_commissioner haqiqiy Telegram brauzerida ochildi. Haqiqiy to‘lov yoki ommaviy broadcast yuborilmadi. Mini App HTTPS manzili yo‘q; bu production deploy hisoblanmaydi.

Rol tugmalari o‘zgarishidan keyin ham 64 test va strict Clippy qayta o‘tdi. Haqiqiy Telegramda 34 tugmali ro‘yxat → Komissar → Rollarga qaytish tekshirildi. Worker 8096 portda yangilangan versiyada qayta ishga tushdi.


## Migration 17 va lokal HTTP yakuniy oqimi

71 test (44 core, 12 server unit, 15 integration) refund/readiness o‘zgarishlaridan keyin o‘tdi. Strict Clippy, executable build, barcha web JS syntax va ovoz codec/resampling testlari o‘tdi. Payment integration endi refund ruxsati/reservation/parallel tasdiqni ham tekshiradi; haqiqiy pul ishlatilmagan.

scripts/test-http-flow.cjs faqat 8095 va Mafia QA brand/fake token fixture’iga ulangan. Ikki profil chat tarixi/duplicate/moderatsiya; admin katalog importi; 4 kishilik Bunker va 5 kishilik Mafia virtual partiyalari finishedgacha; terminal restore; balans/statistika o‘zgarmasligi tekshirildi. Sozlamalar qaytarildi. Bunkerning lost va survived natijalari kuzatildi. Bu API/worker sinovi, physical mikrofon yoki haqiqiy Telegram guruh sinovi emas.

8096 yangi Mafia runtime migration 17 bilan /health/ready ok. Yangilash oldidan uning bazasida faol xona va ishtirokchi yo‘qligi tekshirildi. Tokenlar test/hisobotga yozilmadi.

## 2027-01-02 — til va yakuniy lokal tekshiruv

scripts/verify.ps1 to‘liq o‘tdi: 44 core + 15 server unit + 14 integration = 73 test; Rust format, strict Clippy, executable build, barcha JS syntax, 617 locale source kaliti/34 rol va ovoz codec/resampling. Oldingi 71/15 integration sanog‘i xato bo‘lgan; joriy sonlar cargo chiqishidan olingan. SQL testsiz/skip bo‘lgan natija bu dalilga kirmaydi: fixture URL tekshirilgan va PostgreSQL ishlagan.

Telegram til testi profilga saqlangan ru/en, private profil/rol, ism ichidagi {id}, unchanged callback/web_app URL va bloklangan hisobning to‘lov supportini tekshirdi. Yangi private prompt testi rus/ingliz rol, teammate ismi, Savdogar narxi va qabul/rad authority callbacklarini tekshirdi. Node VM storage mavjud/bloklangan ikkala holatda reload talab qilmaydi, userdata va HTML escaping saqlanadi.

Haqiqiy brauzerdagi faqat lokal QA hisobi uz → ru → en saqlandi; reload ruscha holatni tikladi va inglizcha save tasdiqlandi. Keyingi profil fragmentlari tuzatilib inglizcha matn qayta ko‘rildi. Ega paneli required subscriptions/broadcasts/group-premium shakllari ochildi. Haqiqiy Telegram initData yoki tashqi foydalanuvchilarga xabar yuborish bajarilmadi. To‘ldirilgan ayrim admin/xona matnlari va game-eventlar hali to‘liq tarjima emas.

HTTP to‘liq oqimi yana o‘tdi: Bunker survived va Mafia finished, virtual practice real balans/statga ta’sir qilmagan; chat duplicate/mute, ordinary/owner, katalogni tiklash va terminal recovery. Keyingi kengaytirilgan room integration uch to‘liq partiyada Mini App ordinary, premium group va expired group settlementni tekshirdi: premium g‘olib 20/ishtirok 4 SC, oddiy guruh 10/2 SC; boshlangandan keyingi premium status o‘zgarishi natijani qayta narxlamaydi. Birinchi noto‘g‘ri test kutilmasi tuzatildi, biznes kodi o‘zgarmadi; test va strict Clippy qayta o‘tdi.

Fixture recovery: migration 17, 329 xona, 1032 profil, 0 unbalanced operation, 0 invalid JSON snapshot. Yangi bot lokal 8096 ready ok. Docker/Linux image, HTTPS deploy, physical ikki qurilma ovozi va haqiqiy pul sinovlari hali bajarilmagan.
