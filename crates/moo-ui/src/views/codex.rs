use egui::{Align2, Color32, RichText, ScrollArea, Vec2};
use moo_core::{Biome, FleetStatus, GameEngine};

use crate::{i18n::I18n, responsive::UiLayout, sprites::SpriteAtlas, theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CodexTab {
    #[default]
    Techs,
    Buildings,
    WeaponsAndSystems,
    Hulls,
    Goods,
    Biomes,
}

#[derive(Debug, Default)]
pub struct CodexState {
    pub active_tab: CodexTab,
    pub search: String,
}

/// Zeichnet die wegklickbare Einsteiger-Checkliste in den ersten Runden (M40).
/// Liest ausschließlich den State aus `GameEngine` (keine Spiellogik).
pub fn draw_tutorial_checklist(
    ctx: &egui::Context,
    engine: &GameEngine,
    i18n: &I18n,
    dismissed: &mut bool,
    show_tech_window: &mut bool,
    show_codex: &mut bool,
) {
    if *dismissed {
        return;
    }

    let state = engine.state();
    let player_id = state.empire.id;

    let step_research = state.empire.research.active_tech.is_some()
        || !state.empire.research.unlocked_techs.is_empty();
    let step_build = state
        .colonies
        .iter()
        .any(|c| c.owner == player_id && (!c.build_queue.is_empty() || !c.buildings.is_empty()));
    let step_explore = state.explored_systems.len() > 1
        || state
            .fleets
            .iter()
            .any(|f| f.owner == player_id && matches!(f.status, FleetStatus::InTransit { .. }));
    let step_colonize = state.colonies.iter().filter(|c| c.owner == player_id).count() > 1;

    let all_done = step_research && step_build && step_explore && step_colonize;
    let layout = UiLayout::from_ctx(ctx);
    let pos = if layout.is_mobile {
        egui::Pos2::new(8.0, 56.0)
    } else {
        egui::Pos2::new(14.0, 74.0)
    };

    egui::Area::new(egui::Id::new("orion_tutorial_checklist"))
        .fixed_pos(pos)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style())
                .fill(Color32::from_rgba_unmultiplied(14, 20, 34, 232))
                .stroke(egui::Stroke::new(
                    1.0_f32,
                    Color32::from_rgba_unmultiplied(90, 165, 225, 160),
                ))
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.set_max_width(if layout.is_mobile { 260.0 } else { 295.0 });
                    ui.horizontal(|ui| {
                        ui.colored_label(
                            theme::ACCENT_CYAN,
                            RichText::new(i18n.t("tutorial.title")).strong(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("×").clicked() {
                                *dismissed = true;
                            }
                        });
                    });
                    ui.separator();

                    let steps = [
                        (step_research, i18n.t("tutorial.step_research")),
                        (step_build, i18n.t("tutorial.step_build")),
                        (step_explore, i18n.t("tutorial.step_explore")),
                        (step_colonize, i18n.t("tutorial.step_colonize")),
                    ];

                    for (done, label) in steps {
                        let (mark, col) = if done {
                            ("[x]", theme::ACCENT_GREEN)
                        } else {
                            ("[ ]", theme::TEXT_PRIMARY)
                        };
                        ui.colored_label(col, RichText::new(format!("{mark} {label}")).small());
                    }

                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        if all_done {
                            ui.colored_label(
                                theme::ACCENT_GREEN,
                                RichText::new(i18n.t("tutorial.complete")).small().strong(),
                            );
                        } else if !step_research
                            && ui.small_button(i18n.t("tutorial.btn_open_tech")).clicked()
                        {
                            *show_tech_window = true;
                        }
                        if ui.small_button(i18n.t("codex.nav_button")).clicked() {
                            *show_codex = true;
                        }
                    });
                });
        });
}

