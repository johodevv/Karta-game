"""Bundle user screenshots and observed Mafia UI into one offline HTML file.

This is a reference record, not the rules implementation. No network requests.
"""
import base64
import hashlib
import html
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "docs" / "mafia-reference"

# Descriptions are concise readings of the visible shop, not inferred full rules.
# Shop categories differ from the Telegram roles overview for three roles.
ROWS = [
    ("mafia", "Mafia", "mafia", "mafia", 5, 2, "Har kecha bir kishiga hujum qiladi."),
    ("don", "Don", "mafia", "mafia", 7, 5, "Mafia boshlig‘i; oxirgi qaror uniki, komissarni qidiradi."),
    ("journalist", "Jurnalist", "mafia", "mafia", 15, 2, "Suhbatdoshiga kelgan odamlar va ularning rollarini biladi."),
    ("lawyer", "Advokat", "mafia", "mafia", 18, 3, "Mafiani tekshiruvdan yashiradi va hukmdan himoya qiladi."),
    ("hired_killer", "Yollanma qotil", "mafia", "mafia", 27, 5, "Qutqarib bo‘lmaydigan hujum; do‘kon matnida tunda o‘lmasligi yozilgan."),
    ("conspirator", "Fitnachi", "mafia", "mafia", 34, 2, "Nishonni komissar tekshiruvida Mafia qilib ko‘rsatadi."),
    ("commissioner", "Komissar", "civilian", "civilian", 5, 5, "Tekshiradi yoki otadi."),
    ("doctor", "Doktor", "civilian", "civilian", 5, 4, "Bir kishini hujumdan asraydi."),
    ("lucky", "Omadli", "civilian", "civilian", 6, 3, "Ikki jon: birinchi hujumdan omon qoladi."),
    ("wanderer", "Kezuvchi", "civilian", "civilian", 9, 3, "Tanlangan odamning tungi harakatini bloklaydi."),
    ("sergeant", "Serjant", "civilian", "civilian", 11, 1, "Komissar o‘lsa yoki AFK bo‘lsa uning o‘rnini oladi."),
    ("kamikaze", "Kamikadze", "civilian", "civilian", 12, 3, "O‘lganda uni o‘ldirgan odamni ham olib ketadi."),
    ("president", "Rais", "civilian", "neutral", 12, 3, "Har tun tanlagan odamiga tasodifiy coin yoki olmos sovg‘asi beradi."),
    ("mayor", "Hokim", "civilian", "civilian", 13, 3, "Ovozi ikki ovoz sifatida sanaladi."),
    ("guard", "Qo‘riqchi", "civilian", "civilian", 14, 2, "Himoya qilgan odamiga kelgan zarbani o‘ziga oladi."),
    ("observer", "Daydi", "civilian", "civilian", 16, 1, "Kim kimning oldiga borganini ko‘radi."),
    ("messenger", "Xabarchi", "civilian", "civilian", 19, 3, "Nishonni kuzatadi; Mafia chiqsa shaharga oshkor qiladi."),
    ("diplomat", "Diplomat", "civilian", "civilian", 29, 4, "Bir odamni, jumladan o‘zini himoya qiladi."),
    ("avenger", "Qasoskor", "civilian", "civilian", 33, 3, "Ixtiyoriy otadi; begunohni otsa o‘zi halok bo‘ladi."),
    ("civilian", "Aholi", "civilian", "civilian", None, None, "Muhokama va ovoz bilan mafiani topadi; oddiy taqsimotda beriladi."),
    ("suicide", "Suitsid", "neutral", "neutral", 8, 1, "Ovoz berishda osilsa shaxsiy g‘alaba qiladi."),
    ("killer", "Qotil", "neutral", "neutral", 10, 4, "Yolg‘iz o‘ldiradi va yakka g‘alaba qiladi."),
    ("miner", "Konchi", "neutral", "neutral", 20, 2, "G‘orni tanlaydi yoki tunni o‘tkazadi."),
    ("seducer", "Vasvasachi", "neutral", "neutral", 21, 4, "Har kecha bir nishon tanlaydi; uch nishon tirik bo‘lsa keyingi kecha ular bilan halok bo‘lib yutish sharti ko‘rsatilgan. Qotilga ta’sir qilmaydi."),
    ("mirror", "Ko‘zgu", "neutral", "neutral", 22, 4, "Tungi hujumni hujumchiga qaytaradi."),
    ("santa", "Qorbobo", "neutral", "neutral", 23, 3, "Bir odamga yashirin sovg‘a beradi."),
    ("grinch", "Grinch", "neutral", "neutral", 24, 3, "Bir odamning sovg‘asini o‘g‘irlaydi."),
    ("werewolf", "Bo‘ri odam", "neutral", "civilian", 26, 3, "Mafia hujum qilsa mafiaga, komissar otsa aholiga o‘tadi; Qotil o‘ldirsa halok bo‘ladi. O‘tgan tomoni bilan yutadi."),
    ("arsonist", "O‘t qo‘yuvchi", "neutral", "neutral", 28, 4, "Uch kishini yoqsa g‘alaba qiladi."),
    ("merchant", "Savdogar", "neutral", "neutral", 30, 1, "Muvaffaqiyatli savdo uchun +5 SC; o‘yin oxirida tirik bo‘lsa g‘olib."),
    ("magician", "Sehrgar", "neutral", "neutral", 31, 4, "Sehr bilan hujumdan omon qoladi va qasos oladi."),
    ("fraudster", "Firibgar", "neutral", "neutral", 32, 2, "Ovoz berishda boshqa nom chiqadi."),
    ("executioner", "Jallot", "neutral", "neutral", 35, 2, "Yashirin nishon bilan bog‘liq shaxsiy g‘alaba. Do‘konning avtomatik tarjimasi buzilgan; to‘liq shart qayta tekshirilishi kerak."),
    ("hacker", "Hakker", "neutral", "neutral", None, None, "Mafia nishoni yoki rolni bilish, tungi harakat/ovozni cheklash, tizimni 50 SC jarima bilan qulflash ko‘rsatilgan. O‘yin davomida ochiladi."),
]

