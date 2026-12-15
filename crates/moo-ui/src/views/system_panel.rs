use egui::{Color32, ProgressBar, RichText, Vec2};
use moo_core::{
    Biome, BuildTarget, BuildingDef, BuildingId, Colony, ColonyId, EndlessProject, FleetId,
    FleetStatus, GameCommand, GameEngine, SystemId, FREIGHTER_BUILD_COST, GROWTH_THRESHOLD,
    MISSILE_BASE_BUILDING_ID, STAR_BASE_BUILDING_ID, TERRAFORM_BUILD_COST,
};

use super::starmap::star_color;
use crate::{i18n::I18n, sprites::SpriteAtlas};

/// Zeichnet das rechte Detailpanel für das aktuell ausgewählte Sternensystem
/// und gibt bei Spieler-Interaktion ggf. ein `GameCommand` zurück.
#[allow(clippy::too_many_arguments)]
pub fn draw_system_panel(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    selected: Option<SystemId>,
    selected_fleet: &mut Option<FleetId>,
    open_colony: &mut Option<ColonyId>,
    open_system_view: &mut Option<SystemId>,
    open_fleet_view: &mut Option<FleetId>,
) -> Option<GameCommand> {
    let mut pending_cmd = None;
    let state = engine.state();

    ui.heading(i18n.t("system.heading"));
    ui.separator();

    let Some(system_id) = selected else {
        ui.label(i18n.t("system.none_selected"));
        return None;
    };

    let Some(system) = state.galaxy.system(system_id) else {
        ui.label(i18n.t("system.not_found"));
        return None;
    };

    let vis = state.exploration_state(system_id);
    if vis == moo_core::ExplorationState::Unknown {
        ui.label(i18n.t("system.none_selected"));
        return None;
    }
    let explored = vis == moo_core::ExplorationState::Explored;

    ui.horizontal(|ui| {
        let color = if explored {
            star_color(system.star_type)
        } else {
            Color32::from_rgb(115, 125, 145)
        };
        let (dot_rect, _) = ui.allocate_exact_size(Vec2::splat(14.0), egui::Sense::hover());
        ui.painter().circle_filled(dot_rect.center(), 6.0, color);
        let title_text = if explored {
            system.name.as_str()
        } else {
            i18n.t("system.unknown_name")
        };
        ui.label(RichText::new(title_text).strong().size(18.0));
        if explored {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button(i18n.t("sysview.open_button")).clicked() {
                    *open_system_view = Some(system_id);
                }
            });
        }
    });

    let x_str = format!("{:.0}", system.x);
    let y_str = format!("{:.0}", system.y);
    if explored {
        ui.label(i18n.tf(
            "system.star_type",
            &[("star_type", i18n.star_type(system.star_type))],
        ));
        ui.label(i18n.tf("system.coords", &[("x", &x_str), ("y", &y_str)]));
        ui.label(i18n.tf(
            "system.planet_count",
            &[("count", &system.planets.len().to_string())],
        ));
    } else {
        ui.colored_label(
            Color32::from_rgb(175, 185, 205),
            i18n.t("system.unexplored"),
        );
        ui.label(i18n.tf("system.coords", &[("x", &x_str), ("y", &y_str)]));
    }

    // Flotten-Sektion (im Orbit oder im Anflug auf dieses System).
    if let Some(f_cmd) = draw_fleets_section(
        ui,
        engine,
        sprites,
        i18n,
        system_id,
        selected_fleet,
        open_fleet_view,
    ) {
        pending_cmd = Some(f_cmd);
    }

    // Megastruktur-Sektion (M29/M75): in eigenen Kolonie-Systemen, bei bestehender Megastruktur
    // oder mit eigener Flotte im Orbit (für Orbital-Habitate).
    let has_own_fleet_here = explored
        && state
            .fleets
            .iter()
            .any(|f| f.owner == state.empire.id && f.orbiting_system() == Some(system_id));
    if state.system_has_colony(system_id)
        || state.megastructures.contains_key(&system_id)
        || has_own_fleet_here
    {
        if let Some(m_cmd) = draw_megastructure_section(ui, engine, i18n, system_id) {
            pending_cmd = Some(m_cmd);
        }
    }

    // M83: Subraum-Blockierer in eigenen Kolonie-Systemen
    if state.system_has_colony(system_id)
        && state
            .empire
            .research
            .is_unlocked(&moo_core::TechId("subspace_snare".to_string()))
    {
        let snared = state.snared_systems.contains(&system_id);
        let label = if snared {
            i18n.t("system.snare.deactivate")
        } else {
            i18n.t("system.snare.activate")
        };
        if ui
            .add_enabled(snared || state.empire.credits >= 80, egui::Button::new(label))
            .clicked()
        {
            pending_cmd = Some(GameCommand::ToggleSubspaceSnare { system_id });
        }
    }

    // M70: Archäologische Ausgrabungsstätte im erkundeten System
    if explored {
        if let Some(site) = state
            .excavation_sites
            .iter()
            .find(|s| s.system_id == system_id)
        {
            ui.add_space(4.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.colored_label(
                    Color32::from_rgb(205, 155, 255),
                    RichText::new(i18n.t("archaeology.site.heading")).strong(),
                );
                ui.small(i18n.tf(
                    "archaeology.site.chapter",
                    &[
                        ("chapter", &site.chapter.to_string()),
                        ("max", &moo_core::MAX_EXCAVATION_CHAPTERS.to_string()),
                    ],
                ));
                if site.completed {
                    ui.colored_label(
                        Color32::from_rgb(110, 235, 175),
                        i18n.t("archaeology.site.completed"),
                    );
                } else if site.excavating {
                    ui.colored_label(
                        Color32::from_rgb(255, 215, 105),
                        i18n.t("archaeology.site.in_progress"),
                    );
                } else {
                    let has_presence = state.system_has_colony(system_id)
                        || state.fleets.iter().any(|f| {
                            f.owner == state.empire.id
                                && matches!(f.status, moo_core::FleetStatus::Orbiting(sid) if sid == system_id)
                        });
                    if has_presence {
                        if ui.button(i18n.t("archaeology.site.start")).clicked() {
                            pending_cmd = Some(GameCommand::StartExcavation { system_id });
                        }
                    } else {
                        ui.weak(i18n.t("archaeology.site.need_presence"));
                    }
                }
            });
        }

        // M71: Raumschlacht-Trümmerfeld zur Bergung durch Wissenschaftsschiffe
        if let Some(debris) = state
            .debris_fields
            .iter()
            .find(|d| d.system_id == system_id)
        {
            ui.add_space(4.0);
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.colored_label(
                    Color32::from_rgb(130, 230, 245),
                    RichText::new(i18n.t("debris.heading")).strong(),
                );
                ui.small(i18n.tf(
                    "debris.details",
                    &[
                        ("rp", &debris.research_value.to_string()),
                        ("alloys", &debris.alloys_value.to_string()),
                        ("turns", &debris.turns_remaining.to_string()),
                    ],
                ));
                if moo_core::player_has_science_vessel_in_system(state, system_id) {
                    if ui.button(i18n.t("debris.salvage")).clicked() {
                        pending_cmd = Some(GameCommand::SalvageDebris { system_id });
                    }
                } else {
                    ui.weak(i18n.t("debris.need_science_vessel"));
                }
            });
        }
    }

    ui.add_space(6.0);
    ui.separator();
    ui.label(RichText::new(i18n.t("system.orbits")).strong());
    ui.add_space(4.0);

    if !explored {
        ui.label(RichText::new(i18n.t("system.send_fleet_to_explore")).strong());
        ui.label(RichText::new(i18n.t("system.explore_hint")).italics());
        return pending_cmd;
    }

    if system.planets.is_empty() {
        ui.label(RichText::new(i18n.t("system.no_planets")).italics());
        return pending_cmd;
    }

    let colonizer_fleet = state.colonizer_fleet_in_system(system_id);

    egui::ScrollArea::vertical().show(ui, |ui| {
        for planet in &system.planets {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    if let Some(tex) = sprites.planet(planet.biome) {
                        ui.add(egui::Image::new((tex.id(), Vec2::splat(32.0))));
                    } else {
                        let (icon_rect, _) =
                            ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::hover());
                        ui.painter().circle_filled(
                            icon_rect.center(),
                            7.0,
                            biome_color(planet.biome),
                        );
                    }
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(i18n.tf(
                                "system.orbit_title",
                                &[
                                    ("index", &planet.orbit_index.to_string()),
                                    ("name", &planet.name),
                                ],
                            ))
                            .strong(),
                        );
                        ui.label(format!(
                            "{}  |  {}  |  {}",
                            i18n.biome(planet.biome),
                            i18n.planet_size(planet.size),
                            i18n.minerals(planet.minerals)
                        ));
                        if let Some(special) = planet.special {
                            ui.colored_label(
                                Color32::from_rgb(255, 215, 95),
                                RichText::new(format!(
                                    "{} ({})",
                                    i18n.planet_special_name(special),
                                    i18n.planet_special_desc(special)
                                ))
                                .small()
                                .strong(),
                            );
                        }
                        if let Some(dep) = planet.deposit {
                            ui.colored_label(
                                Color32::from_rgb(95, 232, 195),
                                RichText::new(format!(
                                    "{} ({})",
                                    i18n.resource_deposit_name(dep),
                                    i18n.resource_deposit_desc(dep)
                                ))
                                .small(),
                            );
                        }
                    });
                });

                if let Some(colony) = state.colony_on_planet(planet.id) {
                    ui.add_space(4.0);
                    ui.separator();
                    if colony.owner == state.empire.id {
                        if let Some(cmd) =
                            draw_colony_section(ui, engine, sprites, i18n, colony, open_colony)
                        {
                            pending_cmd = Some(cmd);
                        }
                    } else if let Some(cmd) = draw_foreign_colony_section(ui, engine, i18n, colony)
                    {
                        pending_cmd = Some(cmd);
                    }
                } else if let Some(fleet_id) = colonizer_fleet {
                    ui.add_space(4.0);
                    if ui
                        .button(
                            RichText::new(i18n.t("system.colonize"))
                                .strong()
                                .color(Color32::from_rgb(100, 235, 155)),
                        )
                        .clicked()
                    {
                        pending_cmd = Some(GameCommand::ColonizePlanet {
                            fleet_id,
                            planet_id: planet.id,
                        });
                    }
                }
            });
            ui.add_space(4.0);
        }
    });

    pending_cmd
}

