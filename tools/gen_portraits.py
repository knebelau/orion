#!/usr/bin/env python3
"""Generates 96x96 retro 16-bit faction portraits for Orion 4X (M48).

All 8 races are drawn with the SAME deterministic pipeline (48x48 internal
resolution, 2x NEAREST upscale to 96x96, 64-color quantization) so the set
looks like a consistent retro pixel-art collection.
"""

import math
import os
from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "assets", "sprites", "races")
os.makedirs(OUT, exist_ok=True)

# ---------------------------------------------------------------------------
# Shared style constants
# ---------------------------------------------------------------------------
W = H = 48  # internal resolution (upscaled 2x to 96x96)
OUT_SIZE = 96
OUTLINE = (14, 18, 28)
DARK_PANEL = (18, 24, 38)


def hash2(ix: int, iy: int, seed: int) -> float:
    n = (ix * 374761393 + iy * 668265263 + seed * 1442695041) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    n = n ^ (n >> 16)
    return (n & 0xFFFF) / 65535.0


def make_bg(top: tuple, bot: tuple, accent: tuple, seed: int) -> Image.Image:
    """Gradient background with banding, subtle panels and a frame (shared style)."""
    img = Image.new("RGB", (W, H))
    px = img.load()
    for y in range(H):
        t = y / max(1, H - 1)
        band = int(t * 8) / 8.0
        r = int(top[0] + (bot[0] - top[0]) * band)
        g = int(top[1] + (bot[1] - top[1]) * band)
        b = int(top[2] + (bot[2] - top[2]) * band)
        for x in range(W):
            px[x, y] = (r, g, b)
    d = ImageDraw.Draw(img)
    # faint architectural panel lines
    for i in range(1, 6):
        y = 4 + i * 7
        d.line([(3, y), (W - 4, y)], fill=(top[0] + 8, top[1] + 8, top[2] + 10), width=1)
    # subtle twinkle dots
    for i in range(26):
        hv = (i * 2654435761 + seed * 97531) & 0xFFFFFFFF
        sx = 4 + hv % (W - 8)
        sy = 3 + (hv >> 10) % (H // 2 - 4)
        if hash2(sx, sy, seed) > 0.55:
            d.point((sx, sy), fill=accent)
    # frame + corner accents (shared style)
    d.rectangle([1, 1, W - 2, H - 2], outline=accent, width=1)
    d.rectangle([1, 1, 9, 3], fill=accent)
    d.rectangle([W - 10, 1, W - 2, 3], fill=accent)
    d.rectangle([1, H - 4, 9, H - 2], fill=accent)
    d.rectangle([W - 10, H - 4, W - 2, H - 2], fill=accent)
    return img


def draw_shoulders(d, armor: tuple, armor_hi: tuple, accent: tuple) -> None:
    """Shared shoulders/armor + collar (drawn for every race)."""
    d.pieslice([6, 30, W - 6, 62], 180, 360, fill=armor, outline=OUTLINE)
    d.pieslice([10, 31, 24, 58], 180, 285, fill=armor_hi)
    # collar
    d.polygon([(18, 33), (W // 2, 39), (W - 18, 33), (W - 21, 41), (21, 41)],
              fill=accent, outline=OUTLINE)


def finish(img: Image.Image, race_id: str) -> None:
    """Upscale 2x, quantize, save."""
    img = img.resize((OUT_SIZE, OUT_SIZE), Image.Resampling.NEAREST)
    q = img.quantize(colors=64, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    q.save(os.path.join(OUT, f"{race_id}.png"), format="PNG", optimize=True)


# ---------------------------------------------------------------------------
# Per-race head styles (all share the same outline/shading language)
# ---------------------------------------------------------------------------

def head_human(d, skin, skin_sh, eye_col, armor_hi):
    """Terrans: human commander."""
    # neck
    d.rectangle([19, 28, 29, 34], fill=skin_sh, outline=OUTLINE)
    # head
    d.ellipse([15, 6, 33, 28], fill=skin, outline=OUTLINE)
    d.pieslice([24, 6, 33, 28], 270, 90, fill=skin_sh)
    # hair
    d.polygon([(15, 12), (15, 6), (33, 6), (33, 12), (29, 9), (19, 9)], fill=(52, 38, 28))
    # eyes
    d.rectangle([19, 15, 23, 19], fill=(30, 40, 60))
    d.rectangle([26, 15, 30, 19], fill=(30, 40, 60))
    d.point([(20, 16), (27, 16)], fill=(255, 255, 255))
    # nose & mouth
    d.line([(24, 20), (24, 23)], fill=skin_sh, width=1)
    d.line([(21, 25), (27, 25)], fill=(90, 60, 48), width=1)


def head_crystal(d, skin, skin_sh, eye_col, armor_hi):
    """Aetherians: tall serene cerebral head with crystal fins."""
    # crystal fins
    d.polygon([(22, 4), (19, 10), (25, 10)], fill=eye_col, outline=OUTLINE)
    d.polygon([(27, 4), (24, 10), (30, 10)], fill=eye_col, outline=OUTLINE)
    # head
    d.ellipse([17, 8, 31, 30], fill=skin, outline=OUTLINE)
    d.pieslice([24, 8, 31, 30], 270, 90, fill=skin_sh)
    # luminous eyes
    d.rectangle([19, 16, 24, 21], fill=eye_col, outline=OUTLINE)
    d.rectangle([26, 16, 31, 21], fill=eye_col, outline=OUTLINE)
    d.point([(21, 18), (28, 18)], fill=(255, 255, 255))
    # mouth
    d.line([(22, 26), (27, 26)], fill=(42, 68, 92), width=1)


def head_forge(d, skin, skin_sh, eye_col, armor_hi):
    """Torvaks: broad heavy-jawed warrior-engineer."""
    # head
    d.rounded_rectangle([13, 8, 35, 30], radius=5, fill=skin, outline=OUTLINE)
    d.rectangle([25, 8, 35, 30], fill=skin_sh)
    # brow ridge
    d.rectangle([15, 14, 33, 18], fill=(44, 32, 26))
    # eyes
    d.rectangle([17, 19, 23, 23], fill=eye_col)
    d.rectangle([27, 19, 33, 23], fill=eye_col)
    # jaw armor & beard
    d.rectangle([15, 26, 33, 31], fill=(56, 42, 34), outline=OUTLINE)
    d.line([(20, 28), (28, 28)], fill=armor_hi, width=1)


def head_cavern(d, skin, skin_sh, eye_col, armor_hi):
    """Virex: crested reptilian diplomat."""
    # crest fins
    d.polygon([(24, 3), (18, 12), (30, 12)], fill=eye_col, outline=OUTLINE)
    d.polygon([(17, 9), (12, 18), (20, 16)], fill=eye_col, outline=OUTLINE)
    d.polygon([(31, 9), (36, 18), (28, 16)], fill=eye_col, outline=OUTLINE)
    # head
    d.polygon([(15, 11), (33, 11), (31, 30), (17, 30)], fill=skin, outline=OUTLINE)
    d.polygon([(24, 11), (33, 11), (31, 30), (24, 30)], fill=skin_sh)
    # slitted amber eyes
    d.rectangle([17, 17, 23, 23], fill=eye_col, outline=OUTLINE)
    d.rectangle([26, 17, 32, 23], fill=eye_col, outline=OUTLINE)
    d.line([(20, 17), (20, 22)], fill=OUTLINE, width=1)
    d.line([(29, 17), (29, 22)], fill=OUTLINE, width=1)
    # mouth
    d.line([(20, 27), (28, 27)], fill=(22, 58, 34), width=1)


def head_hive(d, skin, skin_sh, eye_col, armor_hi):
    """Xylar: iridescent insectoid envoy."""
    # antennae
    d.line([(19, 10), (12, 3)], fill=skin, width=1)
    d.line([(29, 10), (36, 3)], fill=skin, width=1)
    d.point([(12, 3), (36, 3)], fill=eye_col)
    # head
    d.polygon([(16, 9), (32, 9), (30, 26), (24, 31), (18, 26)], fill=skin, outline=OUTLINE)
    d.polygon([(24, 9), (32, 9), (30, 26), (24, 31)], fill=skin_sh)
    # compound eyes
    d.rectangle([17, 14, 23, 22], fill=eye_col, outline=OUTLINE)
    d.rectangle([26, 14, 32, 22], fill=eye_col, outline=OUTLINE)
    d.point([(19, 16), (28, 16)], fill=(255, 255, 220))
    # mandibles
    d.polygon([(21, 27), (24, 31), (19, 31)], fill=armor_hi)
    d.polygon([(27, 27), (24, 31), (29, 31)], fill=armor_hi)


def head_shadow(d, skin, skin_sh, eye_col, armor_hi):
    """Umbrans: hooded shadowy spymaster with glowing visor."""
    # hood
    d.polygon([(13, 30), (16, 8), (24, 4), (32, 8), (35, 30)], fill=armor_hi, outline=OUTLINE)
    d.polygon([(24, 4), (32, 8), (35, 30), (24, 30)], fill=skin_sh)
    # dark face
    d.ellipse([18, 13, 30, 28], fill=(16, 14, 26), outline=(52, 38, 78))
    # glowing visor
    d.polygon([(19, 17), (23, 18), (23, 21), (19, 20)], fill=eye_col)
    d.polygon([(29, 17), (25, 18), (25, 21), (29, 20)], fill=eye_col)
    d.point([(21, 18), (27, 18)], fill=(255, 255, 255))


def head_bridge(d, skin, skin_sh, eye_col, armor_hi):
    """Nyxari: noble feline star-hunter."""
    # pointed ears
    d.polygon([(17, 13), (15, 3), (24, 10)], fill=skin, outline=OUTLINE)
    d.polygon([(31, 13), (33, 3), (24, 10)], fill=skin_sh, outline=OUTLINE)
    # head
    d.ellipse([17, 9, 31, 29], fill=skin, outline=OUTLINE)
    d.pieslice([24, 9, 31, 29], 270, 90, fill=skin_sh)
    # fierce feline eyes
    d.polygon([(19, 15), (24, 16), (23, 19), (19, 18)], fill=eye_col)
    d.polygon([(29, 15), (24, 16), (25, 19), (29, 18)], fill=eye_col)
    d.point([(21, 16), (27, 16)], fill=OUTLINE)
    # muzzle
    d.polygon([(22, 23), (26, 23), (24, 26)], fill=(64, 32, 32))
    d.line([(21, 27), (24, 26), (27, 27)], fill=(64, 32, 32), width=1)


def head_helm(d, skin, skin_sh, eye_col, armor_hi):
    """Altair: angular armored star-architect helm."""
    # antenna
    d.line([(30, 7), (35, 2)], fill=armor_hi, width=1)
    d.point([(35, 2)], fill=eye_col)
    # helm crest
    d.polygon([(20, 5), (24, 1), (28, 5)], fill=armor_hi, outline=OUTLINE)
    # helm
    d.polygon([(15, 9), (33, 9), (31, 27), (17, 27)], fill=skin, outline=OUTLINE)
    d.polygon([(24, 9), (33, 9), (31, 27), (24, 27)], fill=skin_sh)
    # glowing visor
    d.rectangle([17, 14, 31, 21], fill=(20, 28, 42), outline=OUTLINE)
    d.rectangle([18, 15, 30, 19], fill=eye_col)
    d.line([(19, 16), (29, 16)], fill=(255, 255, 255), width=1)
    # jaw vent
    d.line([(20, 24), (28, 24)], fill=armor_hi, width=1)


# ---------------------------------------------------------------------------
# Race definitions (id, archetype, palette)
# ---------------------------------------------------------------------------

RACES = [
    # id, style, bg_top, bg_bot, accent, skin, skin_sh, armor, armor_hi, eye_col
    ("terrans", "human", (26, 40, 72), (58, 96, 150), (120, 195, 255),
     (214, 172, 138), (168, 128, 96), (38, 52, 88), (72, 96, 142), (30, 40, 60)),
    ("aetherians", "crystal", (12, 24, 58), (30, 66, 118), (95, 224, 255),
     (156, 198, 232), (112, 152, 194), (42, 78, 122), (96, 148, 190), (110, 242, 255)),
    ("torvaks", "forge", (36, 18, 14), (92, 44, 26), (242, 168, 72),
     (168, 118, 86), (124, 82, 56), (96, 108, 126), (165, 182, 206), (255, 210, 95)),
    ("virex", "cavern", (10, 32, 24), (26, 76, 54), (105, 232, 142),
     (76, 162, 92), (48, 116, 64), (44, 58, 40), (96, 148, 92), (255, 204, 64)),
    ("xylar", "hive", (28, 22, 10), (76, 58, 22), (240, 196, 72),
     (152, 128, 52), (104, 84, 30), (68, 78, 42), (128, 152, 72), (255, 232, 85)),
    ("umbrans", "shadow", (16, 10, 30), (46, 26, 76), (182, 116, 252),
     (42, 34, 58), (24, 18, 38), (38, 32, 56), (76, 62, 108), (198, 132, 255)),
    ("nyxari", "bridge", (38, 12, 18), (90, 28, 40), (248, 110, 96),
     (208, 154, 92), (156, 108, 58), (64, 74, 94), (132, 148, 178), (120, 242, 145)),
    ("altair", "helm", (18, 30, 54), (44, 74, 110), (92, 214, 255),
     (148, 178, 206), (100, 128, 158), (52, 66, 96), (118, 150, 188), (96, 230, 255)),
]

HEADS = {
    "human": head_human,
    "crystal": head_crystal,
    "forge": head_forge,
    "cavern": head_cavern,
    "hive": head_hive,
    "shadow": head_shadow,
    "bridge": head_bridge,
    "helm": head_helm,
}


def main() -> None:
    for i, (rid, style, bg_top, bg_bot, accent, skin, skin_sh, armor, armor_hi, eye_col) in enumerate(RACES):
        img = make_bg(bg_top, bg_bot, accent, i + 1)
        d = ImageDraw.Draw(img)
        draw_shoulders(d, armor, armor_hi, accent)
        HEADS[style](d, skin, skin_sh, eye_col, armor_hi)
        finish(img, rid)
    print(f"Generated {len(RACES)} consistent 96x96 faction portraits.")


if __name__ == "__main__":
    main()
