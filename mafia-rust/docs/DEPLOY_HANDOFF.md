# Mafia joylash va tekshirish

Amaldagi yangi bot: @Davragame_bot. KartaXona bilan alohida token, servis va baza ishlatiladi. Bu fayl deploy bajarilganini bildirmaydi.

## Paket

`python scripts/package-source.py` maxfiy qiymatlarsiz `dist/mafia-rust-source.zip` yaratadi. Ichidagi manifest har bir fayl o‘lchami va SHA-256 qiymatini saqlaydi. `.env.local`, lokal bazalar, target/work, eski Django va KartaXona kataloglari paketga kirmaydi. QA proxy production paketga qo‘shilmaydi.

## Render

1. Faqat ushbu Rust loyiha manbasini alohida Git repoga joylang. `render.yaml` shu repo uchun Blueprint; auto deploy o‘chirilgan.
2. Alohida Mafia PostgreSQL/Neon bazasini kiriting. KartaXona ulanishini ishlatmang. Secretlar Render environment orqali beriladi; Gitga yozilmaydi.
3. Dastlab `MAFIA_BOT_ENABLED=false`, `MAFIA_PAYMENTS_ENABLED=false`. `MAFIA_RUN_MIGRATIONS=true`, rooms true, bind 0.0.0.0. `/health/ready` baza va migration 17ni tekshiradi.
4. HTTPS URL tayyor bo‘lgach `MAFIA_MINI_APP_URL`ni shu manzilga sozlang; Telegram Mini App domeni va haqiqiy initData orqali kirishni tekshiring.
5. Lokal Mafia pollerini to‘xtatib, keyin Renderdagi dedicated pollerni yoqing. Bitta botni ikki joyda parallel polling qilmang. KartaXona workeriga tegmang.
6. Yangi QA xonada guruh partiyasi, Mini App, qayta ulanish, obuna va ikki qurilmadagi mikrofonni tekshiring. Mikrofon faqat foydalanuvchi ruxsati bilan yoqiladi.
7. To‘lovlarni haqiqiy test muhiti, support va refund operatsion jarayoni tekshirilmaguncha yoqmang.

Render free service uyqusi va restartida snapshot PostgreSQLda qoladi, ammo faol HTTP/ovoz ulanishi uzilishi mumkin. Mutlaqo uzilishsiz xizmat sifatida bu muhit tasdiqlanmagan. Bepul servisning uyqu/restart cheklovlari [Render rasmiy hujjati](https://render.com/docs/free) bilan tekshirildi.

## Recovery

`scripts/test-recovery.ps1` faqat nomi qattiq cheklangan lokal fixture bazasini yangi `mafia_restore_*` bazasiga tiklaydi. U production URLni qabul qilmaydi. Dump va hisobot `work/recovery/`da, paketga kirmaydi. Production backup va restore alohida operator rejasi bilan bajariladi.

## Hali talab etiladigan dalillar

Docker Linux image qurilishi 8 GB hostda xotira bosimi sabab to‘xtatildi. Image to‘liq yig‘ilmagan, container smoke bajarilmagan; yetarli xotirali alohida muhitda `docker build -t davra-mafia:local-qa .` va `scripts/test-docker.ps1` kerak. Boshqa dasturlarni yopish yoki production servisda tajriba qilish bilan bu tekshiruv almashtirilmaydi.

Git manbasi va HTTPS deploy; haqiqiy Telegram guruh/initData/kanal/mikrofon/to‘lov QA ham qolgan. Original yopiq panel va to‘liq Bunker katalogi olinmagan. Shu sabab umumiy loyiha 100% mos/tayyor deb belgilanmagan; aniq ro‘yxat NEXT_STEPS.md da.