fn draw_fleets_section(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    system_id: SystemId,
    selected_fleet: &mut Option<FleetId>,
    open_fleet_view: &mut Option<FleetId>,
) -> Option<GameCommand> {
    let mut fleet_cmd = None;
    let state = engine.state();
    let orbiting: Vec<_> = state
        .fleets_orbiting(system_id)
        .into_iter()
        .filter(|f| state.is_fleet_visible(f))
        .collect();
    let incoming: Vec<_> = state
        .fleets
        .iter()
        .filter(|f| {
            state.is_fleet_visible(f)
                && matches!(
                    f.status,
                    FleetStatus::InTransit { destination, .. } if destination == system_id
                )
        })
        .collect();

    if orbiting.is_empty() && incoming.is_empty() {
        return None;
    }

    ui.add_space(6.0);
    ui.separator();
    ui.label(RichText::new(i18n.t("system.fleets")).strong());

    for fleet in orbiting {
        let is_player = fleet.owner == state.empire.id;
        let is_selected = is_player && *selected_fleet == Some(fleet.id);
        let fleet_color = if is_player {
            Color32::from_rgb(100, 225, 255)
        } else {
            Color32::from_rgb(255, 110, 110)
        };
        egui::Frame::group(ui.style()).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                if let Some(first_ship) = fleet.ships.first() {
                    if let Some(tex) = sprites.ship(&first_ship.hull_id, !is_player) {
                        ui.add(egui::Image::new((tex.id(), Vec2::splat(32.0))));
                    }
                }
                ui.colored_label(
                    fleet_color,
                    RichText::new(i18n.display_fleet_name(&fleet.name)).strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if is_player {
                        if is_selected {
                            if ui.small_button(i18n.t("system.fleet.cancel")).clicked() {
                                *selected_fleet = None;
                            }
                        } else if ui.small_button(i18n.t("system.fleet.move")).clicked() {
                            *selected_fleet = Some(fleet.id);
                        }
                        let is_standby = state.is_fleet_standby(fleet.id);
                        let standby_txt = if is_standby {
                            RichText::new(i18n.t("system.fleet.standby_active"))
                                .color(Color32::from_rgb(135, 205, 255))
                        } else {
                            RichText::new(i18n.t("system.fleet.standby"))
                        };
                        if ui
                            .small_button(standby_txt)
                            .on_hover_text(i18n.t("system.fleet.standby_hint"))
                            .clicked()
                        {
                            fleet_cmd = Some(GameCommand::ToggleFleetStandby { fleet_id: fleet.id });
                        }
                        let is_auto = state.is_auto_exploring(fleet.id);
                        let auto_txt = if is_auto {
                            RichText::new(i18n.t("system.fleet.auto_explore_active"))
                                .color(Color32::from_rgb(95, 230, 145))
                        } else {
                            RichText::new(i18n.t("system.fleet.auto_explore"))
                        };
                        if ui.small_button(auto_txt).clicked() {
                            fleet_cmd = Some(GameCommand::ToggleAutoExplore { fleet_id: fleet.id });
                        }
                    } else {
                        ui.colored_label(
                            Color32::from_rgb(255, 130, 130),
                            RichText::new(i18n.t("system.fleet.hostile")).small(),
                        );
                    }
                    if ui.small_button(i18n.t("fleet_view.btn_inspect")).clicked() {
                        *open_fleet_view = Some(fleet.id);
                    }
                });
            });
            let ship_names: Vec<&str> = fleet.ships.iter().map(|s| s.name.as_str()).collect();
            ui.label(
                RichText::new(i18n.tf(
                    "system.fleet.ships_summary",
                    &[
                        ("ships", &ship_names.join(", ")),
                        ("hp", &fleet.total_hp().to_string()),
                        ("atk", &fleet.total_attack().to_string()),
                    ],
                ))
                .small(),
            );
            if is_selected {
                ui.colored_label(
                    Color32::from_rgb(255, 225, 110),
                    RichText::new(i18n.t("system.fleet.target_hint")).small(),
                );
            }
        });
    }

    for fleet in incoming {
        if let FleetStatus::InTransit {
            turns_remaining, ..
        } = fleet.status
        {
            ui.label(
                RichText::new(i18n.tf(
                    "system.fleet.incoming",
                    &[
                        ("name", &i18n.display_fleet_name(&fleet.name)),
                        ("turns", &turns_remaining.to_string()),
                    ],
                ))
                .small()
                .color(Color32::from_rgb(130, 220, 255)),
            );
        }
    }
    fleet_cmd
}

