use std::cmp::Ordering;

use egui::{Align2, Color32, RichText, ScrollArea, Vec2};
use moo_core::{
    BuildTarget, ColonyAutoBuild, ColonyId, EmpireLedgerRow, EmpireLedgerTotals, EndlessProject,
    GameCommand, GameEngine, SystemId,
};

use crate::{
    i18n::I18n,
    responsive::UiLayout,
    sprites::SpriteAtlas,
    views::planet_screen::PlanetBuildModal,
};

/// Sortierspalte für die Reichs-Übersicht (M128: Empire Ledger).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LedgerSortColumn {
    #[default]
    Name,
    Biome,
    Population,
    Food,
    Production,
    Research,
    Credits,
    Energy,
    Pollution,
    Morale,
    Build,
    Governor,
}

impl LedgerSortColumn {
    pub const ALL: [Self; 12] = [
        Self::Name,
        Self::Biome,
        Self::Population,
        Self::Food,
        Self::Production,
        Self::Research,
        Self::Credits,
        Self::Energy,
        Self::Pollution,
        Self::Morale,
        Self::Build,
        Self::Governor,
    ];

    fn i18n_key(self) -> &'static str {
        match self {
            Self::Name => "ledger.col.name",
            Self::Biome => "ledger.col.biome",
            Self::Population => "ledger.col.pop",
            Self::Food => "ledger.col.food",
            Self::Production => "ledger.col.prod",
            Self::Research => "ledger.col.research",
            Self::Credits => "ledger.col.credits",
            Self::Energy => "ledger.col.energy",
            Self::Pollution => "ledger.col.pollution",
            Self::Morale => "ledger.col.morale",
            Self::Build => "ledger.col.build",
            Self::Governor => "ledger.col.governor",
        }
    }

    fn default_desc(self) -> bool {
        !matches!(self, Self::Name | Self::Biome | Self::Governor)
    }
}

/// UI-lokaler Zustand für die Reichs-Übersicht (`View::EmpireLedger`).
#[derive(Debug, Default)]
pub struct EmpireLedgerState {
    pub sort_by: LedgerSortColumn,
    pub sort_desc: bool,
    pub only_warnings: bool,
}

/// Benutzer-Aktion aus dem Empire Ledger heraus.
pub enum LedgerAction {
    Command(GameCommand),
    OpenColony {
        system_id: SystemId,
        colony_id: ColonyId,
    },
    OpenBuildMenu {
        system_id: SystemId,
        colony_id: ColonyId,
        modal: PlanetBuildModal,
    },
}

