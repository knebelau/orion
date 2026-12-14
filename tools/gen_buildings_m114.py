#!/usr/bin/env python3
"""Generate 64x64 16-bit isometric pixelart sprites for the 43 new M114 buildings.

Reuses Canvas64 from gen_buildings_v3.py so all 59 building sprites share one
consistent isometric pixel-art style, shading, glow, and outline language.
"""

import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from gen_buildings_v3 import Canvas64, OUT_DIR, shade  # noqa: E402


def draw_pad(c: Canvas64, base_col=(72, 82, 98), rim=(108, 122, 144), r=22):
    """Standard isometric foundation pad."""
    c.iso_box(32, 50, r, r * 0.5, 4, base_col)
    for dx in range(-r + 4, r - 3, 6):
        c.put(32 + dx, 48, rim)


def draw_wonder_aura(c: Canvas64, glow_col=(255, 215, 95), ring_col=(255, 235, 145)):
    """Subtle golden wonder halo & ring accents for Empire/Galactic Wonders."""
    c.add_glow(32, 30, 26, glow_col, 0.38)
    for angle_i in range(0, 360, 12):
        rad = math.radians(angle_i)
        x = int(round(32 + math.cos(rad) * 25))
        y = int(round(47 + math.sin(rad) * 9))
        c.put(x, y, ring_col, 175)


def make_dome(c: Canvas64, base, dome_col, glow_col, r=14, cy=40, rings=False, spires=0):
    draw_pad(c, base)
    c.iso_box(32, 46, r + 2, (r + 2) * 0.5, 5, base)
    c.sphere(32, cy, r, dome_col, specular=shade(dome_col, 1.35), dome_only=True)
    c.add_glow(32, cy - 4, r + 4, glow_col, 0.35)
    if rings:
        for dx in range(-r, r + 1):
            dy = int(round(math.sqrt(max(0.0, r * r - dx * dx)) * 0.35))
            c.put(32 + dx, cy + dy - 2, shade(glow_col, 1.2), 215)
    for i in range(spires):
        ox = -14 + i * 14 if spires == 3 else (-10 + i * 20 if spires == 2 else 0)
        c.cylinder(32 + ox, 44, 2.5, 1.2, 16, shade(base, 1.2))
        c.add_glow(32 + ox, 26, 4.5, glow_col, 0.6)