fn draw_megastructure_section(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    i18n: &I18n,
    system_id: SystemId,
) -> Option<GameCommand> {
    let state = engine.state();
    let db = engine.db();
    let mut cmd = None;

    ui.add_space(6.0);
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.label(
            RichText::new(i18n.t("mega.heading"))
                .strong()
                .color(Color32::from_rgb(255, 215, 95)),
        );
        if let Some(inst) = state.megastructures.get(&system_id) {
            if let Some(def) = db.megastructure(&inst.structure_id) {
                let (cr, rp) = inst.current_yields(db);
                ui.label(i18n.tf(
                    "mega.stage_status",
                    &[
                        ("name", &def.name),
                        ("stage", &inst.completed_stage.to_string()),
                        ("cr", &cr.to_string()),
                        ("rp", &rp.to_string()),
                    ],
                ));
                if inst.upgrading {
                    ui.colored_label(
                        Color32::from_rgb(130, 215, 255),
                        i18n.tf(
                            "mega.upgrading",
                            &[("turns", &inst.turns_remaining.to_string())],
                        ),
                    );
                } else if let Some(next) = def
                    .stages
                    .iter()
                    .find(|s| s.stage == inst.completed_stage + 1)
                {
                    let btn = i18n.tf(
                        "mega.btn_upgrade",
                        &[
                            ("stage", &next.stage.to_string()),
                            ("cost", &next.cost_credits.to_string()),
                        ],
                    );
                    if ui
                        .add_enabled(
                            state.empire.credits >= next.cost_credits,
                            egui::Button::new(btn),
                        )
                        .clicked()
                    {
                        cmd = Some(GameCommand::UpgradeMegastructure { system_id });
                    }
                } else {
                    ui.colored_label(Color32::from_rgb(110, 235, 160), i18n.t("mega.complete"));
                }
            }
        } else {
            let has_colony = state.system_has_colony(system_id);
            for def in &db.megastructures {
                if !has_colony && def.id.as_str() != moo_core::ORBITAL_HABITAT_ID {
                    continue;
                }
                let tech_ok = def
                    .required_tech
                    .as_ref()
                    .is_none_or(|t| state.empire.research.is_unlocked(t));
                if let Some(stage1) = def.stages.first() {
                    let btn = i18n.tf(
                        "mega.btn_start",
                        &[
                            ("name", &def.name),
                            ("cost", &stage1.cost_credits.to_string()),
                        ],
                    );
                    if ui
                        .add_enabled(
                            tech_ok && state.empire.credits >= stage1.cost_credits,
                            egui::Button::new(btn),
                        )
                        .clicked()
                    {
                        cmd = Some(GameCommand::StartMegastructure {
                            system_id,
                            structure_id: def.id.clone(),
                        });
                    }
                }
            }
        }
    });

    cmd
}

