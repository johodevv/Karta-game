"""Karta yuzlari: chapda katta raqam va mast (qo'lda ustma-ust turganda ham o'qiladi).

Raqamli kartalar va bezaklar shu yerda chiziladi; J, Q, K rasmi va tuz bezagi Stitch
karta rasmlaridan (tools/stitch.py natijasi) olinadi. Manba alohida papkada turadi:
  python3 -I tools/stitch.py <stitch-papka> <vaqtinchalik-papka>
  python3 -I tools/cards.py <vaqtinchalik-papka>/assets/cards assets/cards
Natija <chiqish>/*.webp (480x698); keyin app.js dagi CARD_V oshiriladi.
"""

import os
import sys

import random

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

W, H = 480, 698
S = 2  # silliq chiziq uchun ikki baravar katta chizib, keyin kichraytiramiz
RED, BLACK = (206, 17, 38), (22, 22, 26)
PAPER = (255, 255, 255)  # indeks ostidagi qog'oz bo'lagi (faqat eski chaqiruvlar uchun)
# Qog'oz: tepada oq, pastga qarab iliq fil suyagi; chetlari biroz to'qroq.
PAPER_TOP, PAPER_BOTTOM = (255, 254, 250), (246, 239, 224)
FRAME = (196, 160, 92)  # nozik oltin ramka
# Mast va raqam rangi: tepadan pastga gradient (bosma bo'yoqdek jonli).
GRAD = {RED: ((232, 46, 62), (168, 8, 30)), BLACK: ((62, 62, 72), (8, 8, 12))}
RANK_FONT = "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf"
SUIT_FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SUITS = {"S": "\u2660", "H": "\u2665", "D": "\u2666", "C": "\u2663"}
RANKS = ["6", "7", "8", "9", "10", "J", "Q", "K", "A"]
ART_BOX = (101, 57, 380, 642)  # eski rasmdagi J/Q/K ramkasi
ACE_BOX = (85, 194, 396, 505)  # eski tuz bezagi


def font(path, size):
    return ImageFont.truetype(path, size)


