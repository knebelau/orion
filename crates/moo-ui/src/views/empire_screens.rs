use egui::{Color32, RichText, ScrollArea, Vec2};
use moo_core::{
    BuildTarget, ColonyId, EndlessProject, FleetId, FleetStatus, GameCommand, GameEngine,
    MineralRichness, SystemId,
};

use crate::{i18n::I18n, responsive::UiLayout, sprites::SpriteAtlas};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EmpireTab {
    #[default]
    Colonies,
    Fleets,
    Planets,
    History,
    Politics,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HistoryMetric {
    #[default]
    Population,
    Colonies,
    Research,
    Credits,
    FleetPower,
}

impl HistoryMetric {
    fn i18n_key(self) -> &'static str {
        match self {
            Self::Population => "empire.history.metric.population",
            Self::Colonies => "empire.history.metric.colonies",
            Self::Research => "empire.history.metric.research",
            Self::Credits => "empire.history.metric.credits",
            Self::FleetPower => "empire.history.metric.fleet_power",
        }
    }

    fn extract(self, m: &moo_core::EmpireTurnMetrics) -> f32 {
        match self {
            Self::Population => m.population as f32,
            Self::Colonies => m.colonies as f32,
            Self::Research => m.research_per_turn as f32,
            Self::Credits => m.credits_per_turn as f32,
            Self::FleetPower => m.fleet_power as f32,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ColonySortBy {
    #[default]
    Name,
    Population,
    Production,
    Research,
    Credits,
}

/// UI-lokaler Zustand für die Imperiums-Übersichts-Screens (Colonies / Fleets / Planets / History).
#[derive(Debug, Default)]
pub struct EmpireScreensState {
    pub active_tab: EmpireTab,
    pub colony_sort: ColonySortBy,
    pub sort_desc: bool,
    pub planet_search: String,
    pub only_uncolonized: bool,
    pub only_rich: bool,
    pub history_metric: HistoryMetric,
}

/// Zeichnet das Imperiums-Management-Fenster mit den Tabs Kolonien, Flotten und Planeten.
#[allow(clippy::too_many_arguments)]
pub fn draw_empire_screens_window(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    ui_state: &mut EmpireScreensState,
    open: &mut bool,
    selected_system: &mut Option<SystemId>,
    selected_fleet: &mut Option<FleetId>,
    open_colony: &mut Option<ColonyId>,
) -> Option<GameCommand> {
    if !*open {
        return None;
    }

    let mut command = None;
    let mut close_window = false;
    let size = UiLayout::from_ctx(ctx).modal_size(760.0, 540.0);

    egui::Window::new(i18n.t("empire.window_title"))
        .id(egui::Id::new("orion_empire_screens"))
        .open(open)
        .default_size(size)
        .max_size(size)
        .resizable(true)
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui
                    .selectable_label(
                        ui_state.active_tab == EmpireTab::Colonies,
                        i18n.t("empire.tab.colonies"),
                    )
                    .clicked()
                {
                    ui_state.active_tab = EmpireTab::Colonies;
                }
                if ui
                    .selectable_label(
                        ui_state.active_tab == EmpireTab::Fleets,
                        i18n.t("empire.tab.fleets"),
                    )
                    .clicked()
                {
                    ui_state.active_tab = EmpireTab::Fleets;
                }
                if ui
                    .selectable_label(
                        ui_state.active_tab == EmpireTab::Planets,
                        i18n.t("empire.tab.planets"),
                    )
                    .clicked()
                {
                    ui_state.active_tab = EmpireTab::Planets;
                }
                if ui
                    .selectable_label(
                        ui_state.active_tab == EmpireTab::History,
                        i18n.t("empire.tab.history"),
                    )
                    .clicked()
                {
                    ui_state.active_tab = EmpireTab::History;
                }
                if ui
                    .selectable_label(
                        ui_state.active_tab == EmpireTab::Politics,
                        i18n.t("empire.tab.politics"),
                    )
                    .clicked()
                {
                    ui_state.active_tab = EmpireTab::Politics;
                }
            });

            ui.separator();

            match ui_state.active_tab {
                EmpireTab::Colonies => {
                    if let Some((sys_id, col_id)) =
                        draw_colonies_tab(ui, engine, sprites, i18n, ui_state)
                    {
                        *selected_system = Some(sys_id);
                        *open_colony = Some(col_id);
                        close_window = true;
                    }
                }
                EmpireTab::Fleets => {
                    let (cmd, pick_fleet) = draw_fleets_tab(ui, engine, sprites, i18n);
                    if let Some(c) = cmd {
                        command = Some(c);
                    }
                    if let Some((sys_id, fleet_id)) = pick_fleet {
                        *selected_system = Some(sys_id);
                        *selected_fleet = Some(fleet_id);
                        close_window = true;
                    }
                }
                EmpireTab::Planets => {
                    if let Some(sys_id) = draw_planets_tab(ui, engine, sprites, i18n, ui_state) {
                        *selected_system = Some(sys_id);
                        close_window = true;
                    }
                }
                EmpireTab::History => {
                    draw_history_tab(ui, engine, i18n, ui_state);
                }
                EmpireTab::Politics => {
                    if let Some(c) = draw_politics_tab(ui, engine, i18n) {
                        command = Some(c);
                    }
                }
            }
        });

    if close_window {
        *open = false;
    }

    command
}

