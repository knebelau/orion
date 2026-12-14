use egui::{Align2, Color32, FontId, Pos2, Rect, Stroke, Vec2};
use moo_core::{
    ShieldArc, TacticalBattle, TacticalFacing, TacticalProjectile, TacticalShot, TacticalUnit,
    WeaponVfxKind,
};

/// Berechnet einen dezenten, gedämpften Hit-Shake-Versatz bei Treffern und Explosionen (M133).
#[must_use]
pub fn compute_hit_shake(battle: &TacticalBattle, anim_t: f32, vfx_active: bool) -> Vec2 {
    if !vfx_active || anim_t >= 0.45 {
        return Vec2::ZERO;
    }
    let has_destroyed = battle.last_shots.iter().any(|s| s.destroyed);
    let has_hull_hit = battle.last_shots.iter().any(|s| s.hull_damage > 0);
    if !has_destroyed && !has_hull_hit {
        return Vec2::ZERO;
    }
    let amp = if has_destroyed { 5.5 } else { 2.5 } * (1.0 - anim_t / 0.45);
    let phase = anim_t * 48.0;
    Vec2::new(phase.sin() * amp, (phase * 1.37).cos() * amp)
}

/// Zeichnet brennendes Feuer, Rauchfahnen und Funken auf beschädigten Schiffen (< 65 % HP, M133).
pub fn draw_damaged_ship_fires(
    painter: &egui::Painter,
    unit: &TacticalUnit,
    cell_center: Pos2,
    cell_size: f32,
    now: f64,
) {
    let hp_ratio = unit.current_hp as f32 / unit.max_hp.max(1) as f32;
    if hp_ratio >= 0.65 {
        return;
    }

    let t = now as f32;
    let seed = unit.unit_id as f32 * 1.91;
    let severity = ((0.65 - hp_ratio) / 0.65).clamp(0.15, 1.0);

    // 1. Aufsteigende Rauchwolken bei < 55 % HP
    if hp_ratio < 0.55 {
        let smoke_count = if hp_ratio < 0.30 { 4 } else { 2 };
        for i in 0..smoke_count {
            let phase = (t * 1.1 + seed + i as f32 * 0.37).fract();
            let ox = ((i as f32 * 2.1 + seed).sin()) * cell_size * 0.16;
            let oy = -phase * cell_size * 0.38;
            let radius = (2.5 + phase * 4.5) * (0.7 + severity * 0.4);
            let alpha = ((1.0 - phase) * 95.0 * severity) as u8;
            painter.circle_filled(
                Pos2::new(cell_center.x + ox, cell_center.y + oy),
                radius,
                Color32::from_rgba_unmultiplied(55, 58, 68, alpha),
            );
        }
    }

    // 2. Flackernde Flammenzungen direkt auf dem Rumpf (< 50 % HP)
    if hp_ratio < 0.50 {
        let fire_spots = if hp_ratio < 0.28 { 3 } else { 2 };
        for i in 0..fire_spots {
            let base_x = cell_center.x + ((i as f32 * 1.7 + seed).sin()) * cell_size * 0.18;
            let base_y = cell_center.y + ((i as f32 * 2.3 + seed).cos()) * cell_size * 0.12;
            let flicker = (t * 14.0 + i as f32 * 2.9 + seed).sin() * 0.3 + 0.85;
            let r_outer = cell_size * (0.11 + severity * 0.06) * flicker;
            let r_mid = r_outer * 0.68;
            let r_core = r_outer * 0.38;

            painter.circle_filled(
                Pos2::new(base_x, base_y - r_outer * 0.2),
                r_outer,
                Color32::from_rgba_unmultiplied(235, 65, 25, 165),
            );
            painter.circle_filled(
                Pos2::new(base_x, base_y - r_mid * 0.15),
                r_mid,
                Color32::from_rgba_unmultiplied(255, 155, 35, 210),
            );
            painter.circle_filled(
                Pos2::new(base_x, base_y),
                r_core,
                Color32::from_rgba_unmultiplied(255, 245, 165, 235),
            );
        }
    }

    // 3. Elektrische Funken (ab < 65 % HP)
    for i in 0..3 {
        let phase = (t * 2.4 + seed + i as f32 * 0.33).fract();
        if phase < 0.45 {
            let ang = (i as f32 * 2.4 + seed) + phase * 1.8;
            let dist = cell_size * (0.12 + phase * 0.42);
            let sp = Pos2::new(
                cell_center.x + ang.cos() * dist,
                cell_center.y + ang.sin() * dist,
            );
            let alpha = ((1.0 - phase / 0.45) * 240.0) as u8;
            painter.rect_filled(
                Rect::from_center_size(sp, Vec2::splat(2.5)),
                0.0,
                Color32::from_rgba_unmultiplied(255, 225, 115, alpha),
            );
        }
    }
}

