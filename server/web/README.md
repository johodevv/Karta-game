# KartaXona Mini App

Telegram ichida ochiladigan o‘yin oynasi. Fayllarni o‘yin serverining o‘zi beradi (`STATIC_DIR`, Docker’da `/app/web`), shuning uchun alohida hosting kerak emas. Qurish bosqichi yo‘q: oddiy HTML, CSS va JavaScript.

## Fayllar

| Fayl | Vazifa |
|---|---|
| `index.html` | Sahifa skeleti va jonli ochilish ekrani (dastur yuklanguncha ham ko‘rinadi). Telegram skripti o‘z serverimizdan olinadi (`telegram-web-app.js`). Birinchi skript himoya: fayllardan biri kelmay qolsa aloqa qaytishi bilan sahifa o‘zi qayta ochiladi (ko‘pi bilan 3 marta). Shu yerning o‘zida `api/config` so‘raladi (`KX_CFG`): bot nomi erta keladi, server esa bazani uyg‘otib turadi |
| `table.css` | O‘yin stoli uslubi. Harakatlar faqat `transform` va `opacity` bilan, xira shisha yo‘q: kadrlar uzilmaydi |
| `dom.js` | Ekranni boshidan chizmasdan yangilash: yangi HTML oldingisi bilan solishtiriladi, sahifada faqat o‘zgargan joylar almashadi (`data-key`, `data-live`) |
| `flow.js` | O‘yin ritmi: serverning bitta xabari haqiqiy stoldagidek qadamlarga bo‘linadi (karta tushdi, kim nima bilan kesgani ko‘rinib turdi, g‘olib yig‘di, dastadan to‘ldirildi). Vaqtlar serverdagi `Timing` bilan bir xil bo‘lishi shart |
| `screen.js` | Ekran: telefonda Telegram to‘liq ekran rejimi (`requestFullscreen`, Bot API 8.0, tepadagi qora sarlavha yo‘qoladi), telefon tik turganda ilova 90° burilib doim yotiq ko‘rsatiladi (`html.rot`), haqiqiy yotiqda yo‘nalish qulflanadi (`lockOrientation`). Ekran o‘lchamini `--vw`/`--vh` ga, Telegram tugmalari joyini `--sx-*` ga yozadi, `html.land`/`port`/`short`/`narrow`/`tiny` sinflarini qo‘yadi. `KXV.pt`/`KXV.rect` burilgan ekranda koordinatalarni aylantiradi. Telegram tugmalari faqat tepa burchaklarda: `--safe-*` ular bilan, `--sys-*` faqat tizim paneli (o‘rtadagi narsalar uchun). Sinash: `?rot=1` yoki `?rot=0` |
| `app.css` | Uslub (egasining Google Stitch dizayni): kartalar yoyilgan yog‘och stol foni, to‘q jigarrang shisha panellar, oltin va yashil tugmalar, Playfair Display (sarlavha), Poppins (matn), Spline Sans Mono (raqamlar); tik va yotiq ekran |
| `fonts/*.woff2` | Shriftlar ilova ichida (Google Fonts, SIL OFL): Playfair Display 700 (lotin va kirill), Poppins 500/600/700 va Spline Sans Mono 700 (lotin). Poppins’da kirill yo‘q, ruscha matn tizim shriftida |
| `art.js` | Logo, maskotlar va belgilar (SVG). Tanlangan stol va karta orqasi rasmini CSS o‘zgaruvchilariga yozadi (`--table-bg`, suratchasi `--table-bg-s`, tik ekran uchun `--table-bg-v`, `--back-bg`, yotiq `--back-bg-h`) va ularni oldindan yuklaydi (`warm`) |
| `tools/stitch.py` | Stitch eksportidagi stol, karta orqasi, karta yuzi va fon rasmlarini WebP ga o‘tkazadi: `python3 -I tools/stitch.py <stitch-papka> .`. Keyin `art.js` dagi `ART_V` va `app.js` dagi `CARD_V` oshiriladi |
| `assets/tables/*.webp`, `assets/backs/*.webp` | 8 stol (yotiq 1600×760 va tik `-v` 760×1600) va 10 karta orqasi (288×419, yotig‘i `-h`). Suratchalari: `-s`, yotiq orqa uchun `-hs`. Do‘kon va sovg‘alarda faqat suratcha ko‘rsatiladi, stolda esa u to‘liq rasm yetib kelguncha ostida turadi |
| `tools/small.py` | Rasmlarni telefonda ko‘rinadigan o‘lchamga keltiradi va suratchalarni chiqaradi: `python3 -I tools/small.py assets`, `stitch.py` va `cards.py` dan keyin ishga tushiriladi |
| `assets/share/*.jpg` | Do‘stga yuboriladigan taklif va g‘alaba xabarlarining rasmi |
| `assets/cup.svg` | G‘alaba kubogi |
| `assets/bg.webp`, `assets/bg-v.webp` | Menyu foni: kartalar yoyilgan yog‘och stol (yotiq va tik) |
| `fx.js` | Effektlar: kartalar kolodadan tarqatiladi, stolga o‘yinchi tomonidan uchib tushadi, Burada qo‘l g‘olib tomonga supuriladi, Durakda «Bito» chiqindiga, stolga tashlangan karta yoyiq bo‘lib boshqa kartalar ustidan uchib tushadi (`throwIn`; raqib kartasi havoda ochiladi, Burada yopgan karta yoniga tushib tagiga suriladi), kesilgan qo‘l ~2.5 s ko‘rinib turadi, keyin yig‘iladi va qo‘llar dastadan birin-ketin to‘ldiriladi (shu payt tashlangan karta navbatda turadi, `FX.busy`), olingan kartalar oluvchiga uchadi; g‘alabada konfetti, tangalar sochiladi, tanga hisobi sanab ko‘rsatiladi, tugmalarda yorug‘ to‘lqin |
| `design.html` | Dizayn asoslari ko‘rinishi: logo variantlari, stollar, karta orqalari, tugmalar |
| `i18n.js` | O‘zbek (standart), rus va ingliz matnlari, qisqa qoidalar |
| `app.js` | WebSocket ulanishi, ekranlar, Bura va Durak stoli |
| `assets/cards/*.webp` | 36 karta, 384×558 (`s/` ichida bosh sahifa va qoidalar uchun 144×209 nusxasi): chapda katta raqam va mast, J/Q/K rasmi va tuz bezagi Stitch rasmlaridan. Rasm yetib kelguncha (`noimg`) yoki yuklanmasa (`bad`) CSS chizgan raqam va mast turadi |
| `tools/cards.py` | Karta yuzlarini chizadi (fil suyagi qog‘oz, oltin ramka, gradient raqam va mastlar, J/Q/K rasmlari fonga singadi): `python3 -I tools/cards.py <stitch.py chiqargan kartalar> assets/cards`, keyin `app.js` dagi `CARD_V` oshiriladi |

