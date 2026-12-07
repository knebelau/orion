#!/usr/bin/env python3
"""Deterministic retro sci-fi pixelart sprite generator for Orion 4X (M33).

Generates:
- 10 Biome panoramas (320x120 px) in assets/sprites/biomes/<biome>.png
- 16 1:1 Building sprites (32x32 px, transparent RGBA) in assets/sprites/buildings/<id>.png

Any generated PNG can later be replaced 1:1 with hand-drawn pixelart.
"""

import math
import os
import struct
import zlib

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def write_png(rel_path: str, w: int, h: int, pixels: list) -> None:
    path = os.path.join(ROOT, rel_path)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    raw = bytearray()
    for y in range(h):
        raw.append(0)
        row = pixels[y]
        for x in range(w):
            c = row[x]
            if len(c) == 3:
                raw.extend((c[0], c[1], c[2], 255))
            else:
                raw.extend(c)

    def chunk(tag: bytes, data: bytes) -> bytes:
        return (
            struct.pack(">I", len(data))
            + tag
            + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    png = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", zlib.compress(bytes(raw), 9))
        + chunk(b"IEND", b"")
    )
    with open(path, "wb") as f:
        f.write(png)


def blank(w: int, h: int) -> list:
    return [[(0, 0, 0, 0) for _ in range(w)] for _ in range(h)]


def rect(px: list, x0: int, y0: int, x1: int, y1: int, col: tuple) -> None:
    h, w = len(px), len(px[0])
    for y in range(max(0, y0), min(h, y1)):
        for x in range(max(0, x0), min(w, x1)):
            px[y][x] = col


def circle(px: list, cx: float, cy: float, r: float, col: tuple, hollow: bool = False) -> None:
    h, w = len(px), len(px[0])
    for y in range(h):
        for x in range(w):
            d2 = (x - cx) ** 2 + (y - cy) ** 2
            if hollow:
                if (r - 1.3) ** 2 <= d2 <= (r + 0.6) ** 2:
                    px[y][x] = col
            elif d2 <= r ** 2:
                px[y][x] = col


def lerp_col(a: tuple, b: tuple, t: float) -> tuple:
    t = max(0.0, min(1.0, t))
    return (
        int(a[0] + (b[0] - a[0]) * t),
        int(a[1] + (b[1] - a[1]) * t),
        int(a[2] + (b[2] - a[2]) * t),
        255,
    )


def generate_biome_panorama(
    name: str,
    sky_top: tuple,
    sky_bot: tuple,
    far_hill: tuple,
    near_hill: tuple,
    ground_top: tuple,
    ground_bot: tuple,
    accent: tuple,
    seed: int,
    style: str = "hills",
) -> None:
    w, h = 320, 120
    px = blank(w, h)
    horizon = 66

    # 1. Banded retro sky gradient
    for y in range(horizon + 4):
        band = int((y / max(1, horizon)) * 8) / 8.0
        col = lerp_col(sky_top, sky_bot, band)
        for x in range(w):
            px[y][x] = col

    # 2. Deterministic pixel stars + distant moon
    for i in range(42):
        hv = (i * 2654435761 + seed * 97531) & 0xFFFFFFFF
        sx = hv % w
        sy = (hv >> 10) % (horizon - 12)
        bright = 185 + (hv % 70)
        px[sy][sx] = (bright, bright, min(255, bright + 15), 255)
    moon_x = 45 + (seed * 37) % 230
    moon_y = 18 + (seed * 13) % 18
    circle(px, moon_x, moon_y, 7.0, lerp_col(accent, (240, 245, 255), 0.55))

    # 3. Far mountain / dune / iceberg silhouette
    for x in range(w):
        if style == "craters":
            mh = 8 + int(6 * math.sin(x * 0.04 + seed) + 4 * math.cos(x * 0.09))
        elif style == "ocean":
            mh = 4 + int(3 * math.sin(x * 0.05 + seed))
        elif style == "dunes":
            mh = 10 + int(8 * math.sin(x * 0.03 + seed) + 3 * math.sin(x * 0.07))
        else:
            mh = 14 + int(10 * math.sin(x * 0.028 + seed) + 5 * math.cos(x * 0.075 + seed))
        for y in range(max(0, horizon - mh), horizon + 2):
            px[y][x] = far_hill

    # 4. Near ridge
    for x in range(w):
        nh = 6 + int(5 * math.sin(x * 0.045 + seed * 2.1) + 2 * math.cos(x * 0.11))
        for y in range(max(0, horizon - nh + 3), horizon + 4):
            px[y][x] = near_hill

    # 5. Ground plane with retro dithered pixel texture
    for y in range(horizon, h):
        t = (y - horizon) / max(1, h - horizon - 1)
        base = lerp_col(ground_top, ground_bot, int(t * 5) / 5.0)
        for x in range(w):
            col = base
            if (x * 7 + y * 13 + seed) % 29 == 0:
                col = accent
            elif style == "ocean" and (y % 4 == 0) and ((x + y * 3) % 18 < 6):
                col = accent
            elif style == "craters" and ((x - 80) ** 2 + (y - 95) ** 2 < 140 or (x - 220) ** 2 + (y - 88) ** 2 < 100):
                col = near_hill
            px[y][x] = col

    write_png(f"assets/sprites/biomes/{name}.png", w, h, px)