/// Zeichnet fliegende Raketen/Torpedos mit Triebwerksfeuer und Rauchspur (M133).
pub fn draw_flying_projectiles_vfx(
    painter: &egui::Painter,
    projectiles: &[TacticalProjectile],
    rect: Rect,
    cell_size: f32,
    now: f64,
) {
    let t = now as f32;
    for proj in projectiles {
        let p = Pos2::new(
            rect.min.x + (proj.x as f32 + 0.5) * cell_size,
            rect.min.y + (proj.y as f32 + 0.5) * cell_size,
        );
        let dir_x = if proj.is_attacker { 1.0_f32 } else { -1.0_f32 };
        let pulse = (t * 16.0 + proj.id as f32).sin() * 0.25 + 1.0;

        // Rauchspur hinter dem Triebwerk
        for k in 1..=3 {
            let offset = dir_x * (k as f32 * 6.0);
            let alpha = (145 - k * 35).max(20) as u8;
            painter.circle_filled(
                Pos2::new(p.x - offset, p.y + (t * 8.0 + k as f32).sin() * 1.5),
                2.5 + k as f32 * 1.1,
                Color32::from_rgba_unmultiplied(150, 155, 170, alpha),
            );
        }
        // Triebwerksflamme
        painter.circle_filled(
            Pos2::new(p.x - dir_x * 4.5, p.y),
            4.2 * pulse,
            Color32::from_rgba_unmultiplied(255, 130, 35, 220),
        );
        painter.circle_filled(
            Pos2::new(p.x - dir_x * 3.0, p.y),
            2.3 * pulse,
            Color32::from_rgb(255, 245, 170),
        );
        // Raketenkörper
        let body_col = if proj.is_attacker {
            Color32::from_rgb(255, 220, 100)
        } else {
            Color32::from_rgb(255, 110, 90)
        };
        painter.circle_filled(p, 3.8, body_col);
        painter.circle_stroke(p, 6.0 * pulse, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 175, 70, 130)));
    }
}