fn draw_colonies_tab(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    ui_state: &mut EmpireScreensState,
) -> Option<(SystemId, ColonyId)> {
    let mut jump_to = None;

    ui.horizontal_wrapped(|ui| {
        ui.weak(i18n.t("empire.colonies.sort_by"));
        for (col, key) in [
            (ColonySortBy::Name, "empire.colonies.col_name"),
            (ColonySortBy::Population, "empire.colonies.col_pop"),
            (ColonySortBy::Production, "empire.colonies.col_prod"),
            (ColonySortBy::Research, "empire.colonies.col_res"),
            (ColonySortBy::Credits, "empire.colonies.col_cr"),
        ] {
            let active = ui_state.colony_sort == col;
            let arrow = if active {
                if ui_state.sort_desc { " ▼" } else { " ▲" }
            } else {
                ""
            };
            if ui
                .selectable_label(active, format!("{}{arrow}", i18n.t(key)))
                .clicked()
            {
                if active {
                    ui_state.sort_desc = !ui_state.sort_desc;
                } else {
                    ui_state.colony_sort = col;
                    ui_state.sort_desc = col != ColonySortBy::Name;
                }
            }
        }
    });
    ui.add_space(6.0);

    let mut rows: Vec<_> = engine
        .player_colony_ids()
        .into_iter()
        .filter_map(|id| {
            let col = engine.state().colonies.iter().find(|c| c.id == id)?;
            let ov = engine.colony_overview(id)?;
            Some((col, ov))
        })
        .collect();

    rows.sort_by(|(ca, oa), (cb, ob)| {
        let ord = match ui_state.colony_sort {
            ColonySortBy::Name => oa.planet_name.cmp(&ob.planet_name),
            ColonySortBy::Population => ca.population.cmp(&cb.population),
            ColonySortBy::Production => oa.yields.production.cmp(&ob.yields.production),
            ColonySortBy::Research => oa.yields.research.cmp(&ob.yields.research),
            ColonySortBy::Credits => oa.yields.credits.cmp(&ob.yields.credits),
        };
        if ui_state.sort_desc {
            ord.reverse()
        } else {
            ord
        }
    });

    ScrollArea::vertical()
        .id_salt("empire_colonies_scroll")
        .show(ui, |ui| {
            for (colony, ov) in rows {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        if let Some(tex) = sprites.planet(ov.biome) {
                            ui.add(egui::Image::new((tex.id(), Vec2::splat(26.0))));
                        }
                        ui.label(
                            RichText::new(format!("{} ({})", ov.planet_name, ov.system_name))
                                .strong(),
                        );
                        ui.separator();
                        ui.label(format!("{}/{}", colony.population, colony.max_population));
                        ui.separator();
                        let food_str = format!("{:+}", ov.yields.food_net);
                        let cr_str = format!("{:+}", ov.yields.credits);
                        ui.label(i18n.tf("colony.yield.food", &[("val", &food_str)]));
                        ui.label(i18n.tf(
                            "colony.yield.prod",
                            &[("val", &ov.yields.production.to_string())],
                        ));
                        ui.label(i18n.tf(
                            "colony.yield.research",
                            &[("val", &ov.yields.research.to_string())],
                        ));
                        ui.label(i18n.tf("colony.yield.credits", &[("val", &cr_str)]));

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button(i18n.t("planet_screen.open_button")).clicked() {
                                jump_to = Some((ov.system_id, colony.id));
                            }
                        });
                    });

                    let build_label = match colony.build_queue.first().map(|q| &q.target) {
                        Some(BuildTarget::Building(id)) => engine
                            .db()
                            .building(id)
                            .map_or_else(|| id.as_str().to_string(), |b| i18n.building_name(b).to_string()),
                        Some(BuildTarget::Ship(id)) => engine
                            .state()
                            .ship_design(*id)
                            .map_or_else(|| format!("#{}", id.0), |d| d.name.clone()),
                        Some(BuildTarget::Freighter) => {
                            i18n.t("planet_screen.freighter_build").to_string()
                        }
                        Some(BuildTarget::Terraform) => {
                            i18n.t("planet_screen.terraform_build").to_string()
                        }
                        Some(BuildTarget::Endless(EndlessProject::Housing)) => {
                            i18n.t("planet_screen.endless.housing").to_string()
                        }
                        Some(BuildTarget::Endless(EndlessProject::TradeGoods)) => {
                            i18n.t("planet_screen.endless.trade_goods").to_string()
                        }
                        None => i18n.t("empire.colonies.idle").to_string(),
                    };
                    ui.weak(i18n.tf("empire.colonies.building_now", &[("item", &build_label)]));
                });
                ui.add_space(4.0);
            }
        });

    jump_to
}

