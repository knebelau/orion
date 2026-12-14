use egui::{Color32, RichText, ScrollArea};
use moo_core::{ColonyId, FleetId, GameEngine, GameEvent, SystemId};

use crate::{i18n::I18n, responsive::UiLayout};

/// Sprungziel für einen Eintrag im Rundenbeginn-Infofenster (M90).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnReportTarget {
    Colony(ColonyId),
    System(SystemId),
    Fleet(FleetId),
    Tech,
    Leaders,
}

/// Einzelne Meldung im Rundenbeginn-Infofenster (M90).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurnReportEntry {
    pub badge: &'static str,
    pub accent: [u8; 3],
    pub text: String,
    pub target: Option<TurnReportTarget>,
    pub major: bool,
}

/// Zustand des Rundenbeginn-Infofensters (M90).
#[derive(Debug, Clone)]
pub struct TurnReportState {
    pub open: bool,
    pub turn: u32,
    pub enabled: bool,
    pub only_major: bool,
    pub entries: Vec<TurnReportEntry>,
}

impl Default for TurnReportState {
    fn default() -> Self {
        Self {
            open: false,
            turn: 1,
            enabled: true,
            only_major: false,
            entries: Vec::new(),
        }
    }
}

impl TurnReportState {
    /// Sammelt alle relevanten Ereignisse aus `EndTurn` für das Infofenster zu Rundenbeginn (M90).
    pub fn populate_from_events(
        &mut self,
        events: &[GameEvent],
        engine: &GameEngine,
        i18n: &I18n,
    ) {
        self.entries.clear();
        self.turn = engine.state().turn;
        let state = engine.state();
        let db = engine.db();

        let player_id = state.empire.id;
        let is_player_colony = |cid: ColonyId| -> bool {
            state
                .colonies
                .iter()
                .any(|c| c.id == cid && c.owner == player_id)
        };
        let is_player_fleet = |fid: FleetId| -> bool {
            state
                .fleet(fid)
                .is_some_and(|f| f.owner == player_id)
        };
        let colony_name = |cid: ColonyId| -> String {
            state
                .colonies
                .iter()
                .find(|c| c.id == cid)
                .and_then(|c| state.galaxy.planet(c.planet_id))
                .map_or_else(|| format!("#{}", cid.0), |p| p.name.clone())
        };
        let system_name = |sid: SystemId| -> String {
            state
                .galaxy
                .system(sid)
                .map_or_else(|| format!("#{}", sid.0), |s| s.name.clone())
        };

        for ev in events {
            match ev {
                GameEvent::BuildingCompleted {
                    colony_id,
                    building_id,
                } => {
                    if !is_player_colony(*colony_id) {
                        continue;
                    }
                    let bname = db
                        .building(building_id)
                        .map_or_else(|| building_id.as_str(), |b| i18n.building_name(b));
                    self.entries.push(TurnReportEntry {
                        badge: "BLD",
                        accent: [120, 225, 165],
                        text: i18n.tf(
                            "turn_report.item.building",
                            &[("building", bname), ("colony", &colony_name(*colony_id))],
                        ),
                        target: Some(TurnReportTarget::Colony(*colony_id)),
                        major: true,
                    });
                }
                GameEvent::ShipBuilt {
                    colony_id,
                    design_id,
                    fleet_id,
                    ..
                } => {
                    if !is_player_colony(*colony_id) {
                        continue;
                    }
                    let sname = state
                        .ship_design(*design_id)
                        .map_or_else(|| format!("#{}", design_id.0), |d| i18n.display_ship_name(&d.name));
                    self.entries.push(TurnReportEntry {
                        badge: "SHP",
                        accent: [110, 200, 255],
                        text: i18n.tf(
                            "turn_report.item.ship",
                            &[("ship", &sname), ("colony", &colony_name(*colony_id))],
                        ),
                        target: Some(TurnReportTarget::Fleet(*fleet_id)),
                        major: true,
                    });
                }
                GameEvent::TechResearched { tech_id } => {
                    let tname = db
                        .tech(tech_id)
                        .map_or_else(|| tech_id.as_str(), |t| i18n.tech_name(t));
                    self.entries.push(TurnReportEntry {
                        badge: "TEC",
                        accent: [140, 220, 255],
                        text: i18n.tf("turn_report.item.tech", &[("tech", tname)]),
                        target: Some(TurnReportTarget::Tech),
                        major: true,
                    });
                }
                GameEvent::PlanetTerraformed {
                    colony_id,
                    new_biome,
                    ..
                } => {
                    if !is_player_colony(*colony_id) {
                        continue;
                    }
                    self.entries.push(TurnReportEntry {
                        badge: "TER",
                        accent: [130, 235, 130],
                        text: i18n.tf(
                            "turn_report.item.terraform",
                            &[
                                ("colony", &colony_name(*colony_id)),
                                ("biome", i18n.biome(*new_biome)),
                            ],
                        ),
                        target: Some(TurnReportTarget::Colony(*colony_id)),
                        major: true,
                    });
                }
                GameEvent::ColonyUpgradedToEcopolis { colony_id } => {
                    if !is_player_colony(*colony_id) {
                        continue;
                    }
                    self.entries.push(TurnReportEntry {
                        badge: "ECO",
                        accent: [245, 210, 95],
                        text: i18n.tf(
                            "turn_report.item.ecopolis",
                            &[("colony", &colony_name(*colony_id))],
                        ),
                        target: Some(TurnReportTarget::Colony(*colony_id)),
                        major: true,
                    });
                }
                GameEvent::MegastructureStageCompleted {
                    system_id, stage, ..
                } => {
                    self.entries.push(TurnReportEntry {
                        badge: "MEG",
                        accent: [255, 205, 85],
                        text: i18n.tf(
                            "turn_report.item.megastructure",
                            &[
                                ("system", &system_name(*system_id)),
                                ("stage", &stage.to_string()),
                            ],
                        ),
                        target: Some(TurnReportTarget::System(*system_id)),
                        major: true,
                    });
                }
                GameEvent::FreightersBuilt { colony_id, count } => {
                    if !is_player_colony(*colony_id) {
                        continue;
                    }
                    self.entries.push(TurnReportEntry {
                        badge: "FRT",
                        accent: [220, 195, 120],
                        text: i18n.tf(
                            "turn_report.item.freighters",
                            &[
                                ("count", &count.to_string()),
                                ("colony", &colony_name(*colony_id)),
                            ],
                        ),
                        target: Some(TurnReportTarget::Colony(*colony_id)),
                        major: false,
                    });
                }
                GameEvent::FleetArrived {
                    fleet_id,
                    system_id,
                } => {
                    if !is_player_fleet(*fleet_id) {
                        continue;
                    }
                    // Wenn im selben Zug bereits SystemExplored für dieses System ausgelöst wurde, keinen Doppel-Eintrag anlegen.
                    if events.iter().any(|e| {
                        matches!(e, GameEvent::SystemExplored { system_id: sid } if sid == system_id)
                    }) {
                        continue;
                    }
                    self.entries.push(TurnReportEntry {
                        badge: "FLT",
                        accent: [165, 225, 165],
                        text: i18n.tf(
                            "turn_report.item.explored",
                            &[("system", &system_name(*system_id))],
                        ),
                        target: Some(TurnReportTarget::Fleet(*fleet_id)),
                        major: false,
                    });
                }
                GameEvent::SystemExplored { system_id } => {
                    self.entries.push(TurnReportEntry {
                        badge: "EXP",
                        accent: [155, 195, 255],
                        text: i18n.tf(
                            "turn_report.item.explored",
                            &[("system", &system_name(*system_id))],
                        ),
                        target: Some(TurnReportTarget::System(*system_id)),
                        major: false,
                    });
                }
                GameEvent::CrisisStarted { system_id }
                | GameEvent::MidGameCrisisStarted { system_id, .. }
                | GameEvent::PrecursorAwakened { system_id } => {
                    self.entries.push(TurnReportEntry {
                        badge: "ALT",
                        accent: [255, 105, 95],
                        text: i18n.tf(
                            "turn_report.item.crisis",
                            &[("system", &system_name(*system_id))],
                        ),
                        target: Some(TurnReportTarget::System(*system_id)),
                        major: true,
                    });
                }
                GameEvent::LeaderLeveledUp { new_level, .. } => {
                    self.entries.push(TurnReportEntry {
                        badge: "LDR",
                        accent: [235, 185, 255],
                        text: i18n.tf(
                            "turn_report.item.leader_level",
                            &[("level", &new_level.to_string())],
                        ),
                        target: Some(TurnReportTarget::Leaders),
                        major: false,
                    });
                }
                _ => {}
            }
        }

        let has_visible = self
            .entries
            .iter()
            .any(|e| !self.only_major || e.major);
        if self.enabled && has_visible {
            self.open = true;
        }
    }
}