fn draw_foreign_colony_section(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    i18n: &I18n,
    colony: &Colony,
) -> Option<GameCommand> {
    let state = engine.state();
    let owner_name = state
        .empire_by_id(colony.owner)
        .map_or_else(|| format!("#{}", colony.owner.0), |e| e.name.clone());
    let mut cmd = None;

    ui.horizontal(|ui| {
        ui.colored_label(
            Color32::from_rgb(245, 130, 110),
            RichText::new(i18n.tf("colony.enemy_colony", &[("owner", &owner_name)])).strong(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(i18n.tf(
                "colony.population",
                &[
                    ("pop", &colony.population.to_string()),
                    ("max", &colony.max_population.to_string()),
                ],
            ));
        });
    });

    let has_starbase = colony
        .buildings
        .contains(&BuildingId(STAR_BASE_BUILDING_ID.to_string()));
    let has_missile = colony
        .buildings
        .contains(&BuildingId(MISSILE_BASE_BUILDING_ID.to_string()));
    if has_starbase || has_missile {
        ui.horizontal_wrapped(|ui| {
            if has_starbase {
                ui.colored_label(
                    Color32::from_rgb(245, 195, 90),
                    i18n.t("colony.defense_starbase"),
                );
            }
            if has_missile {
                ui.colored_label(
                    Color32::from_rgb(245, 150, 95),
                    i18n.t("colony.defense_missile"),
                );
            }
        });
    }

    if let Some(action_cmd) = draw_foreign_colony_actions(ui, engine, i18n, colony) {
        cmd = Some(action_cmd);
    }

    cmd
}

