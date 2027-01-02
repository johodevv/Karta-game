# Foydalanuvchi talablari va qarorlari

2027-01-02: «oldin deploylarni qil» — avvalgi Renderga chiqarmaslik/rollback talablari bilan birga, qaysi servis nazarda tutilgani noaniq. Python Mafia, faqat GitHub upload yoki ikkala servis varianti bo‘yicha aniqlashtirish so‘raldi. Javobgacha hech bir Render servisi o‘zgartirilmaydi; oldin ruxsat berilgan Rust kod/MD GitHub uploadi davom etadi.

2027-01-02: Rust Mafia kodini KartaXona repozitoriysiga yuklash va MD holat/qolgan ishlarni ham qo‘shish so‘raldi; Render deploy taqiqlangan. Keyin tashqi suhbat matni berilib, «kelgan joyidan davom qila olasanmi» deyildi. Repo metadata tekshiruvi tashqi `johodevv/mafia-bot` Python/aiogram ekanini tasdiqladi. User aniqlashtirishga «Matndagi Python mafia-bot / Kartachi_bot» deb javob berdi: keyingi rivojlantirish o‘sha loyiha bo‘yicha, mavjud Rust snapshotni saqlash topshirig‘i ham tugatiladi. Pasted matndagi deploy/baza/poller holatlari o‘z-o‘zidan tasdiqlangan fakt yoki yangi deploy ruxsati deb olinmaydi.

User keyin «uni Rustga o‘tkazish osonmi» deb so‘radi. Bu hozircha texnik savol; Python repodan qoidalar/baza/handlerlar inventari olinib, mavjud Rust kodidan foydalanish imkoniyati tushuntiriladi. Qayta yozish yoki Renderda token/baza/servisni almashtirishga avtomatik topshiriq deb olinmaydi.

2027-01-02: «kod GitHubda tursin lekin Renderga yuklanmasin» — rollbackdan keyingi aniq qaror. Yangi UI43a37e4 GitHub `codex/multigame-ui` branchida saqlanadi; Renderga bog‘langan `claude/rust-yadro` branchi esa a281fb3 revert bilan eski app62ni beradi. Yangi branchni Renderga ulash yoki uni live branchga birlashtirish yangi ruxsatsiz bajarilmaydi. Renderning umumiy autoDeploy sozlamasini o‘zgartirish talabi deb kengaytirilmagan; release branch ajratilgan.

2027-01-02: «tezda rollback qil» — yangi KartaXona UI deployini darhol bekor qilish topshirig‘i. Oldingi 40e55c6/app62 holatiga qaytarish ustuvor; yangi UIga deploy ruxsati shu qismda bekor qilindi. Qayta so‘ramasdan git revert bajarildi; yangi UI remote review branchda tarix uchun qoladi. Yangi tasdiqsiz uni yana productionga chiqarmaslik.

2027-01-02: «endi buni haqiqiy kartaxona botiga serverga joyla xato va kamchiliklar qolmagan bo‘lsa» — productionga shartli deploy topshirig‘i. So‘ng «Bura bilan Durakdan boshqa o‘yinlar tez kunda deb chiqsin» deb release scope aniqlashtirildi: faqat Bura/Durak faol; qolgan4o‘yin ko‘rinadigan Tez kunda badge va disabled kirish bilan chiqadi.4engine tugallanmagani endi shu cheklangan release uchun o‘zi alohida blocker emas; card regressiya/deploy xavfsizligi hali tekshiriladi. Avvalgi productionga tegmaslikdan farqli ravishda yangi shartli ruxsat bor, biroq faol o‘yin/progressni buzmaslik talabi saqlanadi.

2027-01-02: user birinchi kirishda eski Bura/Durak welcome savolini va ichki oddiy entryni rad etdi. MULTIda legacy hello o‘chirildi; orientatsiya tanlovidan keyin umumiy hub. Bura/Durak entry-v4ga mos header/nav, original karta fan emblemasi, gold mode controls/subtitles, Liga/Turnirlar/Do‘kon yozildi. Bu scope oldingi faqat hub tuzatishidan kengaytirildi.