/// Zeichnet die durchsuchbare Spiel-Enzyklopädie / Codex (M40).
pub fn draw_codex_window(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    codex: &mut CodexState,
    open: &mut bool,
) {
    if !*open {
        return;
    }

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *open = false;
        return;
    }

    let layout = UiLayout::from_ctx(ctx);
    let win_size = layout.modal_size(840.0, 600.0);

    egui::Window::new(i18n.t("codex.window_title"))
        .id(egui::Id::new("orion_codex_window"))
        .open(open)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .collapsible(false)
        .resizable(false)
        .fixed_size(win_size)
        .show(ctx, |ui| {
            // Suchleiste & Kategorie-Tabs
            ui.horizontal_wrapped(|ui| {
                ui.label(i18n.t("codex.search_label"));
                ui.add(
                    egui::TextEdit::singleline(&mut codex.search)
                        .desired_width(if layout.is_mobile { 150.0 } else { 220.0 })
                        .hint_text(i18n.t("codex.search_hint")),
                );
                if !codex.search.is_empty() && ui.small_button("×").clicked() {
                    codex.search.clear();
                }
            });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                let tabs = [
                    (CodexTab::Techs, i18n.t("codex.tab.techs")),
                    (CodexTab::Buildings, i18n.t("codex.tab.buildings")),
                    (CodexTab::WeaponsAndSystems, i18n.t("codex.tab.weapons")),
                    (CodexTab::Hulls, i18n.t("codex.tab.hulls")),
                    (CodexTab::Goods, i18n.t("codex.tab.goods")),
                    (CodexTab::Biomes, i18n.t("codex.tab.biomes")),
                ];
                for (tab, label) in tabs {
                    if ui.selectable_label(codex.active_tab == tab, label).clicked() {
                        codex.active_tab = tab;
                    }
                }
            });

            ui.separator();
            let query = codex.search.trim().to_lowercase();
            let db = engine.db();

            ScrollArea::vertical()
                .id_salt("codex_content_scroll")
                .show(ui, |ui| match codex.active_tab {
                    CodexTab::Techs => {
                        for tech in &db.techs {
                            let name = i18n.tech_name(tech);
                            let desc = i18n.tech_desc(tech);
                            if !matches_query(&query, &[name, desc, tech.id.as_str()]) {
                                continue;
                            }
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new(name).strong().color(theme::ACCENT_CYAN));
                                    ui.weak(format!(
                                        "{} | Tier {} | {} FP",
                                        i18n.tech_category(&tech.category),
                                        tech.tier,
                                        tech.cost
                                    ));
                                });
                                ui.small(desc);
                            });
                            ui.add_space(3.0);
                        }
                    }
                    CodexTab::Buildings => {
                        for b in &db.buildings {
                            let name = i18n.building_name(b);
                            let desc = i18n.building_desc(b);
                            if !matches_query(&query, &[name, desc, b.id.as_str()]) {
                                continue;
                            }
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    if let Some(tex) = sprites.building(&b.id) {
                                        ui.add(egui::Image::new((tex.id(), Vec2::splat(32.0))));
                                    }
                                    ui.vertical(|ui| {
                                        ui.horizontal_wrapped(|ui| {
                                            ui.label(RichText::new(name).strong());
                                            ui.weak(format!(
                                                "{} P | {} Cr/R",
                                                b.cost, b.maintenance
                                            ));
                                        });
                                        ui.small(desc);
                                    });
                                });
                            });
                            ui.add_space(3.0);
                        }
                    }
                    CodexTab::WeaponsAndSystems => {
                        ui.label(
                            RichText::new(i18n.t("codex.section.weapons"))
                                .strong()
                                .color(Color32::from_rgb(255, 215, 95)),
                        );
                        for w in &db.weapons {
                            let name = i18n.weapon_name(w);
                            if !matches_query(&query, &[name, w.id.as_str()]) {
                                continue;
                            }
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new(name).strong());
                                    ui.weak(format!(
                                        "ATK {} | Space {} | Power {} | {} P",
                                        w.damage, w.space, w.power, w.cost
                                    ));
                                });
                            });
                            ui.add_space(2.0);
                        }
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(i18n.t("codex.section.systems"))
                                .strong()
                                .color(theme::ACCENT_CYAN),
                        );
                        for s in &db.systems {
                            let name = i18n.system_name(s);
                            let desc = i18n.system_desc(s);
                            if !matches_query(&query, &[name, desc, s.id.as_str()]) {
                                continue;
                            }
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new(name).strong());
                                    ui.weak(format!(
                                        "Space {} | Power {} | {} P",
                                        s.space, s.power, s.cost
                                    ));
                                });
                                ui.small(desc);
                            });
                            ui.add_space(2.0);
                        }
                    }
                    CodexTab::Hulls => {
                        for h in &db.hulls {
                            let name = i18n.hull_name(h);
                            if !matches_query(&query, &[name, h.id.as_str()]) {
                                continue;
                            }
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    if let Some(tex) = sprites.ship(&h.id, false) {
                                        ui.add(egui::Image::new((tex.id(), Vec2::splat(36.0))));
                                    }
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(name).strong());
                                        ui.weak(format!(
                                            "HP {} | Space {} | Power {} | Speed {:.1} | {} P",
                                            h.hit_points, h.space, h.power, h.speed, h.cost
                                        ));
                                    });
                                });
                            });
                            ui.add_space(3.0);
                        }
                    }
                    CodexTab::Goods => {
                        for g in &db.goods {
                            if !matches_query(&query, &[&g.name, g.id.as_str()]) {
                                continue;
                            }
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(RichText::new(&g.name).strong());
                                    ui.weak(format!(
                                        "{} Cr | {}",
                                        g.base_price,
                                        if g.is_raw {
                                            i18n.t("market.kind_raw")
                                        } else {
                                            i18n.t("market.kind_processed")
                                        }
                                    ));
                                });
                            });
                            ui.add_space(3.0);
                        }
                    }
                    CodexTab::Biomes => {
                        let all_biomes = [
                            Biome::Gaia,
                            Biome::Terran,
                            Biome::Ocean,
                            Biome::Swamp,
                            Biome::Arid,
                            Biome::Desert,
                            Biome::Tundra,
                            Biome::Barren,
                            Biome::Toxic,
                            Biome::Radiated,
                        ];
                        for biome in all_biomes {
                            let name = i18n.biome(biome);
                            if !matches_query(&query, &[name]) {
                                continue;
                            }
                            egui::Frame::group(ui.style()).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    if let Some(tex) = sprites.biome_panorama(biome) {
                                        ui.add(egui::Image::new((
                                            tex.id(),
                                            Vec2::new(160.0, 60.0),
                                        )));
                                    }
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new(name).size(15.0).strong());
                                        if let Some(p_tex) = sprites.planet(biome) {
                                            ui.add(egui::Image::new((
                                                p_tex.id(),
                                                Vec2::splat(28.0),
                                            )));
                                        }
                                    });
                                });
                            });
                            ui.add_space(4.0);
                        }
                    }
                });
        });
}

fn matches_query(query: &str, fields: &[&str]) -> bool {
    if query.is_empty() {
        return true;
    }
    fields.iter().any(|f| f.to_lowercase().contains(query))
}
