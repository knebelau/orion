use egui::{Color32, ProgressBar, RichText, ScrollArea, Vec2};
use moo_core::{GameCommand, GameEngine, HullId, ShipSystemId, ShipSystemSlot, WeaponId};

use crate::{i18n::I18n, responsive::UiLayout, sprites::SpriteAtlas};

/// UI-lokaler Entwurfszustand für das Schiffsdesigner-Fenster.
#[derive(Debug, Clone)]
pub struct ShipDesignerState {
    pub name: String,
    pub selected_hull: HullId,
    pub weapons: Vec<WeaponId>,
    pub systems: Vec<ShipSystemId>,
}

impl Default for ShipDesignerState {
    fn default() -> Self {
        Self {
            name: "Korvette Mk I".to_string(),
            selected_hull: HullId("scout_hull".to_string()),
            weapons: vec![WeaponId("laser_cannon".to_string())],
            systems: Vec::new(),
        }
    }
}

fn slot_label(slot: ShipSystemSlot, i18n: &I18n) -> &str {
    match slot {
        ShipSystemSlot::Shield => i18n.t("designer.slot.shield"),
        ShipSystemSlot::Armor => i18n.t("designer.slot.armor"),
        ShipSystemSlot::Computer => i18n.t("designer.slot.computer"),
        ShipSystemSlot::Drive => i18n.t("designer.slot.drive"),
        ShipSystemSlot::FuelCell => i18n.t("designer.slot.fuel_cell"),
        ShipSystemSlot::Special => i18n.t("designer.slot.special"),
    }
}

