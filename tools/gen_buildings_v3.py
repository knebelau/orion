#!/usr/bin/env python3
"""Generate high-detail 64x64 16-bit isometric pixelart sprites for all 16 buildings (M51).

Outputs transparent RGBA PNGs into assets/sprites/buildings/<building_id>.png
and a preview contact sheet in /tmp/buildings_v3_sheet.png for visual QA.
"""

import math
import os
from PIL import Image

OUT_DIR = os.path.join(os.path.dirname(__file__), "..", "assets", "sprites", "buildings")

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


class Canvas64:
    """64x64 pixelart canvas with isometric 2:1 3D primitives, dithering, glow & outline."""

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

    def add_glow(self, cx: float, cy: float, radius: float, col: tuple[int, int, int], strength: float = 0.75) -> None:
        r0 = int(math.ceil(radius))
        for dy in range(-r0, r0 + 1):
            for dx in range(-r0, r0 + 1):
                x, y = int(round(cx)) + dx, int(round(cy)) + dy
                if 0 <= x < self.size and 0 <= y < self.size:
                    d = math.hypot(dx, dy)
                    if d <= radius:
                        t = (1.0 - d / radius) ** 2.0 * strength
                        er, eg, eb, ea = self.px[x, y]
                        if ea == 0:
                            self.px[x, y] = (col[0], col[1], col[2], clamp(t * 175.0))
                        else:
                            self.px[x, y] = (
                                clamp(er + col[0] * t),
                                clamp(eg + col[1] * t),
                                clamp(eb + col[2] * t),
                                min(255, max(ea, clamp(t * 200.0))),
                            )

    def rect(self, x0: int, y0: int, x1: int, y1: int, col: tuple[int, int, int], a: int = 255) -> None:
        for y in range(min(y0, y1), max(y0, y1) + 1):
            for x in range(min(x0, x1), max(x0, x1) + 1):
                self.put(x, y, col, a)

    def line(self, x0: float, y0: float, x1: float, y1: float, col: tuple[int, int, int], a: int = 255) -> None:
        steps = max(1, int(math.ceil(math.hypot(x1 - x0, y1 - y0) * 1.5)))
        for i in range(steps + 1):
            t = i / steps
            self.put(int(round(x0 + (x1 - x0) * t)), int(round(y0 + (y1 - y0) * t)), col, a)

    def fill_poly(self, pts: list[tuple[float, float]], col: tuple[int, int, int], a: int = 255) -> None:
        ys = [p[1] for p in pts]
        min_y = max(0, int(math.floor(min(ys))))
        max_y = min(self.size - 1, int(math.ceil(max(ys))))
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
            for i in range(0, len(xs) - 1, 2):
                for x in range(max(0, int(math.floor(xs[i]))), min(self.size, int(math.ceil(xs[i + 1])))):
                    self.put(x, y, col, a)

    def ellipse(self, cx: float, cy: float, rx: float, ry: float, col: tuple[int, int, int], a: int = 255) -> None:
        for y in range(int(math.floor(cy - ry)) - 1, int(math.ceil(cy + ry)) + 2):
            for x in range(int(math.floor(cx - rx)) - 1, int(math.ceil(cx + rx)) + 2):
                nx = (x - cx) / max(0.5, rx)
                ny = (y - cy) / max(0.5, ry)
                if nx * nx + ny * ny <= 1.0:
                    self.put(x, y, col, a)

    def iso_diamond(self, cx: float, cy: float, rx: float, ry: float, col: tuple[int, int, int], a: int = 255) -> None:
        self.fill_poly([(cx, cy - ry), (cx + rx, cy), (cx, cy + ry), (cx - rx, cy)], col, a)

    def iso_box(
        self,
        cx: float,
        base_y: float,
        rx: float,
        ry: float,
        h: float,
        top_col: tuple[int, int, int],
        left_col: tuple[int, int, int] | None = None,
        right_col: tuple[int, int, int] | None = None,
        bevel: bool = True,
    ) -> None:
        """Draw a shaded 3D isometric box with top, lit-left, and shaded-right faces."""
        lc = left_col if left_col is not None else shade(top_col, 0.78)
        rc = right_col if right_col is not None else shade(top_col, 0.54)
        top_y = base_y - h
        # Left face
        self.fill_poly(
            [(cx - rx, top_y), (cx, top_y + ry), (cx, base_y + ry), (cx - rx, base_y)],
            lc,
        )
        # Right face
        self.fill_poly(
            [(cx, top_y + ry), (cx + rx, top_y), (cx + rx, base_y), (cx, base_y + ry)],
            rc,
        )
        # Top face
        self.iso_diamond(cx, top_y, rx, ry, top_col)
        if bevel:
            hi = mix(top_col, (255, 255, 255), 0.35)
            self.line(cx - rx, top_y, cx, top_y - ry, hi)
            self.line(cx, top_y - ry, cx + rx, top_y, mix(top_col, (255, 255, 255), 0.18))
            self.line(cx, top_y + ry, cx, base_y + ry, shade(rc, 0.72))

    def cylinder(
        self,
        cx: float,
        base_y: float,
        rx: float,
        ry: float,
        h: float,
        col: tuple[int, int, int],
        top_col: tuple[int, int, int] | None = None,
    ) -> None:
        """Draw a shaded vertical cylinder with directional cylindrical lighting."""
        tc = top_col if top_col is not None else mix(col, (255, 255, 255), 0.2)
        top_y = base_y - h
        for y in range(int(math.floor(top_y)), int(math.ceil(base_y + ry)) + 1):
            for x in range(int(math.floor(cx - rx)), int(math.ceil(cx + rx)) + 1):
                nx = (x - cx) / max(0.5, rx)
                if abs(nx) > 1.0:
                    continue
                bottom_curve = base_y + ry * math.sqrt(max(0.0, 1.0 - nx * nx))
                top_curve = top_y + ry * math.sqrt(max(0.0, 1.0 - nx * nx))
                if top_y <= y <= bottom_curve:
                    # Cylindrical shading: brightest at nx = -0.38
                    lit = 0.48 + 0.55 * max(0.0, 1.0 - abs(nx + 0.35) * 0.92)
                    d = (BAYER4[y & 3][x & 3] / 16.0 - 0.5) * 0.08
                    self.put(x, y, shade(col, lit + d))
                elif top_y - ry <= y < top_curve:
                    pass
        self.ellipse(cx, top_y, rx, ry, tc)
        self.ellipse(cx - rx * 0.15, top_y - ry * 0.1, rx * 0.55, ry * 0.45, mix(tc, (255, 255, 255), 0.25))

    def sphere(
        self,
        cx: float,
        cy: float,
        r: float,
        col: tuple[int, int, int],
        specular: tuple[int, int, int] = (255, 255, 255),
        alpha: int = 255,
        dome_only: bool = False,
    ) -> None:
        """Draw a 3D shaded pixelart sphere or hemisphere dome with Bayer dithering."""
        lx, ly, lz = -0.52, -0.52, 0.68
        for y in range(int(math.floor(cy - r)) - 1, int(math.ceil(cy + r)) + 2):
            if dome_only and y > cy + r * 0.22:
                continue
            for x in range(int(math.floor(cx - r)) - 1, int(math.ceil(cx + r)) + 2):
                nx = (x - cx) / max(0.5, r)
                ny = (y - cy) / max(0.5, r)
                d2 = nx * nx + ny * ny
                if d2 <= 1.0:
                    nz = math.sqrt(max(0.0, 1.0 - d2))
                    ndotl = max(0.18, nx * lx + ny * ly + nz * lz)
                    spec = max(0.0, (nx * (-0.38) + ny * (-0.42) + nz * 0.82)) ** 10.0
                    dither = (BAYER4[y & 3][x & 3] / 16.0 - 0.5) * 0.07
                    base = shade(col, ndotl * 1.12 + dither)
                    final = mix(base, specular, min(0.85, spec * 0.9))
                    self.put(x, y, final, alpha)

    def add_outline(self, outline_col: tuple[int, int, int] = (12, 18, 30)) -> None:
        """Add a crisp 1px dark pixelart silhouette outline around opaque regions."""
        src = self.img.copy()
        spx = src.load()
        for y in range(self.size):
            for x in range(self.size):
                if spx[x, y][3] >= 120:
                    continue
                touch = False
                for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
                    nx, ny = x + dx, y + dy
                    if 0 <= nx < self.size and 0 <= ny < self.size and spx[nx, ny][3] >= 180:
                        touch = True
                        break
                if touch:
                    er, eg, eb, ea = spx[x, y]
                    if ea == 0:
                        self.px[x, y] = (outline_col[0], outline_col[1], outline_col[2], 235)
                    else:
                        self.px[x, y] = (
                            clamp(outline_col[0] * 0.7 + er * 0.3),
                            clamp(outline_col[1] * 0.7 + eg * 0.3),
                            clamp(outline_col[2] * 0.7 + eb * 0.3),
                            240,
                        )

    def save(self, path: str) -> None:
        self.img.save(path, "PNG", optimize=True)


