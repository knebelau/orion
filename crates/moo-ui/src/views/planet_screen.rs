use egui::{Align2, Color32, ProgressBar, RichText, ScrollArea, Vec2};
use moo_core::{
    next_terraform_biome, BuildTarget, BuildingCategory, BuildingDef, Colony, ColonyAutoBuild,
    ColonyId, EndlessProject, GameCommand, GameEngine, TechId, FREIGHTER_BUILD_COST,
    GROWTH_THRESHOLD, TERRAFORM_BUILD_COST, TERRAFORM_TECH_ID,
};

use crate::{i18n::I18n, responsive::UiLayout, sprites::SpriteAtlas};

/// Aktives Sub-Modal im Planeten-Screen (M121: getrenntes Gebäude- & Schiffs-Baumenü).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlanetBuildModal {
    #[default]
    None,
    Buildings,
    Ships,
}

/// Öffnet das Gebäude- oder Schiffs-Baumenü beim nächsten Öffnen des Planeten-Screens (M128).
pub fn open_planet_build_modal(ctx: &egui::Context, modal: PlanetBuildModal) {
    let modal_id = egui::Id::new("planet_screen_active_build_modal");
    ctx.data_mut(|d| d.insert_temp(modal_id, modal));
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum ShipBuildFilter {
    #[default]
    All,
    Civil,
    Escort,
    Capital,
}

fn ship_filter_matches(hull_id: &moo_core::HullId, filter: ShipBuildFilter) -> bool {
    match filter {
        ShipBuildFilter::All => true,
        ShipBuildFilter::Civil => matches!(
            hull_id.as_str(),
            "scout_hull" | "colony_hull" | "troop_transport_hull" | "science_vessel_hull"
        ),
        ShipBuildFilter::Escort => matches!(
            hull_id.as_str(),
            "corvette_hull" | "frigate_hull" | "destroyer_hull"
        ),
        ShipBuildFilter::Capital => matches!(
            hull_id.as_str(),
            "cruiser_hull" | "battleship_hull" | "titan_hull" | "doom_star_hull"
        ),
    }
}

fn modern_card_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(Color32::from_rgb(16, 23, 38))
        .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(48, 66, 98)))
        .corner_radius(8.0)
        .inner_margin(egui::Margin::same(10))
}

