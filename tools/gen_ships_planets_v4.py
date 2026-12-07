#!/usr/bin/env python3
"""Generate high-detail 64x64 16-bit pixelart sprites for all 10 planets and 10 ships (M56).

Outputs:
- assets/sprites/planets/<biome>.png (64x64 RGBA)
- assets/sprites/ships/<hull>.png (64x64 RGBA)
- /tmp/planets_v4_sheet.png & /tmp/ships_v4_sheet.png for visual QA.
"""

import math
import os
from PIL import Image

ROOT = os.path.join(os.path.dirname(__file__), "..")
PLANETS_DIR = os.path.join(ROOT, "assets", "sprites", "planets")
SHIPS_DIR = os.path.join(ROOT, "assets", "sprites", "ships")

BAYER4 = [
    [0, 8, 2, 10],
    [12, 4, 14, 6],
    [3, 11, 1, 9],
    [15, 7, 13, 5],
]


def clamp(v: float) -> int:
    return max(0, min(255, int(round(v))))


def shade(col: tuple[int, int, int], factor: float) -> tuple[int, int, int]:
    return (clamp(col[0] * factor), clamp(col[1] * factor), clamp(col[2] * factor))


def mix(c1: tuple[int, int, int], c2: tuple[int, int, int], t: float) -> tuple[int, int, int]:
    return (
        clamp(c1[0] * (1.0 - t) + c2[0] * t),
        clamp(c1[1] * (1.0 - t) + c2[1] * t),
        clamp(c1[2] * (1.0 - t) + c2[2] * t),
    )


def hash2(ix: int, iy: int, seed: int) -> float:
    n = (ix * 374761393 + iy * 668265263 + seed * 1442695041) & 0xFFFFFFFF
    n = ((n ^ (n >> 13)) * 1274126177) & 0xFFFFFFFF
    n = n ^ (n >> 16)
    return (n & 0xFFFF) / 65535.0


def value_noise(x: float, y: float, seed: int) -> float:
    ix = math.floor(x)
    iy = math.floor(y)
    fx = x - ix
    fy = y - iy
    ux = fx * fx * (3.0 - 2.0 * fx)
    uy = fy * fy * (3.0 - 2.0 * fy)
    a = hash2(ix, iy, seed)
    b = hash2(ix + 1, iy, seed)
    c = hash2(ix, iy + 1, seed)
    d = hash2(ix + 1, iy + 1, seed)
    return a + (b - a) * ux + (c - a) * uy + (a - b - c + d) * ux * uy


def fbm(x: float, y: float, seed: int, octaves: int = 4) -> float:
    val = 0.0
    amp = 0.5
    freq = 1.0
    norm = 0.0
    for o in range(octaves):
        val += value_noise(x * freq, y * freq, seed + o * 97) * amp
        norm += amp
        amp *= 0.5
        freq *= 2.05
    return val / norm


def quantize_dither(r: float, g: float, b: float, x: int, y: int, levels: int = 18) -> tuple[int, int, int]:
    d = (BAYER4[y & 3][x & 3] / 16.0 - 0.5) * (255.0 / levels) * 0.85
    step = 255.0 / levels
    return (
        clamp(round((r + d) / step) * step),
        clamp(round((g + d) / step) * step),
        clamp(round((b + d) / step) * step),
    )


# ---------------------------------------------------------------------------
# 10 high-detail 64x64 16-bit Pixelart Planets
# ---------------------------------------------------------------------------