/// Zeichnet die zentrale, sortierbare Reichs-Übersicht aller eigenen Kolonien (M128).
pub fn draw_empire_ledger_window(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    ui_state: &mut EmpireLedgerState,
    open: &mut bool,
) -> Option<LedgerAction> {
    if !*open {
        return None;
    }

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *open = false;
        return None;
    }

    let layout = UiLayout::from_ctx(ctx);
    let modal_size = layout.modal_size(1140.0, 680.0);

    let snapshot = engine.empire_ledger();
    let all_colony_ids: Vec<ColonyId> = snapshot.rows.iter().map(|r| r.colony_id).collect();
    let mut rows: Vec<EmpireLedgerRow> = snapshot
        .rows
        .into_iter()
        .filter(|r| !ui_state.only_warnings || r.warning_count() > 0)
        .collect();

    sort_rows(&mut rows, ui_state.sort_by, ui_state.sort_desc, engine, i18n);

    let mut action: Option<LedgerAction> = None;
    let mut window_open = true;

    egui::Window::new(i18n.t("ledger.window_title"))
        .id(egui::Id::new("orion_empire_ledger"))
        .open(&mut window_open)
        .anchor(Align2::CENTER_CENTER, [0.0, if layout.is_mobile { 0.0 } else { 10.0 }])
        .collapsible(false)
        .resizable(true)
        .default_size(modal_size)
        .max_size(modal_size)
        .show(ctx, |ui| {
            // Obere Steuer- & Statusleiste
            ui.horizontal_wrapped(|ui| {
                draw_badge(
                    ui,
                    &i18n.tf(
                        "ledger.badge.colonies",
                        &[("count", &snapshot.totals.colony_count.to_string())],
                    ),
                    Color32::from_rgb(130, 210, 255),
                );
                if snapshot.totals.idle_colonies > 0 {
                    draw_badge(
                        ui,
                        &i18n.tf(
                            "ledger.badge.idle",
                            &[("count", &snapshot.totals.idle_colonies.to_string())],
                        ),
                        Color32::from_rgb(245, 195, 85),
                    );
                }
                if snapshot.totals.warning_colonies > 0 {
                    draw_badge(
                        ui,
                        &i18n.tf(
                            "ledger.badge.warnings",
                            &[("count", &snapshot.totals.warning_colonies.to_string())],
                        ),
                        Color32::from_rgb(245, 115, 115),
                    );
                }

                ui.separator();
                ui.checkbox(&mut ui_state.only_warnings, i18n.t("ledger.filter.only_warnings"));

                if !all_colony_ids.is_empty() {
                    ui.separator();
                    ui.weak(i18n.t("ledger.batch_governor"));
                    for mode in ColonyAutoBuild::all() {
                        if ui.small_button(governor_label(mode, i18n)).clicked() {
                            action = Some(LedgerAction::Command(
                                GameCommand::SetColonyGovernorFocus {
                                    colony_ids: all_colony_ids.clone(),
                                    mode,
                                },
                            ));
                        }
                    }
                }
            });

            if layout.is_mobile {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.weak(i18n.t("empire.colonies.sort_by"));
                    egui::ComboBox::from_id_salt("ledger_mobile_sort")
                        .selected_text(i18n.t(ui_state.sort_by.i18n_key()))
                        .show_ui(ui, |ui| {
                            for col in LedgerSortColumn::ALL {
                                if ui
                                    .selectable_label(
                                        ui_state.sort_by == col,
                                        i18n.t(col.i18n_key()),
                                    )
                                    .clicked()
                                {
                                    ui_state.sort_by = col;
                                    ui_state.sort_desc = col.default_desc();
                                }
                            }
                        });
                    let dir_label = if ui_state.sort_desc { "▼" } else { "▲" };
                    if ui.button(dir_label).clicked() {
                        ui_state.sort_desc = !ui_state.sort_desc;
                    }
                });
            }

            ui.separator();

            // Hauptbereich: Tabelle (Desktop) oder Kartenliste (Mobile)
            let scroll_max_h = (modal_size.y - if layout.is_mobile { 170.0 } else { 135.0 }).max(180.0);
            if rows.is_empty() {
                ui.add_space(16.0);
                ui.weak(i18n.t("ledger.empty"));
                ui.add_space(16.0);
            } else if layout.is_mobile {
                ScrollArea::vertical()
                    .max_height(scroll_max_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for row in &rows {
                            if let Some(act) = draw_mobile_card(ui, row, engine, sprites, i18n) {
                                action = Some(act);
                            }
                            ui.add_space(6.0);
                        }
                    });
            } else {
                ScrollArea::both()
                    .max_height(scroll_max_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if let Some(act) =
                            draw_desktop_table(ui, &rows, engine, sprites, i18n, ui_state)
                        {
                            action = Some(act);
                        }
                    });
            }

            ui.separator();
            // Fixierte Summenzeile am unteren Rand
            draw_totals_bar(ui, &snapshot.totals, i18n);
        });

    if !window_open {
        *open = false;
    }

    action
}

