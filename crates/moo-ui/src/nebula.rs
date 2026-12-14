use egui::{Color32, ColorImage, Context, TextureHandle, TextureOptions};

/// Basisauflösung jeder prozeduralen Nebel-Wolken-Textur (M50).
pub const NEBULA_TEX_SIZE: usize = 128;
/// Anzahl der vorab generierten und gecachten Nebel-Varianten.
pub const NEBULA_VARIANT_COUNT: usize = 4;
/// Basisauflösung der prozeduralen Stern-Corona- & Lichtstrahlen-Textur.
pub const STAR_GLOW_TEX_SIZE: usize = 96;

/// Erzeugt einmalig die weiche Stern-Corona-Textur mit zarten 4-Punkt-Lichtstrahlen (`TextureOptions::LINEAR`).
pub fn load_star_glow_texture(ctx: &Context) -> TextureHandle {
    let image = generate_star_glow_image();
    ctx.load_texture("starmap_star_glow", image, TextureOptions::LINEAR)
}

/// Generiert deterministisch eine weiche, weiße Stern-Corona-Textur (`96x96` RGBA) mit
/// exponentiellem Glow-Falloff und feinen optischen Beugungsspitzen (einfärbbar je Spektralklasse).
#[must_use]
pub fn generate_star_glow_image() -> ColorImage {
    let size = STAR_GLOW_TEX_SIZE;
    let mut pixels = vec![Color32::TRANSPARENT; size * size];

    for y in 0..size {
        let ny = (y as f32 / (size - 1) as f32) * 2.0 - 1.0;
        for x in 0..size {
            let nx = (x as f32 / (size - 1) as f32) * 2.0 - 1.0;
            let dist = nx.hypot(ny);
            let edge_fade = smoothstep(0.98, 0.58, dist);
            if edge_fade <= 0.0005 {
                continue;
            }

            // Weiche exponentielle Corona + heißer Kern (keine harten Ring-Stufen)
            let halo = (-dist * 3.9).exp() * 0.62;
            let photosphere = (-dist * 9.5).exp() * 0.95;
            let core = (-dist * 21.0).exp() * 1.15;

            // Zarte 4-Punkt-Beugungsspitzen (horizontal & vertikal) + winzige Diagonale
            let spike_h = (-ny.abs() * 26.0).exp() * (-nx.abs() * 3.8).exp() * 0.42;
            let spike_v = (-nx.abs() * 26.0).exp() * (-ny.abs() * 3.8).exp() * 0.42;
            let d1 = (nx + ny) * 0.707_106_77;
            let d2 = (nx - ny) * 0.707_106_77;
            let spike_diag = ((-d1.abs() * 30.0).exp() * (-d2.abs() * 6.5).exp()
                + (-d2.abs() * 30.0).exp() * (-d1.abs() * 6.5).exp())
                * 0.14;

            let intensity =
                ((halo + photosphere + core + spike_h + spike_v + spike_diag) * edge_fade)
                    .clamp(0.0, 1.0);
            let alpha = (intensity * 255.0).round() as u8;
            pixels[y * size + x] = Color32::from_rgba_unmultiplied(255, 255, 255, alpha);
        }
    }

    ColorImage {
        size: [size, size],
        pixels,
    }
}

/// Erzeugt einmalig alle 4 organischen Nebel-Texturen mit `TextureOptions::LINEAR`.
#[must_use]
pub fn load_nebula_textures(ctx: &Context) -> Vec<TextureHandle> {
    (0..NEBULA_VARIANT_COUNT)
        .map(|variant| {
            let image = generate_nebula_image(variant as u32);
            ctx.load_texture(
                format!("nebula_cloud_{variant}"),
                image,
                TextureOptions::LINEAR,
            )
        })
        .collect()
}