def render_planet(biome: str, seed: int) -> Image.Image:
    size = 64
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    px = img.load()
    cx, cy = 31.5, 31.5
    radius = 25.5
    lx, ly, lz = -0.56, -0.44, 0.70

    halo_colors = {
        "gaia": (82, 235, 195),
        "terran": (75, 195, 255),
        "ocean": (65, 215, 255),
        "swamp": (95, 210, 145),
        "arid": (235, 165, 95),
        "desert": (248, 192, 105),
        "tundra": (155, 222, 255),
        "barren": None,
        "toxic": (168, 238, 65),
        "radiated": (255, 95, 125),
    }
    halo_col = halo_colors[biome]

    # Deterministic craters for barren
    craters = [
        (-0.35, -0.25, 0.24),
        (0.28, -0.10, 0.19),
        (-0.10, 0.36, 0.22),
        (0.40, 0.32, 0.14),
        (-0.52, 0.18, 0.13),
        (0.05, -0.45, 0.12),
    ]

    for y in range(size):
        for x in range(size):
            dx = x - cx
            dy = y - cy
            d = math.hypot(dx, dy)

            # Atmospheric outer glow
            if halo_col is not None and radius <= d <= radius + 4.5:
                ht = 1.0 - (d - radius) / 4.5
                sun_bias = max(0.25, (dx / d) * lx + (dy / d) * ly + 0.55)
                ha = clamp(145.0 * (ht * ht) * min(1.0, sun_bias))
                if ha > 10:
                    px[x, y] = (halo_col[0], halo_col[1], halo_col[2], ha)
                continue

            if d >= radius:
                continue

            nx = dx / radius
            ny = dy / radius
            nz = math.sqrt(max(0.0, 1.0 - nx * nx - ny * ny))
            lon = math.atan2(nx, nz)
            lat = math.asin(max(-1.0, min(1.0, ny)))

            cont = fbm(lon * 2.2 + 1.4, lat * 2.3 + 0.8, seed, 4)
            det = fbm(lon * 5.4 - 0.6, lat * 5.4 + 2.2, seed + 41, 3)
            elev = cont * 0.76 + det * 0.24
            polar = abs(ny) + (det - 0.5) * 0.14
            emissive = (0.0, 0.0, 0.0)

            if biome == "gaia":
                if polar > 0.87:
                    sr, sg, sb = 228.0, 248.0, 255.0
                elif elev < 0.44:
                    ot = elev / 0.44
                    sr, sg, sb = 16.0 + 22.0 * ot, 84.0 + 88.0 * ot, 162.0 + 68.0 * ot
                elif elev < 0.48:
                    sr, sg, sb = 212.0, 210.0, 138.0
                elif elev < 0.68:
                    lt = (elev - 0.48) / 0.20
                    sr, sg, sb = 32.0 + 38.0 * lt, 168.0 + 48.0 * (1.0 - lt * 0.35), 74.0 + 32.0 * lt
                else:
                    sr, sg, sb = 104.0, 198.0, 118.0
                cloud = fbm(lon * 2.8 + ny * 1.4 + 3.1, lat * 4.2, seed + 99, 3)
                if cloud > 0.60:
                    ct = min(1.0, (cloud - 0.60) / 0.22) * 0.72
                    sr, sg, sb = sr * (1 - ct) + 245 * ct, sg * (1 - ct) + 252 * ct, sb * (1 - ct) + 255 * ct

            elif biome == "terran":
                if polar > 0.84:
                    sr, sg, sb = 228.0, 240.0, 252.0
                elif elev < 0.50:
                    ot = elev / 0.50
                    sr, sg, sb = 18.0 + 26.0 * ot, 62.0 + 74.0 * ot, 148.0 + 70.0 * ot
                elif elev < 0.54:
                    sr, sg, sb = 192.0, 184.0, 126.0
                elif elev < 0.69:
                    lt = (elev - 0.54) / 0.15
                    sr, sg, sb = 46.0 + 46.0 * lt, 136.0 + 34.0 * (1.0 - lt * 0.4), 60.0 + 18.0 * lt
                else:
                    sr, sg, sb = 162.0, 148.0, 122.0
                cloud = fbm(lon * 2.9 + ny * 1.6 + 5.2, lat * 4.0, seed + 99, 3)
                if cloud > 0.58:
                    ct = min(1.0, (cloud - 0.58) / 0.22) * 0.78
                    sr, sg, sb = sr * (1 - ct) + 246 * ct, sg * (1 - ct) + 250 * ct, sb * (1 - ct) + 255 * ct

            elif biome == "ocean":
                if polar > 0.88:
                    sr, sg, sb = 215.0, 242.0, 255.0
                elif elev > 0.71:
                    sr, sg, sb = 92.0, 198.0, 152.0
                else:
                    ot = elev / 0.71
                    sr, sg, sb = 12.0 + 30.0 * ot, 68.0 + 112.0 * ot, 154.0 + 82.0 * ot
                cloud = fbm(lon * 3.4 + ny * 2.2, lat * 4.4, seed + 123, 3)
                if cloud > 0.56:
                    ct = min(1.0, (cloud - 0.56) / 0.24) * 0.75
                    sr, sg, sb = sr * (1 - ct) + 240 * ct, sg * (1 - ct) + 248 * ct, sb * (1 - ct) + 255 * ct

            elif biome == "swamp":
                if elev < 0.46:
                    sr, sg, sb = 26.0, 74.0, 62.0
                elif elev < 0.64:
                    sr, sg, sb = 54.0, 118.0, 66.0
                else:
                    sr, sg, sb = 92.0, 142.0, 74.0
                # Bioluminescent marsh veins
                vein = abs(fbm(lon * 4.0, lat * 4.0, seed + 77, 3) - 0.5)
                if vein < 0.032:
                    emissive = (42.0, 215.0, 165.0)
                cloud = fbm(lon * 2.4, lat * 3.5, seed + 99, 3)
                if cloud > 0.62:
                    ct = min(1.0, (cloud - 0.62) / 0.24) * 0.48
                    sr, sg, sb = sr * (1 - ct) + 178 * ct, sg * (1 - ct) + 210 * ct, sb * (1 - ct) + 184 * ct

            elif biome == "arid":
                if elev < 0.34:
                    sr, sg, sb = 42.0, 114.0, 118.0  # scarce oasis basins
                elif elev < 0.56:
                    sr, sg, sb = 178.0, 112.0, 68.0
                elif elev < 0.72:
                    sr, sg, sb = 148.0, 78.0, 52.0
                else:
                    sr, sg, sb = 210.0, 152.0, 98.0

            elif biome == "desert":
                band = fbm(lon * 2.0, lat * 6.5, seed + 55, 3)
                t = elev * 0.65 + band * 0.35
                if t < 0.42:
                    sr, sg, sb = 186.0, 116.0, 54.0
                elif t < 0.64:
                    sr, sg, sb = 228.0, 166.0, 82.0
                else:
                    sr, sg, sb = 246.0, 206.0, 126.0

            elif biome == "tundra":
                if elev < 0.45:
                    sr, sg, sb = 84.0, 134.0, 174.0
                elif elev < 0.66:
                    sr, sg, sb = 166.0, 206.0, 232.0
                else:
                    sr, sg, sb = 228.0, 242.0, 252.0
                crack = abs(fbm(lon * 5.0, lat * 5.0, seed + 61, 3) - 0.5)
                if crack < 0.028:
                    sr, sg, sb = 95.0, 188.0, 225.0

            elif biome == "barren":
                g_val = 96.0 + elev * 78.0
                # Crater relief shading
                for ccx, ccy, cr in craters:
                    cd = math.hypot(nx - ccx, ny - ccy)
                    if cd < cr:
                        rim_t = cd / cr
                        if rim_t > 0.78:
                            g_val += 28.0
                        else:
                            g_val -= 24.0 * (1.0 - rim_t)
                sr, sg, sb = g_val, g_val * 1.02, g_val * 1.08

            elif biome == "toxic":
                swirl = fbm(lon * 2.8 + ny * 3.0, lat * 5.5, seed + 88, 4)
                if swirl < 0.44:
                    sr, sg, sb = 68.0, 108.0, 34.0
                elif swirl < 0.62:
                    sr, sg, sb = 138.0, 188.0, 44.0
                else:
                    sr, sg, sb = 198.0, 236.0, 74.0
                if swirl > 0.72:
                    emissive = (85.0, 145.0, 20.0)

            else:  # radiated
                if elev < 0.45:
                    sr, sg, sb = 64.0, 34.0, 48.0
                elif elev < 0.66:
                    sr, sg, sb = 108.0, 52.0, 62.0
                else:
                    sr, sg, sb = 148.0, 74.0, 78.0
                fissure = abs(fbm(lon * 4.6, lat * 4.6, seed + 33, 3) - 0.5)
                if fissure < 0.042:
                    t = 1.0 - fissure / 0.042
                    emissive = (255.0 * t, 125.0 * t, 45.0 * t)

            ndotl = nx * lx + ny * ly + nz * lz
            lit = max(0.08, min(1.0, ndotl * 1.15 + 0.12))
            rim = ((1.0 - nz) ** 2.6) * max(0.15, ndotl + 0.45)
            hr, hg, hb = halo_col if halo_col is not None else (0, 0, 0)

            fr = sr * lit + rim * hr * 0.72 + emissive[0]
            fg = sg * lit + rim * hg * 0.72 + emissive[1]
            fb = sb * lit + rim * hb * 0.72 + emissive[2]
            qr, qg, qb = quantize_dither(fr, fg, fb, x, y, levels=18)
            px[x, y] = (qr, qg, qb, 255)

    return img


