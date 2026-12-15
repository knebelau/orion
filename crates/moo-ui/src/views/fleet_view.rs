use egui::{Align2, Color32, ProgressBar, RichText, ScrollArea, Sense, Stroke, Vec2};
use moo_core::{
    FleetId, FleetStatus, GameCommand, GameEngine, LeaderAssignment, ShipId, SystemId,
};

use crate::{i18n::I18n, responsive::UiLayout, sprites::SpriteAtlas, theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum FleetGridFilter {
    #[default]
    All,
    CurrentSystem,
    InTransit,
    Idle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum FleetGridSort {
    #[default]
    System,
    Class,
    Power,
    Hp,
}

struct ShipEntry<'a> {
    fleet_id: FleetId,
    fleet_ship_count: usize,
    is_player: bool,
    is_orbiting: bool,
    is_auto_explore: bool,
    is_standby: bool,
    system_id: Option<SystemId>,
    location_badge: String,
    hull_name: String,
    ship: &'a moo_core::Ship,
}

/// Zeichnet die Flotten- & Schiffsübersicht als skalierbare Kachel-Ansicht (MoO2-Stil, M119)
/// mit Filter-Chips, Sortierung, Mehrfachauswahl (Shift/Touch-Modus) und fixiertem Detail-/Befehls-Panel.
#[allow(clippy::too_many_arguments)]
pub fn draw_fleet_view(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    open_fleet: &mut Option<FleetId>,
    selected_fleet: &mut Option<FleetId>,
    open_system_view: &mut Option<SystemId>,
    jump_to_system: &mut Option<SystemId>,
) -> Option<GameCommand> {
    let focus_fleet_id = (*open_fleet)?;

    let state = engine.state();
    let Some(focus_fleet) = state.fleet(focus_fleet_id) else {
        *open_fleet = None;
        return None;
    };

    let is_player_view = focus_fleet.owner == state.empire.id;
    let current_system_id = focus_fleet.orbiting_system();
    let layout = UiLayout::from_ctx(ctx);
    let win_size = layout.modal_size(980.0, 660.0);

    // Persistenter UI-Zustand im egui-Memory
    let filter_id = egui::Id::new("fleet_grid_filter");
    let sort_id = egui::Id::new("fleet_grid_sort");
    let multi_mode_id = egui::Id::new("fleet_grid_multi_mode");
    let selection_id = egui::Id::new("fleet_grid_selection");
    let confirm_scrap_id = egui::Id::new("fleet_grid_confirm_scrap");

    let mut filter: FleetGridFilter = ctx
        .data(|d| d.get_temp::<FleetGridFilter>(filter_id))
        .unwrap_or_default();
    let mut sort: FleetGridSort = ctx
        .data(|d| d.get_temp::<FleetGridSort>(sort_id))
        .unwrap_or_default();
    let mut multi_mode: bool = ctx
        .data(|d| d.get_temp::<bool>(multi_mode_id))
        .unwrap_or(false);
    let mut selected_ships: Vec<(FleetId, ShipId)> = ctx
        .data(|d| d.get_temp::<Vec<(FleetId, ShipId)>>(selection_id))
        .unwrap_or_default();
    let mut confirm_scrap: bool = ctx
        .data(|d| d.get_temp::<bool>(confirm_scrap_id))
        .unwrap_or(false);

    // Alle relevanten Schiffe sammeln (eigene Reichsflotte bei eigener Flotte, sonst nur die angeklickte Feindflotte)
    let mut entries: Vec<ShipEntry<'_>> = Vec::new();
    let mut total_empire_ships = 0_usize;
    for fleet in &state.fleets {
        let own = fleet.owner == state.empire.id;
        if own {
            total_empire_ships += fleet.ships.len();
        }
        if is_player_view {
            if !own {
                continue;
            }
        } else if fleet.id != focus_fleet_id {
            continue;
        }

        let is_orbiting = fleet.orbiting_system().is_some();
        let is_auto = state.is_auto_exploring(fleet.id);
        let is_standby = state.is_fleet_standby(fleet.id);
        let (sys_opt, loc_badge) = match fleet.status {
            FleetStatus::Orbiting(sys_id) => {
                let sys_name = state
                    .galaxy
                    .system(sys_id)
                    .map_or_else(|| format!("#{}", sys_id.0), |s| s.name.clone());
                (
                    Some(sys_id),
                    i18n.tf("fleet_grid.orbit_short", &[("system", &sys_name)]),
                )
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
                (
                    Some(destination),
                    i18n.tf(
                        "fleet_grid.transit_short",
                        &[
                            ("system", &sys_name),
                            ("turns", &turns_remaining.to_string()),
                        ],
                    ),
                )
            }
        };

        for ship in &fleet.ships {
            let hull_name = engine.db().hull(&ship.hull_id).map_or_else(
                || ship.hull_id.as_str().to_string(),
                |h| i18n.hull_name(h).to_string(),
            );
            entries.push(ShipEntry {
                fleet_id: fleet.id,
                fleet_ship_count: fleet.ships.len(),
                is_player: own,
                is_orbiting,
                is_auto_explore: is_auto,
                is_standby,
                system_id: sys_opt,
                location_badge: loc_badge.clone(),
                hull_name,
                ship,
            });
        }
    }

    // Auswahl bereinigen & initialisieren
    selected_ships.retain(|&(fid, sid)| {
        entries
            .iter()
            .any(|e| e.fleet_id == fid && e.ship.id == sid)
    });
    if selected_ships.is_empty() {
        if let Some(first) = entries
            .iter()
            .find(|e| e.fleet_id == focus_fleet_id)
            .or_else(|| entries.first())
        {
            selected_ships.push((first.fleet_id, first.ship.id));
        }
    }

    // Filter anwenden
    let mut visible_indices: Vec<usize> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| match filter {
            FleetGridFilter::All => true,
            FleetGridFilter::CurrentSystem => {
                current_system_id.is_none_or(|cid| e.system_id == Some(cid) && e.is_orbiting)
            }
            FleetGridFilter::InTransit => !e.is_orbiting,
            FleetGridFilter::Idle => e.is_orbiting && !e.is_auto_explore && !e.is_standby,
        })
        .map(|(i, _)| i)
        .collect();

    // Sortierung anwenden
    visible_indices.sort_by(|&a, &b| {
        let ea = &entries[a];
        let eb = &entries[b];
        match sort {
            FleetGridSort::System => ea
                .location_badge
                .cmp(&eb.location_badge)
                .then_with(|| ea.ship.name.cmp(&eb.ship.name)),
            FleetGridSort::Class => ea
                .hull_name
                .cmp(&eb.hull_name)
                .then_with(|| eb.ship.attack.cmp(&ea.ship.attack)),
            FleetGridSort::Power => eb
                .ship
                .attack
                .cmp(&ea.ship.attack)
                .then_with(|| eb.ship.max_hp.cmp(&ea.ship.max_hp)),
            FleetGridSort::Hp => eb
                .ship
                .current_hp
                .cmp(&ea.ship.current_hp)
                .then_with(|| eb.ship.max_hp.cmp(&ea.ship.max_hp)),
        }
    });

    let player_colonies = state
        .colonies
        .iter()
        .filter(|c| c.owner == state.empire.id)
        .count();
    let command_limit = (player_colonies * 4 + 8).max(8);

    let mut command = None;
    let mut close_clicked = false;
    let mut window_open = true;
    let mut activate_move_fleet: Option<FleetId> = None;
    let shift_held = ctx.input(|i| i.modifiers.shift);

    egui::Window::new(i18n.t("fleet_grid.title"))
        .id(egui::Id::new("orion_fleet_inspector"))
        .open(&mut window_open)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .fixed_size(win_size)
        .show(ctx, |ui| {
            // 1. Oberer Filter-, Sortier- & Kennzahlenbalken (statt Flotten-Tabs)
            ui.horizontal_wrapped(|ui| {
                for (f_val, key) in [
                    (FleetGridFilter::All, "fleet_grid.filter.all"),
                    (FleetGridFilter::CurrentSystem, "fleet_grid.filter.current_system"),
                    (FleetGridFilter::InTransit, "fleet_grid.filter.in_transit"),
                    (FleetGridFilter::Idle, "fleet_grid.filter.idle"),
                ] {
                    if ui
                        .selectable_label(filter == f_val, i18n.t(key))
                        .clicked()
                    {
                        filter = f_val;
                    }
                }
                ui.separator();
                ui.weak(i18n.t("fleet_grid.sort.label"));
                for (s_val, key) in [
                    (FleetGridSort::System, "fleet_grid.sort.system"),
                    (FleetGridSort::Class, "fleet_grid.sort.class"),
                    (FleetGridSort::Power, "fleet_grid.sort.power"),
                    (FleetGridSort::Hp, "fleet_grid.sort.hp"),
                ] {
                    if ui
                        .selectable_label(sort == s_val, i18n.t(key))
                        .clicked()
                    {
                        sort = s_val;
                    }
                }
                if is_player_view {
                    ui.separator();
                    let sel_btn = egui::Button::new(
                        RichText::new(i18n.t("fleet_grid.select_mode"))
                            .small()
                            .color(if multi_mode {
                                theme::ACCENT_CYAN
                            } else {
                                theme::TEXT_PRIMARY
                            }),
                    )
                    .selected(multi_mode);
                    if ui.add(sel_btn).clicked() {
                        multi_mode = !multi_mode;
                    }
                }
            });

            // Kompakte Reichs-Kennzahlen + sauber rechts ausgerichteter Schließen-Button
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                if is_player_view {
                    let over_limit = total_empire_ships > command_limit;
                    let kpi_col = if over_limit {
                        theme::ACCENT_RED
                    } else {
                        theme::TEXT_MUTED
                    };
                    ui.colored_label(
                        kpi_col,
                        RichText::new(i18n.tf(
                            "fleet_grid.metrics",
                            &[
                                ("total", &total_empire_ships.to_string()),
                                ("limit", &command_limit.to_string()),
                                ("upkeep", &total_empire_ships.to_string()),
                            ],
                        ))
                        .small(),
                    );
                    if selected_ships.len() > 1 {
                        ui.separator();
                        ui.colored_label(
                            theme::ACCENT_CYAN,
                            RichText::new(i18n.tf(
                                "fleet_grid.select_count",
                                &[("count", &selected_ships.len().to_string())],
                            ))
                            .small()
                            .strong(),
                        );
                    }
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

            ui.add_space(4.0);
            ui.separator();
            ui.add_space(4.0);

            // 2. Hauptbereich: Desktop (Grid links + Detail-Panel rechts) / Mobile (Grid oben + Detail unten)
            let body_h = (ui.available_height() - 4.0).max(200.0);
            if layout.is_mobile {
                let grid_h = (body_h * 0.56).max(140.0);
                ScrollArea::vertical()
                    .id_salt("fleet_grid_scroll_mobile")
                    .max_height(grid_h)
                    .show(ui, |ui| {
                        draw_ship_grid(
                            ui,
                            sprites,
                            i18n,
                            &entries,
                            &visible_indices,
                            &mut selected_ships,
                            &mut confirm_scrap,
                            multi_mode || shift_held,
                            true,
                        );
                    });
                ui.add_space(6.0);
                ui.separator();
                ScrollArea::vertical()
                    .id_salt("fleet_detail_scroll_mobile")
                    .show(ui, |ui| {
                        if let Some(cmd) = draw_detail_panel(
                            ui,
                            engine,
                            sprites,
                            i18n,
                            &entries,
                            &selected_ships,
                            &mut confirm_scrap,
                            &mut activate_move_fleet,
                            jump_to_system,
                        ) {
                            command = Some(cmd);
                        }
                    });
            } else {
                let detail_w = 290.0_f32;
                let grid_w = (ui.available_width() - detail_w - 14.0).max(320.0);
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(grid_w, body_h),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ScrollArea::vertical()
                                .id_salt("fleet_grid_scroll_desktop")
                                .show(ui, |ui| {
                                    draw_ship_grid(
                                        ui,
                                        sprites,
                                        i18n,
                                        &entries,
                                        &visible_indices,
                                        &mut selected_ships,
                                        &mut confirm_scrap,
                                        multi_mode || shift_held,
                                        false,
                                    );
                                });
                        },
                    );
                    ui.separator();
                    ui.allocate_ui_with_layout(
                        Vec2::new(detail_w, body_h),
                        egui::Layout::top_down(egui::Align::LEFT),
                        |ui| {
                            ScrollArea::vertical()
                                .id_salt("fleet_detail_scroll_desktop")
                                .show(ui, |ui| {
                                    if let Some(cmd) = draw_detail_panel(
                                        ui,
                                        engine,
                                        sprites,
                                        i18n,
                                        &entries,
                                        &selected_ships,
                                        &mut confirm_scrap,
                                        &mut activate_move_fleet,
                                        jump_to_system,
                                    ) {
                                        command = Some(cmd);
                                    }
                                });
                        },
                    );
                });
            }
        });

    ctx.data_mut(|d| {
        d.insert_temp(filter_id, filter);
        d.insert_temp(sort_id, sort);
        d.insert_temp(multi_mode_id, multi_mode);
        d.insert_temp(selection_id, selected_ships);
        d.insert_temp(confirm_scrap_id, confirm_scrap);
    });

    if jump_to_system.is_some() {
        *open_fleet = None;
        *open_system_view = None;
    } else if let Some(move_fid) = activate_move_fleet {
        *selected_fleet = Some(move_fid);
        if let Some(sys_id) = state.fleet(move_fid).and_then(|f| f.orbiting_system()) {
            *jump_to_system = Some(sys_id);
        }
        *open_fleet = None;
        *open_system_view = None;
    } else if close_clicked || !window_open {
        *open_fleet = None;
    }

    command
}

