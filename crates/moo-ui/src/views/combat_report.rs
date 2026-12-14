use egui::{Align2, Color32, RichText, ScrollArea};
use moo_core::{CombatOutcome, CombatReportId, GameEngine};

use crate::{i18n::I18n, responsive::UiLayout};

/// Zeichnet das Kampfbericht-Modal (Rundenverlauf, Verluste, Ergebnis).
pub fn draw_combat_report_modal(
    ctx: &egui::Context,
    engine: &GameEngine,
    i18n: &I18n,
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
    let mut window_open = true;
    let modal_w = UiLayout::from_ctx(ctx).card_width(460.0);

    egui::Window::new(i18n.tf("combat.window_title", &[("system", &report.system_name)]))
        .id(egui::Id::new(("orion_combat_report", report.id.0)))
        .open(&mut window_open)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .default_width(modal_w)
        .max_width(modal_w)
        .show(ctx, |ui| {
            let (outcome_text, outcome_color) = match report.outcome {
                CombatOutcome::AttackerVictory => (
                    i18n.t("combat.outcome.attacker_victory"),
                    Color32::from_rgb(110, 230, 135),
                ),
                CombatOutcome::DefenderVictory => (
                    i18n.t("combat.outcome.defender_victory"),
                    Color32::from_rgb(255, 110, 110),
                ),
                CombatOutcome::Draw => (
                    i18n.t("combat.outcome.draw"),
                    Color32::from_rgb(245, 210, 100),
                ),
            };

            ui.colored_label(outcome_color, RichText::new(outcome_text).strong().size(15.0));
            ui.weak(i18n.tf(
                "combat.subtitle",
                &[
                    ("turn", &report.turn.to_string()),
                    ("attacker", &report.attacker_name),
                    ("defender", &report.defender_name),
                ],
            ));

            ui.add_space(6.0);
            ui.separator();

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new(i18n.t("combat.own_fleet")).strong());
                    ui.label(i18n.tf(
                        "combat.survivors",
                        &[("count", &report.attacker_survivors.to_string())],
                    ));
                    if report.attacker_ships_lost.is_empty() {
                        ui.weak(i18n.t("combat.losses_none"));
                    } else {
                        ui.colored_label(
                            Color32::from_rgb(255, 130, 130),
                            i18n.tf(
                                "combat.losses_list",
                                &[("list", &report.attacker_ships_lost.join(", "))],
                            ),
                        );
                    }
                });
                ui.separator();
                ui.vertical(|ui| {
                    ui.label(RichText::new(i18n.t("combat.enemy_fleet")).strong());
                    ui.label(i18n.tf(
                        "combat.survivors",
                        &[("count", &report.defender_survivors.to_string())],
                    ));
                    if report.defender_ships_lost.is_empty() {
                        ui.weak(i18n.t("combat.losses_none"));
                    } else {
                        ui.colored_label(
                            Color32::from_rgb(130, 225, 150),
                            i18n.tf(
                                "combat.destroyed_list",
                                &[("list", &report.defender_ships_lost.join(", "))],
                            ),
                        );
                    }
                });
            });

            ui.add_space(6.0);
            ui.separator();
            ui.label(RichText::new(i18n.t("combat.rounds_heading")).strong());

            let scroll_h = (ui.available_height() - 40.0).max(100.0);
            ScrollArea::vertical()
                .max_height(scroll_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for r in &report.rounds {
                        ui.small(i18n.tf(
                            "combat.round_line",
                            &[
                                ("round", &r.round.to_string()),
                                ("atk_dmg", &r.attacker_damage_dealt.to_string()),
                                ("def_loss", &r.defender_losses.to_string()),
                                ("def_dmg", &r.defender_damage_dealt.to_string()),
                                ("atk_loss", &r.attacker_losses.to_string()),
                            ],
                        ));
                    }
                });

            ui.add_space(8.0);
            if ui
                .add_sized([ui.available_width(), 28.0], egui::Button::new(i18n.t("combat.close")))
                .clicked()
            {
                close_clicked = true;
            }
        });

    if close_clicked || !window_open {
        *active_report = None;
    }
}