fn draw_desktop_table(
    ui: &mut egui::Ui,
    rows: &[EmpireLedgerRow],
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    ui_state: &mut EmpireLedgerState,
) -> Option<LedgerAction> {
    let mut action = None;

    egui::Grid::new("empire_ledger_table")
        .striped(true)
        .spacing([10.0, 5.0])
        .min_col_width(42.0)
        .show(ui, |ui| {
            // Tabellenkopf mit Klick-Sortierung pro Spalte
            for col in LedgerSortColumn::ALL {
                let active = ui_state.sort_by == col;
                let arrow = if active {
                    if ui_state.sort_desc { " ▼" } else { " ▲" }
                } else {
                    ""
                };
                let label = format!("{}{arrow}", i18n.t(col.i18n_key()));
                if ui
                    .selectable_label(
                        active,
                        RichText::new(label)
                            .strong()
                            .color(if active {
                                Color32::from_rgb(130, 220, 255)
                            } else {
                                Color32::from_rgb(200, 215, 235)
                            }),
                    )
                    .clicked()
                {
                    if active {
                        ui_state.sort_desc = !ui_state.sort_desc;
                    } else {
                        ui_state.sort_by = col;
                        ui_state.sort_desc = col.default_desc();
                    }
                }
            }
            ui.end_row();

            for row in rows {
                // 1. Koloniename (+ Biom-Sprite + Warn-Indikator) -> Klick öffnet Planeten-Screen
                ui.horizontal(|ui| {
                    if let Some(tex) = sprites.planet(row.biome) {
                        ui.add(egui::Image::new((tex.id(), Vec2::splat(18.0))));
                    }
                    let name_color = if row.warning_count() > 0 {
                        Color32::from_rgb(255, 195, 110)
                    } else {
                        Color32::from_rgb(140, 230, 185)
                    };
                    let btn = ui
                        .button(RichText::new(&row.planet_name).strong().color(name_color))
                        .on_hover_text(i18n.tf(
                            "ledger.tip.open_colony",
                            &[("system", &row.system_name)],
                        ));
                    if btn.clicked() {
                        action = Some(LedgerAction::OpenColony {
                            system_id: row.system_id,
                            colony_id: row.colony_id,
                        });
                    }
                });

                // 2. Biom
                ui.label(i18n.biome(row.biome));

                // 3. Bevölkerung / Max
                ui.label(format!("{}/{}", row.population, row.max_population));

                // 4. Netto-Nahrung
                let food_color = if row.has_food_deficit() {
                    Color32::from_rgb(250, 95, 95)
                } else if row.food_net == 0 {
                    Color32::from_rgb(215, 215, 160)
                } else {
                    Color32::from_rgb(125, 230, 145)
                };
                ui.colored_label(food_color, format_signed(row.food_net));

                // 5. Produktion
                ui.colored_label(Color32::from_rgb(235, 185, 105), row.production.to_string());

                // 6. Forschung
                ui.colored_label(Color32::from_rgb(120, 200, 255), format!("+{}", row.research));

                // 7. Credits
                let cr_color = if row.credits < 0 {
                    Color32::from_rgb(250, 105, 105)
                } else {
                    Color32::from_rgb(245, 220, 110)
                };
                ui.colored_label(cr_color, format_signed(row.credits));

                // 8. Energie
                let energy_color = if row.has_energy_deficit() {
                    Color32::from_rgb(250, 95, 95)
                } else {
                    Color32::from_rgb(145, 225, 245)
                };
                ui.colored_label(energy_color, format_signed(row.energy_net));

                // 9. Umweltverschmutzung
                let poll_color = if row.has_high_pollution() {
                    Color32::from_rgb(250, 105, 95)
                } else if row.pollution > 0 {
                    Color32::from_rgb(225, 185, 120)
                } else {
                    Color32::from_rgb(140, 195, 155)
                };
                ui.colored_label(poll_color, format!("{}/{}", row.pollution, row.pollution_limit));

                // 10. Moral
                let morale_color = if row.has_low_morale() {
                    Color32::from_rgb(250, 105, 105)
                } else if row.morale_pct >= 100 {
                    Color32::from_rgb(130, 230, 155)
                } else {
                    Color32::from_rgb(230, 210, 130)
                };
                ui.colored_label(morale_color, format!("{}%", row.morale_pct));

                // 11. Aktuelles Bauprojekt (Klick öffnet direkt das Gebäude- oder Schiffs-Baumenü)
                let (build_text, build_color, target_modal) =
                    format_build_cell(row, engine, i18n);
                let build_resp = ui
                    .button(RichText::new(build_text).small().color(build_color))
                    .on_hover_text(i18n.t("ledger.tip.open_build_menu"));
                if build_resp.clicked() {
                    action = Some(LedgerAction::OpenBuildMenu {
                        system_id: row.system_id,
                        colony_id: row.colony_id,
                        modal: target_modal,
                    });
                }

                // 12. Gouverneur-Fokus (inline umschaltbar)
                egui::ComboBox::from_id_salt(("ledger_gov_desktop", row.colony_id))
                    .width(96.0)
                    .selected_text(governor_label(row.governor_focus, i18n))
                    .show_ui(ui, |ui| {
                        for mode in ColonyAutoBuild::all() {
                            if ui
                                .selectable_label(
                                    row.governor_focus == mode,
                                    governor_label(mode, i18n),
                                )
                                .clicked()
                                && row.governor_focus != mode
                            {
                                action = Some(LedgerAction::Command(
                                    GameCommand::SetColonyGovernorFocus {
                                        colony_ids: vec![row.colony_id],
                                        mode,
                                    },
                                ));
                            }
                        }
                    });

                ui.end_row();
            }
        });

    action
}

