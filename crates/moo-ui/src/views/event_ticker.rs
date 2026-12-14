use egui::{Align2, Color32, RichText, ScrollArea};
use moo_core::{
    classify_turn_events, GameEngine, GameEvent, TurnLogCategory, TurnLogEvent, TurnLogTarget,
};

use crate::{i18n::I18n, responsive::UiLayout};

/// UI-Zustand des einklappbaren Runden-Event-Tickers am Bildschirmrand (M129).
#[derive(Debug, Clone)]
pub struct EventTickerState {
    pub collapsed: bool,
    pub turn: u32,
    pub entries: Vec<TurnLogEvent>,
}

impl Default for EventTickerState {
    fn default() -> Self {
        Self {
            collapsed: false,
            turn: 1,
            entries: Vec::new(),
        }
    }
}

impl EventTickerState {
    pub fn clear(&mut self) {
        self.entries.clear();
        self.turn = 1;
    }

    pub fn populate(&mut self, events: &[GameEvent], engine: &GameEngine) {
        let turn = engine.state().turn;
        let player_id = engine.state().empire.id;
        self.turn = turn;
        self.entries = classify_turn_events(turn, events, engine.state(), player_id);
        if !self.entries.is_empty() {
            self.collapsed = false;
        }
    }
}

fn category_style(cat: TurnLogCategory) -> (&'static str, Color32) {
    match cat {
        TurnLogCategory::Build => ("BLD", Color32::from_rgb(125, 225, 160)),
        TurnLogCategory::Research => ("SCI", Color32::from_rgb(115, 200, 255)),
        TurnLogCategory::Combat => ("CMB", Color32::from_rgb(245, 110, 110)),
        TurnLogCategory::Diplomacy => ("DIP", Color32::from_rgb(205, 155, 250)),
        TurnLogCategory::TradePiracy => ("TRD", Color32::from_rgb(245, 205, 95)),
        TurnLogCategory::Exploration => ("EXP", Color32::from_rgb(120, 235, 225)),
    }
}

fn format_ticker_event(entry: &TurnLogEvent, engine: &GameEngine, i18n: &I18n) -> String {
    let state = engine.state();
    let db = engine.db();
    let colony_name = |cid| -> String {
        state
            .colonies
            .iter()
            .find(|c| c.id == cid)
            .and_then(|c| state.galaxy.planet(c.planet_id))
            .map_or_else(|| format!("#{}", cid.0), |p| p.name.clone())
    };
    let system_name = |sid| -> String {
        state
            .galaxy
            .system(sid)
            .map_or_else(|| format!("#{}", sid.0), |s| s.name.clone())
    };

    match &entry.event {
        GameEvent::BuildingCompleted {
            colony_id,
            building_id,
        } => {
            let bname = db
                .building(building_id)
                .map_or_else(|| building_id.as_str(), |b| i18n.building_name(b));
            i18n.tf(
                "turn_report.item.building",
                &[("building", bname), ("colony", &colony_name(*colony_id))],
            )
        }
        GameEvent::ShipBuilt {
            colony_id,
            design_id,
            ..
        } => {
            let sname = state
                .ship_design(*design_id)
                .map_or_else(|| format!("#{}", design_id.0), |d| i18n.display_ship_name(&d.name));
            i18n.tf(
                "ticker.item.ship",
                &[("ship", &sname), ("colony", &colony_name(*colony_id))],
            )
        }
        GameEvent::TechResearched { tech_id } => {
            let tname = db
                .tech(tech_id)
                .map_or_else(|| tech_id.as_str(), |t| i18n.tech_name(t));
            i18n.tf("ticker.item.tech", &[("tech", tname)])
        }
        GameEvent::SystemExplored { system_id } => {
            i18n.tf("ticker.item.explored", &[("system", &system_name(*system_id))])
        }
        GameEvent::FleetArrived { system_id, .. } => {
            i18n.tf("ticker.item.fleet_arrived", &[("system", &system_name(*system_id))])
        }
        GameEvent::CombatResolved { system_id, .. }
        | GameEvent::TacticalCombatStarted { system_id } => {
            i18n.tf("ticker.item.combat", &[("system", &system_name(*system_id))])
        }
        GameEvent::PlanetColonized { colony_id, .. } => {
            i18n.tf("ticker.item.colonized", &[("colony", &colony_name(*colony_id))])
        }
        GameEvent::ColonyPopulationChanged {
            colony_id,
            new_population,
        } => i18n.tf(
            "ticker.item.pop",
            &[
                ("colony", &colony_name(*colony_id)),
                ("pop", &new_population.to_string()),
            ],
        ),
        GameEvent::PlanetTerraformed { colony_id, .. } => {
            i18n.tf("ticker.item.terraformed", &[("colony", &colony_name(*colony_id))])
        }
        GameEvent::FreightersBuilt { colony_id, .. } => {
            i18n.tf("ticker.item.freighters", &[("colony", &colony_name(*colony_id))])
        }
        GameEvent::MegastructureStageCompleted { system_id, stage, .. } => i18n.tf(
            "ticker.item.megastructure",
            &[
                ("system", &system_name(*system_id)),
                ("stage", &stage.to_string()),
            ],
        ),
        GameEvent::WanderingTraderArrived { discount_pct, .. } => i18n.tf(
            "ticker.item.trader",
            &[("discount", &discount_pct.to_string())],
        ),
        GameEvent::TradeRouteRaided { .. } => i18n.t("ticker.item.raid").to_string(),
        GameEvent::TreatyChanged { .. } => i18n.t("ticker.item.treaty").to_string(),
        GameEvent::CouncilConvened { .. } => i18n.t("ticker.item.council").to_string(),
        GameEvent::CrisisStarted { system_id } | GameEvent::MidGameCrisisStarted { system_id, .. } => {
            i18n.tf("ticker.item.crisis", &[("system", &system_name(*system_id))])
        }
        _ => i18n.t("ticker.item.generic").to_string(),
    }
}