fn draw_kpi_pill(ui: &mut egui::Ui, text: &str, color: Color32, tooltip: Option<&str>) {
    let resp = egui::Frame::NONE
        .fill(Color32::from_rgb(20, 29, 48))
        .stroke(egui::Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 85),
        ))
        .corner_radius(5.0)
        .inner_margin(egui::Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).small().strong().color(color));
        })
        .response;
    if let Some(tip) = tooltip {
        resp.on_hover_text(tip);
    }
}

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

    let modal_id = egui::Id::new("planet_screen_active_build_modal");
    let mut active_modal: PlanetBuildModal = ctx
        .data(|d| d.get_temp::<PlanetBuildModal>(modal_id))
        .unwrap_or(PlanetBuildModal::None);

    // Escape schließt zuerst ein offenes Baumenü-Overlay, sonst den Planeten-Screen.
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        if active_modal != PlanetBuildModal::None {
            ctx.data_mut(|d| d.insert_temp(modal_id, PlanetBuildModal::None));
            return None;
        }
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
    let modal_size = layout.modal_size(1020.0, 740.0);

    let mut command = None;
    let mut close_clicked = false;
    let mut window_open = true;
    let mut switch_to: Option<ColonyId> = None;

    egui::Window::new(i18n.tf(
        "planet_screen.window_title",
        &[("planet", &overview.planet_name)],
    ))
    .id(egui::Id::new("orion_planet_screen"))
    .open(&mut window_open)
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
                ui.horizontal_wrapped(|ui| {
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
                    if let Some(special) = overview.special {
                        ui.colored_label(
                            Color32::from_rgb(255, 215, 95),
                            RichText::new(format!("[{}]", i18n.planet_special_name(special)))
                                .strong(),
                        )
                        .on_hover_text(i18n.planet_special_desc(special));
                    }
                    if let Some(dep) = overview.deposit {
                        ui.colored_label(
                            Color32::from_rgb(95, 232, 195),
                            RichText::new(format!("[{}]", i18n.resource_deposit_name(dep)))
                                .strong(),
                        )
                        .on_hover_text(i18n.resource_deposit_desc(dep));
                    }
                    let (tier_key, tier_tip_key, tier_col) = match overview.citizen_tier {
                        moo_core::CitizenTier::Pioneers => (
                            "colony.tier.pioneers",
                            "colony.tier.pioneers_tip",
                            Color32::from_rgb(175, 190, 212),
                        ),
                        moo_core::CitizenTier::Specialists => (
                            "colony.tier.specialists",
                            "colony.tier.specialists_tip",
                            Color32::from_rgb(90, 222, 255),
                        ),
                        moo_core::CitizenTier::Elite => (
                            "colony.tier.elite",
                            "colony.tier.elite_tip",
                            Color32::from_rgb(255, 215, 95),
                        ),
                    };
                    ui.colored_label(
                        tier_col,
                        RichText::new(format!("[{}]", i18n.t(tier_key))).strong(),
                    )
                    .on_hover_text(i18n.t(tier_tip_key));
                });
                ui.add_space(3.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
                    let yields = overview.yields;
                    let food_color = if yields.food_net > 0 {
                        Color32::from_rgb(105, 230, 130)
                    } else if yields.food_net < 0 {
                        Color32::from_rgb(255, 110, 110)
                    } else {
                        Color32::from_rgb(200, 208, 222)
                    };
                    let food_str = format!("{:+}", yields.food_net);
                    let cr_str = format!("{:+}", yields.credits);
                    draw_kpi_pill(
                        ui,
                        &i18n.tf("colony.yield.food", &[("val", &food_str)]),
                        food_color,
                        None,
                    );
                    draw_kpi_pill(
                        ui,
                        &i18n.tf("colony.yield.prod", &[("val", &yields.production.to_string())]),
                        Color32::from_rgb(240, 190, 115),
                        None,
                    );
                    draw_kpi_pill(
                        ui,
                        &i18n.tf("colony.yield.research", &[("val", &yields.research.to_string())]),
                        Color32::from_rgb(125, 200, 255),
                        None,
                    );
                    draw_kpi_pill(
                        ui,
                        &i18n.tf("colony.yield.credits", &[("val", &cr_str)]),
                        Color32::from_rgb(255, 215, 95),
                        None,
                    );
                    if yields.maintenance > 0 {
                        draw_kpi_pill(
                            ui,
                            &i18n.tf(
                                "planet_screen.maintenance_total",
                                &[("val", &yields.maintenance.to_string())],
                            ),
                            Color32::from_rgb(175, 185, 205),
                            None,
                        );
                    }
                    let morale_color = if yields.morale_pct >= 90 {
                        Color32::from_rgb(120, 230, 145)
                    } else if yields.morale_pct >= 70 {
                        Color32::from_rgb(245, 210, 100)
                    } else {
                        Color32::from_rgb(255, 115, 115)
                    };
                    draw_kpi_pill(
                        ui,
                        &i18n.tf("planet_screen.morale", &[("val", &yields.morale_pct.to_string())]),
                        morale_color,
                        None,
                    );
                    // M114: Energie-Bilanz pro Kolonie
                    let energy_net_str = format!("{:+}", yields.energy_net);
                    let energy_color = if yields.energy_deficit {
                        Color32::from_rgb(255, 105, 105)
                    } else {
                        Color32::from_rgb(110, 220, 255)
                    };
                    let energy_tip = if yields.energy_deficit {
                        Some(i18n.t("planet_screen.energy_deficit_tip"))
                    } else {
                        None
                    };
                    draw_kpi_pill(
                        ui,
                        &i18n.tf(
                            "planet_screen.energy",
                            &[
                                ("net", &energy_net_str),
                                ("prod", &yields.energy_produced.to_string()),
                                ("used", &yields.energy_consumed.to_string()),
                            ],
                        ),
                        energy_color,
                        energy_tip,
                    );
                    // M114: Umwelt-Bilanz inkl. Planeten-Limit
                    if yields.pollution > 0 {
                        let poll_color = if yields.pollution_excess > 0 {
                            Color32::from_rgb(255, 95, 95)
                        } else {
                            Color32::from_rgb(235, 165, 85)
                        };
                        let poll_tip = if yields.pollution_excess > 0 {
                            Some(i18n.tf(
                                "planet_screen.pollution_excess_tip",
                                &[("excess", &yields.pollution_excess.to_string())],
                            ))
                        } else {
                            None
                        };
                        draw_kpi_pill(
                            ui,
                            &i18n.tf(
                                "planet_screen.pollution_limit",
                                &[
                                    ("val", &yields.pollution.to_string()),
                                    ("limit", &yields.pollution_limit.to_string()),
                                ],
                            ),
                            poll_color,
                            poll_tip.as_deref(),
                        );
                    }
                    // M84: Ökopolis-Ausbau & Gaia-Synthese
                    let res = &engine.state().empire.research;
                    let cr = engine.state().empire.credits;
                    if !colony.is_ecopolis
                        && res.is_unlocked(&moo_core::TechId("ecopolis_project".to_string()))
                    {
                        ui.separator();
                        if ui
                            .add_enabled(cr >= 250, egui::Button::new(i18n.t("planet_screen.ecopolis_btn")).small())
                            .clicked()
                        {
                            command = Some(GameCommand::UpgradeToEcopolis {
                                colony_id: colony.id,
                            });
                        }
                    }
                    if overview.biome != moo_core::Biome::Gaia
                        && res.is_unlocked(&moo_core::TechId("gaia_synthesis".to_string()))
                    {
                        ui.separator();
                        if ui
                            .add_enabled(cr >= 200, egui::Button::new(i18n.t("planet_screen.gaia_btn")).small())
                            .clicked()
                        {
                            command = Some(GameCommand::SynthesizeGaia {
                                colony_id: colony.id,
                            });
                        }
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
        ui.add_space(6.0);

        // M32: Planeten-Oberfläche & Gebäude-Panorama (obere Hälfte)
        if let Some(pano_cmd) =
            draw_planet_panorama(ui, engine, sprites, i18n, &overview, colony, layout.is_mobile)
        {
            command = Some(pano_cmd);
        }

        ui.add_space(6.0);

        // M122: Ausgewogenes 2-Spalten-Dashboard (Desktop: Links Bevölkerung & Fokus,
        // Rechts Bauqueue + Kolonie-Edikte + kompaktes Gebäude-Grid; keine leere rechte Spalte).
        let body_height = (ui.available_height() - 4.0).max(180.0);
        if layout.is_mobile {
            ScrollArea::vertical()
                .id_salt("planet_screen_mobile_scroll")
                .show(ui, |ui| {
                    if let Some(cmd) = draw_queue_card(
                        ui,
                        engine,
                        sprites,
                        i18n,
                        colony,
                        &mut active_modal,
                    ) {
                        command = Some(cmd);
                    }
                    ui.add_space(8.0);
                    if let Some(cmd) = draw_population_and_focus_card(ui, engine, i18n, colony) {
                        command = Some(cmd);
                    }
                    ui.add_space(8.0);
                    if let Some(cmd) = draw_colony_edicts_card(ui, engine, i18n, colony) {
                        command = Some(cmd);
                    }
                    if !colony.buildings.is_empty() {
                        ui.add_space(8.0);
                        draw_built_structures_card(ui, engine, sprites, i18n, colony);
                    }
                });
        } else {
            ui.columns(2, |columns| {
                // Linke Spalte: Bevölkerung, Arbeiter-Fokus, Auto-Verwalter & Sammelpunkt
                columns[0].set_min_height(body_height);
                ScrollArea::vertical()
                    .id_salt("planet_screen_left")
                    .show(&mut columns[0], |ui| {
                        if let Some(cmd) = draw_population_and_focus_card(ui, engine, i18n, colony) {
                            command = Some(cmd);
                        }
                    });

                // Rechte Spalte: Bauschleife + Kolonie-Edikte + kompaktes 2-Spalten-Gebäude-Grid
                columns[1].set_min_height(body_height);
                ScrollArea::vertical()
                    .id_salt("planet_screen_right")
                    .show(&mut columns[1], |ui| {
                        if let Some(cmd) = draw_queue_card(
                            ui,
                            engine,
                            sprites,
                            i18n,
                            colony,
                            &mut active_modal,
                        ) {
                            command = Some(cmd);
                        }
                        ui.add_space(8.0);
                        if let Some(cmd) = draw_colony_edicts_card(ui, engine, i18n, colony) {
                            command = Some(cmd);
                        }
                        if !colony.buildings.is_empty() {
                            ui.add_space(8.0);
                            draw_built_structures_card(ui, engine, sprites, i18n, colony);
                        }
                    });
            });
        }
    });

    // M121: Separate Baumenü-Overlays (Gebäude-Baumenü & Schiffs-/Werft-Menü)
    match active_modal {
        PlanetBuildModal::None => {}
        PlanetBuildModal::Buildings => {
            if let Some(cmd) = draw_building_menu_modal(
                ctx,
                engine,
                sprites,
                i18n,
                colony,
                &overview.planet_name,
                &layout,
                &mut active_modal,
            ) {
                command = Some(cmd);
            }
        }
        PlanetBuildModal::Ships => {
            if let Some(cmd) = draw_ship_menu_modal(
                ctx,
                engine,
                sprites,
                i18n,
                colony,
                &overview.planet_name,
                &layout,
                &mut active_modal,
            ) {
                command = Some(cmd);
            }
        }
    }

    if close_clicked || !window_open {
        active_modal = PlanetBuildModal::None;
    }
    ctx.data_mut(|d| d.insert_temp(modal_id, active_modal));

    if close_clicked || !window_open {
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

    modern_card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(i18n.t("planet_screen.section.population"))
                    .strong()
                    .size(14.5)
                    .color(Color32::from_rgb(135, 215, 255)),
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
                        if ui.small_button(format!("-> {name}")).clicked() {
                            cmd = Some(GameCommand::TransferColonist {
                                from_colony: colony.id,
                                to_colony: dst.id,
                            });
                        }
                    }
                });
            }
        }

        // M41: Auto-Verwalter & Flotten-Sammelpunkt
        ui.add_space(8.0);
        ui.separator();
        ui.label(
            RichText::new(i18n.t("colony.auto_build.heading"))
                .small()
                .strong(),
        );
        ui.horizontal_wrapped(|ui| {
            for mode in ColonyAutoBuild::all() {
                let label = match mode {
                    ColonyAutoBuild::Manual => i18n.t("colony.auto_build.manual"),
                    ColonyAutoBuild::Balanced => i18n.t("colony.auto_build.balanced"),
                    ColonyAutoBuild::Research => i18n.t("colony.auto_build.research"),
                    ColonyAutoBuild::Industry => i18n.t("colony.auto_build.industry"),
                    ColonyAutoBuild::Growth => i18n.t("colony.auto_build.growth"),
                };
                if ui
                    .selectable_label(colony.auto_build == mode, label)
                    .clicked()
                    && colony.auto_build != mode
                {
                    cmd = Some(GameCommand::SetColonyAutoBuild {
                        colony_id: colony.id,
                        mode,
                    });
                }
            }
        });

        ui.add_space(4.0);
        let rally_label = colony
            .rally_point
            .and_then(|sid| engine.state().galaxy.system(sid))
            .map_or_else(
                || i18n.t("colony.rally.none").to_string(),
                |s| s.name.clone(),
            );
        ui.horizontal(|ui| {
            ui.label(RichText::new(i18n.t("colony.rally.label")).small().strong());
            egui::ComboBox::from_id_salt(("colony_rally_combo", colony.id.0))
                .selected_text(rally_label)
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(colony.rally_point.is_none(), i18n.t("colony.rally.none"))
                        .clicked()
                        && colony.rally_point.is_some()
                    {
                        cmd = Some(GameCommand::SetRallyPoint {
                            colony_id: colony.id,
                            target_system: None,
                        });
                    }
                    for sys in &engine.state().galaxy.systems {
                        if engine.state().is_explored(sys.id)
                            && engine.is_system_in_player_fuel_range(sys.id)
                        {
                            let selected = colony.rally_point == Some(sys.id);
                            if ui.selectable_label(selected, &sys.name).clicked() && !selected {
                                cmd = Some(GameCommand::SetRallyPoint {
                                    colony_id: colony.id,
                                    target_system: Some(sys.id),
                                });
                            }
                        }
                    }
                });
        });
    });

    cmd
}

