# KartaXona chat integratsiyasi

User tanlovi: mavjud Python/aiogram Mafia ishlatiladi; Rustga port emas. Mini App @Kartaxona_botga qo‘shilmaydi. Karta o‘z Rust/Neon serverida, Mafia o‘z Python/Supabase serverida qoladi. User ilk rollout vaqtida faol Mafia partiyasi yo‘qligini tasdiqladi va serverga joylashni buyurdi.

## Transport va buyruqlar

KartaXona yagona Telegram webhook qabul qiluvchisi. `/game` Mafia/Bura/Durak tanlovini beradi. `/mafia` private chatda Mafia, guruhda ro‘yxat ochadi. `/mstart`, `/mstop`, `/msettings`, `/mextend`, `/mleave`, `/mchaqir`, `/mprofile`, `/mshop`, `/mbonus`, `/mtop`, `/mroles`, `/mrules`, `/mlearn`, `/mparty`, `/mclan`, `/madmin`, `/mgive`, `/mban`, `/munban`, `/mcancel` mavjud handlerlarga yo‘naltiriladi. Karta `/start`, `/top`, `/help`, `/oyna` buyruqlari saqlanadi.

Python `KARTAXONA_GATEWAY_URL` va `MAFIA_BRIDGE_SECRET` orqali `/bridge/updates`ni ochadi. Karta `MAFIA_BRIDGE_URL` bilan uni chaqiradi. Bir xil secret kamida32belgi; faqat env/secret storage. Bot tokeni Python gatewayga ko‘chirilmaydi: outgoing Telegram metodlari Karta authenticated proxy orqali yuboriladi. API lifecycle metodlari taqiqlangan, mavjud Karta Mini App menu saqlanadi. Pythonning o‘z BOT_TOKEN pollingi o‘zgarmaydi; shared bot uchun ikkinchi poller yo‘q.

Callbacklar `mf:`, deep linklar `mf_`, Stars payloadlar `mf:` namespace bilan ajratiladi. Mafia ReplyKeyboard InlineKeyboardga aylantiriladi; web_app tugmalari olib tashlanadi. Har bot uchun Manager va FSM alohida, kanal tekshiruvi cachei bot IDga bog‘liq. Supabase profillari mavjud umumiy Mafia hisoblari bo‘lib qoladi; Karta balansiga tegilmaydi.

## Qayta kelish va cheklovlar

`kartaxona_mafia_inbox` bot_id/update_id qayta ishlanishini tekshiradi; PostgreSQL transaction advisory lock duplicate requestlarni ketma-ketlaydi. `mafia_payment_receipts` charge ID va balans yangilanishini bitta transactionda saqlaydi; XTR/paket/summa tekshiriladi. Yangi ikkita jadval, mavjud hisoblarni o‘chirish/migratsiya qilish yo‘q.

Tashqi Telegram yuborish bilan DB commit o‘rtasida jarayon qulab qolsa oddiy xabar takror chiqishi mumkin; exactly-once tashqi side effect da’vosi yo‘q. Stars balans idempotent. Plain text faqat faol Mafia game yoki FSM bo‘lsa ishlanadi; passiv transport xatosi Karta ishlashini kutdirmaydi. Faol Mafia partiyalar hali RAMda, servis restartidan keyin saqlanmaydi. Bu mavjud engine cheklovi, Supabase profil saqlanishi bilan aralashtirilmaydi.

## Lokal dalil

`python -m unittest discover -s tests -v`:5test,32fake Bot API HTTP chaqiruvi; haqiqiy aiogram handlerlari, profile/shop/roles, tutorial, admin kanal FSM,4kishilik ro‘yxat, namespacing, duplicate update, duplicate payment, Mini App tugmasi yo‘qligi. SQLite va alohida localhost PostgreSQL fixtureda o‘tdi. Test real Telegram yoki haqiqiy pul sarflamaydi.

PostgreSQL test faqat `MAFIA_BRIDGE_TEST_POSTGRES=postgresql+asyncpg://kx_test@127.0.0.1:55439/py_mafia_bridge_20270102` qiymatini qabul qiladi va faqat shu test bazasidagi test jadvallarini yangidan yaratadi. Production URLini bermang.

## Release

Kod va lokal testlar tayyor; production status va haqiqiy Telegram qabuli keyingi WORK_LOG yozuvida alohida qayd etiladi. Pythonni env bilan deploy qilish, so‘ng Karta envlarini deploysiz saqlab live branchga push qilish kerak. Karta autoDeploy yoqilgan; bir push ortidan ikkinchi manual deployni boshlamang. Python autoDeploy off; env update deploy=true bittagina deployni boshlaydi.