def glyph(ch, size, color, path=SUIT_FONT, squeeze=1.0):
    """Bitta belgi: gradient bilan bo'yalgan, ostida yengil soya (shaffof fon)."""
    f = font(path, size)
    l, t, r, b = f.getbbox(ch)
    pad = 10
    mask = Image.new("L", (r - l + 2 * pad, b - t + 2 * pad), 0)
    ImageDraw.Draw(mask).text((pad - l, pad - t), ch, font=f, fill=255)
    if squeeze != 1.0:
        mask = mask.resize((max(1, int(mask.width * squeeze)), mask.height), Image.LANCZOS)
    top, bot = GRAD.get(color, (color, color))
    grad = Image.new("RGB", (1, mask.height))
    for y in range(mask.height):
        k = y / max(1, mask.height - 1)
        grad.putpixel((0, y), tuple(round(top[i] + (bot[i] - top[i]) * k) for i in range(3)))
    paint = grad.resize(mask.size)
    shadow = Image.new("RGBA", mask.size, (60, 40, 20, 0))
    shadow.putalpha(mask.point(lambda v: v * 0.28).filter(ImageFilter.GaussianBlur(max(1, size // 90))))
    out = Image.new("RGBA", mask.size, (0, 0, 0, 0))
    out.alpha_composite(shadow, (0, max(1, size // 120)))
    body = paint.convert("RGBA")
    body.putalpha(mask)
    out.alpha_composite(body)
    return out


def paper():
    """Qog'oz: vertikal gradient, chetlarda yengil to'qlik, juda mayda donadorlik."""
    w, h = W * S, H * S
    col = Image.new("RGB", (1, h))
    for y in range(h):
        k = y / (h - 1)
        col.putpixel((0, y), tuple(round(PAPER_TOP[i] + (PAPER_BOTTOM[i] - PAPER_TOP[i]) * k) for i in range(3)))
    im = col.resize((w, h))
    vig = Image.new("L", (w, h), 0)
    ImageDraw.Draw(vig).rounded_rectangle((40 * S, 40 * S, w - 40 * S, h - 40 * S), 60 * S, fill=255)
    vig = vig.filter(ImageFilter.GaussianBlur(40 * S))
    dark = Image.new("RGB", (w, h), (238, 229, 210))
    im = Image.composite(im, dark, vig)
    rnd = random.Random(7)
    noise = Image.new("L", (w // 4, h // 4))
    noise.putdata([128 + rnd.randint(-7, 7) for _ in range(noise.width * noise.height)])
    noise = noise.resize((w, h)).convert("RGB")
    im = ImageChops.overlay(im, noise)
    return im.convert("RGBA")


def frame(im):
    """Chetdan biroz ichkarida nozik oltin ramka (ikki chiziq)."""
    d = ImageDraw.Draw(im)
    w, h = im.size
    d.rounded_rectangle((12 * S, 12 * S, w - 12 * S, h - 12 * S), 22 * S, outline=FRAME + (255,), width=2 * S)
    d.rounded_rectangle((17 * S, 17 * S, w - 17 * S, h - 17 * S), 18 * S, outline=FRAME + (110,), width=S)


def unwhite(im, lo=226, hi=250):
    """Manba rasmdagi oq fonni shaffof qilish: rasm qog'oz rangiga singib ketadi."""
    px = im.convert("RGBA")
    r, g, b, a = px.split()
    m = ImageChops.darker(ImageChops.darker(r, g), b)  # eng to'q kanal
    alpha = m.point(lambda v: 255 if v <= lo else 0 if v >= hi else round(255 * (hi - v) / (hi - lo)))
    px.putalpha(ImageChops.multiply(a, alpha))
    return px


def fit(im, h):
    return im.resize((max(1, round(im.width * h / im.height)), h), Image.LANCZOS)


def paste_c(dst, im, cx, cy, rot=False):
    if rot:
        im = im.rotate(180)
    dst.alpha_composite(im, (round(cx - im.width / 2), round(cy - im.height / 2)))


def index(card, rank, suit, color, scale=1.0, flip=False):
    """Katta indeks: raqam (tor shrift) va uning ostida mast."""
    rh = round(162 * S * scale)
    r = fit(glyph(rank, 400, color, RANK_FONT, squeeze=0.62 if rank == "10" else 0.8), rh)
    s = fit(glyph(SUITS[suit], 300, color), round(104 * S * scale))
    x, y = 22 * S, 16 * S
    cx = x + max(r.width, s.width) / 2
    if flip:
        cx = W * S - cx
    ys = [y + r.height / 2, y + r.height + 10 * S + s.height / 2]
    for im, cy in ((r, ys[0]), (s, ys[1])):
        paste_c(card, im, cx, H * S - cy if flip else cy, rot=flip)


# Raqamli kartalardagi mastlar joyi: (ustun, qator 0..1). Ustun: -1 chap, 0 o'rta, 1 o'ng.
PIPS = {
    6: [(-1, 0), (1, 0), (-1, .5), (1, .5), (-1, 1), (1, 1)],
    7: [(-1, 0), (1, 0), (0, .25), (-1, .5), (1, .5), (-1, 1), (1, 1)],
    8: [(-1, 0), (1, 0), (0, .25), (-1, .5), (1, .5), (0, .75), (-1, 1), (1, 1)],
    9: [(-1, 0), (1, 0), (-1, 1 / 3), (1, 1 / 3), (0, .5), (-1, 2 / 3), (1, 2 / 3), (-1, 1), (1, 1)],
    10: [(-1, 0), (1, 0), (0, 1 / 6), (-1, 1 / 3), (1, 1 / 3), (-1, 2 / 3), (1, 2 / 3), (0, 5 / 6), (-1, 1), (1, 1)],
}


def face(card, src_dir):
    rank, suit = card[:-1], card[-1]
    color = RED if suit in "HD" else BLACK
    im = paper()
    frame(im)
    if rank in PIPS:
        pip = fit(glyph(SUITS[suit], 300, color), 92 * S)
        x0, x1, y0, y1 = 196, 404, 92, 606  # chap katta indeksdan o'ngda
        for col, row in PIPS[int(rank)]:
            cx = (x0 + (x1 - x0) * (col + 1) / 2) * S
            cy = (y0 + (y1 - y0) * row) * S
            paste_c(im, pip, cx, cy, rot=row > .5)
        index(im, rank, suit, color)
        index(im, rank, suit, color, scale=.62, flip=True)
    else:
        old = Image.open(os.path.join(src_dir, card + ".webp")).convert("RGBA")
        if rank == "A":
            art = fit(unwhite(old.crop(ACE_BOX)), 300 * S)
            paste_c(im, art, 300 * S, 372 * S)
            index(im, rank, suit, color)
            index(im, rank, suit, color, scale=.62, flip=True)
        else:
            art = fit(unwhite(old.crop(ART_BOX)), 640 * S)
            im.alpha_composite(art, (W * S - art.width - 16 * S, 29 * S))
            # indeks ostida rasm ko'rinmasin: shu joyga qog'ozni qayta qo'yamiz
            clean = paper()
            frame(clean)
            im.paste(clean.crop((0, 0, 128 * S, 300 * S)), (0, 0))
            index(im, rank, suit, color)
    return im.convert("RGB").resize((W, H), Image.LANCZOS)


def main(src, dst):
    if os.path.abspath(src) == os.path.abspath(dst):
        sys.exit("manba va chiqish papkasi har xil bo'lsin (manbadagi J/Q/K rasmi kerak)")
    os.makedirs(dst, exist_ok=True)
    for r in RANKS:
        for s in "SHDC":
            face(r + s, src).save(os.path.join(dst, r + s + ".webp"), "WEBP", quality=88, method=6)
    print("kartalar: 36")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("ishlatish: python3 -I tools/cards.py <manba-kartalar> <chiqish-papka>")
    main(sys.argv[1], sys.argv[2])
