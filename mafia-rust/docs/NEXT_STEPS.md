# Qolgan ishlar va yakunlash mezonlari

## GitHub saqlash va Python davom ettirish

- [x] Rust manba kodi va MDlarni `mafia-rust/`ga ajratish; secret/runtime fayllarni chiqarib tashlash; manifest va compile assets/i18n/JS tekshiruvi.
- [ ] KartaXona development branchiga source/MD commitini push va remote refni tasdiqlash; live branchga tegmaslik.
- [x] User tanlagan Python fork `claude/oyinlar` readonly ko‘rildi; gateway yozilmagan, faol o‘yinlar memoryda ekanligi aniqlandi.
- [ ] «Deploylarni qil» deganda Pythonmi, faqat GitHubmi yoki ikkala servismi — javobga qarab ishni belgilash. Javobsiz Render/baza/token mutatsiyasi yo‘q.
- [ ] Rustga port bo‘yicha aniq topshiriq berilsa21/34rol va database/handler moslik jadvalini tuzish; savolning o‘zidan rewrite boshlamaslik.

## Ustuvor qaror — rollback bajarildi

2027-01-02 userning «tezda rollback qil» topshirig‘i bilan yangi UI olib tashlandi. `a281fb3` productionda live, app62 va health200 tasdiqlandi. Yangi UI deploy vazifasi bekor qilingan; yangi ruxsatsiz qayta chiqarmaslik. Qolgan UI vazifalar faqat alohida development branchda ko‘rib chiqiladi.

## Faol yangi bosqich — KartaXona tasdiqlangan maket implementatsiyasi

- [x] User rad etgan icon-onlyhub o‘rniga rasmli maket shell va entry-v4; legacy welcome-pickerni o‘chirish.
- [x] Cheklangan release: Bura/Durak faol; qolgan4Tez kunda/disabled.10Node regression va Chrome kirish/screensizeQA.
- [x] Joho workspace/servis/livecommit bilan readonlydeploypreflight.
- [x] UI43a37e4commit, review/livebranchga non-forcepush. Renderdep-dcsds5uc6qcc73b72nd0buildboshlandi.
- [x] Render `43a37e4` live; 11 asset/hash mos, health 200, error log 0, production dev-login rad etilgan. 4 faol stol handover bilan tiklangan. Cheklangan release haqiqiy `Kartaxona_bot` serveriga joylandi.
- [ ] Haqiqiy Android/iPhone orientation/keyboard/voice yakuniy qabuli va 12–36 karta DOM drag sinovlarini kengaytirish. Bu cheklovlar live health va maket tuzatishi sinovi bilan aralashtirilmaydi.

- [x] Productiondan ajratilgan `work/kartaxona-ui-next`, `codex/multigame-ui` branch.
- [x] 6o‘yin launcher va entry, card create-only setup, Do‘st create/code, persistent orientation asosiy kodi.
- [x] Portrait original-art table/fan/count/controls;1–36karta geometry va orientation unit regression5test.
- [x] Brauzerda4kishilik Durak bot stolini ochish. Bu live Telegram/mobil klaviatura QA emas.
- [x] Fresh first-login/reload, Bura team, Online list/new/private/code join va RU/EN asosiy lokal brauzer oqimlari.
- [ ] Oxirgi portrait spacing/count tuzatishlarini barcha mobil holatlarda qayta visual QA;320×568 screenshot/compositor nomuvofiqligini aniqlash. DOM overflow yo‘q, yakuniy visual pass emas.
- [ ]6pair/12markaziy karta va12–36private card drag/select; landscape visual regression, keyboard draft/resize va portrait320px short-height QA.
- [ ] Haqiqiy Android/iPhone Telegram keyboard/orientation va voice on/off sinovlari.
- [ ] Shaxmat/Shashka/Billiard engine va multiplayer adapterlari; mavjud Rust Mafiani xavfsiz identity/room bridge bilan ulash. Hozir entrylar mavjud, o‘yinlar ishlaydi deb ko‘rsatilmaydi.
- [ ] Mavjud economy/ligalar/turnir/admin/accessni saqlab yangi o‘yinlar bo‘yicha server ruxsatlari va recovery sinovlari.
- [ ] Yangi checkout build, staging qabul va keyin production deploy rejasi. Hozir push/deploy/restart yo‘q.

