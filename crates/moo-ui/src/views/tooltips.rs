use egui::{Color32, Pos2, Rect, RichText, Vec2};
use moo_core::{
    BreakdownLabel, BuildingDef, ExplorationState, GameEngine, HullDef, PlanetSize,
    ResourceBreakdown, ShipDesign, SystemId,
};

use crate::{i18n::I18n, sprites::SpriteAtlas};

/// Übersetzt eine `BreakdownLabel`-Variante in den lokalisierten Text (M136).
#[must_use]
pub fn breakdown_label_text(label: BreakdownLabel, i18n: &I18n) -> &str {
    let key = match label {
        BreakdownLabel::Base => "breakdown.item.base",
        BreakdownLabel::Buildings => "breakdown.item.buildings",
        BreakdownLabel::SpeciesTraits => "breakdown.item.species_traits",
        BreakdownLabel::Taxes => "breakdown.item.taxes",
        BreakdownLabel::TradeGoods => "breakdown.item.trade_goods",
        BreakdownLabel::PlanetSpecial => "breakdown.item.planet_special",
        BreakdownLabel::CitizenTier => "breakdown.item.citizen_tier",
        BreakdownLabel::Edicts => "breakdown.item.edicts",
        BreakdownLabel::Morale => "breakdown.item.morale",
        BreakdownLabel::Pollution => "breakdown.item.pollution",
        BreakdownLabel::SystemWonder => "breakdown.item.system_wonder",
        BreakdownLabel::BlackHole => "breakdown.item.black_hole",
        BreakdownLabel::Governor => "breakdown.item.governor",
        BreakdownLabel::Council => "breakdown.item.council",
        BreakdownLabel::Megastructures => "breakdown.item.megastructures",
        BreakdownLabel::TradeAgreements => "breakdown.item.trade_agreements",
        BreakdownLabel::TradeRoutes => "breakdown.item.trade_routes",
        BreakdownLabel::Consumption => "breakdown.item.consumption",
        BreakdownLabel::BuildingMaintenance => "breakdown.item.building_maintenance",
        BreakdownLabel::LeaderUpkeep => "breakdown.item.leader_upkeep",
        BreakdownLabel::SpyUpkeep => "breakdown.item.spy_upkeep",
        BreakdownLabel::EmpireEdicts => "breakdown.item.empire_edicts",
        BreakdownLabel::Colonies => "breakdown.item.colonies",
    };
    i18n.t(key)
}

fn value_color(val: i32) -> Color32 {
    if val > 0 {
        Color32::from_rgb(105, 232, 140)
    } else if val < 0 {
        Color32::from_rgb(255, 112, 112)
    } else {
        Color32::from_rgb(190, 200, 218)
    }
}

/// Zeichnet eine farbcodierte Ressourcen-Aufschlüsselung für Tooltips (M136).
pub fn draw_breakdown_tooltip(
    ui: &mut egui::Ui,
    title: &str,
    breakdown: &ResourceBreakdown,
    i18n: &I18n,
) {
    ui.set_min_width(205.0);
    ui.label(
        RichText::new(title)
            .strong()
            .color(Color32::from_rgb(135, 220, 255)),
    );
    ui.separator();

    if breakdown.entries.is_empty() {
        ui.horizontal(|ui| {
            ui.label(i18n.t("breakdown.item.base"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.colored_label(value_color(0), "0");
            });
        });
    } else {
        for entry in &breakdown.entries {
            ui.horizontal(|ui| {
                ui.label(breakdown_label_text(entry.label, i18n));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.colored_label(
                        value_color(entry.amount),
                        RichText::new(format!("{:+}", entry.amount)).monospace(),
                    );
                });
            });
        }
    }

    ui.separator();
    ui.horizontal(|ui| {
        ui.label(RichText::new(i18n.t("breakdown.net")).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.colored_label(
                value_color(breakdown.net),
                RichText::new(format!("{:+}", breakdown.net))
                    .strong()
                    .monospace(),
            );
        });
    });
}

