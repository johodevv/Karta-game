# Mafia Rust holati

ENG OXIRGI HOLAT — ROLLBACK: userning shoshilinch talabi bajarildi. `a281fb3` revert 2027-01-02 11:27:33 UTCda haqiqiy Renderda live. Production yana oldingi app62; yangi menyu ulanishlari yo‘q, health/index 200. Quyidagi43a37e4/app68LIVE qaydlari endi tarixiy, faol versiya emas. Yangi UI yana deploy qilinishi uchun yangi ruxsat kerak.

ENG YANGI: KartaXona cheklangan UI release `43a37e4/app68` haqiqiy Renderda LIVE tasdiqlandi (2027-01-02 11:23:34 UTC). 11 yangi asset mos, health 200, error 0; 4 faol stol handover logida tiklandi. Boshqa to‘rtta o‘yin uchun «Tez kunda» ko‘rinadi; faqat Bura/Durak faol. Bu Rust Mafia 75% bahosini va uning HTTPS/native QA bo‘yicha qolgan ishlarini o‘zgartirmaydi.

KartaXona productionrollout:43a37e4GitHubga push, Renderdep-dcsds5uc6qcc73b72nd0build_in_progress. Bu holat yangi UIlive bo‘ldi degani emas. Bura/Durakfaol,4o‘yinTezkunda release scope; yakuniyhealth/asset/logsinovkutiladi.

KartaXona yangi cheklangan release talabi: faqat Bura/Durak faol,4yangi o‘yin Tez kunda. Maketga mos rasmli hub/entry va legacy hello fix yozildi;10/10JS regression, Chrome asosiyvisual/flowQA. Render live40e55c6/app62bilan lokalbase mos; yangi app68hali push/deploy kutmoqda. Bu Mafia75%bahosini o‘zgartirmaydi.

KartaXona frontend bosqichi qo‘shimcha dalil:6/6Node regressiya, lokal Bura2×2/Durak4bot, creation-only setup, private code join, Chat va Ru/En/reload asosiy oqimlari tekshirildi. Bu4yangi o‘yin engine, real Telegram/native keyboard yoki production deploy tayyorligini bildirmaydi. Yangi checkout `docs/UI_QA.md` aniq o‘tgan/qolgan ssenariylarni ajratadi.

ENG YANGI BOSQICH (2027-01-02): foydalanuvchi maketni kodlashga ruxsat berdi. Endi KartaXona dizayni faqat PNG emas: `work/kartaxona-ui-next` alohida branchda frontend implementatsiyasi boshlandi. Hub/entry/setup/orientation/portrait table yozilgan;5Node regression o‘tdi, lokal brauzerda Durak4bot stoli ochildi. Qolgan4o‘yin serveriga ulash, to‘liq brauzer va haqiqiy Telegram/native keyboard QA hali tugamagan. Productionga hech narsa chiqarilmagan. Quyidagi eski “faqat maket” yozuvlari tarixiy bosqichga tegishli.

KartaXona bo‘yicha yangi tuzatish: user private qo‘lning ikki qatorli v6 gridini rad etdi, portrait v7 fan taklifi yaratildi. Count/team setup faqat yangi stol yaratishda bo‘ladi; entry va join oqimlaridan olib tashlanadi. Boshqa ma’qullangan o‘yin maketlari o‘zgartirilmaydi. Hozir ham faqat PNG/UX takliflar, implementatsiya emas.

Natija: barcha6 o‘yin entry PNGsi bor. Karta entry-v4 va creation/join-v2 PNGlarida setup faqat yaratishda ko‘rsatilgan; private hand v7 fan shaklida. Rasmlar/oqim indeksi docs/designs/kartaxona/README.md va UX_FLOW.md da. Player gesture/real viewport, keyboard, backend yoki production sinovi bu dizayn bosqichida bajarilmadi.

KartaXona dizayni bo‘yicha eng yangi cheklov: Bura/Durak mavjud landscape ko‘rinishi o‘zgarishsiz qoladi. Portrait v5 — ko‘rib chiqilayotgan taklif; landscape v5 — qo‘llanmaydigan variant. Kod o‘zgarishi hali boshlanmagan.

Aniqlik: landscape cheklovi faqat ushbu ikki o‘yinning amaldagi eski stoliga tegishli, qolgan o‘yinlarga emas. User barcha o‘yinlarning KIRISH ekranlari va karta portraitining yana yaxshilanishini so‘radi. Chat-klaviatura yotiqda portraitga o‘tib ketmasligi requirement sifatida yozildi; real keyboard/capability sinovi va kod hali yo‘q.

