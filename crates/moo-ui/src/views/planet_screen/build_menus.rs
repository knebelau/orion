use super::*;

pub(super) fn draw_built_structures_card(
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
                                .on_hover_ui(|ui| {
                                    crate::views::tooltips::draw_building_tooltip(
                                        ui, def, None, &tip, i18n,
                                    );
                                });
                        }
                    }
                });
                ui.add_space(4.0);
            }
        }
    });
}

pub(super) fn draw_queue_card(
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
pub(super) fn draw_building_menu_modal(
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

                    let est_turns = engine.estimated_turns_to_build(colony.id, def.cost);
                    let turns_text = match est_turns {
                        Some(turns) => {
                            i18n.tf("starmap.turns_short", &[("turns", &turns.to_string())])
                        }
                        None => "∞".to_string(),
                    };
                    let effects = building_bonus_summary(def, i18n);
                    let info_id = egui::Id::new(("m136_bldg_info", &def.id));
                    let mut show_info = ui.ctx().data(|d| d.get_temp::<bool>(info_id)).unwrap_or(false);
                    let card_resp = egui::Frame::group(ui.style()).show(ui, |ui| {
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
                                    RichText::new(&effects)
                                        .small()
                                        .color(Color32::from_rgb(135, 210, 175)),
                                );
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if layout.is_mobile
                                    && ui.selectable_label(show_info, RichText::new("i").strong()).clicked()
                                {
                                    show_info = !show_info;
                                    ui.ctx().data_mut(|d| d.insert_temp(info_id, show_info));
                                }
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
                        if layout.is_mobile && show_info {
                            ui.separator();
                            crate::views::tooltips::draw_building_tooltip(
                                ui, def, est_turns, &effects, i18n,
                            );
                        }
                    });
                    card_resp.response.on_hover_ui(|ui| {
                        crate::views::tooltips::draw_building_tooltip(
                            ui, def, est_turns, &effects, i18n,
                        );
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
pub(super) fn draw_ship_menu_modal(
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
                    let est_turns = engine.estimated_turns_to_build(colony.id, design.cost);
                    let turns_text = match est_turns {
                        Some(turns) => {
                            i18n.tf("starmap.turns_short", &[("turns", &turns.to_string())])
                        }
                        None => "∞".to_string(),
                    };
                    let hull_def = engine.db().hull(&design.hull_id);
                    let hull_name = hull_def.map_or_else(
                        || design.hull_id.as_str().to_string(),
                        |h| i18n.hull_name(h).to_string(),
                    );
                    let speed_str = format!("{:.0}", design.speed);
                    let info_id = egui::Id::new(("m136_ship_info", design.id.0));
                    let mut show_info = ui.ctx().data(|d| d.get_temp::<bool>(info_id)).unwrap_or(false);

                    let ship_resp = egui::Frame::group(ui.style()).show(ui, |ui| {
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
                                if layout.is_mobile
                                    && ui.selectable_label(show_info, RichText::new("i").strong()).clicked()
                                {
                                    show_info = !show_info;
                                    ui.ctx().data_mut(|d| d.insert_temp(info_id, show_info));
                                }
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
                        if layout.is_mobile && show_info {
                            ui.separator();
                            crate::views::tooltips::draw_ship_tooltip(
                                ui, design, hull_def, est_turns, i18n,
                            );
                        }
                    });
                    ship_resp.response.on_hover_ui(|ui| {
                        crate::views::tooltips::draw_ship_tooltip(
                            ui, design, hull_def, est_turns, i18n,
                        );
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

pub(super) fn building_bonus_summary(def: &BuildingDef, i18n: &I18n) -> String {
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

pub(super) fn focus_row(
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
                if a.zone != BuildingSlotZone::Orbit {
                    assert!(
                        ra.min.y >= split_y,
                        "{label}: ground building {} ({:?}) must stay in lower terrace (>= {split_y}), got top={}",
                        a.building_id.as_str(),
                        a.zone,
                        ra.min.y
                    );
                }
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