/// Einheitlich formatierter Gebäude-Tooltip (Kosten, Bauzeit, Unterhalt, Effekte, Beschreibung) (M136).
pub fn draw_building_tooltip(
    ui: &mut egui::Ui,
    def: &BuildingDef,
    turns: Option<u32>,
    effects_summary: &str,
    i18n: &I18n,
) {
    ui.set_max_width(270.0);
    ui.label(
        RichText::new(i18n.building_name(def))
            .strong()
            .color(Color32::from_rgb(135, 220, 255)),
    );
    ui.separator();
    let turns_str = match turns {
        Some(t) => i18n.tf("starmap.turns_short", &[("turns", &t.to_string())]),
        None => "∞".to_string(),
    };
    ui.horizontal(|ui| {
        ui.weak(format!("{}:", i18n.t("tooltip.cost")));
        ui.label(RichText::new(format!("{} P", def.cost)).monospace());
        ui.separator();
        ui.weak(format!("{}:", i18n.t("tooltip.build_time")));
        ui.label(RichText::new(turns_str).monospace());
    });
    if def.maintenance > 0 || def.energy_upkeep > 0 {
        ui.horizontal(|ui| {
            ui.weak(format!("{}:", i18n.t("tooltip.upkeep")));
            let mut up = Vec::new();
            if def.maintenance > 0 {
                up.push(format!("-{} Cr", def.maintenance));
            }
            if def.energy_upkeep > 0 {
                up.push(format!("-{} E", def.energy_upkeep));
            }
            ui.colored_label(
                Color32::from_rgb(255, 145, 120),
                RichText::new(up.join(" · ")).monospace(),
            );
        });
    }
    if !effects_summary.is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.weak(format!("{}:", i18n.t("tooltip.effects")));
            ui.colored_label(Color32::from_rgb(125, 232, 165), effects_summary);
        });
    }
    let desc = i18n.building_desc(def);
    if !desc.is_empty() {
        ui.add_space(3.0);
        ui.small(desc);
    }
}

/// Einheitlich formatierter Schiffs-Tooltip (Kosten, Bauzeit, Werte, Waffen/Systeme) (M136).
pub fn draw_ship_tooltip(
    ui: &mut egui::Ui,
    design: &ShipDesign,
    hull: Option<&HullDef>,
    turns: Option<u32>,
    i18n: &I18n,
) {
    ui.set_max_width(270.0);
    let hull_label = hull.map_or_else(
        || design.hull_id.as_str().to_string(),
        |h| i18n.hull_name(h).to_string(),
    );
    ui.label(
        RichText::new(format!(
            "{} ({hull_label})",
            i18n.display_ship_name(&design.name)
        ))
        .strong()
        .color(Color32::from_rgb(135, 220, 255)),
    );
    ui.separator();
    let turns_str = match turns {
        Some(t) => i18n.tf("starmap.turns_short", &[("turns", &t.to_string())]),
        None => "∞".to_string(),
    };
    ui.horizontal(|ui| {
        ui.weak(format!("{}:", i18n.t("tooltip.cost")));
        ui.label(RichText::new(format!("{} P", design.cost)).monospace());
        ui.separator();
        ui.weak(format!("{}:", i18n.t("tooltip.build_time")));
        ui.label(RichText::new(turns_str).monospace());
    });
    let speed_str = format!("{:.0}", design.speed);
    ui.colored_label(
        Color32::from_rgb(185, 215, 240),
        RichText::new(i18n.tf(
            "planet_screen.ship_stats_full",
            &[
                ("hp", &design.max_hp.to_string()),
                ("atk", &design.attack.to_string()),
                ("sh", &design.shields.to_string()),
                ("arm", &design.armor.to_string()),
                ("spd", &speed_str),
            ],
        ))
        .small(),
    );
    if !design.weapons.is_empty() || !design.systems.is_empty() {
        ui.add_space(2.0);
        let mut gear = Vec::new();
        for w in &design.weapons {
            gear.push(w.as_str().replace('_', " "));
        }
        for s in &design.systems {
            gear.push(s.as_str().replace('_', " "));
        }
        ui.small(gear.join(" · "));
    }
}

