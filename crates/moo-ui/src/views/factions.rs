use egui::{Align2, Color32, RichText};
use moo_core::{Empire, GameCommand, GameEngine, VictoryKind, DEFAULT_SYSTEM_COUNT};

/// Zeichnet das Fraktionen-Übersichtsfenster (Spieler + bekannte KI-Fraktionen).
pub fn draw_factions_window(ctx: &egui::Context, engine: &GameEngine, open: &mut bool) {
    if !*open {
        return;
    }

    let state = engine.state();
    let total_techs = engine.db().techs.len();

    egui::Window::new("Bekannte Fraktionen")
        .open(open)
        .default_width(440.0)
        .resizable(true)
        .show(ctx, |ui| {
            draw_faction_card(ui, engine, &state.empire, true, total_techs);
            ui.add_space(6.0);

            for ai in &state.ai_empires {
                draw_faction_card(ui, engine, ai, false, total_techs);
                ui.add_space(6.0);
            }
        });
}

fn draw_faction_card(
    ui: &mut egui::Ui,
    engine: &GameEngine,
    empire: &Empire,
    is_player: bool,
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
    let techs_unlocked = empire.research.unlocked_techs.len();

    let accent = if is_player {
        Color32::from_rgb(100, 225, 165)
    } else {
        Color32::from_rgb(255, 145, 110)
    };
    let role_badge = if is_player { "[Spieler]" } else { "[KI]" };

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.colored_label(accent, RichText::new(&empire.name).strong());
            ui.weak(role_badge);
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Kolonien: {}", colonies.len()));
            ui.separator();
            ui.label(format!("Bevölkerung: {population}"));
            ui.separator();
            ui.label(format!("Flotten: {fleets_count}"));
            ui.separator();
            ui.label(format!("Techs: {techs_unlocked}/{total_techs}"));
        });
    });
}

/// Zeichnet den Sieg-/Niederlage-Bildschirm, sobald `state.game_result` gesetzt ist.
pub fn draw_game_over_modal(ctx: &egui::Context, engine: &GameEngine) -> Option<GameCommand> {
    let result = engine.state().game_result.as_ref()?;
    let is_victory = result.winner == engine.state().empire.id;
    let mut command = None;

    let title = if is_victory {
        "Sieg!"
    } else {
        "Niederlage"
    };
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
