use egui::{Align2, Color32, ProgressBar, RichText, ScrollArea, Vec2};
use moo_core::{
    BuildTarget, BuildingDef, Colony, ColonyId, EndlessProject, GameCommand, GameEngine,
    FREIGHTER_BUILD_COST, GROWTH_THRESHOLD,
};

use crate::{i18n::I18n, responsive::UiLayout, sprites::SpriteAtlas};

/// Zeichnet den dedizierten Planeten-Screen (Vollbild-Modal über der Galaxie)
/// für eine eigene Kolonie. Enthält keine Spiellogik – sendet `GameCommand`s zurück.
pub fn draw_planet_screen(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    open_colony: &mut Option<ColonyId>,
) -> Option<GameCommand> {
    let colony_id = (*open_colony)?;

    // Escape schließt den Planeten-Screen.
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *open_colony = None;
        return None;
    }

    let Some(colony) = engine.state().colonies.iter().find(|c| c.id == colony_id) else {
        *open_colony = None;
        return None;
    };
    let Some(overview) = engine.colony_overview(colony_id) else {
        *open_colony = None;
        return None;
    };

    let player_colonies = engine.player_colony_ids();
    let current_idx = player_colonies.iter().position(|id| *id == colony_id);

    let layout = UiLayout::from_ctx(ctx);
    let modal_size = layout.modal_size(960.0, 680.0);

    let mut command = None;
    let mut close_clicked = false;
    let mut switch_to: Option<ColonyId> = None;

    egui::Window::new(i18n.tf(
        "planet_screen.window_title",
        &[("planet", &overview.planet_name)],
    ))
    .id(egui::Id::new("orion_planet_screen"))
    .anchor(Align2::CENTER_CENTER, [0.0, if layout.is_mobile { 0.0 } else { 12.0 }])
    .collapsible(false)
    .resizable(false)
    .fixed_size(modal_size)
    .show(ctx, |ui| {
        // Kopfzeile: Planetensprite, Name, System, Werte & Navigation
        ui.horizontal_wrapped(|ui| {
            let sprite_px = if layout.is_mobile { 40.0 } else { 56.0 };
            if let Some(tex) = sprites.planet(overview.biome) {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.add(egui::Image::new((tex.id(), Vec2::splat(sprite_px))));
                });
            }

            ui.vertical(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{}  —  {}",
                        overview.planet_name, overview.system_name
                    ))
                    .size(if layout.is_mobile { 17.0 } else { 20.0 })
                    .strong()
                    .color(Color32::from_rgb(130, 225, 175)),
                );
                ui.label(format!(
                    "{} · {} · {} · {}",
                    i18n.tf(
                        "planet_screen.orbit_badge",
                        &[("index", &overview.orbit_index.to_string())]
                    ),
                    i18n.biome(overview.biome),
                    i18n.planet_size(overview.size),
                    i18n.minerals(overview.minerals)
                ));
                ui.horizontal_wrapped(|ui| {
                    let yields = overview.yields;
                    let food_color = if yields.food_net > 0 {
                        Color32::from_rgb(100, 225, 120)
                    } else if yields.food_net < 0 {
                        Color32::from_rgb(255, 110, 110)
                    } else {
                        Color32::from_rgb(200, 200, 200)
                    };
                    let food_str = format!("{:+}", yields.food_net);
                    let cr_str = format!("{:+}", yields.credits);
                    ui.colored_label(
                        food_color,
                        RichText::new(i18n.tf("colony.yield.food", &[("val", &food_str)])).strong(),
                    );
                    ui.separator();
                    ui.label(
                        RichText::new(i18n.tf(
                            "colony.yield.prod",
                            &[("val", &yields.production.to_string())],
                        ))
                        .strong(),
                    );
                    ui.separator();
                    ui.label(
                        RichText::new(i18n.tf(
                            "colony.yield.research",
                            &[("val", &yields.research.to_string())],
                        ))
                        .strong(),
                    );
                    ui.separator();
                    ui.colored_label(
                        Color32::from_rgb(255, 215, 95),
                        RichText::new(i18n.tf("colony.yield.credits", &[("val", &cr_str)]))
                            .strong(),
                    );
                    if yields.maintenance > 0 {
                        ui.separator();
                        ui.weak(i18n.tf(
                            "planet_screen.maintenance_total",
                            &[("val", &yields.maintenance.to_string())],
                        ));
                    }
                    ui.separator();
                    let morale_color = if yields.morale_pct >= 90 {
                        Color32::from_rgb(120, 230, 145)
                    } else if yields.morale_pct >= 70 {
                        Color32::from_rgb(245, 210, 100)
                    } else {
                        Color32::from_rgb(255, 115, 115)
                    };
                    ui.colored_label(
                        morale_color,
                        i18n.tf(
                            "planet_screen.morale",
                            &[("val", &yields.morale_pct.to_string())],
                        ),
                    );
                    if yields.pollution > 0 {
                        ui.separator();
                        ui.colored_label(
                            Color32::from_rgb(235, 140, 85),
                            i18n.tf(
                                "planet_screen.pollution",
                                &[("val", &yields.pollution.to_string())],
                            ),
                        );
                    }
                });
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                if ui
                    .button(RichText::new(i18n.t("planet_screen.close")).strong())
                    .clicked()
                {
                    close_clicked = true;
                }
                if player_colonies.len() > 1 {
                    if let Some(idx) = current_idx {
                        let next_idx = (idx + 1) % player_colonies.len();
                        let prev_idx = (idx + player_colonies.len() - 1) % player_colonies.len();
                        if ui.button("▶").clicked() {
                            switch_to = Some(player_colonies[next_idx]);
                        }
                        if ui.button("◀").clicked() {
                            switch_to = Some(player_colonies[prev_idx]);
                        }
                    }
                }
            });
        });

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(8.0);

        // Responsive Hauptlayout: Mobile einspaltig scrollbar, Desktop zweispaltig
        let body_height = (ui.available_height() - 4.0).max(180.0);
        if layout.is_mobile {
            ScrollArea::vertical()
                .id_salt("planet_screen_mobile_scroll")
                .show(ui, |ui| {
                    if let Some(cmd) = draw_population_and_focus_card(ui, engine, i18n, colony) {
                        command = Some(cmd);
                    }
                    ui.add_space(10.0);
                    if let Some(cmd) = draw_queue_card(ui, engine, i18n, colony) {
                        command = Some(cmd);
                    }
                    ui.add_space(10.0);
                    if let Some(cmd) = draw_available_buildings_card(ui, engine, i18n, colony) {
                        command = Some(cmd);
                    }
                    ui.add_space(10.0);
                    if let Some(cmd) = draw_shipbuilding_card(ui, engine, sprites, i18n, colony) {
                        command = Some(cmd);
                    }
                    ui.add_space(10.0);
                    draw_built_structures_card(ui, engine, sprites, i18n, colony);
                });
        } else {
            ui.columns(2, |columns| {
                // Linke Spalte
                columns[0].set_min_height(body_height);
                ScrollArea::vertical()
                    .id_salt("planet_screen_left")
                    .show(&mut columns[0], |ui| {
                        if let Some(cmd) = draw_population_and_focus_card(ui, engine, i18n, colony) {
                            command = Some(cmd);
                        }
                        ui.add_space(10.0);
                        draw_built_structures_card(ui, engine, sprites, i18n, colony);
                    });

                // Rechte Spalte
                columns[1].set_min_height(body_height);
                ScrollArea::vertical()
                    .id_salt("planet_screen_right")
                    .show(&mut columns[1], |ui| {
                        if let Some(cmd) = draw_queue_card(ui, engine, i18n, colony) {
                            command = Some(cmd);
                        }
                        ui.add_space(10.0);
                        if let Some(cmd) = draw_available_buildings_card(ui, engine, i18n, colony) {
                            command = Some(cmd);
                        }
                        ui.add_space(10.0);
                        if let Some(cmd) = draw_shipbuilding_card(ui, engine, sprites, i18n, colony)
                        {
                            command = Some(cmd);
                        }
                    });
            });
        }
    });

    if close_clicked {
        *open_colony = None;
    } else if let Some(next_id) = switch_to {
        *open_colony = Some(next_id);
    }

    command
}

