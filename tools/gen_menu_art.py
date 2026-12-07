#!/usr/bin/env python3
"""Generate 16-bit pixelart title screen assets for Orion 4X (M52):
- assets/sprites/menu/galaxy_bg.png (640x360, RGB)
- assets/sprites/menu/hero_planet.png (128x128, RGBA with transparent background)
"""

import math
import os
import random
from PIL import Image

OUT_DIR = os.path.join(os.path.dirname(__file__), "..", "assets", "sprites", "menu")

# 4x4 Bayer ordered dithering matrix (normalized to -0.5..+0.5)
BAYER4 = [
    [0, 8, 2, 10],
    [12, 4, 14, 6],
    [3, 11, 1, 9],
    [15, 7, 13, 5],
]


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


def clamp_u8(v: float) -> int:
    return max(0, min(255, int(round(v))))


def quantize_dither(r: float, g: float, b: float, x: int, y: int, levels: int = 24) -> tuple[int, int, int]:
    d = (BAYER4[y & 3][x & 3] / 16.0 - 0.5) * (255.0 / levels) * 0.85
    step = 255.0 / levels
    qr = round((r + d) / step) * step
    qg = round((g + d) / step) * step
    qb = round((b + d) / step) * step
    return (clamp_u8(qr), clamp_u8(qg), clamp_u8(qb))


