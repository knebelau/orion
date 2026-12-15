mod build_menus;
mod panorama;

use build_menus::*;
use panorama::*;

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

fn draw_kpi_pill(
    ui: &mut egui::Ui,
    text: &str,
    color: Color32,
    tooltip: Option<&str>,
) -> egui::Response {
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
        resp.clone().on_hover_text(tip);
    }
    resp
}

/// Schließt ein offenes Gebäude-/Schiffs-Baumenü im Planeten-Screen (M137 Esc-Hierarchie).
pub fn close_planet_build_modal(ctx: &egui::Context) -> bool {
    let modal_id = egui::Id::new("planet_screen_active_build_modal");
    let active: PlanetBuildModal = ctx
        .data(|d| d.get_temp::<PlanetBuildModal>(modal_id))
        .unwrap_or(PlanetBuildModal::None);
    if active != PlanetBuildModal::None {
        ctx.data_mut(|d| d.insert_temp(modal_id, PlanetBuildModal::None));
        true
    } else {
        false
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
        // Kopfzeile: Planetensprite, Name, System, Werte & Navigation (ohne Wrapping-Sprung des Schließen-Buttons)
        ui.horizontal(|ui| {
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
                    let breakdown = engine.colony_breakdown(colony_id);
                    let food_resp = draw_kpi_pill(
                        ui,
                        &i18n.tf("colony.yield.food", &[("val", &food_str)]),
                        food_color,
                        None,
                    );
                    if let Some(ref bd) = breakdown {
                        food_resp.on_hover_ui(|ui| {
                            crate::views::tooltips::draw_breakdown_tooltip(
                                ui,
                                i18n.t("breakdown.title.food"),
                                &bd.food,
                                i18n,
                            );
                        });
                    }
                    let prod_resp = draw_kpi_pill(
                        ui,
                        &i18n.tf("colony.yield.prod", &[("val", &yields.production.to_string())]),
                        Color32::from_rgb(240, 190, 115),
                        None,
                    );
                    if let Some(ref bd) = breakdown {
                        prod_resp.on_hover_ui(|ui| {
                            crate::views::tooltips::draw_breakdown_tooltip(
                                ui,
                                i18n.t("breakdown.title.production"),
                                &bd.production,
                                i18n,
                            );
                        });
                    }
                    let res_resp = draw_kpi_pill(
                        ui,
                        &i18n.tf("colony.yield.research", &[("val", &yields.research.to_string())]),
                        Color32::from_rgb(125, 200, 255),
                        None,
                    );
                    if let Some(ref bd) = breakdown {
                        res_resp.on_hover_ui(|ui| {
                            crate::views::tooltips::draw_breakdown_tooltip(
                                ui,
                                i18n.t("breakdown.title.research"),
                                &bd.research,
                                i18n,
                            );
                        });
                    }
                    let cred_resp = draw_kpi_pill(
                        ui,
                        &i18n.tf("colony.yield.credits", &[("val", &cr_str)]),
                        Color32::from_rgb(255, 215, 95),
                        None,
                    );
                    if let Some(ref bd) = breakdown {
                        cred_resp.on_hover_ui(|ui| {
                            crate::views::tooltips::draw_breakdown_tooltip(
                                ui,
                                i18n.t("breakdown.title.credits"),
                                &bd.credits,
                                i18n,
                            );
                        });
                    }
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
                            .add_enabled(
                                cr >= moo_core::ECOPOLIS_UPGRADE_COST,
                                egui::Button::new(i18n.t("planet_screen.ecopolis_btn")).small(),
                            )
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
                            .add_enabled(
                                cr >= moo_core::GAIA_SYNTHESIS_COST,
                                egui::Button::new(i18n.t("planet_screen.gaia_btn")).small(),
                            )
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

