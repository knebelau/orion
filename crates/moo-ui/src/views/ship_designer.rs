use egui::{Color32, ProgressBar, RichText, ScrollArea, Vec2};
use moo_core::{GameCommand, GameEngine, HullId, WeaponId};

use crate::{i18n::I18n, responsive::UiLayout, sprites::SpriteAtlas};

/// UI-lokaler Entwurfszustand für das Schiffsdesigner-Fenster.
#[derive(Debug, Clone)]
pub struct ShipDesignerState {
    pub name: String,
    pub selected_hull: HullId,
    pub weapons: Vec<WeaponId>,
}

impl Default for ShipDesignerState {
    fn default() -> Self {
        Self {
            name: "Korvette Mk I".to_string(),
            selected_hull: HullId("scout_hull".to_string()),
            weapons: vec![WeaponId("laser_cannon".to_string())],
        }
    }
}

/// Zeichnet das Schiffsdesigner-Fenster (Rumpfwahl, Waffenbestückung, Werte-Vorschau).
/// Enthält keine Spiellogik – Validierung & Berechnung kommen vollständig aus `GameEngine`.
pub fn draw_ship_designer_window(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    designer: &mut ShipDesignerState,
    open: &mut bool,
) -> Option<GameCommand> {
    if !*open {
        return None;
    }

    let mut command = None;
    let size = UiLayout::from_ctx(ctx).modal_size(520.0, 520.0);

    egui::Window::new(i18n.t("designer.window_title"))
        .id(egui::Id::new("orion_ship_designer_window"))
        .open(open)
        .default_size(size)
        .max_size(size)
        .resizable(true)
        .show(ctx, |ui| {
            let db = engine.db();
            let unlocked_hulls = engine.unlocked_hulls();
            let unlocked_weapons = engine.unlocked_weapons();

            // Name des Designs + Pixelart-Vorschau
            ui.horizontal(|ui| {
                if let Some(tex) = sprites.ship(&designer.selected_hull, false) {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.add(egui::Image::new((tex.id(), Vec2::splat(64.0))));
                    });
                }
                ui.vertical(|ui| {
                    ui.label(i18n.t("designer.design_name"));
                    ui.text_edit_singleline(&mut designer.name);
                });
            });

            ui.add_space(6.0);
            ui.label(RichText::new(i18n.t("designer.select_hull")).strong());
            ui.horizontal_wrapped(|ui| {
                for hull in &db.hulls {
                    let is_unlocked = unlocked_hulls.iter().any(|h| h.id == hull.id);
                    let is_selected = designer.selected_hull == hull.id;
                    ui.add_enabled_ui(is_unlocked, |ui| {
                        let label = i18n.tf(
                            "designer.hull_option",
                            &[
                                ("name", &hull.name),
                                ("hp", &hull.hit_points.to_string()),
                                ("space", &hull.space.to_string()),
                                ("power", &hull.power.to_string()),
                            ],
                        );
                        let resp = ui.selectable_label(is_selected, label);
                        if resp.clicked() {
                            designer.selected_hull = hull.id.clone();
                        }
                        if !is_unlocked {
                            if let Some(req) = &hull.required_tech {
                                let tech_name = db
                                    .tech(req)
                                    .map_or_else(|| req.as_str().to_string(), |t| t.name.clone());
                                resp.on_disabled_hover_text(i18n.tf(
                                    "designer.requires_tech",
                                    &[("tech", &tech_name)],
                                ));
                            }
                        }
                    });
                }
            });

            ui.add_space(8.0);
            ui.label(RichText::new(i18n.t("designer.equip_weapons")).strong());
            for weapon in &db.weapons {
                let is_unlocked = unlocked_weapons.iter().any(|w| w.id == weapon.id);
                let count = designer
                    .weapons
                    .iter()
                    .filter(|w| *w == &weapon.id)
                    .count();

                ui.horizontal(|ui| {
                    ui.add_enabled_ui(is_unlocked, |ui| {
                        ui.label(RichText::new(&weapon.name).strong());
                        ui.weak(i18n.tf(
                            "designer.weapon_stats",
                            &[
                                ("atk", &weapon.damage.to_string()),
                                ("space", &weapon.space.to_string()),
                                ("power", &weapon.power.to_string()),
                                ("cost", &weapon.cost.to_string()),
                            ],
                        ));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_enabled_ui(is_unlocked, |ui| {
                            if ui.small_button("+").clicked() {
                                designer.weapons.push(weapon.id.clone());
                            }
                        });
                        ui.label(format!("{count}x"));
                        ui.add_enabled_ui(count > 0, |ui| {
                            if ui.small_button("−").clicked() {
                                if let Some(pos) =
                                    designer.weapons.iter().rposition(|w| w == &weapon.id)
                                {
                                    designer.weapons.remove(pos);
                                }
                            }
                        });
                    });
                });
            }

            ui.add_space(8.0);
            ui.separator();

            // Live-Vorschau aus moo-core
            if let Some(preview) =
                engine.preview_ship_design(&designer.name, &designer.selected_hull, &designer.weapons)
            {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.label(RichText::new(i18n.t("designer.preview_heading")).strong());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(i18n.tf("designer.stat.hp", &[("val", &preview.max_hp.to_string())]));
                        ui.separator();
                        ui.label(i18n.tf(
                            "designer.stat.attack",
                            &[("val", &preview.attack.to_string())],
                        ));
                        ui.separator();
                        let speed_str = format!("{:.0}", preview.speed);
                        ui.label(i18n.tf("designer.stat.speed", &[("val", &speed_str)]));
                        ui.separator();
                        ui.colored_label(
                            Color32::from_rgb(255, 215, 100),
                            i18n.tf("designer.stat.cost", &[("val", &preview.cost.to_string())]),
                        );
                    });

                    let space_ratio = if preview.space_max > 0 {
                        (preview.space_used as f32 / preview.space_max as f32).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let space_bar = ProgressBar::new(space_ratio)
                        .desired_height(13.0)
                        .text(i18n.tf(
                            "designer.bar.space",
                            &[
                                ("used", &preview.space_used.to_string()),
                                ("max", &preview.space_max.to_string()),
                            ],
                        ));
                    ui.add(if preview.space_used > preview.space_max {
                        space_bar.fill(Color32::from_rgb(210, 65, 65))
                    } else {
                        space_bar
                    });

                    let power_ratio = if preview.power_max > 0 {
                        (preview.power_used as f32 / preview.power_max as f32).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    let power_bar = ProgressBar::new(power_ratio)
                        .desired_height(13.0)
                        .text(i18n.tf(
                            "designer.bar.power",
                            &[
                                ("used", &preview.power_used.to_string()),
                                ("max", &preview.power_max.to_string()),
                            ],
                        ));
                    ui.add(if preview.power_used > preview.power_max {
                        power_bar.fill(Color32::from_rgb(210, 65, 65))
                    } else {
                        power_bar
                    });

                    if let Some(err) = &preview.validation_error {
                        ui.colored_label(Color32::from_rgb(255, 115, 115), err);
                    }

                    ui.add_space(4.0);
                    let can_save = preview.validation_error.is_none();
                    if ui
                        .add_enabled(
                            can_save,
                            egui::Button::new(RichText::new(i18n.t("designer.save_button")).strong()),
                        )
                        .clicked()
                    {
                        command = Some(GameCommand::SaveShipDesign {
                            name: designer.name.clone(),
                            hull_id: designer.selected_hull.clone(),
                            weapons: designer.weapons.clone(),
                        });
                    }
                });
            }

            ui.add_space(8.0);
            ui.separator();
            ui.label(RichText::new(i18n.t("designer.saved_designs")).strong());
            ScrollArea::vertical().max_height(140.0).show(ui, |ui| {
                for design in &engine.state().ship_designs {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&design.name).strong());
                        ui.weak(i18n.tf(
                            "designer.saved_stats",
                            &[
                                ("hp", &design.max_hp.to_string()),
                                ("atk", &design.attack.to_string()),
                                ("cost", &design.cost.to_string()),
                            ],
                        ));
                        if design.can_colonize {
                            ui.colored_label(
                                Color32::from_rgb(120, 225, 150),
                                i18n.t("designer.colony_tag"),
                            );
                        }
                    });
                }
            });
        });

    command
}
