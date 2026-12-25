#!/usr/bin/env python3
"""Draws the flags of 1 January 2000 that the flag-icons set only has in a later design.

DR Congo (1997-2006), Comoros (1996-2001), Lesotho (1987-2006), and the words between
the stars of Iraq (1991-2004). Drawn from the published descriptions, simplified to
the 96x72 cells of the sheet. Needs Pillow and DejaVu Sans; writes the sheet in place.
"""
import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

FLAGS = Path(__file__).resolve().parents[1] / "crates/desktop/assets/flags"
W, H, S = 96, 72, 8
# Joined letter forms, written in the order they stand on the cloth.
ALLAH = "\uFEEA\uFEE0\uFEDF\uFE8D"


def star(d, x, y, r, fill):
    points = []
    for i in range(10):
        a = math.pi * (i / 5 - 0.5)
        k = r if i % 2 == 0 else r * 0.382
        points.append(((x + k * math.cos(a)) * S, (y + k * math.sin(a)) * S))
    d.polygon(points, fill=fill)


def disc(d, x, y, r, fill):
    d.ellipse([(x - r) * S, (y - r) * S, (x + r) * S, (y + r) * S], fill=fill)


def words(d, x, y, size, text, fill):
    font = ImageFont.truetype("DejaVuSans.ttf", size * S, layout_engine=ImageFont.Layout.BASIC)
    d.text((x * S, y * S), text, font=font, fill=fill, anchor="mm")


def shape(d, points, fill):
    d.polygon([(x * S, y * S) for x, y in points], fill=fill)


def congo(d):
    d.rectangle([0, 0, W * S, H * S], fill=(0, 94, 171))
    for i in range(6):
        star(d, 10, 8.5 + i * 11, 5, (250, 215, 26))
    star(d, 50, 38, 16, (250, 215, 26))


def comoros(d):
    green = (61, 142, 51)
    d.rectangle([0, 0, W * S, H * S], fill=green)
    disc(d, 52, 36, 28, "white")
    disc(d, 64, 36, 27, green)
    for i in range(4):
        star(d, 63, 16.5 + i * 13, 6, "white")
    words(d, 83, 12, 14, ALLAH, "white")
    words(d, 13, 60, 10, "\uFEAA\uFEE4\uFEA4\uFEE3", "white")


def lesotho(d):
    brown = (156, 75, 10)
    d.rectangle([0, 0, W * S, H * S], fill="white")
    shape(d, [(0, H), (W, 0), (W, H)], (8, 124, 208))
    shape(d, [(W * 0.33, H), (W, H * 0.33), (W, H)], (57, 163, 0))
    for a, b in [((9, 8), (27, 46)), ((28, 11), (9, 46)), ((18, 6), (18, 46))]:
        d.line([(a[0] * S, a[1] * S), (b[0] * S, b[1] * S)], fill=brown, width=int(1.4 * S))
    shape(d, [(8, 5), (15, 12), (9, 15)], brown)
    disc(d, 28, 11, 3.2, brown)
    # The shield: broad shoulders, a waist and a skirt.
    disc(d, 10.5, 22, 6, brown)
    disc(d, 25.5, 22, 6, brown)
    shape(d, [(8, 17), (18, 14), (28, 17), (31, 27), (25, 29), (27, 38), (9, 38), (11, 29), (5, 27)], brown)


def iraq(d):
    for x, text in [(35, "\uFEAE\uFE92\uFEDB\uFE8D"), (61, ALLAH)]:
        words(d, x, 36, 8, text, (0, 122, 61))


def main():
    index = (FLAGS / "index.txt").read_text().split()
    sheet = Image.open(FLAGS / "flags.png").convert("RGB")
    for code, draw in {"COD": congo, "COM": comoros, "LSO": lesotho, "IRQ": iraq}.items():
        i = index.index(code)
        at = (i % 16 * W, i // 16 * H)
        old = sheet.crop((*at, at[0] + W, at[1] + H))
        if code == "IRQ" and old.getpixel((35, 36)) != (255, 255, 255):
            continue
        cell = old.resize((W * S, H * S), Image.Resampling.NEAREST)
        draw(ImageDraw.Draw(cell))
        sheet.paste(cell.resize((W, H), Image.Resampling.BOX), at)
    sheet.save(FLAGS / "flags.png", optimize=True)


if __name__ == "__main__":
    main()