fn draw_population_and_focus_card(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    i18n: &I18n,
    colony: &Colony,
) -> Option<GameCommand> {
    let mut cmd = None;

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(i18n.t("planet_screen.section.population"))
                    .strong()
                    .size(15.0),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new(i18n.tf(
                        "colony.population",
                        &[
                            ("pop", &colony.population.to_string()),
                            ("max", &colony.max_population.to_string()),
                        ],
                    ))
                    .strong(),
                );
            });
        });

        ui.add_space(4.0);
        if colony.population >= colony.max_population {
            ui.weak(i18n.t("colony.max_pop_reached"));
        } else if colony.growth_progress < 0 {
            ui.colored_label(
                Color32::from_rgb(255, 120, 120),
                i18n.tf(
                    "colony.food_shortage",
                    &[("progress", &colony.growth_progress.to_string())],
                ),
            );
        } else {
            let ratio = (colony.growth_progress as f32 / GROWTH_THRESHOLD as f32).clamp(0.0, 1.0);
            ui.add(
                ProgressBar::new(ratio).desired_height(15.0).text(i18n.tf(
                    "colony.growth",
                    &[
                        ("progress", &colony.growth_progress.to_string()),
                        ("threshold", &GROWTH_THRESHOLD.to_string()),
                    ],
                )),
            );
        }

        ui.add_space(8.0);
        ui.label(RichText::new(i18n.t("colony.focus_heading")).strong());
        ui.add_space(4.0);

        if let Some((f, w, s)) = focus_row(
            ui,
            i18n.t("colony.focus.farmers"),
            colony.farmers,
            colony.population,
            || {
                if colony.workers > 0 {
                    Some((colony.farmers + 1, colony.workers - 1, colony.scientists))
                } else if colony.scientists > 0 {
                    Some((colony.farmers + 1, colony.workers, colony.scientists - 1))
                } else {
                    None
                }
            },
            || {
                if colony.farmers > 0 {
                    Some((colony.farmers - 1, colony.workers + 1, colony.scientists))
                } else {
                    None
                }
            },
        ) {
            cmd = Some(GameCommand::SetColonyFocus {
                colony_id: colony.id,
                farmers: f,
                workers: w,
                scientists: s,
            });
        }

        if let Some((f, w, s)) = focus_row(
            ui,
            i18n.t("colony.focus.workers"),
            colony.workers,
            colony.population,
            || {
                if colony.scientists > 0 {
                    Some((colony.farmers, colony.workers + 1, colony.scientists - 1))
                } else if colony.farmers > 0 {
                    Some((colony.farmers - 1, colony.workers + 1, colony.scientists))
                } else {
                    None
                }
            },
            || {
                if colony.workers > 0 {
                    Some((colony.farmers, colony.workers - 1, colony.scientists + 1))
                } else {
                    None
                }
            },
        ) {
            cmd = Some(GameCommand::SetColonyFocus {
                colony_id: colony.id,
                farmers: f,
                workers: w,
                scientists: s,
            });
        }

        if let Some((f, w, s)) = focus_row(
            ui,
            i18n.t("colony.focus.scientists"),
            colony.scientists,
            colony.population,
            || {
                if colony.workers > 0 {
                    Some((colony.farmers, colony.workers - 1, colony.scientists + 1))
                } else if colony.farmers > 0 {
                    Some((colony.farmers - 1, colony.workers, colony.scientists + 1))
                } else {
                    None
                }
            },
            || {
                if colony.scientists > 0 {
                    Some((colony.farmers + 1, colony.workers, colony.scientists - 1))
                } else {
                    None
                }
            },
        ) {
            cmd = Some(GameCommand::SetColonyFocus {
                colony_id: colony.id,
                farmers: f,
                workers: w,
                scientists: s,
            });
        }

        // Kolonisten-Transfer per Frachter zu anderen eigenen Kolonien mit freiem Platz
        if colony.population > 1 && engine.state().empire.freighters > 0 {
            let targets: Vec<_> = engine
                .state()
                .colonies
                .iter()
                .filter(|c| {
                    c.owner == colony.owner && c.id != colony.id && c.population < c.max_population
                })
                .collect();
            if !targets.is_empty() {
                ui.add_space(8.0);
                ui.separator();
                ui.label(RichText::new(i18n.t("planet_screen.transfer_colonist")).small().strong());
                ui.horizontal_wrapped(|ui| {
                    for dst in targets {
                        let name = engine
                            .state()
                            .galaxy
                            .planet(dst.planet_id)
                            .map_or_else(|| format!("#{}", dst.id.0), |p| p.name.clone());
                        if ui.small_button(format!("→ {name}")).clicked() {
                            cmd = Some(GameCommand::TransferColonist {
                                from_colony: colony.id,
                                to_colony: dst.id,
                            });
                        }
                    }
                });
            }
        }
    });

    cmd
}

