# KartaXona: yangi dizayn rejasi

Holat: ish boshlandi (2026-12-21, egasining so‘rovi bilan). 0–6-bosqichlar tayyor, qaysi tarmoqda va nima qolgani: `docs/PROGRESS.md`.

Manba: egasi yuborgan 249 ta telefon skrinshoti (Burkozel — 165 ta yotiq, Durak Online — 52 ta tik, qolgani reklama va yuklanish ekranlari). Skrinshotlar faqat namuna: ular repoga qo‘shilmaydi, ulardagi rasm, logo, belgi va nomlar ishlatilmaydi. Biz joylashuv, ekranlar ketma-ketligi va qulaylikni o‘rganamiz. Ko‘rinish (rasmlar, naqsh, logo, ranglar uyg‘unligi) o‘zimizniki bo‘ladi.

## 1. Skrinshotlardan nima o‘rgandik

### Burkozel (Bura uchun asosiy namuna)

| Ekran | Nima yaxshi | Biz nima olamiz |
|---|---|---|
| Bosh sahifa | Katta logo, ikkita katta tugma («Boshlash», «Onlayn»), pastda kichik dumaloq tugmalar (ma’lumot, o‘rganish, ovoz) | Shu tuzilma: logo, 2 ta asosiy tugma, pastda belgilar qatori |
| Onlayn zal | Yuqori panel: menyu, profil, sandiq, vazifalar; o‘ngda tanga va «+» . Chapda reyting (bugun / mavsum / umumiy), o‘ngda ochiq stollar (tikish katta raqamda), pastda yashil «O‘yin yaratish» | Shu ikki ustunli zal. Chapda liga jadvali, o‘ngda ochiq stollar va turnirlar |
| O‘yin yaratish | Tikish surgichi (500 … 1M), o‘yinchilar soni rasmli kartochkalarda (2, 3, 2×2), belgilash katakchalari, ochko 6/8/12, katta yashil «Yaratish» | Hammasi shu tartibda, bitta ekranda, aylantirmasdan |
| Oflayn tez sozlash | Kichik oyna: o‘yinchilar soni, 2 ta katakcha, «O‘ynash» | Bot bilan o‘ynash uchun shunday ixcham oyna |
| O‘yin stoli | Yotiq. Markazda dumaloq bezakli maydon, raqiblar yuqorida va yonlarda (avatar, ism, yopiq kartalar yelpig‘ich), o‘z qo‘li pastda katta kartalar, burchaklarda kichik dumaloq tugmalar, ism yonida olingan va ochko hisoblari | Joylashuv va o‘lchamlar. Maydon rasmi o‘zimizniki |
| O‘yinchi qidirish | Yog‘och fon, «O‘yinchilar qidirilmoqda», o‘tirganlar avatarlari, pastda tikish | Kutish xonasi shunday ko‘rinishda |
| Natija | Qorong‘ilashgan fon, «G‘alaba sizda!», daraja va tajriba chizig‘i, mukofot | Natija oynasi: g‘alaba/mag‘lubiyat, tanga o‘zgarishi, reyting o‘zgarishi |
| Pauza | «Menyuga qaytasizmi?» kichik oyna | Shu oyna |
| Vazifalar | Kunlik / haftalik / doimiy tablar, har vazifada progress va «O‘tish» tugmasi, sandiq bosqichlari | Kanal vazifalari va kunlik sovg‘a shu uslubda |
| Kunlik mukofot | 30 kunlik kalendar | Keyin qo‘shsa bo‘ladi (hozir oddiy kunlik sovg‘a bor) |
| Qoidalar | Qorong‘i oynada matn | Shu |

### Durak Online (faqat o‘yin oqimi uchun)

Ko‘rinishi oddiy va tik, uni olmaymiz. Foydali tomonlari:

- Kartani sudrab tashlash va bosib tanlash birga ishlaydi.
- Pastda bitta katta harakat tugmasi: «Olaman», «Bito», «Tayyor», «Navbatingiz».
- Noto‘g‘ri yurishda karta ustida qisqa izoh («Bu karta bilan yopib bo‘lmaydi»).
- Dasta va kozir chapda, chiqib ketgan kartalar o‘ngda, sonlari ko‘rinadi.
- Stol yaratishda o‘tkazma va ochiq/yopiq stol tanlovi.

Durak stolini ham Burkozel uslubida, yotiq qilib o‘zimiz chizamiz.

### Olmaydigan narsalar

- Burkozel, Elvista va Durak Online nomlari, logolari, echki belgisi, karta va stol rasmlari, «козлокоины», kristallar.
- Pulli Premium/VIP/Elite tariflari, reklama ko‘rib tanga olish, email bilan ro‘yxatdan o‘tish (bizda Telegram orqali kirish).
- Karta va stol «kolleksiyasi» hozircha yo‘q (keyin Stars bilan qilish mumkin).

