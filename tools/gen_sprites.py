#!/usr/bin/env python3
"""Deterministic Civ-3-inspired retro sci-fi pixelart generator for Orion 4X (M33/M36).

Generates:
- 10 detailed Biome panoramas (320x120 px) in assets/sprites/biomes/<biome>.png
  with layered skies, ringed moons, clouds, shaded mountains, biome landmarks,
  rivers/pools, and a Civ-3-style colony terrace & road plaza.
- 16 detailed 2.5D isometric-style Building sprites (32x32 px, transparent RGBA)
  in assets/sprites/buildings/<id>.png with outlines, sunlit/shaded facades,
  lit windows, domes, spires, and orbital trusses.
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


def clamp8(v: float) -> int:
    return max(0, min(255, int(v)))


def shade(col: tuple, factor: float) -> tuple:
    a = col[3] if len(col) > 3 else 255
    return (clamp8(col[0] * factor), clamp8(col[1] * factor), clamp8(col[2] * factor), a)


def lerp_col(a: tuple, b: tuple, t: float) -> tuple:
    t = max(0.0, min(1.0, t))
    return (
        clamp8(a[0] + (b[0] - a[0]) * t),
        clamp8(a[1] + (b[1] - a[1]) * t),
        clamp8(a[2] + (b[2] - a[2]) * t),
        255,
    )


def put(px: list, x: int, y: int, col: tuple) -> None:
    h, w = len(px), len(px[0])
    if 0 <= x < w and 0 <= y < h:
        if len(col) == 3:
            px[y][x] = (col[0], col[1], col[2], 255)
        elif col[3] >= 250:
            px[y][x] = col
        elif col[3] > 0:
            dst = px[y][x]
            a = col[3] / 255.0
            px[y][x] = (
                clamp8(dst[0] * (1.0 - a) + col[0] * a),
                clamp8(dst[1] * (1.0 - a) + col[1] * a),
                clamp8(dst[2] * (1.0 - a) + col[2] * a),
                min(255, dst[3] + col[3]),
            )


def rect(px: list, x0: int, y0: int, x1: int, y1: int, col: tuple) -> None:
    h, w = len(px), len(px[0])
    for y in range(max(0, y0), min(h, y1)):
        for x in range(max(0, x0), min(w, x1)):
            put(px, x, y, col)


def line(px: list, x0: int, y0: int, x1: int, y1: int, col: tuple) -> None:
    dx = abs(x1 - x0)
    dy = abs(y1 - y0)
    sx = 1 if x0 < x1 else -1
    sy = 1 if y0 < y1 else -1
    err = dx - dy
    x, y = x0, y0
    while True:
        put(px, x, y, col)
        if x == x1 and y == y1:
            break
        e2 = 2 * err
        if e2 > -dy:
            err -= dy
            x += sx
        if e2 < dx:
            err += dx
            y += sy


def circle(px: list, cx: float, cy: float, r: float, col: tuple, hollow: bool = False) -> None:
    h, w = len(px), len(px[0])
    for y in range(max(0, int(cy - r - 2)), min(h, int(cy + r + 3))):
        for x in range(max(0, int(cx - r - 2)), min(w, int(cx + r + 3))):
            d2 = (x - cx) ** 2 + (y - cy) ** 2
            if hollow:
                if (r - 1.2) ** 2 <= d2 <= (r + 0.55) ** 2:
                    put(px, x, y, col)
            elif d2 <= r ** 2:
                put(px, x, y, col)


def ellipse(px: list, cx: float, cy: float, rx: float, ry: float, col: tuple) -> None:
    h, w = len(px), len(px[0])
    for y in range(max(0, int(cy - ry - 1)), min(h, int(cy + ry + 2))):
        for x in range(max(0, int(cx - rx - 1)), min(w, int(cx + rx + 2))):
            if ((x - cx) / max(0.5, rx)) ** 2 + ((y - cy) / max(0.5, ry)) ** 2 <= 1.0:
                put(px, x, y, col)


def add_outline(px: list, outline_col: tuple = (14, 18, 28, 255)) -> None:
    """Adds a crisp 1px dark pixelart outline around opaque pixels."""
    h, w = len(px), len(px[0])
    to_outline = []
    for y in range(h):
        for x in range(w):
            if px[y][x][3] == 0:
                for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
                    nx, ny = x + dx, y + dy
                    if 0 <= nx < w and 0 <= ny < h and px[ny][nx][3] > 180:
                        to_outline.append((x, y))
                        break
    for x, y in to_outline:
        px[y][x] = outline_col


def iso_building_box(
    px: list,
    x0: int,
    y0: int,
    x1: int,
    y1: int,
    front_col: tuple,
    roof_h: int = 3,
    split_x: int | None = None,
) -> None:
    """Draws a Civ-3 style 2.5D shaded building block: sunlit top, lit left facade, shaded right facade."""
    if split_x is None:
        split_x = x0 + int((x1 - x0) * 0.62)
    roof_col = shade(front_col, 1.28)
    side_col = shade(front_col, 0.72)
    rect(px, x0, y0, x1, y0 + roof_h, roof_col)
    rect(px, x0, y0 + roof_h, split_x, y1, front_col)
    rect(px, split_x, y0 + roof_h, x1, y1, side_col)
    # Crisp top-left highlight edge
    line(px, x0, y0, x1 - 1, y0, shade(front_col, 1.45))


def draw_pixel_tree(px: list, tx: int, ty: int, foliage: tuple, pine: bool = False) -> None:
    put(px, tx, ty, (72, 50, 34, 255))
    put(px, tx, ty - 1, (72, 50, 34, 255))
    hi = shade(foliage, 1.25)
    lo = shade(foliage, 0.72)
    if pine:
        for row, half in [(ty - 2, 2), (ty - 3, 2), (ty - 4, 1), (ty - 5, 1), (ty - 6, 0)]:
            for dx in range(-half, half + 1):
                put(px, tx + dx, row, hi if dx < 0 else (lo if dx > 0 else foliage))
    else:
        for dy in range(-5, -1):
            for dx in range(-2, 3):
                if abs(dx) + abs(dy + 3) <= 3:
                    put(px, tx + dx, ty + dy, hi if dx <= 0 and dy <= -4 else (lo if dx > 0 else foliage))


def generate_biome_panorama(
    name: str,
    sky_top: tuple,
    sky_bot: tuple,
    far_mtn: tuple,
    near_hill: tuple,
    ground_top: tuple,
    ground_bot: tuple,
    accent: tuple,
    seed: int,
    style: str,
) -> None:
    w, h = 320, 120
    px = blank(w, h)
    horizon = 62

    # 1. Layered retro sky with subtle Bayer dithering + warm horizon glow
    for y in range(horizon + 4):
        t = y / max(1, horizon)
        # 12 banded steps with checkerboard dither at transitions
        step_f = t * 10.0
        idx = int(step_f)
        frac = step_f - idx
        c0 = lerp_col(sky_top, sky_bot, idx / 10.0)
        c1 = lerp_col(sky_top, sky_bot, min(1.0, (idx + 1) / 10.0))
        for x in range(w):
            use_next = frac > 0.55 and ((x + y) % 2 == 0)
            px[y][x] = c1 if use_next else c0

    # Horizon atmospheric haze band
    haze = lerp_col(sky_bot, accent, 0.25)
    for y in range(horizon - 6, horizon + 2):
        alpha = int(55 * (1.0 - abs(y - (horizon - 2)) / 6.0))
        for x in range(w):
            put(px, x, y, (haze[0], haze[1], haze[2], max(0, alpha)))

    # 2. Twinkling pixel stars & distant ringed gas giant / moon
    for i in range(56):
        hv = (i * 2654435761 + seed * 97531) & 0xFFFFFFFF
        sx = hv % w
        sy = (hv >> 10) % (horizon - 18)
        bright = 165 + (hv % 90)
        put(px, sx, sy, (bright, bright, min(255, bright + 18), 255))
        if i % 9 == 0 and sy > 2:
            dim = (bright // 2, bright // 2, min(255, bright // 2 + 20), 180)
            put(px, sx - 1, sy, dim)
            put(px, sx + 1, sy, dim)

    moon_x = 48 + (seed * 43) % 210
    moon_y = 18 + (seed * 11) % 14
    moon_r = 8.0 if seed % 2 == 0 else 6.5
    moon_col = lerp_col(accent, (235, 240, 255), 0.52)
    moon_sh = lerp_col(sky_top, moon_col, 0.32)
    # Smoothly shaded crescent planet in sky
    for y in range(int(moon_y - moon_r - 1), int(moon_y + moon_r + 2)):
        for x in range(int(moon_x - moon_r - 1), int(moon_x + moon_r + 2)):
            if (x - moon_x) ** 2 + (y - moon_y) ** 2 <= moon_r ** 2:
                lit = ((x - (moon_x - moon_r * 0.32)) ** 2 + (y - (moon_y - moon_r * 0.22)) ** 2) <= (moon_r * 0.92) ** 2
                put(px, x, y, moon_col if lit else moon_sh)
    # Planetary ring on alternating biomes
    if seed % 2 == 0:
        ring_col = (moon_col[0], moon_col[1], moon_col[2], 150)
        for dx in range(-15, 16):
            rx = int(moon_x + dx)
            ry = int(moon_y + dx * 0.22 + 1)
            if abs(dx) > moon_r - 1 or dx > -2:
                put(px, rx, ry, ring_col)

    # Stylized pixel clouds (on atmospheric biomes)
    if style in {"terran", "gaia", "ocean", "tundra", "swamp"}:
        cloud_col = lerp_col(sky_bot, (240, 246, 255), 0.55)
        cloud_sh = lerp_col(sky_bot, cloud_col, 0.45)
        for ci in range(4):
            cx = (35 + ci * 78 + seed * 19) % (w - 40) + 15
            cy = 24 + (ci * 7 + seed * 3) % 18
            cw = 16 + (ci % 3) * 7
            ellipse(px, cx, cy, cw, 3.2, cloud_sh)
            ellipse(px, cx - 2, cy - 1, cw * 0.82, 2.4, cloud_col)

    # 3. Far mountain range with sunlit left & shadowed right slopes (+ snow caps)
    mtn_heights = []
    for x in range(w):
        if style == "ocean":
            mh = 5 + int(4 * math.sin(x * 0.035 + seed) + 2 * math.cos(x * 0.08))
        elif style == "desert":
            # Flat-topped mesas
            raw = 12 + 10 * math.sin(x * 0.025 + seed) + 5 * math.cos(x * 0.06)
            mh = min(18, int(raw))
        elif style == "craters":
            mh = 10 + int(7 * math.sin(x * 0.04 + seed) + 5 * abs(math.cos(x * 0.07)))
        else:
            mh = 16 + int(12 * abs(math.sin(x * 0.024 + seed)) + 6 * math.cos(x * 0.068 + seed))
        mtn_heights.append(mh)

    mtn_lit = shade(far_mtn, 1.24)
    mtn_sh = shade(far_mtn, 0.78)
    snow_cap = (228, 240, 252, 255)
    has_snow = style in {"terran", "gaia", "tundra"}
    for x in range(w):
        mh = mtn_heights[x]
        slope = mtn_heights[min(w - 1, x + 1)] - mtn_heights[max(0, x - 1)]
        top_y = max(4, horizon - mh)
        for y in range(top_y, horizon + 2):
            if has_snow and (y - top_y) < max(0, (mh - 19) // 2):
                col = snow_cap if slope >= 0 else shade(snow_cap, 0.82)
            else:
                col = mtn_lit if slope >= 0 else mtn_sh
            put(px, x, y, col)

    # 4. Mid-ground rolling hills / ridge
    hill_lit = shade(near_hill, 1.15)
    hill_sh = shade(near_hill, 0.82)
    ridge_y = []
    for x in range(w):
        nh = 7 + int(6 * math.sin(x * 0.038 + seed * 1.9) + 3 * math.cos(x * 0.095))
        ry = horizon - nh + 4
        ridge_y.append(ry)
        for y in range(max(0, ry), horizon + 6):
            put(px, x, y, hill_lit if y < ry + 2 else (near_hill if (x + y) % 3 != 0 else hill_sh))

    # 5. Foreground terrain plane with dithered grass/sand/rock/ocean strata
    for y in range(horizon, h):
        t = (y - horizon) / max(1, h - horizon - 1)
        band = int(t * 7) / 7.0
        base = lerp_col(ground_top, ground_bot, band)
        base_d = shade(base, 0.90)
        base_l = shade(base, 1.09)
        for x in range(w):
            hv = (x * 17 + y * 31 + seed * 13) % 37
            if hv == 0:
                col = base_l
            elif hv in (1, 2):
                col = base_d
            else:
                col = base
            put(px, x, y, col)

    # 6. Biome-specific Civ-3 environmental landmarks (rivers, trees, waves, craters, pools)
    if style in {"terran", "gaia", "tundra"}:
        # Winding river from horizon to foreground with sunlit shimmer
        water = (44, 118, 186, 255) if style != "tundra" else (112, 168, 212, 255)
        water_hi = (128, 206, 245, 255)
        bank = shade(ground_bot, 0.75)
        for y in range(horizon + 2, h):
            prog = (y - horizon) / max(1, h - horizon)
            rx = int(218 + math.sin(prog * 4.5 + seed) * 18 - prog * 36)
            rw = int(2 + prog * 11)
            for dx in range(-rw - 1, rw + 2):
                if abs(dx) >= rw:
                    put(px, rx + dx, y, bank)
                else:
                    shimmer = (y % 3 == 0) and ((rx + dx + y) % 5 == 0)
                    put(px, rx + dx, y, water_hi if shimmer else water)
        # Clusters of pixel trees along mid-ground hills
        foliage = (42, 134, 68, 255) if style != "tundra" else (72, 118, 108, 255)
        for ti in range(28):
            tx = 10 + (ti * 37 + seed * 11) % (w - 20)
            ty = horizon + 2 + (ti * 13) % 14
            if abs(tx - 160) < 42 and ty > horizon + 6:
                continue  # keep central plaza clear
            draw_pixel_tree(px, tx, ty, foliage, pine=(style == "tundra" or ti % 2 == 0))
    elif style == "ocean":
        # Ocean waves & floating colony island reef
        for y in range(horizon + 4, h, 4):
            for x in range(0, w, 14):
                wx = (x + (y * 5) + seed * 7) % (w - 8)
                line(px, wx, y, wx + 5, y, (145, 224, 255, 200))
        # Coral/basalt colony atoll platform in foreground
        ellipse(px, 160, 96, 128, 20, (56, 98, 118, 255))
        ellipse(px, 160, 94, 120, 16, (94, 136, 142, 255))
    elif style == "swamp":
        # Misty emerald pools & reeds
        for cx, cy, rx, ry in [(65, 86, 26, 7), (242, 92, 32, 8), (150, 76, 20, 5)]:
            ellipse(px, cx, cy, rx, ry, (36, 86, 68, 255))
            ellipse(px, cx - 3, cy - 1, rx * 0.65, ry * 0.5, (72, 142, 98, 255))
        for ti in range(18):
            tx = 14 + (ti * 41 + seed * 7) % (w - 28)
            ty = horizon + 3 + (ti * 9) % 12
            draw_pixel_tree(px, tx, ty, (58, 98, 52, 255), pine=False)
    elif style == "desert":
        # Wind-rippled dunes & small oasis
        for y in range(horizon + 6, h, 8):
            for x in range(w):
                if int(math.sin(x * 0.05 + y * 0.2) * 2) == 0:
                    put(px, x, y, shade(ground_top, 1.15))
        ellipse(px, 256, 84, 16, 5, (48, 136, 168, 255))
        for tx in (242, 248, 268):
            draw_pixel_tree(px, tx, 82, (62, 138, 66, 255), pine=False)
    elif style == "craters":
        # Rim-lit impact craters + glowing fissures/acid pools
        pool_col = accent if name in ("toxic", "radiated") else shade(ground_bot, 0.65)
        for cx, cy, rx, ry in [(58, 92, 22, 7), (246, 86, 26, 8), (125, 76, 14, 4)]:
            ellipse(px, cx, cy + 1, rx + 2, ry + 1, shade(ground_top, 1.28))
            ellipse(px, cx, cy, rx, ry, shade(ground_bot, 0.72))
            ellipse(px, cx, cy + 1, rx * 0.65, ry * 0.55, pool_col)

    # 7. Civ-3-style Colony Terrace, Paved Avenue & Landing Plaza in foreground
    plaza_y0 = 88
    plaza_y1 = 104
    road_col = (54, 62, 78, 195)
    road_edge = (118, 132, 156, 175)
    lamp_col = (245, 215, 115, 220)
    # Main boulevard across the colony foreground
    rect(px, 24, plaza_y0 + 5, w - 24, plaza_y0 + 9, road_col)
    line(px, 24, plaza_y0 + 5, w - 24, plaza_y0 + 5, road_edge)
    line(px, 24, plaza_y0 + 9, w - 24, plaza_y0 + 9, (24, 30, 44, 185))
    # Subtle lane dashes & glowing street beacons
    for x in range(34, w - 34, 18):
        line(px, x, plaza_y0 + 7, x + 6, plaza_y0 + 7, (175, 195, 225, 130))
        if x % 36 == 34:
            put(px, x, plaza_y0 + 4, lamp_col)
            put(px, x, plaza_y0 + 10, lamp_col)
    # Central paved colony plaza pad
    rect(px, 128, plaza_y0 + 1, 192, plaza_y1 + 2, (62, 72, 92, 185))
    line(px, 128, plaza_y0 + 1, 192, plaza_y0 + 1, (145, 165, 195, 180))
    line(px, 128, plaza_y1 + 2, 192, plaza_y1 + 2, (24, 30, 44, 200))

    write_png(f"assets/sprites/biomes/{name}.png", w, h, px)


def generate_building_sprite(building_id: str) -> None:
    px = blank(32, 32)
    steel = (118, 136, 164, 255)
    steel_hi = (178, 198, 226, 255)
    steel_dk = (66, 78, 98, 255)
    gold = (242, 198, 72, 255)
    gold_dk = (174, 132, 38, 255)
    cyan = (92, 224, 255, 255)
    cyan_hi = (210, 248, 255, 255)
    green = (86, 218, 126, 255)
    green_dk = (40, 122, 68, 255)
    red = (238, 86, 86, 255)
    orange = (245, 152, 64, 255)
    purple = (176, 118, 248, 255)
    glass = (118, 208, 232, 255)
    warm_win = (255, 232, 135, 255)

    is_orbital = building_id in {
        "orbital_shipyard",
        "star_base",
        "star_fortress",
        "artemis_system_net",
        "planetary_shield_gen",
    }

    # Civ-3 style stepped concrete/titanium foundation pad for surface buildings
    if not is_orbital:
        rect(px, 3, 25, 29, 29, steel_dk)
        rect(px, 4, 24, 28, 27, steel)
        line(px, 4, 24, 27, 24, steel_hi)

    if building_id == "hydroponic_farm":
        # Twin geodesic glass biodomes with lush crop rows & specular glass shine
        ellipse(px, 12, 21, 8, 7, green_dk)
        ellipse(px, 21, 22, 6, 5, green_dk)
        ellipse(px, 12, 19, 8, 7, glass)
        ellipse(px, 21, 20, 6, 5, glass)
        # Lush greenery visible inside domes
        rect(px, 6, 19, 18, 24, green_dk)
        for gx in range(7, 17, 2):
            rect(px, gx, 18, gx + 1, 23, green)
        rect(px, 17, 20, 26, 24, green)
        # Dome ribs & specular glint
        line(px, 12, 12, 12, 24, steel_hi)
        line(px, 8, 15, 10, 15, cyan_hi)
        put(px, 19, 17, cyan_hi)
        # Water storage tank on right
        iso_building_box(px, 23, 18, 28, 25, steel, roof_h=2)

    elif building_id == "soil_enrichment":
        # Bio-terraformer spire + tiered greenhouse terraces + emerald mist
        iso_building_box(px, 6, 17, 26, 25, (68, 148, 86, 255), roof_h=3)
        iso_building_box(px, 11, 7, 21, 18, steel, roof_h=2)
        rect(px, 14, 3, 18, 8, green)
        put(px, 15, 2, cyan_hi)
        put(px, 12, 5, (140, 245, 175, 190))
        put(px, 20, 4, (140, 245, 175, 190))
        # Glowing irrigation vents
        for vx in (8, 12, 16, 20):
            rect(px, vx, 20, vx + 2, 23, green)

    elif building_id == "cloning_center":
        # White/steel bio-citadel with 3 glowing stasis pods & medical crest
        iso_building_box(px, 5, 11, 27, 25, (152, 176, 204, 255), roof_h=3)
        iso_building_box(px, 10, 6, 22, 12, steel_hi, roof_h=2)
        # Illuminated stasis cylinders
        for sx in (7, 13, 19):
            rect(px, sx, 15, sx + 4, 23, (28, 56, 72, 255))
            rect(px, sx + 1, 16, sx + 3, 22, cyan if sx == 13 else green)
            put(px, sx + 1, 17, cyan_hi)
        # Medical/bio cross on crown
        line(px, 15, 7, 17, 7, red)
        line(px, 16, 6, 16, 8, red)

    elif building_id == "automated_factory":
        # Industrial sawtooth hall + twin striped smokestacks + smoke puffs + furnace glow
        iso_building_box(px, 4, 14, 28, 25, (132, 98, 76, 255), roof_h=3)
        # Sawtooth roof bays
        for bx in (5, 12, 19):
            line(px, bx, 14, bx + 5, 11, steel_hi)
            rect(px, bx + 2, 12, bx + 6, 14, steel)
        # Twin smokestacks
        for sx, top in [(7, 5), (13, 7)]:
            rect(px, sx, top, sx + 3, 14, steel)
            rect(px, sx + 2, top, sx + 3, 14, steel_dk)
            rect(px, sx, top + 1, sx + 3, top + 2, orange)
        # Rising smoke puffs
        ellipse(px, 10, 3, 3, 1.8, (185, 195, 210, 175))
        ellipse(px, 16, 4, 2.5, 1.5, (165, 175, 195, 150))
        # Furnace windows & cargo bay door
        rect(px, 6, 19, 11, 23, orange)
        rect(px, 7, 20, 10, 22, warm_win)
        rect(px, 14, 19, 20, 24, steel_dk)
        rect(px, 22, 18, 26, 21, orange)

    elif building_id == "robo_miner_plant":
        # Heavy orbital/surface drill rig with yellow-black hazard gantry & glowing bore
        iso_building_box(px, 5, 16, 27, 25, (118, 92, 68, 255), roof_h=3)
        # Drill tower truss
        rect(px, 11, 4, 21, 17, gold)
        rect(px, 17, 4, 21, 17, gold_dk)
        for hy in range(6, 16, 3):
            line(px, 11, hy, 20, hy, steel_dk)
        # Central drill shaft & glowing magma/laser bit
        rect(px, 14, 9, 18, 25, steel_dk)
        rect(px, 15, 11, 17, 24, orange)
        put(px, 16, 23, warm_win)
        # Ore conveyor on left
        line(px, 5, 19, 11, 14, steel_hi)

    elif building_id == "fusion_plant":
        # Twin cooling towers + glowing plasma tokamak containment dome
        iso_building_box(px, 4, 12, 11, 25, steel, roof_h=2)
        iso_building_box(px, 21, 12, 28, 25, steel, roof_h=2)
        rect(px, 5, 11, 10, 13, cyan)
        rect(px, 22, 11, 27, 13, cyan)
        # Central spherical plasma reactor
        circle(px, 16, 17, 7, steel_hi)
        circle(px, 16, 17, 5, (38, 125, 195, 255))
        circle(px, 16, 17, 3, cyan)
        circle(px, 16, 17, 1.5, cyan_hi)
        # Power rings
        line(px, 9, 17, 23, 17, steel_dk)

    elif building_id == "research_lab":
        # Stepped observatory dome + telemetry antenna + lit cyan lab windows
        iso_building_box(px, 5, 16, 27, 25, steel, roof_h=3)
        circle(px, 15, 15, 7, steel_hi)
        ellipse(px, 13, 12, 4, 3, (220, 234, 250, 255))
        # Observatory telescope slit
        line(px, 15, 8, 19, 15, steel_dk)
        # Telemetry spire on right
        line(px, 24, 4, 24, 16, steel_hi)
        put(px, 24, 3, cyan)
        put(px, 23, 6, cyan)
        put(px, 25, 6, cyan)
        # Lit lab windows
        for wx in (7, 11, 15, 19):
            rect(px, wx, 20, wx + 2, 23, cyan)

    elif building_id == "quantum_institute":
        # Grand stepped citadel + levitating violet-cyan quantum core between pylons
        iso_building_box(px, 5, 18, 27, 25, (64, 82, 138, 255), roof_h=3)
        # Twin gilded pylons
        iso_building_box(px, 7, 7, 11, 20, steel_hi, roof_h=2)
        iso_building_box(px, 21, 7, 25, 20, steel_hi, roof_h=2)
        put(px, 9, 6, gold)
        put(px, 23, 6, gold)
        # Levitating quantum orb & energy arcs
        circle(px, 16, 11, 4.5, purple)
        circle(px, 16, 11, 2.5, cyan)
        put(px, 15, 10, cyan_hi)
        line(px, 11, 11, 12, 11, cyan)
        line(px, 20, 11, 21, 11, cyan)
        for wx in (8, 13, 18, 22):
            rect(px, wx, 21, wx + 2, 23, purple)

    elif building_id == "trade_hub":
        # Multi-tower spaceport terminal + illuminated landing pad & shuttle
        iso_building_box(px, 4, 12, 13, 25, gold, roof_h=3)
        iso_building_box(px, 12, 6, 21, 25, (218, 172, 54, 255), roof_h=3)
        iso_building_box(px, 20, 15, 28, 25, steel, roof_h=2)
        # Lit terminal windows
        for wy in (10, 14, 18):
            rect(px, 14, wy, 17, wy + 2, warm_win)
        for wy in (16, 20):
            rect(px, 6, wy, 9, wy + 2, warm_win)
        # Landing pad beacon + small docked shuttle on right roof
        line(px, 21, 15, 27, 15, cyan)
        rect(px, 23, 12, 26, 15, steel_hi)
        put(px, 24, 11, cyan)

    elif building_id == "galactic_currency_exchange":
        # Monumental Art-Deco golden skyscraper spire with glowing holo-ring
        iso_building_box(px, 6, 16, 26, 25, gold_dk, roof_h=3)
        iso_building_box(px, 10, 9, 22, 25, gold, roof_h=3)
        iso_building_box(px, 13, 4, 19, 10, (252, 224, 115, 255), roof_h=2)
        line(px, 16, 1, 16, 4, warm_win)
        # Holographic ticker ring
        line(px, 7, 14, 25, 14, cyan)
        line(px, 9, 13, 23, 13, cyan_hi)
        for wy in (17, 21):
            for wx in (8, 12, 16, 20):
                rect(px, wx, wy, wx + 2, wy + 2, warm_win)

    elif building_id == "missile_base":
        # Armored hillside bunker + twin open missile silos + radar dome
        iso_building_box(px, 4, 16, 28, 25, (124, 72, 72, 255), roof_h=3)
        # Twin missile tubes & red warheads
        for mx in (7, 19):
            rect(px, mx, 9, mx + 5, 18, steel_hi)
            rect(px, mx + 3, 9, mx + 5, 18, steel_dk)
            rect(px, mx + 1, 5, mx + 4, 9, red)
            put(px, mx + 2, 4, warm_win)
        # Radar dish in center
        circle(px, 16, 14, 3, steel_hi)
        put(px, 16, 11, cyan)
        rect(px, 13, 20, 19, 24, steel_dk)

    elif building_id == "orbital_shipyard":
        # Intricate space drydock gantry with docked ship & welding sparks
        rect(px, 3, 7, 29, 11, steel_hi)
        rect(px, 3, 21, 29, 25, steel_hi)
        rect(px, 4, 10, 28, 11, steel_dk)
        rect(px, 4, 24, 28, 25, steel_dk)
        for gx in (5, 12, 19, 26):
            rect(px, gx, 11, gx + 2, 21, steel)
        # Docked starship hull inside drydock
        rect(px, 9, 14, 22, 18, (150, 185, 225, 255))
        rect(px, 22, 15, 25, 17, cyan)
        put(px, 8, 15, orange)
        put(px, 8, 16, orange)
        # Welding sparks
        put(px, 15, 13, warm_win)
        put(px, 18, 19, cyan_hi)

    elif building_id == "star_base":
        # Octagonal orbital citadel with 4 docking pylons & central glowing command ring
        circle(px, 16, 16, 11, steel, hollow=True)
        circle(px, 16, 16, 10, steel_hi, hollow=True)
        rect(px, 2, 15, 30, 17, steel_hi)
        rect(px, 15, 2, 17, 30, steel_hi)
        circle(px, 16, 16, 6, steel_hi)
        circle(px, 16, 16, 4, (54, 92, 145, 255))
        circle(px, 16, 16, 2, gold)
        for bx, by in [(3, 16), (28, 16), (16, 3), (16, 28)]:
            put(px, bx, by, cyan)

    elif building_id == "star_fortress":
        # Heavy armored orbital bastion with gold armor ring, 4 turrets & crimson core
        circle(px, 16, 16, 13, gold, hollow=True)
        circle(px, 16, 16, 11, steel_hi, hollow=True)
        rect(px, 1, 14, 31, 18, steel)
        rect(px, 14, 1, 18, 31, steel)
        circle(px, 16, 16, 8, steel_hi)
        circle(px, 16, 16, 5, steel_dk)
        circle(px, 16, 16, 3, red)
        put(px, 15, 15, warm_win)
        for tx, ty in [(6, 6), (25, 6), (6, 25), (25, 25)]:
            rect(px, tx, ty, tx + 3, ty + 3, gold)
            put(px, tx + 1, ty + 1, red)

    elif building_id == "planetary_shield_gen":
        # Orbital emitter projecting translucent layered hex-shield arcs
        circle(px, 16, 18, 12, cyan, hollow=True)
        circle(px, 16, 18, 9, (120, 232, 255, 175), hollow=True)
        circle(px, 16, 18, 6, (180, 246, 255, 130), hollow=True)
        iso_building_box(px, 10, 19, 22, 27, steel_hi, roof_h=2)
        rect(px, 14, 13, 18, 20, cyan)
        put(px, 15, 12, cyan_hi)

    elif building_id == "artemis_system_net":
        # Interconnected orbital defense constellation of 5 glowing nodes
        nodes = [(7, 9), (25, 9), (16, 16), (7, 23), (25, 23)]
        beam = (115, 215, 255, 165)
        for a, b in [(0, 1), (3, 4), (0, 2), (1, 2), (3, 2), (4, 2)]:
            line(px, nodes[a][0], nodes[a][1], nodes[b][0], nodes[b][1], beam)
        for cx, cy in nodes:
            circle(px, cx, cy, 3.2, purple)
            circle(px, cx, cy, 1.8, cyan)
            put(px, cx - 1, cy - 1, cyan_hi)

    add_outline(px)
    write_png(f"assets/sprites/buildings/{building_id}.png", 32, 32, px)


def main() -> None:
    biomes = [
        ("gaia", (10, 28, 68), (44, 114, 168), (32, 98, 76), (44, 136, 82), (62, 162, 90), (38, 116, 62), (145, 245, 175, 255), 1, "gaia"),
        ("terran", (12, 26, 64), (48, 98, 154), (48, 86, 82), (48, 114, 68), (66, 138, 80), (42, 100, 56), (125, 216, 145, 255), 2, "terran"),
        ("ocean", (10, 24, 62), (34, 86, 148), (28, 68, 124), (24, 84, 146), (34, 112, 178), (18, 72, 136), (135, 222, 255, 255), 3, "ocean"),
        ("swamp", (18, 32, 30), (46, 78, 58), (40, 66, 46), (52, 86, 50), (68, 104, 56), (42, 70, 40), (145, 204, 96, 255), 4, "swamp"),
        ("arid", (34, 22, 48), (122, 78, 58), (112, 76, 54), (140, 98, 58), (166, 120, 68), (126, 86, 46), (232, 190, 118, 255), 5, "desert"),
        ("desert", (38, 26, 48), (146, 92, 56), (142, 98, 56), (172, 124, 66), (198, 152, 80), (154, 110, 54), (248, 216, 138, 255), 6, "desert"),
        ("tundra", (14, 24, 54), (56, 88, 132), (92, 124, 156), (124, 154, 180), (164, 192, 214), (126, 156, 184), (228, 244, 255, 255), 7, "tundra"),
        ("barren", (10, 12, 22), (34, 38, 52), (60, 64, 78), (76, 80, 94), (98, 102, 116), (70, 74, 88), (150, 156, 172, 255), 8, "craters"),
        ("toxic", (18, 34, 18), (64, 98, 36), (68, 90, 38), (88, 116, 44), (110, 142, 50), (74, 98, 34), (192, 238, 76, 255), 9, "craters"),
        ("radiated", (38, 14, 32), (104, 38, 62), (88, 42, 60), (116, 52, 70), (140, 66, 84), (96, 42, 58), (246, 128, 158, 255), 10, "craters"),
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

    print(f"Generated {len(biomes)} detailed Civ-3-style biome panoramas (320x120) and {len(buildings)} 2.5D building sprites (32x32).")


if __name__ == "__main__":
    main()
