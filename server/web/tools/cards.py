"""Karta yuzlari: chapda katta raqam va mast (qo'lda ustma-ust turganda ham o'qiladi).

Raqamli kartalar va bezaklar shu yerda chiziladi; J, Q, K rasmi va tuz bezagi Stitch
karta rasmlaridan (tools/stitch.py natijasi) olinadi. Manba alohida papkada turadi:
  python3 -I tools/stitch.py <stitch-papka> <vaqtinchalik-papka>
  python3 -I tools/cards.py <vaqtinchalik-papka>/assets/cards assets/cards
Natija <chiqish>/*.webp (480x698); keyin app.js dagi CARD_V oshiriladi.
"""

import os
import sys

from PIL import Image, ImageDraw, ImageFont

W, H = 480, 698
S = 2  # silliq chiziq uchun ikki baravar katta chizib, keyin kichraytiramiz
RED, BLACK = (206, 17, 38), (22, 22, 26)
PAPER = (255, 255, 255)  # manba rasmlar foni bilan bir xil
RANK_FONT = "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf"
SUIT_FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
SUITS = {"S": "\u2660", "H": "\u2665", "D": "\u2666", "C": "\u2663"}
RANKS = ["6", "7", "8", "9", "10", "J", "Q", "K", "A"]
ART_BOX = (101, 57, 380, 642)  # eski rasmdagi J/Q/K ramkasi
ACE_BOX = (85, 194, 396, 505)  # eski tuz bezagi


def font(path, size):
    return ImageFont.truetype(path, size)


def glyph(ch, size, color, path=SUIT_FONT, squeeze=1.0):
    """Bitta belgi: aniq chegaralari bilan alohida rasm (shaffof fon)."""
    f = font(path, size)
    l, t, r, b = f.getbbox(ch)
    im = Image.new("RGBA", (r - l + 4, b - t + 4), (0, 0, 0, 0))
    ImageDraw.Draw(im).text((2 - l, 2 - t), ch, font=f, fill=color)
    if squeeze != 1.0:
        im = im.resize((max(1, int(im.width * squeeze)), im.height), Image.LANCZOS)
    return im


def fit(im, h):
    return im.resize((max(1, round(im.width * h / im.height)), h), Image.LANCZOS)


def paste_c(dst, im, cx, cy, rot=False):
    if rot:
        im = im.rotate(180)
    dst.alpha_composite(im, (round(cx - im.width / 2), round(cy - im.height / 2)))


def index(card, rank, suit, color, scale=1.0, flip=False):
    """Katta indeks: raqam (tor shrift) va uning ostida mast."""
    rh = round(150 * S * scale)
    r = fit(glyph(rank, 400, color, RANK_FONT, squeeze=0.62 if rank == "10" else 0.8), rh)
    s = fit(glyph(SUITS[suit], 300, color), round(96 * S * scale))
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
    im = Image.new("RGBA", (W * S, H * S), PAPER + (255,))
    if rank in PIPS:
        pip = fit(glyph(SUITS[suit], 300, color), 84 * S)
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
            art = fit(old.crop(ACE_BOX), 300 * S)
            paste_c(im, art, 300 * S, 372 * S)
            index(im, rank, suit, color)
            index(im, rank, suit, color, scale=.62, flip=True)
        else:
            art = fit(old.crop(ART_BOX), 640 * S)
            im.alpha_composite(art, (W * S - art.width - 16 * S, 29 * S))
            # indeks ostida rasm ko'rinmasin: oq qog'oz bo'lagi
            ImageDraw.Draw(im).rectangle((0, 0, 128 * S, 300 * S), fill=PAPER + (255,))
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