/// M122: Eigene, modern gerahmte Kolonie-Edikte-Karte (rechts unter der Bauqueue für 50/50-Balance).
fn draw_colony_edicts_card(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    i18n: &I18n,
    colony: &Colony,
) -> Option<GameCommand> {
    let mut cmd = None;
    let turn = engine.state().turn;
    let cd_left = colony.edict_cooldown_until.saturating_sub(turn);

    modern_card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(i18n.t("colony.edicts.heading"))
                    .strong()
                    .size(14.5)
                    .color(Color32::from_rgb(135, 215, 255)),
            );
            if cd_left > 0 {
                ui.colored_label(
                    Color32::from_rgb(245, 190, 95),
                    RichText::new(i18n.tf(
                        "colony.edicts.cooldown",
                        &[("turns", &cd_left.to_string())],
                    ))
                    .small(),
                );
            }
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 5.0);
            for edict in moo_core::ColonyEdict::ALL {
                let active = colony.active_edicts.contains(&edict);
                let name_key = format!("colony.edict.{}", edict.key());
                let tip_key = format!("colony.edict.{}_tip", edict.key());
                let resp = ui
                    .add_enabled(
                        cd_left == 0,
                        egui::Button::new(RichText::new(i18n.t(&name_key)).small())
                            .selected(active),
                    )
                    .on_hover_text(i18n.t(&tip_key));
                if resp.clicked() {
                    cmd = Some(GameCommand::ToggleColonyEdict {
                        colony_id: colony.id,
                        edict,
                    });
                }
            }
        });
    });

    cmd
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BuildingSlotZone {
    Orbit,
    Horizon,
    Midground,
    Surface,
}

fn building_slot_zone(id: &moo_core::BuildingId) -> BuildingSlotZone {
    match id.as_str() {
        "orbital_shipyard"
        | "star_base"
        | "star_fortress"
        | "artemis_system_net"
        | "planetary_shield_gen"
        | "grand_shipyard"
        | "eternal_shipyard"
        | "free_trade_port"
        | "orbital_space_elevator" => BuildingSlotZone::Orbit,
        "research_lab"
        | "supercomputer"
        | "quantum_institute"
        | "missile_base"
        | "fusion_plant"
        | "deep_space_observatory"
        | "deep_space_sensor_array"
        | "subspace_jammer"
        | "planetary_flak_battery"
        | "weather_control_net"
        | "solar_array"
        | "fusion_reactor"
        | "antimatter_plant"
        | "singularity_power_core"
        | "singular_reactor" => BuildingSlotZone::Horizon,
        "automated_factory"
        | "robo_miner_plant"
        | "hydroponic_farm"
        | "soil_enrichment"
        | "pollution_processor"
        | "hydroponic_tower"
        | "algae_bioreactor"
        | "geothermal_plant"
        | "automated_foundry"
        | "nano_assembly_hall"
        | "robotic_manufacturing"
        | "gravity_forge"
        | "eco_filter"
        | "nuclear_waste_disposal"
        | "atmosphere_purifier"
        | "recycling_complex" => BuildingSlotZone::Midground,
        _ => BuildingSlotZone::Surface,
    }
}

fn biome_panorama_palette(biome: moo_core::Biome) -> (Color32, Color32, Color32) {
    use moo_core::Biome;
    match biome {
        Biome::Gaia => (
            Color32::from_rgb(16, 44, 82),
            Color32::from_rgb(38, 128, 72),
            Color32::from_rgb(52, 155, 84),
        ),
        Biome::Terran => (
            Color32::from_rgb(18, 40, 78),
            Color32::from_rgb(44, 112, 68),
            Color32::from_rgb(62, 134, 78),
        ),
        Biome::Ocean => (
            Color32::from_rgb(14, 36, 76),
            Color32::from_rgb(24, 82, 145),
            Color32::from_rgb(32, 108, 175),
        ),
        Biome::Swamp => (
            Color32::from_rgb(24, 42, 40),
            Color32::from_rgb(56, 88, 52),
            Color32::from_rgb(70, 104, 58),
        ),
        Biome::Desert | Biome::Arid => (
            Color32::from_rgb(42, 32, 54),
            Color32::from_rgb(148, 108, 58),
            Color32::from_rgb(176, 134, 74),
        ),
        Biome::Tundra => (
            Color32::from_rgb(20, 34, 62),
            Color32::from_rgb(122, 154, 178),
            Color32::from_rgb(154, 184, 206),
        ),
        Biome::Toxic => (
            Color32::from_rgb(28, 44, 26),
            Color32::from_rgb(92, 118, 44),
            Color32::from_rgb(112, 142, 52),
        ),
        Biome::Radiated => (
            Color32::from_rgb(48, 22, 38),
            Color32::from_rgb(116, 56, 72),
            Color32::from_rgb(138, 68, 86),
        ),
        Biome::Barren => (
            Color32::from_rgb(14, 18, 30),
            Color32::from_rgb(76, 80, 92),
            Color32::from_rgb(96, 100, 112),
        ),
    }
}

/// Berechneter Platzierungs-Slot für ein Gebäude auf der Planetenoberfläche (M53).
#[derive(Debug, Clone)]
struct PlacedBuildingSlot {
    building_id: moo_core::BuildingId,
    zone: BuildingSlotZone,
    center: egui::Pos2,
    size_px: f32,
}