/// Berechnet den `(x, y)`-Anker-Versatz (`Align2::LEFT_BOTTOM`) für den Event-Ticker,
/// sodass er auf Desktop sauber über der Minimap liegt und nicht mit ihr überlappt.
#[must_use]
fn ticker_anchor_offset(is_mobile: bool) -> [f32; 2] {
    if is_mobile {
        [10.0, -56.0]
    } else {
        // Minimap liegt bei x = +12, bottom = -32, Höhe = 110 (+ Rahmen ~112) => Oberkante ca. -144.
        [12.0, -154.0]
    }
}

/// Zeichnet den kompakten, einklappbaren Runden-Event-Ticker am linken unteren Rand der Karte (M129).
/// Gibt bei Klick auf einen Eintrag das Sprungziel zurück.
pub fn draw_event_ticker(
    ctx: &egui::Context,
    engine: &GameEngine,
    i18n: &I18n,
    ticker: &mut EventTickerState,
) -> Option<TurnLogTarget> {
    if ticker.entries.is_empty() {
        return None;
    }

    let layout = UiLayout::from_ctx(ctx);
    let mut clicked_target = None;
    let anchor_offset = ticker_anchor_offset(layout.is_mobile);
    let width = if layout.is_mobile { 260.0 } else { 320.0 };

    egui::Area::new(egui::Id::new("orion_turn_event_ticker"))
        .anchor(Align2::LEFT_BOTTOM, anchor_offset)
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(Color32::from_rgba_unmultiplied(12, 18, 32, 232))
                .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(56, 82, 122)))
                .corner_radius(8.0)
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.set_max_width(width);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(i18n.tf(
                                "ticker.header",
                                &[
                                    ("turn", &ticker.turn.to_string()),
                                    ("count", &ticker.entries.len().to_string()),
                                ],
                            ))
                            .small()
                            .strong()
                            .color(Color32::from_rgb(165, 215, 255)),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let toggle = if ticker.collapsed { "^" } else { "v" };
                            if ui.small_button(toggle).clicked() {
                                ticker.collapsed = !ticker.collapsed;
                            }
                        });
                    });

                    if !ticker.collapsed {
                        ui.separator();
                        ScrollArea::vertical()
                            .max_height(if layout.is_mobile { 130.0 } else { 180.0 })
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                for entry in &ticker.entries {
                                    let (badge, color) = category_style(entry.category);
                                    let text = format_ticker_event(entry, engine, i18n);
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!("[{badge}]"))
                                                .small()
                                                .strong()
                                                .color(color),
                                        );
                                        if let Some(target) = entry.target {
                                            if ui
                                                .add(
                                                    egui::Button::new(
                                                        RichText::new(text).small(),
                                                    )
                                                    .frame(false),
                                                )
                                                .clicked()
                                            {
                                                clicked_target = Some(target);
                                            }
                                        } else {
                                            ui.label(RichText::new(text).small());
                                        }
                                    });
                                }
                            });
                    }
                });
        });

    clicked_target
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_event_ticker_clears_minimap_vertically() {
        let [x, y] = ticker_anchor_offset(false);
        assert_eq!(x, 12.0);
        // Minimap hat Höhe 110 + 32 Abstand von unten + Rahmen (~144 px).
        // Negativer Y-Offset (Align2::LEFT_BOTTOM) muss streng darüber liegen.
        assert!(y <= -150.0, "expected ticker above minimap, got y={y}");
    }
}