# ---------------------------------------------------------------------------
# 10 high-detail 64x64 16-bit Pixelart Ships (facing right ->)
# ---------------------------------------------------------------------------

class ShipCanvas:
    def __init__(self, size: int = 64):
        self.size = size
        self.img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        self.px = self.img.load()

    def put(self, x: int, y: int, col: tuple[int, int, int], a: int = 255) -> None:
        if 0 <= x < self.size and 0 <= y < self.size:
            if a >= 255:
                self.px[x, y] = (col[0], col[1], col[2], 255)
            elif a > 0:
                er, eg, eb, ea = self.px[x, y]
                af = a / 255.0
                eaf = ea / 255.0
                out_a = af + eaf * (1.0 - af)
                if out_a > 0.001:
                    self.px[x, y] = (
                        clamp((col[0] * af + er * eaf * (1.0 - af)) / out_a),
                        clamp((col[1] * af + eg * eaf * (1.0 - af)) / out_a),
                        clamp((col[2] * af + eb * eaf * (1.0 - af)) / out_a),
                        clamp(out_a * 255.0),
                    )

    def poly(self, pts: list[tuple[float, float]], col: tuple[int, int, int], lit_top: bool = True) -> None:
        ys = [p[1] for p in pts]
        min_y = max(0, int(math.floor(min(ys))))
        max_y = min(self.size - 1, int(math.ceil(max(ys))))
        span_y = max(1.0, max_y - min_y)
        n = len(pts)
        for y in range(min_y, max_y + 1):
            py = y + 0.5
            xs = []
            for i in range(n):
                x1, y1 = pts[i]
                x2, y2 = pts[(i + 1) % n]
                if (y1 <= py < y2) or (y2 <= py < y1):
                    xs.append(x1 + (py - y1) * (x2 - x1) / (y2 - y1))
            xs.sort()
            # Top-lit directional metallic hull shading
            v_factor = (1.16 - 0.38 * ((y - min_y) / span_y)) if lit_top else 1.0
            for i in range(0, len(xs) - 1, 2):
                for x in range(max(0, int(math.floor(xs[i]))), min(self.size, int(math.ceil(xs[i + 1])))):
                    d = (BAYER4[y & 3][x & 3] / 16.0 - 0.5) * 0.06
                    self.put(x, y, shade(col, v_factor + d))

    def mirror_poly(self, pts: list[tuple[float, float]], col: tuple[int, int, int], cy: float = 31.5) -> None:
        self.poly(pts, col, True)
        mirrored = [(x, 2 * cy - y) for (x, y) in pts]
        self.poly(mirrored, shade(col, 0.84), False)

    def rect(self, x0: int, y0: int, x1: int, y1: int, col: tuple[int, int, int]) -> None:
        for y in range(min(y0, y1), max(y0, y1) + 1):
            for x in range(min(x0, x1), max(x0, x1) + 1):
                self.put(x, y, col)

    def line(self, x0: float, y0: float, x1: float, y1: float, col: tuple[int, int, int]) -> None:
        steps = max(1, int(math.ceil(math.hypot(x1 - x0, y1 - y0) * 1.5)))
        for i in range(steps + 1):
            t = i / steps
            self.put(int(round(x0 + (x1 - x0) * t)), int(round(y0 + (y1 - y0) * t)), col)

    def circle(self, cx: float, cy: float, r: float, col: tuple[int, int, int]) -> None:
        for y in range(int(cy - r) - 1, int(cy + r) + 2):
            for x in range(int(cx - r) - 1, int(cx + r) + 2):
                if (x - cx) ** 2 + (y - cy) ** 2 <= r * r:
                    self.put(x, y, col)

    def engine_glow(self, cx: float, cy: float, rx: float, ry: float, col: tuple[int, int, int] = (75, 225, 255)) -> None:
        for dy in range(-int(ry) - 2, int(ry) + 3):
            for dx in range(-int(rx) - 3, int(rx) + 2):
                x, y = int(round(cx)) + dx, int(round(cy)) + dy
                if 0 <= x < self.size and 0 <= y < self.size:
                    nx = dx / max(1.0, rx)
                    ny = dy / max(1.0, ry)
                    d = math.hypot(nx, ny)
                    if d <= 1.2:
                        t = max(0.0, 1.0 - d / 1.2) ** 1.8
                        if t > 0.72:
                            self.put(x, y, (245, 255, 255), 255)
                        else:
                            self.put(x, y, col, clamp(t * 235.0))

    def outline(self, col: tuple[int, int, int] = (10, 15, 26)) -> None:
        src = self.img.copy()
        spx = src.load()
        for y in range(self.size):
            for x in range(self.size):
                if spx[x, y][3] >= 140:
                    continue
                for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
                    nx, ny = x + dx, y + dy
                    if 0 <= nx < self.size and 0 <= ny < self.size and spx[nx, ny][3] >= 200:
                        self.px[x, y] = (col[0], col[1], col[2], 240)
                        break