#[allow(clippy::too_many_arguments)]
fn draw_ship_grid(
    ui: &mut egui::Ui,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    entries: &[ShipEntry<'_>],
    visible_indices: &[usize],
    selected_ships: &mut Vec<(FleetId, ShipId)>,
    confirm_scrap: &mut bool,
    toggle_select: bool,
    is_mobile: bool,
) {
    if visible_indices.is_empty() {
        ui.weak(i18n.t("fleet_grid.empty"));
        return;
    }

    let avail_w = ui.available_width().max(220.0);
    let cols = if is_mobile {
        (avail_w / 138.0).floor().clamp(2.0, 3.0) as usize
    } else {
        (avail_w / 150.0).floor().clamp(4.0, 6.0) as usize
    };
    let gap = 6.0_f32;
    let tile_w = ((avail_w - gap * (cols.saturating_sub(1) as f32)) / cols as f32).max(105.0);
    let sprite_px = if is_mobile { 40.0 } else { 52.0 };

    for row in visible_indices.chunks(cols) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &idx in row {
                let entry = &entries[idx];
                let key = (entry.fleet_id, entry.ship.id);
                let is_sel = selected_ships.contains(&key);

                let stroke = if is_sel {
                    Stroke::new(2.0_f32, theme::ACCENT_CYAN)
                } else {
                    Stroke::new(1.0_f32, Color32::from_rgb(52, 64, 88))
                };
                let fill = if is_sel {
                    Color32::from_rgb(24, 42, 66)
                } else {
                    Color32::from_rgb(16, 22, 36)
                };

                let frame_resp = egui::Frame::group(ui.style())
                    .fill(fill)
                    .stroke(stroke)
                    .inner_margin(egui::Margin::same(6))
                    .show(ui, |ui| {
                        ui.set_width(tile_w - 14.0);
                        ui.vertical_centered(|ui| {
                            if let Some(tex) = sprites.ship(&entry.ship.hull_id, !entry.is_player) {
                                ui.add(egui::Image::new((tex.id(), Vec2::splat(sprite_px))));
                            }
                            ui.label(
                                RichText::new(i18n.display_ship_name(&entry.ship.name))
                                    .small()
                                    .strong()
                                    .color(theme::TEXT_PRIMARY),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{} · {}",
                                    entry.hull_name,
                                    i18n.t(&format!("ship.rank.{}", entry.ship.rank().key()))
                                ))
                                .size(10.5)
                                .color(Color32::from_rgb(175, 200, 230)),
                            );
                            let hp_ratio = (entry.ship.current_hp as f32
                                / entry.ship.max_hp.max(1) as f32)
                                .clamp(0.0, 1.0);
                            ui.add(
                                ProgressBar::new(hp_ratio)
                                    .desired_height(10.0)
                                    .desired_width(tile_w - 22.0)
                                    .text(
                                        RichText::new(format!(
                                            "{}/{}",
                                            entry.ship.current_hp, entry.ship.max_hp
                                        ))
                                        .size(9.5),
                                    ),
                            );
                            let loc_col = if entry.is_orbiting {
                                Color32::from_rgb(130, 220, 175)
                            } else {
                                Color32::from_rgb(245, 205, 105)
                            };
                            ui.label(RichText::new(&entry.location_badge).size(10.0).color(loc_col));
                        });
                    });

                let click_resp = ui.interact(
                    frame_resp.response.rect,
                    ui.id().with(("ship_tile", entry.fleet_id.0, entry.ship.id.0)),
                    Sense::click(),
                );
                if click_resp.clicked() {
                    *confirm_scrap = false;
                    if toggle_select {
                        if let Some(pos) = selected_ships.iter().position(|k| *k == key) {
                            if selected_ships.len() > 1 {
                                selected_ships.remove(pos);
                            }
                        } else {
                            selected_ships.push(key);
                        }
                    } else {
                        selected_ships.clear();
                        selected_ships.push(key);
                    }
                }
            }
        });
        ui.add_space(gap);
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_detail_panel(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    entries: &[ShipEntry<'_>],
    selected_ships: &[(FleetId, ShipId)],
    confirm_scrap: &mut bool,
    activate_move_fleet: &mut Option<FleetId>,
    jump_to_system: &mut Option<SystemId>,
) -> Option<GameCommand> {
    let mut cmd = None;
    let state = engine.state();

    let selected_entries: Vec<&ShipEntry<'_>> = selected_ships
        .iter()
        .filter_map(|&(fid, sid)| {
            entries
                .iter()
                .find(|e| e.fleet_id == fid && e.ship.id == sid)
        })
        .collect();

    let Some(&primary) = selected_entries.first() else {
        ui.weak(i18n.t("fleet_grid.empty"));
        return None;
    };

    if selected_entries.len() == 1 {
        ui.label(
            RichText::new(i18n.t("fleet_grid.detail_heading"))
                .strong()
                .size(15.0)
                .color(theme::ACCENT_CYAN),
        );
        ui.add_space(4.0);

        ui.horizontal(|ui| {
            if let Some(tex) = sprites.ship(&primary.ship.hull_id, !primary.is_player) {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.add(egui::Image::new((tex.id(), Vec2::splat(56.0))));
                });
            }
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(i18n.display_ship_name(&primary.ship.name))
                        .strong()
                        .size(15.0),
                );
                ui.weak(format!(
                    "{} · {}",
                    primary.hull_name,
                    i18n.t(&format!("ship.rank.{}", primary.ship.rank().key()))
                ));
                ui.small(&primary.location_badge);
                if let Some(sys_id) = primary.system_id {
                    if ui
                        .small_button(
                            RichText::new(i18n.t("fleet_view.btn_jump_system"))
                                .color(theme::ACCENT_CYAN),
                        )
                        .clicked()
                    {
                        *jump_to_system = Some(sys_id);
                    }
                }
            });
        });

        ui.add_space(6.0);
        let hp_ratio =
            (primary.ship.current_hp as f32 / primary.ship.max_hp.max(1) as f32).clamp(0.0, 1.0);
        ui.add(
            ProgressBar::new(hp_ratio)
                .desired_height(14.0)
                .text(format!("HP {}/{}", primary.ship.current_hp, primary.ship.max_hp)),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(i18n.tf(
                "fleet_view.ship_stats",
                &[
                    ("atk", &primary.ship.attack.to_string()),
                    ("shields", &primary.ship.shields.to_string()),
                    ("armor", &primary.ship.armor.to_string()),
                    ("speed", &format!("{:.1}", primary.ship.speed)),
                ],
            ))
            .small()
            .color(Color32::from_rgb(165, 200, 235)),
        );

        // Zugewiesener Admiral (falls vorhanden)
        if let Some(admiral) = state
            .hired_leaders
            .iter()
            .find(|l| l.assignment == LeaderAssignment::Fleet(primary.fleet_id))
        {
            ui.colored_label(
                Color32::from_rgb(255, 215, 95),
                RichText::new(i18n.tf("fleet_grid.admiral", &[("name", &admiral.name)])).small(),
            );
        }

        // Waffen & Systeme
        if let Some(design) = primary
            .ship
            .design_id
            .and_then(|id| state.ship_design(id))
        {
            if !design.weapons.is_empty() {
                let w_names: Vec<String> = design
                    .weapons
                    .iter()
                    .filter_map(|wid| engine.db().weapon(wid).map(|w| i18n.weapon_name(w).to_string()))
                    .collect();
                if !w_names.is_empty() {
                    ui.add_space(3.0);
                    ui.small(i18n.tf("fleet_view.weapons", &[("list", &w_names.join(", "))]));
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
                    ui.small(i18n.tf("fleet_view.systems", &[("list", &s_names.join(", "))]));
                }
            }
        }

        // Umbenennen
        if primary.is_player {
            ui.add_space(6.0);
            ui.separator();
            let rename_id = egui::Id::new(("fleet_grid_ship_rename", primary.ship.id.0));
            let mut buf: String = ui
                .ctx()
                .data(|d| d.get_temp::<String>(rename_id))
                .unwrap_or_else(|| primary.ship.name.clone());
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut buf).desired_width(145.0));
                if ui.small_button(i18n.t("common.rename")).clicked() {
                    cmd = Some(GameCommand::RenameShip {
                        fleet_id: primary.fleet_id,
                        ship_id: primary.ship.id,
                        new_name: buf.clone(),
                    });
                }
            });
            ui.ctx().data_mut(|d| d.insert_temp(rename_id, buf));
        }
    } else {
        // Mehrfachauswahl-Zusammenfassung
        ui.label(
            RichText::new(i18n.tf(
                "fleet_grid.group_heading",
                &[("count", &selected_entries.len().to_string())],
            ))
            .strong()
            .size(15.0)
            .color(theme::ACCENT_CYAN),
        );
        ui.add_space(4.0);
        let total_hp: u32 = selected_entries.iter().map(|e| e.ship.current_hp).sum();
        let total_atk: u32 = selected_entries.iter().map(|e| e.ship.attack).sum();
        let min_spd: f32 = selected_entries
            .iter()
            .map(|e| e.ship.speed)
            .fold(f32::INFINITY, f32::min);
        ui.label(
            RichText::new(i18n.tf(
                "fleet_view.summary",
                &[
                    ("count", &selected_entries.len().to_string()),
                    ("hp", &total_hp.to_string()),
                    ("atk", &total_atk.to_string()),
                    ("speed", &format!("{:.1}", min_spd)),
                ],
            ))
            .small()
            .color(theme::TEXT_MUTED),
        );
    }

    // Aktions-Buttons (nur für eigene Schiffe)
    if primary.is_player {
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);

        ui.horizontal_wrapped(|ui| {
            if primary.is_orbiting
                && ui
                    .add(theme::primary_button(i18n.t("fleet_view.btn_move"), 13.0))
                    .clicked()
            {
                *activate_move_fleet = Some(primary.fleet_id);
            }

            let auto_label = if primary.is_auto_explore {
                i18n.t("system.fleet.auto_explore_active")
            } else {
                i18n.t("system.fleet.auto_explore")
            };
            if ui
                .add(egui::Button::new(auto_label).selected(primary.is_auto_explore))
                .clicked()
            {
                cmd = Some(GameCommand::ToggleAutoExplore {
                    fleet_id: primary.fleet_id,
                });
            }

            let standby_label = if primary.is_standby {
                RichText::new(i18n.t("system.fleet.standby_active"))
                    .color(Color32::from_rgb(135, 205, 255))
            } else {
                RichText::new(i18n.t("system.fleet.standby"))
            };
            if ui
                .add(egui::Button::new(standby_label).selected(primary.is_standby))
                .on_hover_text(i18n.t("system.fleet.standby_hint"))
                .clicked()
            {
                cmd = Some(GameCommand::ToggleFleetStandby {
                    fleet_id: primary.fleet_id,
                });
            }
        });

        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            // Flotte teilen (bei Einzelauswahl & Flotte > 1 Schiff im Orbit)
            if selected_entries.len() == 1
                && primary.is_orbiting
                && primary.fleet_ship_count > 1
                && ui.button(i18n.t("fleet_view.btn_split")).clicked()
            {
                cmd = Some(GameCommand::SplitFleet {
                    fleet_id: primary.fleet_id,
                    ship_id: primary.ship.id,
                });
            }

            // Flotten im selben System zusammenlegen
            if primary.is_orbiting {
                if let Some(sys_id) = primary.system_id {
                    let other_orbit_fleet = state
                        .fleets
                        .iter()
                        .find(|f| {
                            f.owner == state.empire.id
                                && f.id != primary.fleet_id
                                && f.orbiting_system() == Some(sys_id)
                        })
                        .map(|f| f.id);
                    if let Some(other_fid) = other_orbit_fleet {
                        if ui.button(i18n.t("fleet_grid.btn_merge")).clicked() {
                            cmd = Some(GameCommand::MergeFleets {
                                source_fleet: other_fid,
                                target_fleet: primary.fleet_id,
                            });
                        }
                    }
                }
            }
        });

        // Verschrotten (einzeln direkt, mehrere mit Sicherheitsabfrage)
        let scrappable: Vec<(FleetId, ShipId)> = selected_entries
            .iter()
            .filter(|e| e.is_orbiting)
            .map(|e| (e.fleet_id, e.ship.id))
            .collect();
        if !scrappable.is_empty() {
            ui.add_space(6.0);
            if scrappable.len() == 1 {
                if ui
                    .button(
                        RichText::new(i18n.t("fleet_view.btn_scrap"))
                            .color(Color32::from_rgb(255, 130, 130)),
                    )
                    .clicked()
                {
                    cmd = Some(GameCommand::ScrapShip {
                        fleet_id: scrappable[0].0,
                        ship_id: scrappable[0].1,
                    });
                }
            } else if *confirm_scrap {
                ui.colored_label(
                    Color32::from_rgb(255, 160, 110),
                    i18n.tf(
                        "fleet_grid.confirm_scrap",
                        &[("count", &scrappable.len().to_string())],
                    ),
                );
                ui.horizontal(|ui| {
                    if ui
                        .button(
                            RichText::new(i18n.t("fleet_grid.confirm_yes"))
                                .strong()
                                .color(Color32::from_rgb(255, 110, 110)),
                        )
                        .clicked()
                    {
                        cmd = Some(GameCommand::ScrapShips { ships: scrappable });
                        *confirm_scrap = false;
                    }
                    if ui.button(i18n.t("fleet_grid.confirm_cancel")).clicked() {
                        *confirm_scrap = false;
                    }
                });
            } else if ui
                .button(
                    RichText::new(i18n.tf(
                        "fleet_grid.btn_scrap_multi",
                        &[("count", &scrappable.len().to_string())],
                    ))
                    .color(Color32::from_rgb(255, 130, 130)),
                )
                .clicked()
            {
                *confirm_scrap = true;
            }
        }
    }

    cmd
}
