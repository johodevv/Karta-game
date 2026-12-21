# KartaXona Mini App

Telegram ichida ochiladigan o‘yin oynasi. Fayllarni o‘yin serverining o‘zi beradi (`STATIC_DIR`, Docker’da `/app/web`), shuning uchun alohida hosting kerak emas. Qurish bosqichi yo‘q: oddiy HTML, CSS va JavaScript.

## Fayllar

| Fayl | Vazifa |
|---|---|
| `index.html` | Sahifa skeleti, Telegram `telegram-web-app.js` ulanadi |
| `app.css` | Uslub: yorqin rangli fon (tilla, pushti, firuza, binafsha nurlar va girih naqshi), oq shisha panellar (glassmorfizm), oltin tugmalar, tik va yotiq ekran |
| `art.js` | Logo, maskotlar va belgilar (SVG). Tanlangan stol va karta orqasi rasmini CSS o‘zgaruvchilariga yozadi (`--table-bg`, tik ekran uchun `--table-bg-v`, `--back-bg`, yotiq `--back-bg-h`) |
| `tools/textiles.mjs` | Stol fonlari va karta orqalarini muzey matolaridan yasaydi: matoning ichini kesadi, stolni to‘qlashtirib chetini xiralashtiradi (kartalar ko‘rinsin), orqaga oq hoshiya va oltin chiziq qo‘yadi. `node tools/textiles.mjs <kesh-papka>`; rasmlar bo‘lmasa AIC’dan yuklab oladi. Keyin `art.js` dagi `ART_V` oshiriladi |
| `tools/cards.mjs` | Karta yuzlarini Atlas kolodasidan yig‘adi: Atlasning kirillcha mayda burchak belgilari olib tashlanadi, o‘rniga katta lotin belgisi (6–10, J, Q, K, A) va mast qo‘yiladi, qizil rang to‘qlashtiriladi. `node tools/cards.mjs <atlas-svg-papka>`; keyin `app.js` dagi `CARD_V` oshiriladi |
| `assets/tables/*.webp`, `assets/backs/*.webp` | 8 stol (yotiq 1600×760 va tik `-v`) va 8 karta orqasi (tik va yotiq `-h`): muzey matolari, manbasi pastda |
| `fx.js` | Effektlar: kartalar kolodadan tarqatiladi, stolga o‘yinchi tomonidan uchib tushadi, Burada qo‘l g‘olib tomonga supuriladi, Durakda «Bito» chiqindiga, olingan kartalar oluvchiga uchadi; g‘alabada konfetti, tangalar sochiladi, tanga hisobi sanab ko‘rsatiladi, tugmalarda yorug‘ to‘lqin |
| `design.html` | Dizayn asoslari ko‘rinishi: logo variantlari, stollar, karta orqalari, tugmalar |
| `i18n.js` | O‘zbek (standart), rus va ingliz matnlari, qisqa qoidalar |
| `app.js` | WebSocket ulanishi, ekranlar, Bura va Durak stoli |
| `assets/cards/*.webp` | 36 karta, 480×698. Rus «Atlas» kolodasi (1862, A. Sharleman uslubi) asosida, manbasi pastda |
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

- Yangi dizayn qisman: qolgani `docs/PROGRESS.md` da.
- Do‘kon, daraja, chat, 30 kunlik kalendar (server ishi kerak).
- Ovoz va animatsiyalar.

## Rasm manbalari va litsenziyalar

Hamma rasmlar bepul va erkin foydalaniladi. Boshqa o‘yinlarning (masalan, Burkozel) rasmlari ishlatilmagan.

**Karta yuzlari.** «Atlasnye playing cards» SVG kolodasi, muallif Dmitry Fomin, 2014. Litsenziya: CC0 1.0 (public domain). Manba: Wikimedia Commons, `Category:SVG_Atlasnye_playing_cards` (fayllar `Atlas deck <rank> of <suit>.svg`). Burchak belgilari biz tomondan qayta chizilgan (Liberation Serif shrifti, SIL OFL).

**Stol fonlari va karta orqalari.** Art Institute of Chicago ochiq kolleksiyasi (https://www.artic.edu/open-access), hammasi CC0 (public domain). Raqam: AIC asar raqami (`https://www.artic.edu/artworks/<raqam>`).

| Rasm | Asar | Raqam |
|---|---|---|
| Stol `firuza` | William Morris, «Tulip», 1875 | 39149 |
| Stol `zumrad` | William Morris, «Oak», 1881 | 105102 |
| Stol `anor` | Suzani, O‘zbekiston (ehtimol Toshkent), 1840/1890 | 248380 |
| Stol `tun`, orqa `tun` | William Morris, «Strawberry Thief», 1883 | 149052 |
| Stol `yongoq` | William Morris, «Acanthus», 1876 | 52412 |
| Stol `qum` | William Morris, «Tulip and Rose», 1876 | 102142 |
| Stol `binafsha` | Ikat devoriy parda, Buxoro, 1801/50 | 185614 |
| Stol `kumush`, orqa `yol` | William Morris, «Peacock and Dragon», 1878 | 103918 |
| Orqa `girih` | Koshin panjara, Temuriylar davri, Eron, XV asr | 8864 |
| Orqa `kok-girih` | Iznik koshinlari, Turkiya, taxm. 1560 | 72850 |
| Orqa `ikat` | Ikat mato bo‘lagi, Buxoro, 1850/75 | 185617 |
| Orqa `atlas` | Baxmal ikat, Buxoro, 1875/1900 | 185618 |
| Orqa `suzani` | Suzani, O‘zbekiston, 1825/75 | 76338 |
| Orqa `olmos` | Ikat devoriy parda, ehtimol Samarqand, 1850/75 | 185615 |

## Kombinatsiyalar (Bura)

Qoidadagi to‘rtta kombinatsiya chiqqanda stol ustida katta e‘lon chiqadi (ovoz va titrash bilan, bosishni to‘smaydi): **Bura** (to‘rtta kozir), **Molodka** (kozir bo‘lmagan bir mastdan to‘rt karta), **Moskva** (kozir tuzi bilan uchta tuz), **tuz va o‘nliklar**. Raqib navbatsiz yursa «Malika navbatsiz yurdi», o‘zingizda bo‘lsa «Sizda kombinatsiya!». Odamda kombinatsiya bo‘lsa, bot yurishni boshlashdan oldin 5 soniya kutadi.

## Vaqt

Bot bilan mashqda vaqt cheklanmaydi: o‘ylab turganingizda o‘yin o‘zi yurmaydi. Onlayn stolda navbat 30 soniya (boshqa o‘yinchilar kutib qolmasin), ketma-ket ikki marta vaqt tugasa o‘rinni avtopilot boshqaradi.
