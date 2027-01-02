# Ega va admin boshqaruvi

## Ega

`MAFIA_OWNER_IDS=123456789,987654321` kabi server konfiguratsiyasi orqali belgilanadi. Soxta misoldagi raqamlarni o‘z Telegram IDingiz bilan almashtiring. Brauzer, profil PATCH yoki admin qo‘shish formasi egani belgilay olmaydi. Ega har bir mavjud panel funksiyasiga kira oladi va admin tayinlaydi. Ega IDlari oddiy paneldan bloklanmaydi yoki ruxsati olib qo‘yilmaydi; bu tasodifiy lockoutdan saqlaydi.

## Admin ruxsatlari

| Kod | Imkoniyat |
|---|---|
| overview.read | Umumiy raqamlar |
| users.read | Foydalanuvchilarni izlash va ko‘rish |
| users.manage | Bloklash va blokni ochish |
| economy.manage | Balans/inventar qo‘shish yoki olish, VIP holati |
| rooms.read | Xonalar metama’lumotlari |
| rooms.manage | Bitta o‘yinchini chiqarish, xonani bekor qilish |
| settings.manage | Yangi xonalar taymeri, qabul, AFK, ovoz va rolni ko‘rsatish |
| shop.manage | Mahsulot narxi va savdo holati |
| payments.read | Stars buyurtmalari ro‘yxati |
| audit.read | Boshqaruv tarixi |
| social.manage | Liga/oila/juftlik limitlari, narxlari va mukofotlari |
| league.read | Mavsumlar va natijalar |
| league.manage | Mavsumni yakunlab yangisini boshlash |
| families.manage | Oila nomi, a’zo chiqarish, oilani yopish |
| couples.read | Juftliklar ro‘yxati |
| couples.manage | Juftlikni tugatish |
| bunker.manage | Bunker taymerlari va versiyali katalog |
| groups.manage | Guruh holati, sozlama, premium muddati |
| subscriptions.manage | Majburiy obuna kanallari va cache revision |
| broadcast.manage | Xabar tarqatish qoralamasi, boshlash, pauza va bekor qilish |

Har biri mustaqil. Masalan economy.manage adminiga barcha profillar ro‘yxatini ko‘rish avtomatik berilmaydi; alohida hisob boshqaruv formasi bor. Admin boshqa adminni tayinlay olmaydi. Bu faqat egaga tegishli.

`GET /api/v1/admin/{section}`: overview/users/moderation/economy/rooms/room_controls/settings/shop/payments/audit/administrators. Barchasi haqiqiy Telegram Bearer sessiyasi va tegishli ruxsat talab qiladi.

`POST /api/v1/admin`: `Idempotency-Key` va `{reason, mutation}`. Qo‘llanadigan mutationlar: set_admin, set_user_active, adjust_wallet, adjust_inventory, set_vip, cancel_room, remove_from_room, set_room_settings, set_product, set_social_settings, end_couple, rename_family, remove_family_member, close_family, start_season, set_bunker_settings, cancel_trade, set_group, set_required_channel, create_broadcast, start_broadcast, pause_broadcast, cancel_broadcast. Reason kamida 5 belgi. Noma’lum maydon yoki ruxsat nomi qabul qilinmaydi.

Har bir muvaffaqiyatli o‘zgarish actor/sabab/payload bilan auditga tranzaksiyada yoziladi. Qayta yuborilgan bir xil kalit ayni amalni yana bajarmaydi. Boshqa payload bilan o‘sha kalit conflict beradi. Hisobni bloklash sessiyalarini bekor qiladi; keyingi kirishda yangi tekshiruv talab qilinadi. Faol o‘yinchi oldin xonadan chiqariladi, qolganlar partiyasini bekor qilish shart emas.

Xona sozlamalari yangi yaratiladigan xonalarga qo‘llanadi. Boshlangan partiyalar taymeri o‘zgarmaydi. Do‘kon narxi server quote’dan olinadi; Mini App eski narxni tasdiqlasa xarid rad qilinadi, boshqa narxda avtomatik pul olinmaydi.

Bu panel hozir yozilgan modullarni boshqaradi. Bunker, liga/oilalar, juftliklar, Savdogar va guruh sozlamalari uchun boshqaruv bor. Majburiy obuna subscriptions.manage bilan boshqariladi; faollashtirish revisionni o‘zgartiradi va eski a’zolik cache yangi tekshiruvni chetlab o‘ta olmaydi. Broadcast broadcast.manage bilan draft → queued → draining → sent; pauza/bekor qilish, /stop orqali opt-out va 429 retry_after ikkala navbatga umumiy. Premium guruh xaridi 10 olmos/30 kun, takroriy kalit faqat bir marta yechadi. Ovoz transporti/mute va Stars refund reservation/navbat boshqaruvi yozilgan va lokal sinovdan o‘tgan; haqiqiy qurilma/to‘lov va operator reconciliation QA alohida qoladi.


Bunker katalogi: `revision`, `source_note`, `scenarios`, `professions`, `cards`, `min_age`, `max_age`. Kasb: `code`, `name`, `task`, ixtiyoriy `ability`/`hint`. Karta guruhi: `code`, `label`, `values`. Ssenariy: `title`, `description`, ixtiyoriy `tasks` lug‘ati (`kasb_kodi: {title, hint}`). Bu bir kasbga turli ssenariyda turli vazifa beradi; butun vazifalar lug‘ati mijozga yuborilmaydi. Maxfiy vazifa ovozdan oldin ochilmaydi; alohida `hint` ko‘rsatiladi. Yo‘q katalog bilan Bunker yoqilmaydi. Xona o‘z katalog/taymer nusxasini saqlaydi.

Oddiy Telegram guruh adminining yozish huquqi har safar Bot API orqali tekshiriladi. Ro‘yxatdagi cached admin yozuvi yozish uchun ruxsat emas. Guruh admini global bot adminiga aylanmaydi. `/group`da botning o‘zi ham guruh admini ekanligi tekshiriladi. [Bot API](https://core.telegram.org/bots/api#getchatmember).


Qo‘shimcha nazoratlar: `features.manage` (21 modul switch), `voice.manage` (ovoz limiti/mute), `chat.manage` (slow mode/mute/delete), `payments.refund` (Stars refund reservation/so‘rov/holat). Jami 24 huquq. Tungi matn va audio umumiy admin ro‘yxatiga ochilmaydi. Stars refundning cheklovlari REFUNDS.md da.