# ---------------------------------------------------------------------------
# All 16 bespoke 64x64 isometric sci-fi buildings
# ---------------------------------------------------------------------------

def draw_hydroponic_farm() -> Canvas64:
    c = Canvas64()
    # Isometric foundation platform
    c.iso_box(32, 49, 25, 11, 5, (145, 168, 188), (105, 128, 150), (74, 92, 114))
    # Water recycling silo (back left)
    c.cylinder(17, 37, 5, 2.5, 14, (130, 178, 210), (195, 228, 248))
    c.line(17, 29, 27, 36, (70, 225, 255))
    # Main lush biodome (right-center)
    c.ellipse(36, 43, 14, 6.5, (48, 128, 62))
    c.sphere(36, 41, 13.5, (110, 215, 235), (245, 255, 255), alpha=210, dome_only=True)
    # Lush crops visible inside main dome
    for gx, gy in [(30, 41), (34, 42), (38, 41), (42, 42), (33, 38), (39, 38)]:
        c.ellipse(gx, gy, 2.5, 1.5, (58, 198, 86))
        c.put(gx, gy - 1, (140, 245, 125))
    # Structural glass ribs
    for ox in [-7, 0, 7]:
        c.line(36, 28, 36 + ox, 43, (195, 235, 250), 170)
    # Secondary front-left biodome
    c.ellipse(21, 46, 8, 4, (54, 145, 68))
    c.sphere(21, 45, 8.0, (125, 225, 235), (255, 255, 255), alpha=215, dome_only=True)
    for gx, gy in [(18, 45), (22, 46), (24, 44)]:
        c.ellipse(gx, gy, 1.8, 1.1, (72, 215, 92))
    # Glowing cyan hydroponic conduit
    c.line(22, 48, 34, 48, (80, 240, 255))
    c.add_glow(36, 37, 10, (90, 245, 175), 0.25)
    c.add_outline()
    return c