def draw_scout() -> ShipCanvas:
    s = ShipCanvas()
    # Twin blue ion plumes
    s.engine_glow(11, 27, 6, 3)
    s.engine_glow(11, 36, 6, 3)
    # Sleek delta wings
    s.mirror_poly([(14, 31), (26, 15), (36, 20), (46, 31)], (142, 168, 204))
    # Main needle fuselage
    s.poly([(13, 27), (54, 30), (58, 31.5), (54, 33), (13, 36)], (198, 218, 240))
    # Forward twin sensor antennae
    s.line(48, 28, 57, 28, (115, 225, 255))
    s.line(48, 35, 57, 35, (115, 225, 255))
    # Cyan cockpit canopy & wing stripe
    s.poly([(30, 29), (41, 30), (41, 33), (30, 34)], (70, 225, 255))
    s.line(24, 19, 34, 23, (75, 215, 255))
    s.line(24, 44, 34, 40, (60, 180, 220))
    s.outline()
    return s


def draw_colony() -> ShipCanvas:
    s = ShipCanvas()
    s.engine_glow(8, 26, 6, 3, (255, 195, 75))
    s.engine_glow(8, 37, 6, 3, (255, 195, 75))
    # Central spine & cargo hull
    s.poly([(12, 24), (50, 26), (56, 31.5), (50, 37), (12, 39)], (168, 184, 202))
    # Twin green biosphere domes on flanks
    s.circle(31, 21, 7.5, (72, 186, 108))
    s.circle(30, 20, 4.5, (132, 238, 162))
    s.circle(31, 42, 7.5, (58, 158, 92))
    s.circle(30, 41, 4.0, (108, 215, 140))
    # Command bridge & gold hull trim
    s.rect(42, 28, 49, 35, (228, 192, 84))
    s.rect(46, 29, 51, 34, (85, 230, 255))
    s.outline()
    return s


