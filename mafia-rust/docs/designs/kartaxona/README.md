# KartaXona — dizayn maketlari

ENG YANGI: user talabi bilan 2027-01-02 11:27:33 UTCda UI rollback qilindi. Production yana avvalgi app62 (`a281fb3` revert). Quyidagi yangi ko‘rinishlar hozir ishlab turgan bot dizayni emas; ular development/tarixiy skrinshotlar. Yangi ruxsatsiz qayta deploy qilinmaydi.

2027-01-02: maketga mos kodlangan hub/entry cheklangan `43a37e4/app68` release bilan haqiqiy `Kartaxona_bot` serveriga joylandi. Bura/Durak faol, qolgan to‘rtta o‘yin «Tez kunda». [Bura tik kirish — haqiqiy lokal kod skrinshoti](implemented-entry-bura-portrait-v2.jpg), [Durak yotiq kirish](implemented-entry-durak-landscape-v2.jpg), [hub portrait](implemented-hub-portrait-v2.jpg). Hub portrait rasmi «Tez kunda» badge qo‘shilishidan oldingi QAga tegishli; yangi app68da matn borligi DOM va haqiqiy asset hash orqali tekshirildi. [Yangi assetlar va promptlar](HUB_ASSETS_V1.md). `rejected-entry-before-v2.jpg` — avvalgi rad etilgan oddiy menyu tarixi. Quyidagi «faqat rasm/kod yo‘q» izohlari avvalgi bosqichga tegishli.

**Oxirgi qaror:** Bura va Durakning yotiq rejimi mavjud avvalgi dizaynda qoladi. Landscape v5 yangi taklifi qabul qilinmagan va implementatsiya uchun ishlatilmaydi. Yangi optimallashtirish faqat tik ekranga tegishli. Eski landscape boshqaruv/funksiyalari olib tashlanmaydi.

Foydalanuvchi bosh menyuning v1 uslubini ma’qulladi, keyin barcha o‘yinlarning ichki ko‘rinishlarini so‘radi. Hozir topshiriq rasm-maketlarni ko‘rib tanlash; bot implementatsiyasi boshlanmagan. Bu taklif KartaXona productioniga hech qanday o‘zgarish kiritmaydi va boshqa o‘yinlar serverda allaqachon ishlayotganini anglatmaydi.

## Oxirgi takliflar

### Stolga kirishdan oldingi ekranlar

| O‘yin / oqim | Rasm |
|---|---|
| Bura: modes; sozlamalar faqat yangi stol yaratishda | [Entry v4](entry-bura-v4.png) |
| Durak: modes; sozlamalar faqat yangi stol yaratishda | [Entry v4](entry-durak-v4.png) |
| Shaxmat | [Entry v1](entry-chess-v1.png) |
| Shashka | [Entry v1](entry-checkers-v1.png) |
| Billiard | [Entry v1](entry-billiards-v1.png) |
| Mafia/Bunker | [Entry v1](entry-mafia-v1.png) |
| Bot / Onlayn / Do‘st: yangi stol yoki mavjud stolga kirish | [Keyingi ekranlar v2](card-mode-creation-and-join-v2.png) |

[UX_FLOW.md](UX_FLOW.md) eng yangi oqim/qarorlarni jamlaydi. O‘yinchilar2/3/4 va Bura4kishilik team2×2 faqat yaratishda; existing join/invite/code bu savollarni qaytarmaydi. Entrydagi uchlik Liga/Turnirlar/Do‘kon. Bura/Durakni qayta tanlatish yo‘q.

### O‘yin stoli rasmlari

Karta portraitining oxirgi taklifi [fan v7](cards-portrait-fan-v7.png). V6dagi ikki qatorli shaxsiy qo‘l user tomonidan rad etilgan va qo‘llanmaydi. V5 ham oldingi variant; quyida tarixiy linklari saqlangan. Markazdagi yurish kartalarining guruhlanishi shaxsiy qo‘l bilan aralashtirilmaydi. Faqat yotiq faol Bura/Durak stoli avvalgi amaldagi ko‘rinishda qoladi.

| Ko‘rinish | Rasm |
|---|---|
| To‘liq bosh menyu: 6 o‘yin, Viloyatlar jangi, Liga, Turnirlar, Sovg‘a, Vazifalar, Do‘kon, Do‘stlar/profil/sozlama | [Tik/yotiq launcher v2](hub-complete-v2.png) |
| Durak: optimallashgan tik ekran, markazda 12 karta va qo‘lda 12 karta | [Durak portrait v5](durak-portrait-optimized-v5.png) |
| Bura: optimallashgan tik ekran va 4 o‘yinchi | [Bura portrait v5](bura-portrait-optimized-v5.png) |
| Bura va Durak: yotiq ko‘rinish | Mavjud dizayn saqlanadi. [Landscape v5](card-games-landscape-optimized-v5.png) — faqat bekor qilingan taklif tarixi |
| Shaxmat: tik/yotiq, chat/mikrofon/ovoz | [Shaxmat v2](chess-gameplay-v2.png) |
| Shashka: tik/yotiq, dark-square joylashuvi tuzatilgan | [Shashka v2](checkers-gameplay-v2.png) |
| Billiard: tik/yotiq, kuch va aylantirish boshqaruvlari | [Billiard v1](billiards-gameplay-v1.png) |
| Mafia: tik/yotiq muhokama, shaxsiy rol, 6 ishtirokchi | [Mafia v1](mafia-gameplay-v1.png) |