## 2. O‘zimizning ko‘rinish

| Narsa | Taklif |
|---|---|
| Nom | KartaXona (o‘zgarmaydi) |
| Logo | Burkozel uslubiga yaqin: hajmli, metall va yog‘och teksturali katta harflar, harflar orasida maskot belgisi. Lekin yozuv «KartaXona», maskot o‘zimizniki (echki emas). 3 ta maskot varianti chiziladi, egasi tanlaydi |
| Fon | Qorong‘i yong‘oq yog‘ochi (hozirgi palitra saqlanadi) |
| Stol | Burkozel uslubida: to‘q firuza movut, markazda katta dumaloq bezakli maydon, chetlari bezatilgan. Rasm o‘zimiz chizgan (SVG): girih/islimiy naqsh, o‘zimizning gullar. Bu standart stol, hammaga tekin. Boshqa stollar do‘kondan olinadi (6-bo‘lim) |
| Ranglar | Tilla (#f1ce79), yong‘oq jigarrang, yashil «asosiy harakat» tugmasi, qizil faqat ogohlantirish uchun |
| Shrift | Sarlavhalar serif (Georgia), qolgani tizim shrifti; kirill va lotin ikkalasini ko‘tarishi shart |
| Kartalar | Hozirgi `web/assets/cards` (o‘zimizniki). Kerak bo‘lsa yirikroq va aniqroq qilinadi |
| Tugmalar | Burchakda dumaloq belgili tugmalar, asosiy harakat katta yashil, ikkinchi darajali qorong‘i hoshiyali |

Hamma bezaklar SVG va CSS bilan chiziladi, tashqi rasm olinmaydi. Mini App hajmi kichik qoladi.

## 3. Egasining javoblari (2026-12-21)

| Savol | Javob |
|---|---|
| Stol rangi | Burkozeldagidek. Stol va karta ranglarini sotib olish mumkin bo‘lsin, boshida bitta standart stol tekin |
| Logo | Burkozelnikiga o‘xshashroq (uslubi o‘xshash, nomi va maskoti o‘zimizniki) |
| Daraja va tajriba | Ha |
| O‘yin ichida chat | Ha |
| 30 kunlik mukofot kalendari | Ha |

## 4. Yangi imkoniyatlar (server va Mini App)

### Bezaklar do‘koni

- Turlari: stol (fon va markaziy maydon), karta orqa tomoni, karta yuzi (koloda).
- Boshida har turdan bittadan standart bezak tekin va tanlangan.
- Narxi tangada (o‘yin ichidagi tanga). Keyin Stars bilan ham olish mumkin bo‘ladi (10-bosqich). Tangalar baribir pulga almashtirilmaydi.
- Ba’zi bezaklar sotilmaydi: 30 kunlik kalendar, liga yoki turnir mukofoti sifatida beriladi.
- Tanlangan stol va karta orqa tomoni o‘yinchining o‘z ekranida ko‘rinadi (Burkozeldagidek).
- Server: `items` (o‘yinchi, bezak, qachon olindi), `players` da tanlangan bezaklar. Xarid daftarga `shop` turi bilan yoziladi, kaliti bir martalik. Tekshiruv tenglamasi: hamyonlar + muzlatilgan + komissiya + do‘konga sarflangan = berilgan tangalar.
- Boshlanishiga 6–8 ta stol, 8 ta karta orqa tomoni, 2–3 ta koloda (hammasi o‘zimiz chizgan SVG yoki o‘zimiz tayyorlagan rasm).

### Daraja va tajriba (XP)

- Har tugagan o‘yin uchun tajriba: qatnashgani uchun oz, yutgani uchun ko‘proq, tikish kattaroq bo‘lsa biroz ko‘proq. Bot bilan o‘yin kam beradi.
- Daraja chegaralari asta oshadi. Yangi darajada tanga mukofoti (daftarda `level`), ba’zi darajalarda bezak.
- Profil oynasi: daraja, tajriba chizig‘i, g‘alabalar, mag‘lubiyatlar, jami o‘yinlar, foiz, liga.
- Natija oynasida tajriba chizig‘i to‘ladi (Burkozeldagidek).

### O‘yin ichidagi chat

- Tayyor iboralar («Omad!», «Zo‘r yurish», «Tezroq», …), smayliklar va qisqa matn (100 belgigacha).
- Cheklov: soniyasiga 1 xabar, so‘kish so‘zlari yulduzcha bilan yopiladi, o‘yinchi chatni o‘chirib qo‘yishi va raqibni jim qilishi mumkin.
- Admin o‘yinchiga chat taqiqini qo‘yadi (admin panelda).
- Xabarlar stol ichida ko‘rinadi (avatar yonida pufakcha), bazada saqlanmaydi.

### 30 kunlik mukofot kalendari

- Har kun kirsa navbatdagi kun mukofoti: tanga, kunlar o‘tgan sari ko‘payadi; 7, 14, 21-kunlar kattaroq, 30-kun maxsus bezak.
- Kun o‘tkazib yuborilsa hisob 1-kundan qayta boshlanadi (yoki to‘xtaydi: dizayn paytida aniqlanadi).
- Hozirgi kunlik sovg‘a shu kalendar bilan almashtiriladi. Kalit `daily:<o‘yinchi>:<kun>` o‘zgarmaydi, ikki marta berilmaydi.

## 5. Yotiq rejim

- Telegram 8.0+ da `requestFullscreen()` va `lockOrientation()` bor: o‘yin stoliga kirganda ekran yotiq va to‘liq ekranga o‘tadi.
- Eski Telegram’da yoki telefon tik turganda: «Telefonni yotqizing» degan chiroyli ko‘rsatma va aylanayotgan telefon belgisi.
- Menyu ekranlari ham yotiq rejimga moslanadi (Burkozeldagidek), lekin tik holatda ham buzilmaydi.
- Xavfsiz chegaralar (`safe-area`), kamera kesimi va Telegram tugmalari hisobga olinadi.
- Asosiy o‘lcham: 780×360 (19,5:9), tekshiriladigan o‘lchamlar: 640×360, 844×390, 915×412, planshet 1024×768.

## 6. Ekranlar va bosqichlar

| Bosqich | Ish | Natija |
|---|---|---|
| 0 | Dizayn tizimi: ranglar, panel hoshiyalari, tugmalar, tablar, katakchalar, surgich, tanga chipi, dumaloq belgili tugmalar. Logo va maskot variantlari, standart stol rasmi | Egasi logoni va stolni tanlaydi |
| 1 | Bosh sahifa: logo, «Bot bilan o‘ynash», «Onlayn», pastda belgilar (qoidalar, til, ovoz, turnirlar, liga, vazifalar, admin) | Yotiq bosh sahifa |
| 2 | Onlayn zal: yuqori panel (menyu, profil, vazifalar, tanga), chapda liga jadvali (mavsum / umumiy), o‘ngda ochiq stollar va «Kod bilan», katta yashil «Stol ochish». Turnirlar tab sifatida | Zal |
| 3 | Stol ochish: tikish surgichi (tekin … 10 000), o‘yinchilar soni rasmli kartochkalar, Bura: jarima 6/8/12 va yopiq tashlash; Durak: o‘tkazma; ochiq/yopiq stol | Yaratish ekrani |
| 4 | Bura stoli: dumaloq maydon, 2/3/4 kishilik o‘rinlar, raqiblar avatari, karta soni va taymer halqasi, o‘z qo‘li, olingan va ochko hisoblari, pauza menyusi | Yotiq Bura |
| 5 | Durak stoli: hujum va himoya juftlari markazda, dasta va kozir chapda, chiqqanlar o‘ngda, katta harakat tugmasi, sudrab tashlash, noto‘g‘ri yurish izohi | Yotiq Durak |
| 6 | Kutish va qidirish xonasi, natija oynasi (g‘alaba/mag‘lubiyat, tanga, reyting), pauza oynasi, turnir o‘yini chaqiruvi | Oynalar |
| 7 | Vazifalar, kunlik sovg‘a, liga, turnir (qavs), hamyon tarixi, admin panel — hammasi yangi uslubda | Qolgan ekranlar |
| 8 | Server: bezaklar, daraja va tajriba, chat, 30 kunlik kalendar. Testlar | Yangi imkoniyatlar ishlaydi |
| 9 | Do‘kon (stol, karta orqasi, koloda), profil, kalendar, chat oynasi; stol va kartalar tanlangan bezak bilan chiziladi | Yangi ekranlar |
| 10 | Jilo: karta tarqatish va uchish animatsiyalari, tebranish, ovoz (o‘zimiz yozgan yoki erkin litsenziyali), sekin telefonlarda tezlik, eski Telegram’da tekshiruv | Tayyor dizayn |

Har bosqichdan keyin skrinshot (yotiq va tik) yuboriladi, egasi ko‘radi va izoh beradi. Server protokoli o‘zgarmaydi: dizayn faqat `server/web` ichida.

## 7. Ochiq savollar

- ~~Kalendarda kun o‘tkazib yuborilsa~~: egasi javob berdi, hisob to‘xtab turadi.
- Bezaklar narxi (taxminan 2 000 – 50 000 tanga) dizayn paytida egasi bilan kelishiladi.