/// Zeichnet waffenspezifische Effekte, gerichtete Schildblitze, Explosionen und Schadenszahlen (M133).
#[allow(clippy::too_many_arguments)]
pub fn draw_weapon_shot_vfx(
    painter: &egui::Painter,
    shot: &TacticalShot,
    s_idx: usize,
    battle: &TacticalBattle,
    rect: Rect,
    cell_size: f32,
    anim_t: f32,
    vfx_active: bool,
) {
    let p1 = Pos2::new(
        rect.min.x + (shot.from_x as f32 + 0.5) * cell_size,
        rect.min.y + (shot.from_y as f32 + 0.5) * cell_size,
    );
    let p2 = Pos2::new(
        rect.min.x + (shot.to_x as f32 + 0.5) * cell_size,
        rect.min.y + (shot.to_y as f32 + 0.5) * cell_size,
    );
    let fade = (1.0 - anim_t * 0.72).clamp(0.15, 1.0);

    match shot.weapon_kind {
        WeaponVfxKind::Beam => draw_beam_fx(painter, p1, p2, shot.is_attacker, anim_t, fade),
        WeaponVfxKind::Plasma => draw_plasma_fx(painter, p1, p2, shot.is_attacker, anim_t, fade),
        WeaponVfxKind::Railgun => draw_railgun_fx(painter, p1, p2, anim_t, fade),
        WeaponVfxKind::Missile => draw_missile_impact_fx(painter, p1, p2, anim_t, fade),
        WeaponVfxKind::Emp => draw_emp_fx(painter, p1, p2, s_idx, anim_t, fade),
        WeaponVfxKind::PointDefense => draw_pd_fx(painter, p1, p2, anim_t, fade),
    }

    if shot.hit {
        // Gerichteter Schild-Trefferbogen genau auf dem getroffenen Quadranten
        if shot.shield_damage > 0 {
            let facing = battle
                .units
                .iter()
                .find(|u| u.x == shot.to_x && u.y == shot.to_y)
                .map(|u| u.facing)
                .unwrap_or(if shot.is_attacker {
                    TacticalFacing::West
                } else {
                    TacticalFacing::East
                });
            let arc = shot.hit_arc.unwrap_or(ShieldArc::Front);
            draw_shield_arc_flash(painter, p2, cell_size, facing, arc, anim_t);
        }

        // Explosion bei Zerstörung oder Funken/Feuer-Treffer bei Hüllenschaden
        if shot.destroyed {
            draw_explosion_vfx(painter, p2, cell_size, s_idx, anim_t);
        } else if shot.hull_damage > 0 {
            draw_hull_hit_sparks(painter, p2, cell_size, s_idx, anim_t);
        }

        // Farbcodierte aufsteigende Schadenszahlen
        if vfx_active {
            let rise = anim_t * 22.0;
            let (label, color) = if shot.weapon_kind == WeaponVfxKind::Emp {
                (
                    format!("EMP -{}", shot.shield_damage),
                    Color32::from_rgb(175, 130, 255),
                )
            } else if shot.is_crit {
                (
                    format!("KRIT -{}!", shot.damage),
                    Color32::from_rgb(255, 215, 70),
                )
            } else if shot.hull_damage > 0 && shot.shield_damage == 0 {
                (
                    format!("-{}", shot.hull_damage),
                    Color32::from_rgb(255, 115, 75),
                )
            } else if shot.shield_damage > 0 && shot.hull_damage == 0 {
                (
                    format!("-{} SH", shot.shield_damage),
                    Color32::from_rgb(100, 225, 255),
                )
            } else {
                (
                    format!("-{}", shot.damage),
                    Color32::from_rgb(255, 200, 95),
                )
            };
            painter.text(
                Pos2::new(p2.x, p2.y - 12.0 - rise),
                Align2::CENTER_BOTTOM,
                label,
                FontId::proportional(if shot.is_crit || shot.destroyed { 14.0 } else { 12.5 }),
                color,
            );
        }
    } else if vfx_active {
        let rise = anim_t * 15.0;
        let (txt, col) = if shot.weapon_kind == WeaponVfxKind::PointDefense {
            ("PD!", Color32::from_rgb(115, 235, 255))
        } else {
            ("MISS", Color32::from_rgb(175, 185, 205))
        };
        painter.text(
            Pos2::new(p2.x, p2.y - 8.0 - rise),
            Align2::CENTER_BOTTOM,
            txt,
            FontId::proportional(11.0),
            col,
        );
    }
}

fn draw_beam_fx(
    painter: &egui::Painter,
    p1: Pos2,
    p2: Pos2,
    is_attacker: bool,
    anim_t: f32,
    fade: f32,
) {
    let head = Pos2::new(
        p1.x + (p2.x - p1.x) * (anim_t * 2.2).min(1.0),
        p1.y + (p2.y - p1.y) * (anim_t * 2.2).min(1.0),
    );
    let base = if is_attacker {
        Color32::from_rgb(80, 225, 255)
    } else {
        Color32::from_rgb(255, 85, 85)
    };
    // Muzzle flash
    let muzzle_r = (8.0 * (1.0 - anim_t * 0.7)).max(2.0);
    painter.circle_filled(
        p1,
        muzzle_r,
        Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), (150.0 * fade) as u8),
    );
    painter.circle_filled(
        p1,
        muzzle_r * 0.45,
        Color32::from_rgba_unmultiplied(255, 255, 255, (230.0 * fade) as u8),
    );
    // 3-layer glowing laser beam
    painter.line_segment(
        [p1, head],
        Stroke::new(
            8.5 * fade,
            Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), (65.0 * fade) as u8),
        ),
    );
    painter.line_segment(
        [p1, head],
        Stroke::new(
            3.8 * fade,
            Color32::from_rgba_unmultiplied(base.r(), base.g(), base.b(), (215.0 * fade) as u8),
        ),
    );
    painter.line_segment(
        [p1, head],
        Stroke::new(
            1.5 * fade,
            Color32::from_rgba_unmultiplied(255, 255, 255, (245.0 * fade) as u8),
        ),
    );
}