fn draw_fleets_tab(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
) -> (Option<GameCommand>, Option<(SystemId, FleetId)>) {
    let mut command = None;
    let mut pick_fleet = None;
    let state = engine.state();
    let player_id = state.empire.id;

    let range_str = format!("{:.0}", engine.player_fuel_range());
    ui.weak(i18n.tf("empire.fleets.fuel_range", &[("range", &range_str)]));
    ui.add_space(4.0);

    let player_fleets: Vec<_> = state
        .fleets
        .iter()
        .filter(|f| f.owner == player_id)
        .collect();

    ScrollArea::vertical()
        .id_salt("empire_fleets_scroll")
        .show(ui, |ui| {
            if player_fleets.is_empty() {
                ui.weak(i18n.t("empire.fleets.empty"));
                return;
            }

            for fleet in &player_fleets {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        if let Some(first_ship) = fleet.ships.first() {
                            if let Some(tex) = sprites.ship(&first_ship.hull_id, false) {
                                ui.add(egui::Image::new((tex.id(), Vec2::splat(22.0))));
                            }
                        }
                        ui.colored_label(
                            Color32::from_rgb(100, 225, 255),
                            RichText::new(i18n.display_fleet_name(&fleet.name)).strong(),
                        );

                        match fleet.status {
                            FleetStatus::Orbiting(sys_id) => {
                                let sys_name = state
                                    .galaxy
                                    .system(sys_id)
                                    .map_or_else(|| format!("#{}", sys_id.0), |s| s.name.clone());
                                ui.label(i18n.tf("empire.fleets.orbiting", &[("system", &sys_name)]));

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.button(i18n.t("system.fleet.move")).clicked() {
                                            pick_fleet = Some((sys_id, fleet.id));
                                        }
                                        let is_auto = state.is_auto_exploring(fleet.id);
                                        let auto_txt = if is_auto {
                                            RichText::new(i18n.t("system.fleet.auto_explore_active"))
                                                .color(Color32::from_rgb(95, 230, 145))
                                        } else {
                                            RichText::new(i18n.t("system.fleet.auto_explore"))
                                        };
                                        if ui.button(auto_txt).clicked() {
                                            command = Some(GameCommand::ToggleAutoExplore {
                                                fleet_id: fleet.id,
                                            });
                                        }
                                        // Falls eine weitere eigene Flotte im selben Orbit ist -> Merge anbieten
                                        if let Some(other) = player_fleets.iter().find(|o| {
                                            o.id != fleet.id && o.orbiting_system() == Some(sys_id)
                                        }) {
                                            if ui
                                                .button(i18n.tf(
                                                    "empire.fleets.merge_into",
                                                    &[("target", &other.name)],
                                                ))
                                                .clicked()
                                            {
                                                command = Some(GameCommand::MergeFleets {
                                                    source_fleet: fleet.id,
                                                    target_fleet: other.id,
                                                });
                                            }
                                        }
                                    },
                                );
                            }
                            FleetStatus::InTransit {
                                destination,
                                turns_remaining,
                                ..
                            } => {
                                let dest_name = state
                                    .galaxy
                                    .system(destination)
                                    .map_or_else(|| format!("#{}", destination.0), |s| s.name.clone());
                                ui.weak(i18n.tf(
                                    "empire.fleets.in_transit",
                                    &[
                                        ("dest", &dest_name),
                                        ("turns", &turns_remaining.to_string()),
                                    ],
                                ));
                            }
                        }
                    });

                    let can_edit = fleet.orbiting_system().is_some();
                    let can_split = can_edit && fleet.ships.len() > 1;
                    for ship in &fleet.ships {
                        ui.horizontal_wrapped(|ui| {
                            ui.small(format!(
                                "• {} (HP {}/{}, ATK {})",
                                i18n.display_ship_name(&ship.name),
                                ship.current_hp,
                                ship.max_hp,
                                ship.attack
                            ));
                            if can_edit {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .small_button(i18n.t("empire.fleets.scrap"))
                                            .clicked()
                                        {
                                            command = Some(GameCommand::ScrapShip {
                                                fleet_id: fleet.id,
                                                ship_id: ship.id,
                                            });
                                        }
                                        if can_split
                                            && ui
                                                .small_button(i18n.t("empire.fleets.split"))
                                                .clicked()
                                        {
                                            command = Some(GameCommand::SplitFleet {
                                                fleet_id: fleet.id,
                                                ship_id: ship.id,
                                            });
                                        }
                                    },
                                );
                            }
                        });
                    }
                });
                ui.add_space(4.0);
            }
        });

    (command, pick_fleet)
}

fn draw_planets_tab(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    ui_state: &mut EmpireScreensState,
) -> Option<SystemId> {
    let mut focus_system = None;
    let state = engine.state();

    ui.horizontal_wrapped(|ui| {
        ui.label(i18n.t("empire.planets.search"));
        ui.add(egui::TextEdit::singleline(&mut ui_state.planet_search).desired_width(150.0));
        ui.checkbox(
            &mut ui_state.only_uncolonized,
            i18n.t("empire.planets.filter_uncolonized"),
        );
        ui.checkbox(&mut ui_state.only_rich, i18n.t("empire.planets.filter_rich"));
    });
    ui.add_space(6.0);

    let query = ui_state.planet_search.trim().to_lowercase();

    ScrollArea::vertical()
        .id_salt("empire_planets_scroll")
        .show(ui, |ui| {
            let mut count = 0_usize;
            for system in &state.galaxy.systems {
                if !state.is_explored(system.id) {
                    continue;
                }
                for planet in &system.planets {
                    let colony = state.colony_on_planet(planet.id);
                    if ui_state.only_uncolonized && colony.is_some() {
                        continue;
                    }
                    if ui_state.only_rich
                        && !matches!(
                            planet.minerals,
                            MineralRichness::Rich | MineralRichness::UltraRich
                        )
                    {
                        continue;
                    }
                    if !query.is_empty()
                        && !planet.name.to_lowercase().contains(&query)
                        && !system.name.to_lowercase().contains(&query)
                    {
                        continue;
                    }

                    count += 1;
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            if let Some(tex) = sprites.planet(planet.biome) {
                                ui.add(egui::Image::new((tex.id(), Vec2::splat(24.0))));
                            }
                            ui.label(RichText::new(&planet.name).strong());
                            ui.weak(format!("({})", system.name));
                            ui.separator();
                            ui.label(format!(
                                "{} · {} · {}",
                                i18n.biome(planet.biome),
                                i18n.planet_size(planet.size),
                                i18n.minerals(planet.minerals)
                            ));
                            ui.separator();
                            match colony {
                                Some(c) if c.owner == state.empire.id => {
                                    ui.colored_label(
                                        Color32::from_rgb(100, 230, 145),
                                        i18n.t("colony.own_colony"),
                                    );
                                }
                                Some(_) => {
                                    ui.colored_label(
                                        Color32::from_rgb(255, 130, 130),
                                        i18n.t("system.fleet.hostile"),
                                    );
                                }
                                None => {
                                    ui.weak(i18n.t("empire.planets.uninhabited"));
                                }
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button(i18n.t("empire.planets.focus")).clicked() {
                                        focus_system = Some(system.id);
                                    }
                                },
                            );
                        });
                    });
                    ui.add_space(3.0);
                }
            }
            if count == 0 {
                ui.weak(i18n.t("empire.planets.none"));
            }
        });

    focus_system
}