def draw_automated_factory() -> Canvas64:
    c = Canvas64()
    # Heavy industrial base
    c.iso_box(32, 50, 25, 11, 5, (118, 124, 136), (86, 92, 104), (60, 66, 76))
    # Twin tall smokestacks (back)
    c.cylinder(22, 34, 3.8, 2.0, 22, (132, 138, 150), (88, 92, 104))
    c.cylinder(33, 31, 3.8, 2.0, 20, (132, 138, 150), (88, 92, 104))
    # Orange warning stripes on stacks
    c.rect(19, 17, 25, 18, (235, 140, 40))
    c.rect(30, 16, 36, 17, (235, 140, 40))
    # Steam/smoke puffs
    c.ellipse(24, 9, 4, 2.5, (175, 185, 200), 145)
    c.ellipse(28, 6, 3, 2, (195, 205, 220), 110)
    c.ellipse(36, 8, 3.5, 2, (175, 185, 200), 135)
    # Main assembly hall
    c.iso_box(34, 45, 17, 8, 15, (148, 154, 166), (112, 118, 130), (76, 82, 94))
    # Sawtooth roof ridges
    c.iso_box(31, 30, 8, 4, 4, (172, 178, 190))
    c.iso_box(39, 33, 7, 3.5, 4, (164, 170, 182))
    # Glowing molten furnace bays on left & right walls
    for fx, fy in [(23, 41), (28, 44), (39, 44), (44, 41)]:
        c.rect(fx - 1, fy - 2, fx + 1, fy + 1, (255, 145, 35))
        c.put(fx, fy - 1, (255, 238, 140))
    c.add_glow(25, 42, 7, (255, 135, 30), 0.45)
    c.add_glow(42, 42, 7, (255, 135, 30), 0.35)
    # Yellow hazard crane arm (front-left)
    c.line(14, 46, 14, 34, (235, 190, 48))
    c.line(14, 34, 24, 34, (235, 190, 48))
    c.add_outline()
    return c