Yangilandi: 2027-01-02. Bajarilgan qismlar [WORK_LOG.md](WORK_LOG.md)da. Bu ro‘yxat to‘liq tayyorlikka qadar ochiq; foydalanuvchining «davom et» ko‘rsatmasi har safar qayta loyiha boshlashni anglatmaydi.

## Hozir davom etayotgan tekshiruv

- [x] User rad etgan private6+6 grid o‘rniga portrait v7 fan PNG yaratildi; yakuniy tasdiq yo‘q.
- [x] Bura/Durak entry-v4 PNGda game switch va count/team setup yo‘q; Liga/Turnirlar/Do‘kon ikkala orientation menyusida ko‘rinadi.
- [x] Bot yangi stol setupi / Onlayn room list / Do‘st create-or-code ekranlari creation-only sharti bilan PNGda ko‘rsatildi. Mavjud stol joinida setup yo‘q. UX_FLOW.md da oqim qayd qilindi.

- [x] Oxirgi scope tuzatishi: Bura/Durakning mavjud yotiq dizayni saqlanadi; yangi layout faqat tik ekran uchun. Landscape v5 taklifi qo‘llanmaydi.
- [x] Barcha6 o‘yin uchun stolga kirishdan oldingi PNG maketlari yaratildi (backendga ulanmagan).
- [x] Bura/Durak portrait v6 taklifi qayta ko‘rildi va user rad etgan grid private hand o‘rniga v7 fan PNG yaratildi. Tasdiq kutiladi; real gesture test hali yo‘q.
- [ ] Faqat Bura/Durak eski landscape stolini saqlagan holda chat + native keyboard real Android/iPhone QA; ORIENTATION_AND_KEYBOARD.md dagi mezonlar. Hozir tuzatish yozilmagan.

- [x] Yangi alohida KartaXona topshirig‘i: tik/yotiq menyu va birinchi tanlov/sozlamalarning ikki PNG konsepti yaratildi, docs/designs/kartaxona/ da saqlandi.
- [x] Launcher v1 uslubi user tomonidan ma’qullandi; qo‘shimcha bo‘limli hub v2, olti o‘yin ichki maketlari va karta UI v5 takliflari yaratildi. Versiya indeksi docs/designs/kartaxona/README.md da.
- [ ] Ichki maketlarning yakuniy tanlovi/tasdig‘idan so‘ng KartaXona implementatsiyasi uchun alohida scope ochish. Hozir raster maket; productionga tegilmaydi.

- [x] Workspace 73 test, strict Clippy va executable build. scripts/verify.ps1 to‘liq o‘tdi; keyingi premium test kengayishi ham alohida o‘tdi.
- [x] Yangilangan lokal @Davragame_bot worker’i 8096 portda qayta ishga tushdi. Telegramda 34 tugma, Komissar kartasi va rollar ro‘yxatiga qaytish tekshirildi.
- [x] Ega panelining subscriptions/broadcast/group-premium shakllari haqiqiy brauzerda ochilib tekshirildi. Xabar yuborilmadi; API/permission SQL sinovlari alohida o‘tdi.
- [ ] Haqiqiy yangi bot bilan xususiy guruhda lobby, private join, rol, callback, start/stop, vaqt va to‘liq partiyani sinash. Boshqa odamlarning guruhiga QA xabari yubormaslik.

## Hali yozilishi yoki tugallanishi kerak