KartaXona dizayni alohida yo‘nalish: launcher uslubi ma’qullangan, to‘liq menyu v2 va 6 o‘yin ichki maketlari yaratildi. Karta UI v2–v4 user tuzatishlari bilan qayta ishlanib v5 taklifiga keldi (4 o‘yinchi, ko‘p karta, chat/mic/ovoz, strelkasiz qo‘l). Hozir faqat rasm; implementatsiya, FPS yoki real qurilma testi bajarilmadi. Bu Mafia tayyorlik bahosini o‘zgartirmaydi. Oxirgi rasmlar docs/designs/kartaxona/README.md da.

Yangilandi: 2027-01-02. To‘liq tayyorlik yoki manba botga birga-bir moslik hali tasdiqlanmagan.

Avvalgi bosqichdagi 60–70% baho 2027-01-02 kuni foydalanuvchining savoliga javoban taxminan 75% bilan yangilandi. Bu o‘lchangan coverage emas. Hozirgi tekshirilgan dalillar [ACCEPTANCE_CHECKLIST.md](ACCEPTANCE_CHECKLIST.md)da. 73 lokal testning o‘tishi original yopiq qismlari yoki haqiqiy HTTPS/Telegram/to‘lov muhiti tugaganini anglatmaydi.

| Bo‘lim | Holat | Qolgan ish |
|---|---|---|
| 34 rol | To‘liq kartalar saqlangan; city engine yozilgan; rol ta’sirlari sinovlari bor | Faol original partiya, barcha tungi ustuvorlik va standart tarkibni solishtirish |
| Profil/do‘kon/iqtisod | Haqiqiy lokal PostgreSQL bilan ishlaydi | Production QA, to‘liq tarjimalar |
| Mini App | Profil/do‘kon/reyting/Mafia xona/boshqaruv ekranlari | Vizual taqqoslash, tayyor bo‘lmagan bo‘limlar serveri |
| Ega/admin paneli | 24 mustaqil ruxsat; 21 modul switch; tayinlash/cheklash; balans/inventar/VIP; ban/unban; xona; narx/sozlama; Bunker/liga/oila/juftlik/guruh/Savdogar; audit | Hali ulanmagan modullar va yopiq original ega paneli bilan solishtirish |
| Mafia xonalari | SQL snapshot, parallel tick, maxfiy ko‘rinish, ledger bilan atomar yakun, daily reward cap | 60 soniyalik uzilish siyosati, haqiqiy matnli/ovozli chat QA, to‘liq haqiqiy Telegram guruh partiyasi QA |
| Telegram worker | Guard; real profil/do‘kon/bonus/juftlik javoblari; to‘liq rol kartalari; HTTPS Mini App tugmasi; /group; inbox/outbox | Klassik guruh adapter ulangan: /game, /start_game, /start_bunker, /goo_bunker, /players, /myrole, /vote, /shoot, /leave, admin bekor qilish. To‘liq guruh partiyasi QA va qo‘shimcha admin buyruqlari qolgan |
| Stars | Server narxli buyurtma, createInvoiceLink, pre-checkout va atomar/idempotent successful_payment oqimi yozilgan; aktivatsiya sukutda o‘chiq | Refund reservation/navbat va ega paneli, lokal SQL test bor; haqiqiy Telegram test muhiti, tashqi refund/support reconciliation QA qolgan |
| Bunker | 4–17 kishi; server/Mini App; ssenariy, kasb/vakolat/karta; ochish → muhokama → ovoz/revote/qur’a; himoya; jins/mutaxassis sharti; SQL snapshot/yakun | To‘liq original katalog. 4 kuzatilgan kasbli starter katalog sukutda faol; katta deck importi egada. Yetishmagan kartalar taxmin bilan to‘ldirilmagan |
| Liga/oila/haftalik/referral | Server; mavsum; hisoblangan natijalar; claim; oila sig‘imi/rahbari/tarixiy ball; haftalik mukofot; downtime tiklanishi; referral bosqichlari | Original bilan kengroq yakuniy solishtirish va original bezak effektlarini vizual solishtirish |
| Juftliklar | Opt-in; qidiruv quota/narxi; ledger; taklif/qabul/rad; bir juft chegarasi; ajralish; admin nazorati | Original «Taqdir» maxsus qoidalari to‘liq ma’lum emas; hozir oddiy qidiruv ochiladi |
| Savdogar | Server narxi; xaridor tasdig‘i/rad; atomar to‘lov va buyum; sotuvchiga narx +5 SC; duplicate himoyasi; admin bekor qilish; Telegram private qabul/rad tugmalari | Olmosdagi 50% chegirmani yaxlitlash qoidasini originalda tekshirish; hozir yuqoriga yaxlitlanadi |
| Guruhlar | /group; real Telegram admin tekshiruvi; sozlamalar; ega/delegat holat/taymer/premium boshqaruvi | Klassik guruh, 10 olmos/30 kun premium, boshlanishda 2x SC nusxasi va liga group_chat_id ulangan; haqiqiy Telegram bilan yakuniy QA |
| Ovozli xona | WebSocket, ixtiyoriy mikrofon/tinglash, VAD, bosqich maxfiyligi, mute, limit va reconnect; lokal WS/SQL/codec test o‘tdi | Haqiqiy HTTPS va ikki qurilma/mikrofon QA |
| Matnli suhbat | Persistent chat, tungi auditoriya, slow mode, mute/delete; SQL va bitta brauzer yuborish sinovi | Ikki qurilma yakuniy QA |
| Virtual ishtirokchi | /bot, Mini App va admin qo‘shishi; persistent turn worker; iqtisodsiz mashq partiyasi; Bunker yakuniy SQL sinovi | Haqiqiy guruhdagi to‘liq partiya va uzoq muddat QA |
| Majburiy obuna/broadcast | Kanal katalogi; Bot API a’zolik tekshiruvi; revision bilan cache; HTTP/Telegram gate; draft/start/pause/cancel broadcast; opt-out; durable navbat; umumiy 429 backoff | Haqiqiy kanal va xabar tarqatish bilan yakuniy QA |
| Deploy | Docker retsepti yangilangan | Docker build, yangi test bot/Neon, haqiqiy tarmoq QA |