fn draw_mobile_card(
    ui: &mut egui::Ui,
    row: &EmpireLedgerRow,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
) -> Option<LedgerAction> {
    let mut action = None;
    let border_color = if row.has_food_deficit() || row.has_energy_deficit() || row.has_low_morale()
    {
        Color32::from_rgb(220, 85, 85)
    } else if row.is_build_idle() || row.has_high_pollution() {
        Color32::from_rgb(225, 175, 75)
    } else {
        Color32::from_rgb(48, 66, 98)
    };

    egui::Frame::NONE
        .fill(Color32::from_rgb(16, 23, 38))
        .stroke(egui::Stroke::new(1.0_f32, border_color))
        .corner_radius(8.0)
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if let Some(tex) = sprites.planet(row.biome) {
                    ui.add(egui::Image::new((tex.id(), Vec2::splat(22.0))));
                }
                if ui
                    .button(
                        RichText::new(&row.planet_name)
                            .strong()
                            .color(Color32::from_rgb(140, 230, 185)),
                    )
                    .clicked()
                {
                    action = Some(LedgerAction::OpenColony {
                        system_id: row.system_id,
                        colony_id: row.colony_id,
                    });
                }
                ui.weak(format!(
                    "{} · {}/{}",
                    i18n.biome(row.biome),
                    row.population,
                    row.max_population
                ));
            });

            ui.horizontal_wrapped(|ui| {
                let food_col = if row.has_food_deficit() {
                    Color32::from_rgb(250, 95, 95)
                } else {
                    Color32::from_rgb(125, 230, 145)
                };
                ui.colored_label(
                    food_col,
                    format!("{}: {}", i18n.t("ledger.col.food"), format_signed(row.food_net)),
                );
                ui.colored_label(
                    Color32::from_rgb(235, 185, 105),
                    format!("{}: {}", i18n.t("ledger.col.prod"), row.production),
                );
                ui.colored_label(
                    Color32::from_rgb(120, 200, 255),
                    format!("{}: +{}", i18n.t("ledger.col.research"), row.research),
                );
                ui.colored_label(
                    Color32::from_rgb(245, 220, 110),
                    format!("{}: {}", i18n.t("ledger.col.credits"), format_signed(row.credits)),
                );
                let energy_col = if row.has_energy_deficit() {
                    Color32::from_rgb(250, 95, 95)
                } else {
                    Color32::from_rgb(145, 225, 245)
                };
                ui.colored_label(
                    energy_col,
                    format!(
                        "{}: {}",
                        i18n.t("ledger.col.energy"),
                        format_signed(row.energy_net)
                    ),
                );
                let poll_col = if row.has_high_pollution() {
                    Color32::from_rgb(250, 105, 95)
                } else {
                    Color32::from_rgb(170, 195, 175)
                };
                ui.colored_label(
                    poll_col,
                    format!(
                        "{}: {}/{}",
                        i18n.t("ledger.col.pollution"),
                        row.pollution,
                        row.pollution_limit
                    ),
                );
                let morale_col = if row.has_low_morale() {
                    Color32::from_rgb(250, 105, 105)
                } else {
                    Color32::from_rgb(140, 225, 165)
                };
                ui.colored_label(
                    morale_col,
                    format!("{}: {}%", i18n.t("ledger.col.morale"), row.morale_pct),
                );
            });

            ui.horizontal_wrapped(|ui| {
                let (build_text, build_color, target_modal) =
                    format_build_cell(row, engine, i18n);
                if ui
                    .button(RichText::new(build_text).small().color(build_color))
                    .clicked()
                {
                    action = Some(LedgerAction::OpenBuildMenu {
                        system_id: row.system_id,
                        colony_id: row.colony_id,
                        modal: target_modal,
                    });
                }

                egui::ComboBox::from_id_salt(("ledger_gov_mobile", row.colony_id))
                    .width(105.0)
                    .selected_text(governor_label(row.governor_focus, i18n))
                    .show_ui(ui, |ui| {
                        for mode in ColonyAutoBuild::all() {
                            if ui
                                .selectable_label(
                                    row.governor_focus == mode,
                                    governor_label(mode, i18n),
                                )
                                .clicked()
                                && row.governor_focus != mode
                            {
                                action = Some(LedgerAction::Command(
                                    GameCommand::SetColonyGovernorFocus {
                                        colony_ids: vec![row.colony_id],
                                        mode,
                                    },
                                ));
                            }
                        }
                    });
            });
        });

    action
}