fn draw_plasma_fx(
    painter: &egui::Painter,
    p1: Pos2,
    p2: Pos2,
    is_attacker: bool,
    anim_t: f32,
    fade: f32,
) {
    let travel = (anim_t * 1.45).min(1.0);
    let orb = Pos2::new(p1.x + (p2.x - p1.x) * travel, p1.y + (p2.y - p1.y) * travel);
    let tail = Pos2::new(
        p1.x + (p2.x - p1.x) * (travel - 0.25).max(0.0),
        p1.y + (p2.y - p1.y) * (travel - 0.25).max(0.0),
    );
    let col = if is_attacker {
        Color32::from_rgb(100, 245, 165)
    } else {
        Color32::from_rgb(255, 130, 50)
    };
    painter.line_segment(
        [tail, orb],
        Stroke::new(
            6.5 * fade,
            Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), (110.0 * fade) as u8),
        ),
    );
    painter.circle_filled(
        orb,
        9.0 * fade,
        Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), (95.0 * fade) as u8),
    );
    painter.circle_filled(
        orb,
        5.0 * fade,
        Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), (230.0 * fade) as u8),
    );
    painter.circle_filled(
        orb,
        2.5 * fade,
        Color32::from_rgba_unmultiplied(255, 255, 235, (250.0 * fade) as u8),
    );
    if travel >= 0.95 {
        let splash_r = 10.0 + (anim_t - 0.65).max(0.0) * 32.0;
        painter.circle_stroke(
            p2,
            splash_r,
            Stroke::new(
                2.0_f32,
                Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), (180.0 * fade) as u8),
            ),
        );
    }
}

fn draw_railgun_fx(painter: &egui::Painter, p1: Pos2, p2: Pos2, anim_t: f32, fade: f32) {
    let travel = (anim_t * 2.8).min(1.0);
    let head = Pos2::new(p1.x + (p2.x - p1.x) * travel, p1.y + (p2.y - p1.y) * travel);
    let tail = Pos2::new(
        p1.x + (p2.x - p1.x) * (travel - 0.45).max(0.0),
        p1.y + (p2.y - p1.y) * (travel - 0.45).max(0.0),
    );
    painter.line_segment(
        [tail, head],
        Stroke::new(
            4.5 * fade,
            Color32::from_rgba_unmultiplied(255, 200, 95, (140.0 * fade) as u8),
        ),
    );
    painter.line_segment(
        [tail, head],
        Stroke::new(
            1.8 * fade,
            Color32::from_rgba_unmultiplied(255, 252, 230, (250.0 * fade) as u8),
        ),
    );
}

fn draw_missile_impact_fx(painter: &egui::Painter, p1: Pos2, p2: Pos2, anim_t: f32, fade: f32) {
    let travel = (anim_t * 1.6).min(1.0);
    let cur = Pos2::new(p1.x + (p2.x - p1.x) * travel, p1.y + (p2.y - p1.y) * travel);
    painter.line_segment(
        [p1, cur],
        Stroke::new(
            2.4_f32,
            Color32::from_rgba_unmultiplied(170, 175, 190, (120.0 * fade) as u8),
        ),
    );
    if travel >= 0.9 {
        let r = 8.0 + (anim_t - 0.55).max(0.0) * 38.0;
        painter.circle_filled(
            p2,
            r * 0.65,
            Color32::from_rgba_unmultiplied(255, 120, 35, (190.0 * fade) as u8),
        );
        painter.circle_filled(
            p2,
            r * 0.35,
            Color32::from_rgba_unmultiplied(255, 240, 145, (235.0 * fade) as u8),
        );
    }
}

