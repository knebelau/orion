use egui::{Align2, Color32, RichText, ScrollArea};
use moo_core::{
    DiplomaticStance, Empire, GameCommand, GameEngine, TechId, VictoryKind, DEFAULT_SYSTEM_COUNT,
    PEACE_TREATY_COST, TRADE_AGREEMENT_CREDITS_BONUS,
};

/// Zeichnet das Diplomatie- & Fraktionen-Fenster (Verträge, Geschenke, Tech-Tausch).
pub fn draw_factions_window(
    ctx: &egui::Context,
    engine: &GameEngine,
    open: &mut bool,
) -> Option<GameCommand> {
    if !*open {
        return None;
    }

    let state = engine.state();
    let total_techs = engine.db().techs.len();
    let mut command = None;

    egui::Window::new("Diplomatie & Fraktionen")
        .open(open)
        .default_width(520.0)
        .default_height(460.0)
        .resizable(true)
        .show(ctx, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                draw_player_card(ui, engine, &state.empire, total_techs);
                ui.add_space(8.0);

                for ai in &state.ai_empires {
                    if let Some(cmd) = draw_ai_diplomacy_card(ui, engine, ai, total_techs) {
                        command = Some(cmd);
                    }
                    ui.add_space(8.0);
                }
            });
        });

    command
}

fn draw_player_card(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    empire: &Empire,
    total_techs: usize,
) {
    let state = engine.state();
    let colonies: Vec<_> = state
        .colonies
        .iter()
        .filter(|c| c.owner == empire.id)
        .collect();
    let population: u32 = colonies.iter().map(|c| c.population).sum();
    let fleets_count = state
        .fleets
        .iter()
        .filter(|f| f.owner == empire.id)
        .count();

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.colored_label(
                Color32::from_rgb(100, 225, 165),
                RichText::new(&empire.name).strong(),
            );
            ui.weak("[Spieler]");
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Kolonien: {}", colonies.len()));
            ui.separator();
            ui.label(format!("Bevölkerung: {population}"));
            ui.separator();
            ui.label(format!("Flotten: {fleets_count}"));
            ui.separator();
            ui.label(format!(
                "Techs: {}/{total_techs}",
                empire.research.unlocked_techs.len()
            ));
        });
    });
}