2027-01-02: user lokal preview screenshotini «maketda bunaqa emas ediku» deb rad etdi. `hub-complete-v2.png` bosh menyu referensi bilan solishtirildi: oldingi oddiy Unicode belgili uzun kartalar va stretchlangan o‘ng ustun mos emas. Tuzatish: original maketning raster thumbli6kartasi, ixcham oltin Liga/Turnirlar, jang banneri, alohida pastki/yon navigatsiya va header. Bu ishlab turgan Bura/Durak landscape gameplay yoki production deployni o‘zgartirishga ruxsat emas; faqat lokal UI tuzatishi.

2027-01-02: Mafia botining taxminan necha foizi qolgani va hozirgi yangi ko‘rinish botda ishga tushganmi, foydalanuvchi qanday ko‘rishi mumkinligi so‘raldi. Mafia tayyorlik bahosi KartaXona yangi UI bosqichidan alohida ko‘rsatiladi; lokal preview va Telegram/production deploy aralashtirilmaydi.

2027-01-02: «qancha ishi qoldi oz qoldimi» — faol implementatsiya vaqtida holat so‘rovi, ishni bekor qilmaydi. Javobda yangi hub/entry/setup kodi yozilgani, portrait/orientation sinovi davom etayotgani va Shaxmat/Shashka/Billiard/Mafiani umumiy hubga ulash oldinda ekani aytildi; sun’iy foiz yoki productionda tayyorlik da’vo qilinmadi.

Yangilandi: 2027-01-01. Bu suhbatdagi talablarning mazmunan jamlangan qaydi; to‘liq xom chat eksporti emas. Iqtiboslar foydalanuvchining o‘z so‘zlari. Talab borligi uning bajarilganini anglatmaydi.

## Faol vazifa: Rust Mafia boti

Asosiy topshiriq: **SALES TRUE MAFIA / MafZone referens botining nomi va logotipidan tashqari foydalanuvchiga ko‘rinadigan funksiyalarini, o‘yinlarini va boshqaruvini takrorlash.** Referens: `@True_Mafia_xbot`. Yangi loyiha boti: `@Davragame_bot`. Ularni aralashtirmaslik kerak.

Muhim asl ko‘rsatmalar:

> mafia botni ham rustda yoz
>
> mavjuda django fayllarini ham ochir
>
> men senga aytgan botdagi hamma narsa qoshilishi kerak va birga bir bolishi kerak
>
> unda Rustda davom et hamma rollar mini app dokon bunker va qolgan funksiyalarni ham qosh men aytgan bot bilan nomi va logotipidan boshqa hammasi birga bir bolsin ertalabgacha mustaqil ishni boshla hammasiga ruxsat
>
> sen faqat botda foydalanuvchiga korinadigan qismini emas admin panel va ega panelni ham qil egani panelida hamma funksiya bolishi kerak va admin qoshib yoki adminni imkoniyatlarini cheklab bilidhi hullas hamma ishni qilib bilishi kerak
>
> unda davom et bunker liga juftliklar va qolgan funksiyalarni ham tugat admin va ega panelidan hammasini boshqarib bolsin men aytgan bot bilan birga bir bolishi ker hammasini qil
>
> men senga toliq hammasini qilib tugat degandimku

Mustaqil davom ettirish so‘ralgan; har bir oddiy kod o‘zgarishi uchun qayta ruxsat so‘rash kerak emas. Yakun sanasi va to‘liq moslik bajarilmagan bo‘lsa, bajarildi deb yozilmaydi. Django hozir o‘chirilgan deb ko‘rsatilmaydi: eski fayllar faol backenddan chiqarilib `work/archives/django-before-rust-20261231/`ga arxivlangan.

## Referensni o‘rganish va dizayn

- Foydalanuvchi Telegramdagi ochiq original bot va Mini Appni tekshirishni so‘ragan.
- Rollar, tavsiflar, qoidalar, menyu joylashuvi va rasmlarni bitta offline to‘plamga yig‘ish so‘ralgan.
- Original dizayn skrinshotlarini saqlab, yangi loyihani shunga mos qilish kerak.
- Dastlab tushuntirishni TZga yozmaslik so‘ralgan. Keyinchalik barcha ma’lumotni saqlash va Markdown jurnali yuritish alohida talab qilindi; amaldagi hujjatlashtirish talabi shu keyingi ko‘rsatmaga asoslanadi.
- Nomi/logotipdan boshqa funksional va vizual farqlar yakuniy solishtirishda ochiq qayd qilinadi. Faqat tugma chizish funksiya tugaganini bildirmaydi.