/// Zeichnet direkte Angriffs-/Belagerungsaktionen für eine fremde Kolonie (Krieg erklären, Blockade,
/// Bombardement, Invasion) – genutzt im System-Panel und in der System-Ansicht.
pub(crate) fn draw_foreign_colony_actions(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    i18n: &I18n,
    colony: &Colony,
) -> Option<GameCommand> {
    let state = engine.state();
    let player_id = state.empire.id;
    let own_orbit_fleets: Vec<_> = state
        .fleets
        .iter()
        .filter(|f| f.owner == player_id && f.orbiting_system() == Some(colony.system_id))
        .collect();
    if own_orbit_fleets.is_empty() {
        return None;
    }

    let mut cmd = None;
    ui.add_space(4.0);
    if state.is_peaceful_with(colony.owner) {
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(
                    RichText::new(i18n.t("diplomacy.btn.declare_war"))
                        .strong()
                        .color(Color32::from_rgb(255, 115, 115)),
                )
                .clicked()
            {
                cmd = Some(GameCommand::ProposeTreaty {
                    target_empire: colony.owner,
                    stance: moo_core::DiplomaticStance::War,
                });
            }
        });
        return cmd;
    }

    let has_hostile_fleet = state.fleets.iter().any(|f| {
        f.owner != player_id
            && !state.is_peaceful_with(f.owner)
            && f.orbiting_system() == Some(colony.system_id)
            && !f.ships.is_empty()
    });
    if has_hostile_fleet {
        ui.colored_label(
            Color32::from_rgb(245, 185, 100),
            RichText::new(i18n.t("colony.attack_blocked_fleet")).small(),
        );
        return None;
    }

    let armed_fleet = own_orbit_fleets.iter().find(|f| f.total_attack() > 0);
    let bombard_fleet = own_orbit_fleets.iter().find(|f| {
        f.total_attack() > 0 && !state.bombarded_fleets_this_turn.contains(&f.id)
    });
    let invade_fleet = own_orbit_fleets.iter().find(|f| f.troop_capacity() > 0);

    ui.horizontal_wrapped(|ui| {
        if let Some(f) = armed_fleet {
            let is_blockaded = state.blockaded_colonies.contains(&colony.id);
            let blk_key = if is_blockaded {
                "colony.btn_unblockade"
            } else {
                "colony.btn_blockade"
            };
            if ui.button(i18n.t(blk_key)).clicked() {
                cmd = Some(GameCommand::BlockadeColony {
                    fleet_id: f.id,
                    colony_id: colony.id,
                });
            }
            if let Some(bf) = bombard_fleet {
                if ui
                    .button(
                        RichText::new(i18n.t("colony.btn_bombard"))
                            .color(Color32::from_rgb(255, 155, 100)),
                    )
                    .clicked()
                {
                    cmd = Some(GameCommand::BombardColony {
                        fleet_id: bf.id,
                        colony_id: colony.id,
                    });
                }
            } else {
                ui.add_enabled(false, egui::Button::new(i18n.t("colony.btn_bombard")));
            }
        }
        if let Some(f) = invade_fleet {
            let troops = f.troop_capacity();
            let chance = moo_core::estimate_invasion_chance(troops, colony.population);
            ui.small(i18n.tf(
                "colony.siege_chance",
                &[("pct", &chance.to_string())],
            ));
            if ui
                .button(
                    RichText::new(i18n.tf(
                        "colony.btn_invade",
                        &[("troops", &troops.to_string())],
                    ))
                    .strong()
                    .color(Color32::from_rgb(255, 115, 115)),
                )
                .clicked()
            {
                cmd = Some(GameCommand::InvadeColony {
                    fleet_id: f.id,
                    colony_id: colony.id,
                });
            }
        } else {
            ui.weak(RichText::new(i18n.t("colony.attack_need_troops")).small());
        }
    });

    cmd
}