def draw_research_lab() -> Canvas64:
    c = Canvas64()
    # Clean bright white-silver campus foundation
    c.iso_box(32, 50, 24, 11, 4, (186, 204, 224), (138, 158, 184), (96, 114, 142))
    # Left lab wing
    c.iso_box(22, 44, 10, 5, 12, (215, 228, 242), (165, 184, 208), (115, 136, 164))
    # Central high-tech observatory tower
    c.cylinder(36, 43, 10, 5, 16, (198, 214, 232), (225, 238, 250))
    # Glowing cyan lab window bands
    for wy in [34, 39]:
        for wx in range(29, 44, 3):
            c.rect(wx, wy, wx + 1, wy + 1, (65, 220, 255))
    for wx in [16, 20, 24]:
        c.rect(wx, 37, wx + 1, 40, (70, 225, 255))
    # Observatory dome + telescope slit
    c.sphere(36, 27, 9.5, (210, 226, 245), (255, 255, 255), dome_only=True)
    c.line(36, 21, 43, 15, (90, 230, 255))
    c.line(37, 22, 44, 16, (170, 245, 255))
    # Parabolic antenna dish on left roof
    c.line(22, 32, 22, 25, (140, 160, 185))
    c.ellipse(22, 23, 5, 3, (170, 215, 245))
    c.put(22, 22, (110, 245, 255))
    c.add_glow(43, 16, 7, (75, 225, 255), 0.55)
    c.add_outline()
    return c


def draw_trade_hub() -> Canvas64:
    c = Canvas64()
    # Wide golden-trimmed trade plaza
    c.iso_box(32, 51, 26, 12, 4, (132, 146, 168), (94, 108, 130), (66, 78, 98))
    # Illuminated landing pad on front-right
    c.iso_diamond(41, 44, 11, 5, (72, 86, 110))
    c.line(37, 44, 45, 44, (255, 210, 75))
    c.line(41, 42, 41, 46, (255, 210, 75))
    # Mini docked cargo shuttle on pad
    c.iso_box(41, 43, 4, 2, 3, (225, 232, 240), (175, 185, 200), (125, 138, 156))
    c.put(38, 43, (80, 230, 255))
    # Grand terminal tower (left-back)
    c.iso_box(24, 43, 12, 6, 18, (215, 182, 92), (165, 136, 68), (118, 96, 48))
    c.iso_box(24, 25, 8, 4, 6, (240, 210, 115), (188, 158, 78), (138, 112, 56))
    # Glowing cyan-gold holographic beacon spire
    c.line(24, 19, 24, 9, (255, 228, 115))
    c.ellipse(24, 12, 4, 2, (90, 235, 255), 185)
    c.add_glow(24, 11, 8, (255, 215, 85), 0.6)
    # Cargo containers (front-left)
    c.iso_box(19, 48, 4, 2, 3, (210, 92, 68))
    c.iso_box(26, 51, 4, 2, 3, (68, 168, 210))
    c.add_outline()
    return c