/// Generiert deterministisch eine weiche, organische Gaswolken-Textur (`128x128` RGBA)
/// mittels 4-Oktaven-Value-fBm-Noise, Domain-Warping und weichem radialem Falloff (M50).
#[must_use]
pub fn generate_nebula_image(variant: u32) -> ColorImage {
    let size = NEBULA_TEX_SIZE;
    let mut pixels = vec![Color32::TRANSPARENT; size * size];

    let (edge_col, core_col) = match variant % 4 {
        0 => ([98.0_f32, 42.0, 168.0], [185.0_f32, 95.0, 235.0]), // Violett -> Magenta
        1 => ([28.0_f32, 92.0, 162.0], [75.0_f32, 210.0, 235.0]), // Tiefblau -> Cyan
        2 => ([142.0_f32, 62.0, 58.0], [235.0_f32, 162.0, 78.0]), // Purpur-Rost -> Bernstein
        _ => ([32.0_f32, 112.0, 98.0], [92.0_f32, 224.0, 172.0]), // Smaragd -> Mint-Cyan
    };

    let seed = variant.wrapping_mul(1_664_525).wrapping_add(101_390_422);

    for y in 0..size {
        let ny = (y as f32 / (size - 1) as f32) * 2.0 - 1.0;
        for x in 0..size {
            let nx = (x as f32 / (size - 1) as f32) * 2.0 - 1.0;

            // Domain-Warping für unregelmäßige, ausgefranste Wolkenarme
            let warp_x = fbm(nx * 2.1 + 3.7, ny * 2.1 - 1.4, seed) - 0.5;
            let warp_y = fbm(nx * 2.1 - 2.3, ny * 2.1 + 4.1, seed ^ 0x5A5A) - 0.5;

            let wx = nx + warp_x * 0.48;
            let wy = ny + warp_y * 0.48;

            // Weicher radialer Falloff (garantiert Alpha 0 an allen 4 Quadrat-Rändern)
            let raw_dist = nx.hypot(ny);
            let warped_dist = wx.hypot(wy);
            let outer_clip = smoothstep(0.98, 0.52, raw_dist);
            let radial = smoothstep(0.95, 0.15, warped_dist) * outer_clip;

            if radial <= 0.001 {
                continue;
            }

            // 4-Oktaven-fBm für wolkige Binnenstruktur
            let cloud = fbm(wx * 2.8 + 7.1, wy * 2.8 + 2.9, seed ^ 0xA3C5);
            let density = (radial * (0.35 + cloud * 0.95)).clamp(0.0, 1.0);

            // Farbverlauf vom transparenten Rand zum helleren Kern
            let color_t = (density * 1.15).clamp(0.0, 1.0);
            let r = (edge_col[0] + (core_col[0] - edge_col[0]) * color_t).clamp(0.0, 255.0) as u8;
            let g = (edge_col[1] + (core_col[1] - edge_col[1]) * color_t).clamp(0.0, 255.0) as u8;
            let b = (edge_col[2] + (core_col[2] - edge_col[2]) * color_t).clamp(0.0, 255.0) as u8;

            // Niedrige Gesamt-Deckkraft (~0..96 / 255 = max ~38 %), damit Sterne & Routen lesbar bleiben
            let alpha = (density * density * 96.0).clamp(0.0, 96.0) as u8;
            pixels[y * size + x] = Color32::from_rgba_unmultiplied(r, g, b, alpha);
        }
    }

    ColorImage {
        size: [size, size],
        pixels,
    }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn hash2d(ix: i32, iy: i32, seed: u32) -> f32 {
    let mut h = (ix as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((iy as u32).wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    (h & 0xFFFF) as f32 / 65535.0
}

fn value_noise(x: f32, y: f32, seed: u32) -> f32 {
    let ix = x.floor() as i32;
    let iy = y.floor() as i32;
    let fx = x - ix as f32;
    let fy = y - iy as f32;
    let ux = fx * fx * (3.0 - 2.0 * fx);
    let uy = fy * fy * (3.0 - 2.0 * fy);

    let a = hash2d(ix, iy, seed);
    let b = hash2d(ix + 1, iy, seed);
    let c = hash2d(ix, iy + 1, seed);
    let d = hash2d(ix + 1, iy + 1, seed);

    let top = a + (b - a) * ux;
    let bot = c + (d - c) * ux;
    top + (bot - top) * uy
}

fn fbm(mut x: f32, mut y: f32, seed: u32) -> f32 {
    let mut sum = 0.0_f32;
    let mut amp = 0.5_f32;
    let mut norm = 0.0_f32;
    for oct in 0..4_u32 {
        sum += value_noise(x, y, seed.wrapping_add(oct * 7919)) * amp;
        norm += amp;
        x *= 2.03;
        y *= 2.03;
        amp *= 0.5;
    }
    sum / norm.max(0.001)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn procedural_nebula_images_have_soft_edges_and_readable_alpha() {
        for variant in 0..NEBULA_VARIANT_COUNT as u32 {
            let img = generate_nebula_image(variant);
            assert_eq!(img.size, [NEBULA_TEX_SIZE, NEBULA_TEX_SIZE]);
            // Alle 4 Ecken müssen komplett transparent sein (keine Quadratkanten)
            assert_eq!(img.pixels[0].a(), 0);
            assert_eq!(img.pixels[NEBULA_TEX_SIZE - 1].a(), 0);
            assert_eq!(img.pixels[NEBULA_TEX_SIZE * (NEBULA_TEX_SIZE - 1)].a(), 0);
            assert_eq!(img.pixels[NEBULA_TEX_SIZE * NEBULA_TEX_SIZE - 1].a(), 0);

            let max_alpha = img.pixels.iter().map(Color32::a).max().unwrap_or(0);
            assert!(
                (30..=110).contains(&max_alpha),
                "Nebel-Variante {variant} Max-Alpha {max_alpha} außerhalb des lesbaren Bereichs"
            );
        }
    }

    #[test]
    fn procedural_star_glow_has_bright_core_and_soft_edges() {
        let img = generate_star_glow_image();
        assert_eq!(img.size, [STAR_GLOW_TEX_SIZE, STAR_GLOW_TEX_SIZE]);
        assert_eq!(img.pixels[0].a(), 0);
        assert_eq!(img.pixels[STAR_GLOW_TEX_SIZE - 1].a(), 0);
        assert_eq!(
            img.pixels[STAR_GLOW_TEX_SIZE * (STAR_GLOW_TEX_SIZE - 1)].a(),
            0
        );
        assert_eq!(
            img.pixels[STAR_GLOW_TEX_SIZE * STAR_GLOW_TEX_SIZE - 1].a(),
            0
        );
        let center = (STAR_GLOW_TEX_SIZE / 2) * STAR_GLOW_TEX_SIZE + (STAR_GLOW_TEX_SIZE / 2);
        assert!(img.pixels[center].a() >= 245);
    }
}
