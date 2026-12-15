#!/usr/bin/env python3
"""Generates deterministic retro pixel-art PWA icons for Orion 4X (M139)."""
from pathlib import Path
from PIL import Image

OUT_DIR = Path(__file__).resolve().parent.parent / "assets" / "pwa"


def render_base_icon(size: int = 32) -> Image.Image:
    img = Image.new("RGBA", (size, size), (11, 14, 20, 255))
    px = img.load()

    cx, cy = size / 2.0 - 0.5, size / 2.0 - 0.5

    # Subtle radial space glow + background stars
    for y in range(size):
        for x in range(size):
            dx = (x - cx) / (size * 0.5)
            dy = (y - cy) / (size * 0.5)
            d = (dx * dx + dy * dy) ** 0.5
            if d < 0.95:
                glow = max(0.0, 1.0 - d / 0.95)
                r = int(11 + glow * 16)
                g = int(14 + glow * 28)
                b = int(20 + glow * 54)
                px[x, y] = (r, g, b, 255)

    # Deterministic pixel stars
    stars = [
        (4, 5, (180, 215, 255)),
        (26, 4, (255, 235, 190)),
        (6, 25, (150, 195, 255)),
        (27, 24, (190, 225, 255)),
        (24, 10, (120, 175, 240)),
        (8, 12, (140, 185, 240)),
        (14, 4, (130, 175, 230)),
        (19, 27, (170, 205, 250)),
    ]
    for sx, sy, col in stars:
        px[sx, sy] = (*col, 255)

    # Outer cyan orbital ring
    for y in range(size):
        for x in range(size):
            dx = x - cx
            dy = y - cy
            d = (dx * dx + dy * dy) ** 0.5
            if 10.7 <= d <= 11.7:
                px[x, y] = (58, 155, 225, 255)
            elif 7.2 <= d <= 8.0:
                px[x, y] = (40, 105, 165, 255)

    # Central golden-cyan star corona + bright core
    for y in range(size):
        for x in range(size):
            dx = x - cx
            dy = y - cy
            d = (dx * dx + dy * dy) ** 0.5
            if d <= 2.3:
                px[x, y] = (255, 252, 225, 255)
            elif d <= 3.6:
                px[x, y] = (255, 215, 115, 255)
            elif d <= 4.8:
                px[x, y] = (230, 150, 65, 255)

    # Cross diffraction spikes for crisp 4X star look
    for delta in range(-6, 7):
        if abs(delta) >= 3:
            fade = 1.0 - (abs(delta) - 3) / 4.5
            col = (
                int(110 + 145 * fade),
                int(175 + 75 * fade),
                int(220 + 35 * fade),
                255,
            )
            px[int(cx) + delta, int(cy)] = col
            px[int(cx), int(cy) + delta] = col

    # Orbiting cyan/emerald planet on upper-right orbit
    px_c, py_c = 23, 9
    for dy in range(-2, 3):
        for dx in range(-2, 3):
            if dx * dx + dy * dy <= 4:
                col = (95, 225, 175, 255) if (dx + dy) <= 0 else (42, 145, 130, 255)
                px[px_c + dx, py_c + dy] = col

    # Second smaller amber planet on lower-left orbit
    px2, py2 = 9, 22
    for dy in range(-1, 2):
        for dx in range(-1, 2):
            if dx * dx + dy * dy <= 2:
                px[px2 + dx, py2 + dy] = (245, 175, 85, 255)

    return img


def main() -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    base = render_base_icon(32)
    targets = [
        ("icon-192.png", 192),
        ("icon-512.png", 512),
        ("apple-touch-icon.png", 180),
    ]
    for filename, target_size in targets:
        scaled = base.resize((target_size, target_size), Image.NEAREST)
        scaled.save(OUT_DIR / filename, format="PNG")
    print(f"Generated {len(targets)} PWA icons in {OUT_DIR}")


if __name__ == "__main__":
    main()