## Saqlanadigan shartlar

- Bura/Durakning yangi yashil-oval stol taklifi foydalanuvchi tomonidan almashtirildi. Ularning asl teal yog‘och/nautical fon, kartalar va rubashka uslubiga yaqin ko‘rinish qoladi; implementatsiyada asl assetlar ishlatiladi, rasm generatori chizgan matn/karta yuzlari o‘yin engine uchun manba emas.
- To‘rt o‘yinchi: uch raqib tepada, user o‘z qo‘li yonida. Raqib kartalari avatar ORQASIDA yopiq fan shaklida; soni kichik badge. Alohida «Ali · 6» pill-panellari va qo‘l yonidagi strelkalar v5da olib tashlangan.
- Ko‘p karta: markazda 12 karta uchun namuna, Durak qo‘lida 12 karta uchun fan. Kelajakdagi haqiqiy UI karta oralig‘i/previewni dinamik moslaydi; kerak bo‘lsa barmoq surishi orqali ko‘rish bo‘ladi, strelka tugmasi shart emas.
- Asosiy amal katta va alohida. Chat, mikrofon on/off va ovoz tugmalari ko‘rinib turadi; mikrofon dastlab o‘chiq. Tugmalar qo‘l yoki markaz kartalarini yopmaydi.
- Viloyatlar jangi Telegram ko‘rinishi uchun. Uni Yandexga kiritmaslik haqidagi oldingi talab o‘zgarmagan.
- Rasm qabul qilinishi hali real telefonda joylashuv, gesture, orientation lock, FPS, qoidalar yoki ovoz ishladi degani emas. Bu yerda faqat raster UX takliflari tekshirildi; game code/server/DB o‘zgarmadi.

## Oldingi bosqich

- [Tik holat, birinchi tanlov va sozlamalar](portrait-onboarding-settings-v1.png)
- [Yotiq menyu](landscape-games-v1.png)

Oqim: birinchi kirishda tik/yotiq holat so‘raladi; tanlov saqlanadi va qayta-qayta so‘ralmaydi. Keyin Sozlamalar → Ekran holati orqali o‘zgartiriladi. Menyuda Bura, Durak, Shaxmat, Shashka, Billiard va Mafia alohida kartalarda. Tik holatda 2×3, yotiqda 3×2 joylashuv. Navigatsiya tikda pastda, yotiqda yon tomonda. Har bir o‘yinning avvalgi grafikasi bu konseptda qayta chizilmagan.

Maqsad: kamida 48 CSS px bosish maydoni, 16 px tashqi oraliq va 12 px kartalar oralig‘i; matn uchun rasmdan alohida zona, yuqori kontrast. Bular chizmadagi dizayn talablari; real CSS/moslashuv yoki qurilma sinovi hali bajarilmagan. Telegram WebView va operatsion tizimda orientation lock imkoniyati implementatsiya bosqichida tekshiriladi; maket uni barcha qurilmada ishladi deb tasdiqlamaydi.

Rasmlar built-in image_gen bilan yaratilgan. Dastlabki promptlar [PROMPTS.md](PROMPTS.md)da. Keyingi aniq promptlar GAMEPLAY_PROMPTS*.json, HUB_V2_PROMPT.json, CARDS_LAYOUT_V4_PROMPT.json, DURAK_OPTIMIZED_V5_PROMPT.json, CARD_FINAL_VARIANTS_V5_PROMPTS.json va BOARD_GAMES_FINAL_EDITS.jsonda saqlangan. reference-user-card-layout.png foydalanuvchi yuborgan joylashuv namunasi, boshqa ilova grafikasini ko‘chirish nishoni emas. V2–V4 fayllari tarix uchun saqlangan, eng yangi v5 takliflaridan ustun emas. Ichki o‘yin maketlarining yakuniy tasdig‘i hali olinmagan.

Keyingi rasm bosqichlarining promptlari: CARDS_PORTRAIT_V7_PROMPT.json, ENTRY_AND_CREATION_ONLY_PROMPTS_V4.json, ENTRY_REMAINING_FINAL_PROMPTS.json. Eski prompt/fayl keyingi user tuzatishidan ustun emas. Bu katalogda PNG renderlar mavjud; ularning interaktiv ishlashi, FPS, native keyboard yoki game engine ulanmasi hali sinalgan deb olinmaydi.