def make_tower(c: Canvas64, base, body, accent, levels=3, antenna=True):
    draw_pad(c, base)
    y = 46
    for lv in range(levels):
        w = max(6, 15 - lv * 3)
        h = 9
        c.iso_box(32, y, w, w * 0.5, h, shade(body, 0.92 + lv * 0.08))
        for wx in range(-w + 3, w - 2, 3):
            c.put(32 + wx, y - h // 2, accent)
        y -= h + 1
    if antenna:
        c.cylinder(32, y + 2, 1.5, 0.8, 10, shade(body, 1.25))
        c.add_glow(32, y - 9, 5.0, accent, 0.7)


def make_reactor(c: Canvas64, base, shell, core_col, coils=3):
    draw_pad(c, base)
    c.iso_box(32, 46, 16, 8, 6, shell)
    c.cylinder(32, 41, 10, 4.8, 17, shade(shell, 1.1))
    for i in range(coils):
        yy = 26 + i * 5
        for dx in range(-10, 11):
            c.put(32 + dx, yy, core_col, 230)
    c.add_glow(32, 30, 14, core_col, 0.55)
    c.sphere(32, 23, 8.5, core_col, specular=(255, 255, 255), dome_only=True)


def make_factory(c: Canvas64, base, wall, accent, stacks=2, clean=False):
    draw_pad(c, base)
    c.iso_box(28, 46, 14, 7, 12, wall)
    c.iso_box(42, 48, 9, 4.5, 8, shade(wall, 0.9))
    for wx in range(18, 38, 4):
        c.put(wx, 40, accent)
        c.put(wx, 43, accent)
    for i in range(stacks):
        sx = 20 + i * 10
        c.cylinder(sx, 35, 3.0, 1.5, 14, shade(wall, 0.8))
        plume_col = (140, 235, 215) if clean else (180, 145, 110)
        c.add_glow(sx, 19, 6.0, plume_col, 0.5)


def make_defense(c: Canvas64, base, armor, glow_col, barrels=2, dish=False):
    draw_pad(c, base)
    c.iso_box(32, 46, 15, 7.5, 8, armor)
    c.cylinder(32, 39, 9, 4.2, 9, shade(armor, 1.12))
    if dish:
        c.sphere(32, 27, 9.5, shade(armor, 1.3), specular=(220, 240, 255), dome_only=True)
        c.add_glow(32, 20, 8.5, glow_col, 0.6)
    else:
        for i in range(barrels):
            bx = 27 + i * 10 if barrels == 2 else 32
            c.cylinder(bx, 34, 2.2, 1.1, 14, shade(armor, 1.25))
            c.add_glow(bx, 18, 5.0, glow_col, 0.65)


def make_orbital(c: Canvas64, hull, accent, glow_col, rings=2):
    c.add_glow(32, 32, 22, glow_col, 0.35)
    c.iso_box(32, 38, 13, 6.5, 9, hull)
    c.cylinder(32, 30, 6, 3.0, 13, shade(hull, 1.15))
    for r_idx in range(rings):
        rx = 18 + r_idx * 5
        ry = 7 + r_idx * 2
        for deg in range(0, 360, 8):
            rad = math.radians(deg)
            x = int(round(32 + math.cos(rad) * rx))
            y = int(round(34 + math.sin(rad) * ry))
            c.put(x, y, accent, 225)
    c.add_glow(32, 18, 7.0, glow_col, 0.65)


def make_wonder(c: Canvas64, style: str, primary, accent, glow_col):
    draw_wonder_aura(c, glow_col=glow_col, ring_col=accent)
    draw_pad(c, shade(primary, 0.65), rim=accent, r=24)
    if style == "bank":
        c.iso_box(32, 46, 18, 9, 11, primary)
        for cx in (20, 26, 32, 38, 44):
            c.cylinder(cx, 43, 2.0, 1.0, 13, accent)
        c.iso_box(32, 29, 19, 9.5, 4, shade(primary, 1.2))
        c.sphere(32, 24, 8.5, accent, specular=(255, 252, 220), dome_only=True)
    elif style == "academy":
        c.iso_box(32, 46, 17, 8.5, 7, primary)
        c.sphere(32, 36, 12.5, accent, specular=(220, 248, 255), dome_only=True)
        c.cylinder(18, 43, 3.0, 1.5, 17, shade(primary, 1.2))
        c.cylinder(46, 43, 3.0, 1.5, 17, shade(primary, 1.2))
        c.add_glow(32, 22, 9.0, glow_col, 0.65)
    elif style == "archive":
        c.iso_box(32, 47, 15, 7.5, 7, primary)
        c.iso_box(32, 38, 10, 5.0, 16, accent)
        c.add_glow(32, 24, 13.0, glow_col, 0.6)
    elif style == "citadel":
        c.iso_box(32, 46, 19, 9.5, 11, primary)
        for ox in (-12, 12):
            c.cylinder(32 + ox, 43, 3.8, 1.9, 17, shade(primary, 1.18))
        c.sphere(32, 34, 14.0, glow_col, specular=(235, 250, 255), dome_only=True)
    elif style == "shipyard":
        make_orbital(c, primary, accent, glow_col, rings=2)
    elif style == "garden":
        c.iso_box(32, 46, 18, 9, 6, (62, 108, 72))
        c.sphere(32, 36, 14.5, (85, 205, 130), specular=(200, 255, 210), dome_only=True)
        c.cylinder(32, 40, 2.8, 1.4, 10, (120, 88, 56))
        c.sphere(32, 28, 6.5, (115, 235, 120), specular=(210, 255, 185), dome_only=True)
    elif style == "singularity":
        c.iso_box(32, 47, 15, 7.5, 6, primary)
        for r in (16, 12):
            for deg in range(0, 360, 10):
                rad = math.radians(deg)
                c.put(int(32 + math.cos(rad) * r), int(27 + math.sin(rad) * r * 0.55), accent)
        c.add_glow(32, 27, 14.0, glow_col, 0.75)
        c.sphere(32, 27, 6.0, (25, 15, 45), specular=glow_col)
    else:  # monolith
        c.iso_box(32, 48, 13, 6.5, 5, shade(primary, 0.8))
        c.iso_box(32, 45, 7, 3.5, 30, primary)
        for yy in range(18, 43, 5):
            c.put(32, yy, accent)
            c.put(31, yy, glow_col)
            c.put(33, yy, glow_col)
        c.add_glow(32, 22, 14.0, glow_col, 0.65)


SPECS = {
    # Food & Biology
    "hydroponic_tower": lambda c: make_tower(c, (58, 84, 70), (78, 158, 112), (165, 250, 185), levels=3, antenna=False),
    "algae_bioreactor": lambda c: make_reactor(c, (50, 78, 68), (64, 128, 98), (115, 245, 155), coils=3),
    "weather_control_net": lambda c: make_defense(c, (62, 86, 102), (92, 142, 182), (140, 230, 255), dish=True),
    "cloning_clinic": lambda c: make_dome(c, (72, 92, 104), (110, 198, 182), (165, 255, 225), r=13, cy=40, spires=2),
    "gene_gardens": lambda c: make_dome(c, (56, 92, 62), (90, 205, 118), (185, 255, 145), r=15, cy=40, rings=True),
    "biosphere_dome": lambda c: make_dome(c, (54, 88, 96), (78, 192, 172), (145, 248, 235), r=16, cy=38, rings=True, spires=2),
    "aquaculture_complex": lambda c: make_dome(c, (48, 78, 108), (64, 152, 212), (130, 225, 255), r=13, cy=41, rings=True),

    # Industry, Energy & Environment
    "solar_array": lambda c: make_tower(c, (64, 74, 92), (58, 112, 192), (255, 228, 115), levels=2, antenna=True),
    "geothermal_plant": lambda c: make_reactor(c, (82, 66, 60), (128, 86, 68), (255, 148, 72), coils=3),
    "fusion_reactor": lambda c: make_reactor(c, (64, 78, 98), (88, 118, 158), (110, 225, 255), coils=4),
    "antimatter_plant": lambda c: make_reactor(c, (72, 58, 88), (116, 78, 154), (235, 120, 255), coils=4),
    "singularity_power_core": lambda c: make_reactor(c, (52, 54, 78), (82, 78, 132), (165, 195, 255), coils=4),
    "automated_foundry": lambda c: make_factory(c, (78, 68, 64), (138, 92, 72), (255, 178, 82), stacks=2, clean=False),
    "nano_assembly_hall": lambda c: make_factory(c, (62, 76, 94), (92, 134, 168), (125, 240, 255), stacks=2, clean=True),
    "robotic_manufacturing": lambda c: make_factory(c, (74, 74, 82), (124, 114, 96), (255, 205, 95), stacks=3, clean=False),
    "gravity_forge": lambda c: make_factory(c, (74, 62, 74), (136, 78, 96), (255, 130, 110), stacks=2, clean=False),
    "orbital_space_elevator": lambda c: make_tower(c, (68, 78, 96), (112, 136, 172), (145, 230, 255), levels=4, antenna=True),
    "eco_filter": lambda c: make_factory(c, (54, 82, 74), (76, 142, 118), (145, 250, 195), stacks=2, clean=True),
    "nuclear_waste_disposal": lambda c: make_reactor(c, (66, 76, 68), (94, 126, 92), (175, 245, 115), coils=2),
    "atmosphere_purifier": lambda c: make_dome(c, (58, 88, 92), (96, 202, 205), (170, 255, 245), r=13, cy=40, spires=3),
    "recycling_complex": lambda c: make_factory(c, (58, 80, 74), (86, 136, 116), (135, 242, 175), stacks=1, clean=True),

    # Research
    "deep_space_observatory": lambda c: make_dome(c, (58, 68, 94), (104, 134, 192), (155, 215, 255), r=14, cy=39, spires=1),
    "quantum_datacenter": lambda c: make_tower(c, (54, 66, 94), (72, 116, 188), (115, 235, 255), levels=3, antenna=True),
    "holo_university": lambda c: make_dome(c, (64, 72, 98), (118, 128, 210), (175, 215, 255), r=14, cy=40, rings=True),
    "xeno_archive": lambda c: make_tower(c, (64, 60, 88), (124, 96, 172), (215, 165, 255), levels=3, antenna=False),
    "positronic_think_tank": lambda c: make_reactor(c, (56, 64, 92), (88, 108, 178), (135, 225, 255), coils=3),

    # Economy & Morale
    "pleasure_dome": lambda c: make_dome(c, (86, 68, 94), (210, 124, 188), (255, 195, 235), r=15, cy=39, rings=True),
    "media_center": lambda c: make_tower(c, (72, 68, 92), (142, 112, 192), (255, 210, 125), levels=3, antenna=True),
    "admin_citadel": lambda c: make_tower(c, (78, 76, 88), (148, 136, 114), (255, 225, 135), levels=3, antenna=False),
    "free_trade_port": lambda c: make_orbital(c, (124, 134, 152), (255, 212, 102), (255, 225, 140), rings=1),

    # Defense & Logistics
    "deep_space_sensor_array": lambda c: make_defense(c, (58, 72, 92), (92, 122, 158), (115, 235, 255), dish=True),
    "subspace_jammer": lambda c: make_defense(c, (68, 56, 86), (114, 82, 152), (215, 125, 255), dish=True),
    "planetary_flak_battery": lambda c: make_defense(c, (76, 72, 72), (128, 112, 102), (255, 162, 85), barrels=2),
    "bunker_network": lambda c: make_defense(c, (72, 74, 78), (118, 122, 128), (165, 215, 165), barrels=1),
    "grand_shipyard": lambda c: make_orbital(c, (108, 122, 146), (135, 215, 255), (145, 225, 255), rings=2),

    # Wonders
    "galactic_central_bank": lambda c: make_wonder(c, "bank", (158, 136, 86), (255, 222, 115), (255, 215, 95)),
    "grand_academy": lambda c: make_wonder(c, "academy", (84, 116, 178), (165, 232, 255), (135, 220, 255)),
    "quantum_archive": lambda c: make_wonder(c, "archive", (88, 86, 168), (155, 220, 255), (185, 145, 255)),
    "shield_citadel": lambda c: make_wonder(c, "citadel", (96, 118, 148), (145, 235, 255), (110, 215, 255)),
    "eternal_shipyard": lambda c: make_wonder(c, "shipyard", (128, 138, 162), (255, 215, 110), (140, 225, 255)),
    "world_garden": lambda c: make_wonder(c, "garden", (74, 136, 86), (185, 255, 155), (135, 245, 165)),
    "singular_reactor": lambda c: make_wonder(c, "singularity", (94, 82, 158), (255, 215, 130), (215, 145, 255)),
    "galactic_monolith": lambda c: make_wonder(c, "monolith", (126, 112, 168), (255, 228, 135), (255, 215, 110)),
}


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    for bid, draw_fn in SPECS.items():
        c = Canvas64(64)
        draw_fn(c)
        c.add_outline((12, 18, 30))
        out_path = os.path.join(OUT_DIR, f"{bid}.png")
        c.save(out_path)
    print(f"Generated {len(SPECS)} 64x64 building sprites in {OUT_DIR}")


if __name__ == "__main__":
    main()
