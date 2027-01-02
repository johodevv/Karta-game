# Stars qaytarish oqimi

Bu oqim faqat yangi Mafia botiga tegishli. Haqiqiy to‘lov va refund tarmoq sinovi bajarilmagan; `MAFIA_PAYMENTS_ENABLED=false` saqlangan.

Ega yoki `payments.refund` huquqli admin buyurtma IDsi va sabab bilan so‘rov yaratadi. Server xaridning haqiqiy `paid` holati, charge IDsi, xaridor balansi va faol partiyasi yo‘qligini tekshiradi. Berilgan SC yoki olmos to‘liq zaxiraga olinadi; yetarli balans bo‘lmasa tranzaksiya bekor bo‘ladi. Bir buyurtmaga faqat bitta refund yozuvi bor.

To‘lovlar yoqilgan dedicated worker `refundStarPayment`ni chaqiradi. Faqat `true` natija yoki mos ishonchli `refunded_payment` xabari buyurtmani `refunded` qiladi. Valyuta ikkinchi marta ayirilmaydi. API xatosi yoki noaniq uzilish `needs_review`ga olib keladi: avtomatik qayta urinish ham, valyutani bo‘shatish ham bajarilmaydi. Sending holatida worker uzilib qolsa besh daqiqadan so‘ng qo‘lda tekshirish belgilanadi.

Muhim cheklov: paneldan tashqarida qaytarilgan, oldindan zaxiralanmagan to‘lov avtomatik hisob-kitob qilinmaydi. Cheklangan receipt support tekshiruvi uchun yoziladi. Bunday holat va `needs_review`ni Telegram to‘lov dalili bilan operator tekshirishi kerak; to‘lovni yoqishdan oldin shu operatsion jarayon va haqiqiy test muhiti yakunlanishi lozim. Panelga «tasdiqlandi» deb dalilsiz belgilash imkoniyati qo‘shilmagan.

Lokal PostgreSQL tekshiruvi: ruxsat, faol partiya, sarflangan grant, takroriy so‘rov, noto‘g‘ri charge, parallel confirm, bir martalik reservation va o‘chirilgan worker. Haqiqiy Stars sarflanmagan, haqiqiy refund yuborilmagan.


API maydonlari [Telegram Bot API: refundStarPayment](https://core.telegram.org/bots/api#refundstarpayment) va [RefundedPayment](https://core.telegram.org/bots/api#refundedpayment) rasmiy hujjatlari bilan qayta tekshirildi.
