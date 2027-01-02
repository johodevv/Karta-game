# Lokal UI QA — 2027-01-02

## Maket tuzatishi va cheklangan release

Foydalanuvchi oddiy icon tilelarni rad etganidan so‘ng hub-complete-v2 va entry-v4ga mos qayta ishlangan UI yozildi. Built-in image_gen aktivlari `web/assets/hub/`da; mavjud karta yuzlari o‘zgarmagan. Hub oltin actions/sidebar/bottomnav va rasmli6kartadan iborat.4yangi o‘yin Tez kunda deb ko‘rinadi va disabled; faqat Bura/Durak ishlaydi. MULTIda yangi userga Bura/Durak legacy welcome picker chiqmaydi.

Chrome alohida QA identity bilan: toza kirishda faqat orientation so‘raldi, keyin6o‘yinlihub; Bura portrait va Durak landscape entry rasmi ko‘rildi; Bura Bot → setup2/3/4 oqimi tekshirildi;390px viewportda chetga chiqqan tugma va gorizontaloverflow yo‘q. QA o‘lcham override’lari qaytarildi. Keyingi screenshot olishdagi bitta timeout ilova xatosi deb tasniflanmadi. O‘sha ikki entry skrinshoti asosiy workspace docs/designs/kartaxona ichida saqlandi. Native Android/iPhone QA deb belgilanmaydi.

10/10Node test: oldingi6 + hub availability/disabled/sections, Bura/Durak entry contract, fresh hello regressiyasi va KXMulti modulini yuklamagan eski Yandex mijozining hand renderi. JavaScript syntax va Git whitespace o‘tdi. Rust backend/Docker/migratsiya/table.css/asl karta-fon fayllari Git diffda o‘zgarmagan. Render live commit40e55c6 bilan checkout asosi mos; live health/index200, app62. Bu preflight, hali app68productionda degani emas.

Muhit: faqat127.0.0.1/localhost:8098, avvalgi lokal Rust executable + yangi statik frontend; DEV_LOGIN va xotira banki. Haqiqiy Telegram/Neon/Render bilan tekshiruv emas. Checkout Rust buildi hali bajarilmagan.

| Ssenariy | Dalil va holat |
|---|---|
| Birinchi orientation | Alohida localhost originida tanlov chiqdi; Tik tanlandi; reload qayta so‘ramadi |
| Bura entry | Bot/Onlayn/Do‘st, Liga/Turnirlar/Do‘kon ko‘rindi; qayta game switch yoki capacity picker yo‘q |
| Bot creation | Faqat Bot bosilganda setup;2/3/4; Bura4uchun2×2; Durakda team yo‘q |
| Bura2×2 |4kishilik bot stoli ochildi; karta tanlandi, primary yurish tugmasi ko‘rindi va yurish serverga bordi |
| Durak4 |3raqibning hidden kartasi/count, private fan, original table assets, yangi Chat/Mic/Ovoz ko‘rindi |
| Onlayn | Avval bo‘sh stol ro‘yxati; faqat Stol ochishdan keyin capacity/stake/options |
| Do‘st | Create/code alohida ekran; xususiy Bura2×2 stoli ochildi |
| Existing code join | Ikkinchi synthetic user kod bilan kirdi, yangi setup chiqmasdan4kishilik2×2ga o‘tirdi |
| Chat | Lokal bot stolda matn kiritish/yuborish bajarildi; mikrofon ruxsati so‘ralmadi |
| Locale/settings | Ru → En, orientation sozlamada almashdi; reload Englishni saqladi |
|320×568 | DOMda gorizontal overflow yo‘q; qolgan scroll bor. Screenshot/compositor holati sabab to‘liq vizual qabul deb belgilanmadi |
| Eski landscape | `table.css` va barcha kartalar/fon assetlari Git diffda o‘zgarmagan. Barcha landscape holatlari real qurilmada hali solishtirilmagan |

Node regressiya:6/6passed. Syntax app/screen/multigame va Git whitespace tekshiruvi o‘tdi.1–36karta fan unit testi, portrait va landscape keyboard-resize hamda native Telegram lock/unlock API stublari bor. Bu emulyatsiya actual mobil keyboardni isbotlamaydi.

QA topgan va tuzatilgan nuqtalar: legacy hello avtomatik stol ochishi entryga o‘tkazildi; yangi CSS viewport bo‘yi; immutable asset keshi uchun app64/screen63/multigameCSS3 versiyalari; portrait primary chip bekitilmaydi; avatar count va penalty bir-birini bosmasligi uchun count yuqoriga ko‘chirildi; primary/me va ko‘tarilgan private karta oralig‘i ajratildi; chatga yopish tugmasi qo‘shildi. Oxirgi spacing/count o‘zgarishlari barcha mobil holatlarda qayta visual QA talab qiladi.

Qolgan:6pair/12markaziy va12–36private karta haqiqiy DOMdrag/select,320px va short-height portrait visual, landscape pixel regression; haqiqiy Android/iPhone keyboard/mic;4yangi o‘yin serveri va identity/recovery; staging/build/production qabul. Push, deploy, production restart yo‘q.
