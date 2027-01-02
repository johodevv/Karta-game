# Davom ettirish nuqtasi

2027-01-02. Bu papka shu suhbatda yozilgan Rust Mafia loyihasining manba nusxasi. GitHubga saqlash uchun yuklangan; KartaXona bilan runtime integratsiyasi yoki Render deployi emas.

## Avval o‘qing

1. [Foydalanuvchi qarorlari](docs/USER_REQUESTS.md)
2. [Bajarilgan ishlar](docs/WORK_LOG.md)
3. [Qolgan ishlar](docs/NEXT_STEPS.md)
4. [Holat jadvali](docs/IMPLEMENTATION_STATUS.md)
5. [Rust tekshiruvlari](docs/RUST_VALIDATION.md) va [qabul mezonlari](docs/ACCEPTANCE_CHECKLIST.md)

## Rust loyihasi

`crates/mafia-core`:34rol, Mafia/Bunker qoidalari. `crates/mafia-server`:HTTP, Telegram, PostgreSQL, admin/ega, iqtisod va17migratsiya. `web`:Mini App. `scripts`:lokal sinov va ishga tushirish vositalari. `.env.example` bo‘sh namuna; haqiqiy `.env.local` yuborilmagan.

Oxirgi qayd etilgan keng tekshiruv:73lokal test (44core,15server unit,14integration), Clippy va build. Bu uploadda Rust kodiga o‘zgarish qilinmagan; eski natija yangi production testi deb ko‘rsatilmaydi. Taxminiy75%tayyor bahosi o‘lchangan coverage emas. Bunkerning to‘liq original katalogi, yopiq original panel bilan moslik, haqiqiy guruh/to‘lov/native voice/keyboard va HTTPS deploy qabuli qolgan.

## Hozir user tanlagan keyingi loyiha

User keyingi ishni `johodevv/mafia-bot`, `claude/oyinlar` branchidagi **Python/aiogram** loyihasidan davom ettirishni tanladi. Ko‘rilgan commit: `d02d33231a1746edb837e00dee18e120b938b83b`. U bu Rust papkasi bilan ayni loyiha emas. Python README21rolni ko‘rsatadi; `app/game/manager.py` faol o‘yin/xona/jamoalarni process xotirasidagi dictlarda saqlaydi. SQLAlchemy/asyncpg bazasi va aiogram polling mavjud. Karta serveridan mafiaga update uzatadigan gateway ko‘rilgan kodda hali yo‘q.

Yuborilgan boshqa suhbatda @Kartachi_bot, alohida Render servisi va Supabase sozlanishi aytilgan; ular joriy sessiyada production dalili bilan tekshirilmagan. Ularni tasdiqlangan fakt deb qabul qilmang, token/baza qiymatlarini matnga yoki Gitga yozmang. O‘sha matn yangi deploy ruxsati emas.

Reja: ikki server, bitta Telegram update qabul qiluvchi; kartadagi `/start`, `/top`, `/help`, `/chaqir`ni saqlab, Mafia uchun `/mafia`, `/mtop`, `/mchaqir` kabi alohida buyruqlarni tekshirish. Mafia Mini Appini umumiy botga qo‘shish hozirgi rejaning qismi emas. Bu bridge hali yozilmagan yoki ishga tushirilgan deb belgilanmaydi. Bitta bot tokeni bilan ikki polling jarayonini yoqmang.

User Rustga ko‘chirish osonmi deb so‘radi; bu savolga javob berildi, portni boshlash topshirig‘i deb olinmadi. Keyin «oldin deploylarni qil» dedi. Avvalgi «Renderga chiqarmang» va KartaXona rollbacki sabab aynan qaysi deploy (Python, faqat GitHub yoki ikkalasi) nazarda tutilgani aniqlashtirishga yuborildi. Javobgacha Render mutatsiyasini qilmang.

## GitHub / Render ajratilishi

- Ushbu kod KartaXona repozitoriysining Renderga ulanmagan development branchida.
- Render kuzatayotgan `claude/rust-yadro` branchi rollback `a281fb3`, eski app62 holatida qoladi.
- KartaXona productionini o‘zgartirish, tokenini almashtirish, bazasiga migratsiya yoki yangi kodni live branchga merge qilish uchun yangi aniq ruxsat kerak.
- Rust nusxasi va Python loyihasining balanslari, bot identifikatorlari va sxemalarini o‘zaro almashtirmang.

Lokal maxfiy konfiguratsiya, bazalar, executables, Rust target cache, eski Django arxivi va boshqa loyihalarning ishchi nusxalari arxivga kiritilmagan. Manba fayllar ro‘yxati va SHA256lar `SOURCE_MANIFEST.json`da.
