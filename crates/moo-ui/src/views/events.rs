use std::collections::VecDeque;

use egui::{Align2, Color32, RichText, ScrollArea, Vec2};
use moo_core::{CombatOutcome, GameCommand, GameEngine, GameEvent};

use crate::sprites::SpriteAtlas;

const MAX_LOG_ENTRIES: usize = 40;

/// Kompaktes UI-Ereignis-Log der letzten Runden-Highlights (rein lesend aus `GameEvent`s).
#[derive(Debug, Default)]
pub struct EventLog {
    entries: VecDeque<String>,
}

impl EventLog {
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn push(&mut self, message: String) {
        self.entries.push_front(message);
        while self.entries.len() > MAX_LOG_ENTRIES {
            self.entries.pop_back();
        }
    }

    /// Formatiert relevante `GameEvent`s als kompakte Meldungen für das Ereignis-Log.
    pub fn record_events(&mut self, events: &[GameEvent], engine: &GameEngine) {
        let turn = engine.state().turn;
        let db = engine.db();
        let galaxy = &engine.state().galaxy;

        for event in events {
            let msg = match event {
                GameEvent::GalaxyGenerated { seed, system_count } => Some(format!(
                    "[R{turn}] Neue Galaxie generiert (Seed {seed}, {system_count} Systeme)."
                )),
                GameEvent::BuildingCompleted { building_id, .. } => {
                    let name = db
                        .building(building_id)
                        .map_or_else(|| building_id.as_str().to_string(), |b| b.name.clone());
                    Some(format!("[R{turn}] Gebäude fertiggestellt: {name}."))
                }
                GameEvent::FleetArrived { system_id, .. } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    Some(format!("[R{turn}] Flotte eingetroffen in {sys}."))
                }
                GameEvent::SystemExplored { system_id } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    Some(format!("[R{turn}] Neues System erkundet: {sys}."))
                }
                GameEvent::PlanetColonized { system_id, .. } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    Some(format!("[R{turn}] Neue Kolonie gegründet in {sys}."))
                }
                GameEvent::ColonyPopulationChanged { new_population, .. } => Some(format!(
                    "[R{turn}] Kolonie-Bevölkerung geändert (jetzt {new_population})."
                )),
                GameEvent::TechResearched { tech_id } => {
                    let name = db
                        .tech(tech_id)
                        .map_or_else(|| tech_id.as_str().to_string(), |t| t.name.clone());
                    Some(format!("[R{turn}] Technologie erforscht: {name}!"))
                }
                GameEvent::EventTriggered { event_id, .. } => {
                    let title = db
                        .event(event_id)
                        .map_or_else(|| event_id.as_str().to_string(), |e| e.title.clone());
                    Some(format!("[R{turn}] Ereignis ausgelöst: {title}."))
                }
                GameEvent::EventResolved { event_id, .. } => {
                    let title = db
                        .event(event_id)
                        .map_or_else(|| event_id.as_str().to_string(), |e| e.title.clone());
                    Some(format!("[R{turn}] Ereignis abgeschlossen: {title}."))
                }
                GameEvent::ShipBuilt { design_id, .. } => {
                    let name = engine
                        .state()
                        .ship_design(*design_id)
                        .map_or_else(|| format!("Design {}", design_id.0), |d| d.name.clone());
                    Some(format!("[R{turn}] Schiff fertiggestellt: {name}."))
                }
                GameEvent::ShipDesignSaved { name, .. } => {
                    Some(format!("[R{turn}] Schiffsdesign gespeichert: {name}."))
                }
                GameEvent::CombatResolved {
                    system_id, outcome, ..
                } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    let outcome_str = match outcome {
                        CombatOutcome::AttackerVictory => "Sieg",
                        CombatOutcome::DefenderVictory => "Niederlage",
                        CombatOutcome::Draw => "Unentschieden",
                    };
                    Some(format!("[R{turn}] Raumkampf in {sys}: {outcome_str}!"))
                }
                GameEvent::TreatyChanged {
                    target_empire,
                    new_stance,
                } => {
                    let name = engine
                        .state()
                        .empire_by_id(*target_empire)
                        .map_or_else(|| format!("Fraktion {}", target_empire.0), |e| e.name.clone());
                    Some(format!(
                        "[R{turn}] Diplomatie mit {name}: {}.",
                        new_stance.label()
                    ))
                }
                GameEvent::GiftSent {
                    target_empire,
                    credits,
                    new_trust,
                } => {
                    let name = engine
                        .state()
                        .empire_by_id(*target_empire)
                        .map_or_else(|| format!("Fraktion {}", target_empire.0), |e| e.name.clone());
                    Some(format!(
                        "[R{turn}] Geschenk an {name} (-{credits} Cr, Vertrauen {new_trust:+})."
                    ))
                }
                GameEvent::TechTraded {
                    target_empire,
                    offered,
                    received,
                } => {
                    let name = engine
                        .state()
                        .empire_by_id(*target_empire)
                        .map_or_else(|| format!("Fraktion {}", target_empire.0), |e| e.name.clone());
                    let off = db
                        .tech(offered)
                        .map_or_else(|| offered.as_str().to_string(), |t| t.name.clone());
                    let rec = db
                        .tech(received)
                        .map_or_else(|| received.as_str().to_string(), |t| t.name.clone());
                    Some(format!("[R{turn}] Tech-Tausch mit {name}: {off} ↔ {rec}."))
                }
                GameEvent::GameLoaded { turn, seed } => {
                    Some(format!("[R{turn}] Spielstand geladen (Seed {seed})."))
                }
                GameEvent::GameEnded { result } => Some(format!(
                    "[R{}] Spiel beendet – Gewinner: {} ({:?})!",
                    result.turn, result.winner_name, result.kind
                )),
                GameEvent::TurnEnded {
                    new_turn,
                    credits_delta,
                    research_delta,
                } => Some(format!(
                    "[R{new_turn}] Runde gestartet (Credits {credits_delta:+}, FP {research_delta:+})."
                )),
                GameEvent::NoOpExecuted
                | GameEvent::ColonyFocusUpdated { .. }
                | GameEvent::BuildingQueued { .. }
                | GameEvent::BuildItemCancelled { .. }
                | GameEvent::ShipQueued { .. }
                | GameEvent::ShipBuildCancelled { .. }
                | GameEvent::FleetDeparted { .. }
                | GameEvent::ResearchSelected { .. } => None,
            };

            if let Some(text) = msg {
                self.push(text);
            }
        }
    }

    /// Rendert das kompakte Ereignis-Log als unteres Panel.
    pub fn draw_panel(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("orion_event_log")
            .resizable(true)
            .default_height(92.0)
            .min_height(60.0)
            .max_height(220.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Ereignis-Log").strong());
                    ui.weak(format!("({} Einträge)", self.entries.len()));
                });
                ui.separator();
                ScrollArea::vertical().show(ui, |ui| {
                    if self.entries.is_empty() {
                        ui.weak("Noch keine Ereignisse protokolliert.");
                    } else {
                        for entry in &self.entries {
                            ui.small(entry);
                        }
                    }
                });
            });
    }
}

