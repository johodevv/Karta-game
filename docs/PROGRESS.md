# KartaXona: dizayn ishining holati

Bu fayl dizayn ishini qaysi seans qayerda to‘xtatganini ko‘rsatadi. Har bosqichdan keyin yangilanadi.

## 2026-12-21 · yangi dizayn, 1-qism

Tarmoq: `claude/project-thread-idi077` (asosi `claude/rust-yadro`). PR: https://github.com/johodevv/Karta-game/pull/5 (`claude/rust-yadro` ga, birlashtirilmagan, deploy qilinmagan).

Manba: `outputs/KartaXona-dizayn-reja.md` (egasining javoblari bilan) va 249 ta skrinshot. Skrinshotlar bo‘yicha eslatmalar: `outputs/skrinshot-eslatmalar.md`. Skrinshotlarning o‘zi repoga qo‘shilmagan.

### Qilingani

| Bosqich | Holat | Nima |
|---|---|---|
| 0. Dizayn asoslari | tayyor | `server/web/art.js`: logo (4 maskot, egasi **Qalqon**ni tanladi), dumaloq nishon, 8 stol, 8 karta orqasi, belgilar. Ko‘rish: `/design.html` |
| 1. Bosh sahifa | tayyor | Logo, «Bot bilan o‘ynash», «Onlayn», Bura/Durak, tanga, profil va daraja, pastda dumaloq tugmalar (qoidalar, til, kod, ovoz, kalendar, do‘kon, turnirlar, liga, vazifalar, admin) |
| 2. Onlayn zal | tayyor | Ochiq stollar yoki turnirlar, liga reytingi, «Stol ochish» |
| 3. Stol ochish | tayyor | Bitta ekran: tikish surgichi, o‘yinchilar soni, katakchalar, jarima 6/8/12. Bot uchun «Tez o‘yin» |
| 4. Bura stoli | tayyor | Yotiq, 2–4 kishi, raqib kartalari chetdan, dasta va kozir, harakat tugmasi |
| 5. Durak stoli | tayyor | Sudrab tashlash, xato yurish izohi |
| 6. Oynalar | tayyor | Kutish xonasi, natija (daraja va XP chizig‘i), pauza, hamyon, qoidalar |
| 7. Qolgan ekranlar | tayyor | Vazifalar (kalendar bilan), liga, turnir: yotiqda ikki ustun. Admin: chatni yopish/ochish |
| 8. Server | tayyor | `progress.rs`: 30 kunlik kalendar (kun o‘tkazilsa to‘xtab turadi, 30-kuni `back:tun`), do‘kon (`shop`, `buy`, `equip`), daraja va XP (yangi darajada `level` tanga), stol chati (`chat`, soniyasiga 1, so‘kinish yopiladi, `admin_chat_ban`). Migratsiya `20261223000001_progress.sql` |
| 9. Yangi ekranlar | tayyor | Kalendar oynasi, do‘kon va profil, chat paneli va pufakchalar. Tanlangan stol va karta orqasi stolda ko‘rinadi |
| 10. Jilo | qisman | Tarqatish va yurish animatsiyalari, ovozlar (WebAudio, fayl yo‘q), ovozni o‘chirish. Telegram `requestFullscreen`/`lockOrientation` hali yo‘q |

Testlar: `cargo test` 103 ta, hammasi o‘tdi; `cargo clippy` va `cargo fmt` toza. Ekranlar headless Chromium’da 780×360 va 360×740 o‘lchamda tekshirildi.

### Egasi bilan kelishiladigan narsalar (hozircha taklif)

- Kalendar: 1-kun 500, har kuni +50, 7/14/21-kun 2 000/3 000/4 000, 30-kun 7 500 va «Tun» karta orqasi.
- Stollar: Zumrad 5 000, Anor va Tun 8 000, Yong‘oq 12 000, Qum 15 000, Binafsha 20 000; Kumush faqat mukofot.
- Karta orqalari: Ko‘k girih 3 000, Ikat va Atlas 5 000, Suzani 8 000, Olmos 10 000, Yo‘l-yo‘l 12 000; Tun faqat kalendar.
- Daraja: 2-daraja 100 XP, 3-daraja 300, 4-daraja 600 …; yangi darajada 500 × daraja tanga. O‘yin uchun: odamlar bilan 20/40 va tikishga qarab +20 gacha; bot bilan o‘yin tajriba bermaydi (egasining qarori, 2026-12-21).

### Keyingi ishlar

1. Haqiqiy Telegram’da sinash (Android va iPhone), `requestFullscreen` va `lockOrientation`.
2. Kolodalar (karta yuzi): hozir bitta koloda bor; yangi koloda uchun 36 ta karta chizish kerak.
3. Liga va turnir mukofotiga `table:kumush` berish (hozir katalogda bor, berilmaydi).
4. Narxlar egasi bilan kelishilgach `progress.rs` dagi sonlarni o‘zgartirish.

