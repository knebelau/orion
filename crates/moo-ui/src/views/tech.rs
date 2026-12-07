use std::collections::{BTreeMap, HashMap};

use egui::{Align2, Color32, FontId, Pos2, ProgressBar, Rect, RichText, ScrollArea, Sense, Stroke, Ui, Vec2};
use moo_core::{GameCommand, GameEngine, TechDef, TechId, TechStatus};

use crate::{i18n::I18n, responsive::UiLayout};

/// Zeichnet das Forschungs-Modal (8 Forschungsfelder, visueller Tech-Baum & Listenansicht, M45).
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

    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        *open = false;
        return None;
    }

    let mut command = None;
    let layout = UiLayout::from_ctx(ctx);
    let size = layout.modal_size(920.0, 620.0);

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

            // Ansichtsmodus (Baum vs. Liste) in egui-Memory persistiert (Desktop = Baum, Mobile = Liste)
            let view_mode_id = egui::Id::new("orion_tech_tree_view_mode");
            let mut tree_mode: bool = ui
                .ctx()
                .data(|d| d.get_temp::<bool>(view_mode_id))
                .unwrap_or(!layout.is_mobile);

            // Zusammenfassung der aktuellen Forschung + Umschalter Baum/Liste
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
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .selectable_label(!tree_mode, i18n.t("tech.view_list"))
                        .clicked()
                    {
                        tree_mode = false;
                    }
                    if ui
                        .selectable_label(tree_mode, i18n.t("tech.view_tree"))
                        .clicked()
                    {
                        tree_mode = true;
                    }
                });
            });
            ui.ctx().data_mut(|d| d.insert_temp(view_mode_id, tree_mode));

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

            if tree_mode {
                if let Some(cmd) =
                    draw_tech_tree_graph(ui, engine, i18n, &fields, selected_field.as_deref())
                {
                    command = Some(cmd);
                }
            } else {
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
            }
        });

    command
}

fn field_accent_color(field_idx: usize) -> Color32 {
    const PALETTE: [Color32; 8] = [
        Color32::from_rgb(245, 170, 75),
        Color32::from_rgb(100, 195, 255),
        Color32::from_rgb(245, 95, 95),
        Color32::from_rgb(105, 225, 130),
        Color32::from_rgb(245, 220, 85),
        Color32::from_rgb(185, 130, 255),
        Color32::from_rgb(95, 225, 215),
        Color32::from_rgb(235, 145, 200),
    ];
    PALETTE[field_idx % PALETTE.len()]
}