fn draw_colony_section(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    colony: &Colony,
    open_colony: &mut Option<ColonyId>,
) -> Option<GameCommand> {
    let mut cmd = None;

    ui.horizontal(|ui| {
        if ui
            .link(
                RichText::new(i18n.t("colony.own_colony"))
                    .strong()
                    .color(Color32::from_rgb(80, 225, 145)),
            )
            .clicked()
        {
            *open_colony = Some(colony.id);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .small_button(i18n.t("planet_screen.open_button"))
                .clicked()
            {
                *open_colony = Some(colony.id);
            }
            ui.label(i18n.tf(
                "colony.population",
                &[
                    ("pop", &colony.population.to_string()),
                    ("max", &colony.max_population.to_string()),
                ],
            ));
        });
    });

    if colony.population >= colony.max_population {
        ui.label(RichText::new(i18n.t("colony.max_pop_reached")).small().italics());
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
            ProgressBar::new(ratio).desired_height(12.0).text(i18n.tf(
                "colony.growth",
                &[
                    ("progress", &colony.growth_progress.to_string()),
                    ("threshold", &GROWTH_THRESHOLD.to_string()),
                ],
            )),
        );
    }

    if let Some(yields) = engine.colony_yields(colony.id) {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            let food_color = if yields.food_net > 0 {
                Color32::from_rgb(100, 225, 120)
            } else if yields.food_net < 0 {
                Color32::from_rgb(255, 110, 110)
            } else {
                Color32::from_rgb(200, 200, 200)
            };
            let food_val = format!("{:+}", yields.food_net);
            let cr_val = format!("{:+}", yields.credits);
            ui.colored_label(food_color, i18n.tf("colony.yield.food", &[("val", &food_val)]));
            ui.separator();
            ui.label(i18n.tf(
                "colony.yield.prod",
                &[("val", &yields.production.to_string())],
            ));
            ui.separator();
            ui.label(i18n.tf(
                "colony.yield.research",
                &[("val", &yields.research.to_string())],
            ));
            ui.separator();
            ui.label(i18n.tf("colony.yield.credits", &[("val", &cr_val)]));
        });
    }

    ui.add_space(4.0);
    ui.label(RichText::new(i18n.t("colony.focus_heading")).small().strong());

    if let Some(focus_cmd) = draw_focus_controls(ui, i18n, colony) {
        cmd = Some(focus_cmd);
    }

    ui.add_space(6.0);
    ui.separator();
    if let Some(build_cmd) = draw_build_queue_section(ui, engine, sprites, i18n, colony) {
        cmd = Some(build_cmd);
    }

    cmd
}

