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
| Seriya 6, 8 yoki 12 jarimagacha. Chegaraga yetgan chiqadi, qolganlar davom etadi | `Series` |
| Bir vaqtda chiqqanlar: kamroq jarima, keyin oxirgi tarqatishda ko‘proq ochko ustun. To‘liq tenglikda o‘rin bo‘linadi | `Series::standings` |
| Har bir o‘yinchiga faqat o‘z qo‘li va o‘z ochkosi yuboriladi | `Deal::view` |

## Qoidalar bo‘yicha qabul qilingan taxminlar

TZ’da aniq yozilmagan joylar. Mahalliy qoida boshqacha bo‘lsa, shu yerda va kodda o‘zgartiriladi.

1. **Kozir.** Kartalar berilgach keyingi karta ochiladi, u kozirni belgilaydi va dastaning eng ostiga qo‘yiladi — oxirgi olingan karta shu bo‘ladi.
2. **Birinchi yuruvchi.** Hech kimda kozir bo‘lmasa, 0-o‘rin boshlaydi.
3. **Kombinatsiya** faqat yurish boshlanadigan paytda, to‘liq 4 kartali qo‘lda hisoblanadi. U darhol g‘alaba bermaydi, faqat navbatsiz boshlash huquqini beradi.
4. **Durang qarzi.** Har bir 60–60 durang qarzga 4 jarima qo‘shadi. Qarz keyingi jarima olgan o‘yinchiga yoziladi.
5. **Ochkolar** o‘yin davomida faqat egasiga ko‘rinadi, hamma jarimalarni ko‘radi.
6. **Hal qiluvchi tarqatish** (`SeriesStatus::Decider`) kodda bor, lekin «har kim o‘zi uchun» rejimida yuz bermaydi: har bir tarqatishda kimdir 0 jarima oladi. U 2×2 rejimida ishlatiladi.

## Hali yo‘q

- 4 kishilik 2×2 (juftlik ochkolari va ikki tomonlik jarima).
- Durak.
- Bot uchun yurish tanlash (raqibning yopiq kartalarini ishlatmasdan).

## Testlar

```bash
cd server
cargo test
cargo clippy --all-targets
```

`tests/bura.rs` ichida qoidalar bo‘yicha alohida testlar va 2, 3, 4 kishilik 900 ta tasodifiy to‘liq tarqatish hamda 120 ta to‘liq seriya bor. Har birida 120 ochko, qo‘llar tengligi, dasta tugashi va har bir o‘yinchi o‘rin olishi tekshiriladi.
