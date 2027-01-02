# Orientation va chat-klaviatura talabi

## Scope

Bura va Durakning hozir ishlab turgan, yangilanish berilmagan LANDSCAPE o‘yin stoli saqlanadi. Bu cheklov Shaxmat/Shashka/Billiard/Mafia yoki umumiy kirish menyusining yangi dizaynini bekor qilmaydi. Bura/Durak PORTRAIT stol va barcha o‘yinlarga kirish ekranlari maketlari davom etadi.

## Chat ochilganda

- User yotiq o‘ynayotganda chat inputiga kirish o‘yin yoki yozish oynasini kutilmaganda tikka aylantirmasin.
- Klaviatura resize hodisasi saqlangan tik/yotiq tanlovini almashtirmasin. Dizayn yo‘nalishi chatga fokus bo‘ldi yoki viewport bo‘yi qisqardi degan sabab bilan qayta tanlanmaydi.
- Input, yuborish/yopish tugmalari klaviaturadan yuqorida ko‘rinadi; klaviatura yopilgach oldingi o‘yin joylashuvi qaytadi. Partiya, qo‘l, xabar drafti va navbat yo‘qolmaydi, sahifa reload qilinmaydi.
- Native klaviatura va game viewport bir xil haqiqiy ekran yo‘nalishida ishlashi kerak. Faqat CSS rotate bilan o‘yinni yotiq ko‘rsatish native klaviatura ham shu yo‘nalishda ochilganini isbotlamaydi.

## Tekshirilgan platforma imkoniyati

[Telegram rasmiy hujjati](https://core.telegram.org/bots/webapps) bo‘yicha Bot API 8.0+ `lockOrientation()` Mini Appni uning JORIY portrait yoki landscape holatida qulflaydi; u istalgan yo‘nalishni parametr bilan majburlash yoki alohida native keyboard orientation API si emas. `isVersionAtLeast`, `isOrientationLocked`, `viewportChanged`, `viewportStableHeight`, safe area hodisalari/qiymatlari capability va joylashuv tekshiruviga tegishli. Bu imkoniyatlar keyboard xatosi barcha telefonlarda allaqachon tuzatilgan degani emas.

## Qabul sinovi — hali bajarilmagan

Haqiqiy Android va iPhone Telegramida: yotiq holatda chat ochish/yozish/yuborish/yopish, uzoq matn, bir necha ochib-yopish, qayta ulanish, orientation tanlovini sozlamada almashtirish va eski/qo‘llanmaydigan client capability holati. Real keyboard holati bilan tekshirilmaguncha muammo tuzatildi deb belgilanmaydi. Hozir faqat dizayn/requirement; KartaXona kodi va ishlab turgan serveri o‘zgarmadi.
