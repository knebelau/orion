use egui::{Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use moo_core::{
    BuildingId, GameCommand, GameEngine, TacticalBattle, STAR_BASE_BUILDING_ID, TACTICAL_GRID_H,
    TACTICAL_GRID_W,
};

use crate::{i18n::I18n, responsive::UiLayout, sprites::SpriteAtlas};

/// UI-lokaler Auswahl- und VFX-Zustand für die 2D-Taktik-Kampfarena (M44/M120).
#[derive(Debug)]
pub struct TacticalUiState {
    pub selected_unit_id: Option<u32>,
    pub last_seen_round: u32,
    pub last_seen_shots: usize,
    pub vfx_start_time: f64,
    /// Ein-/ausblendbares 2D-Raster (M120).
    pub show_grid: bool,
    /// Animationsgeschwindigkeit: 0 = 1x, 1 = 2x, 2 = Sofort (M120).
    pub anim_speed: u8,
}

impl Default for TacticalUiState {
    fn default() -> Self {
        Self {
            selected_unit_id: None,
            last_seen_round: 0,
            last_seen_shots: 0,
            vfx_start_time: 0.0,
            show_grid: true,
            anim_speed: 0,
        }
    }
}

/// Zeichnet das interaktive 2D-Taktikkampf-Modal, solange `state.active_tactical_combat` aktiv ist.
pub fn draw_tactical_combat_modal(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    ui_state: &mut TacticalUiState,
) -> Option<GameCommand> {
    let battle = engine.state().active_tactical_combat.as_ref()?;
    let mut command = None;

    // Sicherstellen, dass ausgewählte Einheit noch aktiv ist (sonst erste eigene Einheit wählen).
    let selected_valid = ui_state.selected_unit_id.is_some_and(|id| {
        battle
            .units
            .iter()
            .any(|u| u.unit_id == id && u.is_attacker && u.is_active())
    });
    if !selected_valid {
        ui_state.selected_unit_id = battle
            .units
            .iter()
            .find(|u| u.is_attacker && u.is_active())
            .map(|u| u.unit_id);
    }

    let size = UiLayout::from_ctx(ctx).modal_size(760.0, 580.0);
    let title = i18n.tf("tactical.window_title", &[("system", &battle.system_name)]);

    egui::Window::new(title)
        .id(egui::Id::new("orion_tactical_combat_window"))
        .collapsible(false)
        .resizable(true)
        .default_size(size)
        .max_size(size)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(
                    Color32::from_rgb(130, 210, 255),
                    RichText::new(i18n.tf("tactical.round", &[("round", &battle.round.to_string())]))
                        .strong(),
                );
                ui.separator();
                ui.label(format!("{} vs. {}", battle.attacker_name, battle.defender_name));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .selectable_label(ui_state.show_grid, i18n.t("tactical.grid_toggle"))
                        .clicked()
                    {
                        ui_state.show_grid = !ui_state.show_grid;
                    }
                    ui.separator();
                    for (spd, key) in [
                        (2_u8, "tactical.speed.instant"),
                        (1_u8, "tactical.speed.2x"),
                        (0_u8, "tactical.speed.1x"),
                    ] {
                        if ui
                            .selectable_label(ui_state.anim_speed == spd, i18n.t(key))
                            .clicked()
                        {
                            ui_state.anim_speed = spd;
                        }
                    }
                });
            });
            ui.small(i18n.t("tactical.instructions"));

            // M97: Zugreihenfolge-Leiste (Initiative) am oberen Rand
            let mut order: Vec<_> = battle.units.iter().filter(|u| u.is_active()).collect();
            order.sort_by_key(|a| std::cmp::Reverse(a.initiative));
            ui.horizontal_wrapped(|ui| {
                ui.weak(i18n.t("tactical.initiative_bar"));
                for u in order.iter().take(6) {
                    let col = if u.is_attacker {
                        Color32::from_rgb(110, 215, 255)
                    } else {
                        Color32::from_rgb(255, 130, 120)
                    };
                    ui.colored_label(
                        col,
                        format!("{}({})", i18n.display_ship_name(&u.name), u.initiative),
                    );
                }
            });

            if let Some(sel_id) = ui_state.selected_unit_id {
                if let Some(u) = battle.units.iter().find(|u| u.unit_id == sel_id) {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(i18n.tf(
                                "tactical.selected_unit",
                                &[
                                    ("name", &i18n.display_ship_name(&u.name)),
                                    ("hp", &u.current_hp.to_string()),
                                    ("max_hp", &u.max_hp.to_string()),
                                    ("sh", &u.current_shields.to_string()),
                                    ("max_sh", &u.max_shields.to_string()),
                                    ("mp", &u.move_points.to_string()),
                                    ("atk", &u.attack.to_string()),
                                ],
                            ))
                            .color(Color32::from_rgb(150, 235, 175)),
                        );
                        let q = u.shield_quadrants;
                        ui.small(format!(
                            "[F:{} P:{} S:{} R:{}]",
                            q.front, q.port, q.starboard, q.rear
                        ));
                        if u.is_attacker && u.is_active() {
                            for (lbl, f) in [
                                ("←", moo_core::TacticalFacing::West),
                                ("↑", moo_core::TacticalFacing::North),
                                ("↓", moo_core::TacticalFacing::South),
                                ("→", moo_core::TacticalFacing::East),
                            ] {
                                if ui.selectable_label(u.facing == f, lbl).clicked() {
                                    command = Some(GameCommand::TacticalRotate {
                                        unit_id: u.unit_id,
                                        facing: f,
                                    });
                                }
                            }
                            // M98: Aktive Spezialsystem-Buttons mit Cooldown
                            let cd = u.ability_cooldown;
                            let first_enemy = battle
                                .units
                                .iter()
                                .find(|e| !e.is_attacker && e.is_active())
                                .map(|e| e.unit_id);
                            ui.separator();
                            for (key, ability, needs_target) in [
                                ("tactical.ability.missile", moo_core::TacticalAbility::LaunchMissile, true),
                                ("tactical.ability.emp", moo_core::TacticalAbility::EmpPulse, true),
                                ("tactical.ability.overcharge", moo_core::TacticalAbility::ShieldOvercharge, false),
                                ("tactical.ability.repair", moo_core::TacticalAbility::RepairDrones, false),
                                ("tactical.ability.focus_fire", moo_core::TacticalAbility::AdmiralFocusFire, false),
                            ] {
                                let label = if cd > 0 {
                                    format!("{} ({cd})", i18n.t(key))
                                } else {
                                    i18n.t(key).to_string()
                                };
                                let enabled = cd == 0 && (!needs_target || first_enemy.is_some());
                                if ui
                                    .add_enabled(enabled, egui::Button::new(label).small())
                                    .clicked()
                                {
                                    command = Some(GameCommand::TacticalUseAbility {
                                        unit_id: u.unit_id,
                                        ability,
                                        target_unit_id: if needs_target { first_enemy } else { None },
                                        target_pos: None,
                                    });
                                }
                            }
                        }
                    });
                }
            }

            ui.add_space(6.0);

            // 2D-Arena Canvas
            let avail_w = ui.available_width().clamp(300.0, 720.0);
            let cell_size = (avail_w / TACTICAL_GRID_W as f32).clamp(24.0, 56.0);
            let canvas_size = Vec2::new(
                cell_size * TACTICAL_GRID_W as f32,
                cell_size * TACTICAL_GRID_H as f32,
            );
            let (rect, response) = ui.allocate_exact_size(canvas_size, Sense::click());
            let painter = ui.painter_at(rect);

            // Weltraum-Hintergrund + feines Sternenfeld (M44)
            painter.rect_filled(rect, 4.0, Color32::from_rgb(8, 12, 24));
            // M97: Asteroidenfelder (Deckung & Hindernis)
            for &(ax, ay) in &battle.asteroids {
                let cx = rect.min.x + (ax as f32 + 0.5) * cell_size;
                let cy = rect.min.y + (ay as f32 + 0.5) * cell_size;
                let r = cell_size * 0.34;
                painter.circle_filled(Pos2::new(cx, cy), r, Color32::from_rgb(98, 92, 86));
                painter.circle_stroke(
                    Pos2::new(cx, cy),
                    r,
                    Stroke::new(1.5_f32, Color32::from_rgb(155, 145, 132)),
                );
            }
            // M98: Fliegende Raketen-Salven im Taktikfeld
            for proj in &battle.projectiles {
                let px = rect.min.x + (proj.x as f32 + 0.5) * cell_size;
                let py = rect.min.y + (proj.y as f32 + 0.5) * cell_size;
                painter.circle_filled(Pos2::new(px, py), 5.0_f32, Color32::from_rgb(255, 175, 55));
                painter.circle_stroke(
                    Pos2::new(px, py),
                    8.0_f32,
                    Stroke::new(1.2_f32, Color32::from_rgb(255, 225, 125)),
                );
            }
            for si in 0..36_u32 {
                let h = si.wrapping_mul(2_654_435_761);
                let sx = rect.min.x + ((h & 0xFFFF) as f32 / 65535.0) * rect.width();
                let sy = rect.min.y + (((h >> 16) & 0xFFFF) as f32 / 65535.0) * rect.height();
                painter.circle_filled(
                    Pos2::new(sx, sy),
                    1.0_f32,
                    Color32::from_rgba_unmultiplied(185, 205, 240, 85),
                );
            }

            let now_sec = ctx.input(|i| i.time);
            if battle.round != ui_state.last_seen_round
                || battle.last_shots.len() != ui_state.last_seen_shots
            {
                ui_state.last_seen_round = battle.round;
                ui_state.last_seen_shots = battle.last_shots.len();
                ui_state.vfx_start_time = now_sec;
            }
            let vfx_duration = match ui_state.anim_speed {
                1 => 0.32_f32,
                2 => 0.0_f32,
                _ => 0.65_f32,
            };
            let vfx_elapsed = (now_sec - ui_state.vfx_start_time).max(0.0) as f32;
            let vfx_active =
                !battle.last_shots.is_empty() && vfx_duration > 0.0 && vfx_elapsed < vfx_duration;
            if vfx_active {
                ctx.request_repaint();
            }

            let selected_unit = ui_state
                .selected_unit_id
                .and_then(|id| battle.units.iter().find(|u| u.unit_id == id && u.is_active()));

            // Gitter + Bewegungs-/Reichweiten-Markierungen
            for gx in 0..TACTICAL_GRID_W {
                for gy in 0..TACTICAL_GRID_H {
                    let cell_min = Pos2::new(
                        rect.min.x + gx as f32 * cell_size,
                        rect.min.y + gy as f32 * cell_size,
                    );
                    let cell_rect = Rect::from_min_size(cell_min, Vec2::splat(cell_size));

                    if let Some(sel) = selected_unit {
                        let manhattan = TacticalBattle::manhattan(sel.x, sel.y, gx, gy);
                        if manhattan > 0
                            && manhattan <= sel.move_points
                            && !battle.is_occupied(gx, gy)
                        {
                            painter.rect_filled(
                                cell_rect.shrink(1.0),
                                2.0,
                                Color32::from_rgba_unmultiplied(60, 140, 240, 48),
                            );
                        }
                    }

                    if ui_state.show_grid {
                        painter.rect_stroke(
                            cell_rect,
                            0.0,
                            Stroke::new(0.6_f32, Color32::from_rgb(30, 42, 72)),
                            egui::StrokeKind::Inside,
                        );
                    }
                }
            }

            // M120: Interaktive Hover-Vorschau (Bewegungsroute um Asteroiden oder Trefferchance/Schaden)
            let mut hover_hint: Option<String> = None;
            if let (Some(hover_pos), Some(sel)) = (response.hover_pos(), selected_unit) {
                let hgx = ((hover_pos.x - rect.min.x) / cell_size).floor() as i32;
                let hgy = ((hover_pos.y - rect.min.y) / cell_size).floor() as i32;
                if (0..TACTICAL_GRID_W).contains(&hgx) && (0..TACTICAL_GRID_H).contains(&hgy) {
                    if let Some(enemy) = battle
                        .units
                        .iter()
                        .find(|u| u.is_active() && !u.is_attacker && u.x == hgx && u.y == hgy)
                    {
                        if let Some((dist, hit_pct, dmg)) =
                            battle.preview_fire(sel.unit_id, enemy.unit_id)
                        {
                            let p_from = Pos2::new(
                                rect.min.x + (sel.x as f32 + 0.5) * cell_size,
                                rect.min.y + (sel.y as f32 + 0.5) * cell_size,
                            );
                            let p_to = Pos2::new(
                                rect.min.x + (enemy.x as f32 + 0.5) * cell_size,
                                rect.min.y + (enemy.y as f32 + 0.5) * cell_size,
                            );
                            painter.line_segment(
                                [p_from, p_to],
                                Stroke::new(1.5_f32, Color32::from_rgba_unmultiplied(255, 110, 95, 185)),
                            );
                            hover_hint = Some(i18n.tf(
                                "tactical.hover_fire",
                                &[
                                    ("dist", &dist.to_string()),
                                    ("hit", &hit_pct.to_string()),
                                    ("dmg", &dmg.to_string()),
                                ],
                            ));
                        }
                    } else if let Some(path) =
                        battle.find_path(sel.x, sel.y, hgx, hgy, sel.move_points)
                    {
                        let mut prev = Pos2::new(
                            rect.min.x + (sel.x as f32 + 0.5) * cell_size,
                            rect.min.y + (sel.y as f32 + 0.5) * cell_size,
                        );
                        for &(px, py) in &path {
                            let next = Pos2::new(
                                rect.min.x + (px as f32 + 0.5) * cell_size,
                                rect.min.y + (py as f32 + 0.5) * cell_size,
                            );
                            painter.line_segment(
                                [prev, next],
                                Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(105, 220, 255, 195)),
                            );
                            painter.circle_filled(
                                next,
                                3.0_f32,
                                Color32::from_rgba_unmultiplied(150, 235, 255, 220),
                            );
                            prev = next;
                        }
                        let steps = path.len() as i32;
                        let rem = (sel.move_points - steps).max(0);
                        hover_hint = Some(i18n.tf(
                            "tactical.hover_move",
                            &[("steps", &steps.to_string()), ("rem", &rem.to_string())],
                        ));
                    }
                }
            }

            // Animierte Schuss-Effekte (Laser-Glow, Projektil, Schild-Flash & Pixel-Explosion, M44)
            let anim_t = (vfx_elapsed / 0.55).clamp(0.0, 1.0);
            for (s_idx, shot) in battle.last_shots.iter().enumerate() {
                let p1 = Pos2::new(
                    rect.min.x + (shot.from_x as f32 + 0.5) * cell_size,
                    rect.min.y + (shot.from_y as f32 + 0.5) * cell_size,
                );
                let p2 = Pos2::new(
                    rect.min.x + (shot.to_x as f32 + 0.5) * cell_size,
                    rect.min.y + (shot.to_y as f32 + 0.5) * cell_size,
                );
                let base_col = if shot.is_attacker {
                    Color32::from_rgb(90, 245, 160)
                } else {
                    Color32::from_rgb(255, 95, 95)
                };
                let alpha = if shot.hit { 220 } else { 95 };
                let glow_col = Color32::from_rgba_unmultiplied(
                    base_col.r(),
                    base_col.g(),
                    base_col.b(),
                    alpha / 3,
                );
                let beam_col = Color32::from_rgba_unmultiplied(
                    base_col.r(),
                    base_col.g(),
                    base_col.b(),
                    alpha,
                );

                // Äußerer Beam-Glow + heller Kern
                painter.line_segment([p1, p2], Stroke::new(5.0_f32, glow_col));
                painter.line_segment([p1, p2], Stroke::new(2.0_f32, beam_col));

                // Fliegendes Projektil entlang p1 -> p2
                if vfx_active {
                    let bolt = Pos2::new(
                        p1.x + (p2.x - p1.x) * anim_t,
                        p1.y + (p2.y - p1.y) * anim_t,
                    );
                    painter.circle_filled(bolt, 3.6_f32, Color32::WHITE);
                    painter.circle_filled(bolt, 2.2_f32, base_col);
                }

                // Treffer-Funken, Schild-Aufleuchten & Pixel-Explosion am Ziel
                if shot.hit {
                    let target_unit = battle
                        .units
                        .iter()
                        .find(|u| u.x == shot.to_x && u.y == shot.to_y);
                    let had_shields = target_unit.is_some_and(|u| u.max_shields > 0);
                    let destroyed = target_unit.is_some_and(|u| !u.is_active());

                    if had_shields {
                        let sh_r = cell_size * (0.34 + 0.14 * anim_t);
                        painter.circle_stroke(
                            p2,
                            sh_r,
                            Stroke::new(
                                2.4_f32,
                                Color32::from_rgba_unmultiplied(95, 215, 255, 195),
                            ),
                        );
                    }

                    // Pixel-Funken / Explosionspartikel
                    let spark_count = if destroyed { 8 } else { 5 };
                    let spark_spread = cell_size * (if destroyed { 0.42 } else { 0.26 }) * (0.4 + anim_t * 0.6);
                    for k in 0..spark_count {
                        let angle = (k as f32 / spark_count as f32) * std::f32::consts::TAU
                            + s_idx as f32 * 0.7;
                        let sp = Pos2::new(
                            p2.x + angle.cos() * spark_spread,
                            p2.y + angle.sin() * spark_spread,
                        );
                        let spark_col = if k % 2 == 0 {
                            Color32::from_rgb(255, 225, 95)
                        } else {
                            Color32::from_rgb(255, 130, 55)
                        };
                        painter.rect_filled(
                            Rect::from_center_size(sp, Vec2::splat(if destroyed { 5.0 } else { 3.5 })),
                            0.0,
                            spark_col,
                        );
                    }
                    // M120: Aufsteigende Schadenszahl über dem Ziel
                    if vfx_active {
                        let rise = anim_t * 18.0;
                        let txt = if shot.damage > 0 {
                            format!("-{}", shot.damage)
                        } else {
                            "0".to_string()
                        };
                        painter.text(
                            Pos2::new(p2.x, p2.y - 10.0 - rise),
                            egui::Align2::CENTER_BOTTOM,
                            txt,
                            egui::FontId::proportional(13.0),
                            Color32::from_rgb(255, 235, 110),
                        );
                    }
                } else if vfx_active {
                    let rise = anim_t * 14.0;
                    painter.text(
                        Pos2::new(p2.x, p2.y - 8.0 - rise),
                        egui::Align2::CENTER_BOTTOM,
                        "MISS",
                        egui::FontId::proportional(11.0),
                        Color32::from_rgb(175, 185, 205),
                    );
                }
            }

            // Einheiten zeichnen (Sprites, Auswahlrahmen, HP-/Schildbalken)
            for unit in battle.units.iter().filter(|u| u.is_active()) {
                let cell_min = Pos2::new(
                    rect.min.x + unit.x as f32 * cell_size,
                    rect.min.y + unit.y as f32 * cell_size,
                );
                let cell_rect = Rect::from_min_size(cell_min, Vec2::splat(cell_size));

                // Rahmen für ausgewählte Einheit oder erreichbares feindliches Ziel
                if ui_state.selected_unit_id == Some(unit.unit_id) {
                    painter.rect_stroke(
                        cell_rect.shrink(1.5),
                        3.0,
                        Stroke::new(2.0_f32, Color32::from_rgb(100, 240, 160)),
                        egui::StrokeKind::Inside,
                    );
                } else if !unit.is_attacker {
                    if let Some(sel) = selected_unit {
                        let dist = TacticalBattle::chebyshev(sel.x, sel.y, unit.x, unit.y);
                        if !sel.has_fired && sel.attack > 0 && dist <= sel.weapon_range {
                            painter.rect_stroke(
                                cell_rect.shrink(1.5),
                                3.0,
                                Stroke::new(2.0_f32, Color32::from_rgb(255, 90, 90)),
                                egui::StrokeKind::Inside,
                            );
                        }
                    }
                }

                // Sprite oder Sternenbasis-Pixelart-Sprite (M44)
                let sprite_rect = cell_rect.shrink(cell_size * 0.14);
                let sb_id = BuildingId(STAR_BASE_BUILDING_ID.to_string());
                if unit.is_starbase {
                    if let Some(tex) = sprites.building(&sb_id) {
                        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                        painter.image(tex.id(), sprite_rect, uv, Color32::WHITE);
                    } else {
                        let c = cell_rect.center();
                        let r = cell_size * 0.32;
                        let pts = vec![
                            Pos2::new(c.x, c.y - r),
                            Pos2::new(c.x + r, c.y),
                            Pos2::new(c.x, c.y + r),
                            Pos2::new(c.x - r, c.y),
                        ];
                        painter.add(egui::Shape::convex_polygon(
                            pts,
                            Color32::from_rgb(235, 175, 65),
                            Stroke::new(1.5_f32, Color32::WHITE),
                        ));
                    }
                } else if let Some(tex) = sprites.ship(&unit.hull_id, !unit.is_attacker) {
                    let uv = if unit.is_attacker {
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))
                    } else {
                        Rect::from_min_max(Pos2::new(1.0, 0.0), Pos2::new(0.0, 1.0))
                    };
                    painter.image(tex.id(), sprite_rect.expand(4.0), uv, Color32::WHITE);
                } else {
                    let col = if unit.is_attacker {
                        Color32::from_rgb(90, 210, 255)
                    } else {
                        Color32::from_rgb(255, 100, 100)
                    };
                    painter.circle_filled(cell_rect.center(), cell_size * 0.28, col);
                }

                // HP-Balken (unten) & Schild-Balken (darüber)
                let bar_w = cell_size - 6.0;
                let hp_ratio = (unit.current_hp as f32 / unit.max_hp.max(1) as f32).clamp(0.0, 1.0);
                let hp_bg = Rect::from_min_size(
                    Pos2::new(cell_min.x + 3.0, cell_rect.max.y - 6.0),
                    Vec2::new(bar_w, 4.0),
                );
                let hp_fg = Rect::from_min_size(hp_bg.min, Vec2::new(bar_w * hp_ratio, 4.0));
                painter.rect_filled(hp_bg, 1.0, Color32::from_rgb(45, 20, 20));
                painter.rect_filled(
                    hp_fg,
                    1.0,
                    if unit.is_attacker {
                        Color32::from_rgb(80, 225, 120)
                    } else {
                        Color32::from_rgb(235, 85, 85)
                    },
                );

                if unit.max_shields > 0 {
                    let sh_ratio =
                        (unit.current_shields as f32 / unit.max_shields as f32).clamp(0.0, 1.0);
                    let sh_bg = Rect::from_min_size(
                        Pos2::new(cell_min.x + 3.0, cell_rect.max.y - 11.0),
                        Vec2::new(bar_w, 3.0),
                    );
                    let sh_fg = Rect::from_min_size(sh_bg.min, Vec2::new(bar_w * sh_ratio, 3.0));
                    painter.rect_filled(sh_bg, 1.0, Color32::from_rgb(20, 35, 65));
                    painter.rect_filled(sh_fg, 1.0, Color32::from_rgb(90, 195, 255));
                }
            }

            // Klick-Interaktion auf dem 2D-Gitter
            if response.clicked() {
                if let Some(pos) = response.interact_pointer_pos() {
                    let gx = ((pos.x - rect.min.x) / cell_size).floor() as i32;
                    let gy = ((pos.y - rect.min.y) / cell_size).floor() as i32;
                    if (0..TACTICAL_GRID_W).contains(&gx) && (0..TACTICAL_GRID_H).contains(&gy) {
                        if let Some(clicked_unit) = battle
                            .units
                            .iter()
                            .find(|u| u.is_active() && u.x == gx && u.y == gy)
                        {
                            if clicked_unit.is_attacker {
                                ui_state.selected_unit_id = Some(clicked_unit.unit_id);
                            } else if let Some(att_id) = ui_state.selected_unit_id {
                                command = Some(GameCommand::TacticalFire {
                                    attacker_unit_id: att_id,
                                    target_unit_id: clicked_unit.unit_id,
                                });
                            }
                        } else if let Some(att_id) = ui_state.selected_unit_id {
                            command = Some(GameCommand::TacticalMove {
                                unit_id: att_id,
                                target_x: gx,
                                target_y: gy,
                            });
                        }
                    }
                }
            }

            if let Some(hint) = hover_hint {
                ui.add_space(2.0);
                ui.colored_label(Color32::from_rgb(145, 225, 255), RichText::new(hint).small());
            }

            // M120: MoO2-HUD am unteren Rand (Links: 4-Quadranten-Schildgrafik | Rechts: Befehle)
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                if let Some(sel) = selected_unit {
                    let (q_rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::empty());
                    let qp = ui.painter_at(q_rect);
                    let qc = q_rect.center();
                    let q = sel.shield_quadrants;
                    let quad_col = |val: u32| {
                        if val > 0 {
                            Color32::from_rgb(95, 215, 255)
                        } else {
                            Color32::from_rgb(95, 55, 65)
                        }
                    };
                    qp.line_segment(
                        [Pos2::new(qc.x + 14.0, qc.y - 11.0), Pos2::new(qc.x + 14.0, qc.y + 11.0)],
                        Stroke::new(3.0_f32, quad_col(q.front)),
                    );
                    qp.line_segment(
                        [Pos2::new(qc.x - 14.0, qc.y - 11.0), Pos2::new(qc.x - 14.0, qc.y + 11.0)],
                        Stroke::new(3.0_f32, quad_col(q.rear)),
                    );
                    qp.line_segment(
                        [Pos2::new(qc.x - 11.0, qc.y - 14.0), Pos2::new(qc.x + 11.0, qc.y - 14.0)],
                        Stroke::new(3.0_f32, quad_col(q.port)),
                    );
                    qp.line_segment(
                        [Pos2::new(qc.x - 11.0, qc.y + 14.0), Pos2::new(qc.x + 11.0, qc.y + 14.0)],
                        Stroke::new(3.0_f32, quad_col(q.starboard)),
                    );
                    qp.circle_filled(qc, 6.0_f32, Color32::from_rgb(120, 225, 160));
                }
                if let Some(sel_id) = ui_state.selected_unit_id {
                    if ui.button(i18n.t("tactical.btn_retreat")).clicked() {
                        command = Some(GameCommand::TacticalRetreat { unit_id: sel_id });
                    }
                }
                if ui
                    .button(
                        RichText::new(i18n.t("tactical.btn_end_round"))
                            .strong()
                            .color(Color32::from_rgb(130, 215, 255)),
                    )
                    .clicked()
                {
                    command = Some(GameCommand::TacticalEndRound);
                }
                if ui.button(i18n.t("tactical.btn_auto_resolve")).clicked() {
                    command = Some(GameCommand::TacticalAutoResolve);
                }
            });
        });

    command
}