fn draw_emp_fx(
    painter: &egui::Painter,
    p1: Pos2,
    p2: Pos2,
    s_idx: usize,
    anim_t: f32,
    fade: f32,
) {
    let segments = 6_usize;
    let delta = p2 - p1;
    let len = delta.length().max(1.0);
    let perp = Vec2::new(-delta.y / len, delta.x / len);
    let mut pts = Vec::with_capacity(segments + 1);
    pts.push(p1);
    for i in 1..segments {
        let frac = i as f32 / segments as f32;
        let jitter = ((i as f32 * 3.7 + s_idx as f32 + anim_t * 25.0).sin()) * 9.0;
        pts.push(Pos2::new(
            p1.x + delta.x * frac + perp.x * jitter,
            p1.y + delta.y * frac + perp.y * jitter,
        ));
    }
    pts.push(p2);
    for pair in pts.windows(2) {
        painter.line_segment(
            [pair[0], pair[1]],
            Stroke::new(
                4.5 * fade,
                Color32::from_rgba_unmultiplied(145, 95, 255, (120.0 * fade) as u8),
            ),
        );
        painter.line_segment(
            [pair[0], pair[1]],
            Stroke::new(
                1.8 * fade,
                Color32::from_rgba_unmultiplied(220, 235, 255, (245.0 * fade) as u8),
            ),
        );
    }
    let ring_r = 8.0 + anim_t * 26.0;
    painter.circle_stroke(
        p2,
        ring_r,
        Stroke::new(
            2.2 * fade,
            Color32::from_rgba_unmultiplied(175, 130, 255, (210.0 * fade) as u8),
        ),
    );
}

fn draw_pd_fx(painter: &egui::Painter, p1: Pos2, p2: Pos2, anim_t: f32, fade: f32) {
    painter.line_segment(
        [p1, p2],
        Stroke::new(
            1.6_f32,
            Color32::from_rgba_unmultiplied(120, 240, 255, (210.0 * fade) as u8),
        ),
    );
    painter.circle_filled(
        p2,
        6.0 * (1.0 - anim_t * 0.5),
        Color32::from_rgba_unmultiplied(255, 235, 140, (220.0 * fade) as u8),
    );
}

fn draw_shield_arc_flash(
    painter: &egui::Painter,
    center: Pos2,
    cell_size: f32,
    facing: TacticalFacing,
    arc: ShieldArc,
    anim_t: f32,
) {
    let base_angle = match facing {
        TacticalFacing::East => 0.0_f32,
        TacticalFacing::South => std::f32::consts::FRAC_PI_2,
        TacticalFacing::West => std::f32::consts::PI,
        TacticalFacing::North => -std::f32::consts::FRAC_PI_2,
    };
    let arc_offset = match arc {
        ShieldArc::Front => 0.0,
        ShieldArc::Starboard => std::f32::consts::FRAC_PI_2,
        ShieldArc::Rear => std::f32::consts::PI,
        ShieldArc::Port => -std::f32::consts::FRAC_PI_2,
    };
    let mid_angle = base_angle + arc_offset;
    let r = cell_size * (0.42 + anim_t * 0.14);
    let alpha = ((1.0 - anim_t * 0.75).clamp(0.15, 1.0) * 235.0) as u8;
    let segs = 10_usize;
    let span = std::f32::consts::FRAC_PI_2 * 1.15;
    let mut pts = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let a = mid_angle - span * 0.5 + (i as f32 / segs as f32) * span;
        pts.push(Pos2::new(center.x + a.cos() * r, center.y + a.sin() * r));
    }
    for pair in pts.windows(2) {
        painter.line_segment(
            [pair[0], pair[1]],
            Stroke::new(5.5_f32, Color32::from_rgba_unmultiplied(70, 195, 255, alpha / 3)),
        );
        painter.line_segment(
            [pair[0], pair[1]],
            Stroke::new(2.4_f32, Color32::from_rgba_unmultiplied(150, 240, 255, alpha)),
        );
    }
}

