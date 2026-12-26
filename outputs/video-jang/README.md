# «Viloyatlar jangi» videosi

three.js bilan chizilgan, kadrma-kadr yoziladi. Qahramonlar, sahna, musiqa va effektlar o'zimizniki.

1. `ovoz_matn.py`: ssenariy gaplari.
2. Ovoz:
   - bitta yaxlit yozuv (v5, diktor yoki sun'iy ovoz): `moslash.py ovoz.wav` ssenariy so'zlarini yozuv ichidan topadi, `yaxlit.py yaxlit.json` uzun pauzalarni qisqartirib, sahnalarni 128 BPM zarbiga tushiradi. Ovoz cho'zilmaydi va kuchli siqilmaydi. `yaxlit.json`ga qo'lda ikki narsa qo'shsa bo'ladi: `"nafas": {"pod": 14.8}` (gap oldida nafas yoki kulgi bo'lsa, birinchi so'z aslida boshlangan soniya) va `"toza": 1` (yozuv toza, shovqin tozalagich kerak emas);
   - gaplab yozilgan ovoz (v4): `ovoz_yoz.py` (VoxCPM2, Apache-2.0, o'zbekcha LoRA, MIT; tavsif bo'yicha yaratilgan sun'iy ovoz), `ovoz_tanla.py`, `yasa.py`.

   Ikkala yo'l ham `cues.json` (sahna va so'z vaqtlari), `ovoz.npy` va `voice.json` (lab harakati) beradi.
3. `music.py`: musiqa va effektlarni `cues.json` bo'yicha yozadi, ovoz bilan qo'shadi → `ovozli.wav`.
4. `world.js`: maydon, stol, qahramonlar, xarita. `film.js`: sahnalar va yozuvlar. `shoot.mjs`: kadrlar. `yig.sh`: yakuniy MP4. `muqova.mjs 19.84 muqova.jpg`: Instagram muqovasi.

v5 ovozi ElevenLabs (Eleven v4) tayyor o'zbekcha ovozida yozilgan, sun'iy. Yozuvning o'zi repoga qo'yilmaydi.

Kerak: `npm i three @fontsource/montserrat`, `web` → `server/web` havolasi, `ne/m60.json` (xarita chiziqlari), `app/` (ilova kadrlari), `asr/` (o'zbekcha Whisper, faster-whisper ko'rinishida). `python3 -m http.server 8777` ishlab tursin.
