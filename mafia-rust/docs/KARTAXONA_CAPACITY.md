# KartaXona — taxminiy server sig‘imi hisoboti

Sana: 2026-12-30. Asos: foydalanuvchi tasdiqlagan Joho's workspace ichidagi `kartaxona-server` konfiguratsiyasi va Render metrikalari. Productionda yuklama sinovi bajarilmadi; servis sozlamalari o‘zgartirilmadi.

## Xulosa

**Birinchi reliz uchun umumiy 30–50 nafar bir vaqtda o‘ynayotgan foydalanuvchini konservativ ishchi mo‘ljal sifatida olamiz.** Bu server aynan shuncha odamni ko‘tarishi o‘lchab tasdiqlangan degani emas. Kuzatilgan kichik yuklama, cheklangan Free resurs va asosan navbatli o‘yinlar arxitekturasini hisobga olgan dastlabki rejalashtirish taxmini.

Yuklama sinovigacha 100 yoki undan ko‘p faol foydalanuvchiga xizmat kafolati berilmaydi. Server haqiqiy yuklamada 30 dan kam yoki 50 dan ko‘p foydalanuvchini ko‘tarishi ham mumkin; murakkab amallar va baza kutishlari hozir o‘lchanmagan.

## 1. Tekshirilgan konfiguratsiya

| Ko‘rsatkich | Qiymat |
|---|---|
| Servis | kartaxona-server |
| Render compute plan | Free |
| Backend nusxasi | 1 |
| Region | Frankfurt |
| Runtime | Docker / Rust backend |
| Deploy branch | claude/rust-yadro |
| RAM limiti, metrika bo‘yicha | Taxminan 512 MiB |
| CPU limiti, metrika bo‘yicha | 0,15 CPU |

