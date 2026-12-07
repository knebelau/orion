use std::collections::BTreeMap;

use egui::{Color32, ProgressBar, RichText, ScrollArea, Ui};
use moo_core::{GameCommand, GameEngine, TechDef, TechStatus};

use crate::{i18n::I18n, responsive::UiLayout};

/// Zeichnet das Forschungs-Modal (8 Forschungsfelder, MoO2-Stufenwahl, Fortschritt & Auswahl).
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
    let size = UiLayout::from_ctx(ctx).modal_size(640.0, 560.0);

    egui::Window::new(i18n.t("tech.window_title"))
        .id(egui::Id::new("orion_tech_window"))
        .open(open)
        .default_size(size)
        .max_size(size)
        .resizable(true)
        .show(ctx, |ui| {
            let research_state = &engine.state().empire.research;
            let is_creative = engine.state().empire.modifiers.creative;
            let income = engine.empire_income();
            let db = engine.db();

            // Zusammenfassung der aktuellen Forschung
            ui.horizontal_wrapped(|ui| {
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
                if is_creative {
                    ui.separator();
                    ui.colored_label(
                        Color32::from_rgb(140, 235, 175),
                        RichText::new(i18n.t("tech.creative_badge")).strong(),
                    );
                }
            });

            ui.add_space(6.0);

            if let Some(active_id) = &research_state.active_tech {
                if let Some(active_tech) = db.tech(active_id) {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(i18n.tf(
                                    "tech.active_label",
                                    &[("name", i18n.tech_name(active_tech))],
                                ))
                                .strong()
                                .color(Color32::from_rgb(130, 215, 255)),
                            );
                            ui.label(format!(
                                "[{} · {}]",
                                active_tech.category,
                                i18n.tf("tech.tier_label", &[("tier", &active_tech.tier.to_string())])
                            ));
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
                    ui.colored_label(
                        Color32::from_rgb(255, 205, 110),
                        i18n.t("tech.none_active"),
                    );
                });
            }

            ui.add_space(6.0);

            // Feld-Filter (8 Forschungsfelder + Alle) über egui-Memory persistiert
            let filter_id = egui::Id::new("orion_tech_field_filter");
            let mut selected_field: Option<String> =
                ui.ctx().data(|d| d.get_temp::<Option<String>>(filter_id)).unwrap_or(None);

            let mut fields: Vec<String> = Vec::new();
            for tech in &db.techs {
                if !fields.contains(&tech.category) {
                    fields.push(tech.category.clone());
                }
            }

            ui.horizontal_wrapped(|ui| {
                if ui
                    .selectable_label(selected_field.is_none(), i18n.t("tech.field.all"))
                    .clicked()
                {
                    selected_field = None;
                }
                for field in &fields {
                    let active = selected_field.as_deref() == Some(field.as_str());
                    if ui.selectable_label(active, field).clicked() {
                        selected_field = Some(field.clone());
                    }
                }
            });
            ui.ctx()
                .data_mut(|d| d.insert_temp(filter_id, selected_field.clone()));

            ui.separator();

            ScrollArea::vertical().show(ui, |ui| {
                for field in &fields {
                    if let Some(filter) = &selected_field {
                        if filter != field {
                            continue;
                        }
                    }

                    // Nach Tier innerhalb des Feldes gruppieren
                    let mut by_tier: BTreeMap<u8, Vec<&TechDef>> = BTreeMap::new();
                    for tech in db.techs.iter().filter(|t| &t.category == field) {
                        by_tier.entry(tech.tier).or_default().push(tech);
                    }

                    ui.heading(RichText::new(field).color(Color32::from_rgb(175, 215, 255)));
                    for (tier, techs) in by_tier {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(i18n.tf(
                                    "tech.tier_label",
                                    &[("tier", &tier.to_string())],
                                ))
                                .strong(),
                            );
                            if !is_creative && techs.len() > 1 {
                                ui.weak(i18n.tf(
                                    "tech.tier_choice_hint",
                                    &[("count", &techs.len().to_string())],
                                ));
                            }
                        });
                        for tech in techs {
                            if let Some(cmd) = draw_tech_card(ui, engine, i18n, tech) {
                                command = Some(cmd);
                            }
                            ui.add_space(3.0);
                        }
                        ui.add_space(4.0);
                    }
                    ui.add_space(6.0);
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
        TechStatus::Researched => (
            i18n.t("tech.badge.researched"),
            Color32::from_rgb(120, 220, 140),
        ),
        TechStatus::InProgress => (
            i18n.t("tech.badge.active"),
            Color32::from_rgb(110, 200, 255),
        ),
        TechStatus::Available => (
            i18n.t("tech.badge.available"),
            Color32::from_rgb(245, 215, 110),
        ),
        TechStatus::Skipped => (
            i18n.t("tech.badge.skipped"),
            Color32::from_rgb(195, 130, 130),
        ),
        TechStatus::Locked => (
            i18n.t("tech.badge.locked"),
            Color32::from_rgb(160, 160, 175),
        ),
    };

    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            let title_color = match status {
                TechStatus::Locked | TechStatus::Skipped => Color32::from_rgb(165, 165, 180),
                _ => Color32::WHITE,
            };
            ui.label(RichText::new(i18n.tech_name(tech)).strong().color(title_color));
            ui.separator();
            ui.colored_label(badge_color, badge_text);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if status == TechStatus::Available
                    && ui.button(i18n.t("tech.btn.research")).clicked()
                {
                    command = Some(GameCommand::SelectResearch {
                        tech_id: tech.id.clone(),
                    });
                }
                ui.label(i18n.tf("tech.cost_rp", &[("cost", &tech.cost.to_string())]));
            });
        });

        let desc = i18n.tech_desc(tech);
        if !desc.is_empty() {
            ui.weak(desc);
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
            unlocks.push(i18n.tf("tech.unlock.building", &[("name", i18n.building_name(b))]));
        }
        for h in db.hulls_unlocked_by(&tech.id) {
            unlocks.push(i18n.tf("tech.unlock.hull", &[("name", i18n.hull_name(h))]));
        }
        for w in db.weapons_unlocked_by(&tech.id) {
            unlocks.push(i18n.tf("tech.unlock.weapon", &[("name", i18n.weapon_name(w))]));
        }
        for s in db.systems_unlocked_by(&tech.id) {
            unlocks.push(i18n.tf("tech.unlock.system", &[("name", i18n.system_name(s))]));
        }
        if !unlocks.is_empty() {
            ui.small(i18n.tf("tech.unlocks", &[("list", &unlocks.join(" · "))]));
        }
    });

    command
}