/// Zeichnet das Rundenbeginn-Infofenster und liefert optional ein Sprungziel zurück (M90).
pub fn draw_turn_report_modal(
    ctx: &egui::Context,
    i18n: &I18n,
    state: &mut TurnReportState,
) -> Option<TurnReportTarget> {
    if !state.open {
        return None;
    }

    let layout = UiLayout::from_ctx(ctx);
    let size = layout.modal_size(520.0, 400.0);
    let mut jump_target = None;
    let mut close_clicked = false;
    let mut open = state.open;

    egui::Window::new(i18n.tf("turn_report.title", &[("turn", &state.turn.to_string())]))
        .id(egui::Id::new("orion_turn_report_modal"))
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_size(size)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.checkbox(&mut state.only_major, i18n.t("turn_report.only_major"));
                ui.separator();
                ui.checkbox(&mut state.enabled, i18n.t("turn_report.auto_open"));
            });
            ui.separator();

            let scroll_h = (ui.available_height() - 38.0).max(120.0);
            ScrollArea::vertical()
                .max_height(scroll_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let mut shown = 0_usize;
                    for entry in &state.entries {
                        if state.only_major && !entry.major {
                            continue;
                        }
                        shown += 1;
                        let col =
                            Color32::from_rgb(entry.accent[0], entry.accent[1], entry.accent[2]);
                        ui.horizontal(|ui| {
                            ui.colored_label(
                                col,
                                RichText::new(format!("[{}]", entry.badge)).strong(),
                            );
                            ui.label(&entry.text);
                            if let Some(target) = entry.target {
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui.small_button(i18n.t("turn_report.btn_go")).clicked() {
                                            jump_target = Some(target);
                                        }
                                    },
                                );
                            }
                        });
                        ui.add_space(3.0);
                    }
                    if shown == 0 {
                        ui.weak(i18n.t("turn_report.empty"));
                    }
                });

            ui.separator();
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(i18n.t("turn_report.btn_close")).clicked() {
                        close_clicked = true;
                    }
                });
            });
        });

    if jump_target.is_some() || close_clicked {
        open = false;
    }
    state.open = open;
    jump_target
}