fn empire_chart_color(index: usize) -> Color32 {
    const PALETTE: &[Color32] = &[
        Color32::from_rgb(70, 216, 255),  // Spieler (Cyan)
        Color32::from_rgb(255, 195, 75),  // KI 1 (Gold)
        Color32::from_rgb(255, 105, 115), // KI 2 (Koralle)
        Color32::from_rgb(105, 232, 145), // KI 3 (Smaragd)
        Color32::from_rgb(195, 135, 255), // KI 4 (Violett)
        Color32::from_rgb(255, 145, 75),  // KI 5 (Bernstein)
        Color32::from_rgb(155, 195, 255), // KI 6 (Eisblau)
    ];
    PALETTE[index % PALETTE.len()]
}

fn draw_history_tab(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    i18n: &I18n,
    ui_state: &mut EmpireScreensState,
) {
    ui.horizontal_wrapped(|ui| {
        for metric in [
            HistoryMetric::Population,
            HistoryMetric::Colonies,
            HistoryMetric::Research,
            HistoryMetric::Credits,
            HistoryMetric::FleetPower,
        ] {
            if ui
                .selectable_label(ui_state.history_metric == metric, i18n.t(metric.i18n_key()))
                .clicked()
            {
                ui_state.history_metric = metric;
            }
        }
    });
    ui.add_space(8.0);
    draw_history_chart(ui, engine, i18n, ui_state.history_metric, 220.0);

    // M93: Interaktiver Galaxie-Zeitraffer & Kampagnen-Chronik
    let state = engine.state();
    if !state.territory_history.is_empty() {
        ui.add_space(10.0);
        ui.separator();
        ui.label(RichText::new(i18n.t("empire.timelapse.heading")).strong());
        let slider_id = egui::Id::new("orion_timelapse_idx");
        let max_idx = state.territory_history.len().saturating_sub(1);
        let mut idx: usize = ui
            .ctx()
            .data(|d| d.get_temp::<usize>(slider_id))
            .unwrap_or(max_idx)
            .min(max_idx);
        ui.horizontal(|ui| {
            let (snap_turn, _) = &state.territory_history[idx];
            ui.label(i18n.tf("empire.timelapse.turn", &[("turn", &snap_turn.to_string())]));
            ui.add(egui::Slider::new(&mut idx, 0..=max_idx).show_value(false));
        });
        ui.ctx().data_mut(|d| d.insert_temp(slider_id, idx));

        let (rect, _) = ui.allocate_exact_size(
            Vec2::new(ui.available_width().max(200.0), 140.0),
            egui::Sense::hover(),
        );
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 6.0, Color32::from_rgb(8, 12, 22));
        let gw = state.galaxy.width.max(1.0);
        let gh = state.galaxy.height.max(1.0);
        let owned = &state.territory_history[idx].1;
        for sys in &state.galaxy.systems {
            let sx = rect.min.x + 10.0 + (sys.x / gw) * (rect.width() - 20.0);
            let sy = rect.min.y + 10.0 + (sys.y / gh) * (rect.height() - 20.0);
            let col = if let Some((_, owner)) = owned.iter().find(|(sid, _)| *sid == sys.id) {
                if *owner == state.empire.id {
                    empire_chart_color(0)
                } else {
                    let ai_idx = state
                        .ai_empires
                        .iter()
                        .position(|a| a.id == *owner)
                        .map_or(1, |i| i + 1);
                    empire_chart_color(ai_idx)
                }
            } else {
                Color32::from_rgb(65, 78, 102)
            };
            let r = if owned.iter().any(|(sid, _)| *sid == sys.id) {
                4.2_f32
            } else {
                2.0_f32
            };
            painter.circle_filled(egui::Pos2::new(sx, sy), r, col);
        }
    }

    if !state.chronicle.is_empty() {
        ui.add_space(8.0);
        ui.label(RichText::new(i18n.t("empire.chronicle.heading")).strong());
        for entry in state.chronicle.iter().rev().take(12) {
            ui.small(format!("[R{}] {}", entry.turn, entry.headline));
        }
    }
}