def draw_frigate() -> ShipCanvas:
    s = ShipCanvas()
    s.engine_glow(10, 28, 6, 2.5)
    s.engine_glow(10, 35, 6, 2.5)
    # Armored wedge wings with laser barrels
    s.mirror_poly([(14, 29), (22, 14), (36, 18), (44, 29)], (134, 156, 188))
    s.rect(34, 16, 46, 18, (205, 218, 235))
    s.rect(34, 45, 46, 47, (170, 184, 204))
    s.put(47, 17, (255, 110, 85))
    s.put(47, 46, (255, 110, 85))
    # Core hull
    s.poly([(13, 25), (48, 27), (57, 31.5), (48, 36), (13, 38)], (184, 204, 228))
    s.poly([(28, 28), (40, 29), (40, 34), (28, 35)], (75, 220, 255))
    s.outline()
    return s


def draw_destroyer() -> ShipCanvas:
    s = ShipCanvas()
    for ey in [24, 31.5, 39]:
        s.engine_glow(9, ey, 6, 2.5)
    # Twin forward assault booms
    s.mirror_poly([(12, 22), (50, 20), (57, 24), (48, 27), (12, 27)], (152, 172, 202))
    # Central armored bridge core
    s.poly([(12, 26), (42, 27), (46, 31.5), (42, 36), (12, 37)], (192, 210, 232))
    # Forward railgun tips & cyan sensor core
    s.rect(52, 22, 58, 24, (95, 232, 255))
    s.rect(52, 39, 58, 41, (95, 232, 255))
    s.rect(24, 29, 36, 34, (75, 215, 255))
    s.outline()
    return s