fn draw_built_structures_card(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    colony: &Colony,
) {
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(i18n.t("colony.buildings.built"))
                .strong()
                .size(15.0),
        );
        ui.add_space(4.0);

        if colony.buildings.is_empty() {
            ui.weak(i18n.t("planet_screen.no_buildings"));
        } else {
            for building_id in &colony.buildings {
                if let Some(def) = engine.db().building(building_id) {
                    ui.horizontal(|ui| {
                        if let Some(tex) = sprites.building(building_id) {
                            ui.add(egui::Image::new((tex.id(), Vec2::splat(24.0))));
                        }
                        ui.vertical(|ui| {
                            ui.label(RichText::new(i18n.building_name(def)).strong());
                            ui.label(
                                RichText::new(building_bonus_summary(def, i18n))
                                    .small()
                                    .color(Color32::from_rgb(165, 185, 210)),
                            );
                        });
                    });
                    ui.add_space(3.0);
                }
            }
        }
    });
}

fn draw_queue_card(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    i18n: &I18n,
    colony: &Colony,
) -> Option<GameCommand> {
    let mut cmd = None;

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(i18n.t("colony.queue.heading"))
                .strong()
                .size(15.0),
        );
        ui.add_space(4.0);

        if colony.build_queue.is_empty() {
            ui.weak(i18n.t("colony.queue.empty"));
        } else {
            for (idx, item) in colony.build_queue.iter().enumerate() {
                let (name, cost) = match &item.target {
                    BuildTarget::Building(id) => match engine.db().building(id) {
                        Some(def) => (i18n.building_name(def).to_string(), def.cost),
                        None => continue,
                    },
                    BuildTarget::Ship(id) => match engine.state().ship_design(*id) {
                        Some(design) => (
                            i18n.tf("colony.queue.ship_prefix", &[("name", &design.name)]),
                            design.cost,
                        ),
                        None => continue,
                    },
                    BuildTarget::Freighter => (
                        i18n.t("planet_screen.freighter_build").to_string(),
                        FREIGHTER_BUILD_COST,
                    ),
                    BuildTarget::Endless(EndlessProject::Housing) => {
                        (i18n.t("planet_screen.endless.housing").to_string(), 0)
                    }
                    BuildTarget::Endless(EndlessProject::TradeGoods) => {
                        (i18n.t("planet_screen.endless.trade_goods").to_string(), 0)
                    }
                };
                let remaining = (cost - item.progress).max(0);
                let turns_text = if cost == 0 {
                    "∞".to_string()
                } else {
                    match engine.estimated_turns_to_build(colony.id, remaining) {
                        Some(turns) => i18n.tf("starmap.turns_short", &[("turns", &turns.to_string())]),
                        None => "∞".to_string(),
                    }
                };

                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{}. {}", idx + 1, name)).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button("×")
                            .on_hover_text(i18n.t("colony.queue.cancel_tooltip"))
                            .clicked()
                        {
                            cmd = Some(GameCommand::CancelBuildItem {
                                colony_id: colony.id,
                                queue_index: idx,
                            });
                        }
                        ui.label(turns_text);
                    });
                });

                if idx == 0 && cost > 0 {
                    let ratio = (item.progress as f32 / cost.max(1) as f32).clamp(0.0, 1.0);
                    ui.add(
                        ProgressBar::new(ratio)
                            .desired_height(14.0)
                            .text(format!("{}/{}", item.progress, cost)),
                    );
                    if let Some(buyout_cost) = engine.buyout_cost_for_colony(colony.id) {
                        let can_afford = engine.state().empire.credits >= buyout_cost;
                        if ui
                            .add_enabled(
                                can_afford,
                                egui::Button::new(i18n.tf(
                                    "planet_screen.buyout",
                                    &[("cost", &buyout_cost.to_string())],
                                )),
                            )
                            .clicked()
                        {
                            cmd = Some(GameCommand::BuyoutBuildItem {
                                colony_id: colony.id,
                            });
                        }
                    }
                }
                ui.add_space(3.0);
            }
        }

        ui.add_space(6.0);
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(i18n.t("planet_screen.endless.housing"))
                .clicked()
            {
                cmd = Some(GameCommand::QueueEndlessProject {
                    colony_id: colony.id,
                    project: EndlessProject::Housing,
                });
            }
            if ui
                .button(i18n.t("planet_screen.endless.trade_goods"))
                .clicked()
            {
                cmd = Some(GameCommand::QueueEndlessProject {
                    colony_id: colony.id,
                    project: EndlessProject::TradeGoods,
                });
            }
            if ui
                .button(format!(
                    "{} ({FREIGHTER_BUILD_COST} P)",
                    i18n.t("planet_screen.freighter_build")
                ))
                .clicked()
            {
                cmd = Some(GameCommand::QueueFreighter {
                    colony_id: colony.id,
                });
            }
        });
    });

    cmd
}

