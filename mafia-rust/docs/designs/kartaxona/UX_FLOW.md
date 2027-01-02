# Bura/Durak kirish va stol yaratish oqimi

Bu tasdiqlash uchun UX taklif. Kod yozildi yoki ishlab turgan bot o‘zgardi degani emas.

## Oxirgi qoida

O‘yin bosh menyuda tanlanadi. Entryda Bura/Durak switchi qayta chiqmaydi. Entryda player-count va team picker ham yo‘q. Ular faqat YANGI STOL YARATISHDA so‘raladi. Mavjud stolning qoidasi/server sozlamasi unga kirayotgan odam tomonidan qayta tanlanmaydi.

| Bosilgan amal | Keyingi ekran | O‘yinchilar/Jamoa qachon? |
|---|---|---|
| Bot bilan | Yangi bot stoli sozlamasi; tasdiqdan keyin botlar bilan stol | Yangi stol yaratilishidan oldin |
| Onlayn | Ochiq stollar va Kirish tugmalari | Faqat Stol yaratish bosilsa |
| Onlayn → Kirish | Mavjud stol/kutish xonasi | Qayta so‘ralmaydi |
| Do‘st bilan | Stol yaratish yoki kod bilan kirish | Faqat yangi stol yaratilsa |
| Do‘st → kod yoki taklif havolasi | Mavjud stol/kutish xonasi | Qayta so‘ralmaydi |

Yangi stol sozlamasi: 2/3/4 kishi. Jamoa2×2 faqat Bura va4 kishi uchun; Durakda yo‘q. Oldin tanlangan o‘yin yoki ekran yo‘nalishi qayta so‘ralmaydi. Bura/Durak entrysining pastki uchligi Liga/Turnirlar/Do‘kon; Viloyatlar jangi umumiy launcherda qoladi.

## Oxirgi rasmlar

- [Bura entry v4](entry-bura-v4.png) va [Durak entry v4](entry-durak-v4.png): takroriy game switch/count/team yo‘q, uchala secondary tugma ikkala orientationda ko‘rinadi.
- [Creation-only keyingi ekranlar](card-mode-creation-and-join-v2.png): yangi bot stoli, online ro‘yxat, do‘st create-or-code.
- [Stol ochilgandan keyingi o‘yin/kutish namunasi](card-mode-next-screens-v1.png): bu rasm yaratishdan KEYINGI bosqichlar uchun referens; uning eski bevosita-botga-kirish taxmini userning keyingi creation-only qarori bilan almashtirilgan.
- [Portrait private hand fan v7](cards-portrait-fan-v7.png): shaxsiy qo‘l katak emas; markazdagi yurish kartalari guruhlari esa qoladi. V6dagi6+6 private grid user tomonidan rad etilgan.

## Qo‘l bilan foydalanish talablari

Kam kartada kengroq, ko‘payganda zichligi moslashadigan bitta fan. Strelka tugmasi yoki ikki qatorli private grid qo‘shilmaydi. Katta qo‘l qatori touch bilan surilishi, tanlangan karta katta preview bilan ajralishi rejalangan; ko‘rinadigan count hamisha haqiqiy server qo‘lidan olinadi. Karta tanlash/surish tasodifiy yurish yubormasligi kerak; yakuniy yurish alohida server action orqali tasdiqlanadi. Aniq gesture, 3/6/12/18/24 karta va haqiqiy telefon hit-area/viewport tekshiruvi implementatsiya bosqichida; PNG bunga test dalili emas.

Chat, mikrofon on/off va ovoz tugmalari hamda asosiy amal karta bilan yopilmaydi. Faqat Bura/Durakning amaldagi eski LANDSCAPE GAMEPLAY stoli saqlanadi; bu yangi entry menyulariga yoki boshqa o‘yinlarga taqiq emas. [Chat/keyboard qabul shartlari](ORIENTATION_AND_KEYBOARD.md) hali haqiqiy qurilmada bajarilmagan.

Amaldagi iqtisod, virtual balans va o‘yin qoidalari rasterdagi namunaviy qiymatlar asosida o‘chirib/o‘zgartirilmaydi. Yangi Billiard/Chess va boshqa rasmlar ularning backend/matchmakingi KartaXonaga ulanganini bildirmaydi.