/// Berechnet organische, tiefengestaffelte Panorama-Slots über 4 Landschaftsebenen (M78):
/// Orbit/Himmel, Hintergrund-Horizont, Mittelgrund und Vordergrund – perspektivisch skaliert
/// und garantiert 2D-überlappungsfrei auf Desktop und Mobile.
fn compute_building_slots(
    buildings: &[moo_core::BuildingId],
    canvas_rect: egui::Rect,
    _split_y: f32,
    is_mobile: bool,
) -> Vec<PlacedBuildingSlot> {
    let mut orbit_blds = Vec::new();
    let mut horizon_blds = Vec::new();
    let mut midground_blds = Vec::new();
    let mut surface_blds = Vec::new();
    for bid in buildings {
        match building_slot_zone(bid) {
            BuildingSlotZone::Orbit => orbit_blds.push(bid.clone()),
            BuildingSlotZone::Horizon => horizon_blds.push(bid.clone()),
            BuildingSlotZone::Midground => midground_blds.push(bid.clone()),
            BuildingSlotZone::Surface => surface_blds.push(bid.clone()),
        }
    }

    let h = canvas_rect.height().max(120.0);
    let base_px = if is_mobile { 32.0_f32 } else { 54.0_f32 };
    let min_gap = if is_mobile { 4.0_f32 } else { 10.0_f32 };
    let side_pad = if is_mobile { 10.0_f32 } else { 24.0_f32 };
    let usable_w = (canvas_rect.width() - side_pad * 2.0).max(32.0);

    // 4 klar getrennte Tiefenebenen mit perspektivischer Skalierung & sanfter Landschafts-Welle:
    // (zone, y_band_center_norm, y_wave_amp_norm, depth_scale, x_phase_offset, items)
    let layers = [
        (
            BuildingSlotZone::Orbit,
            0.13_f32,
            0.025_f32,
            0.78_f32,
            0.0_f32,
            orbit_blds,
        ),
        (
            BuildingSlotZone::Horizon,
            0.38_f32,
            0.024_f32,
            0.74_f32,
            0.35_f32,
            horizon_blds,
        ),
        (
            BuildingSlotZone::Midground,
            0.62_f32,
            0.024_f32,
            0.88_f32,
            -0.30_f32,
            midground_blds,
        ),
        (
            BuildingSlotZone::Surface,
            0.86_f32,
            0.018_f32,
            1.02_f32,
            0.20_f32,
            surface_blds,
        ),
    ];

    // Maximale vertikale Bandhöhe pro Ebene, damit benachbarte Ebenen sich niemals vertikal schneiden.
    let band_max_h = (h * 0.21).max(22.0);
    let max_per_layer = (((usable_w + min_gap) / (20.0 + min_gap)).floor() as usize).max(1);
    let mut placed = Vec::with_capacity(buildings.len().min(max_per_layer * 4));

    for (zone, y_norm, wave_amp, depth_scale, phase_offset, mut items) in layers {
        if items.len() > max_per_layer {
            items.truncate(max_per_layer);
        }
        let count = items.len();
        if count == 0 {
            continue;
        }
        let target_px = (base_px * depth_scale).min(band_max_h);
        let max_slot_w = ((usable_w - min_gap * (count.saturating_sub(1) as f32)) / count as f32)
            .clamp(20.0, target_px);
        let size_px = max_slot_w.min(target_px).floor().max(20.0);
        let half = size_px * 0.5;

        let step = if count == 1 {
            0.0
        } else {
            ((usable_w - size_px) / (count as f32 - 1.0)).min(size_px * 2.45)
        };
        let total_span = step * (count.saturating_sub(1) as f32) + size_px;
        let max_shift = ((usable_w - total_span) * 0.5).max(0.0);
        let shift_px = (phase_offset * size_px * 0.55).clamp(-max_shift, max_shift);
        let start_x = canvas_rect.center().x - total_span * 0.5 + half + shift_px;

        let band_center_y = canvas_rect.min.y + h * y_norm;
        let max_wave = ((band_max_h - size_px) * 0.45).max(0.0).min(h * wave_amp);

        for (idx, bid) in items.into_iter().enumerate() {
            let cx = (start_x + idx as f32 * step)
                .clamp(
                    canvas_rect.min.x + side_pad + half,
                    canvas_rect.max.x - side_pad - half,
                )
                .round();
            // Organische Höhenvariation (leichte Bogen-/Hügellinie je Gebäude-Index)
            let wave = if count <= 1 {
                0.0
            } else {
                let t = (idx as f32 / (count as f32 - 1.0)) * std::f32::consts::PI;
                let dir = if idx % 2 == 0 { -1.0 } else { 0.85 };
                (t.sin() * 0.65 + dir * 0.35) * max_wave
            };
            let cy = (band_center_y + wave)
                .clamp(
                    canvas_rect.min.y + half + 2.0,
                    canvas_rect.max.y - half - 2.0,
                )
                .round();
            placed.push(PlacedBuildingSlot {
                building_id: bid,
                zone,
                center: egui::Pos2::new(cx, cy),
                size_px,
            });
        }
    }

    // Maler-Reihenfolge: von hinten (kleines y) nach vorne (großes y)
    placed.sort_by(|a, b| a.center.y.total_cmp(&b.center.y));
    placed
}

/// Gekapselte Slot-Zeichenfunktion für ein Gebäude in der Planeten-Landschaft (M32/M33/M53).
/// Zeichnet Bau-Plattform, Bodenschatten, Pixelart-Sprite sowie Hover-/Auswahl-Highlight.
#[allow(clippy::too_many_arguments)]
fn draw_building_slot(
    painter: &egui::Painter,
    sprites: &SpriteAtlas,
    building_id: &moo_core::BuildingId,
    zone: BuildingSlotZone,
    center: egui::Pos2,
    size_px: f32,
    hovered: bool,
    selected: bool,
) -> egui::Rect {
    let px = size_px.max(22.0);
    let snapped = egui::Pos2::new(center.x.round(), center.y.round());
    let slot_rect = egui::Rect::from_center_size(snapped, Vec2::splat(px));

    // Bodenschatten für Landschaftsgebäude, subtiler Orbit-Ring für Raumstationen (M78)
    if zone == BuildingSlotZone::Orbit {
        painter.circle_stroke(
            snapped,
            px * 0.54,
            egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(110, 210, 255, 55)),
        );
    } else {
        let shadow_alpha = match zone {
            BuildingSlotZone::Horizon => 85,
            BuildingSlotZone::Midground => 115,
            BuildingSlotZone::Surface => 140,
            BuildingSlotZone::Orbit => 0,
        };
        let pad_rect = egui::Rect::from_center_size(
            egui::Pos2::new(snapped.x, slot_rect.max.y - 2.0),
            Vec2::new(px * 0.88, (px * 0.20).max(5.0)),
        );
        painter.rect_filled(
            pad_rect,
            px * 0.22,
            Color32::from_rgba_unmultiplied(10, 14, 24, shadow_alpha),
        );
    }

    if let Some(tex) = sprites.building(building_id) {
        let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0));
        painter.image(tex.id(), slot_rect, uv, Color32::WHITE);
    } else {
        painter.rect_filled(slot_rect.shrink(4.0), 3.0, Color32::from_rgb(140, 185, 225));
    }

    if selected {
        painter.rect_stroke(
            slot_rect.expand(2.0),
            2.0,
            egui::Stroke::new(2.0_f32, Color32::from_rgb(255, 220, 90)),
            egui::StrokeKind::Outside,
        );
    } else if hovered {
        painter.rect_filled(
            slot_rect,
            2.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 28),
        );
        painter.rect_stroke(
            slot_rect.expand(1.0),
            2.0,
            egui::Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(210, 240, 255, 230)),
            egui::StrokeKind::Outside,
        );
    }

    slot_rect
}