fn draw_available_buildings_card(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    i18n: &I18n,
    colony: &Colony,
) -> Option<GameCommand> {
    let mut cmd = None;

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(i18n.t("colony.buildings.available"))
                .strong()
                .size(15.0),
        );
        ui.add_space(4.0);

        let available = engine.available_buildings_for_colony(colony.id);
        if available.is_empty() {
            ui.weak(i18n.t("colony.buildings.all_built"));
        } else {
            for def in available {
                let turns_text = match engine.estimated_turns_to_build(colony.id, def.cost) {
                    Some(turns) => i18n.tf("starmap.turns_short", &[("turns", &turns.to_string())]),
                    None => "∞".to_string(),
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(i18n.building_name(def)).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(i18n.t("colony.buildings.build")).clicked() {
                            cmd = Some(GameCommand::QueueBuilding {
                                colony_id: colony.id,
                                building_id: def.id.clone(),
                            });
                        }
                        ui.label(i18n.tf(
                            "colony.buildings.cost_turns",
                            &[("cost", &def.cost.to_string()), ("turns", &turns_text)],
                        ));
                    });
                });
                ui.small(i18n.building_desc(def));
                ui.label(
                    RichText::new(building_bonus_summary(def, i18n))
                        .small()
                        .color(Color32::from_rgb(135, 210, 175)),
                );
                ui.add_space(4.0);
                ui.separator();
            }
        }
    });

    cmd
}