NOTES = """
## Hujjat maqsadi va tekshiruv chegarasi
Bu fayl foydalanuvchi ko‘rsatgan SALES TRUE MAFIA / MafZone botining referensi.
Yakuniy talab: nom va logotipdan tashqari menyu, joylashuv, rollar, qoidalar, narx va funksiyalar mos bo‘lishi kerak.
2026-12-31 sessiyasida bot va Mini App ochilib ma’lumotlar o‘qildi. Rasmlar avval saqlangan ko‘rinishlar; ayrim matnlar brauzerda avtomatik inglizchaga tarjima qilingan.
Bu hujjat to‘liq ishlaydigan dastur yoki to‘liq tasdiqlangan ichki engine qoidalari emas. Faol partiya, pul sarflash, guruh admin sozlamalari va yopiq funksiyalar bajarib tekshirilmagan. Keyinchalik to‘ldirilishi zarur joylar quyida ochiq qayd qilingan.

## Bot bosh menyusi va joylashuvi
Yuqorida: ism, Telegram ID, Sales Coin, olmos, o‘yin/g‘alaba soni, VIP holati va tez boshlash yo‘riqnomasi.
1-qator to‘liq kenglik: 🌐 Shaxsiy kabinet.
2-qator to‘liq kenglik: Sales Coin · O‘tkazma.
3-qator: Profilim | Do‘kon.
4-qator: Yutuqlarim | Taklif qilish.
5-qator to‘liq kenglik: Guruhga qo‘shish.
6-qator: Rollar | Bunker.
7-qator: Qo‘llanma | Ismni sozlash.
8-qator to‘liq kenglik: Til / Language.
Pastdagi Telegram bot menyusi tugmasi: Kabinet. Inline tugmalar binafsha rangda.
Tez boshlash: botni guruhga qo‘shish va admin berish; /game; qatnashchilar yig‘ilgach /start_game.

## Botdagi umumiy qoidalar
Shahar aholisi yashirin mafiani topadi; mafia tunda aholini yo‘q qiladi.
Qabul: umumiy qo‘llanmada vaqt chegarasi yo‘q, admin tayyor bo‘lganda /start_game bilan boshlashi yozilgan.
Tun: Mafia, Doktor, Komissar va boshqa maxsus rollar o‘z harakatlarini bajaradi.
Muhokama: tirik o‘yinchilar guruhda muhokama qiladi.
Ovoz berish: shubhali o‘yinchi ovoz bilan chiqariladi. Har bir bosqich bot tomonidan boshqariladi.
Aniq taymer, teng ovoz, bir vaqtdagi hujumlar ustuvorligi va barcha rollarning to‘liq g‘alaba shartlari bu qisqa qo‘llanmada berilmagan.

## Admin va umumiy buyruqlar
/startjuftlik — juftliklar uchun ro‘yxat; qayta yuborish bilan boshlash.
/stopjuftlik — juftliklar o‘yinini to‘xtatish.
/start_bunker — Bunker qabulini ochish; /bunker_rules — qoidalar.
/max_bunker 10 — 10 joy; to‘lsa boshlanadi.
/start_game — admin qo‘llanmasida yangi o‘yin qabulini ochish deb yozilgan; umumiy qo‘llanmada boshlash deb yozilgan. Qarama-qarshilikni amalda tekshirish kerak.
/stop_game — faol o‘yinni to‘xtatish.
/players — tirik o‘yinchilar va rollarni ko‘rish deb yozilgan; maxfiylik siyosatini amalda aniqlash kerak.
/extend — faqat rejalashtirilgan o‘yinlarda +60 soniya.
/settings — taymerlar, rollar va rol ko‘rsatish siyosati.
/allow_users — oddiy foydalanuvchilarga boshlashga ruxsat.
/decline_users — faqat admin boshlaydigan rejim.
/profile — statistika va SC; /top — guruh reytingi; /globaltop — umumiy reyting.
/buysc — Telegram Stars orqali SC xaridi; /bonus — kunlik bonus.
/nextgame — yangi o‘yin ochilganda xabar; /leave — jarima bilan chiqish.
Bot qo‘llanmasida xabar o‘chirish va foydalanuvchilarni cheklash huquqlari so‘ralgan.

## Bot do‘koni va iqtisod
Bot rasmi: g‘alaba +10 SC, qatnashish +2 SC, /bonus +120 SC, do‘st taklifi +25 SC.
Himoya 100 SC; soxta hujjat 150 SC; statistikani tiklash 500 SC.
Olmos paketlari: 5→35 Stars; 10→70 Stars; 30→210 Stars; 100→700 Stars.
Mini App SC paketlari: 600→7 Stars; 3000→35; 6000→70; 18000→210; 60000→700.
Olmosdan SCga: 1→600; 2→1200; 3→1800; 4→2400; 18→10800; 30→18000.
SCdan olmosga: 700→1; 1400→2; 2100→3; 2800→4; 12600→18; 21000→30.
Premium guruh: 10 olmos / 30 kun; o‘yinda 2× SC; qo‘shimcha e’tibor/yangi imkoniyatlar. /group orqali guruhdan xarid qilish ko‘rsatilgan.
Mini App VIP sovg‘asi: 1 hafta 7 olmos; 1 oy 30 olmos; kanal/doimiy VIP 300 olmos. Xaridorning o‘z VIP kunlari saqlanishi yozilgan.
O‘tkazma: SC, olmos, VIP yoki buyum turi; qabul qiluvchi ID/@username; summa; yuborish tugmasi. Komissiya va limitlar tekshirilmagan.

## Himoya va inventar
Oddiy himoya — 1 hujumdan; soxta hujjat — tekshiruvda Aholi ko‘rinadi; statistikani tiklash — hisobni qayta boshlash.
Niqob — o‘limda rol yashirin; miltiq — kunduzi bir marta /shoot; ovoz himoyasi — osilishdan bir marta.
Qotildan himoya; Kezuvchidan blok himoyasi; Grinchdan sovg‘a himoyasi; Konchining o‘lim g‘oridan dubulg‘a.
Mini Appda oxirgi yetti mahsulotda 1,1,1,2,2,1,1 narxlari ko‘rindi; valyuta ayrim brauzer snapshotida yo‘q. Rasmdan/tugmadan qayta tasdiqlamasdan valyuta deb taxmin qilinmasin.
Profil inventarida buyum turlari va har birining soni kartalarda joylashgan.

## Mini App dizayni va navigatsiya
Asosiy uslub: to‘q qora/bordo fon, bordo panellar, oltin rang sarlavha va aksentlar; yumaloq kartalar, ingichka chegaralar. Pastda besh tugmali navigatsiya: Profil, Do‘kon, Jonli, Reyting, Guruhlar. Markaziy Jonli tugmasi qizil aksentli. Jonli Bunker yashil aksent bilan ajraladi.
Profil tartibi: Jonli Mafia/Bunker banneri → mavsum ligasi → Oilalar/Taklif/Kartam → profil va ikki balans → daraja/XP → juftlik → statistika → yutuqlar → tranzaksiyalar → inventar → boshqa o‘yinlar banneri → kunlik bonus → do‘st taklifi.
Do‘kon tartibi: sarlavha → Bunker do‘koni → Rollar accordion → Himoya → Almashtirish → Stars bilan SC → Stars bilan olmos → do‘stga yuborish → VIP sovg‘asi.
Rollar do‘konida Mafia / Aholi / Neytral tabaqalari, rol tavsifi, o‘yinchi soni va olmos narxi bor. Rol bir marta, navbat bilan va tarkibda joy bo‘lsa berilishi ko‘rsatilgan.
Reyting: Global TOP 50; Mafia/Bunker; g‘alaba, honor, SC, olmos bo‘yicha filtrlash; top 3 podium, qolganlari ro‘yxat.
Guruhlar: foydalanuvchi admin bo‘lgan guruhlar. Kuzatuv akkauntida guruh topilmadi; guruh sozlamalarining ichki ekranlari ko‘rilmadi.

## Mini App profil va yutuqlar
Daraja, XP progress, g‘alabalar, partiyalar, foiz, ball, yutuqlar 0/13 va takliflar soni.
13 yutuq: birinchi g‘alaba; 10 g‘alaba; 50 g‘alaba; 10 partiya; 50 partiya; 100 partiya; 3 ketma-ket g‘alaba; 5 ketma-ket g‘alaba; 20 marta Mafia; 20 marta Doktor; 20 marta Komissar; 500 SC; 5 do‘st taklifi.
Kunlik bonusda 120 SC ko‘rindi; bonus olinmadi.
Juftlik: /juftlik; Juft topish / Mening juftim / Taqdir / Juftliklar katalogi. Avvalgi rasmda kunlik 3 bepul urinish va keyingisi 1 olmos ko‘rsatilgan. Ichki moslashtirish va to‘lov bajarilmagan.
Profil bannerida shaxmat va bilyard reklama/havolalari bor; bular Mafia bot engine’i ichida tayyor o‘yin ekaniga dalil emas.

## Jonli Mafia va Bunker
Mafia 5–25 o‘yinchi; Bunker 4–25. Joylar select, standart 10; Ochiq tugmasi, Xona yaratish, kod bilan Kirish, ochiq xonalar, Yangilash, jonli partiyalar ro‘yxati.
Mafia: tun rol vazifasi; kunduz suhbat; yashirin ovoz.
Bunker: har tur bir karta ochish va vazifa uchun kerakli kartalarni saqlash.
Ovozli suhbat ixtiyoriy; ovoz berishda gaplashish mumkin; mafiada tunda mafia o‘zaro gaplashadi; uzilganda 60 soniyada qaytish.
Mukofot: kamida 2 daqiqa va kamida 4 odam tanlovi; faol va ulangan g‘olibga 10 SC hamda klassik Mafia uchun bir himoya buyumi. Ikkala jonli o‘yin bo‘yicha kuniga jami 3 marta. VIP ramka/bezakli sovg‘alar.
Bunker do‘koni: Qur’a qalqoni 40 SC; Muhim karta 70 SC; Ovoz qalqoni 100 SC.
Eng arzon mos himoya avtomatik ishlaydi; bir o‘yinchiga bir o‘yinda bir marta; xonaga har tur bir marta; boshqalar qayta ovoz beradi; ishlatilmagan buyum saqlanadi.
Faol xona yoki partiya ochilmagan; ovoz/video ruxsatlari berilmagan.

## Liga mavsum oilalar haftalik taklif bezaklar
Liga oynasi: Mavsum / Oilalar / Haftalik / Guruhlar / Taklif / Bezaklar.
Mavsum 30 kun. Vazifalar: 3 partiya→10 SC; 5 partiya→15 SC; 10 g‘alaba→35 SC; 15 turli kun→1 kun VIP. Sovrinni muddat tugashidan oldin olish.
Guruhdagi Mafia va Bunker hisoblanadi; jonli o‘yinda vaqt/faollik/tanlov shartlari bor.
Oila: nom bilan yaratish, nom/raqam bilan qidirish, kirish; 30 a’zogacha. Har g‘alaba oilaga 1 ball; eski ball eski oilada qoladi.
Haftalik TOP 10: dushanba 00:00 Toshkentda yakun; 1-o‘rin150 SC, 2-o‘rin100, 3-o‘rin75, 4–10-o‘rin25. Tenglikda kamroq partiya, keyin ertaroq natija ustun. O‘tgan hafta elitasi ko‘rsatiladi.
Guruhlar jangi: guruhdagi Mafia g‘alabalari; tenglikda ko‘proq turli o‘yinchili guruh oldin; kamida 3 ishtirokchi.
Do‘stlar marafoni: taklif orqali kelgan do‘st liga startidan keyin 3 hisoblanadigan partiyani tugatishi kerak. Oddiy 25 SC saqlanadi. 3 faol do‘st→50 SC; 5→1 kun VIP; 10→100 SC va Oniks; 25→5 kun VIP va Feniks. Har bosqich bir marta.
Bezaklar: ramka, rangli nik, niqob, kirish ohangi; xonaga qayta kirganda ko‘rinadi. Oddiy, Sulton/VIP, Yoqut/VIP, Muz/VIP, Oniks/10do‘st, Feniks/25do‘st. Ohang yoqilmadi.

## Muhim tafovutlar va ochiq savollar
Telegram rollar ro‘yxatida Bo‘ri odam Aholi, Rais Neytral; Mini App do‘konida aksincha. Buni ichki g‘alaba jamoasi bilan avtomatik tenglashtirma.
Qabul/boshlash buyruqlari matnlari bir xil emas; amaldagi holat mashinasini test guruhda tekshirish kerak.
Do‘kondagi minimal o‘yinchi soni to‘liq avtomatik rol taqsimoti jadvali emas.
Barcha 34 rolning batafsil original kartasi o‘qilib role_cards.json va ushbu to‘plam ilovasiga saqlandi. Jallot va Hakker qoidalari kartadan aniqlashtirildi. Qisqa do‘kon tavsiflari tarixiy kuzatuv sifatida saqlangan; Omadli, Kamikadze va Qo‘riqchi bo‘yicha ular batafsil kartadan farq qiladi. Mexanika uchun ilovadagi to‘liq karta faktlari ustun.
34 rolning bloklash/himoya/aks ettirish/aylanish/qasos bir vaqtda kelgandagi ustuvorligi, AFK va teng ovoz holatlari aniqlanmagan.
Bunker kartalari, halokatlar, vazifalar katalogi; juftlik to‘liq mexanikasi; VIP va admin ichki sozlamalari; tranzaksiya chegaralari hali to‘liq tekshirilmagan.
docs/TZ.md — dastlabki taklif. Undagi 4 rol, 6–20 limit, taymerlar va mukofotlarni kuzatilgan referens faktlari deb ishlatma.

## Bizning implementatsiya qarorlari
Oxirgi foydalanuvchi talabi: Mafia bot ham Rust’da yoziladi. Django prototipi o‘chirilmaydi.
KartaXona production serveri va bazasi o‘zgartirilmaydi. Rust Mafia alohida katalog va alohida test muhitida quriladi.
Nom/logo keyin belgilanadi. Mazkur botning nom/logo rasmlari bu hujjatda faqat referens sifatida saqlangan.
"""