/// Zeichnet das visuelle Planeten-Panorama mit Pixelart-Biom-Hintergrund und großzügiger Bau-Terrasse (M32/M33/M53).
fn draw_planet_panorama(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    overview: &moo_core::ColonyOverview,
    colony: &Colony,
    is_mobile: bool,
) -> Option<GameCommand> {
    let mut cmd = None;
    let sel_key = egui::Id::new(("panorama_selected_bld", colony.id.0));
    let mut selected_bld: Option<moo_core::BuildingId> = ui
        .ctx()
        .data(|d| d.get_temp::<Option<moo_core::BuildingId>>(sel_key))
        .unwrap_or(None);

    // Bereinigen, falls Gebäude abgerissen wurde
    if let Some(ref bid) = selected_bld {
        if !colony.buildings.contains(bid) {
            selected_bld = None;
        }
    }

    // M53: Großzügige Gesamtfläche = oberes Biom-Panorama + untere Kolonie-Bauterrasse
    let canvas_h = if is_mobile { 204.0 } else { 332.0 };
    let pano_h = if is_mobile { 116.0 } else { 196.0 };
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), canvas_h), egui::Sense::click());
    let painter = ui.painter_at(rect);
    let split_y = (rect.min.y + pano_h).round();
    let pano_rect = egui::Rect::from_min_max(rect.min, egui::Pos2::new(rect.max.x, split_y));
    let terrace_rect = egui::Rect::from_min_max(egui::Pos2::new(rect.min.x, split_y), rect.max);
    let (sky_col, hill_col, ground_col) = biome_panorama_palette(overview.biome);

    // 1. Pixelart-Biom-Panorama im oberen Bereich (640x240 NEAREST) mit prozeduralem Fallback
    if let Some(pano_tex) = sprites.biome_panorama(overview.biome) {
        let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0));
        painter.image(pano_tex.id(), pano_rect, uv, Color32::WHITE);
    } else {
        let horizon_y = pano_rect.min.y + pano_rect.height() * 0.56;
        painter.rect_filled(pano_rect, 4.0, sky_col);
        for i in 0..24_u32 {
            let h = i.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let sx = pano_rect.min.x + ((h & 0xFFFF) as f32 / 65535.0) * pano_rect.width();
            let sy =
                pano_rect.min.y + (((h >> 16) & 0xFFFF) as f32 / 65535.0) * (pano_rect.height() * 0.45);
            painter.circle_filled(
                egui::Pos2::new(sx, sy),
                1.1_f32,
                Color32::from_rgba_unmultiplied(230, 240, 255, 130),
            );
        }
        for hill_i in 0..5 {
            let hx = pano_rect.min.x + pano_rect.width() * (0.1 + hill_i as f32 * 0.21);
            let hr = pano_rect.height() * (0.34 + (hill_i % 2) as f32 * 0.08);
            painter.circle_filled(egui::Pos2::new(hx, horizon_y + hr * 0.35), hr, hill_col);
        }
        let ground_rect =
            egui::Rect::from_min_max(egui::Pos2::new(pano_rect.min.x, horizon_y), pano_rect.max);
        painter.rect_filled(ground_rect, 0.0, ground_col);
    }

    // 1a. Großzügige, nahtlos an das Biom angepasste Kolonie-Bauterrasse im Vordergrund (M53)
    let dark_ground = Color32::from_rgb(
        (f32::from(ground_col.r()) * 0.52) as u8,
        (f32::from(ground_col.g()) * 0.52) as u8,
        (f32::from(ground_col.b()) * 0.56) as u8,
    );
    let mid_ground = Color32::from_rgb(
        (f32::from(ground_col.r()) * 0.40) as u8,
        (f32::from(ground_col.g()) * 0.40) as u8,
        (f32::from(ground_col.b()) * 0.45) as u8,
    );
    let deep_ground = Color32::from_rgb(
        (f32::from(ground_col.r()) * 0.28) as u8,
        (f32::from(ground_col.g()) * 0.28) as u8,
        (f32::from(ground_col.b()) * 0.34) as u8,
    );
    let th = terrace_rect.height();
    painter.rect_filled(
        egui::Rect::from_min_max(
            terrace_rect.min,
            egui::Pos2::new(terrace_rect.max.x, terrace_rect.min.y + th * 0.42),
        ),
        0.0,
        dark_ground,
    );
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::Pos2::new(terrace_rect.min.x, terrace_rect.min.y + th * 0.42),
            egui::Pos2::new(terrace_rect.max.x, terrace_rect.min.y + th * 0.76),
        ),
        0.0,
        mid_ground,
    );
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::Pos2::new(terrace_rect.min.x, terrace_rect.min.y + th * 0.76),
            terrace_rect.max,
        ),
        0.0,
        deep_ground,
    );

    // Weicher Übergang zwischen Panorama-Unterkante und Bauterrasse
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::Pos2::new(rect.min.x, split_y - 12.0),
            egui::Pos2::new(rect.max.x, split_y + 4.0),
        ),
        0.0,
        Color32::from_rgba_unmultiplied(dark_ground.r(), dark_ground.g(), dark_ground.b(), 155),
    );

    // 1b. Dezente Kolonie-Siedlungslichter am Panorama-Horizont (M47)
    let hab_count = (colony.population as usize).clamp(1, 12);
    let skyline_y = split_y - 10.0;
    for i in 0..hab_count {
        let frac = (i as f32 + 0.5) / (hab_count as f32);
        let hx = (rect.min.x + 56.0 + frac * (rect.width() - 112.0).max(24.0)).round();
        let tw = if is_mobile { 6.0 } else { 9.0 };
        let th_dome = if is_mobile {
            6.0 + ((i * 5) % 5) as f32
        } else {
            9.0 + ((i * 7) % 8) as f32
        };
        let hy = (skyline_y + ((i % 3) as f32 - 1.0) * 2.5).round();
        let dome_r = tw * 0.45;
        painter.circle_filled(
            egui::Pos2::new(hx, hy - th_dome * 0.4),
            dome_r,
            Color32::from_rgba_unmultiplied(125, 205, 235, 155),
        );
        let base = egui::Rect::from_min_max(
            egui::Pos2::new(hx - tw * 0.5, hy - th_dome * 0.4),
            egui::Pos2::new(hx + tw * 0.5, hy),
        );
        painter.rect_filled(base, 1.0, Color32::from_rgba_unmultiplied(48, 62, 86, 205));
        painter.rect_filled(
            egui::Rect::from_min_size(egui::Pos2::new(hx - 2.0, hy - 3.0), Vec2::new(4.0, 2.0)),
            0.0,
            Color32::from_rgb(252, 226, 132),
        );
    }

    // Außenrahmen um das gesamte Planeten-Canvas
    painter.rect_stroke(
        rect,
        4.0,
        egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(120, 145, 180, 110)),
        egui::StrokeKind::Inside,
    );

    // Namensplakette oben links + Gebäudezähler oben rechts
    let badge_text = format!(
        "{}  |  Pop {}/{}",
        overview.planet_name, colony.population, colony.max_population
    );
    let badge_rect = egui::Rect::from_min_size(
        egui::Pos2::new(rect.min.x + 8.0, rect.min.y + 7.0),
        Vec2::new(
            (badge_text.len() as f32 * 6.8 + 16.0).min(rect.width() * 0.62),
            20.0,
        ),
    );
    painter.rect_filled(
        badge_rect,
        3.0,
        Color32::from_rgba_unmultiplied(10, 15, 28, 195),
    );
    painter.rect_stroke(
        badge_rect,
        3.0,
        egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(110, 165, 215, 130)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        egui::Pos2::new(badge_rect.min.x + 8.0, badge_rect.center().y),
        egui::Align2::LEFT_CENTER,
        badge_text,
        egui::FontId::proportional(11.5),
        Color32::from_rgb(215, 235, 255),
    );

    let bld_count_text = format!(
        "{}: {}/{}",
        i18n.t("colony.buildings.built"),
        colony.buildings.len(),
        engine.db().buildings.len()
    );
    let count_w = (bld_count_text.len() as f32 * 6.2 + 16.0).min(rect.width() * 0.34);
    let count_rect = egui::Rect::from_min_size(
        egui::Pos2::new(rect.max.x - count_w - 8.0, rect.min.y + 7.0),
        Vec2::new(count_w, 20.0),
    );
    painter.rect_filled(
        count_rect,
        3.0,
        Color32::from_rgba_unmultiplied(10, 15, 28, 195),
    );
    painter.rect_stroke(
        count_rect,
        3.0,
        egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(110, 165, 215, 130)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        count_rect.center(),
        egui::Align2::CENTER_CENTER,
        bld_count_text,
        egui::FontId::proportional(10.5),
        Color32::from_rgb(195, 225, 255),
    );

    // 2. Gebaute Gebäude überlappungsfrei auf Orbit & 2-reihige Bau-Terrassen verteilen (M53)
    let slots = compute_building_slots(&colony.buildings, rect, split_y, is_mobile);
    let show_inline_labels = !is_mobile && slots.len() <= 10;

    let hover_pos = response.hover_pos();
    let click_pos = if response.clicked() {
        response.interact_pointer_pos()
    } else {
        None
    };

    for slot in &slots {
        let hit_rect = egui::Rect::from_center_size(slot.center, Vec2::splat(slot.size_px));
        let is_hovered = hover_pos.is_some_and(|hp| hit_rect.contains(hp));
        let is_sel = selected_bld.as_ref() == Some(&slot.building_id);
        let slot_rect = draw_building_slot(
            &painter,
            sprites,
            &slot.building_id,
            slot.zone,
            slot.center,
            slot.size_px,
            is_hovered,
            is_sel,
        );

        // Kompaktes Namensschild unter dem Gebäude (bei Hover/Auswahl oder <= 10 Gebäuden auf Desktop)
        if is_hovered || is_sel || show_inline_labels {
            if let Some(def) = engine.db().building(&slot.building_id) {
                let raw_name = i18n.building_name(def);
                let short_name: String = if !is_hovered && !is_sel && raw_name.chars().count() > 14
                {
                    let mut s: String = raw_name.chars().take(13).collect();
                    s.push('.');
                    s
                } else {
                    raw_name.to_string()
                };
                let label_w = (short_name.chars().count() as f32 * 5.6 + 8.0)
                    .min(rect.width() * 0.28)
                    .max(36.0);
                let label_y = (slot_rect.max.y + 7.0).min(rect.max.y - 8.0);
                let label_rect = egui::Rect::from_center_size(
                    egui::Pos2::new(
                        slot.center
                            .x
                            .clamp(rect.min.x + label_w * 0.5 + 4.0, rect.max.x - label_w * 0.5 - 4.0),
                        label_y,
                    ),
                    Vec2::new(label_w, 13.0),
                );
                let bg_alpha = if is_hovered || is_sel { 225 } else { 165 };
                painter.rect_filled(
                    label_rect,
                    2.0,
                    Color32::from_rgba_unmultiplied(8, 12, 22, bg_alpha),
                );
                let txt_col = if is_sel {
                    Color32::from_rgb(255, 225, 110)
                } else if is_hovered {
                    Color32::WHITE
                } else {
                    Color32::from_rgb(205, 220, 240)
                };
                painter.text(
                    label_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    short_name,
                    egui::FontId::proportional(9.5),
                    txt_col,
                );
            }
        }

        if is_hovered {
            if let Some(def) = engine.db().building(&slot.building_id) {
                egui::show_tooltip_at_pointer(
                    ui.ctx(),
                    ui.layer_id(),
                    egui::Id::new(("pano_bld_tip", slot.building_id.as_str())),
                    |ui| {
                        ui.label(RichText::new(i18n.building_name(def)).strong());
                        ui.weak(building_bonus_summary(def, i18n));
                        ui.small(i18n.t("panorama.click_hint"));
                    },
                );
            }
        }
        if let Some(cp) = click_pos {
            if slot_rect.contains(cp) {
                selected_bld = if is_sel {
                    None
                } else {
                    Some(slot.building_id.clone())
                };
            }
        }
    }

    if colony.buildings.is_empty() {
        painter.text(
            terrace_rect.center(),
            egui::Align2::CENTER_CENTER,
            i18n.t("panorama.empty_hint"),
            egui::FontId::proportional(12.0),
            Color32::from_rgba_unmultiplied(220, 232, 248, 195),
        );
    }

    // Detail- & Abriss-Leiste für das ausgewählte Gebäude im Panorama
    if let Some(bid) = selected_bld.clone() {
        if let Some(def) = engine.db().building(&bid) {
            let refund = (def.cost / 2).max(5);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(i18n.building_name(def)).strong());
                ui.weak(building_bonus_summary(def, i18n));
                let btn = i18n.tf("panorama.btn_demolish", &[("refund", &refund.to_string())]);
                if ui
                    .button(RichText::new(btn).color(Color32::from_rgb(255, 130, 130)))
                    .clicked()
                {
                    cmd = Some(GameCommand::DemolishBuilding {
                        colony_id: colony.id,
                        building_id: bid.clone(),
                    });
                    selected_bld = None;
                }
            });
        }
    }

    ui.ctx().data_mut(|d| d.insert_temp(sel_key, selected_bld));
    cmd
}

