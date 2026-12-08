#!/usr/bin/env python3
"""Generates 32x32 pixel-art emblem icons for Orion 4X (M94).

Draws at 16x16 (crisp retro pixels), upscales 2x to 32x32 with NEAREST.
All icons are white/light-gray silhouettes on a transparent background so the
UI can tint them with the chosen empire primary color.
"""

import math
import os
from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "assets", "sprites", "emblems")
os.makedirs(OUT, exist_ok=True)

SIZE = 16
OUT_SIZE = 32
MAIN = (238, 240, 250)
SHADE = (168, 172, 196)


def blank() -> Image.Image:
    return Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))


def poly(d, pts, fill, outline=None):
    d.polygon(pts, fill=fill, outline=outline)


def star_pts(cx, cy, r_out, r_in, n=5, rot=-90):
    pts = []
    for i in range(2 * n):
        r = r_out if i % 2 == 0 else r_in
        a = math.radians(rot + i * 180.0 / n)
        pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    return pts


def draw_star() -> Image.Image:
    img = blank()
    d = ImageDraw.Draw(img)
    poly(d, star_pts(8, 8, 7.2, 3.2), MAIN)
    poly(d, [(8, 8), (8, 15.2), (11.9, 11.6), (15.2, 8), (8, 8)], SHADE)
    d.polygon(star_pts(8, 8, 7.2, 3.2), outline=MAIN)
    return img


def draw_shield() -> Image.Image:
    img = blank()
    d = ImageDraw.Draw(img)
    pts = [(3.5, 2.5), (12.5, 2.5), (12.5, 7.5), (8, 13.5), (3.5, 7.5)]
    poly(d, pts, MAIN)
    # right-half shade
    poly(d, [(8, 2.5), (12.5, 2.5), (12.5, 7.5), (8, 13.5)], SHADE)
    d.polygon(pts, outline=MAIN)
    return img


def draw_nova() -> Image.Image:
    img = blank()
    d = ImageDraw.Draw(img)
    pts = [
        (8, 0.5), (9.4, 6.6), (15.5, 8), (9.4, 9.4),
        (8, 15.5), (6.6, 9.4), (0.5, 8), (6.6, 6.6),
    ]
    poly(d, pts, MAIN)
    # shade lower-right arm
    poly(d, [(8, 8), (9.4, 6.6), (15.5, 8), (9.4, 9.4), (8, 15.5), (6.6, 9.4)], SHADE)
    d.polygon(pts, outline=MAIN)
    d.rectangle([7, 7, 9, 9], fill=(255, 255, 255))
    return img


def draw_crown() -> Image.Image:
    img = blank()
    d = ImageDraw.Draw(img)
    # spikes
    poly(d, [(2.0, 10.5), (4.5, 3.5), (7.0, 10.5)], MAIN)
    poly(d, [(5.5, 10.5), (8, 2.5), (10.5, 10.5)], MAIN)
    poly(d, [(9.0, 10.5), (11.5, 3.5), (14.0, 10.5)], MAIN)
    # band
    d.rectangle([2, 10.5, 14, 14.5], fill=MAIN)
    # shade right side
    poly(d, [(8, 2.5), (10.5, 10.5), (14, 10.5), (14, 14.5), (8, 14.5)], SHADE)
    d.rectangle([2, 10.5, 14, 14.5], outline=MAIN)
    # jewel
    d.rectangle([7, 11.5, 9, 13], fill=(255, 255, 255))
    return img


def draw_wings() -> Image.Image:
    img = blank()
    d = ImageDraw.Draw(img)
    # left wing
    poly(d, [(7.5, 5.5), (1.5, 2.5), (2.5, 8.5), (7.5, 9.5)], MAIN)
    # right wing
    poly(d, [(8.5, 5.5), (14.5, 2.5), (13.5, 8.5), (8.5, 9.5)], MAIN)
    # center diamond
    poly(d, [(8, 5.5), (10.2, 8), (8, 10.5), (5.8, 8)], MAIN)
    # shade right wing
    poly(d, [(8.5, 5.5), (14.5, 2.5), (13.5, 8.5), (8.5, 9.5)], SHADE)
    poly(d, [(8, 5.5), (10.2, 8), (8, 10.5), (5.8, 8)], MAIN)
    return img


def draw_gear() -> Image.Image:
    img = blank()
    d = ImageDraw.Draw(img)
    # teeth (8 directions)
    for i in range(8):
        a = math.radians(i * 45)
        dx, dy = math.cos(a), math.sin(a)
        px, py = -dy, dx
        cx, cy = 8 + dx * 5.4, 8 + dy * 5.4
        hw, hl = 1.6, 2.2
        pts = [
            (cx + px * hw, cy + py * hw),
            (cx + dx * hl + px * hw * 0.7, cy + dy * hl + py * hw * 0.7),
            (cx + dx * hl - px * hw * 0.7, cy + dy * hl - py * hw * 0.7),
            (cx - px * hw, cy - py * hw),
        ]
        poly(d, pts, MAIN)
    # ring
    d.ellipse([3.5, 3.5, 12.5, 12.5], fill=MAIN)
    # hole (transparent)
    d.ellipse([6.0, 6.0, 10.0, 10.0], fill=(0, 0, 0, 0))
    # hub shade
    d.ellipse([7.0, 7.0, 9.0, 9.0], fill=SHADE)
    return img


DRAWERS = {
    "star": draw_star,
    "shield": draw_shield,
    "nova": draw_nova,
    "crown": draw_crown,
    "wings": draw_wings,
    "gear": draw_gear,
}


def main() -> None:
    for name, drawer in DRAWERS.items():
        img = drawer()
        img = img.resize((OUT_SIZE, OUT_SIZE), Image.Resampling.NEAREST)
        img.save(os.path.join(OUT, f"{name}.png"), format="PNG", optimize=True)
    print(f"Generated {len(DRAWERS)} 32x32 emblem icons.")


if __name__ == "__main__":
    main()