/// Zeichnet ein mehrfarbiges Liniendiagramm für die Imperiums-Chronik (M59).
pub fn draw_history_chart(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    i18n: &I18n,
    metric: HistoryMetric,
    chart_height: f32,
) {
    let state = engine.state();
    let history = &state.history;
    if history.is_empty() {
        ui.weak(i18n.t("empire.history.empty"));
        return;
    }

    // Reiche sammeln (Spieler + KI-Reiche)
    let mut series: Vec<(moo_core::EmpireId, String, Color32)> = Vec::new();
    series.push((
        state.empire.id,
        state.empire.name.clone(),
        empire_chart_color(0),
    ));
    for (idx, ai) in state.ai_empires.iter().enumerate() {
        series.push((ai.id, ai.name.clone(), empire_chart_color(idx + 1)));
    }

    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width().max(200.0), chart_height),
        egui::Sense::hover(),
    );
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 6.0, Color32::from_rgb(10, 15, 26));
    painter.rect_stroke(
        rect,
        6.0,
        egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(95, 130, 175, 95)),
        egui::StrokeKind::Inside,
    );

    let pad_l = 42.0_f32;
    let pad_r = 14.0_f32;
    let pad_t = 14.0_f32;
    let pad_b = 24.0_f32;
    let plot = egui::Rect::from_min_max(
        egui::Pos2::new(rect.min.x + pad_l, rect.min.y + pad_t),
        egui::Pos2::new(rect.max.x - pad_r, rect.max.y - pad_b),
    );

    let mut min_val = 0.0_f32;
    let mut max_val = 1.0_f32;
    for snap in history {
        for m in &snap.empires {
            let v = metric.extract(m);
            if v < min_val {
                min_val = v;
            }
            if v > max_val {
                max_val = v;
            }
        }
    }
    let val_span = (max_val - min_val).max(1.0);

    // Horizontale Hilfslinien + Y-Achsen-Werte
    let grid_steps = 4;
    for i in 0..=grid_steps {
        let frac = i as f32 / grid_steps as f32;
        let y = plot.max.y - frac * plot.height();
        painter.line_segment(
            [egui::Pos2::new(plot.min.x, y), egui::Pos2::new(plot.max.x, y)],
            egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(120, 145, 180, 40)),
        );
        let label_v = min_val + frac * val_span;
        painter.text(
            egui::Pos2::new(plot.min.x - 6.0, y),
            egui::Align2::RIGHT_CENTER,
            format!("{:.0}", label_v),
            egui::FontId::proportional(10.0),
            Color32::from_rgb(160, 178, 205),
        );
    }

    // X-Achsen-Beschriftung (erste & letzte Runde)
    let first_turn = history.first().map_or(1, |s| s.turn);
    let last_turn = history.last().map_or(1, |s| s.turn);
    painter.text(
        egui::Pos2::new(plot.min.x, plot.max.y + 6.0),
        egui::Align2::LEFT_TOP,
        format!("R{first_turn}"),
        egui::FontId::proportional(10.0),
        Color32::from_rgb(160, 178, 205),
    );
    painter.text(
        egui::Pos2::new(plot.max.x, plot.max.y + 6.0),
        egui::Align2::RIGHT_TOP,
        format!("R{last_turn}"),
        egui::FontId::proportional(10.0),
        Color32::from_rgb(160, 178, 205),
    );

    // Kurven pro Imperium zeichnen
    let n_pts = history.len();
    for (emp_id, _, color) in &series {
        let mut pts = Vec::with_capacity(n_pts);
        for (idx, snap) in history.iter().enumerate() {
            if let Some(m) = snap.empires.iter().find(|e| e.empire_id == *emp_id) {
                let x = if n_pts <= 1 {
                    plot.center().x
                } else {
                    plot.min.x + (idx as f32 / (n_pts - 1) as f32) * plot.width()
                };
                let y = plot.max.y - ((metric.extract(m) - min_val) / val_span) * plot.height();
                pts.push(egui::Pos2::new(x, y));
            }
        }
        if pts.len() >= 2 {
            painter.add(egui::Shape::line(
                pts.clone(),
                egui::Stroke::new(2.0_f32, *color),
            ));
        }
        if let Some(&last_pt) = pts.last() {
            painter.circle_filled(last_pt, 3.2_f32, *color);
        }
    }

    // Kompakte Legende unter dem Graphen
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        let last_snap = history.last();
        for (emp_id, name, color) in &series {
            let latest = last_snap
                .and_then(|s| s.empires.iter().find(|e| e.empire_id == *emp_id))
                .map_or(0.0, |m| metric.extract(m));
            let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
            ui.painter().circle_filled(dot_rect.center(), 4.0, *color);
            ui.label(
                RichText::new(format!("{name}: {:.0}", latest))
                    .small()
                    .color(*color),
            );
            ui.add_space(8.0);
        }
    });
}

fn edict_i18n_keys(edict: moo_core::EmpireEdict) -> (&'static str, &'static str) {
    match edict {
        moo_core::EmpireEdict::ResearchGrants => {
            ("edict.research_grants.name", "edict.research_grants.desc")
        }
        moo_core::EmpireEdict::IndustrialSubsidies => (
            "edict.industrial_subsidies.name",
            "edict.industrial_subsidies.desc",
        ),
        moo_core::EmpireEdict::FestivalOfWorlds => (
            "edict.festival_of_worlds.name",
            "edict.festival_of_worlds.desc",
        ),
        moo_core::EmpireEdict::FleetMobilization => (
            "edict.fleet_mobilization.name",
            "edict.fleet_mobilization.desc",
        ),
        moo_core::EmpireEdict::FreeTradeCharter => (
            "edict.free_trade_charter.name",
            "edict.free_trade_charter.desc",
        ),
    }
}