def main():
    OUT.mkdir(parents=True, exist_ok=True)
    roles = [dict(zip(("code", "name", "shop_category", "telegram_category", "minimum_players", "price_diamonds", "observed_summary"), row), mechanics_verified=False) for row in ROWS]
    card_path = OUT / "role_cards.json"
    cards = json.loads(card_path.read_text(encoding="utf-8")) if card_path.exists() else {"cards": {}}
    for role in roles:
        role["card_verified"] = role["code"] in cards["cards"]
        role["card_text"] = cards["cards"].get(role["code"], "")
    assert len(roles) == 34 and len({r["code"] for r in roles}) == 34
    data = {"source": "SALES TRUE MAFIA / MafZone", "observed_date": "2026-12-31", "description_scope": "visible UI summaries and all 34 detailed cards; live interaction precedence unverified", "roles": roles}
    (OUT / "catalog.json").write_text(json.dumps(data, ensure_ascii=False, indent=2), encoding="utf-8")
    bunker_path = OUT / "bunker_observations.json"
    bunker = json.loads(bunker_path.read_text(encoding="utf-8")) if bunker_path.exists() else None
    extra = "\n\n## Bunker faol partiya kuzatuvi\n\n" + json.dumps(bunker, ensure_ascii=False, indent=2) if bunker else ""
    (OUT / "NOTES.md").write_text("# Mafia bot referens qaydlari\n" + NOTES + extra, encoding="utf-8")
    parts = ['<!doctype html><html lang="uz"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Mafia bot to‘plami</title><style>body{margin:0;background:#17131a;color:#eee;font:16px/1.65 system-ui}main{max-width:1150px;margin:auto;padding:32px}h1,h2{color:#f2c680}h2{margin-top:42px}p{white-space:pre-wrap}table{width:100%;border-collapse:collapse;font-size:14px}td,th{border:1px solid #55454d;padding:10px;text-align:left;vertical-align:top}figure{margin:24px 0;padding:20px;background:#251c26;border-radius:14px}img{max-width:100%;height:auto;display:block;margin:auto}figcaption{margin-top:12px;color:#e5c58f}a{color:#f2c680}.notice{border-left:4px solid #f2c680;padding:16px;background:#251c26}@media print{body{background:white;color:black}h1,h2{color:black}figure{break-inside:avoid}td,th{border-color:#aaa}img{max-height:900px}}</style></head><body><main><h1>Mafia bot materiallari to‘plami</h1><p class="notice">Rasmlar shu fayl ichiga joylangan. Internet va boshqa papkalar talab qilinmaydi. Ma’lumotlar referens uchun; ichki mexanikasi tasdiqlanmagan joylar alohida qayd qilingan.</p><nav><a href="#notes">Qaydlar va qoidalar</a> · <a href="#roles">34 rol</a> · <a href="#images">Barcha rasmlar</a></nav><section id="notes">']
    for section in NOTES.strip().split("\n\n"):
        if section.startswith("## "):
            heading, _, body = section.partition("\n")
            parts.append(f"<h2>{html.escape(heading[3:])}</h2><p>{html.escape(body)}</p>")
        else:
            parts.append(f"<p>{html.escape(section)}</p>")
    parts.append('</section><section id="roles"><h2>34 rol katalogi</h2><p>Minimal son va narx — kuzatilgan Mini App do‘koni. Jamoa ustuni Telegram ro‘yxatidan. Bular to‘liq engine spetsifikatsiyasi emas.</p><table><thead><tr><th>Rol</th><th>Telegram jamoasi</th><th>Do‘kon guruhi</th><th>O‘yinchi</th><th>Olmos</th><th>Kuzatilgan tavsif</th></tr></thead><tbody>')
    for r in roles:
        values = [r['name'], r['telegram_category'], r['shop_category'], f"{r['minimum_players']}+" if r['minimum_players'] else 'Oddiy/maxsus', r['price_diamonds'] if r['price_diamonds'] is not None else 'Ko‘rsatilmagan', r['observed_summary']]
        parts.append('<tr>' + ''.join(f'<td>{html.escape(str(v))}</td>' for v in values) + '</tr>')
    parts.append('</tbody></table><h2>34 rolning batafsil kartalaridan olingan qoidalar</h2><p>Qisqa do‘kon tavsifidan farqlar alohida yozilgan. Kartalar o‘qilgani faol partiya mexanikasi to‘liq tekshirilganini bildirmaydi.</p>')
    for role in roles:
        parts.append(f'<h3>{html.escape(role["name"])}</h3><p>{html.escape(role["card_text"])}</p>')
    if "bunker_classic" in cards:
        parts.append('<h2>Guruhdagi Bunkerning aniqlashtirilgan qoidalari</h2><pre>' + html.escape(json.dumps(cards['bunker_classic'], ensure_ascii=False, indent=2)) + '</pre>')
    if bunker:
        parts.append('<h2>Bunker faol partiyadan tekshirilgan faktlar</h2><pre>' + html.escape(json.dumps(bunker, ensure_ascii=False, indent=2)) + '</pre>')
    parts.append('</section><section id="images"><h2>Rasmlar va ekranlar</h2>')
    images = list(sorted((ROOT / 'design-reference').glob('[0-9][0-9]-*.*')))
    temp = Path('C:/Users/johodev/AppData/Local/Temp')
    attachments = {
        'Bot rollar ro‘yxati': 'eaeb1d7c-73df-4f1e-b7b4-81a2ae0fe31f',
        'Telegram umumiy ko‘rinish': 'cb420b7e-a06d-4956-bd04-63775238955a',
        'Bot umumiy qoidalar': '35c22e4e-b4aa-404a-9cab-255201580376',
        'Admin buyruqlari': '9f70cb83-8fb3-4deb-b790-ab64f4131aa3',
        'Bot do‘koni': '12dcfdf9-ebd8-43f8-909f-50ce3e8fa07c',
        'Premium guruhlar': 'ade1742f-d997-4d73-bb5b-e5bcddf6785a',
        'Olmos Stars paketlari': '51d6204a-c534-41f9-bcb5-dae466190706',
        'Valyuta almashtirish': '448bb332-f4a9-4d4a-8b65-76a03506ebf0',
    }
    sources = [(p.stem, p) for p in images]
    sources += [(label, temp / f'codex-clipboard-{uid}.png') for label, uid in attachments.items()]
    seen, count = set(), 0
    for label, p in sources:
        if not p.exists():
            raise FileNotFoundError(p)
        raw = p.read_bytes()
        digest = hashlib.sha256(raw).hexdigest()
        if digest in seen:
            continue
        seen.add(digest)
        mime = 'image/png' if p.suffix == '.png' else 'image/jpeg'
        count += 1
        parts.append(f'<figure><img loading="lazy" src="data:{mime};base64,{base64.b64encode(raw).decode()}" alt="{html.escape(label)}"><figcaption>{count}. {html.escape(label)} · Manba: {html.escape(p.name)} · SHA256 {digest}</figcaption></figure>')
    parts.append(f'</section><p>Jami {count} ta noyob rasm. 34 ta rol. Haqiqiy xarid bajarilmagan. Bunkerning xususiy virtual o‘yinchilar bilan sinov partiyasi kuzatilgan; katalog qisman.</p></main></body></html>')
    target = OUT / 'MAFIA_BOT_TOLIQ_TOPLAM.html'
    target.write_text(''.join(parts), encoding='utf-8')
    print(json.dumps({'file': str(target), 'images': count, 'roles': len(roles), 'bytes': target.stat().st_size}, ensure_ascii=False))

if __name__ == '__main__':
    main()