fn draw_focus_controls(ui: &mut egui::Ui, i18n: &I18n, colony: &Colony) -> Option<GameCommand> {
    let mut cmd = None;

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

    cmd
}

fn draw_build_queue_section(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    colony: &Colony,
) -> Option<GameCommand> {
    let mut cmd = None;

    ui.label(RichText::new(i18n.t("colony.queue.heading")).small().strong());
    if colony.build_queue.is_empty() {
        ui.label(RichText::new(i18n.t("colony.queue.empty")).small().italics());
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
                ui.label(RichText::new(format!("{}. {}", idx + 1, name)).small());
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
                    ui.label(RichText::new(turns_text).small());
                });
            });

            if idx == 0 {
                let ratio = (item.progress as f32 / cost.max(1) as f32).clamp(0.0, 1.0);
                ui.add(
                    ProgressBar::new(ratio)
                        .desired_height(11.0)
                        .text(format!("{}/{}", item.progress, cost)),
                );
            }
        }
    }

    ui.add_space(6.0);
    ui.label(RichText::new(i18n.t("colony.buildings.available")).small().strong());
    let available = engine.available_buildings_for_colony(colony.id);
    if available.is_empty() {
        ui.label(
            RichText::new(i18n.t("colony.buildings.all_built"))
                .small()
                .italics(),
        );
    } else {
        for def in available {
            let turns_text = match engine.estimated_turns_to_build(colony.id, def.cost) {
                Some(turns) => i18n.tf("starmap.turns_short", &[("turns", &turns.to_string())]),
                None => "∞".to_string(),
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new(i18n.building_name(def)).small())
                    .on_hover_text(format!(
                        "{}\n{}",
                        i18n.building_desc(def),
                        building_bonus_summary(def, i18n)
                    ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button(i18n.t("colony.buildings.build")).clicked() {
                        cmd = Some(GameCommand::QueueBuilding {
                            colony_id: colony.id,
                            building_id: def.id.clone(),
                        });
                    }
                    ui.label(
                        RichText::new(i18n.tf(
                            "colony.buildings.cost_turns",
                            &[("cost", &def.cost.to_string()), ("turns", &turns_text)],
                        ))
                        .small(),
                    );
                });
            });
            ui.label(
                RichText::new(building_bonus_summary(def, i18n))
                    .small()
                    .color(Color32::from_rgb(165, 180, 200)),
            );
        }
    }

    ui.add_space(6.0);
    ui.label(RichText::new(i18n.t("colony.shipbuilding")).small().strong());
    for design in &engine.state().ship_designs {
        let turns_text = match engine.estimated_turns_to_build(colony.id, design.cost) {
            Some(turns) => i18n.tf("starmap.turns_short", &[("turns", &turns.to_string())]),
            None => "∞".to_string(),
        };
        ui.horizontal(|ui| {
            if let Some(tex) = sprites.ship(&design.hull_id, false) {
                ui.add(egui::Image::new((tex.id(), Vec2::splat(28.0))));
            }
            let speed_str = format!("{:.0}", design.speed);
            ui.label(RichText::new(i18n.display_ship_name(&design.name)).small())
                .on_hover_text(i18n.tf(
                    "colony.ship_hover",
                    &[
                        ("hp", &design.max_hp.to_string()),
                        ("atk", &design.attack.to_string()),
                        ("speed", &speed_str),
                    ],
                ));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button(i18n.t("colony.buildings.build")).clicked() {
                    cmd = Some(GameCommand::QueueShip {
                        colony_id: colony.id,
                        design_id: design.id,
                    });
                }
                ui.label(
                    RichText::new(i18n.tf(
                        "colony.buildings.cost_turns",
                        &[("cost", &design.cost.to_string()), ("turns", &turns_text)],
                    ))
                    .small(),
                );
            });
        });
    }

    if !colony.buildings.is_empty() {
        ui.add_space(6.0);
        ui.label(RichText::new(i18n.t("colony.buildings.built")).small().strong());
        for building_id in &colony.buildings {
            if let Some(def) = engine.db().building(building_id) {
                ui.label(
                    RichText::new(format!(
                        "• {} ({})",
                        i18n.building_name(def),
                        building_bonus_summary(def, i18n)
                    ))
                    .small(),
                );
            }
        }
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

const fn biome_color(biome: Biome) -> Color32 {
    match biome {
        Biome::Barren => Color32::from_rgb(135, 130, 125),
        Biome::Toxic => Color32::from_rgb(155, 200, 65),
        Biome::Radiated => Color32::from_rgb(200, 110, 210),
        Biome::Tundra => Color32::from_rgb(175, 215, 230),
        Biome::Desert => Color32::from_rgb(225, 185, 105),
        Biome::Arid => Color32::from_rgb(195, 145, 95),
        Biome::Swamp => Color32::from_rgb(95, 140, 95),
        Biome::Ocean => Color32::from_rgb(65, 135, 220),
        Biome::Terran => Color32::from_rgb(75, 180, 110),
        Biome::Gaia => Color32::from_rgb(70, 225, 165),
    }
}
