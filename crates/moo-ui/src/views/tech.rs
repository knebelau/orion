use egui::{Color32, ProgressBar, RichText, ScrollArea, Ui};
use moo_core::{GameCommand, GameEngine, TechDef, TechStatus};

use crate::{i18n::I18n, responsive::UiLayout};

/// Zeichnet das Forschungs-Modal (Technologiebaum, Fortschritt & Auswahl).
/// Enthält keine Spiellogik – liest nur aus `GameEngine` und liefert ein optionales `GameCommand`.
pub fn draw_tech_window(
    ctx: &egui::Context,
    engine: &GameEngine,
    i18n: &I18n,
    open: &mut bool,
) -> Option<GameCommand> {
    if !*open {
        return None;
    }

    let mut command = None;
    let size = UiLayout::from_ctx(ctx).modal_size(540.0, 520.0);

    egui::Window::new(i18n.t("tech.window_title"))
        .id(egui::Id::new("orion_tech_window"))
        .open(open)
        .default_size(size)
        .max_size(size)
        .resizable(true)
        .show(ctx, |ui| {
            let research_state = &engine.state().empire.research;
            let income = engine.empire_income();
            let db = engine.db();

            // Zusammenfassung der aktuellen Forschung
            ui.horizontal(|ui| {
                let rp_str = format!("{:+}", income.research_per_turn);
                ui.colored_label(
                    Color32::from_rgb(110, 200, 255),
                    RichText::new(i18n.tf("tech.output", &[("val", &rp_str)])).strong(),
                );
                ui.separator();
                ui.label(i18n.tf(
                    "tech.researched_count",
                    &[
                        ("done", &research_state.unlocked_techs.len().to_string()),
                        ("total", &db.techs.len().to_string()),
                    ],
                ));
            });

            ui.add_space(6.0);

            if let Some(active_id) = &research_state.active_tech {
                if let Some(active_tech) = db.tech(active_id) {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(i18n.tf(
                                    "tech.active_label",
                                    &[("name", &active_tech.name)],
                                ))
                                .strong()
                                .color(Color32::from_rgb(130, 215, 255)),
                            );
                            ui.label(format!("[{}]", active_tech.category));
                        });

                        let fraction = if active_tech.cost > 0 {
                            (research_state.progress as f32 / active_tech.cost as f32)
                                .clamp(0.0, 1.0)
                        } else {
                            0.0
                        };

                        let eta_text = match engine.estimated_turns_for_tech(&active_tech.id) {
                            Some(1) => i18n.t("tech.eta.one_turn_approx").to_string(),
                            Some(turns) => {
                                i18n.tf("tech.eta.turns_approx", &[("turns", &turns.to_string())])
                            }
                            None => i18n.t("tech.eta.no_rp").to_string(),
                        };

                        ui.add(ProgressBar::new(fraction).text(i18n.tf(
                            "tech.progress_bar",
                            &[
                                ("progress", &research_state.progress.to_string()),
                                ("cost", &active_tech.cost.to_string()),
                                ("eta", &eta_text),
                            ],
                        )));
                    });
                }
            } else {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.colored_label(Color32::from_rgb(255, 205, 110), i18n.t("tech.none_active"));
                });
            }

            ui.add_space(8.0);
            ui.separator();

            let mut active_or_available = Vec::new();
            let mut locked = Vec::new();
            let mut researched = Vec::new();

            for tech in &db.techs {
                match engine.tech_status(&tech.id) {
                    Some(TechStatus::InProgress | TechStatus::Available) => {
                        active_or_available.push(tech);
                    }
                    Some(TechStatus::Locked) => locked.push(tech),
                    Some(TechStatus::Researched) => researched.push(tech),
                    None => {}
                }
            }

            ScrollArea::vertical().show(ui, |ui| {
                ui.heading(i18n.t("tech.section.available"));
                if active_or_available.is_empty() {
                    ui.weak(i18n.t("tech.section.available_empty"));
                } else {
                    for tech in active_or_available {
                        if let Some(cmd) = draw_tech_card(ui, engine, i18n, tech) {
                            command = Some(cmd);
                        }
                        ui.add_space(4.0);
                    }
                }

                ui.add_space(10.0);
                ui.heading(i18n.t("tech.section.locked"));
                if locked.is_empty() {
                    ui.weak(i18n.t("tech.section.locked_empty"));
                } else {
                    for tech in locked {
                        draw_tech_card(ui, engine, i18n, tech);
                        ui.add_space(4.0);
                    }
                }

                ui.add_space(10.0);
                ui.heading(i18n.t("tech.section.researched"));
                if researched.is_empty() {
                    ui.weak(i18n.t("tech.section.researched_empty"));
                } else {
                    for tech in researched {
                        draw_tech_card(ui, engine, i18n, tech);
                        ui.add_space(4.0);
                    }
                }
            });
        });

    command
}