## Ekranlar

| Ekran | Nima bor |
|---|---|
| Bosh sahifa | O‘yin tanlash (Bura, Durak), bir bosishda uch xil o‘yin (bot bilan, onlayn, do‘st bilan), «Do‘stni chaqirish» kartochkasi, pastda bo‘limlar. Til, ovoz, qoidalar, kod bilan kirish «Sozlamalar» da |
| Xush kelibsiz | Birinchi kirishda boshlang‘ich sovg‘a va o‘yin tanlash; birinchi o‘yinda barmoq qaysi kartani bosishni ko‘rsatadi |
| Do‘stlar | Taklif havolasi va mukofot bosqichlari (3, 5, 10, 20 do‘st), oltin a’zolik (har 5 do‘stga 30 kun), haftalik reyting, o‘zaro hisob, bir bosishda stolga chaqirish |
| O‘yinchi kartochkasi | Daraja, o‘yinlar va g‘alabalar, liga, o‘zaro hisob |
| Stol ochish | O‘yinchilar 2–4. Bura: jarima chegarasi 6/8/12, yopiq tashlash. Durak: o‘tkazish. Do‘stlar uchun: faqat havola bilan yoki hammaga ochiq |
| Kutish xonasi | Katta stol kodi, «Do‘stni chaqirish» (Telegram ulashish oynasi), o‘rinlar |
| O‘yin stoli | Raqiblar (avatar, karta soni, taymer halqasi, bot/ulanmagan/avtopilot belgisi, jarima yoki rol), kozir va dasta, stol markazi, o‘z qo‘l kartalari, vaziyatga qarab tugmalar |
| Natija | Bura: o‘rinlar va jarimalar. Durak: kim qoldi. «Yana o‘ynash» va «Bosh menyu». Turnir o‘yinida «Turnirga qaytish» |
| Liga | Bura va Durak tablari, o‘z ligangiz va reytingingiz, ligalar zinasi va mukofotlari, mavsum yetakchilari |
| Viloyatlar jangi | Xaritada 14 hudud: rangi kuchiga qarab to‘qdan oltingacha, yetakchida toj, har birining o‘z bayroqchasi. Viloyat tanlash, viloyatlar va o‘z viloyatimning eng kuchlilari ro‘yxati, sovrinlar, «O‘ynash» va «Chaqirish». Bosh sahifada logotip o‘rnida banneri turadi (faqat jang bo‘lsa), natija oynasida viloyatga yozilgan ochko ko‘rinadi. Ega uni admin panelning «Jang» bo‘limidan boshlaydi |
| Turnirlar | Ro‘yxat (rasmiy 🏆, yopiq 🎯), «Turnir ochish»: o‘yin, o‘rinlar, badal, boshlanish vaqti, nom; admin uchun «Rasmiy» va qo‘shimcha sovrin |
| Turnir | Holat va qolgan vaqt, badal va sovrin jamg‘armasi, «Qatnashish», «Chiqish», «Do‘stlarni chaqirish», ochgan uchun «Hozir boshlash» va «Bekor qilish», qatnashchilar, qavs jadvali, sovrinlar |
| O‘yin chaqiruvi | «O‘yiningiz tayyor!»: bosqich, raqib, qolgan soniya, «O‘yinimga kirish» |