Referens fayllari: [offline to‘plam](mafia-reference/MAFIA_BOT_TOLIQ_TOPLAM.html), [34 rol kartasi](mafia-reference/role_cards.json), [katalog](mafia-reference/catalog.json), [qoidalar](mafia-reference/NOTES.md), [Bunker kuzatuvlari](mafia-reference/bunker_observations.json).

## Kerakli funksiyalar

| Yo‘nalish | Talab |
|---|---|
| Mafia | Barcha 34 rol, tun/kunduz/ovoz, maxfiy rol va harakatlar, guruhda boshlash, taymerlar, qayta ulanish, g‘alaba/yakun |
| Telegram | Originalga mos asosiy menyu, shaxsiy profil, rol kartalari, guruhga qo‘shish, admin buyruqlari va o‘yin xabarlari |
| Mini App | Shaxsiy kabinet, o‘yin xonalari, profil, reyting, do‘kon va referensdagi boshqa bo‘limlar |
| Iqtisod | Sales Coin/olmos, balans, bonus, o‘tkazma, sovg‘a, ayirboshlash, inventar, himoya, soxta hujjat, rol xaridi, statistika reset |
| Monetizatsiya | Stars paketlari, VIP va premium guruhlar; to‘lovning serverda tekshirilishi |
| Bunker | Kasb, vakolat va barcha kartalar; ssenariy; ochish/muhokama/ovoz; vazifa va omon qolish; asl katalog/qoidalar |
| Liga | Mavsum, reyting, oilalar, haftalik TOP, topshiriqlar, do‘st taklifi va mukofotlar |
| Juftlik | Qidiruv, limit/narx, taklif/qabul/rad, ajralish va referensdagi «Taqdir» funksiyasi |
| Savdogar | O‘yin ichidagi taklif, xaridor tasdig‘i, hisob-kitob va buyumni yetkazish |
| Guruhlar | Guruh adminlari, sozlamalar, taymerlar, premium va ikki baravar mukofot |
| Aloqa | Majburiy kanal/guruh obunasi, xabar tarqatish, ovozli xona kabi ko‘rsatilgan funksiyalar |
| Ega paneli | Barcha yozilgan modullarni boshqarish, admin qo‘shish/olish, har bir imkoniyatni alohida berish/cheklash |
| Admin paneli | Faqat berilgan huquqlar; foydalanuvchi, iqtisod, o‘yin, sozlama va boshqa ruxsatli bo‘limlar |
| Yakuniy topshirish | Lokal va haqiqiy Telegram/Mini App sinovlari; ishlamaydigan tugmalarni tayyor deb qoldirmaslik; joylashga tayyor holat |

34 rol: Mafia, Don, Jurnalist, Advokat, Yollanma qotil, Fitnachi, Komissar, Doktor, Omadli, Kezuvchi, Serjant, Kamikadze, Rais, Hokim, Qo‘riqchi, Daydi, Xabarchi, Diplomat, Qasoskor, Aholi, Suitsid, Qotil, Konchi, Vasvasachi, Ko‘zgu, Qorbobo, Grinch, Bo‘ri odam, O‘t qo‘yuvchi, Savdogar, Sehrgar, Firibgar, Jallot, Hakker. Original Telegram va Mini Appdagi ayrim kategoriya farqlari katalogda saqlangan.

## Oxirgi ko‘rsatmalar

- «faylni topa olmadim» — `.env.local` yaratib berish va qayerga token yozishni tushuntirish so‘raldi.
- «tayyor» — foydalanuvchi tokenni faylga saqlaganini bildirdi; maxfiy qiymat chatga chiqarilmadi.
- «davom et» — joriy ishni davom ettirish.
- Eng yangi talab:

> keyin nima ishlar qilding nima ishlar qilishing kerak men senga nima yozdim hammasini md fayllarga yozib bor

Talablar ushbu faylda, bajarilgan ishlar [WORK_LOG.md](WORK_LOG.md), qolgan ishlar [NEXT_STEPS.md](NEXT_STEPS.md), modul holati [IMPLEMENTATION_STATUS.md](IMPLEMENTATION_STATUS.md)da yuritiladi.

