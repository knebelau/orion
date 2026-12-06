use egui::{Align2, Color32, RichText, ScrollArea};
use moo_core::{CombatOutcome, CombatReportId, GameEngine};

/// Zeichnet das Kampfbericht-Modal (Rundenverlauf, Verluste, Ergebnis).
pub fn draw_combat_report_modal(
    ctx: &egui::Context,
    engine: &GameEngine,
    active_report: &mut Option<CombatReportId>,
) {
    let Some(report_id) = *active_report else {
        return;
    };
    let Some(report) = engine.state().combat_report(report_id) else {
        *active_report = None;
        return;
    };

    let mut close_clicked = false;

    egui::Window::new(format!("Kampfbericht – {}", report.system_name))
        .id(egui::Id::new(("orion_combat_report", report.id.0)))
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .default_width(460.0)
        .show(ctx, |ui| {
            let (outcome_text, outcome_color) = match report.outcome {
                CombatOutcome::AttackerVictory => {
                    ("Sieg! Feindliche Flotte zerstört.", Color32::from_rgb(110, 230, 135))
                }
                CombatOutcome::DefenderVictory => {
                    ("Niederlage! Eigene Flotte verloren.", Color32::from_rgb(255, 110, 110))
                }
                CombatOutcome::Draw => (
                    "Unentschieden! Beide Seiten konnten keinen Sieg erringen.",
                    Color32::from_rgb(245, 210, 100),
                ),
            };

            ui.colored_label(outcome_color, RichText::new(outcome_text).strong().size(15.0));
            ui.weak(format!(
                "Runde {} · {} vs. {}",
                report.turn, report.attacker_name, report.defender_name
            ));

            ui.add_space(6.0);
            ui.separator();

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Eigene Flotte").strong());
                    ui.label(format!("Überlebend: {}", report.attacker_survivors));
                    if report.attacker_ships_lost.is_empty() {
                        ui.weak("Verluste: Keine");
                    } else {
                        ui.colored_label(
                            Color32::from_rgb(255, 130, 130),
                            format!("Verluste: {}", report.attacker_ships_lost.join(", ")),
                        );
                    }
                });
                ui.separator();
                ui.vertical(|ui| {
                    ui.label(RichText::new("Gegner").strong());
                    ui.label(format!("Überlebend: {}", report.defender_survivors));
                    if report.defender_ships_lost.is_empty() {
                        ui.weak("Verluste: Keine");
                    } else {
                        ui.colored_label(
                            Color32::from_rgb(130, 225, 150),
                            format!("Zerstört: {}", report.defender_ships_lost.join(", ")),
                        );
                    }
                });
            });

            ui.add_space(6.0);
            ui.separator();
            ui.label(RichText::new("Rundenverlauf").strong());

            ScrollArea::vertical().max_height(160.0).show(ui, |ui| {
                for r in &report.rounds {
                    ui.small(format!(
                        "Runde {}: Eigener Schaden {} (Gegner -{} Schiffe) | Gegnerschaden {} (Eigene -{} Schiffe)",
                        r.round,
                        r.attacker_damage_dealt,
                        r.defender_losses,
                        r.defender_damage_dealt,
                        r.attacker_losses
                    ));
                }
            });

            ui.add_space(8.0);
            if ui
                .add_sized([ui.available_width(), 28.0], egui::Button::new("Schließen"))
                .clicked()
            {
                close_clicked = true;
            }
        });

    if close_clicked {
        *active_report = None;
    }
}