def generate_galaxy_bg(path: str) -> None:
    """Render a lush 320x180 pixelart spiral galaxy & nebula, upscaled 2x NEAREST to 640x360."""
    w, h = 320, 180
    img = Image.new("RGB", (w, h))
    px = img.load()

    # Tilted spiral galaxy centered slightly upper-right for dramatic composition behind menu
    cx, cy = w * 0.52, h * 0.44
    tilt_cos = math.cos(-0.28)
    tilt_sin = math.sin(-0.28)

    for y in range(h):
        for x in range(w):
            # Deep space base gradient
            r, g, b = 5.0, 8.0, 18.0

            # Large-scale cosmic nebula clouds (indigo, teal, violet)
            nx = x / 62.0
            ny = y / 62.0
            warp_x = fbm(nx + 4.1, ny + 1.7, 11, 3) * 1.4
            warp_y = fbm(nx - 2.3, ny + 5.9, 23, 3) * 1.4
            neb1 = fbm(nx + warp_x, ny + warp_y, 37, 4)
            neb2 = fbm(nx * 1.4 - warp_y * 0.8, ny * 1.4 + warp_x * 0.8, 59, 4)

            if neb1 > 0.44:
                t = (neb1 - 0.44) / 0.56
                t = t * t
                r += 32.0 * t
                g += 18.0 * t
                b += 68.0 * t
            if neb2 > 0.48:
                t = (neb2 - 0.48) / 0.52
                t = t * t
                r += 10.0 * t
                g += 52.0 * t
                b += 78.0 * t

            # Spiral galaxy projection
            dx = x - cx
            dy = y - cy
            gx = dx * tilt_cos - dy * tilt_sin
            gy = (dx * tilt_sin + dy * tilt_cos) * 2.25  # inclined disk
            dist = math.hypot(gx, gy)
            angle = math.atan2(gy, gx)

            # Galactic core glow
            core = math.exp(-(dist * dist) / (2.0 * 24.0 * 24.0))
            inner_halo = math.exp(-dist / 58.0)

            # 2 main logarithmic spiral arms + 2 fainter secondary arms
            arm_phase = angle * 2.0 - dist * 0.052 + fbm(x / 24.0, y / 24.0, 101, 3) * 1.15
            arm_primary = max(0.0, math.cos(arm_phase)) ** 2.6
            arm_secondary = max(0.0, math.cos(arm_phase + math.pi * 0.55)) ** 4.0
            disk_falloff = math.exp(-dist / 108.0) * (1.0 - math.exp(-dist / 14.0))
            clump = fbm(x / 11.0, y / 11.0, 131, 3)

            arm_val = (arm_primary * 0.85 + arm_secondary * 0.35) * disk_falloff * (0.55 + 0.85 * clump)

            # Warm golden-white galactic core
            r += core * 245.0 + inner_halo * 48.0
            g += core * 215.0 + inner_halo * 36.0
            b += core * 170.0 + inner_halo * 64.0

            # Cyan-blue outer spiral arms + magenta star-forming knots
            knot = max(0.0, fbm(x / 7.5, y / 7.5, 199, 2) - 0.56) * 2.4
            r += arm_val * (92.0 + 135.0 * knot)
            g += arm_val * (145.0 + 45.0 * (1.0 - knot))
            b += arm_val * (235.0 + 35.0 * knot)

            # Subtle dark dust lanes slicing through the arms
            dust = max(0.0, fbm(x / 14.0, y / 14.0, 227, 3) - 0.58) * disk_falloff * 1.4
            r *= 1.0 - min(0.55, dust)
            g *= 1.0 - min(0.55, dust)
            b *= 1.0 - min(0.45, dust)

            # Slight vignette at screen corners for crisp UI contrast
            vx = (x - w * 0.5) / (w * 0.5)
            vy = (y - h * 0.5) / (h * 0.5)
            vig = 1.0 - 0.32 * min(1.0, (vx * vx + vy * vy) * 0.7)
            r *= vig
            g *= vig
            b *= vig

            px[x, y] = quantize_dither(r, g, b, x, y, levels=28)

    # Multi-layered crisp pixel starfield
    rng = random.Random(4207)
    star_colors = [
        (255, 255, 255),
        (205, 232, 255),
        (255, 236, 190),
        (170, 215, 255),
        (255, 195, 165),
        (220, 200, 255),
    ]
    for _ in range(290):
        sx = rng.randrange(0, w)
        sy = rng.randrange(0, h)
        col = rng.choice(star_colors)
        bright = rng.uniform(0.45, 1.0)
        br, bg, bb = px[sx, sy]
        nr = clamp_u8(max(br, col[0] * bright))
        ng = clamp_u8(max(bg, col[1] * bright))
        nb = clamp_u8(max(bb, col[2] * bright))
        px[sx, sy] = (nr, ng, nb)

    # 18 prominent cross-glint stars
    for _ in range(18):
        sx = rng.randrange(8, w - 8)
        sy = rng.randrange(8, h - 8)
        col = rng.choice([(255, 252, 240), (175, 235, 255), (255, 220, 155)])
        px[sx, sy] = (255, 255, 255)
        for dx, dy in [(-1, 0), (1, 0), (0, -1), (0, 1)]:
            br, bg, bb = px[sx + dx, sy + dy]
            px[sx + dx, sy + dy] = (
                clamp_u8(br * 0.35 + col[0] * 0.65),
                clamp_u8(bg * 0.35 + col[1] * 0.65),
                clamp_u8(bb * 0.35 + col[2] * 0.65),
            )
        if rng.random() < 0.45:
            for dx, dy in [(-2, 0), (2, 0), (0, -2), (0, 2)]:
                br, bg, bb = px[sx + dx, sy + dy]
                px[sx + dx, sy + dy] = (
                    clamp_u8(br * 0.65 + col[0] * 0.35),
                    clamp_u8(bg * 0.65 + col[1] * 0.35),
                    clamp_u8(bb * 0.65 + col[2] * 0.35),
                )

    # Upscale 2x with NEAREST for authentic chunky 16-bit pixelart
    out = img.resize((640, 360), Image.Resampling.NEAREST)
    out.save(path, "PNG", optimize=True)


