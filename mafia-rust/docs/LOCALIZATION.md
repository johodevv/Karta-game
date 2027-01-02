# Til boshqaruvi

Mini App va Telegramning shaxsiy menyusi profil tilini uz/ru/en sifatida saqlaydi. Mini Appdagi profil tugmasi yoki botdagi til menyusi orqali o‘zgartiriladi. Til almashganda faol xona, ism, balans va callback kodlari o‘zgarmaydi. Brauzer storage bloklangan bo‘lsa ham joriy sahifa tili ishlaydi; profil serverda saqlanadi.

Manbalar: `web/locales/strings.json` (o‘zbekcha manba → rus/ingliz matni) va `web/locales/roles.json` (34 rolning nomi, qisqa tavsifi, batafsil matni hamda manba nusxasi). `python scripts/build-i18n.py` brauzer yordamchisini yaratadi; `--check` shu yordamchi eskirmaganini faylni o‘zgartirmasdan tekshiradi. Rust ayni JSONni build vaqtida oladi; JSON yangilangach server qayta build qilinadi.

Takroriy kalitlar, yetishmagan til va `{name}` kabi placeholderlarning o‘zgarishi generatorni to‘xtatadi. Rol manbasi o‘zgarganida tarjima qayta ko‘rilmaguncha eski matn qo‘llanmaydi. Ismlar, brend, xususiy xabarlar va egasi kiritgan Bunker kartalari matn bo‘yicha ommaviy almashtirilmaydi.

`node scripts/test-i18n.cjs` uch tilni storage ochiq/yopiq holatda, HTML escaping, ism/brend va rol mexanikasi saqlanishini tekshiradi. Rust SQL testi profilga saqlash va Telegram menyusini, unit test shaxsiy rol/Savdogar tugmalari va narxlarini tekshiradi. Bular haqiqiy brauzer yoki ona tili muharriri tekshiruvini almashtirmaydi.

Hali to‘liq tarjima qilinmagan: o‘yin engine chiqaradigan tarkibli dinamik eventlar, egasi import qiladigan Bunker katalogi va ayrim to‘ldirilgan ekranlardagi matn fragmentlari. Guruhdagi umumiy Telegram prompti hozir o‘zbekcha; shaxsiy prompt har qabul qiluvchining tilidan foydalanadi. To‘liq uch tilli mahsulot deb belgilash uchun shu farqlar ham yopilishi kerak.
