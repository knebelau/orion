use egui::{Align2, Color32, ProgressBar, RichText, ScrollArea, Vec2};
use moo_core::{
    next_terraform_biome, BuildTarget, BuildingDef, Colony, ColonyAutoBuild, ColonyId,
    EndlessProject, GameCommand, GameEngine, TechId, FREIGHTER_BUILD_COST, GROWTH_THRESHOLD,
    TERRAFORM_BUILD_COST, TERRAFORM_TECH_ID,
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
        ui.add_space(6.0);

        // M32: Planeten-Oberfläche & Gebäude-Panorama (obere Hälfte)
        if let Some(pano_cmd) =
            draw_planet_panorama(ui, engine, sprites, i18n, &overview, colony, layout.is_mobile)
        {
            command = Some(pano_cmd);
        }

        ui.add_space(6.0);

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
                    if let Some(cmd) = draw_queue_card(ui, engine, sprites, i18n, colony) {
                        command = Some(cmd);
                    }
                    ui.add_space(10.0);
                    if let Some(cmd) =
                        draw_available_buildings_card(ui, engine, sprites, i18n, colony)
                    {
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
                        if let Some(cmd) = draw_queue_card(ui, engine, sprites, i18n, colony) {
                            command = Some(cmd);
                        }
                        ui.add_space(10.0);
                        if let Some(cmd) =
                            draw_available_buildings_card(ui, engine, sprites, i18n, colony)
                        {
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BuildingSlotZone {
    Orbit,
    Horizon,
    Surface,
}

fn building_slot_zone(id: &moo_core::BuildingId) -> BuildingSlotZone {
    match id.as_str() {
        "orbital_shipyard"
        | "star_base"
        | "star_fortress"
        | "artemis_system_net"
        | "planetary_shield_gen" => BuildingSlotZone::Orbit,
        "fusion_plant" | "robo_miner_plant" | "missile_base" => BuildingSlotZone::Horizon,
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

/// Gekapselte Slot-Zeichenfunktion für ein Gebäude in der Planeten-Landschaft (M32/M33).
/// Nutzt ganzzahlige Skalierung (`scale` × 32 px), Bodenschatten und Hover-/Auswahl-Highlight.
#[allow(clippy::too_many_arguments)]
fn draw_building_slot(
    painter: &egui::Painter,
    sprites: &SpriteAtlas,
    building_id: &moo_core::BuildingId,
    zone: BuildingSlotZone,
    center: egui::Pos2,
    scale: u32,
    hovered: bool,
    selected: bool,
) -> egui::Rect {
    let px = (32 * scale.max(1)) as f32;
    let snapped = egui::Pos2::new(center.x.round(), center.y.round());
    let slot_rect = egui::Rect::from_center_size(snapped, Vec2::splat(px));

    // Bodenschatten für Horizont- und Oberflächengebäude
    if matches!(zone, BuildingSlotZone::Horizon | BuildingSlotZone::Surface) {
        let shadow_rect = egui::Rect::from_center_size(
            egui::Pos2::new(snapped.x, slot_rect.max.y - 2.0),
            Vec2::new(px * 0.78, (3 * scale.max(1)) as f32),
        );
        painter.rect_filled(
            shadow_rect,
            px * 0.15,
            Color32::from_rgba_unmultiplied(0, 0, 0, 105),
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

/// Zeichnet das visuelle Planeten-Panorama mit Pixelart-Biom-Hintergrund und 1:1-Gebäude-Sprites (M32/M33).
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

    let pano_h = if is_mobile { 126.0 } else { 210.0 };
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), pano_h), egui::Sense::click());
    let painter = ui.painter_at(rect);
    let horizon_y = rect.min.y + rect.height() * 0.56;

    // 1. Pixelart-Biom-Panorama (320x120 NEAREST) mit prozeduralem Fallback
    if let Some(pano_tex) = sprites.biome_panorama(overview.biome) {
        let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::Pos2::new(1.0, 1.0));
        painter.image(pano_tex.id(), rect, uv, Color32::WHITE);
        painter.rect_stroke(
            rect,
            4.0,
            egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(120, 145, 180, 95)),
            egui::StrokeKind::Inside,
        );
    } else {
        let (sky_col, hill_col, ground_col) = biome_panorama_palette(overview.biome);
        painter.rect_filled(rect, 6.0, sky_col);
        for i in 0..24_u32 {
            let h = i.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let sx = rect.min.x + ((h & 0xFFFF) as f32 / 65535.0) * rect.width();
            let sy = rect.min.y + (((h >> 16) & 0xFFFF) as f32 / 65535.0) * (rect.height() * 0.45);
            painter.circle_filled(
                egui::Pos2::new(sx, sy),
                1.1_f32,
                Color32::from_rgba_unmultiplied(230, 240, 255, 130),
            );
        }
        for hill_i in 0..5 {
            let hx = rect.min.x + rect.width() * (0.1 + hill_i as f32 * 0.21);
            let hr = rect.height() * (0.34 + (hill_i % 2) as f32 * 0.08);
            painter.circle_filled(egui::Pos2::new(hx, horizon_y + hr * 0.35), hr, hill_col);
        }
        let ground_rect =
            egui::Rect::from_min_max(egui::Pos2::new(rect.min.x, horizon_y), rect.max);
        painter.rect_filled(ground_rect, 0.0, ground_col);
    }

    // 1b. Civ-3-inspirierte Sci-Fi-Arkologie-Skyline (wächst dynamisch mit der Bevölkerung)
    let hab_count = (colony.population as usize).clamp(1, 14);
    let skyline_y = rect.min.y + rect.height() * 0.67;
    let mut prev_anchor: Option<egui::Pos2> = None;
    for i in 0..hab_count {
        let frac = (i as f32 + 0.5) / (hab_count as f32);
        let hx = (rect.min.x + 38.0 + frac * (rect.width() - 76.0).max(20.0)).round();
        let tw = if is_mobile { 8.0 } else { 13.0 };
        let th = if is_mobile {
            10.0 + ((i * 7) % 9) as f32
        } else {
            16.0 + ((i * 11) % 20) as f32
        };
        let hy = (skyline_y + ((i % 3) as f32 - 1.0) * 3.0).round();
        let tower = egui::Rect::from_min_max(
            egui::Pos2::new(hx - tw * 0.5, hy - th),
            egui::Pos2::new(hx + tw * 0.5, hy),
        );

        // Optionale Skybridge zwischen benachbarten Arkologie-Türmen
        if let Some(prev) = prev_anchor {
            if !is_mobile && i % 2 == 1 {
                let bridge_y = (hy - th * 0.55).max(prev.y);
                painter.line_segment(
                    [egui::Pos2::new(prev.x, bridge_y), egui::Pos2::new(hx, bridge_y)],
                    egui::Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(120, 155, 195, 165)),
                );
            }
        }
        prev_anchor = Some(egui::Pos2::new(hx, hy - th * 0.55));

        // 2.5D-Arkologie: sonnenbeschienene linke + schattierte rechte Fassade + Turmspitze
        painter.rect_filled(tower, 0.0, Color32::from_rgba_unmultiplied(68, 86, 114, 225));
        let shaded_half = egui::Rect::from_min_max(
            egui::Pos2::new(hx + 1.0, hy - th),
            egui::Pos2::new(hx + tw * 0.5, hy),
        );
        painter.rect_filled(
            shaded_half,
            0.0,
            Color32::from_rgba_unmultiplied(36, 48, 70, 232),
        );
        // Dachkrone / kleine Kuppel oder Antennenspitze
        if i.is_multiple_of(3) {
            painter.circle_filled(
                egui::Pos2::new(hx, hy - th),
                tw * 0.36,
                Color32::from_rgba_unmultiplied(110, 195, 225, 210),
            );
        } else {
            painter.line_segment(
                [
                    egui::Pos2::new(hx, hy - th),
                    egui::Pos2::new(hx, hy - th - 5.0),
                ],
                egui::Stroke::new(1.2_f32, Color32::from_rgb(175, 200, 228)),
            );
            painter.circle_filled(
                egui::Pos2::new(hx, hy - th - 5.5),
                1.3_f32,
                Color32::from_rgb(120, 235, 255),
            );
        }
        painter.rect_stroke(
            tower,
            0.0,
            egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(16, 22, 36, 220)),
            egui::StrokeKind::Outside,
        );
        // Beleuchtete Fensterreihen (warmes Gold & Cyan)
        let mut wy = hy - th + 3.0;
        while wy < hy - 3.0 {
            let win = egui::Rect::from_min_size(
                egui::Pos2::new(hx - tw * 0.32, wy),
                Vec2::new(3.0, 2.0),
            );
            let win_col = if (i + wy as usize).is_multiple_of(3) {
                Color32::from_rgb(130, 232, 255)
            } else {
                Color32::from_rgb(252, 226, 132)
            };
            painter.rect_filled(win, 0.0, win_col);
            wy += 4.5;
        }
    }

    // Civ-3-Namensplakette oben links im Panorama
    let badge_text = format!(
        "{}  |  Pop {}/{}",
        overview.planet_name, colony.population, colony.max_population
    );
    let badge_rect = egui::Rect::from_min_size(
        egui::Pos2::new(rect.min.x + 8.0, rect.min.y + 7.0),
        Vec2::new((badge_text.len() as f32 * 6.8 + 16.0).min(rect.width() * 0.65), 20.0),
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

    // 2. Gebaute Gebäude auf ihre jeweiligen Zonen-Slots verteilen (Orbit / Horizont / Oberfläche)
    let mut orbit_blds = Vec::new();
    let mut horizon_blds = Vec::new();
    let mut surface_blds = Vec::new();
    for bid in &colony.buildings {
        match building_slot_zone(bid) {
            BuildingSlotZone::Orbit => orbit_blds.push(bid),
            BuildingSlotZone::Horizon => horizon_blds.push(bid),
            BuildingSlotZone::Surface => surface_blds.push(bid),
        }
    }

    let hover_pos = response.hover_pos();
    let click_pos = if response.clicked() {
        response.interact_pointer_pos()
    } else {
        None
    };

    // Ganzzahlige Skalierung: 1x (32px) mobil, 2x (64px) auf Desktop
    let sprite_scale: u32 = if is_mobile { 1 } else { 2 };
    let slot_px = (32 * sprite_scale) as f32;

    let zones = [
        (BuildingSlotZone::Orbit, orbit_blds, rect.min.y + rect.height() * 0.21),
        (BuildingSlotZone::Horizon, horizon_blds, rect.min.y + rect.height() * 0.53),
        (BuildingSlotZone::Surface, surface_blds, rect.min.y + rect.height() * 0.79),
    ];

    for (zone, list, row_y) in zones {
        let count = list.len();
        for (idx, bid) in list.into_iter().enumerate() {
            let frac = (idx as f32 + 1.0) / (count as f32 + 1.0);
            let margin = (slot_px * 0.6).max(28.0);
            let cx = rect.min.x + margin + frac * (rect.width() - margin * 2.0).max(20.0);
            let center = egui::Pos2::new(cx.round(), row_y.round());
            let hit_rect = egui::Rect::from_center_size(center, Vec2::splat(slot_px));
            let is_hovered = hover_pos.is_some_and(|hp| hit_rect.contains(hp));
            let is_sel = selected_bld.as_ref() == Some(bid);
            let slot_rect = draw_building_slot(
                &painter,
                sprites,
                bid,
                zone,
                center,
                sprite_scale,
                is_hovered,
                is_sel,
            );

            if is_hovered {
                if let Some(def) = engine.db().building(bid) {
                    egui::show_tooltip_at_pointer(
                        ui.ctx(),
                        ui.layer_id(),
                        egui::Id::new(("pano_bld_tip", bid.as_str())),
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
                    selected_bld = if is_sel { None } else { Some(bid.clone()) };
                }
            }
        }
    }

    if colony.buildings.is_empty() {
        painter.text(
            egui::Pos2::new(rect.center().x, rect.max.y - 14.0),
            egui::Align2::CENTER_BOTTOM,
            i18n.t("panorama.empty_hint"),
            egui::FontId::proportional(11.5),
            Color32::from_rgba_unmultiplied(235, 240, 250, 200),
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
                            ui.add(egui::Image::new((tex.id(), Vec2::splat(32.0))));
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
    sprites: &SpriteAtlas,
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
                                ui.add(egui::Image::new((tex.id(), Vec2::splat(24.0))));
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

fn draw_available_buildings_card(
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
                    if let Some(tex) = sprites.building(&def.id) {
                        ui.add(egui::Image::new((tex.id(), Vec2::splat(32.0))));
                    }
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