- 2026-12-21: PR #5 va #8 birlashtirildi, Render deploy dep-dckcm68473hc73du4j0g ishlayapti. #8: Cache-Control no-cache va Mini App manziliga ?v=<commit> (Telegram eski sahifani keshdan ochmasin).
- 2026-12-21: tekshiruvdan keyingi dizayn tuzatishlari: bosh sahifadagi bezak karta logoni yopmaydi; stoldagi maslahat yozuvi to'q fonli yorliqda (raqib kartalari ustida ham o'qiladi); bosilmaydigan tugmalar shaffof emas (orqasidan gul ko'rinmaydi); do'kon yotiq ekranda ixcham (profil bir qatorda, bezak nomlari va tugmalari birinchi ekranda).
- 2026-12-21: bot bilan o'yin endi tajriba bermaydi (egasining qarori): aks holda bot bilan o'ynab daraja mukofoti orqali cheksiz tanga yig'ish mumkin edi.
- 2026-12-21: egasining qarori: «6 krit» nomi hamma joyda «Durak» bo'ldi (Mini App, bot matnlari, hujjatlar).
- 2026-12-21: egasining talabi bilan qayta dizayn: yorqinroq ranglar va stollar, glassmorfizm (tutunli shisha panellar, oynalar, tugmalar), minimalistik tugmalar. Bosh sahifada 10 ta tugma o'rniga 5 ta (kalendar, do'kon, turnir, liga, vazifalar) va bitta «Sozlamalar» (til, ovoz, qoidalar, kod bilan kirish). Stolda yon tugmalar olib tashlandi: karta bosib/yana bosib yoki sudrab yuriladi; Burada kesgan karta ustiga, yopgan tagiga tushadi. Tik holatda ham o'ynash mumkin («telefonni yotqizing» yozuvi olib tashlandi).
- 2026-12-21: qayta dizayn, 2-qism (egasining fikri bo'yicha). Tanlash: Bura yurishida bitta kartani bossangiz shu mastdagi hamma kartalar tanlanadi; tanlangan kartani bossangiz faqat o'sha bekor bo'ladi (endi yurib yubormaydi); yurish faqat stolga surish yoki o'ng pastdagi tugma bilan. Durakda ham bosish faqat tanlaydi. Kartalar kattaroq (yotiq ekranda balandlikning ~46%) va 2 barobar aniqroq (480×698), oq fonli, xiralik filtri olib tashlandi. Fon: yorqin rangli nurlar va girih naqshi; panellar oq shisha (haqiqiy glassmorfizm). Yangi 8 stol va 8 karta orqasi (`art.js`), tik ekran uchun stol alohida chiziladi. Effektlar (`fx.js`): tarqatish, karta uchishi, qo'lni g'olibga supurish, Bito/olish, konfetti, tanga fontani, tanga hisobi, tugma to'lqini, navbat porlashi. Mini App keshi v=11. Egasi AI bilan chizdirgan stol va karta orqasi rasmlarini yuborsa, ular `art.js` ga ulanadi.
- 2026-12-21: egasining fikri: stollar oddiy edi, Burkozeldagidek bo'yalgan bo'lsin. Burkozel rasmlari olinmadi (boshqa kompaniyaning mulki, repo ochiq). O'rniga o'z naqshlarimiz bilan rangtasvir uslubida qayta chizildi: `server/web/tools/paint.js` (qatlamli dahliya va atirgullar, anorlar, mato teksturasi, bo'rtma zarhal gardish, pergament medalyon, o'rtada 4 mast yulduzi; orqalar: qizil lak girih, Rishton sopoli, abr, xon-atlas, suzani, vitraj olmos, anor bog'i, tungi Kalta minor). `tools/render.mjs` ularni WebP qiladi (stollar 1,8 MB, orqalar 0,6 MB; o'yinchi faqat tanlaganini yuklaydi). Mini App keshi v=12.
- 2026-12-21: UX (egasi ko'p joyni topishga qiynaldi): bosh sahifa pastidagi belgilar endi har doim nomi bilan, shisha panelda, «Qoidalar» ham shu yerda; onlayn bo'limida «Yangilash» va «Kod bilan kirish» yozuvli; o'yindagi menyu: «O'yinga qaytish», «Qoidalar» (shu stol o'yini), «Ovoz», «Menyuga». Mini App keshi v=13.
- 2026-12-21: egasi o'zimiz chizgan stol, orqa va yuzlarni yoqtirmadi va «Bepul rasmlardan ol» deb tanladi. Karta yuzlari endi rus «Atlas» kolodasidan (Dmitry Fomin SVG, CC0): kirillcha mayda burchak belgilari o'rniga katta lotin belgisi (qo'lda kartalar ustma-ust turganda ham o'qiladi), qizil rang to'qroq (`server/web/tools/cards.mjs`). Stollar va karta orqalari Art Institute of Chicago ochiq kolleksiyasidagi (CC0) haqiqiy matolardan: William Morris matolari, Buxoro ikatlari, o'zbek suzanilari, Temuriylar koshini, Iznik koshini (`server/web/tools/textiles.mjs`). Stollar to'qlashtirilgan, chetlari xira; orqalarda oq hoshiya va oltin chiziq. Har bir rasm manbasi va raqami `server/web/README.md` da. Eski chizuvchi `tools/paint.js`, `tools/render.mjs` olib tashlandi. Karta yuzlari URL'iga ham kesh versiyasi qo'shildi (`CARD_V`), Mini App keshi v=14. Tekshirildi: barcha ekranlar, Bura (3 kishi yotiq, 2 kishi tik), Durak to'liq o'yin, UX skripti; JS xatolari yo'q.
- 2026-12-21: egasining fikri bo'yicha o'yin stoli: (1) karta tanlangach stol o'rtasini bosish ham yurish (Bura va Durak, chala tanlovda maslahat chiqadi); (2) Bura'da qo'l yopilgach kartalar ko'rinib turadi: server botlarni 1,8 soniya to'xtatadi (`Timing::trick_pause`), mijoz 1,3–1,5 soniya ko'rsatib, keyin g'olib tomonga olib ketadi; (3) stol o'rtasidagi kartalar kattaroq (yotiq 17vw/35svh, tik 29vw), oxirgi qo'l endi xira va kichik holda qolmaydi; (4) bot bilan mashqda odam uchun vaqt cheklovi va avto-yurish o'chirildi (onlayn stolda 30 soniya qoladi). Kombinatsiya e'lonlari: Bura (to'rt kozir), Molodka, Moskva (kozir tuzi bilan uch tuz), tuz va o'nliklar — katta oltin e'lon, ovoz; odamda kombinatsiya bo'lsa bot 5 soniya kutadi (`Timing::claim_window`), aks holda odam navbatsiz yurishga ulgurmas edi. Rus qoidalarida karta belgilari lotincha (J, Q, K, A), kartalar bilan bir xil. Testlar: 47 server testi (yangi: bot stolida muddat yo'q, qo'ldan keyin pauza), Playwright: barcha ekranlar, Bura 3 kishi yotiq va 2 kishi tik, Durak to'liq o'yin, markazni bosib yurish (Bura 4/4, Durak 4/4), 35 soniya kutishda o'zi yurmadi. Mini App keshi v=15.
- 2026-12-21: egasining talabi: stol tikishi 100 mln gacha (100, 500, 1 ming, 5 ming, 10 ming, 50 ming, 100 ming, 500 ming, 1, 5, 10, 50, 100 mln); onlayn stol tekin ochilmaydi (server ham rad etadi), bot bilan mashq tekin. Tanga yetmasa «Stol ochish» o'rniga «Tanga olish» chiqadi. Balans yonidagi «+» Vazifalar ekranini ochadi. Mini App keshi v=16.
- 2026-12-21: kundalik vazifalar (egasining talabi, Burkozeldagidek g'oya, o'z matnlarimiz): 3 ta o'yin, 3 ta g'alaba, Burada g'alaba, Durakda g'alaba, odamlar bilan o'yin va hammasini bajarish uchun bonus (`src/quests.rs`, `quest_days` jadvali). Har kuni Toshkent vaqti bilan 00:00 da yangilanadi; kunlik sovg'a ham endi UTC emas, Toshkent kuni bilan. Vazifalar ekranida progress chiziqlari va «Olish» tugmasi; bajarilganda o'yin oxirida xabar, bosh sahifadagi «Vazifalar» belgisida qizil nuqta. Testlar: xotira va PostgreSQL daftarida (sanash, bir marta olish, ertasi kun noldan, tanga balansi tekshiruvi). Mini App keshi v=17.
- 2026-12-21: egasining Google Stitch dizayniga o'tildi. Rasmlar Stitch eksportidan (`server/web/tools/stitch.py`): 8 stol (yotiq va tik), 8 karta orqasi, 36 karta yuzi, menyu foni (kartalar yoyilgan yog'och stol). Eksportdagi Burkozel skrinshotlari olinmadi. Stol va orqa id lari eski qoldi (katalog va saqlangan bezaklar buzilmaydi), nomlari yangi (Dengiz, Bog', Anor oltin, Qish, Soat, Tog', Samarqand, Choyxona; Gilam, Toshkent, Muz, Bahor, Qasr, Samuray, Ajdar, Qirol). Uslub: to'q jigarrang shisha panellar, oltin va yashil tugmalar, Playfair Display, Poppins, Spline Sans Mono (shriftlar ilova ichida, `web/fonts`). Yog'och ustidagi yozuvlarga to'q yorliq. Eski chizuvchilar `tools/textiles.mjs`, `tools/cards.mjs` olib tashlandi. Mini App keshi v=18. Tekshirildi: barcha ekranlar (yotiq va tik, uz/en), Bura 2 kishi tik, Durak to'liq o'yin; JS xatolari yo'q.