/// Zeichnet das Schiffsdesigner-Fenster (Rumpfwahl, Waffen, Subsysteme, Vorschau & Refit).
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
    let size = UiLayout::from_ctx(ctx).modal_size(600.0, 600.0);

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
            let unlocked_systems = engine.unlocked_systems();

            ScrollArea::vertical().show(ui, |ui| {
                // Name des Designs + Pixelart-Vorschau
                ui.horizontal(|ui| {
                    if let Some(tex) = sprites.ship(&designer.selected_hull, false) {
                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.add(egui::Image::new((tex.id(), Vec2::splat(56.0))));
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
                                    ("name", i18n.hull_name(hull)),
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
                                    let tech_name = db.tech(req).map_or_else(
                                        || req.as_str().to_string(),
                                        |t| t.name.clone(),
                                    );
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
                            ui.label(RichText::new(i18n.weapon_name(weapon)).strong());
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

                // Subsystem-Slots (M18)
                ui.add_space(8.0);
                ui.label(RichText::new(i18n.t("designer.equip_systems")).strong());
                for slot in ShipSystemSlot::ALL {
                    let current_in_slot = designer.systems.iter().find(|id| {
                        db.ship_system(id).is_some_and(|def| def.slot == slot)
                    }).cloned();

                    let selected_text = current_in_slot
                        .as_ref()
                        .and_then(|id| db.ship_system(id))
                        .map_or_else(
                            || i18n.t("designer.slot.none").to_string(),
                            |def| {
                                format!(
                                    "{} (S:{} E:{} Cr:{})",
                                    i18n.system_name(def),
                                    def.space,
                                    def.power,
                                    def.cost
                                )
                            },
                        );

                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("{}:", slot_label(slot, i18n))).strong());
                        egui::ComboBox::from_id_salt(("ship_sys_slot", slot))
                            .selected_text(selected_text)
                            .width(340.0)
                            .show_ui(ui, |ui| {
                                if ui
                                    .selectable_label(
                                        current_in_slot.is_none(),
                                        i18n.t("designer.slot.none"),
                                    )
                                    .clicked()
                                {
                                    designer.systems.retain(|id| {
                                        db.ship_system(id).is_none_or(|d| d.slot != slot)
                                    });
                                }
                                for sys in db.systems.iter().filter(|s| s.slot == slot) {
                                    let is_unlocked =
                                        unlocked_systems.iter().any(|u| u.id == sys.id);
                                    let is_selected = current_in_slot.as_ref() == Some(&sys.id);
                                    ui.add_enabled_ui(is_unlocked, |ui| {
                                        let label = format!(
                                            "{} (S:{} E:{} Cr:{}) – {}",
                                            i18n.system_name(sys),
                                            sys.space,
                                            sys.power,
                                            sys.cost,
                                            i18n.system_desc(sys)
                                        );
                                        let resp = ui.selectable_label(is_selected, label);
                                        if resp.clicked() {
                                            designer.systems.retain(|id| {
                                                db.ship_system(id).is_none_or(|d| d.slot != slot)
                                            });
                                            designer.systems.push(sys.id.clone());
                                        }
                                        if !is_unlocked {
                                            if let Some(req) = &sys.required_tech {
                                                let tech_name = db.tech(req).map_or_else(
                                                    || req.as_str().to_string(),
                                                    |t| t.name.clone(),
                                                );
                                                resp.on_disabled_hover_text(i18n.tf(
                                                    "designer.requires_tech",
                                                    &[("tech", &tech_name)],
                                                ));
                                            }
                                        }
                                    });
                                }
                            });
                    });
                }

                ui.add_space(8.0);
                ui.separator();

                // Live-Vorschau aus moo-core
                if let Some(preview) = engine.preview_ship_design(
                    &designer.name,
                    &designer.selected_hull,
                    &designer.weapons,
                    &designer.systems,
                ) {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.label(RichText::new(i18n.t("designer.preview_heading")).strong());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(i18n.tf("designer.stat.hp", &[("val", &preview.max_hp.to_string())]));
                            ui.separator();
                            ui.label(i18n.tf("designer.stat.attack", &[("val", &preview.attack.to_string())]));
                            ui.separator();
                            ui.label(i18n.tf("designer.stat.shields", &[("val", &preview.shields.to_string())]));
                            ui.separator();
                            ui.label(i18n.tf("designer.stat.armor", &[("val", &preview.armor.to_string())]));
                            ui.separator();
                            let hit_total = (70 + preview.hit_chance_bonus).clamp(15, 98);
                            ui.label(i18n.tf("designer.stat.hit", &[("val", &hit_total.to_string())]));
                            ui.separator();
                            ui.label(i18n.tf("designer.stat.evasion", &[("val", &preview.evasion.to_string())]));
                            ui.separator();
                            ui.label(i18n.tf("designer.stat.initiative", &[("val", &preview.initiative.to_string())]));
                            ui.separator();
                            let speed_str = format!("{:.0}", preview.speed);
                            ui.label(i18n.tf("designer.stat.speed", &[("val", &speed_str)]));
                            if preview.fuel_range_bonus > 0.0 {
                                ui.separator();
                                let fuel_str = format!("{:.0}", preview.fuel_range_bonus);
                                ui.label(i18n.tf("designer.stat.fuel", &[("val", &fuel_str)]));
                            }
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
                                egui::Button::new(
                                    RichText::new(i18n.t("designer.save_button")).strong(),
                                ),
                            )
                            .clicked()
                        {
                            command = Some(GameCommand::SaveShipDesign {
                                name: designer.name.clone(),
                                hull_id: designer.selected_hull.clone(),
                                weapons: designer.weapons.clone(),
                                systems: designer.systems.clone(),
                            });
                        }
                    });
                }

                ui.add_space(8.0);
                ui.separator();
                ui.label(RichText::new(i18n.t("designer.saved_designs")).strong());
                for design in &engine.state().ship_designs {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(&design.name).strong());
                        ui.weak(i18n.tf(
                            "designer.saved_stats",
                            &[
                                ("hp", &design.max_hp.to_string()),
                                ("atk", &design.attack.to_string()),
                                ("cost", &design.cost.to_string()),
                            ],
                        ));
                        if design.shields > 0 || design.armor > 0 {
                            ui.weak(format!("S:{} A:{}", design.shields, design.armor));
                        }
                        if design.can_colonize {
                            ui.colored_label(
                                Color32::from_rgb(120, 225, 150),
                                i18n.t("designer.colony_tag"),
                            );
                        }
                    });
                }

                // Refit-Sektion (M18): Bestehende Schiffe im Orbit eigener Kolonien umrüsten
                ui.add_space(8.0);
                ui.separator();
                ui.label(RichText::new(i18n.t("designer.refit_heading")).strong());
                let player_id = engine.state().empire.id;
                let player_credits = engine.state().empire.credits;
                let mut any_refittable = false;

                for fleet in engine.state().fleets.iter().filter(|f| f.owner == player_id) {
                    let Some(orbit_sys) = fleet.orbiting_system() else {
                        continue;
                    };
                    let has_colony = engine
                        .state()
                        .colonies
                        .iter()
                        .any(|c| c.owner == player_id && c.system_id == orbit_sys);
                    if !has_colony {
                        continue;
                    }
                    any_refittable = true;
                    for ship in &fleet.ships {
                        let compatible: Vec<_> = engine
                            .state()
                            .ship_designs
                            .iter()
                            .filter(|d| {
                                d.hull_id == ship.hull_id && ship.design_id != Some(d.id)
                            })
                            .collect();
                        if compatible.is_empty() {
                            continue;
                        }
                        ui.horizontal_wrapped(|ui| {
                            ui.label(format!("{} ({}):", ship.name, fleet.name));
                            for target in compatible {
                                if let Some(cost) =
                                    engine.refit_cost_for_ship(fleet.id, ship.id, target.id)
                                {
                                    let btn_text = i18n.tf(
                                        "designer.refit_button",
                                        &[("name", &target.name), ("cost", &cost.to_string())],
                                    );
                                    if ui
                                        .add_enabled(
                                            player_credits >= cost,
                                            egui::Button::new(btn_text),
                                        )
                                        .clicked()
                                    {
                                        command = Some(GameCommand::RefitShip {
                                            fleet_id: fleet.id,
                                            ship_id: ship.id,
                                            new_design_id: target.id,
                                        });
                                    }
                                }
                            }
                        });
                    }
                }
                if !any_refittable {
                    ui.weak(i18n.t("designer.refit_empty"));
                }
            });
        });

    command
}
