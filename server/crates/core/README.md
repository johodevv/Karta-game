# kartaxona-core · o‘yin qoidalari dvigateli

Bu crate tarmoq, baza va vaqtni bilmaydi. U o‘yin holatini saqlaydi, yurishni tekshiradi va natijani hisoblaydi. Server, bot bilan mashq va turnirlar bir xil qoidalarni shu yerdan oladi.

## Bura · amalga oshirilgan

Manba — [TZ 12-bo‘lim](../../../outputs/KartaXona-TZ.md) va [Burkozel tahlili](../../../outputs/Burkozel-tahlil.md).

| Qoida | Kodda |
|---|---|
| 36 karta, qo‘lda 4 ta, jami 120 ochko | `bura::HAND_SIZE`, `bura::TOTAL_POINTS` |
| Kuch tartibi 6, 7, 8, 9, J, Q, K, 10, A | `bura::strength` |
| Ochko: A 11, 10 10, K 4, Q 3, J 2 | `bura::points` |
| Bir mastdan 1–4 karta bilan yurish | `Deal::play` |
| Javob shuncha karta. Hozirgi eng kuchli to‘plamdagi har bir kartani alohida karta bilan yopish kerak | `bura::set_beats` |
| Yutgan barcha kartalarni oladi, birinchi bo‘lib birma-bir 4 tagacha oladi va keyingi yurishni boshlaydi | `Deal::take_trick` |
| Birinchi tarqatishda eng kichik kozir egasi boshlaydi, keyingisida oxirgi olishni yutgan | `Deal::new`, `Series::next_first_leader` |
| Kombinatsiyalar: to‘rtta kozir, molodka, kozir tuzi bor uch tuz, to‘rtalasi A/10. Navbatsiz yurish huquqi, teng da’voda navbat bo‘yicha yaqin o‘yinchi | `Combination`, `Deal::combination_claimant` |
| Ochiq va yopiq tashlash | `BuraConfig::closed_discards`, `Deal::view` |
| Jarima jadvali: 2 kishida 0/1–30/31–59/60+ → 6/4/2/0; 3–4 kishida 0/1–20/21–39/40+ → 6/4/2/0 | `bura::penalty_for` |
| 60–60 durangda keyingi yutqazganga +4, ketma-ket durangda qarz yig‘iladi | `Series::record_deal` |
| Seriya 6, 8 yoki 12 jarimagacha. 2 kishida chegaraga yetgan yutqazadi. 3–4 kishida kimdir chegaraga yetishi bilan seriya tugaydi, hamma kam jarima (keyin oxirgi tarqatish ochkosi) bo‘yicha o‘rin oladi, to‘liq tenglikda o‘rin bo‘linadi (egasining qarori, 2026-12-22). Sheriklik 2×2 (4 kishi): 0+2 va 1+3 juft, juft ochkolari qo‘shiladi, ikki kishilik jadval | `Series` |
| Bir vaqtda chiqqanlar: kamroq jarima, keyin oxirgi tarqatishda ko‘proq ochko ustun. To‘liq tenglikda o‘rin bo‘linadi | `Series::standings` |
| Har bir o‘yinchiga faqat o‘z qo‘li va o‘z ochkosi yuboriladi | `Deal::view` |
| Oxirgi olingan yurish keyingisi boshlanguncha ko‘rinadi (yopiq tashlashda yutmagan kartalar yashirin) | `DealView::last_trick` |

## Qoidalar bo‘yicha qabul qilingan taxminlar

TZ’da aniq yozilmagan joylar. Mahalliy qoida boshqacha bo‘lsa, shu yerda va kodda o‘zgartiriladi.

1. **Kozir.** Kartalar berilgach keyingi karta ochiladi, u kozirni belgilaydi va dastaning eng ostiga qo‘yiladi — oxirgi olingan karta shu bo‘ladi.
2. **Birinchi yuruvchi.** Hech kimda kozir bo‘lmasa, 0-o‘rin boshlaydi.
3. **Kombinatsiya** faqat yurish boshlanadigan paytda, to‘liq 4 kartali qo‘lda hisoblanadi. U darhol g‘alaba bermaydi, faqat navbatsiz boshlash huquqini beradi.
4. **Durang qarzi.** Har bir 60–60 durang qarzga 4 jarima qo‘shadi. Qarz keyingi jarima olgan o‘yinchiga yoziladi.
5. **Ochkolar** o‘yin davomida faqat egasiga ko‘rinadi, hamma jarimalarni ko‘radi.
6. **Hal qiluvchi tarqatish** (`SeriesStatus::Decider`) kodda bor, lekin «har kim o‘zi uchun» rejimida yuz bermaydi: har bir tarqatishda kimdir 0 jarima oladi. U 2×2 rejimida ishlatiladi.

## Durak · amalga oshirilgan

Manba — [TZ 12-bo‘lim](../../../outputs/KartaXona-TZ.md). Modul: `durak`.

