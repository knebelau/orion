#!/usr/bin/env python3
"""Generates 128x128 pixel-art sun sprites for Orion 4X (M95).

One sprite per spectral class (blue, white, yellow, orange, red).
Drawn at 64x64 (crisp retro pixels), upscaled 2x to 128x128 with NEAREST.
Transparent background; the core is a dithered radial gradient with a hot
white-hot center, a hard darker rim and a sparse corona of glow pixels.
"""

import math
import os
from PIL import Image

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "assets", "sprites", "suns")
os.makedirs(OUT, exist_ok=True)

SIZE = 64
OUT_SIZE = 128

# (hot center, mid, rim, glow) per star type
STAR_TYPES = {
    "blue":   ((235, 244, 255), (120, 185, 255), (58, 110, 215), (120, 185, 255)),
    "white":  ((255, 255, 255), (232, 240, 255), (150, 175, 225), (235, 242, 255)),
    "yellow": ((255, 250, 225), (255, 224, 115), (225, 160, 55), (255, 224, 115)),
    "orange": ((255, 240, 210), (255, 160, 80), (225, 105, 45), (255, 160, 80)),
    "red":    ((255, 225, 210), (235, 95, 75), (175, 45, 40), (235, 90, 80)),
}


def bayer2(x, y):
    m = ((0, 2), (3, 1))
    return m[y % 2][x % 2] / 4.0


def hash2(x, y):
    h = (x * 73856093 ^ y * 19349663) & 0xFFFF
    return h / 65535.0


def lerp(a, b, t):
    return tuple(int(round(a[i] + (b[i] - a[i]) * t)) for i in range(3))


def color_at(hot, mid, rim, t):
    if t < 0.45:
        return lerp(hot, mid, t / 0.45)
    return lerp(mid, rim, (t - 0.45) / 0.55)


def draw_sun(hot, mid, rim, glow):
    img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    px = img.load()
    cx = cy = 31.5
    for y in range(SIZE):
        for x in range(SIZE):
            dx = x - cx
            dy = y - cy
            r = math.hypot(dx, dy)
            n = hash2(x, y)
            b = bayer2(x, y)
            if r <= 19.5:
                # Kern: quantisierter Gradient mit Dithering
                t = r / 19.5
                band = min(5, int(t * 6))
                frac = t * 6 - band
                c = color_at(hot, mid, rim, band / 6.0)
                if b < frac and band < 5:
                    c = color_at(hot, mid, rim, (band + 1) / 6.0)
                px[x, y] = (*c, 255)
            elif r <= 22.5:
                # Harter dunkler Rand
                px[x, y] = (*rim, 255)
            elif r <= 40.0:
                # Glow mit auslaufendem Alpha + Dithering
                t = (r - 22.5) / 17.5
                alpha = int(100 * (1.0 - t))
                if b < (1.0 - t) and alpha > 10:
                    px[x, y] = (*glow, alpha)
                elif n > 0.86 and r < 36.0:
                    # Sparse Corona-Pixel
                    px[x, y] = (*glow, min(90, alpha + 40))
    return img


def main():
    for key, (hot, mid, rim, glow) in STAR_TYPES.items():
        img = draw_sun(hot, mid, rim, glow)
        up = img.resize((OUT_SIZE, OUT_SIZE), Image.NEAREST)
        up.save(os.path.join(OUT, f"{key}.png"))
        print(f"wrote {key}.png")


if __name__ == "__main__":
    main()