## Aniqlanmagan referens qoidalari

Kartalar barcha 34 rol uchun o‘qilgan. Kartani o‘qish amalda barcha o‘zaro ta’sirlar tekshirilganini bildirmaydi. Shop qisqa tavsiflari bilan Lucky/Kamikaze/Guard va boshqa kartalarda farqlar bor; batafsil karta faktlari ustun olingan. Werewolf va Rais jamoalari Telegram/Mini Appda turlicha ko‘rsatilgan. Tenglik/AFK standartlari, ko‘p hujum ustuvorligi, Hackerning aynan qaysi fuqaro va qachon o‘zgarishi, savdodagi olmos yaxlitlash va Bunker vazifalari hali original faol partiya bilan tasdiqlanmagan.

## Izolyatsiya

KartaXona fayllari va ishlab turgan bot/serveriga tegilmagan. Yangi kod `crates`, `web`, `docs`, `scripts` va `mafia` SQL sxemasiga tegishli. Yangi @Davragame_bot tokeni faqat .env.local da saqlangan. Lokal alohida mafia_davragame_local bazasi, 8096 port; ega 8430652870. /start, profil, rollar va Komissar kartasi haqiqiy Telegramda tekshirildi. Mini App UI sinovlari mahalliy soxta identifikator bilan bajarilgan; HTTPS Mini App manzili hali yo‘q.

## Bunkerning faol original sinovi

Faqat hisob egasi va original bot bo‘lgan xususiy QA guruhida virtual ishtirokchilar bilan partiya kuzatildi. 35 soniya ochish, 45 muhokama, 35 ovoz va 20 qayta ovoz tasdiqlandi. Kasb avval ochiq; qolgan sakkiz karta yashirin. Tonggi vazifa ovozdan keyin e’lon qilinadi. Birinchi 4 kishilik partiyada Radist chiqarilgach mag‘lubiyat kuzatildi. Ikkinchi partiyada 10 virtual ishtirokchi limiti ko‘rildi. [Kuzatuvlar](mafia-reference/bunker_observations.json) hali to‘liq production katalogi emas.


Lokalizatsiya yangilanishi: 617 source kaliti va 34 rol uchun ru/en JSON, Mini App hamda Telegram private til tanlash mavjud. Profil tili SQLda va brauzerda reload orqali saqlanishi tekshirildi. Private rol/Savdogar tugmalari, ism va narx regressiyasi o‘tdi. Dinamik game-event va ayrim to‘ldirilgan ekran fragmentlari hali tarjima qilinmagan; LOCALIZATION.md da aniq cheklovlar bor. Docker image xotira bosimi sabab to‘xtatilgan, yakuniy Linux smoke tasdiqlanmagan.

2027-01-02: scripts/verify.ps1 to‘liq o‘tdi — 73 test (44 core, 15 server unit, 14 integration), Clippy, build, locale/codec/JS/format. Keyin kengaytirilgan room settlement testi uch holatda alohida o‘tdi: Mini App ordinary; premium guruh (20/4 SC); muddati tugagan guruh (10/2 SC). Premium statusi partiya paytida o‘zgarsa eski nusxa saqlanadi. Yangi @Davragame_bot lokal runtime 8096da yana ishga tushdi va ready ok; oldindan faol xona/ishtirokchi 0 edi. Bu production deploy emas.