fn draw_hull_hit_sparks(
    painter: &egui::Painter,
    center: Pos2,
    cell_size: f32,
    s_idx: usize,
    anim_t: f32,
) {
    let fade = (1.0 - anim_t * 0.8).clamp(0.15, 1.0);
    // Feuerball am Einschlagpunkt
    let r = cell_size * (0.14 + anim_t * 0.12);
    painter.circle_filled(
        center,
        r,
        Color32::from_rgba_unmultiplied(255, 105, 30, (190.0 * fade) as u8),
    );
    painter.circle_filled(
        center,
        r * 0.5,
        Color32::from_rgba_unmultiplied(255, 240, 155, (235.0 * fade) as u8),
    );
    // Funken
    let spread = cell_size * (0.18 + anim_t * 0.34);
    for k in 0..7 {
        let ang = (k as f32 / 7.0) * std::f32::consts::TAU + s_idx as f32 * 0.9;
        let sp = Pos2::new(center.x + ang.cos() * spread, center.y + ang.sin() * spread);
        let col = if k % 2 == 0 {
            Color32::from_rgba_unmultiplied(255, 230, 105, (240.0 * fade) as u8)
        } else {
            Color32::from_rgba_unmultiplied(255, 125, 45, (220.0 * fade) as u8)
        };
        painter.rect_filled(Rect::from_center_size(sp, Vec2::splat(3.2)), 0.0, col);
    }
}

fn draw_explosion_vfx(
    painter: &egui::Painter,
    center: Pos2,
    cell_size: f32,
    s_idx: usize,
    anim_t: f32,
) {
    let fade = (1.0 - anim_t * 0.85).clamp(0.1, 1.0);

    // 1. Expandierende Schockwelle
    let shock_r = cell_size * (0.25 + anim_t * 0.95);
    painter.circle_stroke(
        center,
        shock_r,
        Stroke::new(
            3.0 * fade,
            Color32::from_rgba_unmultiplied(255, 210, 125, (225.0 * fade) as u8),
        ),
    );

    // 2. Mehrstufiger Feuerball (Rauch -> Rot -> Orange -> Weiß-Gelb)
    let core_r = cell_size * (0.48 * (1.0 - anim_t * 0.45) + 0.14);
    painter.circle_filled(
        center,
        core_r * 1.25,
        Color32::from_rgba_unmultiplied(180, 45, 20, (145.0 * fade) as u8),
    );
    painter.circle_filled(
        center,
        core_r * 0.9,
        Color32::from_rgba_unmultiplied(255, 125, 30, (215.0 * fade) as u8),
    );
    painter.circle_filled(
        center,
        core_r * 0.5,
        Color32::from_rgba_unmultiplied(255, 248, 180, (250.0 * fade) as u8),
    );

    // 3. 14 wegfliegende Pixel-Trümmer & heiße Funken
    for k in 0..14 {
        let ang = (k as f32 / 14.0) * std::f32::consts::TAU + s_idx as f32 * 0.53;
        let speed_mul = 0.65 + ((k * 37) % 10) as f32 * 0.08;
        let dist = cell_size * (0.16 + anim_t * 0.78 * speed_mul);
        let sp = Pos2::new(center.x + ang.cos() * dist, center.y + ang.sin() * dist);
        let (sz, col) = match k % 3 {
            0 => (
                4.8 * fade + 1.5,
                Color32::from_rgba_unmultiplied(255, 235, 110, (245.0 * fade) as u8),
            ),
            1 => (
                4.0 * fade + 1.5,
                Color32::from_rgba_unmultiplied(255, 110, 35, (230.0 * fade) as u8),
            ),
            _ => (
                3.6,
                Color32::from_rgba_unmultiplied(140, 150, 168, (210.0 * fade) as u8),
            ),
        };
        painter.rect_filled(Rect::from_center_size(sp, Vec2::splat(sz)), 0.0, col);
    }
}
