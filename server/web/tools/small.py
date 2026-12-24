"""Rasmlarni telefonda ko'rinadigan o'lchamga keltiradi: ortiqcha piksel internet va xotirani band qilmasin.

python3 -I tools/small.py assets

stitch.py va cards.py dan keyin ishga tushiriladi:
- karta yuzlari 384 px (qo'lda ko'pi bilan ~320 px ko'rinadi), karta orqalari 288 px ga kichraytiriladi;
- suratchalar: cards/s (144 px), backs/*-s va yotiq *-hs (160 px), tables/*-s (380 px).
Qayta ishga tushirsa bo'ladi: kichraytirilgan rasm ikkinchi marta siqilmaydi.
"""

import sys
from pathlib import Path

from PIL import Image


def shrink(im: Image.Image, dst: Path, short: int, quality: int) -> None:
    """Rasmning kalta tomoni `short` piksel bo'ladi."""
    k = short / min(im.size)
    size = (round(im.width * k), round(im.height * k))
    im.resize(size, Image.LANCZOS).save(dst, "WEBP", quality=quality, method=6)


def both(f: Path, small: Path, small_px: tuple[int, int], full_px: tuple[int, int]) -> None:
    """Suratcha va o'yindagi rasm asl fayldan olinadi; asl fayl kichraytirilgan bo'lsa tegilmaydi."""
    im = Image.open(f).convert("RGB")
    if min(im.size) > full_px[0]:
        shrink(im, small, *small_px)
        shrink(im, f, *full_px)


def main(root: Path) -> None:
    (root / "cards/s").mkdir(exist_ok=True)
    for f in sorted((root / "cards").glob("*.webp")):
        both(f, root / "cards/s" / f.name, (144, 82), (384, 86))
    for f in sorted((root / "backs").glob("*.webp")):
        if not f.stem.endswith(("-s", "-hs")):
            name = f"{f.stem}s.webp" if f.stem.endswith("-h") else f"{f.stem}-s.webp"
            both(f, f.with_name(name), (160, 76), (288, 80))
    for f in sorted((root / "tables").glob("*.webp")):
        if not f.stem.endswith(("-v", "-s")):
            shrink(Image.open(f).convert("RGB"), f.with_name(f"{f.stem}-s.webp"), 180, 74)


main(Path(sys.argv[1]))