def generate_building_sprite(building_id: str) -> None:
    px = blank(32, 32)
    dark = (22, 28, 42, 255)
    steel = (115, 132, 158, 255)
    steel_hi = (170, 190, 218, 255)
    gold = (242, 198, 72, 255)
    cyan = (95, 220, 255, 255)
    green = (95, 220, 130, 255)
    red = (238, 92, 92, 255)
    orange = (242, 148, 68, 255)
    purple = (178, 118, 245, 255)

    # Base foundation for surface buildings
    is_orbital = building_id in {
        "orbital_shipyard",
        "star_base",
        "star_fortress",
        "artemis_system_net",
        "planetary_shield_gen",
    }
    if not is_orbital:
        rect(px, 3, 25, 29, 29, dark)
        rect(px, 4, 24, 28, 27, steel)

    if building_id == "hydroponic_farm":
        circle(px, 16, 20, 10, (48, 138, 86, 255))
        circle(px, 16, 20, 10, green, hollow=True)
        rect(px, 6, 20, 26, 25, (38, 115, 72, 255))
        rect(px, 10, 16, 22, 22, (140, 245, 165, 255))
    elif building_id == "soil_enrichment":
        rect(px, 13, 6, 19, 24, steel)
        rect(px, 14, 4, 18, 8, green)
        rect(px, 7, 17, 25, 24, (55, 165, 92, 255))
        rect(px, 9, 13, 23, 16, green)
    elif building_id == "cloning_center":
        rect(px, 5, 12, 27, 25, steel)
        rect(px, 7, 14, 12, 22, green)
        rect(px, 14, 14, 19, 22, cyan)
        rect(px, 21, 14, 25, 22, green)
        rect(px, 9, 8, 23, 12, steel_hi)
    elif building_id == "automated_factory":
        rect(px, 5, 14, 27, 25, (125, 96, 72, 255))
        rect(px, 7, 6, 11, 15, steel)
        rect(px, 13, 8, 17, 15, steel)
        rect(px, 8, 4, 10, 6, orange)
        rect(px, 9, 18, 14, 22, orange)
        rect(px, 18, 18, 23, 22, orange)
    elif building_id == "robo_miner_plant":
        rect(px, 6, 10, 26, 25, (112, 86, 66, 255))
        rect(px, 12, 4, 20, 12, gold)
        rect(px, 14, 12, 18, 25, dark)
        rect(px, 15, 14, 17, 24, orange)
    elif building_id == "fusion_plant":
        circle(px, 16, 16, 9, steel)
        circle(px, 16, 16, 6, cyan)
        circle(px, 16, 16, 3, (235, 250, 255, 255))
        rect(px, 5, 22, 27, 25, steel_hi)
    elif building_id == "research_lab":
        circle(px, 16, 15, 8, steel_hi)
        rect(px, 6, 16, 26, 25, steel)
        rect(px, 14, 5, 18, 12, cyan)
        rect(px, 9, 19, 13, 22, cyan)
        rect(px, 19, 19, 23, 22, cyan)
    elif building_id == "quantum_institute":
        rect(px, 10, 5, 22, 24, (58, 78, 135, 255))
        circle(px, 16, 12, 5, purple)
        circle(px, 16, 12, 2, cyan)
        rect(px, 6, 20, 26, 25, steel_hi)
    elif building_id == "trade_hub":
        rect(px, 6, 12, 13, 25, gold)
        rect(px, 13, 7, 20, 25, (212, 165, 52, 255))
        rect(px, 20, 14, 26, 25, gold)
        rect(px, 15, 10, 18, 14, (255, 248, 195, 255))
    elif building_id == "galactic_currency_exchange":
        rect(px, 12, 3, 20, 25, gold)
        rect(px, 6, 13, 26, 25, (190, 142, 42, 255))
        circle(px, 16, 9, 4, (255, 248, 190, 255))
    elif building_id == "missile_base":
        rect(px, 5, 16, 27, 25, (135, 65, 65, 255))
        rect(px, 8, 8, 12, 17, steel_hi)
        rect(px, 20, 8, 24, 17, steel_hi)
        rect(px, 9, 5, 11, 8, red)
        rect(px, 21, 5, 23, 8, red)
    elif building_id == "orbital_shipyard":
        rect(px, 4, 8, 28, 12, steel_hi)
        rect(px, 4, 20, 28, 24, steel_hi)
        rect(px, 6, 12, 10, 20, steel)
        rect(px, 22, 12, 26, 20, steel)
        rect(px, 12, 14, 20, 18, cyan)
    elif building_id == "star_base":
        circle(px, 16, 16, 11, steel, hollow=True)
        circle(px, 16, 16, 6, steel_hi)
        circle(px, 16, 16, 3, gold)
        rect(px, 3, 15, 29, 17, steel_hi)
    elif building_id == "star_fortress":
        circle(px, 16, 16, 13, gold, hollow=True)
        circle(px, 16, 16, 9, steel)
        circle(px, 16, 16, 4, red)
        rect(px, 2, 14, 30, 18, steel_hi)
        rect(px, 14, 2, 18, 30, steel_hi)
    elif building_id == "planetary_shield_gen":
        circle(px, 16, 18, 12, cyan, hollow=True)
        circle(px, 16, 18, 8, (140, 235, 255, 180), hollow=True)
        rect(px, 11, 20, 21, 27, steel_hi)
        rect(px, 14, 15, 18, 21, cyan)
    elif building_id == "artemis_system_net":
        for cx, cy in [(8, 10), (24, 10), (16, 16), (8, 23), (24, 23)]:
            circle(px, cx, cy, 3, purple)
            circle(px, cx, cy, 1.5, cyan)
        rect(px, 8, 10, 24, 11, (140, 210, 255, 180))
        rect(px, 8, 23, 24, 24, (140, 210, 255, 180))

    write_png(f"assets/sprites/buildings/{building_id}.png", 32, 32, px)


