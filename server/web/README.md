# KartaXona Mini App

Telegram ichida ochiladigan o‘yin oynasi. Fayllarni o‘yin serverining o‘zi beradi (`STATIC_DIR`, Docker’da `/app/web`), shuning uchun alohida hosting kerak emas. Qurish bosqichi yo‘q: oddiy HTML, CSS va JavaScript.

## Fayllar

| Fayl | Vazifa |
|---|---|
| `index.html` | Sahifa skeleti, Telegram `telegram-web-app.js` ulanadi |
| `app.css` | Uslub: yorqin rangli fon (tilla, pushti, firuza, binafsha nurlar va girih naqshi), oq shisha panellar (glassmorfizm), oltin tugmalar, tik va yotiq ekran |
| `art.js` | Logo, maskotlar va belgilar (SVG). Tanlangan stol va karta orqasi rasmini CSS o‘zgaruvchilariga yozadi (`--table-bg`, tik ekran uchun `--table-bg-v`, `--back-bg`, yotiq `--back-bg-h`) |
| `tools/paint.js`, `tools/render.mjs` | Stol va karta orqalarining manbasi (rangtasvir uslubi: qatlamli gullar, mato, bo‘rtma zarhal, pergament medalyon; naqshlar o‘zimizniki: girih, anor, Rishton sopoli, suzani, atlas, Kalta minor). O‘zgartirgandan keyin `node tools/render.mjs` rasmlarni qayta chizadi va `art.js` dagi `ART_V` oshiriladi |
| `assets/tables/*.webp`, `assets/backs/*.webp` | 8 stol (yotiq va tik `-v`) va 8 karta orqasi (tik va yotiq `-h`), tayyor rasm: telefonda og‘ir filtrlar ishlamaydi |
| `fx.js` | Effektlar: kartalar kolodadan tarqatiladi, stolga o‘yinchi tomonidan uchib tushadi, Burada qo‘l g‘olib tomonga supuriladi, Durakda «Bito» chiqindiga, olingan kartalar oluvchiga uchadi; g‘alabada konfetti, tangalar sochiladi, tanga hisobi sanab ko‘rsatiladi, tugmalarda yorug‘ to‘lqin |
| `design.html` | Dizayn asoslari ko‘rinishi: logo variantlari, stollar, karta orqalari, tugmalar |
| `i18n.js` | O‘zbek (standart), rus va ingliz matnlari, qisqa qoidalar |
| `app.js` | WebSocket ulanishi, ekranlar, Bura va Durak stoli |
| `assets/cards/*.webp` | 36 karta, 480×698 (katta ekranda ham aniq). Manba: Byron Knoll, Vector-Playing-Cards (public domain), prototipdagi SVG’lardan |
| `assets/wood.webp` | Prototipdagi fon rasmi, endi faqat `design.html` da. Ilova foni va stol `app.css` va `art.js` da chiziladi |

## Ekranlar

| Ekran | Nima bor |
|---|---|
| Bosh menyu | Salomlashish, til (UZ/RU/EN), o‘yin tanlash (Bura, Durak), «Bot bilan o‘ynash», «Do‘stlar bilan», «Ochiq stollar», «Kod bilan kirish», qoidalar |
| Stol ochish | O‘yinchilar 2–4. Bura: jarima chegarasi 6/8/12, yopiq tashlash. Durak: o‘tkazish. Do‘stlar uchun: faqat havola bilan yoki hammaga ochiq |
| Kutish xonasi | Katta stol kodi, «Do‘stni chaqirish» (Telegram ulashish oynasi), o‘rinlar |
| O‘yin stoli | Raqiblar (avatar, karta soni, taymer halqasi, bot/ulanmagan/avtopilot belgisi, jarima yoki rol), kozir va dasta, stol markazi, o‘z qo‘l kartalari, vaziyatga qarab tugmalar |
| Natija | Bura: o‘rinlar va jarimalar. Durak: kim qoldi. «Yana o‘ynash» va «Bosh menyu». Turnir o‘yinida «Turnirga qaytish» |
| Liga | Bura va Durak tablari, o‘z ligangiz va reytingingiz, ligalar zinasi va mukofotlari, mavsum yetakchilari |
| Turnirlar | Ro‘yxat (rasmiy 🏆, yopiq 🎯), «Turnir ochish»: o‘yin, o‘rinlar, badal, boshlanish vaqti, nom; admin uchun «Rasmiy» va qo‘shimcha sovrin |
| Turnir | Holat va qolgan vaqt, badal va sovrin jamg‘armasi, «Qatnashish», «Chiqish», «Do‘stlarni chaqirish», ochgan uchun «Hozir boshlash» va «Bekor qilish», qatnashchilar, qavs jadvali, sovrinlar |
| O‘yin chaqiruvi | «O‘yiningiz tayyor!»: bosqich, raqib, qolgan soniya, «O‘yinimga kirish» |

Tugmalar:

- Bura: 1–4 ta bir mastli karta tanlab «Yurish». Javobda kerakli sondagi karta tanlanadi, tugmada «yopadi» yoki «tashlaydi» ko‘rinadi (mijoz serverdagi qoida bilan bir xil hisoblaydi). Kombinatsiya bo‘lsa navbatsiz yurish haqida eslatma chiqadi. Oxirgi olingan yurish keyingisi boshlanguncha xira ko‘rinadi.
- Stol (Burkozeldagidek, ortiqcha tugmasiz): kartani bosib tanlaysiz (Bura yurishida shu mastdagi hamma kartalar birdan tanlanadi), tanlangan kartani bossangiz faqat o‘sha bekor bo‘ladi. Yurish: kartani stolga surish yoki o‘ng pastdagi bitta tugma (u tanlov tayyor bo‘lganda chiqadi). Bo‘sh stolni bossangiz tanlov olinadi.
- Bura: yurish markazda; kesgan javob ustiga biroz siljib tushadi, kesolmagan (yopgan) javob tagiga kiradi, yopiq tashlashda orqasi bilan.
- Durak: yopadigan kartani tanlab «Yopish» tugmasi yoki surish (bir nechta nishon bo‘lsa stoldagisini bosing). Asosiy tugma bitta: «Olaman» yoki «Bito»/«Tamom». Ishlatib bo‘lmaydigan kartalar xiralashadi.

## Server bilan ishlash

- Kirish: `Telegram.WebApp.initData` `hello` xabarida yuboriladi, imzoni server tekshiradi.
- Har yurishda `rev` (ko‘rilgan holat) va `req` (oshib boruvchi raqam) yuboriladi. Javob kelguncha tugmalar bosilmaydi, `stale` yoki `duplicate` xatosida mijoz jim kutadi va yangi holatni oladi.
- Ulanish uzilsa 0,6 soniyadan 15 soniyagacha oraliq bilan qayta ulanadi va oxirgi stolga qaytadi (stol kodi `localStorage` da). Ilova qayta ochilganda ham shunday.
- Taklif: havoladagi `startapp=join_KOD` (server `welcome.invite` da qaytaradi) yoki `?join=KOD`. Turnir: `startapp=tour_ID` (`welcome.tour`) yoki `?tour=ID`.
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

- Yangi dizayn qisman: qolgani `docs/PROGRESS.md` da.
- Do‘kon, daraja, chat, 30 kunlik kalendar (server ishi kerak).
- Ovoz va animatsiyalar.