fn draw_built_structures_card(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    colony: &Colony,
) {
    modern_card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(format!(
                "{} ({})",
                i18n.t("colony.buildings.built"),
                colony.buildings.len()
            ))
            .strong()
            .size(14.5)
            .color(Color32::from_rgb(135, 215, 255)),
        );
        ui.add_space(5.0);

        if colony.buildings.is_empty() {
            ui.weak(i18n.t("planet_screen.no_buildings"));
        } else {
            // M122: Kompaktes 2-Spalten-Kachel-Grid statt langer vertikaler Liste
            for pair in colony.buildings.chunks(2) {
                ui.columns(2, |cols| {
                    for (ci, building_id) in pair.iter().enumerate() {
                        if let Some(def) = engine.db().building(building_id) {
                            let tip = building_bonus_summary(def, i18n);
                            egui::Frame::NONE
                                .fill(Color32::from_rgb(22, 31, 50))
                                .corner_radius(5.0)
                                .inner_margin(egui::Margin::same(5))
                                .show(&mut cols[ci], |ui| {
                                    ui.horizontal(|ui| {
                                        if let Some(tex) = sprites.building(building_id) {
                                            ui.add(egui::Image::new((tex.id(), Vec2::splat(26.0))));
                                        }
                                        ui.vertical(|ui| {
                                            ui.label(
                                                RichText::new(i18n.building_name(def))
                                                    .small()
                                                    .strong(),
                                            );
                                            ui.label(
                                                RichText::new(&tip)
                                                    .size(10.0)
                                                    .color(Color32::from_rgb(155, 185, 215)),
                                            );
                                        });
                                    });
                                })
                                .response
                                .on_hover_text(i18n.building_desc(def));
                        }
                    }
                });
                ui.add_space(4.0);
            }
        }
    });
}