def main() -> None:
    biomes = [
        ("gaia", (10, 28, 64), (36, 98, 148), (30, 102, 74), (44, 132, 82), (56, 158, 88), (38, 118, 64), (145, 245, 175, 255), 1, "hills"),
        ("terran", (12, 26, 62), (42, 88, 138), (44, 86, 72), (46, 112, 68), (62, 136, 78), (42, 102, 58), (120, 210, 140, 255), 2, "hills"),
        ("ocean", (10, 24, 58), (30, 76, 136), (26, 64, 118), (22, 82, 142), (32, 108, 175), (20, 74, 138), (130, 215, 255, 255), 3, "ocean"),
        ("swamp", (18, 32, 30), (44, 72, 54), (42, 68, 46), (52, 84, 50), (68, 102, 56), (44, 72, 42), (145, 198, 92, 255), 4, "hills"),
        ("arid", (34, 24, 48), (112, 74, 58), (108, 76, 52), (136, 96, 56), (162, 118, 66), (126, 88, 48), (225, 185, 115, 255), 5, "dunes"),
        ("desert", (38, 26, 46), (136, 86, 54), (138, 96, 54), (168, 122, 64), (194, 148, 78), (156, 112, 56), (245, 212, 135, 255), 6, "dunes"),
        ("tundra", (14, 24, 52), (48, 78, 118), (88, 118, 148), (118, 148, 174), (156, 184, 206), (124, 154, 182), (225, 242, 255, 255), 7, "hills"),
        ("barren", (10, 12, 22), (32, 36, 48), (58, 62, 74), (74, 78, 90), (96, 100, 112), (72, 76, 88), (145, 150, 165, 255), 8, "craters"),
        ("toxic", (20, 36, 20), (62, 92, 34), (66, 88, 36), (86, 112, 42), (108, 138, 48), (74, 98, 34), (188, 232, 74, 255), 9, "craters"),
        ("radiated", (38, 14, 30), (96, 36, 58), (84, 42, 58), (112, 52, 68), (136, 64, 82), (96, 42, 58), (242, 125, 155, 255), 10, "craters"),
    ]
    for b in biomes:
        generate_biome_panorama(*b)

    buildings = [
        "hydroponic_farm",
        "automated_factory",
        "research_lab",
        "trade_hub",
        "orbital_shipyard",
        "soil_enrichment",
        "fusion_plant",
        "quantum_institute",
        "missile_base",
        "star_base",
        "robo_miner_plant",
        "cloning_center",
        "galactic_currency_exchange",
        "planetary_shield_gen",
        "star_fortress",
        "artemis_system_net",
    ]
    for bid in buildings:
        generate_building_sprite(bid)

    print(f"Generated {len(biomes)} biome panoramas (320x120) and {len(buildings)} building sprites (32x32).")


if __name__ == "__main__":
    main()