def draw_orbital_shipyard() -> Canvas64:
    c = Canvas64()
    # Zero-G orbital drydock structural ring/gantry (no ground base!)
    # Back gantry spine
    c.iso_box(32, 24, 20, 4, 4, (135, 152, 174), (96, 112, 134), (70, 84, 104))
    # Four vertical steel cradle arms
    for ax in [15, 24, 40, 49]:
        c.rect(ax - 1, 22, ax + 1, 46, (124, 140, 164))
        c.put(ax - 1, 24, (190, 210, 235))
        c.put(ax, 46, (80, 225, 255))
    # Lower gantry keel
    c.iso_box(32, 48, 20, 4, 3, (118, 134, 156), (86, 100, 122), (62, 74, 92))
    # Half-built starship hull suspended inside the dock!
    c.fill_poly([(18, 35), (34, 29), (47, 35), (34, 41)], (188, 205, 228))
    c.fill_poly([(22, 35), (34, 31), (42, 35), (34, 39)], (118, 142, 175))
    # Glowing engine core & welding sparks
    c.ellipse(20, 35, 3, 2, (95, 230, 255))
    c.add_glow(20, 35, 7, (75, 215, 255), 0.65)
    c.put(37, 32, (255, 245, 180))
    c.add_glow(37, 32, 5, (255, 195, 70), 0.65)
    # Control bridge module on top
    c.iso_box(32, 19, 6, 3, 5, (165, 186, 212))
    c.rect(30, 15, 34, 16, (90, 235, 255))
    c.add_outline()
    return c


def draw_soil_enrichment() -> Canvas64:
    c = Canvas64()
    # Lush mossy eco-terrace base
    c.iso_box(32, 50, 25, 11, 5, (78, 154, 86), (56, 118, 66), (42, 88, 52))
    # Central atmospheric processor core
    c.cylinder(32, 44, 9, 4.5, 14, (132, 166, 152), (175, 210, 194))
    # Three tall emerald bio-scrubber chimneys
    for sx, sy, sh in [(21, 41, 18), (32, 34, 20), (43, 41, 17)]:
        c.cylinder(sx, sy, 3.8, 1.8, sh, (92, 182, 118), (155, 240, 175))
        # Glowing emerald mist vents at top
        c.ellipse(sx, sy - sh - 2, 4.5, 2.5, (110, 245, 195), 170)
        c.add_glow(sx, sy - sh - 2, 7, (95, 245, 165), 0.45)
    # Bioluminescent root conduits on platform
    c.line(21, 44, 32, 48, (105, 245, 145))
    c.line(43, 44, 32, 48, (105, 245, 145))
    c.add_outline()
    return c


def draw_fusion_plant() -> Canvas64:
    c = Canvas64()
    # Reinforced reactor base
    c.iso_box(32, 51, 25, 11, 5, (116, 128, 148), (82, 92, 112), (56, 64, 82))
    # Four angled containment pylons around the sphere
    for px0, py0 in [(16, 44), (48, 44), (21, 35), (43, 35)]:
        c.iso_box(px0, py0, 4, 2, 12, (162, 142, 112), (124, 104, 78), (88, 72, 54))
    # Glowing spherical fusion plasma core!
    c.sphere(32, 31, 12.5, (68, 185, 255), (245, 255, 255))
    c.add_glow(32, 31, 18, (75, 210, 255), 0.65)
    # Equatorial copper-titanium magnetic containment ring
    c.ellipse(32, 32, 17, 5.5, (195, 148, 78), 230)
    c.ellipse(32, 31, 13, 3.5, (95, 230, 255), 220)
    # Top plasma injector spire
    c.cylinder(32, 20, 4, 2, 8, (148, 162, 182), (210, 232, 255))
    c.put(32, 12, (170, 250, 255))
    c.add_outline()
    return c


def draw_quantum_institute() -> Canvas64:
    c = Canvas64()
    # Sleek obsidian-violet tech base
    c.iso_box(32, 52, 24, 11, 4, (92, 88, 132), (66, 62, 102), (48, 44, 78))
    # Four tall silver-violet levitation spires
    for sx, sy in [(17, 46), (47, 46), (22, 36), (42, 36)]:
        c.iso_box(sx, sy, 3.2, 1.8, 18, (175, 168, 220), (126, 118, 172), (88, 82, 132))
        c.put(sx, sy - 19, (220, 145, 255))
    # Floating luminous quantum octahedron in the center!
    c.fill_poly([(32, 10), (43, 26), (32, 32)], (198, 115, 255))
    c.fill_poly([(32, 10), (21, 26), (32, 32)], (125, 218, 255))
    c.fill_poly([(32, 42), (43, 26), (32, 32)], (122, 68, 188))
    c.fill_poly([(32, 42), (21, 26), (32, 32)], (82, 138, 215))
    # Energy arcs from spires to crystal
    c.line(17, 28, 23, 26, (185, 235, 255), 200)
    c.line(47, 28, 41, 26, (235, 165, 255), 200)
    c.add_glow(32, 26, 16, (175, 125, 255), 0.65)
    c.add_outline()
    return c


