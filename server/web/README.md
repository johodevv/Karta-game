# KartaXona Mini App

Telegram ichida ochiladigan o‘yin oynasi. Fayllarni o‘yin serverining o‘zi beradi (`STATIC_DIR`, Docker’da `/app/web`), shuning uchun alohida hosting kerak emas. Qurish bosqichi yo‘q: oddiy HTML, CSS va JavaScript.

## Fayllar

| Fayl | Vazifa |
|---|---|
| `index.html` | Sahifa skeleti, Telegram `telegram-web-app.js` ulanadi |
| `screen.js` | Ekran: telefonda Telegram to‘liq ekran rejimi (`requestFullscreen`, Bot API 8.0, tepadagi qora sarlavha yo‘qoladi), telefon tik turganda ilova 90° burilib doim yotiq ko‘rsatiladi (`html.rot`), haqiqiy yotiqda yo‘nalish qulflanadi (`lockOrientation`). Ekran o‘lchamini `--vw`/`--vh` ga, Telegram tugmalari joyini `--sx-*` ga yozadi, `html.land`/`port`/`short`/`narrow`/`tiny` sinflarini qo‘yadi. `KXV.pt`/`KXV.rect` burilgan ekranda koordinatalarni aylantiradi. Telegram tugmalari faqat tepa burchaklarda: `--safe-*` ular bilan, `--sys-*` faqat tizim paneli (o‘rtadagi narsalar uchun). Sinash: `?rot=1` yoki `?rot=0` |
| `app.css` | Uslub (egasining Google Stitch dizayni): kartalar yoyilgan yog‘och stol foni, to‘q jigarrang shisha panellar, oltin va yashil tugmalar, Playfair Display (sarlavha), Poppins (matn), Spline Sans Mono (raqamlar); tik va yotiq ekran |
| `fonts/*.woff2` | Shriftlar ilova ichida (Google Fonts, SIL OFL): Playfair Display 700 (lotin va kirill), Poppins 500/600/700 va Spline Sans Mono 700 (lotin). Poppins’da kirill yo‘q, ruscha matn tizim shriftida |
| `art.js` | Logo, maskotlar va belgilar (SVG). Tanlangan stol va karta orqasi rasmini CSS o‘zgaruvchilariga yozadi (`--table-bg`, tik ekran uchun `--table-bg-v`, `--back-bg`, yotiq `--back-bg-h`) |
| `tools/stitch.py` | Stitch eksportidagi stol, karta orqasi, karta yuzi va fon rasmlarini WebP ga o‘tkazadi: `python3 -I tools/stitch.py <stitch-papka> .`. Keyin `art.js` dagi `ART_V` va `app.js` dagi `CARD_V` oshiriladi |
| `assets/tables/*.webp`, `assets/backs/*.webp` | 8 stol (yotiq 1600×760 va tik `-v` 760×1600) va 8 karta orqasi (tik va yotiq `-h`) |
| `assets/bg.webp`, `assets/bg-v.webp` | Menyu foni: kartalar yoyilgan yog‘och stol (yotiq va tik) |
| `fx.js` | Effektlar: kartalar kolodadan tarqatiladi, stolga o‘yinchi tomonidan uchib tushadi, Burada qo‘l g‘olib tomonga supuriladi, Durakda «Bito» chiqindiga, stolga tashlangan karta yoyiq bo‘lib boshqa kartalar ustidan uchib tushadi (`throwIn`; raqib kartasi havoda ochiladi, Burada yopgan karta yoniga tushib tagiga suriladi), kesilgan qo‘l ~2.5 s ko‘rinib turadi, keyin yig‘iladi va qo‘llar dastadan birin-ketin to‘ldiriladi (shu payt tashlangan karta navbatda turadi, `FX.busy`), olingan kartalar oluvchiga uchadi; g‘alabada konfetti, tangalar sochiladi, tanga hisobi sanab ko‘rsatiladi, tugmalarda yorug‘ to‘lqin |
| `design.html` | Dizayn asoslari ko‘rinishi: logo variantlari, stollar, karta orqalari, tugmalar |
| `i18n.js` | O‘zbek (standart), rus va ingliz matnlari, qisqa qoidalar |
| `app.js` | WebSocket ulanishi, ekranlar, Bura va Durak stoli |
| `assets/cards/*.webp` | 36 karta, 480×698: chapda katta raqam va mast, J/Q/K rasmi va tuz bezagi Stitch rasmlaridan |
| `tools/cards.py` | Karta yuzlarini chizadi (fil suyagi qog‘oz, oltin ramka, gradient raqam va mastlar, J/Q/K rasmlari fonga singadi): `python3 -I tools/cards.py <stitch.py chiqargan kartalar> assets/cards`, keyin `app.js` dagi `CARD_V` oshiriladi |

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

- Bura: 1–4 ta bir mastli karta tanlab «Yurish». Javobda kerakli sondagi karta tanlanadi, tugmada «yopadi» yoki «tashlaydi» ko‘rinadi (mijoz serverdagi qoida bilan bir xil hisoblaydi). Kombinatsiya bo‘lsa navbatsiz yurish haqida eslatma chiqadi. Qo‘l yopilgach (kesildi yoki yopildi) kartalar to‘liq kattalikda ~1,5 soniya ko‘rinib turadi (server ham botlarni 1,8 soniya to‘xtatadi), keyin g‘olib tomonga olib ketiladi va stol bo‘shaydi.
- Stol (Burkozeldagidek, ortiqcha tugmasiz): kartani bosib tanlaysiz (Bura yurishida shu mastdagi hamma kartalar birdan tanlanadi), tanlangan kartani bossangiz faqat o‘sha bekor bo‘ladi. Yurish: kartani stolga surish yoki o‘ng pastdagi bitta tugma (u tanlov tayyor bo‘lganda chiqadi). Tanlov tayyor bo‘lsa stol o‘rtasini bosish ham yurish (Bura va Durak); chala bo‘lsa nima yetishmasligi aytiladi; navbatingiz bo‘lmasa tanlov olinadi.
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

- Kolodalar (bir nechta karta yuzi to‘plami): hozir bitta koloda.
- Stitch dizaynidagi «Olmos» valyutasi va Premium bo‘limi: bizda tanga bitta, pulga sotilmaydi (TZ K16, K19).

## Rasm manbalari

Stollar, karta orqalari, karta yuzlari va menyu foni: egasi Google Stitch’da yaratgan (loyiha «KartaXona», 2026-12). Eksportdagi boshqa o‘yinlarning skrinshotlari (namuna sifatida berilgan) ilovaga olinmagan.

Fayl id lari eski (do‘kon katalogi va o‘yinchilarda saqlangan bezaklar buzilmasin), nomlari yangi:

| id | Stol | id | Karta orqasi |
|---|---|---|---|
| `firuza` (tekin) | Dengiz | `girih` (tekin) | Gilam |
| `zumrad` | Bog‘ | `kok-girih` | Toshkent |
| `anor` | Anor oltin | `ikat` | Muz |
| `tun` | Qish | `atlas` | Bahor |
| `yongoq` | Soat | `suzani` | Qasr |
| `qum` | Tog‘ | `olmos` | Samuray |
| `binafsha` | Samarqand | `yol` | Ajdar |
| `kumush` (mukofot) | Choyxona | `tun` (30-kun) | Qirol |

Oldingi versiya (2026-12-21, v=14–17): karta yuzlari «Atlas» kolodasidan (Dmitry Fomin, CC0), stol va orqalar Art Institute of Chicago matolaridan (CC0); ular git tarixida qoldi.