/// Zeichnet das Popup-Modal für das erste offene Event (Pflicht-Events zuerst).
/// Enthält keine Spiellogik – sendet bei Klick `GameCommand::ResolveEvent`.
pub fn draw_event_modal(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
) -> Option<GameCommand> {
    let active = engine
        .state()
        .pending_events
        .iter()
        .find(|e| e.mandatory)
        .or_else(|| engine.state().pending_events.first())?;

    let def = engine.db().event(&active.event_id)?;
    let mut command = None;

    egui::Window::new(&def.title)
        .id(egui::Id::new(("orion_event_modal", active.id.0)))
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .default_width(460.0)
        .show(ctx, |ui| {
            if let Some(tex) = sprites.event(&active.event_id) {
                ui.vertical_centered(|ui| {
                    ui.add(egui::Image::new((tex.id(), Vec2::new(192.0, 128.0))));
                });
                ui.add_space(6.0);
            }

            ui.horizontal(|ui| {
                if active.mandatory {
                    ui.colored_label(
                        Color32::from_rgb(255, 200, 95),
                        RichText::new("Entscheidung erforderlich").strong(),
                    );
                } else {
                    ui.colored_label(
                        Color32::from_rgb(130, 210, 255),
                        RichText::new("Optionales Ereignis").strong(),
                    );
                }

                if let Some(sys_id) = active.context_system {
                    if let Some(sys) = engine.state().galaxy.system(sys_id) {
                        ui.separator();
                        ui.weak(format!("Ort: {}", sys.name));
                    }
                }
            });

            ui.add_space(6.0);
            ui.label(&def.description);
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);

            for (idx, choice) in def.choices.iter().enumerate() {
                let available = engine.is_event_choice_available(active.id, idx);
                ui.add_enabled_ui(available, |ui| {
                    let button_text = if choice.hint.is_empty() {
                        choice.label.clone()
                    } else {
                        format!("{}  —  {}", choice.label, choice.hint)
                    };
                    if ui
                        .add_sized([ui.available_width(), 30.0], egui::Button::new(button_text))
                        .clicked()
                    {
                        command = Some(GameCommand::ResolveEvent {
                            active_id: active.id,
                            choice_index: idx,
                        });
                    }
                });
                ui.add_space(4.0);
            }
        });

    command
}