fn draw_tech_card(
    ui: &mut Ui,
    engine: &GameEngine,
    i18n: &I18n,
    tech: &TechDef,
) -> Option<GameCommand> {
    let status = engine.tech_status(&tech.id)?;
    let db = engine.db();
    let research_state = &engine.state().empire.research;
    let mut command = None;

    let (badge_text, badge_color) = match status {
        TechStatus::Researched => (i18n.t("tech.badge.researched"), Color32::from_rgb(120, 220, 140)),
        TechStatus::InProgress => (i18n.t("tech.badge.active"), Color32::from_rgb(110, 200, 255)),
        TechStatus::Available => (i18n.t("tech.badge.available"), Color32::from_rgb(245, 215, 110)),
        TechStatus::Locked => (i18n.t("tech.badge.locked"), Color32::from_rgb(160, 160, 175)),
    };

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.horizontal(|ui| {
            let title_color = if status == TechStatus::Locked {
                Color32::from_rgb(170, 170, 185)
            } else {
                Color32::WHITE
            };
            ui.label(RichText::new(&tech.name).strong().color(title_color));
            ui.weak(format!("[{}]", tech.category));
            ui.separator();
            ui.colored_label(badge_color, badge_text);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if status == TechStatus::Available && ui.button(i18n.t("tech.btn.research")).clicked()
                {
                    command = Some(GameCommand::SelectResearch {
                        tech_id: tech.id.clone(),
                    });
                }
                ui.label(i18n.tf("tech.cost_rp", &[("cost", &tech.cost.to_string())]));
            });
        });

        if !tech.description.is_empty() {
            ui.weak(&tech.description);
        }

        if status == TechStatus::InProgress {
            let fraction = if tech.cost > 0 {
                (research_state.progress as f32 / tech.cost as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let eta_text = match engine.estimated_turns_for_tech(&tech.id) {
                Some(1) => i18n.t("tech.eta.one_turn").to_string(),
                Some(turns) => i18n.tf("tech.eta.turns", &[("turns", &turns.to_string())]),
                None => "∞".to_string(),
            };
            ui.add(ProgressBar::new(fraction).text(i18n.tf(
                "tech.progress_bar",
                &[
                    ("progress", &research_state.progress.to_string()),
                    ("cost", &tech.cost.to_string()),
                    ("eta", &eta_text),
                ],
            )));
        } else if status == TechStatus::Available {
            if let Some(turns) = engine.estimated_turns_for_tech(&tech.id) {
                ui.weak(i18n.tf(
                    "tech.estimated_duration",
                    &[("turns", &turns.to_string())],
                ));
            }
        }

        if !tech.prerequisites.is_empty() {
            let prereq_names: Vec<String> = tech
                .prerequisites
                .iter()
                .map(|id| {
                    let name = db
                        .tech(id)
                        .map_or_else(|| id.as_str().to_string(), |t| t.name.clone());
                    if research_state.is_unlocked(id) {
                        format!("{name} ✓")
                    } else {
                        name
                    }
                })
                .collect();
            ui.small(i18n.tf(
                "tech.prerequisites",
                &[("list", &prereq_names.join(", "))],
            ));
        }

        let mut unlocks = Vec::new();
        for b in db.buildings_unlocked_by(&tech.id) {
            unlocks.push(i18n.tf("tech.unlock.building", &[("name", &b.name)]));
        }
        for h in db.hulls_unlocked_by(&tech.id) {
            unlocks.push(i18n.tf("tech.unlock.hull", &[("name", &h.name)]));
        }
        for w in db.weapons_unlocked_by(&tech.id) {
            unlocks.push(i18n.tf("tech.unlock.weapon", &[("name", &w.name)]));
        }
        if !unlocks.is_empty() {
            ui.small(i18n.tf("tech.unlocks", &[("list", &unlocks.join(" · "))]));
        }
    });

    command
}