def draw_missile_base() -> Canvas64:
    c = Canvas64()
    # Armored hexagonal bunker foundation
    c.iso_box(32, 51, 25, 11, 7, (112, 122, 114), (82, 92, 84), (58, 66, 60))
    # Upper fortified silo deck
    c.iso_box(32, 44, 19, 9, 8, (132, 142, 134), (96, 106, 98), (68, 76, 70))
    # Four red-tipped orbital interceptor missiles emerging from silos
    for mx, my in [(24, 34), (32, 31), (40, 34), (32, 38)]:
        c.cylinder(mx, my, 2.6, 1.2, 12, (205, 212, 220), (225, 65, 58))
        # Red warhead cone
        c.fill_poly([(mx - 2.5, my - 12), (mx, my - 17), (mx + 2.5, my - 12)], (235, 68, 56))
        c.put(mx, my - 15, (255, 185, 150))
    # Targeting radar dish on right flank
    c.line(47, 42, 47, 32, (145, 155, 165))
    c.ellipse(47, 30, 4.5, 3, (175, 190, 205))
    c.put(47, 30, (255, 90, 70))
    c.add_glow(32, 20, 7, (255, 95, 65), 0.35)
    c.add_outline()
    return c


def draw_star_base() -> Canvas64:
    c = Canvas64()
    # Zero-G orbital command station: outer ring + 4 radial docking arms
    c.ellipse(32, 34, 24, 12, (112, 132, 162))
    c.ellipse(32, 34, 18, 8.5, (42, 54, 78))
    c.ellipse(32, 34, 16, 7.5, (0, 0, 0), 0)
    # Clear inner ring hole cleanly
    for y in range(25, 44):
        for x in range(15, 50):
            if ((x - 32) / 16.5) ** 2 + ((y - 34) / 7.5) ** 2 < 1.0:
                c.px[x, y] = (0, 0, 0, 0)
    # 4 radial spokes
    c.line(10, 34, 54, 34, (165, 185, 212))
    c.line(10, 35, 54, 35, (115, 135, 162))
    c.line(32, 22, 32, 46, (165, 185, 212))
    # Central command spire
    c.cylinder(32, 42, 9, 4.5, 16, (148, 172, 204), (195, 218, 242))
    c.sphere(32, 25, 8.5, (90, 195, 245), (255, 255, 255), dome_only=True)
    # Lower sensor needle & upper comms mast
    c.line(32, 45, 32, 55, (155, 178, 208))
    c.line(32, 17, 32, 8, (185, 210, 238))
    c.put(32, 8, (105, 240, 255))
    # Navigation beacons on ring tips
    for bx, by in [(9, 34), (55, 34), (32, 22), (32, 46)]:
        c.put(bx, by, (105, 245, 255))
        c.add_glow(bx, by, 4, (75, 220, 255), 0.5)
    c.add_glow(32, 25, 9, (80, 215, 255), 0.4)
    c.add_outline()
    return c


def draw_robo_miner_plant() -> Canvas64:
    c = Canvas64()
    # Rocky mining terrace base
    c.iso_box(32, 51, 25, 11, 5, (128, 108, 86), (94, 78, 62), (68, 56, 44))
    # Ore crusher silo (left)
    c.iso_box(19, 45, 8, 4, 11, (158, 146, 128), (118, 108, 94), (84, 76, 66))
    # Towering industrial yellow-steel drill derrick (center-right)
    c.line(28, 45, 35, 12, (232, 182, 52))
    c.line(44, 45, 37, 12, (186, 140, 38))
    c.line(29, 45, 36, 12, (245, 205, 82))
    # Cross-bracing
    for by in [22, 30, 38]:
        span = int((by - 10) * 0.24)
        c.line(36 - span, by, 36 + span, by, (215, 165, 45))
    # Top drill head housing
    c.iso_box(36, 15, 5, 2.5, 4, (238, 192, 62))
    # Glowing amber plasma laser drill beam plunging into ground!
    c.rect(35, 16, 37, 47, (255, 175, 45))
    c.line(36, 16, 36, 47, (255, 248, 185))
    c.add_glow(36, 46, 9, (255, 145, 35), 0.75)
    c.add_glow(36, 28, 6, (255, 195, 65), 0.35)
    c.add_outline()
    return c


