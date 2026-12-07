use egui::{Color32, Pos2, Rect, RichText, Sense, Stroke, Vec2};
use moo_core::{
    GameCommand, GameEngine, TacticalBattle, TACTICAL_GRID_H, TACTICAL_GRID_W,
};

use crate::{i18n::I18n, responsive::UiLayout, sprites::SpriteAtlas};

/// UI-lokaler Auswahlzustand für die 2D-Taktik-Kampfarena.
#[derive(Debug, Default)]
pub struct TacticalUiState {
    pub selected_unit_id: Option<u32>,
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
            });
            ui.small(i18n.t("tactical.instructions"));

            if let Some(sel_id) = ui_state.selected_unit_id {
                if let Some(u) = battle.units.iter().find(|u| u.unit_id == sel_id) {
                    ui.label(
                        RichText::new(i18n.tf(
                            "tactical.selected_unit",
                            &[
                                ("name", &u.name),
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

            // Weltraum-Hintergrund
            painter.rect_filled(rect, 4.0, Color32::from_rgb(10, 14, 28));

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

                    painter.rect_stroke(
                        cell_rect,
                        0.0,
                        Stroke::new(0.6_f32, Color32::from_rgb(30, 42, 72)),
                        egui::StrokeKind::Inside,
                    );
                }
            }

            // Schuss-Linien (Laser / Raketen)
            for shot in &battle.last_shots {
                let p1 = Pos2::new(
                    rect.min.x + (shot.from_x as f32 + 0.5) * cell_size,
                    rect.min.y + (shot.from_y as f32 + 0.5) * cell_size,
                );
                let p2 = Pos2::new(
                    rect.min.x + (shot.to_x as f32 + 0.5) * cell_size,
                    rect.min.y + (shot.to_y as f32 + 0.5) * cell_size,
                );
                let color = if shot.is_attacker {
                    if shot.hit {
                        Color32::from_rgb(90, 240, 140)
                    } else {
                        Color32::from_rgba_unmultiplied(90, 240, 140, 90)
                    }
                } else if shot.hit {
                    Color32::from_rgb(255, 95, 95)
                } else {
                    Color32::from_rgba_unmultiplied(255, 95, 95, 90)
                };
                painter.line_segment([p1, p2], Stroke::new(2.2_f32, color));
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

                // Sprite oder Sternenbasis-Symbol
                let sprite_rect = cell_rect.shrink(cell_size * 0.16);
                if unit.is_starbase {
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
                } else if let Some(tex) = sprites.ship(&unit.hull_id, !unit.is_attacker) {
                    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                    painter.image(tex.id(), sprite_rect, uv, Color32::WHITE);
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

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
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