#[cfg(test)]
mod tests {
    use moo_core::{BuildingId, GameEngine, GameEvent, TechId};

    use super::{TurnReportState, TurnReportTarget};
    use crate::i18n::{I18n, Language};

    #[test]
    fn turn_report_collects_completions_and_filters_major_items() {
        let engine = GameEngine::new(42).expect("engine");
        let i18n = I18n::load_embedded(Language::En);
        let col_id = engine.player_colony_ids()[0];
        let sys_id = engine.state().colonies[0].system_id;
        let events = vec![
            GameEvent::BuildingCompleted {
                colony_id: col_id,
                building_id: BuildingId("automated_factory".to_string()),
            },
            GameEvent::TechResearched {
                tech_id: TechId("fusion_power".to_string()),
            },
            GameEvent::SystemExplored { system_id: sys_id },
        ];

        let mut report = TurnReportState::default();
        report.populate_from_events(&events, &engine, &i18n);
        assert!(report.open);
        assert_eq!(report.entries.len(), 3);
        assert_eq!(
            report.entries[0].target,
            Some(TurnReportTarget::Colony(col_id))
        );
        assert_eq!(report.entries[1].target, Some(TurnReportTarget::Tech));
        assert!(report.entries[0].major);
        assert!(!report.entries[2].major);

        // Nur Minor-Events bei aktiviertem only_major -> Fenster bleibt zu
        let mut major_only = TurnReportState {
            only_major: true,
            ..TurnReportState::default()
        };
        major_only.populate_from_events(
            &[GameEvent::SystemExplored { system_id: sys_id }],
            &engine,
            &i18n,
        );
        assert!(!major_only.open);
    }
}