def draw_cloning_center() -> Canvas64:
    c = Canvas64()
    # Sterile medical white-teal terrace
    c.iso_box(32, 51, 24, 11, 5, (206, 224, 232), (156, 178, 192), (112, 134, 150))
    # Main medical pavilion
    c.iso_box(32, 45, 17, 8, 9, (224, 238, 245), (176, 198, 212), (132, 154, 170))
    # Three luminous vertical bio-stasis tanks!
    for tx, ty in [(23, 38), (32, 34), (41, 38)]:
        c.cylinder(tx, ty, 4.2, 2.0, 15, (72, 228, 198), (185, 248, 242))
        c.rect(tx - 1, ty - 12, tx + 1, ty - 3, (145, 255, 228))
        c.add_glow(tx, ty - 8, 7, (70, 245, 205), 0.45)
    # Medical cross / helix crest on front facade
    c.line(30, 44, 34, 44, (65, 225, 185))
    c.line(32, 42, 32, 46, (65, 225, 185))
    c.add_outline()
    return c


def draw_galactic_currency_exchange() -> Canvas64:
    c = Canvas64()
    # Grand obsidian-gold plaza
    c.iso_box(32, 52, 25, 11, 4, (86, 94, 114), (62, 68, 86), (44, 48, 64))
    # Twin golden-obsidian financial skyscrapers
    c.iso_box(22, 47, 8, 4, 27, (238, 198, 78), (94, 108, 136), (62, 72, 98))
    c.iso_box(42, 47, 8, 4, 27, (238, 198, 78), (94, 108, 136), (62, 72, 98))
    # Golden vertical trim & lit windows
    for wy in range(24, 46, 4):
        c.rect(18, wy, 20, wy + 1, (255, 220, 95))
        c.rect(24, wy + 1, 26, wy + 2, (255, 220, 95))
        c.rect(38, wy, 40, wy + 1, (255, 220, 95))
        c.rect(44, wy + 1, 46, wy + 2, (255, 220, 95))
    # Illuminated skybridge connecting both towers
    c.iso_box(32, 33, 10, 3, 4, (245, 212, 102), (195, 162, 64), (145, 118, 45))
    # Floating golden holographic Credit emblem above skybridge
    c.iso_diamond(32, 14, 6, 6, (255, 222, 85))
    c.iso_diamond(32, 14, 3, 3, (255, 252, 200))
    c.add_glow(32, 14, 11, (255, 210, 65), 0.65)
    c.add_outline()
    return c


def draw_planetary_shield_gen() -> Canvas64:
    c = Canvas64()
    # Heavy circular generator base
    c.cylinder(32, 50, 20, 9, 6, (112, 134, 164), (154, 178, 208))
    # Central towering aegis Tesla spire
    c.cylinder(32, 44, 5.5, 2.8, 26, (148, 172, 204), (205, 232, 255))
    # Concentric energy emitter rings
    for ry in [24, 30, 36]:
        c.ellipse(32, ry, 9, 3.2, (88, 225, 255))
    # Translucent glowing cyan shield dome projected around the entire base!
    c.sphere(32, 38, 23.0, (70, 215, 255), (220, 250, 255), alpha=105, dome_only=True)
    # Bright emitter apex
    c.sphere(32, 16, 4.0, (175, 248, 255), (255, 255, 255))
    c.add_glow(32, 16, 12, (75, 225, 255), 0.75)
    c.add_outline()
    return c


