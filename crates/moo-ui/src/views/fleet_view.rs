use egui::{Align2, Color32, ProgressBar, RichText, ScrollArea, Vec2};
use moo_core::{FleetId, FleetStatus, GameCommand, GameEngine, SystemId};

use crate::{i18n::I18n, responsive::UiLayout, sprites::SpriteAtlas, theme};

/// Zeichnet den Flotten-Inspektor (M35) mit allen Schiffen, Pixelart-Sprites,
/// Werten, Bewaffnung/Systemen und direkten Flottenbefehlen (Bewegen, Abspalten, Verschrotten).
#[allow(clippy::too_many_arguments)]
pub fn draw_fleet_view(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    open_fleet: &mut Option<FleetId>,
    selected_fleet: &mut Option<FleetId>,
    open_system_view: &mut Option<SystemId>,
) -> Option<GameCommand> {
    let fleet_id = (*open_fleet)?;

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *open_fleet = None;
        return None;
    }

    let state = engine.state();
    let Some(fleet) = state.fleet(fleet_id) else {
        *open_fleet = None;
        return None;
    };

    let is_player = fleet.owner == state.empire.id;
    let is_orbiting = fleet.orbiting_system().is_some();
    let layout = UiLayout::from_ctx(ctx);
    let win_size = layout.modal_size(680.0, 520.0);

    let status_text = match fleet.status {
        FleetStatus::Orbiting(sys_id) => {
            let sys_name = state
                .galaxy
                .system(sys_id)
                .map_or_else(|| format!("#{}", sys_id.0), |s| s.name.clone());
            i18n.tf("fleet_view.status_orbit", &[("system", &sys_name)])
        }
        FleetStatus::InTransit {
            destination,
            turns_remaining,
            ..
        } => {
            let sys_name = state
                .galaxy
                .system(destination)
                .map_or_else(|| format!("#{}", destination.0), |s| s.name.clone());
            i18n.tf(
                "fleet_view.status_transit",
                &[
                    ("system", &sys_name),
                    ("turns", &turns_remaining.to_string()),
                ],
            )
        }
    };

    let mut command = None;
    let mut close_clicked = false;
    let mut window_open = true;
    let mut activate_move = false;
    let mut switch_to_fleet: Option<FleetId> = None;

    let sibling_fleets: Vec<(FleetId, String, usize, bool)> = if is_player {
        fleet.orbiting_system().map_or_else(Vec::new, |sys_id| {
            state
                .fleets
                .iter()
                .filter(|f| f.owner == state.empire.id && f.orbiting_system() == Some(sys_id))
                .map(|f| {
                    (
                        f.id,
                        i18n.display_fleet_name(&f.name),
                        f.ships.len(),
                        f.can_colonize(),
                    )
                })
                .collect()
        })
    } else {
        Vec::new()
    };

    let fleet_display = i18n.display_fleet_name(&fleet.name);
    egui::Window::new(i18n.tf("fleet_view.title", &[("name", &fleet_display)]))
        .id(egui::Id::new("orion_fleet_inspector"))
        .open(&mut window_open)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .fixed_size(win_size)
        .show(ctx, |ui| {
            // Flotten-Umschaltleiste, falls mehrere eigene Flotten im selben Orbit stehen (z. B. Aufklärer + Kolonieschiff)
            if sibling_fleets.len() > 1 {
                ui.horizontal_wrapped(|ui| {
                    for (other_id, other_name, count, is_colony) in &sibling_fleets {
                        let selected = *other_id == fleet_id;
                        let label = if *is_colony {
                            format!("{other_name} ({count}) ★")
                        } else {
                            format!("{other_name} ({count})")
                        };
                        let text_col = if selected {
                            theme::ACCENT_CYAN
                        } else if *is_colony {
                            theme::ACCENT_GREEN
                        } else {
                            theme::TEXT_PRIMARY
                        };
                        let btn = egui::Button::new(
                            RichText::new(label).size(12.5).strong().color(text_col),
                        )
                        .selected(selected);
                        if ui.add(btn).clicked() && !selected {
                            switch_to_fleet = Some(*other_id);
                        }
                    }
                });
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);
            }

            // Kopfzeile Zeile 1: Flottenname, Umbenennen & Schließen
            ui.horizontal(|ui| {
                let header_col = if is_player {
                    theme::ACCENT_CYAN
                } else {
                    theme::ACCENT_RED
                };
                ui.colored_label(header_col, RichText::new(&fleet_display).size(18.0).strong());
                if is_player {
                    let rename_id = egui::Id::new(("orion_fleet_rename", fleet.id.0));
                    let mut buf: String = ui
                        .ctx()
                        .data(|d| d.get_temp::<String>(rename_id))
                        .unwrap_or_else(|| fleet.name.clone());
                    ui.add(egui::TextEdit::singleline(&mut buf).desired_width(130.0));
                    if ui.small_button(i18n.t("common.rename")).clicked() {
                        command = Some(GameCommand::RenameFleet {
                            fleet_id: fleet.id,
                            new_name: buf.clone(),
                        });
                    }
                    ui.ctx().data_mut(|d| d.insert_temp(rename_id, buf));
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .button(RichText::new(i18n.t("planet_screen.close")).strong())
                        .clicked()
                    {
                        close_clicked = true;
                    }
                });
            });

            // Kopfzeile Zeile 2: Status & Flottenbefehle (sauber getrennt ohne Überlappung)
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(status_text).color(theme::TEXT_PRIMARY));
                if is_player {
                    ui.separator();
                    if is_orbiting
                        && ui
                            .add(theme::primary_button(i18n.t("fleet_view.btn_move"), 13.0))
                            .clicked()
                    {
                        activate_move = true;
                    }
                    let is_auto = state.is_auto_exploring(fleet.id);
                    let auto_label = if is_auto {
                        i18n.t("system.fleet.auto_explore_active")
                    } else {
                        i18n.t("system.fleet.auto_explore")
                    };
                    let auto_btn = if is_auto {
                        egui::Button::new(
                            RichText::new(auto_label)
                                .size(13.0)
                                .strong()
                                .color(theme::ACCENT_GREEN),
                        )
                    } else {
                        theme::secondary_button(auto_label, 13.0)
                    };
                    if ui.add(auto_btn).clicked() {
                        command = Some(GameCommand::ToggleAutoExplore { fleet_id: fleet.id });
                    }
                }
            });

            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(i18n.tf(
                        "fleet_view.summary",
                        &[
                            ("count", &fleet.ships.len().to_string()),
                            ("hp", &fleet.total_hp().to_string()),
                            ("atk", &fleet.total_attack().to_string()),
                            ("speed", &format!("{:.1}", fleet.speed())),
                        ],
                    ))
                    .color(theme::TEXT_MUTED),
                );
                if !is_player {
                    ui.separator();
                    ui.colored_label(theme::ACCENT_RED, i18n.t("system.fleet.hostile"));
                }
            });

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);

            // Einzelne Schiffe mit Pixelart-Sprite, Werten, Waffen & Einzelaktionen
            ScrollArea::vertical()
                .id_salt("fleet_view_ships_scroll")
                .show(ui, |ui| {
                    let ship_count = fleet.ships.len();
                    for ship in &fleet.ships {
                        let hull_name = engine
                            .db()
                            .hull(&ship.hull_id)
                            .map_or_else(|| ship.hull_id.as_str().to_string(), |h| i18n.hull_name(h).to_string());

                        egui::Frame::group(ui.style()).show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                // Schiff-Sprite (72x72 NEAREST, M89)
                                if let Some(tex) = sprites.ship(&ship.hull_id, !is_player) {
                                    egui::Frame::group(ui.style()).show(ui, |ui| {
                                        ui.add(egui::Image::new((tex.id(), Vec2::splat(72.0))));
                                    });
                                }

                                ui.vertical(|ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(format!(
                                                "{} [{}]",
                                                i18n.display_ship_name(&ship.name),
                                                i18n.t(&format!("ship.rank.{}", ship.rank().key()))
                                            ))
                                                .size(15.0)
                                                .strong()
                                                .color(theme::TEXT_PRIMARY),
                                        );
                                        ui.weak(format!("({hull_name})"));
                                        if ship.can_colonize {
                                            ui.colored_label(
                                                theme::ACCENT_GREEN,
                                                RichText::new(i18n.t("fleet_view.badge_colony"))
                                                    .small()
                                                    .strong(),
                                            );
                                        }
                                    });

                                    // HP-Balken
                                    let hp_ratio = (ship.current_hp as f32
                                        / ship.max_hp.max(1) as f32)
                                        .clamp(0.0, 1.0);
                                    ui.add(
                                        ProgressBar::new(hp_ratio)
                                            .desired_height(13.0)
                                            .desired_width(200.0)
                                            .text(format!("HP {}/{}", ship.current_hp, ship.max_hp)),
                                    );

                                    // Kampfwerte
                                    ui.label(
                                        RichText::new(i18n.tf(
                                            "fleet_view.ship_stats",
                                            &[
                                                ("atk", &ship.attack.to_string()),
                                                ("shields", &ship.shields.to_string()),
                                                ("armor", &ship.armor.to_string()),
                                                ("speed", &format!("{:.1}", ship.speed)),
                                            ],
                                        ))
                                        .small()
                                        .color(Color32::from_rgb(165, 200, 235)),
                                    );

                                    // Verbaute Waffen & Systeme aus dem Design (falls vorhanden)
                                    if let Some(design) =
                                        ship.design_id.and_then(|id| state.ship_design(id))
                                    {
                                        if !design.weapons.is_empty() {
                                            let w_names: Vec<String> = design
                                                .weapons
                                                .iter()
                                                .filter_map(|wid| {
                                                    engine
                                                        .db()
                                                        .weapon(wid)
                                                        .map(|w| i18n.weapon_name(w).to_string())
                                                })
                                                .collect();
                                            if !w_names.is_empty() {
                                                ui.small(i18n.tf(
                                                    "fleet_view.weapons",
                                                    &[("list", &w_names.join(", "))],
                                                ));
                                            }
                                        }
                                        if !design.systems.is_empty() {
                                            let s_names: Vec<String> = design
                                                .systems
                                                .iter()
                                                .filter_map(|sid| {
                                                    engine
                                                        .db()
                                                        .ship_system(sid)
                                                        .map(|s| i18n.system_name(s).to_string())
                                                })
                                                .collect();
                                            if !s_names.is_empty() {
                                                ui.small(i18n.tf(
                                                    "fleet_view.systems",
                                                    &[("list", &s_names.join(", "))],
                                                ));
                                            }
                                        }
                                    }
                                });

                                // Pro-Schiff-Aktionen (Abspalten / Verschrotten)
                                if is_player && is_orbiting {
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::TOP),
                                        |ui| {
                                            if ui
                                                .small_button(
                                                    RichText::new(i18n.t("fleet_view.btn_scrap"))
                                                        .color(Color32::from_rgb(255, 130, 130)),
                                                )
                                                .clicked()
                                            {
                                                command = Some(GameCommand::ScrapShip {
                                                    fleet_id,
                                                    ship_id: ship.id,
                                                });
                                            }
                                            if ship_count > 1
                                                && ui
                                                    .small_button(i18n.t("fleet_view.btn_split"))
                                                    .clicked()
                                            {
                                                command = Some(GameCommand::SplitFleet {
                                                    fleet_id,
                                                    ship_id: ship.id,
                                                });
                                            }
                                        },
                                    );
                                }
                            });
                        });
                        ui.add_space(4.0);
                    }
                });
        });

    if let Some(next_id) = switch_to_fleet {
        *open_fleet = Some(next_id);
        *selected_fleet = Some(next_id);
    } else if activate_move {
        *selected_fleet = Some(fleet_id);
        *open_fleet = None;
        *open_system_view = None;
    } else if close_clicked || !window_open {
        *open_fleet = None;
    }

    command
}