fn draw_totals_bar(ui: &mut egui::Ui, totals: &EmpireLedgerTotals, i18n: &I18n) {
    egui::Frame::NONE
        .fill(Color32::from_rgb(18, 28, 46))
        .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(56, 80, 120)))
        .corner_radius(6.0)
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(i18n.tf(
                        "ledger.totals.heading",
                        &[("count", &totals.colony_count.to_string())],
                    ))
                    .strong()
                    .color(Color32::from_rgb(225, 235, 250)),
                );
                ui.separator();
                ui.label(format!(
                    "{}: {}/{}",
                    i18n.t("ledger.col.pop"),
                    totals.total_population,
                    totals.total_max_population
                ));
                ui.separator();
                ui.colored_label(
                    if totals.total_food_net < 0 {
                        Color32::from_rgb(250, 95, 95)
                    } else {
                        Color32::from_rgb(125, 230, 145)
                    },
                    format!(
                        "{}: {}",
                        i18n.t("ledger.col.food"),
                        format_signed(totals.total_food_net)
                    ),
                );
                ui.separator();
                ui.colored_label(
                    Color32::from_rgb(235, 185, 105),
                    format!("{}: {}", i18n.t("ledger.col.prod"), totals.total_production),
                );
                ui.separator();
                ui.colored_label(
                    Color32::from_rgb(120, 200, 255),
                    format!(
                        "{}: +{}",
                        i18n.t("ledger.col.research"),
                        totals.total_research
                    ),
                );
                ui.separator();
                ui.colored_label(
                    if totals.total_credits < 0 {
                        Color32::from_rgb(250, 105, 105)
                    } else {
                        Color32::from_rgb(245, 220, 110)
                    },
                    format!(
                        "{}: {}",
                        i18n.t("ledger.col.credits"),
                        format_signed(totals.total_credits)
                    ),
                );
                ui.separator();
                ui.colored_label(
                    if totals.total_energy_net < 0 {
                        Color32::from_rgb(250, 95, 95)
                    } else {
                        Color32::from_rgb(145, 225, 245)
                    },
                    format!(
                        "{}: {}",
                        i18n.t("ledger.col.energy"),
                        format_signed(totals.total_energy_net)
                    ),
                );
                ui.separator();
                ui.colored_label(
                    Color32::from_rgb(220, 175, 120),
                    format!(
                        "{}: {}",
                        i18n.t("ledger.col.pollution"),
                        totals.total_pollution
                    ),
                );
                ui.separator();
                ui.colored_label(
                    if totals.avg_morale_pct < 75 {
                        Color32::from_rgb(250, 105, 105)
                    } else {
                        Color32::from_rgb(130, 230, 155)
                    },
                    format!(
                        "Ø {}: {}%",
                        i18n.t("ledger.col.morale"),
                        totals.avg_morale_pct
                    ),
                );
            });
        });
}

fn draw_badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    egui::Frame::NONE
        .fill(Color32::from_rgb(20, 30, 48))
        .stroke(egui::Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 100),
        ))
        .corner_radius(5.0)
        .inner_margin(egui::Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(RichText::new(text).small().strong().color(color));
        });
}

fn format_signed(value: i32) -> String {
    if value >= 0 {
        format!("+{value}")
    } else {
        value.to_string()
    }
}

fn governor_label(mode: ColonyAutoBuild, i18n: &I18n) -> &str {
    match mode {
        ColonyAutoBuild::Manual => i18n.t("colony.auto_build.manual"),
        ColonyAutoBuild::Balanced => i18n.t("colony.auto_build.balanced"),
        ColonyAutoBuild::Research => i18n.t("colony.auto_build.research"),
        ColonyAutoBuild::Industry => i18n.t("colony.auto_build.industry"),
        ColonyAutoBuild::Growth => i18n.t("colony.auto_build.growth"),
    }
}

