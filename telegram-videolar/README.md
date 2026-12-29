# Telegram ssenariylari bo'yicha 7 ta video (TikTok/Instagram, 1080x1920, 24 fps)

Videolar **ovozsiz**: ichida musiqa, effektlar va ekrandagi yozuvlar allaqachon bor, faqat diktor ovozi yo'q. Diktor MP3'lari alohida beriladi.

| Video | Tayyor fayl (`videolar/`) | Ssenariy | Ovoz uzunligi | Ovozi shunday boshlanadi |
|---|---|---|---|---|
| S1 | S1-Andijon-1-ochko-ovozsiz.mp4 | Andijon 1 ochko | 0:35 | "Andijonda uch million odam bor..." |
| S2 | S2-Bitta-qahramon-ovozsiz.mp4 | Bu 1 ochkoni kim olgan? | 0:37 | "Bu bir ochkoni kim olgan?" |
| S3 | S3-Yuta-olasanmi-ovozsiz.mp4 | Durak topishmog'i: A, B yoki C | 0:19 | "Durakda shu vaziyatda..." |
| S4 | S4-Rossiya-Ozbekiston-ovozsiz.mp4 | Rossiyadagi o'zbeklar va O'zbekistondagilar | 0:19 | "Rossiyadagi o'zbeklar kuchlimi..." |
| S5 | S5-Qizlar-yigitlar-ovozsiz.mp4 | Qizlar va yigitlar | 0:17 | "Qizlar Durak o'ynay olmaydi deganlar..." |
| S6 | S6-Kartaxona-qiroli-ovozsiz.mp4 | Kartaxona qiroli | 0:18 | "Meni Durakda yuta oladigan..." |
| S7 | S7-Hozir-kirmasang-ovozsiz.mp4 | Hozir kirmasang, viloyating yutqazadi | 0:25 | "Jang boshlandi! Hozir!" |

To'liq ovoz matnlari: `ovoz-matnlari.md`. S1 ovozining ikki nusxasi bo'lishi mumkin, bittasi yetadi.

## Ovozni qo'shish

MP3'ni tayyor videoning ustiga oddiy qo'ymang: sahnalar taxminiy vaqt bilan yig'ilgan, ovoz siljib qoladi. Skript ovozdagi pauzalarni topib, sahna, yozuv va musiqani ovozga o'zi moslaydi, musiqani gap paytida pasaytiradi.

```bash
pip install opencv-python-headless scipy numpy pillow     # ffmpeg va fonts-noto-color-emoji ham kerak
python3 telegram-videolar/manba/restore.py                # loyihani /home/user/kx ga yoyadi (bir marta)
cd /home/user/kx
python3 v1.py plan OVOZ.mp3                               # gaplar vaqtini ko'rsatadi, avval shuni tekshiring
J=4 python3 v1.py make S1.mp4 OVOZ.mp3                    # tayyor video, 4 yadroda 1-2 daqiqa
python3 v1.py still /tmp/k.jpg 1,5,10,20 OVOZ.mp3         # kadrlarni ko'rish
```

S2 uchun `v2.py`, S3 uchun `v3.py` va hokazo. `plan` dagi "len" (kerakli uzunlik) "rendered" dan (chizilgan uzunlik) ancha katta bo'lsa, o'sha sahna oxirida qotib turishi mumkin. Moslashuv sun'iy ovozda sinalgan, haqiqiy MP3'da hali sinalmagan.

Yangi sahna chizish faqat kerak bo'lsa: `pip install bpy`, keyin `python3 s1.py A` (Blender, Cycles). Chizilgan 42 sahna `manba/kadrlar/` da.

## Joylashdan oldin

- **S4, S5, S6:** Rossiya–O'zbekiston jangi, qizlar–yigitlar jangi va 21:00 da kiradigan qirol va'da qilingan. Botning 28-dekabr kodida bular topilmadi. Botda ishga tushgandan keyin joylash ma'qul.
- **S1, S2, S7:** ochkolar 28-dekabrniki. S2 "bugun soat o'n ikkigacha" deydi, shu kunning o'zida chiqishi kerak.
- **S3:** to'g'ri javob **C (7 chillik)**. Kozir yurak, koloda tugagan, raqibda ochiq 9 g'isht; A = 7 g'isht, B = yurak tuzi, C = 7 chillik. Mahkamlanadigan izoh:

```
Toʻgʻri javob: C, 7 chillik. Raqib uni 9 gʻisht bilan yopa olmaydi va oladi. Keyin yurak tuzini tashlaysan, uni ham oladi. Oxirida 7 gʻishtni tashlaysan va qoʻling boʻshaydi. A da yutqazasan, B da durang boʻladi.
```

## Manbalar

Qahramonlar, sahnalar, musiqa va effektlar kod bilan yasalgan. Karta rasmlari: Byron Knoll (public domain). Shrift: Inter (SIL OFL, `manba/shrift/LITSENZIYA.txt`).