/// Zeichnet den interaktiven visuellen Forschungsbaum mit Stufen-Spalten, Farbbändern
/// und Verbindungslinien zwischen Voraussetzungen und Folge-Technologien (M45).
fn draw_tech_tree_graph(
    ui: &mut Ui,
    engine: &GameEngine,
    i18n: &I18n,
    fields: &[String],
    selected_field: Option<&str>,
) -> Option<GameCommand> {
    let db = engine.db();
    let research_state = &engine.state().empire.research;
    let mut command = None;

    let visible_fields: Vec<(usize, &String)> = fields
        .iter()
        .enumerate()
        .filter(|(_, f)| selected_field.is_none_or(|sf| sf == f.as_str()))
        .collect();

    let max_tier = db.techs.iter().map(|t| t.tier).max().unwrap_or(1).max(1);
    let left_label_w = 115.0_f32;
    let col_w = 210.0_f32;
    let node_w = 172.0_f32;
    let node_h = 52.0_f32;
    let node_gap_y = 10.0_f32;
    let header_h = 30.0_f32;
    let lane_pad_y = 14.0_f32;

    // Layout aller sichtbaren Knoten berechnen
    let mut node_rects: HashMap<TechId, (Rect, &TechDef, Color32)> = HashMap::new();
    let mut lane_bands: Vec<(f32, f32, String, Color32)> = Vec::new();
    let mut cursor_y = header_h + 8.0;

    for (field_idx, field) in &visible_fields {
        let accent = field_accent_color(*field_idx);
        let mut by_tier: BTreeMap<u8, Vec<&TechDef>> = BTreeMap::new();
        for tech in db.techs.iter().filter(|t| &t.category == *field) {
            by_tier.entry(tech.tier).or_default().push(tech);
        }
        let max_rows = by_tier.values().map(Vec::len).max().unwrap_or(1).max(1);
        let lane_h = max_rows as f32 * (node_h + node_gap_y) - node_gap_y + lane_pad_y * 2.0;

        for (tier, techs) in by_tier {
            let col_x = left_label_w + (tier.saturating_sub(1) as f32) * col_w + 16.0;
            let total_stack_h = techs.len() as f32 * (node_h + node_gap_y) - node_gap_y;
            let start_y = cursor_y + (lane_h - total_stack_h) * 0.5;
            for (row_idx, tech) in techs.into_iter().enumerate() {
                let ny = start_y + row_idx as f32 * (node_h + node_gap_y);
                let rect = Rect::from_min_size(Pos2::new(col_x, ny), Vec2::new(node_w, node_h));
                node_rects.insert(tech.id.clone(), (rect, tech, accent));
            }
        }

        lane_bands.push((cursor_y, cursor_y + lane_h, (*field).clone(), accent));
        cursor_y += lane_h + 6.0;
    }

    let canvas_w = (left_label_w + f32::from(max_tier) * col_w + 32.0).max(ui.available_width());
    let canvas_h = cursor_y.max(320.0);

    ScrollArea::both()
        .id_salt("orion_tech_tree_canvas_scroll")
        .show(ui, |ui| {
            let (canvas_rect, response) =
                ui.allocate_exact_size(Vec2::new(canvas_w, canvas_h), Sense::click());
            let painter = ui.painter_at(canvas_rect);
            let origin = canvas_rect.min.to_vec2();

            // Hintergrund
            painter.rect_filled(canvas_rect, 4.0, Color32::from_rgb(10, 14, 24));

            // Spalten-Köpfe (Tier 1..N)
            for tier in 1..=max_tier {
                let cx = origin.x + left_label_w + f32::from(tier - 1) * col_w + 16.0 + node_w * 0.5;
                painter.text(
                    Pos2::new(cx, origin.y + 14.0),
                    Align2::CENTER_CENTER,
                    i18n.tf("tech.tier_label", &[("tier", &tier.to_string())]),
                    FontId::proportional(13.0),
                    Color32::from_rgb(165, 195, 230),
                );
                let sep_x = origin.x + left_label_w + f32::from(tier - 1) * col_w;
                painter.line_segment(
                    [
                        Pos2::new(sep_x, origin.y + 6.0),
                        Pos2::new(sep_x, canvas_rect.max.y - 6.0),
                    ],
                    Stroke::new(0.8_f32, Color32::from_rgba_unmultiplied(60, 80, 115, 70)),
                );
            }

            // Forschungsfeld-Zeilen (Lanes)
            for (idx, (y0, y1, field_name, accent)) in lane_bands.iter().enumerate() {
                let band = Rect::from_min_max(
                    Pos2::new(canvas_rect.min.x + 2.0, origin.y + y0),
                    Pos2::new(canvas_rect.max.x - 2.0, origin.y + y1),
                );
                let fill = if idx.is_multiple_of(2) {
                    Color32::from_rgba_unmultiplied(22, 30, 48, 120)
                } else {
                    Color32::from_rgba_unmultiplied(16, 22, 36, 95)
                };
                painter.rect_filled(band, 4.0, fill);
                let stripe = Rect::from_min_max(
                    band.min,
                    Pos2::new(band.min.x + 4.0, band.max.y),
                );
                painter.rect_filled(stripe, 2.0, *accent);
                painter.text(
                    Pos2::new(band.min.x + 12.0, band.center().y),
                    Align2::LEFT_CENTER,
                    field_name,
                    FontId::proportional(12.5),
                    *accent,
                );
            }

            // Hover-Knoten vorab bestimmen (für Kanten-Highlight)
            let hover_pos = response.hover_pos();
            let click_pos = if response.clicked() {
                response.interact_pointer_pos()
            } else {
                None
            };
            let hovered_tech_id = hover_pos.and_then(|hp| {
                node_rects.iter().find_map(|(id, (r, _, _))| {
                    if r.translate(origin).contains(hp) {
                        Some(id.clone())
                    } else {
                        None
                    }
                })
            });

            // Verbindungslinien (Voraussetzungen & Tier-Gruppen)
            for (dst_id, (dst_local, dst_tech, _)) in &node_rects {
                let dst_r = dst_local.translate(origin);
                let dst_in = Pos2::new(dst_r.min.x, dst_r.center().y);

                let mut parents: Vec<&TechId> = dst_tech.prerequisites.iter().collect();
                if let Some(req_grp) = &dst_tech.required_tier_group {
                    for src_tech in db.techs_in_tier_group(req_grp) {
                        if !parents.contains(&&src_tech.id) {
                            parents.push(&src_tech.id);
                        }
                    }
                }

                for parent_id in parents {
                    if let Some((src_local, _, _)) = node_rects.get(parent_id) {
                        let src_r = src_local.translate(origin);
                        let src_out = Pos2::new(src_r.max.x, src_r.center().y);
                        let highlighted = hovered_tech_id.as_ref() == Some(dst_id)
                            || hovered_tech_id.as_ref() == Some(parent_id);
                        let unlocked = research_state.is_unlocked(parent_id);
                        let (col, width) = if highlighted {
                            (Color32::from_rgb(120, 230, 255), 2.2_f32)
                        } else if unlocked {
                            (Color32::from_rgba_unmultiplied(95, 210, 130, 175), 1.6_f32)
                        } else {
                            (Color32::from_rgba_unmultiplied(90, 115, 155, 110), 1.1_f32)
                        };
                        let mid_x = (src_out.x + dst_in.x) * 0.5;
                        let p_a = Pos2::new(mid_x, src_out.y);
                        let p_b = Pos2::new(mid_x, dst_in.y);
                        painter.line_segment([src_out, p_a], Stroke::new(width, col));
                        painter.line_segment([p_a, p_b], Stroke::new(width, col));
                        painter.line_segment([p_b, dst_in], Stroke::new(width, col));
                    }
                }
            }

            // Tech-Knoten zeichnen + Klick & Tooltip
            for (tech_id, (local_r, tech, accent)) in &node_rects {
                let r = local_r.translate(origin);
                let Some(status) = engine.tech_status(tech_id) else {
                    continue;
                };
                let is_hovered = hovered_tech_id.as_ref() == Some(tech_id);

                let (bg, border, title_col) = match status {
                    TechStatus::Researched => (
                        Color32::from_rgb(24, 58, 40),
                        Color32::from_rgb(95, 225, 135),
                        Color32::from_rgb(220, 255, 230),
                    ),
                    TechStatus::InProgress => (
                        Color32::from_rgb(20, 52, 78),
                        Color32::from_rgb(95, 215, 255),
                        Color32::WHITE,
                    ),
                    TechStatus::Available => (
                        if is_hovered {
                            Color32::from_rgb(44, 56, 82)
                        } else {
                            Color32::from_rgb(30, 40, 62)
                        },
                        Color32::from_rgb(245, 210, 95),
                        Color32::WHITE,
                    ),
                    TechStatus::Skipped => (
                        Color32::from_rgb(38, 24, 28),
                        Color32::from_rgb(135, 80, 85),
                        Color32::from_rgb(165, 130, 135),
                    ),
                    TechStatus::Locked => (
                        Color32::from_rgb(20, 24, 36),
                        Color32::from_rgb(65, 75, 98),
                        Color32::from_rgb(145, 152, 170),
                    ),
                };

                painter.rect_filled(r, 5.0, bg);
                painter.rect_stroke(
                    r,
                    5.0,
                    Stroke::new(if is_hovered { 2.2_f32 } else { 1.3_f32 }, border),
                    egui::StrokeKind::Inside,
                );
                // Farbpunkt des Forschungsfeldes
                painter.circle_filled(Pos2::new(r.min.x + 9.0, r.min.y + 13.0), 3.0_f32, *accent);

                painter.text(
                    Pos2::new(r.min.x + 17.0, r.min.y + 13.0),
                    Align2::LEFT_CENTER,
                    i18n.tech_name(tech),
                    FontId::proportional(11.5),
                    title_col,
                );

                let status_str = match status {
                    TechStatus::Researched => i18n.t("tech.badge.researched"),
                    TechStatus::InProgress => i18n.t("tech.badge.active"),
                    TechStatus::Available => i18n.t("tech.badge.available"),
                    TechStatus::Skipped => i18n.t("tech.badge.skipped"),
                    TechStatus::Locked => i18n.t("tech.badge.locked"),
                };
                painter.text(
                    Pos2::new(r.min.x + 9.0, r.max.y - 14.0),
                    Align2::LEFT_CENTER,
                    format!("{} FP · {}", tech.cost, status_str),
                    FontId::proportional(10.0),
                    border,
                );

                if status == TechStatus::InProgress && tech.cost > 0 {
                    let frac = (research_state.progress as f32 / tech.cost as f32).clamp(0.0, 1.0);
                    let bar = Rect::from_min_size(
                        Pos2::new(r.min.x + 6.0, r.max.y - 5.0),
                        Vec2::new((r.width() - 12.0) * frac, 3.0),
                    );
                    painter.rect_filled(bar, 1.0, Color32::from_rgb(95, 225, 255));
                }

                if is_hovered {
                    egui::show_tooltip_at_pointer(
                        ui.ctx(),
                        ui.layer_id(),
                        egui::Id::new(("tech_tree_tip", tech.id.as_str())),
                        |ui| {
                            ui.label(RichText::new(i18n.tech_name(tech)).strong());
                            ui.weak(i18n.tech_desc(tech));
                            let mut unlocks = Vec::new();
                            for b in db.buildings_unlocked_by(&tech.id) {
                                unlocks.push(i18n.building_name(b).to_string());
                            }
                            for h in db.hulls_unlocked_by(&tech.id) {
                                unlocks.push(i18n.hull_name(h).to_string());
                            }
                            for w in db.weapons_unlocked_by(&tech.id) {
                                unlocks.push(i18n.weapon_name(w).to_string());
                            }
                            for s in db.systems_unlocked_by(&tech.id) {
                                unlocks.push(i18n.system_name(s).to_string());
                            }
                            if !unlocks.is_empty() {
                                ui.small(i18n.tf("tech.unlocks", &[("list", &unlocks.join(", "))]));
                            }
                            if status == TechStatus::Available {
                                ui.colored_label(
                                    Color32::from_rgb(245, 215, 110),
                                    i18n.t("tech.tree_click_hint"),
                                );
                            }
                        },
                    );
                }

                if status == TechStatus::Available {
                    if let Some(cp) = click_pos {
                        if r.contains(cp) {
                            command = Some(GameCommand::SelectResearch {
                                tech_id: tech.id.clone(),
                            });
                        }
                    }
                }
            }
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
