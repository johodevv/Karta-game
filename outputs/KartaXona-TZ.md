# KartaXona

**Telegram Mini App uchun texnik topshiriq va mahsulot rejasi**  
1.3-nashr · 2026-yil 20-dekabr · Rust’da qurilish boshlandi, tikish, ligalar va turnirlar qo‘shildi

**Maqsad** — dunyoning turli mamlakatlaridagi bir million odam o‘ynaydigan, birinchi yurishni tushunish oson va do‘stlar bilan qayta o‘ynash qulay bo‘lgan karta o‘yinlari ilovasini yaratish.

**Asosiy tajriba.** Toshkentdagi o‘yinchi Bura stolini ochadi. Do‘sti taklifni bosadi, ingliz tilini tanlaydi va o‘sha stolga kiradi. Ikkalasi ham bir xil qoidalar bilan o‘ynaydi. Har biri navbatni, kozirni va natijani o‘z tilida ko‘radi.

## 1. Qarorlar

| ID | Holat | Talab |
|---|---|---|
| K01 | Tasdiqlangan | Nomi KartaXona. Telegram ichida ochiladigan grafik Mini App. |
| K02 | Tasdiqlangan | Bura va 6 krit. Bura uchun har bir o‘yinchiga 4 ta karta, dastada jami 120 ochko. |
| K03 | Tasdiqlangan | Yakka tartibda bot bilan o‘ynash va guruhda jonli bellashish. 2, 3 va 4 kishilik stollar. |
| K04 | Tasdiqlangan | Xalqaro auditoriya. Har bir o‘yinchi tilni o‘zi tanlaydi. |
| K05 | Tasdiqlangan | Premium ko‘rinish, tez o‘rganish, qulay boshqaruv. Bir million foydalanuvchiga erishish maqsadi. |
| K06 | Tasdiqlangan | Avval mavjud o‘yinlarni birga tahlil qilamiz. Qoidalar va rejani kelishmaguncha dasturlash to‘xtatilgan. |
| K07 | Tasdiqlangan | Kanalga obuna bo‘lib o‘yin tangasi olish. Miqdor, hamkorlar va cheklovlar kelishiladi. |
| K08 | Tasdiqlangan | KartaXona Premium sotib olish imkoniyati. Narx va imtiyozlar sinov orqali tanlanadi. |
| K09 | Tasdiqlangan | Yangi o‘yinchi birinchi ro‘yxatdan o‘tganida bir martalik tanga bonusi oladi. |
| K10 | Tasdiqlangan | Do‘st taklif qilgan o‘yinchiga o‘yin tangasi beriladi. Mukofot sharti oldindan ko‘rinadi. |
| K11 | Bekor qilingan | ~~Minimalistik interfeys. Menyu va oynalarda yengil glassmorfizm, o‘yinda an’anaviy Bura stoli, sokin fon, tiniq kartalar va aniq navbat.~~ Foydalanuvchi bu ko‘rinishni rad etdi. O‘rniga K14 amal qiladi. |
| K12 | Tasdiqlangan | Rust, Tokio, Axum va TypeScript asosidagi texnik tavsiya qabul qilindi. Aniq kutubxona versiyalari ish boshlashda belgilanadi. |
| K13 | Tasdiqlangan | Foydalanuvchi barcha taqdim etilgan tavsiyalarni va qolgan tanlovlarni loyiha doirasida yakunlashni ma’qulladi. Quyidagi 12-bo‘lim yangi asos hisoblanadi. |
| K14 | Tasdiqlangan | Burkozel’da kuzatilgan rang va joylashuv asosidagi dizayn, telefonda faqat yotiq holatda o‘ynash, klassik 36 kartalik SVG koloda. Tafsilotlar 17-bo‘limda. K11 ni almashtiradi. |
| K15 | Tasdiqlangan | Qurilish Rust’da boshlanadi (K12 ni aniqlashtiradi). work/Dasta dagi Python qoralamasi faqat tarix. Kod server/ papkasida. Tafsilotlar 18-bo‘limda. |
| K16 | Tasdiqlangan | Stollarda o‘yin tangasi tikiladi, Burkozel’dagidek. G‘olib bankni oladi, server kichik komissiya ushlaydi. Tanga haqiqiy pulga yoki Stars’ga qaytarilmaydi. |
| K17 | Tasdiqlangan | Ligalar va mavsumlar bo‘ladi. |
| K18 | Tasdiqlangan | Turnirlar uyushtiriladi: tizim turnirlari va foydalanuvchi o‘zi ochadigan turnirlar. |
| K19 | O‘zgartirilgan | Foydalanuvchi Telegram Stars tikib o‘ynashni so‘radi. Bu yutgan odamga qiymat o‘tkazadigan qimor bo‘lib qoladi, shuning uchun to‘g‘ridan to‘g‘ri bajarilmaydi. Stars bilan tanga, Premium va turnir chiptasi sotib olinadi. Sabab va muqobil yo‘l 18-bo‘limda. |

**Ustunlik tartibi.** Bo‘limlar bir-biriga zid kelsa, keyingi qaror ustun. Dizayn bo‘yicha 17-bo‘lim, qoidalar bo‘yicha 12-bo‘lim amal qiladi. 2–5 va 16-bo‘limlar tarix va asos sifatida saqlanadi, eskirgan joylari belgilangan.

Quyidagi bo‘limlarda **taklif** sinov yoki muhokama uchun g‘oyani, **ochiq** esa hali tanlov qilinmagan masalani bildiradi. Faqat tasdiqlangan bandlar majburiy talab hisoblanadi.

## 2. Mavjud o‘yinlardan nimani o‘rganamiz?

**Birinchi tahlil.** Ochiq tavsiflar, yordam sahifalari va do‘kon ma’lumotlari ko‘rildi. Bu bosqichda ilovalar ichida o‘ynab ko‘rilmadi. Keyin Elvista Burkozel va Durak Online telefonda amalda sinaldi, natijalar [Burkozel tahlili](Burkozel-tahlil.md) va [Durak tahlili](Durak-tahlil.md)da. Quyidagi imkoniyatlar manbalarda keltirilgan. Ularning qulayligi, tezligi va foydalanuvchini qaytarish samarasi hali tekshirilmagan.