fn draw_shipbuilding_card(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    colony: &Colony,
) -> Option<GameCommand> {
    let mut cmd = None;

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(i18n.t("colony.shipbuilding"))
                .strong()
                .size(15.0),
        );
        ui.add_space(4.0);

        for design in &engine.state().ship_designs {
            let turns_text = match engine.estimated_turns_to_build(colony.id, design.cost) {
                Some(turns) => i18n.tf("starmap.turns_short", &[("turns", &turns.to_string())]),
                None => "∞".to_string(),
            };
            ui.horizontal(|ui| {
                if let Some(tex) = sprites.ship(&design.hull_id, false) {
                    ui.add(egui::Image::new((tex.id(), Vec2::splat(24.0))));
                }
                let speed_str = format!("{:.0}", design.speed);
                ui.vertical(|ui| {
                    ui.label(RichText::new(&design.name).strong());
                    ui.weak(i18n.tf(
                        "colony.ship_hover",
                        &[
                            ("hp", &design.max_hp.to_string()),
                            ("atk", &design.attack.to_string()),
                            ("speed", &speed_str),
                        ],
                    ));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(i18n.t("colony.buildings.build")).clicked() {
                        cmd = Some(GameCommand::QueueShip {
                            colony_id: colony.id,
                            design_id: design.id,
                        });
                    }
                    ui.label(i18n.tf(
                        "colony.buildings.cost_turns",
                        &[("cost", &design.cost.to_string()), ("turns", &turns_text)],
                    ));
                });
            });
            ui.add_space(3.0);
        }
    });

    cmd
}

fn building_bonus_summary(def: &BuildingDef, i18n: &I18n) -> String {
    let mut parts = Vec::new();
    if def.food_bonus != 0 {
        let val = format!("{:+}", def.food_bonus);
        parts.push(i18n.tf("colony.bonus.food", &[("val", &val)]));
    }
    if def.production_bonus != 0 {
        let val = format!("{:+}", def.production_bonus);
        parts.push(i18n.tf("colony.bonus.prod", &[("val", &val)]));
    }
    if def.research_bonus != 0 {
        let val = format!("{:+}", def.research_bonus);
        parts.push(i18n.tf("colony.bonus.research", &[("val", &val)]));
    }
    if def.credits_bonus != 0 {
        let val = format!("{:+}", def.credits_bonus);
        parts.push(i18n.tf("colony.bonus.credits", &[("val", &val)]));
    }
    if def.maintenance != 0 {
        parts.push(i18n.tf(
            "colony.bonus.maintenance",
            &[("val", &def.maintenance.to_string())],
        ));
    }
    if parts.is_empty() {
        i18n.t("colony.bonus.none").to_string()
    } else {
        parts.join(", ")
    }
}

fn focus_row(
    ui: &mut egui::Ui,
    label: &str,
    value: u32,
    total_pop: u32,
    on_inc: impl FnOnce() -> Option<(u32, u32, u32)>,
    on_dec: impl FnOnce() -> Option<(u32, u32, u32)>,
) -> Option<(u32, u32, u32)> {
    let mut result = None;
    ui.horizontal(|ui| {
        ui.label(format!("{label}: {value}"));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let can_inc = value < total_pop;
            let can_dec = value > 0;
            if ui.add_enabled(can_inc, egui::Button::new("+")).clicked() {
                result = on_inc();
            }
            if ui.add_enabled(can_dec, egui::Button::new("-")).clicked() {
                result = on_dec();
            }
        });
    });
    result
}