- [x] Ovozli WebSocket transporti, ixtiyoriy mikrofon/tinglash, mute va bosqich maxfiyligi; lokal SQL/WS/codec sinovlari. Haqiqiy HTTPS va ikki qurilma mikrofoni yakuniy QA qatorida qoladi.
- [x] Matnli chat, auditoriya maxfiyligi, slow mode va mute/delete boshqaruvi; SQL sinovi va bitta brauzer hisobidan yuborish tekshirildi. Ikki brauzer/haqiqiy qurilma QA qolgan.
- [x] /bot, /max, /max_bunker, /settings, /top va /globaltop; lokal SQL/permission sinovi.
- [ ] Referensdagi rejalangan qabul /extend va qolgan buyruqlarni aniq qoidasi bilan solishtirish; oddiy lobby cheksiz bo‘lib qoladi.
- [x] Savdogarning private Telegram taklifini qabul/rad etish tugmalari; Mini App bilan bir xil atomar server tekshiruvi va SQL adapter sinovi. Haqiqiy Telegram partiyasi QA qolgan.
- [x] 617 UI/manba kaliti va 34 rolning ru/en JSON tarjimasi, Mini App til tanlash, Node VM render/source/escape va storage ochiq/yopiq testlari.
- [x] Rust i18n yordamchisi Telegram menu/private profil/do‘kon/rol javoblariga ulandi; profil tili va callback/ism saqlanishi SQL sinovidan o‘tdi.
- [x] Private room/Savdogar locale regressiyasi: ism, narx, callbacklar va maxfiy view saqlanishi.
- [x] Brauzerda uz → ru → en va reload orqali profil tili saqlanishi; storage unavailable Node VMda tekshirildi.
- [ ] Dinamik game-event, owner-custom Bunker katalogi va ayrim to‘ldirilgan admin/xona ekranlarining tarjimalarini tugatish; LOCALIZATION.md cheklovlarini yopish.
- [x] Bezakning profil/xonadagi rang va avatar ramkasi; VIP muddatini tekshirish. Originalning barcha animatsiya/effekti bilan vizual taqqoslash qolgan.
- [x] Stars refund so‘rovi/zaxira/navbat/tasdiq, ega/delegat paneli va lokal SQL sinovi.
- [ ] Haqiqiy to‘lov/refund test muhiti va tashqi refund/needs_review uchun support reconciliation. To‘lovlar o‘chiq.
- [ ] Uzoq/60 soniyalik uzilish, AFK, qayta ulanish va to‘liq partiyalarni foydalanuvchi oqimida yakuniy sinash.
- [ ] Ega/admin panelida yangi tugallangan har bir modul uchun nazorat va granular huquqlarni qo‘shish, ruxsatni bekor qilish amalda darhol ishlashini tekshirish.

## Referensdan olinishi yoki solishtirilishi kerak

- [ ] Bunkerning barcha original kasb/vakolat/karta qiymatlari va ssenariy vazifalari. Hozir qisman kuzatilgan ma’lumot bor; synthetic QA deck production originali sifatida qo‘yilmagan.
- [ ] Barcha 34 rolning o‘zaro harakat ustuvorligi, standart tarkib, tenglik va AFK qoidalarini faol original partiyalar bilan solishtirish.
- [ ] Savdogarda olmosdagi 50% narxning yaxlitlanishi, «Taqdir» juftlik qoidasi va boshqa yashirin qoidalarni aniqlash.
- [ ] Originalning yopiq admin/ega paneli bilan aynan moslik: faqat ochiq UI orqali uning ichki barcha funksiyalarini tasdiqlab bo‘lmaydi. Zarur dalil yoki qo‘shimcha foydalanuvchi talabi bo‘lmasa taxminni fakt deb yozmaslik.
- [ ] Original Mini App ekranlarini barcha holatlarda vizual solishtirish; nom/logo istisnosidan tashqari farqlar ro‘yxatini tugatish.
- [ ] Django arxivi holatini yakuniy tozalashda foydalanuvchining «o‘chir» talabi bilan mos yakunlash. Hozir faol backenddan chiqarilgan, fayllar arxivda saqlangan.

## Haqiqiy muhit va topshirish

