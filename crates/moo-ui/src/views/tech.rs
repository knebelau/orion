use egui::{Color32, ProgressBar, RichText, ScrollArea, Ui};
use moo_core::{GameCommand, GameEngine, TechDef, TechStatus};

/// Zeichnet das Forschungs-Modal (Technologiebaum, Fortschritt & Auswahl).
/// Enthält keine Spiellogik – liest nur aus `GameEngine` und liefert ein optionales `GameCommand`.
pub fn draw_tech_window(
    ctx: &egui::Context,
    engine: &GameEngine,
    open: &mut bool,
) -> Option<GameCommand> {
    if !*open {
        return None;
    }

    let mut command = None;

    egui::Window::new("Forschung & Technologiebaum")
        .open(open)
        .default_width(540.0)
        .default_height(520.0)
        .resizable(true)
        .show(ctx, |ui| {
            let research_state = &engine.state().empire.research;
            let income = engine.empire_income();
            let db = engine.db();

            // Zusammenfassung der aktuellen Forschung
            ui.horizontal(|ui| {
                ui.colored_label(
                    Color32::from_rgb(110, 200, 255),
                    RichText::new(format!(
                        "Forschungsleistung: {:+} FP/Runde",
                        income.research_per_turn
                    ))
                    .strong(),
                );
                ui.separator();
                ui.label(format!(
                    "Erforscht: {}/{}",
                    research_state.unlocked_techs.len(),
                    db.techs.len()
                ));
            });

            ui.add_space(6.0);

            if let Some(active_id) = &research_state.active_tech {
                if let Some(active_tech) = db.tech(active_id) {
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("Aktive Forschung: {}", active_tech.name))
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
                            Some(1) => "ca. 1 Runde".to_string(),
                            Some(turns) => format!("ca. {turns} Runden"),
                            None => "keine FP/Runde".to_string(),
                        };

                        ui.add(ProgressBar::new(fraction).text(format!(
                            "{} / {} FP ({eta_text})",
                            research_state.progress, active_tech.cost
                        )));
                    });
                }
            } else {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.colored_label(
                        Color32::from_rgb(255, 205, 110),
                        "Keine aktive Technologie ausgewählt – wähle unten ein Forschungsprojekt.",
                    );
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
                ui.heading("Verfügbare Technologien");
                if active_or_available.is_empty() {
                    ui.weak("Aktuell keine weiteren Technologien verfügbar.");
                } else {
                    for tech in active_or_available {
                        if let Some(cmd) = draw_tech_card(ui, engine, tech) {
                            command = Some(cmd);
                        }
                        ui.add_space(4.0);
                    }
                }

                ui.add_space(10.0);
                ui.heading("Gesperrte Technologien");
                if locked.is_empty() {
                    ui.weak("Alle Technologien sind freigeschaltet oder verfügbar.");
                } else {
                    for tech in locked {
                        draw_tech_card(ui, engine, tech);
                        ui.add_space(4.0);
                    }
                }

                ui.add_space(10.0);
                ui.heading("Erforschte Technologien");
                if researched.is_empty() {
                    ui.weak("Noch keine Technologien erforscht.");
                } else {
                    for tech in researched {
                        draw_tech_card(ui, engine, tech);
                        ui.add_space(4.0);
                    }
                }
            });
        });

    command
}

fn draw_tech_card(ui: &mut Ui, engine: &GameEngine, tech: &TechDef) -> Option<GameCommand> {
    let status = engine.tech_status(&tech.id)?;
    let db = engine.db();
    let research_state = &engine.state().empire.research;
    let mut command = None;

    let (badge_text, badge_color) = match status {
        TechStatus::Researched => ("Erforscht", Color32::from_rgb(120, 220, 140)),
        TechStatus::InProgress => ("Aktiv", Color32::from_rgb(110, 200, 255)),
        TechStatus::Available => ("Verfügbar", Color32::from_rgb(245, 215, 110)),
        TechStatus::Locked => ("Gesperrt", Color32::from_rgb(160, 160, 175)),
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
                if status == TechStatus::Available && ui.button("Erforschen").clicked() {
                    command = Some(GameCommand::SelectResearch {
                        tech_id: tech.id.clone(),
                    });
                }
                ui.label(format!("{} FP", tech.cost));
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
                Some(1) => "1 Runde".to_string(),
                Some(turns) => format!("{turns} Runden"),
                None => "∞".to_string(),
            };
            ui.add(ProgressBar::new(fraction).text(format!(
                "{} / {} FP ({eta_text})",
                research_state.progress, tech.cost
            )));
        } else if status == TechStatus::Available {
            if let Some(turns) = engine.estimated_turns_for_tech(&tech.id) {
                ui.weak(format!("Geschätzte Dauer: ca. {turns} Runden"));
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
            ui.small(format!("Voraussetzungen: {}", prereq_names.join(", ")));
        }

        let mut unlocks = Vec::new();
        for b in db.buildings_unlocked_by(&tech.id) {
            unlocks.push(format!("Gebäude: {}", b.name));
        }
        for h in db.hulls_unlocked_by(&tech.id) {
            unlocks.push(format!("Rumpf: {}", h.name));
        }
        for w in db.weapons_unlocked_by(&tech.id) {
            unlocks.push(format!("Waffe: {}", w.name));
        }
        if !unlocks.is_empty() {
            ui.small(format!("Schaltet frei: {}", unlocks.join(" · ")));
        }
    });

    command
}