Renderning ommaviy compute katalogida Free uchun 0,1 CPU va 512 MB ko‘rsatilgan. Ushbu servisning metrika javobida `cpu_limit` 0,15 bo‘ldi. Foiz hisobida metrika qiymati ishlatildi; 0,15 CPU shartnomaviy kafolat yoki doimiy qo‘shimcha quvvat sifatida olinmadi. Reja tuzishda kichik Free CPU ajratmasi hisobga olinadi. [Render compute katalogi](https://render.com/docs/compute-plans)

## 2. 24 soatlik kuzatuv

So‘rov oralig‘i: **2026-12-29 05:44:14 — 2026-12-30 05:44:14 UTC**. Toshkent vaqtida: 29-dekabr 10:44 — 30-dekabr 10:44. Resolution: 1 800 soniya. CPU uchun `MAX` agregatsiyasi so‘raldi. Quyidagi maksimumlar — qaytgan namunalarning eng yuqori qiymati; bir lahzalik barcha cho‘qqilarni ushlash kafolati yo‘q.

| Metrika | Natija |
|---|---|
| CPU usage | 46 ta namuna |
| Eng yuqori qaytgan CPU qiymati | 0,002367 CPU |
| Shu qiymat / qaytgan CPU limiti | Taxminan 1,58% |
| RAM usage | 49 ta namuna |
| RAM namunalari o‘rtachasi | 12,08 MiB |
| RAM eng yuqori namunasi | 14,84 MiB |
| RAM eng yuqori namuna / limit | Taxminan 2,90% |
| HTTP so‘rovlar soni | Ma’lumot qaytmadi |
| HTTP p95 javob vaqti | Ma’lumot qaytmadi |
| Bir vaqtdagi faol o‘yinchilar | O‘lchanmagan |
| WebSocket amaliga javob vaqti | O‘lchanmagan |
| Neon real hajmi va foydalanilgan kvota | Ushbu tekshiruvda o‘lchanmagan |

Server ushbu davr namunalarida kam resurs ishlatgan. Faol foydalanuvchi soni yo‘qligi sabab bir foydalanuvchining CPU/RAM narxini hisoblab bo‘lmaydi. Masalan, bo‘sh server sarfini 50 yoki 100 kishiga ko‘paytirish to‘g‘ri sig‘im bahosi bermaydi.

## 3. O‘yinlar uchun ishchi mo‘ljal

| Ssenariy | Dastlabki rejalashtirish | Shart |
|---|---|---|
| Bura, Durak, shaxmat, shashka kabi navbatli o‘yinlar | Jami 30–50 bir vaqtdagi faol o‘yinchi | Serverda og‘ir AI yo‘q, grafikani mijoz chizadi, bot va DB amallari cheklangan |
| Ovozsiz Mafia | Shu umumiy mo‘ljal ichida, masalan 2 ta 15–20 kishilik xona | O‘yinchilar bir paytda tanlov yuborgandagi cho‘qqi yuklama alohida tekshiriladi |
| 100 faol o‘yinchi | Keyingi yuklama sinovi bosqichi | Hozir tasdiqlangan sig‘im emas |
| Billiard | Alohida sinovdan keyin baholanadi | Fizika qayerda hisoblanishi, zarba xabarlari va sinxronlash chastotasi hali belgilanmagan |
| Ovozli Mafia | Render hisobidan alohida media bahosi kerak | WebRTC, TURN/SFU joylashuvi va trafik xarajatlari tanlanmagan |

**Diapazonlar o‘yinlar bo‘yicha qo‘shilmaydi.** Masalan, 20 kishi kartada + 20 kishi Mafiada + 10 kishi shaxmatda = jami 50 faol o‘yinchi. Har bir o‘yinga alohida 50 ta joy berilgan degani emas.

Shaxmatning yurishini tekshirish bilan kuchli shaxmat AI raqibini serverda hisoblash turli yuklamalar. Bunday AI yuqoridagi mo‘ljalga kirmaydi. Ko‘p avtomatik bot o‘yinlari ham alohida o‘lchanadi.

## 4. Ro‘yxatdan o‘tganlar va faol o‘yinchilar

Ro‘yxatdan o‘tgan akkaunt bazadagi yozuvdir; foydalanuvchi chiqib ketgach doimiy WebSocket va o‘yin jarayonini band qilmasligi kerak. Shu sabab minglab ro‘yxatdan o‘tgan foydalanuvchi bo‘lishi yuzlab bir vaqtda o‘ynayotgan foydalanuvchidan yengilroq bo‘lishi mumkin.

Hozir 5 000 yoki 10 000 akkaunt sig‘imini tasdiqlash uchun real DB hajmi va o‘yin/ledger tarixining o‘sishi o‘lchanmagan. Neondagi real foydalanish tekshirilmasdan maksimal akkaunt yoki kunlik faol foydalanuvchi soni berilmaydi.

Neon Free ishlatilsa, joriy hujjatda har loyiha uchun 1 GB PostgreSQL storage, oyiga 100 CU-soat compute va 5 GB tashqi trafik bor. Bu faol foydalanuvchilar soni emas. Baza doim uyg‘oq tursa yoki ortiqcha so‘rovlar ko‘paysa, compute kvotasi saqlash hajmidan oldin tugashi mumkin. Ushbu hisob uchun loyiha egasining Neon rejasi yoki real qoldiq kvotasi tasdiqlanmagan. [Neon tariflari](https://neon.com/docs/introduction/plans)

## 5. Kafolat berishga xalaqit qiladigan cheklovlar

- Render Free uyquga ketishi va qayta ishga tushishi mumkin; oylik Free vaqt limiti workspace bo‘yicha umumiy. UptimeRobot CPU, RAM yoki kvotani ko‘paytirmaydi. [Render Free](https://render.com/docs/free)
- Hozirgi KartaXona kodida karta stollari xotirada. Restartdan keyin Mafia holatini tiklash uchun alohida ishonchli saqlash talab qilinadi.
- Baza so‘rovlari, Telegram API limitlari, WebSocket xabarlarining chastotasi va turnir mukofotlari cho‘qqi yuklamani belgilaydi.
- Yangi Mafia, shaxmat, shashka va billiard hali bu serverda birgalikda sinovdan o‘tmagan.
- Ko‘rilgan GitHub `main` kodi va serverda ko‘rsatilgan `claude/rust-yadro` branchini aynan bir build deb hisoblamaymiz. Sig‘im sinovi deploy qilinadigan aniq commit bilan bajariladi.

## 6. Keyingi o‘lchash rejasi

Lokal yoki alohida sinov muhitida 5 → 10 → 25 → 50 → 100 parallel mijoz bilan tekshirish. Production serverda stress-testni alohida kelishmasdan bajarmaslik.

Har bosqichda:

1. O‘yin ochish, qo‘shilish, real yurish, qayta ulanish va natijani yozish ishlatiladi; faqat bo‘sh socket ochish yetarli emas.
2. Mafia bosqichi tugaganda bir vaqtda kelgan tanlovlar va ko‘p kishiga xabar tarqatish tekshiriladi.
3. Serverdagi amal → javob p95, xatolar, CPU/RAM, DB kutish va balansning takror yozilmasligi o‘lchanadi.
4. Dastlabki qabul nishonlari: serverdagi o‘yin amali p95 < 500 ms, barqaror CPU < 70%, RAM < 80%, yo‘qolgan yoki takror hisoblangan o‘yin natijasi yo‘q. Bu ichki test maqsadlari; barcha foydalanuvchi internet tezligi uchun kafolat emas.
5. Eng yuqori muvaffaqiyatli bosqichdan zaxira qoldirib xizmat limiti tanlanadi. Free servis barqarorlik cheklovlari yuklama testidan keyin ham saqlanadi.

Pullik rejaga o‘tish chegarasi taxminiy akkaunt soni bilan emas, shu o‘lchovlar va foydalanuvchiga seziladigan kechikish bilan belgilanadi.