- [ ] Yangi Mafia uchun HTTPS Mini App manzili; `MAFIA_MINI_APP_URL`, Telegram domeni va haqiqiy initData bilan kirish sinovi. Hozir lokal HTTP ishlayapti, foydalanuvchining Telegramida Mini App tugmasi uchun yetarli emas.
- [ ] Haqiqiy kanal a’zoligi bilan obuna: a’zo bo‘lmagan/a’zo/chiqib ketgan holatlar, bot admin vakolati va API xatosi.
- [ ] Nazorat ostidagi faqat QA qabul qiluvchilarda broadcast draft/start/pause/cancel/opt-out va retry sinovi. Ommaviy foydalanuvchilarga sinov xabari yubormaslik.
- [x] Oddiy/premium/muddati tugagan guruh uchun qo‘shimcha SQL settlement: g‘olib 10/20 SC, guruh ishtiroki 2/4 SC; partiya paytida premium o‘zgarsa boshlanishdagi koeffitsient saqlanadi. Qayta tick qayta mukofot bermaydi.
- [ ] Shu premium oqimini haqiqiy Telegram guruh partiyasida tekshirish.
- [x] Lokal fixture backup/restore va ledger/JSON tekshiruvi.
- [x] Yangilangan 117 faylli maxfiy qiymatlarsiz source ZIP, manifest va CRC; deploy-ready deb belgilanmagan.
- [x] Yangi lokal Mafia runtime restart, migration 17 va readiness QA; faol partiya yo‘qligi oldindan tekshirildi.
- [ ] Production backup/recovery rejasi; KartaXona bazasiga ulanmaslik.
- [ ] Docker build va alohida deploy konfiguratsiyasi; yangi bot uchun alohida Neon/Render muhiti. Amaldagi holat lokal; productionga joylandi deb aytilmaydi.
- [ ] To‘liq ishlaydigan modul jadvali, qolmagan placeholderlar, barcha zarur testlar va yakuniy qabul ssenariylari bilan foydalanuvchiga topshirish.

- [x] 21 modulni alohida yoqish/o‘chirish, 24 admin huquqi; boshlangan partiya/reconnectni saqlash.
- [x] Kuzatilgan 4 kasbli Bunker starter katalogi; bir inson va uch virtual ishtirokchili to‘liq SQL partiya.
- [x] Bunker final qur’a snapshot recovery regressiyasi tuzatildi.

## Bajarilgan asoslar

- [x] Rust workspace va 34 rol engine.
- [x] SQL snapshot/recovery va maxfiy view.
- [x] Profil, iqtisod, do‘kon, bonus, transfer, VIP va yutuqlar serveri.
- [x] Liga, oila, referral, haftalik mukofot va rozilikli juftliklar serveri.
- [x] Bunker engine va katalog import/boshqaruvi; to‘liq original deck bundan mustasno.
- [x] Ega/admin paneli va 24 alohida huquq; immutable audit.
- [x] Klassik Telegram adapterining asosiy oqimi va lokal SQL testlari.
- [x] Majburiy obuna hamda broadcast server/navbat/boshqaruvi.
- [x] Premium xaridi va boshlanishda saqlanadigan guruh mukofot koeffitsienti.
- [x] Yangi bot tokeni, identity tekshiruvi, alohida lokal baza va haqiqiy Telegram /start/rol kartasi sinovi.
- [x] Talablar, ish jurnali va qolgan vazifalarni Markdown orqali davomli saqlash.


HTTP oldingi QA: chat/moderatsiya, owner/ordinary, to‘liq Bunker va Mafia practice, terminal recovery va balans/statistika saqlanishi o‘tdi. Yangi locale o‘zgarishidan keyin qayta tekshiruv kutilmoqda.

Docker image qurilishi xotira bosimi sabab to‘xtatildi; image/smoke hali tasdiqlanmagan. Boshqa dasturlarni yopmasdan davom ettirish uchun yetarli xotirali build muhiti kerak.
