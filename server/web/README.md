# KartaXona Mini App

Telegram ichida ochiladigan o‘yin oynasi. Fayllarni o‘yin serverining o‘zi beradi (`STATIC_DIR`, Docker’da `/app/web`), shuning uchun alohida hosting kerak emas. Qurish bosqichi yo‘q: oddiy HTML, CSS va JavaScript.

## Fayllar

| Fayl | Vazifa |
|---|---|
| `index.html` | Sahifa skeleti, Telegram `telegram-web-app.js` ulanadi |
| `app.css` | Uslub: dizayn prototipidagi ranglar (qora-jigarrang, oltin hoshiya, Georgia), tik va yotiq ekran |
| `i18n.js` | O‘zbek (standart), rus va ingliz matnlari, qisqa qoidalar |
| `app.js` | WebSocket ulanishi, ekranlar, Bura va 6 krit stoli |
| `assets/cards/*.webp` | 36 karta, 240×349. Manba: Byron Knoll, Vector-Playing-Cards (public domain), prototipdagi SVG’lardan |
| `assets/table.webp`, `assets/wood.webp` | Stol va fon rasmlari, prototipdan |

## Ekranlar

| Ekran | Nima bor |
|---|---|
| Bosh menyu | Salomlashish, til (UZ/RU/EN), o‘yin tanlash (Bura, 6 krit), «Bot bilan o‘ynash», «Do‘stlar bilan», «Ochiq stollar», «Kod bilan kirish», qoidalar |
| Stol ochish | O‘yinchilar 2–4. Bura: jarima chegarasi 6/8/12, yopiq tashlash. 6 krit: o‘tkazish. Do‘stlar uchun: faqat havola bilan yoki hammaga ochiq |
| Kutish xonasi | Katta stol kodi, «Do‘stni chaqirish» (Telegram ulashish oynasi), o‘rinlar |
| O‘yin stoli | Raqiblar (avatar, karta soni, taymer halqasi, bot/ulanmagan/avtopilot belgisi, jarima yoki rol), kozir va dasta, stol markazi, o‘z qo‘l kartalari, vaziyatga qarab tugmalar |
| Natija | Bura: o‘rinlar va jarimalar. 6 krit: kim qoldi. «Yana o‘ynash» va «Bosh menyu» |

Tugmalar:

- Bura: 1–4 ta bir mastli karta tanlab «Yurish». Javobda kerakli sondagi karta tanlanadi, tugmada «yopadi» yoki «tashlaydi» ko‘rinadi (mijoz serverdagi qoida bilan bir xil hisoblaydi). Kombinatsiya bo‘lsa navbatsiz yurish haqida eslatma chiqadi. Oxirgi olingan yurish keyingisi boshlanguncha xira ko‘rinadi.
- 6 krit: «Hujum», «Qo‘shish», «Bito»/«Tamom», «Yopish» (kartani tanlang, bir nechta nishon bo‘lsa stoldagisini bosing), «O‘tkazish», «Olaman». Ishlatib bo‘lmaydigan kartalar xiralashadi.

## Server bilan ishlash

- Kirish: `Telegram.WebApp.initData` `hello` xabarida yuboriladi, imzoni server tekshiradi.
- Har yurishda `rev` (ko‘rilgan holat) va `req` (oshib boruvchi raqam) yuboriladi. Javob kelguncha tugmalar bosilmaydi, `stale` yoki `duplicate` xatosida mijoz jim kutadi va yangi holatni oladi.
- Ulanish uzilsa 0,6 soniyadan 15 soniyagacha oraliq bilan qayta ulanadi va oxirgi stolga qaytadi (stol kodi `localStorage` da). Ilova qayta ochilganda ham shunday.
- Taklif: havoladagi `startapp=join_KOD` (server `welcome.invite` da qaytaradi) yoki `?join=KOD`.
- Taklif havolasi: `MINI_APP_NAME` bo‘lsa `https://t.me/<bot>/<nom>?startapp=join_KOD`, bo‘lmasa `https://t.me/<bot>?start=join_KOD` (bot «Stolga qo‘shilish» tugmasini yuboradi).
- Telegram imkoniyatlari: orqaga tugmasi, tebranish (haptic), o‘yin paytida yopishdan oldin so‘rash, sarlavha rangi, pastga surib yopishni o‘chirish.

## Mahalliy sinov

```bash
cd server
DEV_LOGIN=1 STATIC_DIR=web cargo run -p kartaxona-server
```

Brauzerda `http://localhost:8080/?dev=1:Ali` oching. Ikkinchi o‘yinchi uchun boshqa oynada `?dev=2:Vali&join=KOD`. `dev:` kirishi faqat `DEV_LOGIN=1` bo‘lganda ishlaydi, ishchi serverda o‘chiq. Telegram’siz ochilganda «Telegram orqali oching» ekrani chiqadi.

Fayl o‘zgarganda `index.html` dagi `?v=` raqamini oshiring: Telegram sahifani keshlaydi.

## Hozircha yo‘q

- Liga, turnir va Stars ekranlari, yangi dizayn (keyingi bosqichlar). Balans, kunlik sovg‘a, tikish tanlash, natijadagi ± tangalar va tarix tayyor.
- Kartalarni sudrab tashlash: hozir bosib tanlanadi.
- Ovoz.