def generate_hero_planet(path: str) -> None:
    """Render a 128x128 transparent RGBA 16-bit pixelart ringed Gaia/Terran hero planet."""
    size = 128
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    px = img.load()

    cx, cy = 63.5, 63.5
    radius = 40.0

    # Light direction (upper-left front)
    lx, ly, lz = -0.58, -0.42, 0.70
    l_len = math.sqrt(lx * lx + ly * ly + lz * lz)
    lx, ly, lz = lx / l_len, ly / l_len, lz / l_len

    # Ring plane parameters (tilted ellipse passing behind top-right and in front of bottom-left)
    ring_tilt = -0.34
    rcos = math.cos(ring_tilt)
    rsin = math.sin(ring_tilt)
    ring_inner = 48.0
    ring_outer = 62.0

    def sample_ring(x: float, y: float):
        dx = x - cx
        dy = y - cy
        rx = dx * rcos - dy * rsin
        ry = (dx * rsin + dy * rcos) * 3.1
        rd = math.hypot(rx, ry)
        if ring_inner <= rd <= ring_outer:
            t = (rd - ring_inner) / (ring_outer - ring_inner)
            # Cassini-like ring gap & bands
            band = 0.65 + 0.35 * math.sin(t * 22.0)
            if 0.56 < t < 0.65:
                band *= 0.18  # dark gap
            edge = math.sin(t * math.pi) ** 0.45
            # Planet shadow on back-right side of ring
            shadow = 1.0
            if rx > 12.0 and ry < 14.0:
                sh_t = min(1.0, max(0.0, (rx - 12.0) / 26.0))
                shadow = 1.0 - 0.62 * sh_t
            alpha = clamp_u8(215.0 * edge * band)
            if alpha < 18:
                return None
            # Warm icy-gold + cyan shimmer ring tones
            rr = (175.0 + 55.0 * (1.0 - t)) * band * shadow
            rg = (210.0 + 30.0 * (1.0 - t)) * band * shadow
            rb = (240.0 - 25.0 * t) * band * shadow
            qr, qg, qb = quantize_dither(rr, rg, rb, int(x), int(y), levels=18)
            is_front = ry > 0.0
            return (qr, qg, qb, alpha, is_front)
        return None

    for y in range(size):
        for x in range(size):
            dx = x - cx
            dy = y - cy
            d = math.hypot(dx, dy)
            ring = sample_ring(x, y)

            # Back half of rings behind planet
            if ring is not None and not ring[4] and d >= radius:
                px[x, y] = (ring[0], ring[1], ring[2], ring[3])

            # Soft outer cyan atmospheric halo around planet
            if radius <= d <= radius + 6.5:
                ht = 1.0 - (d - radius) / 6.5
                # Brighter on sunlit limb
                nx_e = dx / max(1.0, d)
                ny_e = dy / max(1.0, d)
                sun_bias = max(0.22, (nx_e * lx + ny_e * ly + 0.55))
                ha = clamp_u8(150.0 * (ht * ht) * min(1.0, sun_bias))
                if ha > 10:
                    existing = px[x, y]
                    if existing[3] == 0:
                        px[x, y] = (72, 205, 255, ha)
                    else:
                        # Blend halo over back ring
                        a_f = ha / 255.0
                        px[x, y] = (
                            clamp_u8(existing[0] * (1.0 - a_f) + 72.0 * a_f),
                            clamp_u8(existing[1] * (1.0 - a_f) + 205.0 * a_f),
                            clamp_u8(existing[2] * (1.0 - a_f) + 255.0 * a_f),
                            max(existing[3], ha),
                        )

            # Planet sphere
            if d < radius:
                nx = dx / radius
                ny = dy / radius
                nz = math.sqrt(max(0.0, 1.0 - nx * nx - ny * ny))

                # Spherical texture coordinates
                lon = math.atan2(nx, nz)
                lat = math.asin(max(-1.0, min(1.0, ny)))

                # Continents & oceans via fBm
                cont = fbm(lon * 2.1 + 1.8, lat * 2.4 + 0.7, 307, 4)
                detail = fbm(lon * 5.2 - 0.5, lat * 5.2 + 2.1, 419, 3)
                elev = cont * 0.78 + detail * 0.22

                # Polar ice caps
                polar = abs(ny) + (detail - 0.5) * 0.14

                if polar > 0.84:
                    # Polar ice
                    sr, sg, sb = 225.0, 242.0, 255.0
                elif elev < 0.50:
                    # Deep -> shallow sapphire ocean
                    ot = elev / 0.50
                    sr = 18.0 + 28.0 * ot
                    sg = 64.0 + 78.0 * ot
                    sb = 148.0 + 72.0 * ot
                elif elev < 0.54:
                    # Coastal golden beaches / turquoise shoals
                    sr, sg, sb = 192.0, 188.0, 128.0
                elif elev < 0.69:
                    # Lush emerald continents
                    lt = (elev - 0.54) / 0.15
                    sr = 42.0 + 42.0 * lt
                    sg = 138.0 + 36.0 * (1.0 - lt * 0.4)
                    sb = 62.0 + 18.0 * lt
                else:
                    # Highland ochre & snow peaks
                    sr, sg, sb = 158.0, 148.0, 122.0

                # Swirling white cloud layer
                cloud = fbm(lon * 2.8 + ny * 1.6 + 5.2, lat * 4.0 - 1.3, 521, 3)
                if cloud > 0.58:
                    ct = min(1.0, (cloud - 0.58) / 0.24)
                    sr = sr * (1.0 - ct * 0.78) + 245.0 * ct * 0.78
                    sg = sg * (1.0 - ct * 0.78) + 250.0 * ct * 0.78
                    sb = sb * (1.0 - ct * 0.78) + 255.0 * ct * 0.78

                # Diffuse illumination + crisp pixel terminator
                ndotl = nx * lx + ny * ly + nz * lz
                lit = max(0.06, min(1.0, ndotl * 1.15 + 0.10))

                # Subtle warm city lights on the night side over continents!
                city_glow = 0.0
                if ndotl < -0.05 and elev >= 0.52 and polar <= 0.80:
                    city_n = hash2(x, y, 777)
                    if city_n > 0.90:
                        city_glow = min(1.0, (-ndotl) * 2.2)

                # Rim atmospheric scattering (Fresnel cyan glow)
                rim = ((1.0 - nz) ** 2.6) * max(0.15, ndotl + 0.45)

                fr = sr * lit + rim * 65.0 + city_glow * 245.0
                fg = sg * lit + rim * 185.0 + city_glow * 195.0
                fb = sb * lit + rim * 255.0 + city_glow * 90.0

                qr, qg, qb = quantize_dither(fr, fg, fb, x, y, levels=20)
                px[x, y] = (qr, qg, qb, 255)

            # Front half of rings in front of planet
            if ring is not None and ring[4]:
                existing = px[x, y]
                a_f = ring[3] / 255.0
                if existing[3] == 0:
                    px[x, y] = (ring[0], ring[1], ring[2], ring[3])
                elif d < radius:
                    px[x, y] = (
                        clamp_u8(existing[0] * (1.0 - a_f) + ring[0] * a_f),
                        clamp_u8(existing[1] * (1.0 - a_f) + ring[1] * a_f),
                        clamp_u8(existing[2] * (1.0 - a_f) + ring[2] * a_f),
                        255,
                    )
                else:
                    # Over outer atmospheric halo: proper Porter-Duff alpha compositing
                    ea = existing[3] / 255.0
                    out_a = a_f + ea * (1.0 - a_f)
                    if out_a > 0.001:
                        px[x, y] = (
                            clamp_u8((ring[0] * a_f + existing[0] * ea * (1.0 - a_f)) / out_a),
                            clamp_u8((ring[1] * a_f + existing[1] * ea * (1.0 - a_f)) / out_a),
                            clamp_u8((ring[2] * a_f + existing[2] * ea * (1.0 - a_f)) / out_a),
                            clamp_u8(out_a * 255.0),
                        )

    img.save(path, "PNG", optimize=True)


def main() -> None:
    os.makedirs(OUT_DIR, exist_ok=True)
    bg_path = os.path.join(OUT_DIR, "galaxy_bg.png")
    planet_path = os.path.join(OUT_DIR, "hero_planet.png")
    generate_galaxy_bg(bg_path)
    generate_hero_planet(planet_path)
    print(f"Generated {bg_path} ({os.path.getsize(bg_path)} bytes)")
    print(f"Generated {planet_path} ({os.path.getsize(planet_path)} bytes)")


if __name__ == "__main__":
    main()