Keyingi savol: «qaysi qismlarni tugatding va qaysi qismlar qoldi tahminan necha foiz boldi». Javobda lokal ishlaydigan qismlar, hali yozilmagan yoki haqiqiy muhitda tekshirilmagan qismlar va taxminiy umumiy tayyorlik alohida ko‘rsatilishi kerak.

## Avvalgi alohida yo‘nalishlar: KartaXona va Yandex Games

Quyidagilar suhbat tarixidagi talablar; ular Mafia ishida ishlab turgan KartaXonani o‘zgartirish topshirig‘i sifatida qayta faollashtirilmaydi. Bajarilganlik holati ushbu hujjatda tasdiqlanmaydi.

1. Mavjud KartaXona/GitHub loyihasini ko‘rib chiqish, Mafia, shaxmat, shashka, billiard va boshqa onlayn o‘yinlarni qo‘shish imkoniyatini baholash.
2. Bitta bot ichida bir nechta o‘yin; har o‘yinga alohida Render serveri; Neonning umumiy yoki alohida bo‘lishi; server sig‘imi, bepul limitlar va xarajatlarni tushuntirish.
3. Besh Render akkauntini tekshirish so‘ralgan. Berilgan skrinshotdagi nomlar: Primary, j7374149, n3, salim, bobur. Ulanganligi haqidagi rasm har bir servis tekshirilganini bildirmaydi.
4. Karta o‘yinidan alohida Yandex versiya: ruscha va inglizcha to‘liq matn/nom; original grafika, dizayn va FPSni o‘zgartirmaslik.
5. Turlicha va asta qiyinlashadigan AI; odam topilmasa belgilangan vaqtdan keyin AI kirishi; Yandex uchun vaqtni admin paneldan alohida boshqarish.
6. Telegram va Yandex o‘yinchilarini birga o‘ynatish; bot bilan o‘ynashni ham saqlash.
7. Telegramda majburiy obuna saqlanishi, Yandex foydalanuvchisi uchun ixtiyoriy bo‘lishi; birining istisnosi boshqasiga o‘tmasligi.
8. Ism bilan kirish, istasa hisobga saqlash va boshqa qurilmada progressni tiklash; haqiqiy Yandex hisobida sinash.
9. SDK, brauzer va baza sinovlari; domen ruxsati, 404 va ochilish ekranida qolib ketish muammolarini tekshirish.
10. Yandex Developer Console qoralamasini yaratish, ZIP, icon, cover, skrinshot/video va rus/ingliz listingni tayyorlash; submit reviewga tayyorlash. Ko‘rsatilgan ilova ID: 694443.
11. Qiziqarli reklama rasmlari; Yandex SDK orqali daromad keltiradigan reklamalar; ko‘proq daromad variantlarini ulash va sinash.
12. «Viloyatlar jangi» Yandexga qo‘shilmasligi kerak.
13. Eng qat’iy cheklov: **Telegramdagi o‘ynayotganlarning partiyasi buzilmasin, progress yo‘qolmasin, uzilish bo‘lmasin; dizayn va grafikaga tegilmasin.**
14. Claude uchun loyiha talablari, bajarilgan ishlar va mavjud holatni tushuntiradigan professional prompt so‘ralgan.

Mafianing dastlabki Python/Django/DRF arxitekturasi va `apps/accounts` yaratish haqidagi savollar keyinchalik **Rust backend** qarori bilan almashtirilgan. Rust hozir faol tanlov.


## Joriy davom ettirish topshirig‘i

> unda davom et qolgan ishlarni ham tugat ovozli suhbat bunker va qolgan funksiyalarni ham qil sinovlarni tugat hamma qilgan ishlaringni md fayllarga yozib bor
>
> keyin funksiyalarni ega panelida ochirib yoqib hammasini qilib boladigan bolishi kerak
>
> davom et ohiriga yetguncha ishla

Ovozli suhbatning maqsadi va ishlashi tushuntirildi. Mini Appda guruhga kirmasdan mustaqil xona orqali o‘ynash talabi tasdiqlandi; Telegram guruhi qo‘shimcha yo‘l. Funksiyalarni alohida yoqish/o‘chirish boshqaruvi kerak; boshlangan partiya va progress saqlanishi shart.


Oxirgi ko‘rsatma: «ohirigacha tugat». Amaldagi Rust loyihasini qolgan joyidan yakunlash davom etadi; KartaXona izolyatsiyasi, noma’lum qoidalarni fakt deb yozmaslik va ish jurnalini yuritish talablari saqlanadi.


