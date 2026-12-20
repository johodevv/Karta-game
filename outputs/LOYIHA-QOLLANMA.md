# KartaXona · to‘liq loyiha to‘plami

Bu qo‘llanma ish stolidagi kartaxona papkasidan foydalanish uchun.

**Avval BOSHLASH.html ni oching.** U amaldagi dizayn, hujjatlar va skrinshotlar galereyasiga olib boradi.

| Kerakli narsa | Joylashuv |
|---|---|
| Eng so‘nggi texnik topshiriq | outputs/KartaXona-TZ.md |
| Nimalarni gaplashdik va nimaga kelishdik | SUHBAT-VA-QARORLAR.md |
| Ishlaydigan dizayn namunasi | outputs/KartaXona-dizayn/index.html |
| Barcha 36 ta klassik karta | outputs/KartaXona-dizayn/koloda.html |
| Grafik manbalar va yaratish promptlari | outputs/KartaXona-dizayn/assets |
| Burkozel’ning amaliy tahlili | outputs/Burkozel-tahlil.md |
| Durak’ning amaliy tahlili | outputs/Durak-tahlil.md |
| Ilovalar suratlari galereyasi | SKRINSHOTLAR.html |
| Barcha telefon skrinshotlari | work/telefon |
| Dizaynlar, sinov rasmlari va tekshiruv skriptlari | work/dizayn-qa |
| Rad etilgan birinchi dizaynning dastlabki kodi | work/dizayn-v1 |
| Dastlabki Python qoralamasi | work/Dasta |
| Tayyor dizaynning ZIP nusxasi | outputs/KartaXona-dizayn.zip |
| Nusxa tekshiruvi | NUSXA-TEKSHIRUVI.json |

**Amaldagi tanlov** — KartaXona nomi, Telegram Mini App, Bura va 6 Krit/Durak, 2/3/4 o‘yinchi, bot va jonli rejim, uch til, Burkozel ranglari va joylashuvi, faqat yotiq holatda gameplay, klassik 36 ta karta. Bonuslar, do‘st taklifi, kanal mukofoti va Premium talabga kiradi.

Oldingi minimalistik/glassmorfizm ko‘rinishi rad etilgan. Hozirgi dizayn uchun TZning 17-bo‘limi ustun. Eski surat va kodlar faqat tarix uchun saqlanadi.

**Tayyorlik holati** — hozir frontend prototip va hujjatlar mavjud. Haqiqiy bot, Rust o‘yin serveri, to‘liq qoida dvigateli, jonli raqib, production baza va to‘lovlar hali yaratilmagan. work/Dasta yakuniy server emas.

**Ochish** — index.html brauzerda bevosita ochiladi. O‘yin ekranini telefon o‘lchamida ko‘rayotganda yotiq holat kerak. Kompyuterda brauzer oynasini kengaytirish mumkin. Tangalar, xonalar va o‘yinchilar namuna ekanligi prototipda belgilangan.

**Qayta server ochish** — Python bo‘lsa quyidagi buyruqni kartaxona papkasida bajarish mumkin.

```powershell
python -m http.server 8765 --bind 127.0.0.1 --directory outputs/KartaXona-dizayn
```

Shundan keyin http://127.0.0.1:8765 manzili shu kompyuterda ochiladi. Bu manzil internetga joylashtirilgan sayt emas.

**Asl nusxalar** — Documents/Codex ichidagi boshlang‘ich papka saqlanadi. Ish stolidagi to‘plam unga to‘liq nusxa va qo‘shimcha yo‘lko‘rsatkichlar sifatida tuzilgan.

Telefon suratlarida sinovda ochilgan haqiqiy hisoblarning ismlari va balanslari ko‘rinishi mumkin. Bu ichki loyiha ma’lumotlari, ommaviy reklama materiallari emas.