/// Zeichnet den Politik- & Imperiums-Edikte-Tab (M67).
fn draw_politics_tab(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    i18n: &I18n,
) -> Option<GameCommand> {
    let mut command = None;
    let empire = &engine.state().empire;
    let (ethic_name_key, ethic_desc_key) = crate::views::menu::ethic_i18n_keys(empire.ethic);

    ScrollArea::vertical().show(ui, |ui| {
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.label(
                RichText::new(i18n.t("empire.politics.ethic_heading"))
                    .strong()
                    .color(Color32::from_rgb(130, 215, 255)),
            );
            ui.label(
                RichText::new(i18n.t(ethic_name_key))
                    .strong()
                    .color(Color32::from_rgb(255, 220, 120)),
            );
            ui.small(i18n.t(ethic_desc_key));
        });

        ui.add_space(10.0);
        ui.label(
            RichText::new(i18n.tf(
                "empire.politics.edicts_heading",
                &[("upkeep", &empire.edict_upkeep().to_string())],
            ))
            .strong()
            .color(Color32::from_rgb(130, 215, 255)),
        );
        ui.add_space(6.0);

        for edict in moo_core::EmpireEdict::all() {
            let active = empire.active_edicts.contains(&edict);
            let (name_key, desc_key) = edict_i18n_keys(edict);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(i18n.t(name_key)).strong());
                    if active {
                        ui.colored_label(
                            Color32::from_rgb(110, 235, 175),
                            i18n.t("empire.politics.active_badge"),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let btn_label = if active {
                            i18n.t("empire.politics.deactivate")
                        } else {
                            i18n.t("empire.politics.activate")
                        };
                        if ui.button(btn_label).clicked() {
                            command = Some(GameCommand::ToggleEmpireEdict { edict });
                        }
                    });
                });
                ui.small(i18n.t(desc_key));
            });
            ui.add_space(4.0);
        }

        // M117: Strategische Reichs-Politik mit Cooldown
        ui.add_space(6.0);
        ui.separator();
        let policy_cd = empire
            .policy_cooldown_until
            .saturating_sub(engine.state().turn);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(i18n.t("politics.policy.heading"))
                    .strong()
                    .color(Color32::from_rgb(255, 215, 110)),
            );
            if policy_cd > 0 {
                ui.colored_label(
                    Color32::from_rgb(245, 190, 95),
                    i18n.tf(
                        "colony.edicts.cooldown",
                        &[("turns", &policy_cd.to_string())],
                    ),
                );
            }
        });
        ui.horizontal_wrapped(|ui| {
            for policy in moo_core::EmpirePolicy::ALL {
                let active = empire.active_policy == policy;
                let name_key = format!("politics.policy.{}", policy.key());
                let tip_key = format!("politics.policy.{}_tip", policy.key());
                let resp = ui
                    .add_enabled(
                        policy_cd == 0 || active,
                        egui::Button::new(i18n.t(&name_key)).selected(active),
                    )
                    .on_hover_text(i18n.t(&tip_key));
                if resp.clicked() && !active {
                    command = Some(GameCommand::SetEmpirePolicy { policy });
                }
            }
        });
        ui.add_space(6.0);

        // M68: Einfluss, Traditionsbäume & Aufstiegspfade
        let player_colonies = engine
            .state()
            .colonies
            .iter()
            .filter(|c| c.owner == empire.id)
            .count();
        let inf_rate = (moo_core::influence_per_turn_for_colonies(player_colonies)
            + moo_core::total_faction_influence_delta(engine.state()))
        .max(0);
        let next_cost = empire.next_tradition_cost();

        ui.add_space(10.0);
        ui.separator();
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(i18n.tf(
                    "empire.politics.traditions_heading",
                    &[("cost", &next_cost.to_string())],
                ))
                .strong()
                .color(Color32::from_rgb(130, 215, 255)),
            );
            ui.separator();
            ui.colored_label(
                Color32::from_rgb(205, 165, 255),
                RichText::new(i18n.tf(
                    "empire.politics.influence",
                    &[
                        ("value", &empire.influence.to_string()),
                        ("rate", &inf_rate.to_string()),
                    ],
                ))
                .strong(),
            );
        });
        ui.add_space(6.0);

        for tree in moo_core::TraditionTree::all() {
            let lvl = empire.tradition_level(tree);
            let maxed = lvl >= moo_core::MAX_TRADITION_LEVEL;
            let (name_key, desc_key) = tradition_i18n_keys(tree);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(format!(
                        "{} ({}/{})",
                        i18n.t(name_key),
                        lvl,
                        moo_core::MAX_TRADITION_LEVEL
                    )).strong());
                    if maxed {
                        ui.colored_label(
                            Color32::from_rgb(110, 235, 175),
                            i18n.t("empire.politics.completed"),
                        );
                    } else {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let can_adopt = empire.influence >= next_cost;
                            if ui
                                .add_enabled(
                                    can_adopt,
                                    egui::Button::new(i18n.tf(
                                        "empire.politics.adopt",
                                        &[("cost", &next_cost.to_string())],
                                    ))
                                    .small(),
                                )
                                .clicked()
                            {
                                command = Some(GameCommand::AdoptTradition { tree });
                            }
                        });
                    }
                });
                ui.small(i18n.t(desc_key));
            });
            ui.add_space(4.0);
        }

        let free_slots = empire.available_ascension_slots();
        ui.add_space(10.0);
        ui.label(
            RichText::new(i18n.tf(
                "empire.politics.ascension_heading",
                &[("slots", &free_slots.to_string())],
            ))
            .strong()
            .color(Color32::from_rgb(255, 215, 105)),
        );
        ui.add_space(6.0);

        for perk in moo_core::AscensionPerk::all() {
            let unlocked = empire.ascension_perks.contains(&perk);
            let (name_key, desc_key) = ascension_i18n_keys(perk);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(i18n.t(name_key)).strong());
                    if unlocked {
                        ui.colored_label(
                            Color32::from_rgb(255, 220, 110),
                            i18n.t("empire.politics.unlocked"),
                        );
                    } else {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_enabled(
                                    free_slots > 0,
                                    egui::Button::new(i18n.t("empire.politics.unlock_ascension"))
                                        .small(),
                                )
                                .clicked()
                            {
                                command = Some(GameCommand::UnlockAscensionPerk { perk });
                            }
                        });
                    }
                });
                ui.small(i18n.t(desc_key));
            });
            ui.add_space(4.0);
        }

        // M72: Innere Politik & Fraktionen
        let factions = moo_core::evaluate_domestic_factions(engine.state());
        let faction_inf_delta: i32 = factions.iter().map(|f| f.influence_delta).sum();
        let delta_str = if faction_inf_delta >= 0 {
            format!("+{faction_inf_delta}")
        } else {
            faction_inf_delta.to_string()
        };
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(4.0);
        ui.label(
            RichText::new(i18n.tf(
                "empire.politics.factions_heading",
                &[("delta", &delta_str)],
            ))
            .strong()
            .color(Color32::from_rgb(130, 215, 255)),
        );
        ui.add_space(6.0);
        for fs in &factions {
            let (f_name, f_desc) = faction_i18n_keys(fs.faction);
            let app_color = if fs.approval >= 75 {
                Color32::from_rgb(110, 235, 175)
            } else if fs.approval >= 55 {
                Color32::from_rgb(185, 225, 150)
            } else if fs.approval >= 35 {
                Color32::from_rgb(245, 200, 105)
            } else {
                Color32::from_rgb(245, 115, 115)
            };
            let inf_str = if fs.influence_delta >= 0 {
                format!("+{}", fs.influence_delta)
            } else {
                fs.influence_delta.to_string()
            };
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(i18n.t(f_name)).strong());
                    ui.colored_label(app_color, format!("{} %", fs.approval));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.colored_label(
                            Color32::from_rgb(205, 165, 255),
                            format!("{inf_str} Infl."),
                        );
                    });
                });
                ui.add(
                    egui::ProgressBar::new((fs.approval as f32) / 100.0)
                        .desired_height(5.0)
                        .fill(app_color),
                );
                ui.small(i18n.t(f_desc));
            });
            ui.add_space(4.0);
        }

        // M70: Relikt-Tresor
        let relics = &engine.state().relics;
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(4.0);
        ui.label(
            RichText::new(i18n.tf(
                "archaeology.vault.heading",
                &[("count", &relics.len().to_string())],
            ))
            .strong()
            .color(Color32::from_rgb(205, 155, 255)),
        );
        ui.add_space(6.0);
        if relics.is_empty() {
            ui.weak(i18n.t("archaeology.vault.empty"));
        } else {
            for owned in relics {
                let (r_name, r_desc) = relic_i18n_keys(owned.relic);
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(
                            Color32::from_rgb(220, 180, 255),
                            RichText::new(i18n.t(r_name)).strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if owned.cooldown_turns > 0 {
                                ui.weak(i18n.tf(
                                    "archaeology.vault.cooldown",
                                    &[("turns", &owned.cooldown_turns.to_string())],
                                ));
                            } else {
                                let can_act = empire.influence >= moo_core::RELIC_ACTIVATION_COST;
                                if ui
                                    .add_enabled(
                                        can_act,
                                        egui::Button::new(i18n.tf(
                                            "archaeology.vault.activate",
                                            &[(
                                                "cost",
                                                &moo_core::RELIC_ACTIVATION_COST.to_string(),
                                            )],
                                        ))
                                        .small(),
                                    )
                                    .clicked()
                                {
                                    command = Some(GameCommand::ActivateRelic {
                                        relic: owned.relic,
                                    });
                                }
                            }
                        });
                    });
                    ui.small(i18n.t(r_desc));
                });
                ui.add_space(4.0);
            }
        }

        // M73: Galaktische Gemeinschaft & Resolutionen
        let state = engine.state();
        ui.add_space(10.0);
        ui.separator();
        ui.add_space(4.0);
        ui.label(
            RichText::new(i18n.t("galactic.community.heading"))
                .strong()
                .color(Color32::from_rgb(130, 215, 255)),
        );
        ui.add_space(6.0);
        for res in moo_core::GalacticResolution::all() {
            let active = state.active_resolutions.contains(&res);
            let (r_name, r_desc) = resolution_i18n_keys(res);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(i18n.t(r_name)).strong());
                    if active {
                        ui.colored_label(
                            Color32::from_rgb(110, 235, 175),
                            i18n.t("galactic.community.active"),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let btn_key = if active {
                            "galactic.community.repeal"
                        } else {
                            "galactic.community.propose"
                        };
                        let can_propose = empire.influence >= moo_core::RESOLUTION_PROPOSAL_COST;
                        if ui
                            .add_enabled(
                                can_propose,
                                egui::Button::new(i18n.tf(
                                    btn_key,
                                    &[("cost", &moo_core::RESOLUTION_PROPOSAL_COST.to_string())],
                                ))
                                .small(),
                            )
                            .clicked()
                        {
                            command = Some(GameCommand::ProposeResolution { resolution: res });
                        }
                    });
                });
                ui.small(i18n.t(r_desc));
            });
            ui.add_space(4.0);
        }

        ui.add_space(4.0);
        if state.federation_fleet_cooldown > 0 {
            ui.weak(i18n.tf(
                "galactic.community.fed_cooldown",
                &[("turns", &state.federation_fleet_cooldown.to_string())],
            ));
        } else if moo_core::can_call_federation_fleet(state) {
            let can_pay = empire.influence >= moo_core::FEDERATION_FLEET_COST;
            if ui
                .add_enabled(
                    can_pay,
                    egui::Button::new(i18n.tf(
                        "galactic.community.fed_fleet",
                        &[("cost", &moo_core::FEDERATION_FLEET_COST.to_string())],
                    )),
                )
                .clicked()
            {
                command = Some(GameCommand::CallFederationFleet);
            }
        } else {
            ui.weak(i18n.t("galactic.community.fed_requirement"));
        }
    });

    command
}

