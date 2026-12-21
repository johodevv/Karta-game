"""Stitch (Google) eksportidagi rasmlarni ilova formatiga o'tkazadi.

Ishlatish: python3 -I tools/stitch.py <stitch_papkasi> <web_papkasi>
Rasmlarni egasi Google Stitch'da yaratgan (2026-12). Burkozel skrinshotlari
(eksportdagi 2_*.jpg va image_*.png) olinmaydi.
"""
import os
import sys

from PIL import Image, ImageEnhance, ImageFilter

src, web = sys.argv[1], sys.argv[2]
A = os.path.join(web, "assets")

# Bizdagi id (katalog va saqlangan bezaklar o'zgarmasin) -> Stitch nomi.
TABLES = {"firuza": "dengiz", "zumrad": "bog", "anor": "anor_oltin", "tun": "qish",
          "yongoq": "soat", "qum": "tog", "binafsha": "samarqand", "kumush": "choyxona"}
BACKS = {"girih": "gilam", "kok-girih": "toshkent", "ikat": "muz", "atlas": "bahor",
         "suzani": "qasr", "olmos": "samurai", "yol": "ajdar", "tun": "qirol"}


def one(folder):
    d = os.path.join(src, folder)
    return os.path.join(d, sorted(os.listdir(d))[0])


def save(im, path, q=80):
    im.convert("RGB").save(path, "WEBP", quality=q, method=6)
    print(path, im.size, os.path.getsize(path) // 1024, "KB")


for ours, st in TABLES.items():
    save(Image.open(one("table_" + st)).resize((1600, 760), Image.LANCZOS), f"{A}/tables/{ours}.webp", 76)
    save(Image.open(one("table_" + st + "_v")).resize((760, 1600), Image.LANCZOS), f"{A}/tables/{ours}-v.webp", 76)
for ours, st in BACKS.items():
    im = Image.open(one("back_" + st)).resize((480, 698), Image.LANCZOS)
    save(im, f"{A}/backs/{ours}.webp", 82)
    save(im.rotate(90, expand=True), f"{A}/backs/{ours}-h.webp", 82)
def bold(im):
    """Egasining fikri (2026-12-21): kartalar yorqinroq va qalinroq bo'lsin."""
    im = im.convert("RGB").resize((480, 698), Image.LANCZOS)
    im = Image.blend(im, im.filter(ImageFilter.MinFilter(3)), 0.75)  # chiziq va belgilar qalinlashadi
    im = ImageEnhance.Color(im).enhance(1.35)
    return ImageEnhance.Contrast(im).enhance(1.12)


for r in ["6", "7", "8", "9", "10", "j", "q", "k", "a"]:
    for s in "cdhs":
        im = bold(Image.open(one(r + s)))
        save(im, f"{A}/cards/{r.upper()}{s.upper()}.webp", 86)
# Menyu foni: kartalar yoyilgan yog'och stol (Stitch ekranlaridagi umumiy fon).
bg = Image.open(os.path.join(src, "2.10_vazifalar_liga_turnirlar_kartaxona/images/image_1.png"))
save(bg, f"{A}/bg.webp", 74)
w, h = bg.size
pw = int(h * 9 / 16)
save(bg.crop((40, 0, 40 + pw, h)).resize((540, 960), Image.LANCZOS), f"{A}/bg-v.webp", 74)