Tugmalar:

- Bura: 1–4 ta bir mastli karta tanlab «Yurish». Javobda kerakli sondagi karta tanlanadi, tugmada «yopadi» yoki «tashlaydi» ko‘rinadi (mijoz serverdagi qoida bilan bir xil hisoblaydi). Kombinatsiya bo‘lsa navbatsiz yurish haqida eslatma chiqadi. Qo‘l yopilgach (kesildi yoki yopildi) kartalar to‘liq kattalikda ~1,5 soniya ko‘rinib turadi (server ham botlarni 1,8 soniya to‘xtatadi), keyin g‘olib tomonga olib ketiladi va stol bo‘shaydi.
- Stol (Burkozeldagidek, ortiqcha tugmasiz): kartani bosib tanlaysiz (Bura yurishida shu mastdagi hamma kartalar birdan tanlanadi), tanlangan kartani bossangiz faqat o‘sha bekor bo‘ladi. Yurish: kartani stolga surish yoki o‘ng pastdagi bitta tugma (u tanlov tayyor bo‘lganda chiqadi). Tanlov tayyor bo‘lsa stol o‘rtasini bosish ham yurish (Bura va Durak); chala bo‘lsa nima yetishmasligi aytiladi; navbatingiz bo‘lmasa tanlov olinadi.
- Bura: yurish markazda ustunlar bo‘lib turadi. Kesgan karta aynan o‘zi kesgan kartaning ustiga tushadi, kesolmagan (yopgan) javob tagiga kiradi va xira turadi, yopiq tashlashda orqasi bilan. Hozir yutib turgan kartalar oltin ramkada, yonida kim yurgani (kichik yuz). Stol o‘rtasini bosib oxirgi qo‘lni qayta ko‘rish mumkin (3 s).
- Raqib yuzini bosib: kartochkasi va otiladigan narsalar (pomidor, tuxum, gul, bo‘sa, choy, toj). Botlar ham javob qaytaradi.
- Do‘st kutilayotganda «Bot bilan o‘ynash»: o‘rin va tikish saqlanadi, stol to‘lganda ilova o‘zi qaytaradi.
- Durak: yopadigan kartani tanlab «Yopish» tugmasi yoki surish (bir nechta nishon bo‘lsa stoldagisini bosing). Asosiy tugma bitta: «Olaman» yoki «Bito»/«Tamom». Ishlatib bo‘lmaydigan kartalar xiralashadi.

## Server bilan ishlash

