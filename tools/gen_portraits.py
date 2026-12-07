#!/usr/bin/env python3
"""Generates 96x96 retro 16-bit faction portraits for Orion 4X (M48).
Uses Nano Banana image for terrans (if present) and detailed 16-bit pixelart for alien factions;
each PNG in assets/sprites/races/<race_id>.png can be replaced 1:1 at any time.
"""

import math
import os
from PIL import Image, ImageDraw

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "assets", "sprites", "races")
os.makedirs(OUT, exist_ok=True)


def make_bg(w: int, h: int, top: tuple, bot: tuple, accent: tuple, seed: int) -> Image.Image:
    img = Image.new("RGB", (w, h))
    px = img.load()
    for y in range(h):
        t = y / max(1, h - 1)
        band = int(t * 10) / 10.0
        r = int(top[0] + (bot[0] - top[0]) * band)
        g = int(top[1] + (bot[1] - top[1]) * band)
        b = int(top[2] + (bot[2] - top[2]) * band)
        for x in range(w):
            px[x, y] = (r, g, b)
    d = ImageDraw.Draw(img)
    # Subtle retro sci-fi architectural frame & glowing background panels
    for i in range(18):
        hv = (i * 2654435761 + seed * 97531) & 0xFFFFFFFF
        sx = hv % w
        sy = (hv >> 10) % (h // 2)
        d.point((sx, sy), fill=accent)
    d.rectangle([4, 4, w - 5, h - 5], outline=accent, width=1)
    return img


def draw_alien_portrait(
    race_id: str,
    bg_top: tuple,
    bg_bot: tuple,
    accent: tuple,
    skin: tuple,
    skin_sh: tuple,
    armor: tuple,
    armor_hi: tuple,
    eye_col: tuple,
    style: str,
    seed: int,
) -> None:
    w, h = 96, 96
    img = make_bg(w, h, bg_top, bg_bot, accent, seed)
    d = ImageDraw.Draw(img)

    # Background hall motif
    if style == "crystal":
        for cx in (16, 80):
            d.polygon([(cx, 12), (cx - 8, 56), (cx + 8, 56)], fill=(40, 78, 122), outline=accent)
    elif style == "forge":
        for gx in (14, 82):
            d.rectangle([gx - 5, 16, gx + 5, 80], fill=(72, 42, 30), outline=(140, 82, 46))
    elif style == "hive":
        for hx, hy in [(18, 22), (78, 22), (16, 48), (80, 48)]:
            d.regular_polygon((hx, hy, 10), 6, fill=(72, 54, 24), outline=accent)
    elif style == "cavern":
        for cx in (14, 82):
            d.ellipse([cx - 10, 20, cx + 10, 62], fill=(24, 68, 52), outline=accent)
    elif style == "shadow":
        d.line([(8, 18), (88, 18)], fill=(95, 58, 140), width=1)
        d.line([(8, 78), (88, 78)], fill=(95, 58, 140), width=1)
    elif style == "bridge":
        d.rectangle([10, 12, 86, 38], fill=(42, 16, 24), outline=accent)

    # Shoulders & armor/robes
    d.pieslice([10, 58, 86, 132], 180, 360, fill=armor, outline=(14, 18, 28))
    d.pieslice([14, 60, 52, 126], 180, 290, fill=armor_hi)
    # Ornate collar / pauldrons
    d.polygon([(26, 66), (48, 78), (70, 66), (62, 88), (34, 88)], fill=accent, outline=(14, 18, 28))
    d.rectangle([40, 56, 56, 70], fill=skin_sh)

    # Head shape by species archetype
    if style == "crystal":  # Aetherians: tall serene cerebral head
        d.ellipse([28, 14, 68, 62], fill=skin, outline=(14, 18, 28))
        d.pieslice([48, 14, 68, 62], 270, 90, fill=skin_sh)
        # Luminous eyes
        d.ellipse([34, 34, 44, 42], fill=eye_col, outline=(14, 18, 28))
        d.ellipse([52, 34, 62, 42], fill=eye_col, outline=(14, 18, 28))
        d.point([(38, 37), (56, 37)], fill=(255, 255, 255))
        d.line([(44, 51), (52, 51)], fill=(42, 68, 92), width=1)
    elif style == "forge":  # Torvaks: broad heavy-jawed warrior-engineer
        d.rounded_rectangle([24, 18, 72, 64], radius=10, fill=skin, outline=(14, 18, 28))
        d.rectangle([50, 18, 72, 64], fill=skin_sh)
        # Brow ridge & beard/jaw armor
        d.rectangle([28, 30, 68, 36], fill=(44, 32, 26))
        d.rectangle([32, 36, 42, 41], fill=eye_col)
        d.rectangle([54, 36, 64, 41], fill=eye_col)
        d.rectangle([30, 52, 66, 63], fill=(56, 42, 34), outline=(14, 18, 28))
        d.line([(40, 56), (56, 56)], fill=armor_hi, width=2)
    elif style == "cavern":  # Virex: crested reptilian diplomat
        # Crest fins
        d.polygon([(48, 8), (38, 22), (58, 22)], fill=accent, outline=(14, 18, 28))
        d.polygon([(30, 20), (66, 20), (60, 62), (36, 62)], fill=skin, outline=(14, 18, 28))
        d.polygon([(48, 20), (66, 20), (60, 62), (48, 62)], fill=skin_sh)
        # Slitted amber eyes
        d.ellipse([33, 33, 44, 41], fill=eye_col, outline=(14, 18, 28))
        d.ellipse([52, 33, 63, 41], fill=eye_col, outline=(14, 18, 28))
        d.line([(38, 34), (38, 40)], fill=(14, 18, 28), width=2)
        d.line([(57, 34), (57, 40)], fill=(14, 18, 28), width=2)
        d.line([(41, 52), (55, 52)], fill=(22, 58, 34), width=2)
    elif style == "hive":  # Xylar: iridescent insectoid envoy
        # Antennae
        d.line([(38, 20), (26, 8)], fill=skin, width=2)
        d.line([(58, 20), (70, 8)], fill=skin, width=2)
        d.polygon([(30, 20), (66, 20), (62, 52), (48, 64), (34, 52)], fill=skin, outline=(14, 18, 28))
        d.polygon([(48, 20), (66, 20), (62, 52), (48, 64)], fill=skin_sh)
        # Large compound eyes
        d.ellipse([31, 28, 45, 44], fill=eye_col, outline=(14, 18, 28))
        d.ellipse([51, 28, 65, 44], fill=eye_col, outline=(14, 18, 28))
        d.point([(36, 33), (56, 33)], fill=(255, 255, 220))
        # Mandibles
        d.polygon([(42, 54), (47, 63), (40, 62)], fill=armor_hi)
        d.polygon([(54, 54), (49, 63), (56, 62)], fill=armor_hi)
    elif style == "shadow":  # Umbrans: hooded shadowy spymaster with glowing visor
        d.polygon([(20, 64), (26, 16), (48, 8), (70, 16), (76, 64)], fill=armor, outline=(14, 18, 28))
        d.ellipse([30, 20, 66, 60], fill=(16, 14, 26), outline=(52, 38, 78))
        # Glowing violet-cyan eyes/visor
        d.polygon([(34, 36), (45, 38), (44, 42), (35, 41)], fill=eye_col)
        d.polygon([(62, 36), (51, 38), (52, 42), (61, 41)], fill=eye_col)
        d.point([(39, 39), (57, 39)], fill=(255, 255, 255))
    elif style == "bridge":  # Nyxari: noble feline star-hunter
        # Pointed ears
        d.polygon([(26, 30), (24, 10), (40, 22)], fill=skin, outline=(14, 18, 28))
        d.polygon([(70, 30), (72, 10), (56, 22)], fill=skin_sh, outline=(14, 18, 28))
        d.ellipse([27, 20, 69, 62], fill=skin, outline=(14, 18, 28))
        d.pieslice([48, 20, 69, 62], 270, 90, fill=skin_sh)
        # Fierce feline eyes & muzzle
        d.polygon([(33, 35), (44, 37), (42, 41), (34, 40)], fill=eye_col)
        d.polygon([(63, 35), (52, 37), (54, 41), (62, 40)], fill=eye_col)
        d.point([(38, 38), (58, 38)], fill=(14, 18, 28))
        d.polygon([(45, 46), (51, 46), (48, 50)], fill=(64, 32, 32))
        d.line([(43, 53), (48, 50), (53, 53)], fill=(64, 32, 32), width=1)

    q = img.quantize(colors=64, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
    q.save(os.path.join(OUT, f"{race_id}.png"), format="PNG", optimize=True)


def main() -> None:
    # 1-2. Terrans & Torvaks from Nano Banana generated images
    nano_sources = {
        "terrans": "/home/knebelau/.gemini/antigravity-cli/brain/7f671a17-6db0-4984-8e19-d1a520844fc2/terran_commander_portrait_v2_1796637623650.jpg",
        "torvaks": "/home/knebelau/.gemini/antigravity-cli/brain/7f671a17-6db0-4984-8e19-d1a520844fc2/torvak_warlord_engineer_portrait_1796637661032.jpg",
    }
    for rid, src in nano_sources.items():
        if os.path.exists(src):
            im = Image.open(src).convert("RGB")
            s = min(im.size)
            left = (im.width - s) // 2
            top = (im.height - s) // 2
            im = im.crop((left, top, left + s, top + s)).resize((96, 96), Image.Resampling.LANCZOS)
            q = im.quantize(colors=96, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
            q.save(os.path.join(OUT, f"{rid}.png"), format="PNG", optimize=True)

    # 3-7. Original alien factions
    draw_alien_portrait("aetherians", (12, 24, 58), (28, 64, 118), (95, 224, 255), (156, 198, 232), (112, 152, 194), (195, 214, 238), (232, 242, 255), (110, 242, 255), "crystal", 2)
    if not os.path.exists(os.path.join(OUT, "torvaks.png")):
        draw_alien_portrait("torvaks", (36, 18, 14), (88, 42, 26), (242, 168, 72), (168, 118, 86), (124, 82, 56), (96, 108, 126), (165, 182, 206), (255, 210, 95), "forge", 3)
    draw_alien_portrait("virex", (10, 32, 24), (24, 74, 52), (105, 232, 142), (76, 162, 92), (48, 116, 64), (186, 146, 54), (242, 206, 96), (255, 204, 64), "cavern", 4)
    draw_alien_portrait("xylar", (28, 22, 10), (74, 56, 22), (240, 196, 72), (152, 128, 52), (104, 84, 30), (68, 78, 42), (128, 152, 72), (255, 232, 85), "hive", 5)
    draw_alien_portrait("umbrans", (16, 10, 30), (44, 24, 74), (182, 116, 252), (42, 34, 58), (24, 18, 38), (38, 32, 56), (76, 62, 108), (198, 132, 255), "shadow", 6)
    draw_alien_portrait("nyxari", (38, 12, 18), (88, 26, 38), (248, 110, 96), (208, 154, 92), (156, 108, 58), (64, 74, 94), (132, 148, 178), (120, 242, 145), "bridge", 7)
    print("Generated 7 96x96 faction portraits.")


if __name__ == "__main__":
    main()