fn build_target_name(target: &BuildTarget, engine: &GameEngine, i18n: &I18n) -> String {
    match target {
        BuildTarget::Building(id) => engine
            .db()
            .building(id)
            .map_or_else(|| id.as_str().to_string(), |b| i18n.building_name(b).to_string()),
        BuildTarget::Ship(id) => engine
            .state()
            .ship_design(*id)
            .map_or_else(|| format!("#{}", id.0), |d| i18n.display_ship_name(&d.name)),
        BuildTarget::Freighter => i18n.t("planet_screen.freighter_build").to_string(),
        BuildTarget::Terraform => i18n.t("planet_screen.terraform_build").to_string(),
        BuildTarget::Endless(EndlessProject::Housing) => {
            i18n.t("planet_screen.endless.housing").to_string()
        }
        BuildTarget::Endless(EndlessProject::TradeGoods) => {
            i18n.t("planet_screen.endless.trade_goods").to_string()
        }
    }
}

fn format_build_cell(
    row: &EmpireLedgerRow,
    engine: &GameEngine,
    i18n: &I18n,
) -> (String, Color32, PlanetBuildModal) {
    let Some(target) = &row.current_build else {
        return (
            i18n.t("ledger.build_idle").to_string(),
            Color32::from_rgb(245, 190, 80),
            PlanetBuildModal::Buildings,
        );
    };

    let name = build_target_name(target, engine, i18n);
    let turns = match (target, row.current_build_turns_left) {
        (BuildTarget::Endless(_), _) => "∞".to_string(),
        (_, Some(t)) => format!("{t} R"),
        (_, None) => "—".to_string(),
    };
    let extra = if row.build_queue_len > 1 {
        format!(" (+{})", row.build_queue_len - 1)
    } else {
        String::new()
    };
    let modal = if matches!(target, BuildTarget::Ship(_)) {
        PlanetBuildModal::Ships
    } else {
        PlanetBuildModal::Buildings
    };
    (
        format!("{name} [{turns}]{extra}"),
        Color32::from_rgb(190, 225, 250),
        modal,
    )
}

fn sort_rows(
    rows: &mut [EmpireLedgerRow],
    sort_by: LedgerSortColumn,
    desc: bool,
    engine: &GameEngine,
    i18n: &I18n,
) {
    rows.sort_by(|a, b| {
        let ord = match sort_by {
            LedgerSortColumn::Name => a.planet_name.cmp(&b.planet_name),
            LedgerSortColumn::Biome => i18n.biome(a.biome).cmp(i18n.biome(b.biome)),
            LedgerSortColumn::Population => a
                .population
                .cmp(&b.population)
                .then_with(|| a.max_population.cmp(&b.max_population)),
            LedgerSortColumn::Food => a.food_net.cmp(&b.food_net),
            LedgerSortColumn::Production => a.production.cmp(&b.production),
            LedgerSortColumn::Research => a.research.cmp(&b.research),
            LedgerSortColumn::Credits => a.credits.cmp(&b.credits),
            LedgerSortColumn::Energy => a.energy_net.cmp(&b.energy_net),
            LedgerSortColumn::Pollution => a
                .pollution_excess
                .cmp(&b.pollution_excess)
                .then_with(|| a.pollution.cmp(&b.pollution)),
            LedgerSortColumn::Morale => a.morale_pct.cmp(&b.morale_pct),
            LedgerSortColumn::Build => {
                let a_idle = a.is_build_idle();
                let b_idle = b.is_build_idle();
                a_idle
                    .cmp(&b_idle)
                    .then_with(|| {
                        let a_turns = a.current_build_turns_left.unwrap_or(u32::MAX);
                        let b_turns = b.current_build_turns_left.unwrap_or(u32::MAX);
                        a_turns.cmp(&b_turns)
                    })
                    .then_with(|| {
                        let a_name = a
                            .current_build
                            .as_ref()
                            .map(|t| build_target_name(t, engine, i18n))
                            .unwrap_or_default();
                        let b_name = b
                            .current_build
                            .as_ref()
                            .map(|t| build_target_name(t, engine, i18n))
                            .unwrap_or_default();
                        a_name.cmp(&b_name)
                    })
            }
            LedgerSortColumn::Governor => {
                governor_label(a.governor_focus, i18n).cmp(governor_label(b.governor_focus, i18n))
            }
        };
        let ord = if desc { ord.reverse() } else { ord };
        if ord == Ordering::Equal {
            a.planet_name.cmp(&b.planet_name)
        } else {
            ord
        }
    });
}