/// Kompakte System-Hover-Vorschaukarte auf der Galaxiekarte (respektiert Fog of War) (M136).
pub fn draw_system_hover_card(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    system_id: SystemId,
    anchor_pos: Pos2,
    map_rect: Rect,
) {
    let state = engine.state();
    let vis = state.exploration_state(system_id);
    if vis == ExplorationState::Unknown {
        return;
    }
    let Some(sys) = state.galaxy.system(system_id) else {
        return;
    };

    let card_w = 235.0_f32;
    let card_h = 128.0_f32;
    let x = if anchor_pos.x + 22.0 + card_w <= map_rect.right() - 8.0 {
        anchor_pos.x + 22.0
    } else {
        (anchor_pos.x - card_w - 18.0).max(map_rect.left() + 8.0)
    };
    let y = (anchor_pos.y - 24.0).clamp(
        map_rect.top() + 8.0,
        (map_rect.bottom() - card_h - 8.0).max(map_rect.top() + 8.0),
    );

    egui::Area::new(egui::Id::new("starmap_system_hover_card"))
        .fixed_pos(Pos2::new(x, y))
        .interactable(false)
        .order(egui::Order::Tooltip)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style())
                .fill(Color32::from_rgba_unmultiplied(12, 18, 32, 240))
                .stroke(egui::Stroke::new(
                    1.2_f32,
                    Color32::from_rgb(75, 130, 185),
                ))
                .corner_radius(7.0)
                .inner_margin(egui::Margin::symmetric(10, 8))
                .show(ui, |ui| {
                    ui.set_max_width(card_w);
                    if vis != ExplorationState::Explored {
                        ui.label(
                            RichText::new("?")
                                .strong()
                                .size(14.0)
                                .color(Color32::from_rgb(165, 185, 215)),
                        );
                        ui.small(i18n.t("starmap.hover.unexplored"));
                        return;
                    }

                    // Systemname & Besitzer
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(&sys.name)
                                .strong()
                                .size(14.0)
                                .color(Color32::from_rgb(155, 230, 255)),
                        );
                    });

                    let owner_col = state.colonies.iter().find(|c| c.system_id == sys.id);
                    if let Some(col) = owner_col {
                        let owner_name = state
                            .empire_by_id(col.owner)
                            .map(|e| e.name.as_str())
                            .unwrap_or("?");
                        let col_tint = if col.owner == state.empire.id {
                            Color32::from_rgb(105, 235, 150)
                        } else {
                            Color32::from_rgb(245, 175, 105)
                        };
                        ui.colored_label(
                            col_tint,
                            RichText::new(i18n.tf(
                                "starmap.hover.owner",
                                &[("owner", owner_name)],
                            ))
                            .small(),
                        );
                    } else {
                        ui.weak(RichText::new(i18n.t("starmap.hover.uninhabited")).small());
                    }

                    ui.add_space(4.0);
                    ui.small(i18n.tf(
                        "starmap.hover.planets",
                        &[("count", &sys.planets.len().to_string())],
                    ));

                    // Kleine Planeten-Icons (Biom-Sprite + Größe)
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                        for planet in &sys.planets {
                            let px = match planet.size {
                                PlanetSize::Tiny => 14.0,
                                PlanetSize::Small => 17.0,
                                PlanetSize::Medium => 20.0,
                                PlanetSize::Large => 23.0,
                                PlanetSize::Huge => 26.0,
                            };
                            let has_col = state.colony_on_planet(planet.id).is_some();
                            ui.vertical(|ui| {
                                ui.set_max_width(48.0);
                                ui.horizontal(|ui| {
                                    if let Some(tex) = sprites.planet(planet.biome) {
                                        ui.add(egui::Image::new((tex.id(), Vec2::splat(px))));
                                    }
                                    if has_col {
                                        ui.colored_label(
                                            Color32::from_rgb(95, 235, 145),
                                            RichText::new("•").size(10.0),
                                        );
                                    }
                                });
                                ui.label(
                                    RichText::new(i18n.biome(planet.biome))
                                        .size(9.0)
                                        .color(Color32::from_rgb(175, 195, 220)),
                                );
                            });
                        }
                    });

                    // Stationierte sichtbare Flotten (respektiert Fog of War / Sensorreichweite)
                    let orbiting: Vec<_> = state
                        .fleets_orbiting(sys.id)
                        .into_iter()
                        .filter(|f| state.is_fleet_visible(f))
                        .collect();
                    if !orbiting.is_empty() {
                        ui.add_space(3.0);
                        ui.separator();
                        let ship_total: usize = orbiting.iter().map(|f| f.ships.len()).sum();
                        let hostile = orbiting.iter().any(|f| f.owner != state.empire.id);
                        let fl_col = if hostile {
                            Color32::from_rgb(255, 125, 115)
                        } else {
                            Color32::from_rgb(120, 228, 255)
                        };
                        ui.colored_label(
                            fl_col,
                            RichText::new(format!(
                                "{} ({}★)",
                                i18n.tf(
                                    "starmap.hover.fleets",
                                    &[("count", &orbiting.len().to_string())]
                                ),
                                ship_total
                            ))
                            .small(),
                        );
                    }
                });
        });
}