Foydalanuvchi AGENTS.md qoidalarini yana bevosita berdi: ayni davom ettirish tartibi, MD qaydlari, maxfiy ma’lumotlar va KartaXona izolyatsiyasi saqlanadi; bajarilgan ish qaytadan boshlanmaydi.

2027-01-02: «tahminan necha foiz qismi tayyor boldi». Umumiy tayyorlik taxminan 75% deb baholandi; bu testlardan o‘lchangan coverage emas. Asosiy kod va lokal sinovlar, qolgan original katalog/yopiq panel dalillari, real muhit QA hamda deploy alohida tushuntirildi. Bu status savoli oldingi «oxirigacha tugat» topshirig‘ini bekor qilmaydi.

## Yangi yo‘nalish — KartaXona dizayni, kodlashdan oldin tasdiq

YANGI BOSQICH: user «unda shu maket bo‘yicha ishni boshla» deb kodlashni tasdiqladi. Avvalgi «faqat rasm, implementatsiya boshlanmagan» holati endi alohida lokal ishchi nusxada implementatsiya boshlandi holati bilan almashtiriladi. Hozirgi Bura/Durak landscape gameplay, aktiv foydalanuvchilar/progress va production bot/server/bazasini buzmaslik sharti saqlanadi. Bu xabar alohida yangi testlanmagan o‘zgarishni productionga avtomatik chiqarish degani emas. Approved scope: olti o‘yin launcher/entry, bir martalik orientation tanlovi, karta portrait fan/control, creation-only count/team, mavjud kirishda qayta so‘ramaslik va chat-klaviatura yo‘nalishi muammosini tekshirish.

ENG YANGI QARORLAR: user boshqa o‘yinlarning ko‘rsatilgan maketlari yoqqanini, Bura/Durakni esa qulayroq qilish va Bot/Onlayn/Do‘st tugmalaridan keyingi ekranlarni ko‘rsatish kerakligini aytdi. Portrait v6dagi shaxsiy qo‘lning6+6 KATAK/GRID shakli rad etildi; pastdagi private hand yana bitta yoyilgan fan bo‘lsin, markazdagi yurish kartalari guruhi esa o‘zgarmasin. V7 fan taklifi yaratildi, tasdiq kutiladi.

O‘yinchilar/Jamoa sozlamasi bo‘yicha user o‘z gapini tuzatdi: oldin «uch rejimni bosgandan keyin so‘rasin», keyin ANIQ «stol ochmoqchi bo‘lganida so‘rashi kerak, adashibman». Shu sabab count2/3/4 va Bura4kishilik Jamoa2×2 faqat YANGI STOL YARATISH bosqichida. Entry, mavjud online stol ro‘yxati, kod/invite orqali kirishda qayta so‘ralmaydi. Durakda team2×2 yo‘q. Bu yangi qaror rejim tanlashdan keyin har safar umumiy setup ko‘rsatish taklifini almashtiradi.

ENG OXIRGI TUZATISH: «yotiq holdagisi avvalgi holida qolaversin». Bura/Durak uchun mavjud landscape dizayn o‘zgarmaydi. Oldingi «portrait va landscape v5ga moslab yangilash» taklifi shu qismi bo‘yicha bekor qilindi; yangi optimallashtirilgan layout faqat portraitga tegishli. Boshqaruv va funksiyalarni olib tashlash talabi berilmagan. Hozir ham faqat maket yo‘nalishi, kodga o‘zgarish yo‘q.

User bu cheklovni aniqlashtirdi: aynan Bura va Durakning hozir o‘ynalayotgan, hali yangilanmagan yotiq stoli qolsin; qolgan o‘yinlar haqida bunday cheklov berilmagan. Yotiqda chat yozish uchun klaviatura ochilganda o‘yin/yozish tikka aylanib ketmasin. Native keyboard/real orientation muammosi alohida qabul sharti; ORIENTATION_AND_KEYBOARD.md da qayd qilingan, real qurilmada hali sinalmagan.