fn draw_ai_diplomacy_card(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    ai: &Empire,
    total_techs: usize,
) -> Option<GameCommand> {
    let state = engine.state();
    let db = engine.db();
    let mut command = None;

    let colonies: Vec<_> = state.colonies.iter().filter(|c| c.owner == ai.id).collect();
    let population: u32 = colonies.iter().map(|c| c.population).sum();
    let fleets_count = state.fleets.iter().filter(|f| f.owner == ai.id).count();
    let relation = state.relation(ai.id);
    let stance = relation.map_or(DiplomaticStance::Neutral, |r| r.stance);
    let trust = relation.map_or(0, |r| r.trust);

    let stance_color = match stance {
        DiplomaticStance::Neutral => Color32::from_rgb(200, 205, 220),
        DiplomaticStance::NonAggressionPact => Color32::from_rgb(120, 210, 255),
        DiplomaticStance::TradeAgreement => Color32::from_rgb(120, 235, 155),
        DiplomaticStance::War => Color32::from_rgb(255, 110, 110),
    };

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.colored_label(
                Color32::from_rgb(255, 165, 110),
                RichText::new(&ai.name).strong(),
            );
            ui.weak("[KI]");
            ui.separator();
            ui.colored_label(stance_color, RichText::new(stance.label()).strong());
            ui.separator();
            ui.label(format!("Vertrauen: {trust:+}"));
        });

        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Kolonien: {}", colonies.len()));
            ui.separator();
            ui.label(format!("Bevölkerung: {population}"));
            ui.separator();
            ui.label(format!("Flotten: {fleets_count}"));
            ui.separator();
            ui.label(format!(
                "Techs: {}/{total_techs}",
                ai.research.unlocked_techs.len()
            ));
        });

        ui.add_space(6.0);
        ui.label(RichText::new("Verträge & Diplomatie:").small().strong());
        ui.horizontal_wrapped(|ui| {
            if ui
                .button("Geschenk (-25 Cr, +5 Vertrauen)")
                .clicked()
            {
                command = Some(GameCommand::SendGift {
                    target_empire: ai.id,
                    credits: 25,
                });
            }

            if stance == DiplomaticStance::War {
                if ui
                    .button(format!("Frieden (-{PEACE_TREATY_COST} Cr)"))
                    .clicked()
                {
                    command = Some(GameCommand::ProposeTreaty {
                        target_empire: ai.id,
                        stance: DiplomaticStance::Neutral,
                    });
                }
            } else {
                if stance != DiplomaticStance::NonAggressionPact
                    && stance != DiplomaticStance::TradeAgreement
                    && ui.button("Nichtangriffspakt").clicked()
                {
                    command = Some(GameCommand::ProposeTreaty {
                        target_empire: ai.id,
                        stance: DiplomaticStance::NonAggressionPact,
                    });
                }

                if stance != DiplomaticStance::TradeAgreement
                    && ui
                        .button(format!(
                            "Handelsabkommen (+{TRADE_AGREEMENT_CREDITS_BONUS} Cr/R)"
                        ))
                        .clicked()
                {
                    command = Some(GameCommand::ProposeTreaty {
                        target_empire: ai.id,
                        stance: DiplomaticStance::TradeAgreement,
                    });
                }

                if stance != DiplomaticStance::Neutral && ui.button("Vertrag kündigen").clicked() {
                    command = Some(GameCommand::ProposeTreaty {
                        target_empire: ai.id,
                        stance: DiplomaticStance::Neutral,
                    });
                }

                if ui
                    .button(RichText::new("Krieg erklären").color(Color32::from_rgb(255, 130, 130)))
                    .clicked()
                {
                    command = Some(GameCommand::ProposeTreaty {
                        target_empire: ai.id,
                        stance: DiplomaticStance::War,
                    });
                }
            }
        });

        // Tech-Tausch-Bereich
        let offerable: Vec<&TechId> = state
            .empire
            .research
            .unlocked_techs
            .iter()
            .filter(|t| !ai.research.is_unlocked(t))
            .collect();
        let requestable: Vec<&TechId> = ai
            .research
            .unlocked_techs
            .iter()
            .filter(|t| !state.empire.research.is_unlocked(t))
            .collect();

        ui.add_space(6.0);
        ui.label(RichText::new("Technologie-Tausch:").small().strong());
        if stance == DiplomaticStance::War {
            ui.weak("Im Krieg ist kein Technologie-Tausch möglich.");
        } else if offerable.is_empty() || requestable.is_empty() {
            ui.weak(
                "Aktuell keine passenden Technologien zum Tauschen (beide Seiten benötigen je eine einzigartige Tech).",
            );
        } else {
            for &offer_id in &offerable {
                let offer_name = db
                    .tech(offer_id)
                    .map_or_else(|| offer_id.as_str().to_string(), |t| t.name.clone());
                for &req_id in &requestable {
                    let req_name = db
                        .tech(req_id)
                        .map_or_else(|| req_id.as_str().to_string(), |t| t.name.clone());
                    ui.horizontal(|ui| {
                        ui.small(format!("Biete: {offer_name}  ↔  Erhalte: {req_name}"));
                        if ui.small_button("Tauschen").clicked() {
                            command = Some(GameCommand::TradeTech {
                                target_empire: ai.id,
                                offer_tech: offer_id.clone(),
                                request_tech: req_id.clone(),
                            });
                        }
                    });
                }
            }
        }
    });

    command
}

/// Zeichnet den Sieg-/Niederlage-Bildschirm, sobald `state.game_result` gesetzt ist.
pub fn draw_game_over_modal(ctx: &egui::Context, engine: &GameEngine) -> Option<GameCommand> {
    let result = engine.state().game_result.as_ref()?;
    let is_victory = result.winner == engine.state().empire.id;
    let mut command = None;

    let title = if is_victory { "Sieg!" } else { "Niederlage" };
    let color = if is_victory {
        Color32::from_rgb(110, 235, 145)
    } else {
        Color32::from_rgb(255, 110, 110)
    };
    let kind_text = match result.kind {
        VictoryKind::Conquest => "Eroberungssieg",
        VictoryKind::Technology => "Technologiesieg",
    };

    egui::Window::new(title)
        .id(egui::Id::new("orion_game_over_modal"))
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .default_width(420.0)
        .show(ctx, |ui| {
            ui.colored_label(
                color,
                RichText::new(format!("{} — {kind_text}", result.winner_name))
                    .strong()
                    .size(18.0),
            );
            ui.add_space(6.0);
            if is_victory {
                ui.label(format!(
                    "Gratulation! Dein Imperium hat die Galaxie in Runde {} dominiert.",
                    result.turn
                ));
            } else {
                ui.label(format!(
                    "{} hat die Partie in Runde {} für sich entschieden.",
                    result.winner_name, result.turn
                ));
            }
            ui.add_space(12.0);
            if ui
                .add_sized(
                    [ui.available_width(), 32.0],
                    egui::Button::new(RichText::new("Neues Spiel starten").strong()),
                )
                .clicked()
            {
                command = Some(GameCommand::NewGame {
                    seed: engine.state().seed.wrapping_add(1),
                    system_count: DEFAULT_SYSTEM_COUNT,
                });
            }
        });

    command
}