fn draw_queue_card(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    colony: &Colony,
    active_modal: &mut PlanetBuildModal,
) -> Option<GameCommand> {
    let mut cmd = None;

    modern_card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(i18n.t("colony.queue.heading"))
                    .strong()
                    .size(14.5)
                    .color(Color32::from_rgb(135, 215, 255)),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(egui::Button::new(
                        RichText::new(i18n.t("planet_screen.btn_open_ships"))
                            .strong()
                            .color(Color32::from_rgb(130, 220, 255)),
                    ))
                    .clicked()
                {
                    *active_modal = PlanetBuildModal::Ships;
                }
                if ui
                    .add(egui::Button::new(
                        RichText::new(i18n.t("planet_screen.btn_open_buildings"))
                            .strong()
                            .color(Color32::from_rgb(145, 235, 165)),
                    ))
                    .clicked()
                {
                    *active_modal = PlanetBuildModal::Buildings;
                }
            });
        });
        ui.add_space(6.0);

        let queue_len = colony.build_queue.len();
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
                            i18n.tf(
                                "colony.queue.ship_prefix",
                                &[("name", &i18n.display_ship_name(&design.name))],
                            ),
                            design.cost,
                        ),
                        None => continue,
                    },
                    BuildTarget::Freighter => (
                        i18n.t("planet_screen.freighter_build").to_string(),
                        FREIGHTER_BUILD_COST,
                    ),
                    BuildTarget::Terraform => (
                        i18n.t("planet_screen.terraform_build").to_string(),
                        TERRAFORM_BUILD_COST,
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
                    if let BuildTarget::Building(id) = &item.target {
                        if let Some(tex) = sprites.building(id) {
                            ui.add(egui::Image::new((tex.id(), Vec2::splat(32.0))));
                        }
                    } else if let BuildTarget::Ship(id) = &item.target {
                        if let Some(design) = engine.state().ship_design(*id) {
                            if let Some(tex) = sprites.ship(&design.hull_id, false) {
                                ui.add(egui::Image::new((tex.id(), Vec2::splat(34.0))));
                            }
                        }
                    }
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
                        if idx + 1 < queue_len
                            && ui.small_button(i18n.t("planet_screen.queue_down")).clicked()
                        {
                            cmd = Some(GameCommand::ReorderBuildQueue {
                                colony_id: colony.id,
                                from: idx,
                                to: idx + 1,
                            });
                        }
                        if idx > 0 && ui.small_button(i18n.t("planet_screen.queue_up")).clicked() {
                            cmd = Some(GameCommand::ReorderBuildQueue {
                                colony_id: colony.id,
                                from: idx,
                                to: idx - 1,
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
            let terraform_unlocked = engine
                .state()
                .empire
                .research
                .is_unlocked(&TechId(TERRAFORM_TECH_ID.to_string()));
            let next_biome = engine
                .state()
                .galaxy
                .planet(colony.planet_id)
                .and_then(|p| next_terraform_biome(p.biome));
            let already_terraforming = colony
                .build_queue
                .iter()
                .any(|q| matches!(q.target, BuildTarget::Terraform));
            if let Some(target_biome) = next_biome {
                let label = format!(
                    "{} -> {} ({TERRAFORM_BUILD_COST} P)",
                    i18n.t("planet_screen.terraform_build"),
                    i18n.biome(target_biome)
                );
                if ui
                    .add_enabled(
                        terraform_unlocked && !already_terraforming,
                        egui::Button::new(label),
                    )
                    .clicked()
                {
                    cmd = Some(GameCommand::QueueTerraform {
                        colony_id: colony.id,
                    });
                }
            }
        });
    });

    cmd
}

/// M121: Separates Gebäude-Baumenü-Overlay mit Kategorie-Filter & „Bereits gebaute ausblenden“-Toggle.
#[allow(clippy::too_many_arguments)]
fn draw_building_menu_modal(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    colony: &Colony,
    planet_name: &str,
    layout: &UiLayout,
    active_modal: &mut PlanetBuildModal,
) -> Option<GameCommand> {
    let mut cmd = None;
    let mut open = true;
    let size = layout.modal_size(780.0, 580.0);

    egui::Window::new(i18n.tf(
        "planet_screen.building_modal_title",
        &[("planet", planet_name)],
    ))
    .id(egui::Id::new("orion_building_build_modal"))
    .open(&mut open)
    .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
    .collapsible(false)
    .resizable(false)
    .fixed_size(size)
    .show(ctx, |ui| {
        let filter_id = egui::Id::new("planet_screen_building_category_filter");
        let hide_built_id = egui::Id::new("planet_screen_hide_built_buildings");
        let mut selected_cat: Option<BuildingCategory> = ui
            .ctx()
            .data(|d| d.get_temp::<Option<BuildingCategory>>(filter_id))
            .unwrap_or(None);
        let mut hide_built: bool = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(hide_built_id))
            .unwrap_or(true);

        ui.horizontal_wrapped(|ui| {
            if ui
                .selectable_label(selected_cat.is_none(), i18n.t("colony.filter.all"))
                .clicked()
            {
                selected_cat = None;
            }
            for cat in BuildingCategory::ALL {
                let key = match cat {
                    BuildingCategory::Food => "colony.filter.food",
                    BuildingCategory::Industry => "colony.filter.industry",
                    BuildingCategory::Research => "colony.filter.research",
                    BuildingCategory::Economy => "colony.filter.economy",
                    BuildingCategory::Defense => "colony.filter.defense",
                    BuildingCategory::Wonder => "colony.filter.wonder",
                };
                if ui
                    .selectable_label(selected_cat == Some(cat), i18n.t(key))
                    .clicked()
                {
                    selected_cat = Some(cat);
                }
            }
            ui.separator();
            ui.checkbox(&mut hide_built, i18n.t("planet_screen.hide_built"));
        });
        ui.ctx().data_mut(|d| {
            d.insert_temp(filter_id, selected_cat);
            d.insert_temp(hide_built_id, hide_built);
        });
        ui.separator();

        let available_ids: std::collections::HashSet<&str> = engine
            .available_buildings_for_colony(colony.id)
            .into_iter()
            .map(|b| b.id.as_str())
            .collect();

        ScrollArea::vertical()
            .id_salt("building_modal_scroll")
            .show(ui, |ui| {
                let mut shown = 0_usize;
                for def in &engine.db().buildings {
                    if let Some(cat) = selected_cat {
                        if def.category != cat {
                            continue;
                        }
                    }
                    let tech_ok = def
                        .required_tech
                        .as_ref()
                        .is_none_or(|t| engine.state().empire.research.is_unlocked(t));
                    if !tech_ok {
                        continue;
                    }
                    let is_built = colony.buildings.contains(&def.id);
                    let is_queued = colony.build_queue.iter().any(|q| {
                        matches!(&q.target, BuildTarget::Building(id) if id == &def.id)
                    });
                    let can_build = available_ids.contains(def.id.as_str());
                    if hide_built && (is_built || (!can_build && !is_queued)) {
                        continue;
                    }
                    shown += 1;

                    let turns_text = match engine.estimated_turns_to_build(colony.id, def.cost) {
                        Some(turns) => {
                            i18n.tf("starmap.turns_short", &[("turns", &turns.to_string())])
                        }
                        None => "∞".to_string(),
                    };
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            if let Some(tex) = sprites.building(&def.id) {
                                ui.add(egui::Image::new((tex.id(), Vec2::splat(38.0))));
                            }
                            ui.vertical(|ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new(i18n.building_name(def)).strong());
                                    if def.unique_per_galaxy {
                                        ui.colored_label(
                                            Color32::from_rgb(255, 205, 85),
                                            RichText::new(format!(
                                                "[{}]",
                                                i18n.t("colony.wonder.galaxy")
                                            ))
                                            .small()
                                            .strong(),
                                        );
                                    } else if def.unique_per_empire {
                                        ui.colored_label(
                                            Color32::from_rgb(245, 215, 115),
                                            RichText::new(format!(
                                                "[{}]",
                                                i18n.t("colony.wonder.empire")
                                            ))
                                            .small()
                                            .strong(),
                                        );
                                    }
                                });
                                ui.small(i18n.building_desc(def));
                                ui.label(
                                    RichText::new(building_bonus_summary(def, i18n))
                                        .small()
                                        .color(Color32::from_rgb(135, 210, 175)),
                                );
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if is_built {
                                    ui.colored_label(
                                        Color32::from_rgb(120, 225, 150),
                                        i18n.t("planet_screen.badge_built"),
                                    );
                                } else if is_queued {
                                    ui.colored_label(
                                        Color32::from_rgb(130, 210, 255),
                                        i18n.t("planet_screen.badge_queued"),
                                    );
                                } else if can_build
                                    && ui.button(i18n.t("colony.buildings.build")).clicked()
                                {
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
                    });
                    ui.add_space(3.0);
                }
                if shown == 0 {
                    ui.weak(i18n.t("colony.buildings.all_built"));
                }
            });
    });

    if !open {
        *active_modal = PlanetBuildModal::None;
    }
    cmd
}