Keyingi topshiriq: o‘yin tugmasi bosilgandan keyingi KIRISH ekranlari ham kerak — dastlab karta/shaxmat, keyin user «hamma o‘yinni» deb Bura, Durak, Shaxmat, Shashka, Billiard va Mafianing barchasini qamrab oldi. Bu active game stolining o‘zi emas: bot/onlayn/do‘st yoki xona yaratish/kirish va tegishli boshlang‘ich sozlamalar ko‘rsatiladigan maketlar. Bura/Durak PORTRAIT stolini ham yana optimallashtirish so‘raldi. Implementationga o‘tish bu xabarlar bilan so‘ralmagan; hozir rasmlar.

Kirish kartalari bo‘yicha oxirgi tuzatish: Bura/Durak allaqachon bosh menyuda tanlanadi, shu sabab ichki entryda qayta Bura/Durak switchi BO‘LMASIN. Entrydagi Viloyatlar jangi o‘rnida Do‘kon bo‘lsin: pastki uchlik Liga/Turnirlar/Do‘kon. Bu umumiy launcherda Viloyatlar jangini olib tashlash degani emas. Tuzatish har ikkala karta entrysining tik/yotiq menyulariga tegishli, mavjud yotiq GAMEPLAY stoliga emas.

Keyingi aniqlashtirishlar: foydalanuvchi launcher dizaynini ma’qulladi va barcha o‘yinlarning ichki maketlarini so‘radi. Bura/Durak uchun birinchi yangi yashil stol taklifi almashtirildi: «avvalgi dizaynda qolsin», keyin «biroz yaxshilab yangila avvalgisini ham». Demak shu ikkala o‘yinda mavjud fon/karta/bezak qiyofasi saqlanadi, joylashuv, o‘qilish va tik/yotiq moslashuv yaxshilanadi. Yangi ichki UIlar hozir ham faqat tasdiqlash uchun rasmlar; production kodini o‘zgartirish boshlanmaydi.

Qo‘shimcha tuzatishlar: tik ekranda 4 o‘yinchi sig‘ishi kerak. Launcher rasmida Viloyatlar jangi, Turnir, Liga va mavjud boshqa bo‘limlar tushib qolmasin. User Durak v2 maketida markazga ko‘p karta sig‘masligini va Chat/ovoz/mikrofon tugmalari yo‘qligini ko‘rsatdi. V3 maketda 12 markaziy karta, to‘rtta o‘yinchi va doim ko‘rinadigan Chat, mikrofon on/off, ovoz boshqaruvlari talab qilindi. Viloyatlar jangi faqat Telegram yo‘nalishida qoladi; Yandexga kiritmaslik haqidagi oldingi talab saqlanadi.

User keyin boshqa karta o‘yinining rasmida joylashuv namunasini berdi: uch raqib tepada, markazda yurishlar, pastda qo‘l va boshqaruv. Bu rasm faqat joylashuv referensi, uning blue felt, boshqa kartalar/real avatarlar yoki valyutasi ko‘chirilmasin. Keyingi tuzatish: qo‘l yonidagi strelkalar va «Ali · 6» ko‘rinishidagi boxed panel keraksiz; raqib kartalari rasmidagidek avatar ortida, soni ko‘rinadigan bo‘lsin. Qo‘lga ko‘p karta olinganda ham tartib buzilmasin. User v4ni noqulay deb rad etdi va yana optimallashtirishni so‘radi. V5da soddaroq header, opponent fan/count, 12 kartalik Durak qo‘li, katta asosiy amal va uchta alohida chat/mikrofon/ovoz tugmasi taklif qilindi. Bu taklifning yakuniy tasdig‘i hali yo‘q.

Foydalanuvchi KartaXonada tik va yotiq telefon rejimi, birinchi kirishda bir marta tanlash, tanlovni saqlash va keyinchalik sozlamadan o‘zgartirishni so‘radi. Bura/Durak, Shaxmat, Shashka, Billiard va Mafia uchun umumiy o‘yin tanlash menyusi kerak. Hozir topshiriq faqat professional rasm-maketlarni yaratish; yoqqanidan keyin implementatsiya boshlanadi. Qulaylik, yirik tugma va bir-birini yopmaydigan yozuvlar talab qilindi. Bu Mafia ishlab chiqish holatini o‘zgartirmaydi va KartaXona productioniga kod/deploy qilish ruxsati sifatida ishlatilmaydi. Konseptlar docs/designs/kartaxona/ ichida saqlandi.