| Qoida | Kodda |
|---|---|
| 36 karta, 6 tadan, 2–4 o‘yinchi. Kozir ochilib dastaning ostiga qo‘yiladi | `Durak::new` |
| Birinchi o‘yinda eng kichik kozir egasi hujum qiladi, qayta o‘yinda yutqazgandan keyingi o‘yinchi | `Durak::new` (`first_attacker`) |
| Yopish: o‘sha mastdagi kattaroq karta yoki kozir. Tartib 6…10, J, Q, K, A | `durak::beats` |
| Birinchi hujum bir xil qiymatdagi 1 yoki bir nechta karta | `DurakAction::Attack` |
| Ustiga tashlash: faqat himoyachining ikki yonidagi o‘yinchi (4 kishida qarshisidagi tashlamaydi), faqat stoldagi qiymatlar, asosiy hujumchi birinchi | `DurakAction::Attack` |
| Chegara: birinchi hujum 5, keyingilari 6, himoyachining hujum boshidagi kartalaridan oshmaydi | `Durak::limit` |
| «Olaman»dan keyin ham chegaragacha qo‘shish mumkin | `DurakAction::Take` |
| «Bito»: hamma yopilgan va har bir hujumchi «boshqa qo‘shmayman» degan | `DurakAction::Done` |
| O‘tkazish varianti: himoya boshlanmasdan bir xil qiymatli karta bilan, keyingi o‘yinchida yetarli karta bo‘lsa | `DurakAction::Transfer` |
| Karta olish: avval raundni boshlagan (hujum o‘tkazilgan bo‘lsa ham), keyin navbat bilan, oxirida himoyachi | `Durak::end_round` |
| Muvaffaqiyatli himoyachi keyingi hujumchi. Olgan himoyachi navbatni o‘tkazib yuboradi | `Durak::end_round` |
| Dasta tugagach kartasi tugagan o‘yinchi chiqadi. Oxirgi kartali o‘yinchi yutqazadi. Hamma bir vaqtda tugatsa durang | `Durak::loser` |
| Kozir 6 ni almashtirish va so‘nggi 6 jarimasi standartda o‘chiq | qo‘shilmagan |

**Durak taxminlari**

1. Hujumchi qo‘lida mos karta bo‘lmasa ham «boshqa qo‘shmayman» tugmasini bosadi. Server buni o‘zi hal qilmaydi, aks holda raqiblar uning qo‘lida nima yo‘qligini bilib oladi. Faqat qo‘li bo‘sh yoki chegara to‘lgan hujumchi kutilmaydi. Serverda taymer bu tugmani avtomatik bosadi.
2. O‘tkazishda yangi chegara keyingi himoyachining o‘sha paytdagi qo‘li bo‘yicha hisoblanadi. Ikki kishida hujum dastlabki hujumchiga qaytib o‘tishi mumkin.
3. Ustiga tashlash himoyachi yopayotgan paytda ham mumkin (navbat kutilmaydi).

`Durak::awaiting()` o‘yin kimning javobini kutayotganini qaytaradi: bo‘sh stolda asosiy hujumchi, yopilmagan karta bo‘lsa himoyachi, aks holda hali «tamom» demagan hujumchilar. Server taymeri shundan foydalanadi.

## Bot

Modul: `bot`. Bot faqat o‘z ko‘rinishini (`DealView`, `DurakView`) oladi, shuning uchun raqiblarning yopiq kartalarini va dasta tartibini tuzilishi bo‘yicha ko‘ra olmaydi.

- **Bura:** arzon kartadan yuradi, kombinatsiya bo‘lsa uni ishlatadi. Ochkoli yurishni eng arzon to‘plam bilan yopadi, kozirni faqat kamida 10 ochkolik yurish uchun sarflaydi, aks holda eng arzon kartalarni tashlaydi.
- **Durak:** eng kichik kartadan hujum qiladi, Q dan past kozir bo‘lmagan kartalarni ustiga tashlaydi (dasta tugagach yiriklarini ham). Faqat o‘yin uni kutayotganda yuradi. Himoyada hamma kartani yopish rejasi tuzadi, bo‘lmasa oladi. O‘tkazish variantida arzon mos karta bo‘lsa o‘tkazadi.

Bu boshlang‘ich daraja. Keyin «oson» va «qiyin» bot qo‘shiladi.

## AI raqib

Modul: `ai` (`bura_move`, `durak_move`). Oddiy botdan kuchliroq, onlayn stolda odam o‘rniga o‘ynaydi. U ham faqat o‘z ko‘rinishini oladi: ko‘rinmagan kartalarni bir necha xil tasodifiy taqsimlab (`imagine`), har bir yurishni shu taxminiy qo‘llarda oxirigacha o‘ynab ko‘radi va o‘rtacha eng yaxshisini tanlaydi. `Effort` nechta taqsimlash, qancha qadam va qancha vaqt sarflashni cheklaydi. Taxminiy o‘yinlar `quick.rs` dagi bitli tez nusxada o‘ynaladi (qoidalari haqiqiy dvigatel bilan solishtirib tekshiriladi). Tashlangan kartalarni eslaydi: Durakda dasta tugab ikki kishi qolsa yoki Burada tarqatish oxirida yurishni to‘liq hisoblaydi. 200 ta taqsimlash bilan ikki kishilik o‘yinda oddiy botni Durakda taxminan 88%, Burada 97%, oldingi AI’ni 71% va 84% yutadi; bitta yurish o‘rtacha 0,4–5 ms (`tests/ai.rs`).

## Hali yo‘q

- 4 kishilik Bura 2×2 (juftlik ochkolari va ikki tomonlik jarima).
- Bir nechta Durak partiyasidan iborat seriya va tikish hisob-kitobi (serverda bo‘ladi).

## Testlar

```bash
cd server
cargo test
cargo clippy --all-targets
```

- `tests/bura.rs` — Bura qoidalari, 900 ta tasodifiy to‘liq tarqatish va 120 ta to‘liq seriya. 120 ochko, qo‘llar tengligi, dasta tugashi, har bir o‘yinchi o‘rin olishi.
- `tests/durak.rs` — Durak qoidalari va 2/3/4 kishilik, ikkala variantdagi 1 200 ta to‘liq bot o‘yini. Har bir harakat qonuniy, o‘yin qotib qolmaydi, 36 karta yo‘qolmaydi.
- `tests/bot_bura.rs` — 180 ta to‘liq Bura seriyasi faqat botlar bilan.