fn resolution_i18n_keys(res: moo_core::GalacticResolution) -> (&'static str, &'static str) {
    match res {
        moo_core::GalacticResolution::FreeTradeZone => (
            "resolution.free_trade_zone.name",
            "resolution.free_trade_zone.desc",
        ),
        moo_core::GalacticResolution::ScienceCharter => (
            "resolution.science_charter.name",
            "resolution.science_charter.desc",
        ),
        moo_core::GalacticResolution::FleetLimitation => (
            "resolution.fleet_limitation.name",
            "resolution.fleet_limitation.desc",
        ),
        moo_core::GalacticResolution::CrisisMobilization => (
            "resolution.crisis_mobilization.name",
            "resolution.crisis_mobilization.desc",
        ),
    }
}

fn relic_i18n_keys(relic: moo_core::RelicId) -> (&'static str, &'static str) {
    match relic {
        moo_core::RelicId::ChronoAstrolabe => {
            ("relic.chrono_astrolabe.name", "relic.chrono_astrolabe.desc")
        }
        moo_core::RelicId::AegisMonolith => {
            ("relic.aegis_monolith.name", "relic.aegis_monolith.desc")
        }
        moo_core::RelicId::GenesisSeedVault => (
            "relic.genesis_seed_vault.name",
            "relic.genesis_seed_vault.desc",
        ),
        moo_core::RelicId::SolarForgeCore => {
            ("relic.solar_forge_core.name", "relic.solar_forge_core.desc")
        }
        moo_core::RelicId::AncientStarCore => (
            "relic.ancient_star_core.name",
            "relic.ancient_star_core.desc",
        ),
        moo_core::RelicId::TimeCrystal => ("relic.time_crystal.name", "relic.time_crystal.desc"),
        moo_core::RelicId::VoidCompass => ("relic.void_compass.name", "relic.void_compass.desc"),
        moo_core::RelicId::TitanCrown => ("relic.titan_crown.name", "relic.titan_crown.desc"),
        moo_core::RelicId::HarmonySphere => {
            ("relic.harmony_sphere.name", "relic.harmony_sphere.desc")
        }
        moo_core::RelicId::QuantumCodex => {
            ("relic.quantum_codex.name", "relic.quantum_codex.desc")
        }
    }
}