/// M121: Separates Schiffs- & Werft-Baumenü-Overlay mit Typ-Filter & +1/+5-Buttons.
#[allow(clippy::too_many_arguments)]
fn draw_ship_menu_modal(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    colony: &Colony,
    planet_name: &str,
    layout: &UiLayout,
    active_modal: &mut PlanetBuildModal,
) -> Option<GameCommand> {
    let mut cmd = None;
    let mut open = true;
    let size = layout.modal_size(760.0, 560.0);

    egui::Window::new(i18n.tf(
        "planet_screen.ship_modal_title",
        &[("planet", planet_name)],
    ))
    .id(egui::Id::new("orion_ship_build_modal"))
    .open(&mut open)
    .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
    .collapsible(false)
    .resizable(false)
    .fixed_size(size)
    .show(ctx, |ui| {
        let filter_id = egui::Id::new("planet_screen_ship_type_filter");
        let mut filter: ShipBuildFilter = ui
            .ctx()
            .data(|d| d.get_temp::<ShipBuildFilter>(filter_id))
            .unwrap_or(ShipBuildFilter::All);

        let has_shipyard = colony
            .buildings
            .iter()
            .any(|b| b.as_str() == "orbital_shipyard" || b.as_str() == "grand_shipyard");

        ui.horizontal_wrapped(|ui| {
            for (val, key) in [
                (ShipBuildFilter::All, "planet_screen.ship_filter.all"),
                (ShipBuildFilter::Civil, "planet_screen.ship_filter.civil"),
                (ShipBuildFilter::Escort, "planet_screen.ship_filter.escort"),
                (ShipBuildFilter::Capital, "planet_screen.ship_filter.capital"),
            ] {
                if ui.selectable_label(filter == val, i18n.t(key)).clicked() {
                    filter = val;
                }
            }
            if !has_shipyard {
                ui.separator();
                ui.colored_label(
                    Color32::from_rgb(245, 195, 95),
                    RichText::new(i18n.t("planet_screen.shipyard_hint")).small(),
                );
            }
        });
        ui.ctx().data_mut(|d| d.insert_temp(filter_id, filter));
        ui.separator();

        ScrollArea::vertical()
            .id_salt("ship_modal_scroll")
            .show(ui, |ui| {
                for design in &engine.state().ship_designs {
                    if !ship_filter_matches(&design.hull_id, filter) {
                        continue;
                    }
                    let turns_text = match engine.estimated_turns_to_build(colony.id, design.cost) {
                        Some(turns) => {
                            i18n.tf("starmap.turns_short", &[("turns", &turns.to_string())])
                        }
                        None => "∞".to_string(),
                    };
                    let hull_name = engine.db().hull(&design.hull_id).map_or_else(
                        || design.hull_id.as_str().to_string(),
                        |h| i18n.hull_name(h).to_string(),
                    );
                    let speed_str = format!("{:.0}", design.speed);

                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            if let Some(tex) = sprites.ship(&design.hull_id, false) {
                                ui.add(egui::Image::new((tex.id(), Vec2::splat(42.0))));
                            }
                            ui.vertical(|ui| {
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        RichText::new(i18n.display_ship_name(&design.name))
                                            .strong(),
                                    );
                                    ui.weak(format!("({hull_name})"));
                                });
                                ui.small(i18n.tf(
                                    "planet_screen.ship_stats_full",
                                    &[
                                        ("hp", &design.max_hp.to_string()),
                                        ("atk", &design.attack.to_string()),
                                        ("sh", &design.shields.to_string()),
                                        ("arm", &design.armor.to_string()),
                                        ("spd", &speed_str),
                                    ],
                                ));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if ui.button("+5").clicked() {
                                    cmd = Some(GameCommand::QueueShipBatch {
                                        colony_id: colony.id,
                                        design_id: design.id,
                                        count: 5,
                                    });
                                }
                                if ui.button("+1").clicked() {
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
                    });
                    ui.add_space(3.0);
                }
            });
    });

    if !open {
        *active_modal = PlanetBuildModal::None;
    }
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
    if def.energy_output > 0 {
        parts.push(i18n.tf(
            "colony.bonus.energy_out",
            &[("val", &def.energy_output.to_string())],
        ));
    }
    if def.energy_upkeep > 0 {
        parts.push(i18n.tf(
            "colony.bonus.energy_up",
            &[("val", &def.energy_upkeep.to_string())],
        ));
    }
    if def.pollution_delta > 0 {
        parts.push(i18n.tf(
            "colony.bonus.pollution_add",
            &[("val", &def.pollution_delta.to_string())],
        ));
    } else if def.pollution_delta < 0 {
        parts.push(i18n.tf(
            "colony.bonus.pollution_clean",
            &[("val", &def.pollution_delta.abs().to_string())],
        ));
    }
    if def.morale_bonus != 0 {
        parts.push(i18n.tf(
            "colony.bonus.morale",
            &[("val", &def.morale_bonus.to_string())],
        ));
    }
    if def.ship_build_bonus_pct > 0 {
        parts.push(i18n.tf(
            "colony.bonus.ship_build",
            &[("val", &def.ship_build_bonus_pct.to_string())],
        ));
    }
    if def.defense_bonus > 0 {
        parts.push(i18n.tf(
            "colony.bonus.defense",
            &[("val", &def.defense_bonus.to_string())],
        ));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_sixteen_buildings_fit_without_overlap_on_desktop_and_mobile() {
        let db = moo_core::GameDatabase::load_embedded().expect("embedded database");
        assert!(
            db.buildings.len() >= 50,
            "M114: expected at least 50 buildings, got {}",
            db.buildings.len()
        );
        let sample_ids: Vec<moo_core::BuildingId> = db
            .buildings
            .iter()
            .take(16)
            .map(|b| b.id.clone())
            .collect();
        assert_eq!(sample_ids.len(), 16);

        let configs = [
            (
                "desktop",
                egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(980.0, 332.0)),
                196.0_f32,
                false,
            ),
            (
                "mobile",
                egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(360.0, 204.0)),
                116.0_f32,
                true,
            ),
        ];

        for (label, rect, split_y, is_mobile) in configs {
            let slots = compute_building_slots(&sample_ids, rect, split_y, is_mobile);
            assert_eq!(
                slots.len(),
                sample_ids.len(),
                "{label}: every built structure must receive a visible slot"
            );

            for (i, a) in slots.iter().enumerate() {
                let ra = egui::Rect::from_center_size(a.center, Vec2::splat(a.size_px));
                assert!(
                    rect.contains_rect(ra),
                    "{label}: slot {} ({}) must stay inside canvas {rect:?}, got {ra:?}",
                    i,
                    a.building_id.as_str()
                );
                for b in &slots[i + 1..] {
                    let rb = egui::Rect::from_center_size(b.center, Vec2::splat(b.size_px));
                    // M78: Strikte globale 2D-Überlappungsfreiheit über alle 4 Tiefenebenen!
                    assert!(
                        !ra.intersects(rb),
                        "{label}: slots {} ({:?}) and {} ({:?}) overlap: {ra:?} vs {rb:?}",
                        a.building_id.as_str(),
                        a.zone,
                        b.building_id.as_str(),
                        b.zone
                    );
                }
            }

            // Tiefenperspektive prüfen: Vordergrund-Gebäude sind größer als Horizont-Gebäude
            let horizon_px = slots
                .iter()
                .find(|s| s.zone == BuildingSlotZone::Horizon)
                .map(|s| s.size_px)
                .expect("horizon building");
            let surface_px = slots
                .iter()
                .find(|s| s.zone == BuildingSlotZone::Surface)
                .map(|s| s.size_px)
                .expect("surface building");
            assert!(
                surface_px >= horizon_px,
                "{label}: foreground buildings ({surface_px}) should be >= horizon buildings ({horizon_px})"
            );
        }
    }
}