| Namuna va manba | Manbada ko‘rsatilgan imkoniyat | KartaXona uchun taklif | Birga tekshiramiz |
|---|---|---|---|
| Bevosita · [Durak Live](https://t.me/duraklive_bot?startapp=) | Telegram ichida ikki xil qoida, jonli raqiblar va turnirlar | T01. Rejimni bitta misol bilan tushuntirish | Birinchi yurishgacha qancha bosish kerak? |
| Bevosita · [Durak Online](https://play.google.com/store/apps/details?id=com.rstgames.durak) | Yopiq stol va o‘sha raqiblar bilan qayta o‘ynash | T02. Natijadan so‘ng «Yana o‘ynash» va kim tayyorligini ko‘rsatish | Do‘stlar qayta taklif olmasdan boshlay oladimi? |
| Bevosita · Bura Burkozel [Android](https://play.google.com/store/apps/details?id=com.nevacode.buraburkozel) va [iOS](https://apps.apple.com/us/app/bura-burkozel-online-offline/id1301502799) | 2–4 o‘yinchi, Bura 31 va Burkozyol | T03. «Bura · 4 karta · 120 ochko» yozuvi bilan variantni oldindan bildirish | Mahalliy qoidaga qaysi joylari mos keladi? |
| Bevosita · [Durak by Pokerist](https://apps.apple.com/lt/app/durak-online-by-pokerist/id1470421868) | Sharhda do‘st qo‘shishni topish qiyinligi aytilgan. Ishlab chiquvchi yopiq stol yo‘lini tushuntirgan | T04. «Do‘stlar bilan» tugmasini o‘yin tanlangan zahoti ko‘rsatish | Bitta sharhni umumlashtirmaymiz. Yangi odam tugmani mustaqil topadimi? |
| O‘xshash · [Plato](https://platoapp.com/en/solutions/groups) | Guruh suhbatidan o‘yin boshlash | T05. Taklifdan to‘g‘ri stolga kirish. Til tanlashda taklif saqlanadi | Bosh menyuda adashib qolish holati bormi? |
| Xalqaro namuna · [Board Game Arena](https://en.boardgamearena.com/faq) | Avtomatik raqib topish va stol tanlash | T06. Tez o‘yin bilan stol sozlashni ajratish | Kutish cho‘zilsa, foydalanuvchi nima qila oladi? |

**Tahlil tartibi.** Avval Durak Live, keyin Bura Burkozel. Har birida birinchi kirish → til → o‘yin tanlash → do‘st taklifi → birinchi yurish → natija → qayta o‘yin yo‘lini kuzatamiz. Bir xil vazifa uchun bosishlar, vaqt, tushunarsiz joylar va xato qilganda qaytish yo‘lini yozamiz. Dizayn va kartalar KartaXona uchun mustaqil yaratiladi.

## 3. O‘yin qoidalari

### Bura

**Tasdiqlangan** — 4 tadan karta, jami 120 ochko. 31 ochkolik variant avtomatik tanlanmaydi.

**Taklif.** [To‘rt kartali variant](https://help.igrafan.com/help/bkozel.html?lang=ru) va [yurish qoidalari](https://minigames.mail.ru/info/article/pravila_burkozla) asosida 36 kartalik dasta. A = 11, 10 = 10, K = 4, Q = 3, J = 2, 9 dan 6 gacha = 0. Bir mastda 30 ochko, to‘rt mastda 120.

Bir mastdan 1–4 karta bilan yuriladi. Boshqalar shuncha karta beradi. Yutish uchun hozir ustun turgan o‘yinchining barcha kartalarini yopish kerak. Yutgan odam birinchi karta oladi va keyingi yurishni boshlaydi.

**Hal qilingan B01–B04** — javoblar 12-bo‘limda (hisob va jarima jadvali, kombinatsiyalar, 4 kishilik rejim, seriya yakuni). Savollar tarix uchun saqlanadi.

1. Barcha kartalar tugaganda eng ko‘p ochko yutadimi? Masalan, uch kishi 48, 40, 32 olsa, 48 yutadimi? Hisob teng bo‘lsa nima bo‘ladi?
2. To‘rtta kozir darhol g‘alabami yoki navbatsiz yurish huquqimi? Boshqa maxsus kombinatsiyalar bormi?
3. To‘rt kishida har kim o‘zi uchunmi, 2 ga 2 mi yoki ikkalasi ham? Yopilmagan kartalar ochiqmi?
4. Bir tarqatish bilan yakunlanadimi yoki jarimalar bilan bir necha davra davom etadimi? O‘yin davomida ochkolar kimga ko‘rinadi?

### 6 krit

**Hal qilingan.** Ishchi nomi «6 krit / Durak». Boshlang‘ich qoidalar va D01–D04 javoblari 12-bo‘limda. Quyidagi matn tarix uchun saqlanadi. [Durak qoidalari](https://durakcardgame.com/uz/rules/) va [Pagat](https://www.pagat.com/beating/podkidnoy_durak.html) taqqoslash uchun olindi. Mahalliy variant bilan to‘liq mosligi tekshiriladi.

**Taklif.** 36 kartadan 6 tadan tarqatiladi. Eng kichik kozir egasi boshlaydi. Karta o‘z mastidagi kattaroq karta yoki kozir bilan yopiladi. Yopilmasa himoyachi oladi va navbatni o‘tkazadi. Dasta tugagach oxirida qo‘lida karta qolgan o‘yinchi yutqazadi.

| ID | Vaziyat | Aniqlanadigan qoida |
|---|---|---|
| D01 | 8♥ ni 10♥ bilan yopdim | Kimlar yana 8 yoki 10 tashlay oladi? |
| D02 | 8♥ keldi, menda 8♣ bor | Yopmasdan keyingi odamga o‘tkazish mumkinmi? |
| D03 | Birinchi hujum boshlandi | Chegara 5 yoki 6 tami? «Olaman»dan keyin ham qo‘shiladimi? |
| D04 | Qo‘limda kozir 6 bor | Ochiq kozirni almashtiramanmi? Oxirgi 6 va durang uchun maxsus qoida bormi? |

## 4. Ekranlar va o‘yin yo‘li — taklif

| Ekran | O‘yinchi nima qiladi? | Qabul qilish sharti |
|---|---|---|
| Kirish | Tilni tasdiqlaydi yoki o‘zgartiradi | Qayta kirishda tanlov esda qoladi. Taklif havolasi yo‘qolmaydi. |
| Bosh sahifa | Bura yoki 6 kritni tanlaydi | O‘yinlar darhol ko‘rinadi. Faol stol bo‘lsa «Davom ettirish» birinchi turadi. |
| Rejim | «Bot bilan», «Do‘stlar bilan», keyinchalik «Tez o‘yin» | Bot bilan mashq qilish uchun bo‘sh stol qidirilmaydi. |
| Xona | 2, 3 yoki 4 o‘rin tanlaydi, taklif ulashadi | «3/4» va bo‘sh o‘rin ko‘rinadi. To‘lgan yoki eskirgan taklifdan yangi stolga o‘tish mumkin. |
| Stol | Kartani tanlaydi, kerak bo‘lsa bir nechtasini belgilaydi va yuradi | Navbat, kozir, qolgan dasta va tanlangan kartalar ajraladi. Ikki marta bosish bitta yurish hisoblanadi. |
| Uzilish | Qayta ulanadi | O‘z joyi va qo‘li tiklanadi. Server tasdiqlamagan yurish takroran hisoblanmaydi. |
| Natija | G‘alaba yoki mag‘lubiyat sababini ko‘radi | Bura hisobi yoki 6 krit yakuni tushuntiriladi. Qayta o‘ynash va chiqish mumkin. |

**Birinchi mashq.** «8♥ ni yoping» topshirig‘ida o‘yinchi 7♥ ni bossa, «7 kichik. 10♥ ni tanlang» degan izoh chiqadi. Faqat o‘quv rejimi to‘g‘ri javobni ko‘rsatadi. Tajribali odam mashqni o‘tkazib yuboradi.

## 5. Premium UX/UI va tillar

**Eskirgan qism.** Shisha effekti, yashil/ko‘k stol eskizlari va vertikal joylashuv haqidagi bandlar K14 va 17-bo‘lim bilan almashtirilgan. 44 piksel, kichik ekran va tillar bo‘yicha talablar amal qiladi.

K11 asosida shisha effekti faqat menyu va yordamchi qatlamlarda qo‘llanadi. Kartalar, hisob va tugmalarda to‘liq kontrast saqlanadi. Tanlov soni «Yurish · 2» kabi ko‘rinadi. Past quvvatli qurilmada xiralashtirish o‘rniga bir xil tusdagi fon ishlatiladi. Quyidagi ranglar va tillar sinov uchun taklif.

- **Stol.** Birinchi eskiz uchun to‘q yashil mato, och rangli kartalar, kam miqdorda oltin bezak. Ikkinchi eskiz uchun sokin ko‘k fon va yuqori kontrast. Ikkalasini bir xil o‘yin holatida sinaymiz. Ranglar hali tanlanmagan.
- **Boshqaruv.** O‘z kartalari pastda, raqiblar tepada, yurish markazda. Muhim tugmalar kamida 44 × 44 CSS piksel. Tanlov rang, ko‘tarilish va belgi bilan ifodalanadi. Ovoz, tebranish va harakatni kamaytirish sozlanadi.
- **Kichik ekran.** Menyu uchun 360 × 640 va 390 × 844, o‘yin stoli uchun yotiq 640 × 360 va 844 × 390 o‘lchamlarda 4 o‘yinchi, uzun ism, 12 yoki undan ko‘p karta bilan tekshirish. Kartani surmasdan ham tanlash mumkin. Telegram boshqaruvlari tugmalarni yopmasligi kerak.
- **Tillar.** Birinchi sinovga O‘zbekcha, English va Русский. Keyingi tillarni talabga qarab tanlaymiz. Til nomlari o‘z yozuvida ko‘rsatiladi. Telegram tili dastlabki tavsiya bo‘ladi. Qo‘lda tanlangan til ustun turadi.
- **Bir stol, turli tillar.** Server hamma uchun bir xil yurish hodisasini beradi. Bot buyruqlari, Mini App, qoidalar, xatolar va natijalar foydalanuvchi tilida chiqadi. Umumiy guruh taklifida o‘yin nomi va o‘rinlar soni ko‘rinadi. Tarjima yetishmasa inglizcha matn chiqadi.
- **Xalqaro nomlar.** Qoidalar mosligi aniqlangach «6 krit / Durak» nomini sinash. O‘ngdan chapga yoziladigan tillar uchun joylashuvni moslash imkonini saqlash.

## 6. Bir million foydalanuvchi va sifat mezonlari

**Ochiq M01.** Bir million deganda jami o‘ynaganlar yoki oyiga faol o‘yinchilar nazarda tutilishi va muddat kelishiladi. Tavsiya — avval kamida bir partiyani tugatgan 1 000 000 noyob odamni hisoblash. Oylik faol o‘yinchilar va bir vaqtdagi ulanishlarni alohida kuzatish.

| Savol | O‘lchov va dastlabki sinov maqsadi |
|---|---|
| Tez o‘rganiladimi? | Har bir sinov tilida 5 yangi odamdan kamida 4 tasi tashqi yordamsiz 60 soniyada botga qarshi birinchi to‘g‘ri yurishni qiladi. |
| Taklif qulaymi? | Til tanlangach, faol taklifdan stolga ko‘pi bilan 2 bosishda kirish. Taklifni ochganlardan nechasi o‘yin boshlaganini sanash. |
| O‘yin qaytishga arziydimi? | Birinchi partiyani tugatish, qayta o‘yin, ertasi kuni va 7-kuni qaytish ulushlarini til va rejim bo‘yicha kuzatish. Dastlabki natijalardan keyin maqsad belgilanadi. |
| Yuklama oshsa nima bo‘ladi? | 100 → 1 000 → 10 000 parallel ulanishda sinov. Har bosqichda yurish tasdig‘ining 95 foizi 500 ms ichida kelishini sinash. Hudud, qurilma va tarmoq alohida qayd etiladi. Bu quvvat hali isbotlanmagan. |

**Texnik talablar loyihasi.** [Telegram Mini Apps hujjati](https://core.telegram.org/bots/webapps) bo‘yicha kirish ma’lumoti serverda tekshiriladi. Server kartalarni tarqatadi, yurishlarni tekshiradi va har bir odamga faqat o‘z qo‘lini yuboradi. Bot raqibning yashirin kartalarini ko‘rmaydi. Bir o‘ringa ikki odam qo‘shilmaydi. Uzilish, bir xil so‘rov takrori va server qayta ishga tushishi sinovdan o‘tkaziladi. Tahlil yozuvlariga token, shaxsiy xabar va yopiq kartalar kiritilmaydi.

## 7. Ish tartibi

1. **Bajarildi.** Mavjud o‘yinlarni birga ko‘rish, yaxshi va noqulay joylarini qayd qilish, B01–B04 hamda D01–D04 ni kelishish.
2. **Bajarildi.** Ikki ko‘rinishdagi ekran eskizlari va bosib ko‘riladigan prototipni muhokama qilish. Til tanlash, taklif va birinchi yurishni tekshirish. Tanlangan yo‘nalish 17-bo‘limda.
3. **Kelishuvdan so‘ng.** Bot bilan mashq, yopiq stol, jonli o‘yin, qayta ulanish va natija. Ikkala o‘yinni 2, 3 va 4 kishida alohida tekshirish.
4. **Sinovdan keyin.** Ochiq raqib qidirish, reyting, mavsumlar, turnirlar va karta bezaklarini ma’lumotga qarab ustuvorlashtirish.

## 8. Tangalar va Premium

**Tanga** o‘yin ichidagi birlik. Pulga almashtirish va yechib olish rejalashtirilmagan. Premium KartaXona xizmatiga tegishli. Quyidagi ishlash tafsilotlari taklif.

### Birinchi kirish va do‘st taklifi

- Telegram orqali til tanlash → bonus miqdori va sharti → «Profil ochish va bonusni olish» → «Bot bilan mashq» yoki taklif qilingan stol. Alohida parol va telefon raqami so‘ralmaydi. Til yoki qurilma almashishi ikkinchi bonus bermaydi.
- «Do‘stni chaqirish» oynasida kutilayotgan va berilgan mukofotlar ajratiladi. Taklif havolasini foydalanuvchi o‘zi ulashadi. Yangi do‘st birinchi haqiqiy partiyani yakunlaganda taklif qiluvchiga tanga tushadi. Do‘stga K09 bonusi saqlanadi.
- O‘zini taklif qilish, avvalgi hisob, bir nechta taklif havolasi va takroriy so‘rovlar alohida tekshiriladi. Faqat birinchi yaroqli taklif hisoblanadi. Bir sabab uchun ikki marta tanga ajratilmaydi.
- Sinov miqdorlari — birinchi kirish 5 000, faol do‘st 2 000, kanal 1 000 tanga. Bular hali narx emas. Xarajat va ishlab topilgan tangalar nisbati, taklifdan birinchi partiyagacha yetganlar ulushi va 7-kun qaytishi bo‘yicha qayta tanlanadi.

### Kanal topshirig‘i

1. «Bepul tanga» oynasida hamkor nomi, kanal tili, nima uchun obuna so‘ralishi va mukofot miqdori avvaldan ko‘rinadi. Topshiriqni o‘tkazib yuborib, mashq qilish mumkin.
2. «Kanalni ochish» → foydalanuvchi o‘zi a’zo bo‘ladi → o‘yinga qaytadi → «Tekshirish». Faol stol va til yo‘qolmaydi.
3. Server [getChatMember](https://core.telegram.org/bots/api#getchatmember) orqali a’zolikni tekshiradi. Botga kanal administratori huquqi berilganini kampaniya ochilishidan oldin tekshiramiz.
4. Bitta foydalanuvchi va kampaniya uchun bir marta to‘lash. Bir vaqtda ikki tugma bosilishi, chiqib qayta kirish yoki aloqa uzilishi mukofotni ko‘paytirmaydi. Balans va tarix birgalikda yangilanadi.
5. «A’zolik topilmadi», «Tekshiruv vaqtincha ishlamayapti», «Avval olgansiz» alohida holatlar. Hamkor byudjeti tugasa taklif yashiriladi. Yangi va avvaldan mavjud a’zolarga qoida oldindan ko‘rsatiladi.

### Premium

Boshlanishiga bitta tarif. Taklif etilgan imtiyozlar — eksklyuziv stol va kartalar, shaxsiy statistika, qo‘shimcha kunlik bezak, reklamasiz interfeys. Karta tarqatish, raqib qo‘li, navbat va reytingda pullik ustunlik yo‘q.

Telegram ichidagi raqamli xarid uchun [Telegram Stars](https://core.telegram.org/bots/payments-stars) ishlatiladi. [Davriy obuna](https://core.telegram.org/bots/api#createinvoicelink) uchun 30 kun. Narx, yangilanish va bekor qilish sharti xariddan oldin ko‘rinadi. Muvaffaqiyatli to‘lovni server tekshiradi. To‘lov identifikatori qayta kelsa takroriy imtiyoz berilmaydi. Faol muddat, bekor qilish, qaytarish, yordam va boshqa qurilmada tiklash sinovdan o‘tadi.

**Qiziqishni saqlash.** Birinchi yakunlangan o‘yinda bezak, keyin haftalik mahorat vazifasi va do‘stlar bilan revansh. Tanaffus uchun yig‘ilgan mukofotlar olib qo‘yilmaydi. Reklama videosi alohida taklif, hali tasdiqlanmagan. O‘yin paytida taklif oynalari chiqmaydi. Sinovda qaytish, topshiriqni muvaffaqiyatli tugatish, xatolar va oynadan chiqib ketish ulushini birga o‘lchaymiz.

## 9. Texnik yechim

**Tanlov** — Rust va TypeScript. Dastlab bitta server dasturi, ichida o‘yin qoidalari, stol, Telegram va tanga hisobi alohida modullarda. Maqsad bir xil qoidalarni bot bilan mashqda ham, jonli o‘yinda ham ishlatish.

| Qism | Vosita | Vazifasi |
|---|---|---|
| Mini App | TypeScript, React, Vite, SVG, i18next | Kartalar, animatsiya, sensorli boshqaruv va tarjimalar |
| Jonli stol | Rust, [Tokio](https://tokio.rs/tokio/tutorial/channels), [Axum WebSocket](https://docs.rs/axum/latest/axum/extract/ws/), Serde | Navbat, taymer, server tasdiqlagan yurishlar va qayta ulanish |
| Telegram | [Teloxide](https://docs.rs/teloxide/latest/teloxide/) va Telegram Bot API | Bot buyruqlari, havolalar, kanal a’zoligi, to‘lov hodisalari |
| Doimiy saqlash | PostgreSQL va [SQLx](https://docs.rs/sqlx/latest/sqlx/) | Profil, o‘yin jurnali, mukofot, balans va Premium muddati |
| Kengaytirish | Bir nechta server zarur bo‘lganda Redis | Faol stollar manzili, raqib navbati, tezkor cheklovlar. Asosiy balans PostgreSQL’da. |
| Sinov | Rust testlari, proptest, Playwright, k6, tracing | Qoidalar, turli ekranlar, yuklama va muammolarni kuzatish |

**Python varianti.** [FastAPI](https://fastapi.tiangolo.com/advanced/websockets/), aiogram va PostgreSQL bilan ham boshlash mumkin. Python tajribasi kuchli jamoa prototipni tezroq chiqarishi mumkin. Rust tanlovi uzoq yashovchi ulanishlar va o‘yin holatini qat’iy boshqarish maqsadiga asoslanadi. KartaXona uchun ikki tilning ishlash tezligi hali o‘lchanmagan.

**Ishonchlilik mezonlari**

1. Har bir stolga bittadan mas’ul jarayon. Harakatda stol, o‘yinchi, so‘rov raqami va kutilgan holat versiyasi bo‘ladi. Kechikkan yurish keyingi navbatga o‘tmaydi.
2. Oxirgi tasdiqlangan holat va undan keyingi hodisalardan tiklash. O‘yin tugashi va mukofot yozuvi uzilishdan keyin ham faqat bir marta bajariladi.
3. Har yurishdan so‘ng 36 karta takrorlanmasligi, yakunda 120 ochko, qo‘l maxfiyligi va jarima chegaralari tekshiriladi. Botga boshqa qo‘llar berilmaydi.
4. Bir million hisobni bir million bir vaqtdagi ulanishdan ajratamiz. Masalan, 1% bir vaqtda kirsa 10 000 ulanish yoki hammasi to‘rt kishilik stolda bo‘lsa 2 500 stol. Bu taxminiy ssenariy. Aloqa uzilishi, birdan qaytish va baza sekinlashishi ham yuklama sinoviga kiradi.

## 10. Durak sinovidan keyingi UX talablari loyihasi

[Telefon sinovi](Durak-tahlil.md) asosida. Bu bandlar o‘yin qoidalarini o‘zgartirmaydi.

| ID | Taklif | Qabul qilish mezoni |
|---|---|---|
| U01 | Karta surish va bosib tanlash | Tanlangan kartalar soni ko‘rinadi. Surish bitta yurish qiladi. Yopishda maqsad karta ajraladi |
| U02 | Holatga mos harakat | «Olaman», «Bito» va «Yurish» faqat o‘z holatida chiqadi. Noto‘g‘ri karta sarflanmaydi, sabab tushuntiriladi |
| U03 | Tayyorlik va kutish | Summasi, qoida, odamlar va tayyorlik ko‘rinadi. Raqib ketganda sabab va qayta qidirish chiqadi |
| U04 | Natija va revansh | O‘zgarishdan oldingi balans, kirish, mukofot va komissiya ajratiladi. «Yana o‘ynash» taklifi shu raqiblarga yuboriladi |
| U05 | Qisqa qoida izohi | Rejim belgisi yonida nom va misol. «Qoidalar» o‘yin qoidasini ochadi. Maxfiylik alohida bo‘ladi |

## 11. Yangilanishlar jurnali

Yangi fikr kelganda tegishli bo‘limni yangilaymiz va quyidagi jadvalga yozuv qo‘shamiz. Ko‘rilgan imkoniyat taklif bo‘lib qoladi. Kelishilgan qaror K raqami oladi. Qaror o‘zgarsa oldingi yozuv tarixda saqlanadi.

| Sana | Nashr | O‘zgarish | Holat |
|---|---|---|---|
| 2026-12-20 | 0.1 | K01–K06, dastlabki 6 namuna, qoidalar, ko‘p tilli interfeys, sifat mezonlari | Muhokamada |
| 2026-12-20 | 0.2 | K07–K08, kanal mukofoti, Premium, Elvista ilovasi tahlili | Ikki yangi talab tasdiqlandi. Tafsilotlar muhokamada. |
| 2026-12-20 | 0.3 | K09–K11, ro‘yxat bonusi, do‘st taklifi, dizayn. [Telefon sinovi](Burkozel-tahlil.md) va texnik tanlov | Dizayn va bonuslar tasdiqlandi. Rust taklif bosqichida. |
| 2026-12-20 | 0.4 | K12. [Durak telefon tahlili](Durak-tahlil.md), vertikal stol, qoida izohi va o‘yin yaratish oqimi | Texnik tavsiya qabul qilindi. Durak kuzatuvi davom etmoqda. |
| 2026-12-20 | 0.5 | Durak’da jonli stol, xato yurish, kozir bilan yopish, tugmalar va chiqish sinovi. U01–U05 | Asosiy tekshiruv tugadi. O‘tkazish yurishi kuzatilmadi. |

**Keyingi kuzatuv shakli** — o‘yin va havola · ekran yoki vaqt belgisi · foydalanuvchi vazifasi · qulaylik yoki to‘siq · KartaXona uchun taklif · sinov mezoni · qaror.

## 12. Umumiy rozilikdan keyingi tanlovlar

Foydalanuvchi barcha tavsiyalarni ma’qulladi. Quyidagi boshlang‘ich sozlamalar agent tomonidan shu rozilik asosida tanlandi. Bu bo‘lim oldingi ochiq savollarni almashtiradi. Sozlamalarni keyinchalik foydalanish natijalari asosida o‘zgartirish mumkin. Kuzatilmagan imkoniyatlar raqib ilovasida tekshirildi deb hisoblanmaydi.

| Qism | Tanlov |
|---|---|
| Bura | 36 karta, qo‘lda 4 ta, jami 120 ochko. Bir mastdan 1–4 karta yurish. Standart seriya 12 jarimagacha, qo‘shimcha tanlovlar 6 va 8. |
| Bura hisobi | 2 kishida 0 ochko uchun 6, 1–30 uchun 4, 31–59 uchun 2 jarima. 61 va undan ko‘p uchun 0. 60–60 durangda keyingi yutqazganga qo‘shimcha 4 jarima, ketma-ket durangda qarz saqlanadi. 3–4 kishida 0 uchun 6, 1–20 uchun 4, 21–39 uchun 2, 40+ uchun 0. |
| Bura kombinatsiyasi | To‘rtta kozir navbatsiz yurish huquqi. Molodka (kozir bo‘lmagan bitta mastdagi to‘rt karta), kozir tuzi bor uch tuz, to‘rtalasi A/10 dan iborat to‘plam ham qo‘llanadi. Teng da’voda navbat bo‘yicha yaqin o‘yinchi ustun. |
| 4 kishilik Bura | Har kim o‘zi uchun va alohida 2×2. Sheriklar qarama-qarshi o‘tiradi. Juftning ochkolari birlashtiriladi va ikki tomonlik jarima jadvali ishlaydi. Standart ochiq tashlash, yopiq variant stol sozlamasida. Har kim o‘z to‘plagan ochkosini, hamma umumiy jarimalarni ko‘radi. |
| Seriya yakuni | Limitga yetganlar chiqadi, qolganlar davom etadi. Bir nechta odam limitga yetsa avval kamroq jarima, keyin oxirgi tarqatishda ko‘proq ochko ustun. To‘liq teng natijada o‘rin bo‘linadi. Ikki tomonlik teng limitda bitta hal qiluvchi tarqatish, tenglik bo‘lsa takrorlanadi. |
| Durak | 36 karta, 6 tadan. Standart ustiga tashlash, qo‘shimcha o‘tkazish varianti. Himoyachining faqat ikki yonidagi o‘yinchi mos qiymat qo‘shadi (egasining qarori, 2026-12-26), asosiy hujumchi birinchi. Qayta o‘yinni yutqazgandan keyingi o‘yinchi boshlaydi. |
| Durak chegaralari | Birinchi hujum 5, keyingilari 6, har doim himoyachining hujum boshidagi kartalar sonidan oshmaydi. «Olaman»dan keyin ham shu chegarada qo‘shish mumkin. Himoya boshlanmasdan mos qiymat bilan o‘tkaziladi, keyingi himoyachida yetarli karta bo‘lishi kerak. |
| Durak maxsus holatlari | Kozir 6 ni almashtirish va so‘nggi 6 uchun maxsus jarima standartda o‘chiq. Oxirgi ikki o‘yinchi bitta yakuniy muvaffaqiyatli himoyada kartasiz qolsa durang. Oxirgi kartali o‘yinchi yutqazadi. |
| Tillar va ko‘rinish | O‘zbekcha, inglizcha, ruscha. Ko‘rinish K14 va 17-bo‘lim bo‘yicha: Burkozel uslubi, yotiq stol, klassik koloda. Oldingi «to‘q yashil stol va shisha effektli menyu» tanlovi bekor qilingan. |
| Bonuslar | Sinov davri uchun kirish 5 000, faol do‘st 2 000, kanal 1 000 tanga. Miqdor sozlanadi. Reklama videosi, reyting, mavsum va turnirlar keyingi bosqich doirasiga qabul qilindi. |
| Premium | Dastlab bitta tarif. Bezaklar, batafsil statistika, reklamasiz interfeys va qo‘shimcha mukofotlar. Oylik narx xarajat hisobidan keyin belgilanadi, tarixda hali taklif qilinmagan narx tasdiqlangan deb yozilmaydi. |
| O‘sish maqsadi | Kamida bir partiya tugatgan 1 mln noyob o‘yinchi. Oy va kunlik faollik alohida o‘lchanadi. Kafolatlangan muddat belgilanmagan. |

## 13. Bepul sinov hostingi

2026-yil 20-dekabrda rasmiy hujjatlar tekshirildi. **Tavsiya** — Render Free Web Service’da Rust serveri va tayyor Mini App fayllari, Neon Free’da PostgreSQL. Telegram yangiliklari webhook bilan keladi. Domen va HTTPS uchun dastlab hosting bergan manzil yetarli. Joylashtirish hali bajarilmadi.

- [Render Web Services](https://render.com/docs/web-services) Rust va Docker’ni, [WebSocket](https://render.com/docs/websocket) jonli ulanishlarni qo‘llaydi.
- [Render Free](https://render.com/docs/free) 15 daqiqa kiruvchi HTTP yoki WebSocket xabari bo‘lmasa uxlaydi. Keyingi ochilish taxminan bir daqiqa. Ishlayotgan stolning o‘zi bu muddatda uxlaydi deb bo‘lmaydi, ammo platforma xizmatni qayta ishga tushirishi mumkin.
- Har workspace uchun oyiga 750 bepul xizmat soati. Trafik, build va resurs cheklovlari ham bor. Aniq sig‘imni ulanishlar bilan sinash kerak. Render bepul xizmatini production uchun tavsiya qilmaydi.
- Lokal fayllar restartda yo‘qoladi. Profil, balans, mukofot va o‘yin holati tashqi bazada saqlanadi. Render bepul PostgreSQL’i 30 kunda tugashi sabab tanlanmadi.
- [Neon Free](https://neon.com/pricing) vaqt cheklovisiz, kvotalar ichida. Hozir loyiha uchun 100 CU-soat/oy, 1 GB saqlash va 5 GB chiqish trafiki ko‘rsatilgan. Baza ishlatilishidagi kvota ham kuzatiladi.
- Avval kichik yopiq sinov. Ommaviy reklama va jonli auditoriyani kengaytirish oldidan doim ishlaydigan pullik serverga o‘tish. Limit, qayta ulanish, balans tiklash va sovuq ochilish o‘lchanadi. Tariflarni joylashtirish kuni qayta tekshiramiz.

| Sana | Nashr | O‘zgarish |
|---|---|---|
| 2026-12-20 | 0.6 | Umumiy rozilik, qoidalarning boshlang‘ich tanlovlari, bonuslar va Render + Neon bepul sinov rejasi |
| 2026-12-20 | 0.7 | UptimeRobot monitoringi va Render uyqu rejimiga ta’siri kiritildi |

### UptimeRobot bilan sinov monitoringi

Foydalanuvchi taklifi qabul qilindi. [UptimeRobot Free](https://uptimerobot.com/pricing/) HTTP manzilni har 5 daqiqada tekshiradi. Render 15 daqiqa kiruvchi trafiksiz qolganda uxlagani sabab, muvaffaqiyatli muntazam so‘rovlar odatiy uyquning oldini olishi kutiladi. Bu Renderning uzluksiz ishlash kafolati emas.

Joylashtirilganda haqiqiy Rust serveridagi GET /health manzili HTTP monitor sifatida beriladi. Statik faylga yoki boshqa hostingga so‘rov yuborish serverning ishlayotganini tekshirmaydi. Oddiy health tekshiruvi bazaga so‘rov yubormaydi. Baza tayyorligi alohida /ready tekshiruvida baholanadi.

Monitoringdagi uzilish xabari yoqiladi. Doim yoqilgan xizmat 31 kunlik oyda 744 soat ishlaydi. [Render](https://render.com/docs/free) workspace uchun 750 soat ajratadi, shu sabab shu workspace’dagi boshqa bepul xizmatlar ham hisobga olinadi. Resurs, trafik, platforma restarti va baza kvotalari saqlanadi. Monitoringni ulash hali bajarilmagan.

## 14. UX va foydalanuvchilarni jalb qilish — tasdiqlangan talablar

X01–X10 foydalanuvchi tomonidan tasdiqlandi. Jadvaldagi bosqichlar saqlanadi. Maqsad bonus uchun kirgan odamning haqiqiy o‘yinni boshlashi, tushunishi va do‘sti bilan qaytishi. Yechimlar prototip va foydalanuvchi sinovida tekshiriladi.

| ID | Ustuvorlik | Ekran yoki holat | Taklif va tekshiruv |
|---|---|---|---|
| X01 | Birinchi versiya | Havola va birinchi kirish | Taklifda «Bura · 3/4 · bitta joy bo‘sh» kabi haqiqiy stol ma’lumoti. Kirishda do‘st kutayotgan stol saqlanadi. To‘lgan havolada sabab va yangi stol ochish taklifi. |
| X02 | Birinchi versiya | Boshlash | Bitta asosiy tugma. Yangi odamga «Bepul mashq», do‘st taklifida «Stolga qo‘shilish», qaytgan odamga «Davom ettirish». Bonus kichik tasdiq sifatida ko‘rinadi va o‘yinni berkitmaydi. |
| X03 | Birinchi versiya | O‘rgatish | O‘yin davomida bitta qisqa maslahat. «Kartani tanlang» → «Endi yoping». Tajribali odam o‘tkazadi. Mashqda xatoni qaytarish mumkin, jonli raqiblar bilan qoidalar barcha uchun teng. |
| X04 | Birinchi versiya | Raqib qidirish | Standart qoida, 2 kishi va boshlang‘ich summa bilan tez qidirish. Yangi odamlarga yaqin tajribali raqibga ustuvorlik. Haqiqiy taxminsiz kutish vaqti yozilmaydi. 15 soniyadan keyin bekor qilish, do‘st taklifi yoki alohida «Bot bilan mashq» taklifi. |
| X05 | Birinchi versiya | Boshqaruv | 44 × 44 CSS piksel asosiy tugmalar. Qo‘lda karta ko‘payganda keraklisini kattalashtirib tanlash. Tanlanganlar soni, qaytarib olish va server kutayotgan holat ko‘rinadi. Faqat rang bilan xabar berilmaydi. |
| X06 | Birinchi versiya | Qiyin holat | «Raqib ulanmoqda», «Yurish yuborilmoqda», «Natija hisoblanmoqda» holatlari ajratiladi. Xato yoki ortiqcha bosish qo‘shimcha tanga sarflamaydi. Chiqishda partiyaga ta’sir tushuntiriladi. |
| X07 | Birinchi versiya | Natija | Hisob sababi bir jumlada, balans o‘zgarishi yozuvda. «Yana o‘ynash» asosiy amal. Mag‘lubiyatda keyingi o‘yinga bitta foydali maslahat. Xarid oynasi avtomatik ochilmaydi. |
| X08 | Birinchi versiya | Do‘st jalb qilish | Taklif qiluvchi va taklif etilganning foydasi aniq ko‘rinadi. Mukofot birinchi tugallangan partiyadan keyin. Natijani ulashish foydalanuvchi bosganda. Do‘stlarning qo‘li va shaxsiy yozishma ulashilmaydi. |
| X09 | Keyingi bosqich | Kunlik maqsad | 1–3 ta qisqa va ixtiyoriy vazifa. Masalan «Bir partiya tugating». Tanlanadigan stol bezagi va do‘stlar orasidagi haftalik musobaqa. Kun o‘tkazish yig‘ilgan mukofotni olib qo‘ymaydi. |
| X10 | Keyingi bosqich | Premium va eslatma | Do‘konda bezakni o‘z stolida ko‘rib chiqish. Premium sinovi bo‘lsa muddati aniq, avtomatik obunaga ulanmaydi. Eslatma foydalanuvchi tanlovi bilan, mahalliy vaqtga mos va oson o‘chiriladi. |

**Soddalik asosi.** [NN/g](https://www.nngroup.com/articles/progressive-disclosure/) kam ishlatiladigan sozlamalarni keyingi oynada ko‘rsatishni tavsiya qiladi. [Qisqa maslahatlar](https://www.nngroup.com/articles/mobile-instructional-overlay/) bitta harakatga qaratiladi. [W3C](https://www.w3.org/WAI/WCAG22/Understanding/target-size-minimum.html) tugmalarning o‘lchami va oralig‘i xato bosishni kamaytirishga xizmat qilishini tushuntiradi. 44 piksel KartaXona uchun tanlangan qulaylik mezoni.

**Prototipni tekshirish.** O‘zbekcha, ruscha va inglizcha uchun har birida 5 yangi odam. Taklifdan stolga kirish, birinchi to‘g‘ri yurish, kozirni topish, noto‘g‘ri yurishni tushunish va natijadan qayta o‘ynash vazifalari beriladi. Harakatlar, vaqt, xatolar va tashqi yordam qayd etiladi. Bu kichik test dastlabki to‘siqlarni aniqlaydi, million foydalanuvchiga mosligini isbotlamaydi.

**Ishga tushgach.** Taklif ochish → til → stolga kirish → birinchi yurish → partiya tugashi → revansh ketma-ketligi o‘lchanadi. D1/D7 qaytish, raqib kutish, uzilishdan tiklanish va shikoyatlar kuzatiladi. Bonus miqdori va ekran variantlari bittadan o‘zgartirib tekshiriladi. Mukofot uchun yaratilgan hisoblar va haqiqiy qaytgan o‘yinchilar alohida baholanadi.

| Sana | Nashr | O‘zgarish |
|---|---|---|
| 2026-12-20 | 0.8 | X01–X10, birinchi o‘yin, taklif, tushunarli boshqaruv, revansh va sinov mezonlari. Yangi bandlar taklif holatida. |
| 2026-12-20 | 0.9 | X01–X10 tasdiqlandi. Qurilish bosqichlari va dastlabki muddat bahosi qo‘shildi. |

## 15. Qurilish muddati

**Rejalash bahosi.** Bitta tajribali dasturchi AI yordamida to‘liq ish kuni ishlashi, hisoblar va tokenlar tayyorligi, qoidalar o‘zgarmasligi hamda dizayn bo‘yicha fikr tez berilishi faraz qilingan. Bu bosqichlar ish boshlangan kundan hisoblanadi. Hali ishlab chiqish tezligi o‘lchanmagan, sanalar kafolat emas. Birinchi ishlaydigan ikki kishilik o‘yindan keyin baho yangilanadi.

| Natija | Boshlanishdan jami vaqt | Tekshiriladigan holat |
|---|---|---|
| Bosib ko‘riladigan dizayn prototipi | 5–10 ish kuni | Til, bosh sahifa, stol, qo‘l boshqaruvi va natija yo‘li. To‘liq jonli server talab qilinmaydi. |
| Yopiq sinov versiyasi | 4–6 hafta | Ikkala o‘yinning asosiy qoidalari, bot, 2–4 kishilik stollar, taklif, qayta ulanish va bazadagi hisoblar. |
| Birinchi ommaviy versiya | 8–12 hafta | Kelishilgan asosiy variantlar, 2×2, uch til, bonus va takliflar, kanal tekshiruvi, Premium, foydalanuvchi sinovi va asosiy yuklama tekshiruvi. |
| Keyingi imkoniyatlar | 12–20 hafta | Mavsum, turnirlar, kengaytirilgan bezaklar, vazifalar, mos raqib topishni takomillashtirish va o‘sish bo‘yicha o‘lchovlar. |

Eng katta noaniqliklar o‘yinlardagi kam uchraydigan holatlar, jonli partiyani uzilishdan tiklash, takroriy to‘lov va mukofotlar, 2×2 yakuni hamda yangi odamlar bilan sinov. Bir millionga yetish marketing va qaytish ko‘rsatkichlariga ham bog‘liq. Bir million bir vaqtdagi ulanish quvvati ushbu muddatning natijasi sifatida va’da qilinmaydi.

Bosqichni tayyor deb hisoblash uchun kod mavjudligi yetmaydi. Ikki haqiqiy Telegram hisobida stolga kirish, partiyani tugatish, qayta kirishda o‘z qo‘lini tiklash va balansni aynan bir marta hisoblash ishlashi kerak. Bepul hosting yopiq sinovga, pullik doimiy server ommaviy versiyaga rejalashtiriladi.

## 16. Birinchi interaktiv dizayn

**Tarix.** Bu bo‘limdagi birinchi ko‘rinish rad etilgan va 17-bo‘lim bilan almashtirilgan. Kodi work/dizayn-v1 ichida saqlanadi.

Foydalanuvchining professional dizayn yaratish topshirig‘i asosida [prototip](KartaXona-dizayn/index.html) tayyorlandi. [Ko‘rish va sinash yo‘li](KartaXona-dizayn/README.md) alohida yozildi.

- Telefon va kompyuterga mos bosh sahifa, Bura va 6 Krit tanlovi, uch tildagi muhim matnlar.
- Yangi o‘yinchi uchun mashq va doimiy o‘yinchi uchun tez boshlash.
- Stol sozlash, 2/3/4 o‘rinli xona ko‘rinishi, namunaviy qo‘shilish, tilni almashtirganda taklifni saqlash.
- Bura uchun ikki karta tanlash, 6 Krit uchun to‘g‘ri/noto‘g‘ri yopish, olish izohi, natija va qayta mashq.
- Mukofotlar, balans tarixi, takroriy namuna bonusini bloklash, profil, Premium namoyishi, qayta ulanish oynasi.

Karta rasmlari va belgilar original SVG/CSS bilan chizildi. To‘q yashil, oltin va iliq oq ranglar ishlatildi. Bu bosqichda tez ochib ko‘rish uchun mustaqil HTML/CSS/JavaScript ishlatildi. Asosiy mahsulotning Rust va React/TypeScript texnik qarori saqlanadi.

Prototipdagi odamlar, balanslar, matchmaking va o‘yin jarayoni namuna. To‘liq o‘yin qoidalari, real multiplayer, Telegram hisoblari, kanal tekshiruvi va to‘lovlar ulanmagan. Jonli o‘yinda o‘tkazish va barcha maxsus qoidalar bu dizayn ssenariysida bajarilmaydi.

Chromium’da 360 × 640, 390 × 844, 1440 × 1000 o‘lchamlar, uch til, klaviatura fokusi, dialoglar, xato yurish, qayta ulanish, namuna mukofotlari va fayldan ochish tekshirildi. Android va iOS Telegram ichidagi tekshiruv keyingi bosqichda.

| Sana | Nashr | O‘zgarish |
|---|---|---|
| 2026-12-20 | 1.0 | Bosib ishlaydigan dizayn prototipi, uch o‘lchamdagi ko‘rinishlar va UX yo‘llarining brauzer sinovi |

## 17. Yangi dizayn qarori va klassik kartalar

Foydalanuvchi birinchi minimalistik/glassmorfizm ko‘rinishini rad etdi. Quyidagi qarorlar K11, 5-bo‘limning rang va vertikal stol ko‘rsatmalarini hamda 16-bo‘limdagi birinchi eskizni almashtiradi.

- Asos Burkozel’da ko‘rilgan rang va joylashuv. Bosh sahifada yog‘och fon, tepada katta KartaXona nomi, markazda «O‘yinni boshlash» va «Onlayn», pastki burchaklarda dumaloq boshqaruv.
- Onlayn sahifada yuqorida profil va valyuta paneli, chapda reyting, o‘ngda stollar. Yopiq/ochiq stol va yangi stol shu joyda.
- Stol bezakli ko‘k-yashil mato, o‘rtada oltin-bej oval va qizg‘ish gul bezaklari bilan. Raqiblar tepada va yonlarda, qo‘l pastda, kozir yuqori o‘ngda, dasta uning yonida, hisob pastki o‘ngda.
- Telefon o‘yini majburiy yotiq holatda. Tik ekranda aylantirish ko‘rsatmasi. Qayta aylantirganda karta tanlovi va mashq holati saqlanadi. Haqiqiy Telegram orientation API integratsiyasi serverli bosqichda tekshiriladi.
- Durak «Olaman», «Bito», «Yopish» va «O‘tkazish» amallari shu qora-jigarrang va oltin tugmalar uslubida.
- Foydalanuvchi suratdagi sodda belgilar va geometrik qirol o‘rniga klassik koloda grafikalarini so‘radi. 36 ta to‘liq SVG yuz qo‘shildi. 6–10 belgilar soni va joylashuvi tayyor kolodadan, J/Q/K esa an’anaviy ikki tomonlama tasvirlardan olinadi.
- Koloda manbasi [Vector Playing Cards](https://github.com/notpeter/Vector-Playing-Cards). Public domain deb e’lon qilingan asl SVGlar o‘zgarishsiz mahalliy assets/cards ichida. Mualliflar va commit SOURCE.md’da qayd etildi.
- Fonlar built-in imagegen bilan yangidan tayyorlandi. Promptlar assets/GENERATED-ASSETS.md’da. Ilova skrinshotlari fon sifatida joylashtirilmadi.

Yangilangan [dizayn](KartaXona-dizayn/index.html) va [36 karta ko‘rinishi](KartaXona-dizayn/koloda.html) mahalliy ochiladi. Hali to‘liq Telegram bot va server yaratilmagan. O‘yin ssenariysi, xonalar, raqiblar va balanslar namuna.

Tekshiruv Chromium’da 1440 × 900, 844 × 390, 640 × 360, 390 × 844 va 360 × 640 o‘lchamda o‘tkazildi. Uch til, tik-yotiq o‘tishda tanlov saqlanishi, Bura’da ikki kartalik yurish, Durak’da noto‘g‘ri/yopish/olish/o‘tkazish, qayta ulanish, 4 o‘yinchi joylashuvi va xona sinovlari o‘tdi. Brauzerda runtime xatosi qayd etilmadi.

| Sana | Nashr | O‘zgarish |
|---|---|---|
| 2026-12-20 | 1.1 | Burkozel asosidagi dizayn, majburiy yotiq stol, to‘liq klassik 36 karta va Durak boshqaruvi |
| 2026-12-20 | 1.2 | Ichki ziddiyatlar tuzatildi. K11 bekor qilindi, K14 qo‘shildi. Bura yurishi hamma joyda 1–4 karta. B01–B04 va D01–D04 hal qilingan deb belgilandi. 5-, 12- va 16-bo‘limlardagi eskirgan dizayn bandlari belgilandi. Molodka izohi qo‘shildi. |

## 18. Qurilish boshlanishi, ligalar, turnirlar va Stars

Foydalanuvchi botni yaratishni boshlashni, Rust’da qilishni, o‘yinni tanga tikib o‘ynashni, Stars bilan ham o‘ynashni, ligalar va turnirlarni so‘radi. Quyidagi bandlar shu so‘rov va agent maslahatlaridan iborat.

### Stars va «pul bilan o‘ynash» chegarasi

- O‘yinchilar o‘zaro **o‘yin tangasi** tikadi. Tanga kirish bonusi, kunlik sovg‘a, vazifalar, do‘st taklifi, kanal topshirig‘i va Stars xaridi orqali keladi.
- **Stars faqat bir tomonga ishlaydi.** Stars → tanga, Premium, bezak yoki turnir chiptasi. Tanga yoki yutuq hech qachon Stars’ga, pulga yoki boshqa qiymatga qaytarilmaydi, o‘yinchilar o‘rtasida sotilmaydi.
- **Stars’ni to‘g‘ridan to‘g‘ri tikish bajarilmaydi.** Sabablar: (1) yutgan odam haqiqiy qiymat oladi, bu ko‘p mamlakatlarda, jumladan O‘zbekistonda, litsenziyasiz qimor hisoblanadi; (2) Telegram Stars faqat raqamli tovar va xizmat uchun, qimor uchun ishlatilmaydi va bunday bot bloklanishi mumkin; (3) Bot API Stars’ni o‘yinchiga yutuq sifatida o‘tkazish yo‘lini bermaydi. Shu sabab qaror K19 sifatida o‘zgartirildi.
- Natijada o‘yinchi uchun tajriba Burkozel’dagidek qoladi: katta summali stollar, ko‘p tanga yutish, Stars bilan tanga to‘ldirish.
- Yoshga oid cheklov, xarid chegarasi va javobgar o‘yin eslatmalari joylashtirishdan oldin aniqlanadi. Tangalar iqtisodi (bonuslar, komissiya, inflyatsiya) yopiq sinovda o‘lchanadi.

### Tikishli stollar

- Stol yaratishda tikish summasi tanlanadi. Boshlang‘ich qatorlar 100, 500, 1 000, 5 000, 10 000 tanga. Balans yetmasa stolga kirilmaydi.
- O‘yin boshlanganda har bir o‘yinchidan tikish «muzlatiladi». Natijada g‘olib(lar) bankni oladi, komissiya chegirilgan holda. Taklif: 5%, Premium uchun bir xil — Burkozel’dagi tarifga bog‘liq komissiya pullik ustunlik bo‘lgani uchun olinmaydi.
- Chiqib ketgan yoki uzilib qaytmagan o‘yinchi mag‘lub hisoblanadi. Balans o‘zgarishi har doim bir marta yoziladi (idempotent tranzaksiya).
- Bot bilan mashq tikishsiz.

### Ligalar va mavsumlar

- Har bir o‘yin uchun alohida reyting (Elo/Glicko turidagi ball). Faqat tikishli jonli partiyalar hisoblanadi, bot bilan mashq hisoblanmaydi.
- Ligalar: Bronza, Kumush, Oltin, Platina, Olmos, Usta. Mavsum 4 hafta. Oxirida yuqori qism ko‘tariladi, pastki qism tushadi. Mavsum mukofoti: tanga, bezak, nishon.
- Bir hisob bilan ikki marta o‘ynash va kelishilgan o‘yin (bir odamning ikki hisobi) bo‘yicha kuzatish: bir xil juftlik bilan kuniga hisoblanadigan partiyalar soni cheklanadi.

### Turnirlar

- **Tizim turnirlari:** jadval bo‘yicha, masalan har kuni kechqurun. Kirish tanga yoki Stars bilan sotib olingan chipta. Mukofot tanga, bezak, nishon, Premium kunlari — qaytarib bo‘lmaydigan qiymatlar.
- **Foydalanuvchi turnirlari:** do‘stlar yoki kanal uchun yopiq turnir. Egasi o‘yin, odam soni (8/16/32), kirish summasi va boshlanish vaqtini tanlaydi. Taklif havolasi orqali yoziladi.
- Format: birinchi versiyada olimpiya tizimi (yutqazgan chiqadi), juftliklar bo‘yicha seriya. Keyin «Shveytsariya» tizimi.
- O‘yiniga vaqtida (3 daqiqa) kelmagan o‘yinchi yutqazadi, raqibi o‘tadi. Ikkalasi ham kelmasa hech kim o‘tmaydi; finalga hech kim kelmasa turnir bekor bo‘ladi, badallar qaytadi.
- «Boshlash» bosilgach qatnashchilarga xabar beriladi, turnir 10 soniyadan keyin boshlanadi. Ilovadan chiqib ketganlarni bot chaqiradi.
- **Viloyatlar jangi** (egasining topshirig‘i, 2026-12-25). O‘yinchi viloyatini tanlaydi (12 viloyat, Qoraqalpog‘iston, Toshkent shahri). Bura yoki Durakda tirik raqibni har yutgani viloyatiga bir ochko. Bot bilan o‘yin hisoblanmaydi, bir raqib bilan kuniga 5 tagacha o‘yin hisobga o‘tadi. Muddat (3, 7, 15 yoki 30 kun) tugaganda ochkosi eng ko‘p viloyat yutadi: kamida 10 g‘alabasi bor eng zo‘r 5 o‘yinchi katta sovrin va sotilmaydigan «Toj» karta orqasini, qolgan g‘alabalilar kichik sovrin oladi. Sovrin faqat o‘yin tangasi (K16, K19). Jangni ega admin paneldan boshlaydi.
- **Guruhdagi takliflar** (egasining topshirig‘i, 2026-12-27). Hammaga ochiq stol ochilishi bilan KartaXona guruhiga do‘stlarga boradigandek rasmli taklif chiqadi, stol to‘lsa o‘chadi. Rasmiy turnir boshlangunicha guruhda bir necha marta eslatiladi, har yangisi eskisining o‘rniga. Faqat do‘stlar uchun ochilgan stol va turnir aytilmaydi. Hech kim kirmasa, ilovadagilar stol ochgan odam nomidan chaqiriladi.
- **AI raqib** (egasining topshirig‘i, 2026-12-26). Ochiq stolga belgilangan vaqtda (boshida 30 soniya, admin panelda 5–600, 0 = o‘chirilgan) odam kelmasa bo‘sh o‘rinlarga AI o‘tiradi, nechta stol bo‘lsa shuncha. Hech kim stol ochmagan bo‘lsa o‘zi stol ochadi va ilovada bo‘sh turganlarni chaqiradi; 20 soatdan beri kirmaganga bot xabar yozadi (10:00–21:00, kuniga ko‘pi bilan bitta, javob bermasa uch kunda bir, to‘rttadan keyin to‘xtaydi, xabarda «Menga yozmang» tugmasi). Ismi rozilik bergan adminning ismi va rasmi bilan «Ism AI»: odam kim bilan o‘ynayotganini biladi. To‘qima nomlar ishlatilmaydi: hech bir admin rozilik bermagan bo‘lsa AI o‘ynamaydi. AI raqib kartasini ko‘rmaydi. Tikish 1 000 gacha va bir odam kuniga AI’dan 10 000 tangagacha yutadi, undan ortig‘i tikishsiz o‘ynaladi (tikish qaytadi). AI o‘yinlari reyting va viloyatlar jangiga kirmaydi. O‘yinchi «Odam kutaman»ni bossa AI kelmaydi. Oldingi «botga avto-o‘yin yo‘q» qarori mashq o‘yiniga tegishli bo‘lib qoladi.

### Texnik tuzilma

| Qism | Joy | Holat |
|---|---|---|
| O‘yin qoidalari dvigateli | server/crates/core | Bura boshlandi, testlar bilan |
| O‘yin serveri (Axum, WebSocket) | server/crates/server | Rejada |
| Telegram bot (Teloxide) | server/crates/bot | Rejada |
| Tanga daftari, liga, turnir | PostgreSQL + server | Rejada |
| Mini App | outputs/KartaXona-dizayn → React/TypeScript | Rejada |

Har bir qismning yo‘riqnomasi o‘z papkasidagi README.md da. Qurilish holati server/README.md da yuritiladi.

### Agent maslahatlari

1. **Qoidalar avval.** Server, bot va to‘lov qoidalar dvigateli testlardan o‘tgandan keyin quriladi. Bura → Durak tartibida.
2. **Server hakam.** Mini App faqat ko‘rsatadi va so‘rov yuboradi. Karta tarqatish, yurishni tekshirish, tanga hisobi faqat serverda.
3. **Birinchi tez quvonch.** /start → bitta tugma → 10 soniyada bot bilan o‘yin. Ro‘yxat, bonus va til bir oynada.
4. **Har kuni qaytish sababi.** Kunlik tanga, 1–3 ta oddiy vazifa, liga jadvali, kechki turnir.
5. **Revansh va do‘st.** Natijadan keyin «Revansh» asosiy tugma. Do‘st havolasi aynan o‘sha stolga olib kiradi.
6. **Pullik ustunlik yo‘q.** Premium bezak, statistika va qulaylik beradi. Qolgan kartalar jadvali yoki komissiya chegirmasi pullik bo‘lmaydi.
7. **Firibgarlikka qarshi.** Bir nechta hisob, kelishilgan o‘yin, bot dasturlar. Tikish va liga ballari shunga qarab cheklanadi.
8. **Tokenni chatga yozmaslik.** Bot tokeni va baza paroli faqat hosting sozlamalarida saqlanadi.

| Sana | Nashr | O‘zgarish |
|---|---|---|
| 2026-12-20 | 1.3 | K15–K19. Rust’da qurilish boshlandi. Tikishli stollar, ligalar, turnirlar. Stars faqat xarid uchun. Agent maslahatlari. |