fn faction_i18n_keys(faction: moo_core::PoliticalFaction) -> (&'static str, &'static str) {
    match faction {
        moo_core::PoliticalFaction::TradeGuild => {
            ("faction.trade_guild.name", "faction.trade_guild.desc")
        }
        moo_core::PoliticalFaction::Academy => ("faction.academy.name", "faction.academy.desc"),
        moo_core::PoliticalFaction::FleetCommand => {
            ("faction.fleet_command.name", "faction.fleet_command.desc")
        }
        moo_core::PoliticalFaction::Ecologists => {
            ("faction.ecologists.name", "faction.ecologists.desc")
        }
    }
}

fn tradition_i18n_keys(tree: moo_core::TraditionTree) -> (&'static str, &'static str) {
    match tree {
        moo_core::TraditionTree::Discovery => {
            ("tradition.discovery.name", "tradition.discovery.desc")
        }
        moo_core::TraditionTree::Prosperity => {
            ("tradition.prosperity.name", "tradition.prosperity.desc")
        }
        moo_core::TraditionTree::Supremacy => {
            ("tradition.supremacy.name", "tradition.supremacy.desc")
        }
        moo_core::TraditionTree::Harmony => ("tradition.harmony.name", "tradition.harmony.desc"),
    }
}

fn ascension_i18n_keys(perk: moo_core::AscensionPerk) -> (&'static str, &'static str) {
    match perk {
        moo_core::AscensionPerk::CyberneticEvolution => (
            "ascension.cybernetic_evolution.name",
            "ascension.cybernetic_evolution.desc",
        ),
        moo_core::AscensionPerk::PsionicAwakening => (
            "ascension.psionic_awakening.name",
            "ascension.psionic_awakening.desc",
        ),
        moo_core::AscensionPerk::WorldShaper => (
            "ascension.world_shaper.name",
            "ascension.world_shaper.desc",
        ),
        moo_core::AscensionPerk::MegastructureMaster => (
            "ascension.megastructure_master.name",
            "ascension.megastructure_master.desc",
        ),
    }
}
