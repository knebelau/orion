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


def draw_cumulus_cloud(px: list, cx: int, cy: int, scale: float, top_col: tuple, mid_col: tuple, bot_col: tuple) -> None:
    """Draws a multi-puff 16-bit cumulus pixel cloud."""
    puffs = [
        (-int(10 * scale), 2, 7 * scale, 3.2 * scale),
        (-int(4 * scale), -1, 8 * scale, 4.2 * scale),
        (int(4 * scale), -2, 9 * scale, 4.8 * scale),
        (int(11 * scale), 1, 7 * scale, 3.4 * scale),
    ]
    for dx, dy, rx, ry in puffs:
        ellipse(px, cx + dx, cy + dy + 1, rx, ry, bot_col)
    for dx, dy, rx, ry in puffs:
        ellipse(px, cx + dx, cy + dy, rx * 0.92, ry * 0.85, mid_col)
    for dx, dy, rx, ry in puffs[:3]:
        ellipse(px, cx + dx - 1, cy + dy - 1, rx * 0.65, ry * 0.52, top_col)


def draw_faceted_peak(
    px: list,
    peak_x: int,
    peak_y: int,
    half_w: int,
    base_y: int,
    lit_col: tuple,
    sh_col: tuple,
    snow: bool,
) -> None:
    """Draws a clean faceted alpine mountain with sunlit left & shadowed right face."""
    snow_lit = (236, 246, 255, 255)
    snow_sh = (176, 198, 224, 255)
    height = max(1, base_y - peak_y)
    for y in range(max(2, peak_y), base_y + 1):
        t = (y - peak_y) / height
        span = int(half_w * t)
        ridge_x = peak_x + int(math.sin(t * 5.0) * 1.6)
        snow_line = 0.34 + 0.08 * math.sin(peak_x * 0.13 + t * 8.0)
        for x in range(peak_x - span, peak_x + span + 1):
            is_left = x <= ridge_x
            if snow and t < snow_line:
                col = snow_lit if is_left else snow_sh
            else:
                col = lit_col if is_left else sh_col
                if (x + y * 2) % 11 == 0:
                    col = shade(col, 0.92)
            put(px, x, y, col)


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
    horizon = 60

    # 1. Layered 16-bit sky with smooth Bayer dithering
    for y in range(horizon + 4):
        t = y / max(1, horizon)
        step_f = t * 12.0
        idx = int(step_f)
        frac = step_f - idx
        c0 = lerp_col(sky_top, sky_bot, idx / 12.0)
        c1 = lerp_col(sky_top, sky_bot, min(1.0, (idx + 1) / 12.0))
        for x in range(w):
            use_next = frac > 0.5 and ((x + y) % 2 == 0)
            px[y][x] = c1 if use_next else c0

    # Subtle aurora / nebula ribbons on select biomes
    if style in {"gaia", "tundra"} or name == "radiated":
        aur_col = accent
        for x in range(20, w - 20):
            ay = int(16 + math.sin(x * 0.03 + seed) * 5 + math.cos(x * 0.07) * 2)
            for dy in range(-2, 3):
                a = 42 - abs(dy) * 14
                put(px, x, ay + dy, (aur_col[0], aur_col[1], aur_col[2], max(0, a)))

    # Warm horizon sun/starlight bloom
    sun_x = 68 + (seed * 53) % 184
    sun_col = lerp_col(accent, (255, 240, 195), 0.55)
    for r, alpha in [(36, 18), (24, 28), (14, 42), (7, 65)]:
        ellipse(px, sun_x, horizon - 2, r * 1.4, r * 0.55, (sun_col[0], sun_col[1], sun_col[2], alpha))

    # 2. Twinkling stars & ringed crescent planet
    for i in range(62):
        hv = (i * 2654435761 + seed * 97531) & 0xFFFFFFFF
        sx = hv % w
        sy = (hv >> 10) % (horizon - 18)
        bright = 165 + (hv % 90)
        put(px, sx, sy, (bright, bright, min(255, bright + 20), 255))
        if i % 10 == 0 and sy > 2:
            dim = (bright // 2, bright // 2, min(255, bright // 2 + 25), 160)
            put(px, sx - 1, sy, dim)
            put(px, sx + 1, sy, dim)
            put(px, sx, sy - 1, dim)
            put(px, sx, sy + 1, dim)

    moon_x = 240 if sun_x < 160 else 72
    moon_y = 17 + (seed * 7) % 10
    moon_r = 8.5 if seed % 2 == 0 else 6.5
    moon_col = lerp_col(accent, (240, 245, 255), 0.55)
    moon_sh = lerp_col(sky_top, moon_col, 0.28)
    for y in range(int(moon_y - moon_r - 1), int(moon_y + moon_r + 2)):
        for x in range(int(moon_x - moon_r - 1), int(moon_x + moon_r + 2)):
            if (x - moon_x) ** 2 + (y - moon_y) ** 2 <= moon_r ** 2:
                lit = ((x - (moon_x - moon_r * 0.34)) ** 2 + (y - (moon_y - moon_r * 0.22)) ** 2) <= (moon_r * 0.90) ** 2
                put(px, x, y, moon_col if lit else moon_sh)
    if seed % 2 == 0:
        ring_col = (moon_col[0], moon_col[1], moon_col[2], 155)
        for dx in range(-16, 17):
            rx = int(moon_x + dx)
            ry = int(moon_y + dx * 0.20 + 1)
            if abs(dx) > moon_r - 1 or dx > -2:
                put(px, rx, ry, ring_col)

    # Multi-puff cumulus pixel clouds
    if style in {"terran", "gaia", "ocean", "tundra", "swamp"}:
        c_top = lerp_col(sky_bot, (250, 252, 255), 0.72)
        c_mid = lerp_col(sky_bot, (220, 232, 248), 0.48)
        c_bot = lerp_col(sky_top, sky_bot, 0.75)
        for ci, (cx, cy, sc) in enumerate([(48, 27, 0.95), (145, 22, 1.1), (255, 29, 0.9)]):
            draw_cumulus_cloud(px, (cx + seed * 17) % (w - 40) + 20, cy + (ci % 2) * 4, sc, c_top, c_mid, c_bot)

    # 3. Distant atmospheric mountain range (faceted, zero vertical striping!)
    mtn_lit = lerp_col(far_mtn, sun_col, 0.16)
    mtn_sh = shade(far_mtn, 0.72)
    has_snow = style in {"terran", "gaia", "tundra"}
    if style == "desert":
        # Flat-topped mesas & canyons
        mesas = [(36, 40, 38), (122, 43, 44), (218, 39, 40), (292, 42, 34)]
        for mx, my, mw in mesas:
            rect(px, mx - mw // 2, my, mx + mw // 2, horizon + 2, mtn_lit)
            rect(px, mx + mw // 6, my, mx + mw // 2, horizon + 2, mtn_sh)
            line(px, mx - mw // 2, my, mx + mw // 2, my, shade(mtn_lit, 1.2))
    elif style == "ocean":
        # Distant volcanic island silhouettes
        for px_x, py, hw in [(55, 50, 24), (175, 48, 28), (275, 52, 22)]:
            draw_faceted_peak(px, px_x, py, hw, horizon + 1, mtn_lit, mtn_sh, False)
    else:
        peaks = [
            (28, 34, 42), (88, 28, 48), (154, 36, 44), (222, 26, 52), (288, 33, 46)
        ]
        for idx, (pkx, pky, hw) in enumerate(peaks):
            shift = ((seed * 19 + idx * 13) % 21) - 10
            draw_faceted_peak(px, pkx + shift, pky + (idx % 2) * 4, hw, horizon + 2, mtn_lit, mtn_sh, has_snow)

    # 4. Mid-ground lush rolling hills
    hill_lit = shade(near_hill, 1.18)
    hill_sh = shade(near_hill, 0.80)
    for x in range(w):
        nh = 7 + int(6 * math.sin(x * 0.032 + seed * 1.7) + 3 * math.cos(x * 0.082))
        ry = horizon - nh + 4
        for y in range(max(0, ry), horizon + 6):
            if y < ry + 2:
                col = hill_lit
            elif (x + y) % 4 == 0:
                col = hill_sh
            else:
                col = near_hill
            put(px, x, y, col)

    # 5. Foreground terrain strata with rich organic dithering
    for y in range(horizon, h):
        t = (y - horizon) / max(1, h - horizon - 1)
        band = int(t * 9) / 9.0
        base = lerp_col(ground_top, ground_bot, band)
        base_d = shade(base, 0.90)
        base_l = shade(base, 1.10)
        for x in range(w):
            hv = (x * 19 + y * 37 + seed * 13) % 41
            if hv in (0, 1):
                col = base_l
            elif hv in (2, 3):
                col = base_d
            else:
                col = base
            put(px, x, y, col)

    # 6. Biome landmarks (winding river, forests, wildflowers, oasis, atoll, craters)
    river_xs = {}
    if style in {"terran", "gaia", "tundra"}:
        water = (40, 118, 192, 255) if style != "tundra" else (112, 174, 218, 255)
        water_hi = (155, 224, 255, 255)
        bank = shade(ground_bot, 0.72)
        for y in range(horizon + 1, h):
            prog = (y - horizon) / max(1, h - horizon)
            rx = int(224 + math.sin(prog * 4.2 + seed) * 18 - prog * 34)
            rw = int(2 + prog * 10)
            river_xs[y] = (rx, rw)
            for dx in range(-rw - 1, rw + 2):
                if abs(dx) >= rw:
                    put(px, rx + dx, y, bank)
                else:
                    shimmer = (y % 3 == 0) and ((rx + dx + y) % 4 == 0)
                    put(px, rx + dx, y, water_hi if shimmer else water)
        foliage = (40, 138, 68, 255) if style != "tundra" else (70, 118, 108, 255)
        for ti in range(36):
            tx = 8 + (ti * 31 + seed * 11) % (w - 16)
            ty = horizon + 2 + (ti * 11) % 16
            if abs(tx - 160) < 46 and ty > horizon + 6:
                continue
            draw_pixel_tree(px, tx, ty, foliage, pine=(style == "tundra" or ti % 2 == 0))
        # Subtle wildflowers on Gaia / Terran
        if style in {"gaia", "terran"}:
            for fi in range(26):
                fx = 10 + (fi * 43 + seed * 7) % (w - 20)
                fy = horizon + 16 + (fi * 17) % 38
                fcol = (250, 232, 115, 220) if fi % 2 == 0 else (245, 145, 195, 210)
                put(px, fx, fy, fcol)
    elif style == "ocean":
        for y in range(horizon + 4, h, 4):
            for x in range(0, w, 12):
                wx = (x + (y * 5) + seed * 7) % (w - 8)
                line(px, wx, y, wx + 6, y, (158, 232, 255, 200))
        # Sunlit reef atoll island
        ellipse(px, 160, 96, 132, 20, (52, 108, 128, 255))
        ellipse(px, 160, 94, 122, 16, (96, 148, 146, 255))
        ellipse(px, 160, 93, 112, 12, (74, 134, 96, 255))
    elif style == "swamp":
        for cx, cy, rx, ry in [(64, 86, 28, 7), (242, 92, 34, 8), (150, 76, 22, 5)]:
            ellipse(px, cx, cy, rx, ry, (32, 82, 64, 255))
            ellipse(px, cx - 3, cy - 1, rx * 0.65, ry * 0.5, (76, 152, 102, 255))
        for ti in range(22):
            tx = 12 + (ti * 37 + seed * 7) % (w - 24)
            ty = horizon + 3 + (ti * 9) % 14
            draw_pixel_tree(px, tx, ty, (54, 98, 50, 255), pine=False)
    elif style == "desert":
        for y in range(horizon + 6, h, 7):
            for x in range(w):
                if int(math.sin(x * 0.05 + y * 0.2) * 2) == 0:
                    put(px, x, y, shade(ground_top, 1.16))
        ellipse(px, 256, 84, 18, 6, (44, 142, 178, 255))
        ellipse(px, 254, 83, 12, 3, (125, 212, 235, 255))
        for tx in (238, 244, 268, 274):
            draw_pixel_tree(px, tx, 82, (58, 138, 64, 255), pine=False)
    elif style == "craters":
        pool_col = accent if name in ("toxic", "radiated") else shade(ground_bot, 0.64)
        for cx, cy, rx, ry in [(56, 92, 24, 7), (248, 86, 28, 8), (124, 76, 15, 4)]:
            ellipse(px, cx, cy + 1, rx + 2, ry + 1, shade(ground_top, 1.28))
            ellipse(px, cx, cy, rx, ry, shade(ground_bot, 0.72))
            ellipse(px, cx, cy + 1, rx * 0.65, ry * 0.55, pool_col)

    # 7. Civ-3 Colony Promenade, Arched River Bridge & Sunlit Central Plaza
    boulevard_y = 94
    road_col = (68, 78, 96, 215)
    road_hi = (148, 166, 196, 195)
    lamp_col = (255, 224, 125, 235)
    # Gentle curved avenue across foreground
    for x in range(18, w - 18):
        cy = boulevard_y + int(math.sin((x - 160) * 0.018) * 2.2)
        rect(px, x, cy, x + 1, cy + 5, road_col)
        put(px, x, cy, road_hi)
        put(px, x, cy + 5, (24, 30, 44, 200))
        if (x % 16) < 6:
            put(px, x, cy + 2, (195, 215, 240, 145))
        if x % 34 == 18:
            put(px, x, cy - 1, lamp_col)
            put(px, x, cy + 6, lamp_col)

    # Arched stone/titanium bridge where river crosses boulevard
    if boulevard_y in river_xs:
        brx, brw = river_xs[boulevard_y]
        rect(px, brx - brw - 3, boulevard_y - 2, brx + brw + 4, boulevard_y + 5, (142, 158, 182, 255))
        line(px, brx - brw - 3, boulevard_y - 2, brx + brw + 3, boulevard_y - 2, (215, 228, 245, 255))

    # Central sunlit Civ-3 plaza oval with holographic fountain monument
    ellipse(px, 160, boulevard_y + 2, 34, 8, (86, 98, 118, 220))
    ellipse(px, 160, boulevard_y + 1, 31, 6, (124, 140, 166, 215))
    # Glowing cyan fountain / holo-obelisk in plaza center
    ellipse(px, 160, boulevard_y + 1, 8, 2.5, (72, 185, 225, 230))
    line(px, 160, boulevard_y - 5, 160, boulevard_y + 1, (195, 242, 255, 240))
    put(px, 160, boulevard_y - 6, (255, 245, 185, 255))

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