def draw_cruiser() -> ShipCanvas:
    s = ShipCanvas()
    for ey in [21, 28, 35, 42]:
        s.engine_glow(8, ey, 6, 2.4)
    # Broad armored mid-wings
    s.mirror_poly([(12, 27), (22, 13), (40, 17), (46, 27)], (132, 152, 184))
    # Hammerhead cruiser bow & main hull
    s.poly([(11, 23), (48, 22), (58, 27), (58, 36), (48, 41), (11, 40)], (176, 196, 222))
    # Dorsal command bridge & turret
    s.poly([(22, 26), (38, 27), (42, 31.5), (38, 36), (22, 37)], (210, 224, 242))
    s.rect(28, 29, 36, 34, (85, 230, 255))
    s.rect(48, 25, 55, 27, (255, 195, 75))
    s.rect(48, 36, 55, 38, (255, 195, 75))
    s.outline()
    return s


def draw_battleship() -> ShipCanvas:
    s = ShipCanvas()
    for ey in [18, 25, 31.5, 38, 45]:
        s.engine_glow(7, ey, 6.5, 2.5)
    # Heavy broadside wing nacelles
    s.mirror_poly([(10, 25), (18, 10), (42, 13), (50, 23)], (122, 142, 174))
    # Massive central hull
    s.poly([(10, 20), (50, 20), (60, 28), (60, 35), (50, 43), (10, 43)], (168, 188, 216))
    # Layered armor deck & twin dorsal turrets
    s.poly([(18, 24), (48, 24), (54, 31.5), (48, 39), (18, 39)], (202, 218, 238))
    for tx in [26, 39]:
        s.circle(tx, 31.5, 4.0, (118, 136, 164))
        s.rect(tx, 30, tx + 7, 33, (235, 242, 252))
    # Glowing reactor vents & cyan bridge
    s.rect(18, 14, 38, 16, (75, 220, 255))
    s.rect(18, 47, 38, 49, (60, 185, 225))
    s.outline()
    return s


def draw_titan() -> ShipCanvas:
    s = ShipCanvas()
    for ey in [15, 23, 31.5, 40, 48]:
        s.engine_glow(6, ey, 7, 2.8, (125, 215, 255))
    # Colossal split-prow flagship hull
    s.mirror_poly([(9, 28), (14, 8), (48, 12), (61, 22), (56, 28), (36, 28)], (142, 162, 196))
    # Central reactor spine & glowing plasma superweapon channel
    s.poly([(9, 24), (38, 25), (38, 38), (9, 39)], (192, 210, 236))
    s.rect(34, 29, 59, 34, (155, 115, 255))
    s.rect(36, 30, 60, 33, (220, 245, 255))
    # Gold flagship crest & bridge
    s.rect(16, 27, 32, 36, (235, 195, 82))
    s.rect(20, 29, 29, 34, (85, 235, 255))
    s.outline()
    return s


def draw_doom_star() -> ShipCanvas:
    s = ShipCanvas()
    cx, cy, r = 32.0, 31.5, 25.0
    lx, ly, lz = -0.5, -0.5, 0.7
    for y in range(4, 60):
        for x in range(4, 60):
            dx, dy = x - cx, y - cy
            d = math.hypot(dx, dy)
            if d <= r:
                nx, ny = dx / r, dy / r
                nz = math.sqrt(max(0.0, 1.0 - nx * nx - ny * ny))
                ndotl = max(0.18, nx * lx + ny * ly + nz * lz)
                # Equatorial trench & armor panel grid
                base = (132, 146, 172)
                if abs(dy) < 2.2:
                    base = (48, 56, 74)
                elif (x % 8 == 0) or (y % 8 == 0):
                    base = (108, 122, 148)
                dither = (BAYER4[y & 3][x & 3] / 16.0 - 0.5) * 0.08
                s.put(x, y, shade(base, ndotl * 1.18 + dither))
    # Glowing crimson-violet superlaser dish (upper-right hemisphere)
    s.circle(41, 23, 8.0, (72, 78, 98))
    s.circle(41, 23, 5.5, (185, 62, 148))
    s.circle(41, 23, 2.8, (255, 210, 240))
    # Equatorial cyan lights
    for lx0 in range(12, 53, 6):
        s.put(lx0, 31, (95, 235, 255))
    s.outline()
    return s