def draw_star_fortress() -> Canvas64:
    c = Canvas64()
    # Colossal armored octagonal orbital citadel
    c.iso_box(32, 44, 24, 12, 12, (144, 156, 178), (102, 114, 136), (72, 82, 102))
    # Four heavy corner turret bastions
    for tx, ty in [(14, 36), (50, 36), (32, 24), (32, 48)]:
        c.cylinder(tx, ty, 5.5, 2.8, 9, (164, 176, 198), (205, 218, 238))
        c.put(tx, ty - 10, (255, 110, 95))
    # Central armored command keep
    c.iso_box(32, 32, 13, 6.5, 13, (178, 190, 212), (128, 140, 164), (88, 98, 120))
    # Glowing violet-cyan antimatter core & spire
    c.sphere(32, 18, 5.5, (165, 125, 255), (255, 255, 255))
    c.line(32, 13, 32, 6, (205, 225, 250))
    c.add_glow(32, 18, 12, (155, 115, 255), 0.65)
    # Glowing cyan viewport strips
    for wx in [24, 28, 36, 40]:
        c.rect(wx, 34, wx + 1, 35, (85, 230, 255))
    c.add_outline()
    return c


def draw_artemis_system_net() -> Canvas64:
    c = Canvas64()
    # Sleek triangular orbital perimeter defense & mine-net hub
    nodes = [(32, 12), (12, 46), (52, 46)]
    # Glowing crimson-orange laser perimeter net lines
    c.line(nodes[0][0], nodes[0][1], nodes[1][0], nodes[1][1], (255, 115, 75))
    c.line(nodes[1][0], nodes[1][1], nodes[2][0], nodes[2][1], (255, 115, 75))
    c.line(nodes[2][0], nodes[2][1], nodes[0][0], nodes[0][1], (255, 115, 75))
    # Golden lattice booms from central hub to all 3 nodes
    for nx, ny in nodes:
        c.line(32, 34, nx, ny, (218, 182, 88))
        c.line(33, 34, nx + 1, ny, (158, 126, 56))
    # Three perimeter targeting node pods
    for nx, ny in nodes:
        c.sphere(nx, ny, 5.0, (148, 162, 186), (235, 245, 255))
        c.sphere(nx, ny, 2.2, (255, 95, 65), (255, 235, 175))
        c.add_glow(nx, ny, 8, (255, 95, 65), 0.55)
    # Central orbital sensor core
    c.sphere(32, 34, 8.5, (162, 178, 204), (245, 250, 255))
    c.sphere(32, 34, 4.0, (255, 185, 65), (255, 255, 220))
    c.add_glow(32, 34, 11, (255, 165, 55), 0.55)
    c.add_outline()
    return c


BUILDINGS = {
    "hydroponic_farm": draw_hydroponic_farm,
    "automated_factory": draw_automated_factory,
    "research_lab": draw_research_lab,
    "trade_hub": draw_trade_hub,
    "orbital_shipyard": draw_orbital_shipyard,
    "soil_enrichment": draw_soil_enrichment,
    "fusion_plant": draw_fusion_plant,
    "quantum_institute": draw_quantum_institute,
    "missile_base": draw_missile_base,
    "star_base": draw_star_base,
    "robo_miner_plant": draw_robo_miner_plant,
    "cloning_center": draw_cloning_center,
    "galactic_currency_exchange": draw_galactic_currency_exchange,
    "planetary_shield_gen": draw_planetary_shield_gen,
    "star_fortress": draw_star_fortress,
    "artemis_system_net": draw_artemis_system_net,
}


def main() -> None:
    os.makedirs(OUT_DIR, exist_ok=True)
    sheet = Image.new("RGBA", (64 * 4 + 16 * 5, 64 * 4 + 16 * 5), (14, 22, 36, 255))
    total_bytes = 0
    for idx, (bid, fn) in enumerate(BUILDINGS.items()):
        canvas = fn()
        out_path = os.path.join(OUT_DIR, f"{bid}.png")
        canvas.save(out_path)
        total_bytes += os.path.getsize(out_path)
        col = idx % 4
        row = idx // 4
        sheet.alpha_composite(canvas.img, (16 + col * 80, 16 + row * 80))
    sheet_path = "/tmp/buildings_v3_sheet.png"
    sheet.save(sheet_path, "PNG")
    print(f"Generated {len(BUILDINGS)} 64x64 building sprites ({total_bytes} bytes total)")
    print(f"Preview sheet: {sheet_path}")


if __name__ == "__main__":
    main()