- Kirish: `Telegram.WebApp.initData` `hello` xabarida yuboriladi, imzoni server tekshiradi.
- Har yurishda `rev` (ko‘rilgan holat) va `req` (oshib boruvchi raqam) yuboriladi. Javob kelguncha tugmalar bosilmaydi, `stale` yoki `duplicate` xatosida mijoz jim kutadi va yangi holatni oladi.
- Ulanish `screen.js` da, dastur (`app.js`) hali yuklanayotgan paytda ochiladi; `app.js` tayyor bo‘lgach shu ulanishni va kelib bo‘lgan javoblarni oladi (`KXN.socket`). Fon, stol va karta rasmlari bosh sahifa chiqqandan keyin yuklanadi.
- `welcome.web` sahifadagi versiyadan boshqa bo‘lsa sahifa bir marta o‘zi yangilanadi (yangilanishdan keyin eski ilova ochiq qolib ketmasin). Stolda o‘tirgan odam bezovta qilinmaydi: sahifa u stoldan chiqib, bosh sahifada turganda yangilanadi (`renew`).
- Bosh sahifa darhol chiqadi: oxirgi balans, profil va do‘stlar ro‘yxati `localStorage` da (`kx.home`: egasi va ilova versiyasi bilan) saqlanadi va server javobigacha shundan chiziladi. Shu paytda bosilgan tugmalar navbatda turadi va ulangach bir marta yuboriladi. Stol yoki havola bilan ochilsa, boshqa odam kirsa yoki ilova versiyasi almashsa xotira ishlatilmaydi.
- Ulanish uzilsa darhol, keyin 0,4 soniyadan 12 soniyagacha oraliq bilan qayta ulanadi va oxirgi stolga qaytadi (stol kodi `localStorage` da). Ilova qayta ochilganda ham shunday.
- 1,2 soniyadan qisqa uzilish ko‘rsatilmaydi (server yangilanganda shunday bo‘ladi). Shu paytda bosilgan karta qo‘ldan chiqib kutadi va ulanish bilan yuboriladi, boshqa tugmalar 10 soniyagacha navbatda turadi.
- Jim uzilgan aloqa ham seziladi: o‘yinda 6 soniya xabar bo‘lmasa `ping` yuboriladi, 4 soniyada javob kelmasa ulanish yangilanadi. Yo‘lda qolgan yurish shu `req` bilan qayta yuboriladi (server bitta yurishni ikki marta bajarmaydi).
- Ismlar kesilmaydi: eni shriftning o‘zida o‘lchanadi (`sized`, `--em`), CSS harfni joyga qarab biroz kichraytiradi (`--room` yoki `.fitc` ustuni).
- Navbat kutayotganda karta oldindan tanlansa, yurish kelganda mos kelmagani o‘zi tushadi (`playableSel`).
- Telefon ekraniga belgi (`addToHomeScreen`, Telegram 8.0): Vazifalarda turadi, uchinchi o‘yindan keyin bosh sahifada bir marta taklif qilinadi. Qo‘yilgani `homeScreenAdded` hodisasidan yoki `checkHomeScreenStatus` dan bilinadi.
- Taklif: havoladagi `startapp=join_KOD` (server `welcome.invite` da qaytaradi) yoki `?join=KOD`. Turnir: `startapp=tour_ID` (`welcome.tour`) yoki `?tour=ID`.
- Viloyatlar jangi: `startapp=viloyat` yoki `viloyat_<chaqirgan id>` (server `welcome.battle` da qaytaradi) yoki `?go=viloyat`: jang ekrani ochiladi, yangi odam avval viloyatini, keyin o‘yinni tanlaydi. Ochko serverda hisoblanadi (`battle.rs`), har g‘alabadan keyin `battle_win`, yakunda `battle_prize` keladi. `PAIR_DAILY` ikkala tomonda bir xil bo‘lsin.
- Bot nomi (`api/config`) `localStorage` da ham turadi (`kx.cfg`). Kelmay qolgan yoki server hali bilmagan bo‘lsa kirishda yana so‘raladi: busiz taklif havolasi Telegram’da ochilmaydi.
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
| | | `toj` (viloyatlar jangi, TOP 5) | Toj |

«Toj» karta orqasi va viloyat bayroqchalari o‘zimizniki: kod bilan chizilgan (`art.js` `REGIONS`). Xarita chiziqlari Natural Earth 1:10m dan (jamoat mulki), `art.js` `MAP` da soddalashtirilgan.

Oldingi versiya (2026-12-21, v=14–17): karta yuzlari «Atlas» kolodasidan (Dmitry Fomin, CC0), stol va orqalar Art Institute of Chicago matolaridan (CC0); ular git tarixida qoldi.