def draw_transport() -> ShipCanvas:
    s = ShipCanvas()
    s.engine_glow(8, 25, 6, 2.8, (255, 185, 65))
    s.engine_glow(8, 38, 6, 2.8, (255, 185, 65))
    # Bulky armored freighter/troop hull
    s.poly([(12, 19), (48, 20), (57, 27), (57, 36), (48, 43), (12, 44)], (152, 166, 186))
    # Four modular drop-pod bays in industrial amber-gold
    for bx in [18, 30]:
        s.rect(bx, 21, bx + 9, 28, (218, 176, 62))
        s.rect(bx, 35, bx + 9, 42, (188, 148, 48))
    # Reinforced armored prow & cockpit
    s.poly([(44, 24), (55, 28), (55, 35), (44, 39)], (196, 208, 224))
    s.rect(47, 29, 53, 34, (85, 225, 255))
    s.outline()
    return s


def draw_pirate() -> ShipCanvas:
    s = ShipCanvas()
    s.engine_glow(10, 26, 7, 3, (255, 115, 45))
    s.engine_glow(10, 37, 7, 3, (255, 115, 45))
    # Jagged crimson-gunmetal corsair blades
    s.poly([(13, 28), (22, 10), (46, 17), (35, 26)], (188, 56, 56))
    s.poly([(13, 35), (24, 53), (48, 46), (34, 37)], (146, 42, 46))
    # Spiked dark gunmetal hull
    s.poly([(12, 24), (48, 26), (60, 31.5), (48, 37), (12, 39)], (102, 108, 124))
    # Crimson warpaint stripe & fiery cockpit
    s.poly([(24, 27), (44, 29), (44, 34), (24, 36)], (215, 62, 54))
    s.rect(34, 29, 43, 34, (255, 185, 65))
    s.outline()
    return s


SHIPS = {
    "scout": draw_scout,
    "colony": draw_colony,
    "frigate": draw_frigate,
    "destroyer": draw_destroyer,
    "cruiser": draw_cruiser,
    "battleship": draw_battleship,
    "titan": draw_titan,
    "doom_star": draw_doom_star,
    "transport": draw_transport,
    "pirate": draw_pirate,
}

PLANETS = [
    ("gaia", 101),
    ("terran", 202),
    ("ocean", 303),
    ("swamp", 404),
    ("arid", 505),
    ("desert", 606),
    ("tundra", 707),
    ("barren", 808),
    ("toxic", 909),
    ("radiated", 1010),
]


def main() -> None:
    os.makedirs(PLANETS_DIR, exist_ok=True)
    os.makedirs(SHIPS_DIR, exist_ok=True)

    p_sheet = Image.new("RGBA", (64 * 5 + 16 * 6, 64 * 2 + 16 * 3), (10, 14, 24, 255))
    p_bytes = 0
    for idx, (biome, seed) in enumerate(PLANETS):
        img = render_planet(biome, seed)
        out_path = os.path.join(PLANETS_DIR, f"{biome}.png")
        img.save(out_path, "PNG", optimize=True)
        p_bytes += os.path.getsize(out_path)
        p_sheet.alpha_composite(img, (16 + (idx % 5) * 80, 16 + (idx // 5) * 80))
    p_sheet.save("/tmp/planets_v4_sheet.png", "PNG")

    s_sheet = Image.new("RGBA", (64 * 5 + 16 * 6, 64 * 2 + 16 * 3), (10, 14, 24, 255))
    s_bytes = 0
    for idx, (hull, fn) in enumerate(SHIPS.items()):
        c = fn()
        out_path = os.path.join(SHIPS_DIR, f"{hull}.png")
        c.img.save(out_path, "PNG", optimize=True)
        s_bytes += os.path.getsize(out_path)
        s_sheet.alpha_composite(c.img, (16 + (idx % 5) * 80, 16 + (idx // 5) * 80))
    s_sheet.save("/tmp/ships_v4_sheet.png", "PNG")

    print(f"Generated 10 64x64 planets ({p_bytes} bytes total) & 10 64x64 ships ({s_bytes} bytes total)")


if __name__ == "__main__":
    main()
