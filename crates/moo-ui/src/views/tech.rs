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

    let mut window = egui::Window::new(i18n.t("tech.window_title"))
        .id(egui::Id::new("orion_tech_window"))
        .open(open)
        .default_size(size)
        .resizable(true);
    if layout.is_mobile {
        window = window.max_size(size);
    }
    window.show(ctx, |ui| {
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
                // M87: Aktive Forschungs-Durchbrüche als goldene Badges
                for bt in research_state.active_breakthroughs() {
                    ui.separator();
                    let key = format!("tech.breakthrough.{}", bt.key());
                    ui.colored_label(
                        Color32::from_rgb(255, 220, 95),
                        RichText::new(format!("★ {}", i18n.t(&key))).strong(),
                    );
                }
                // M115: Krisenrisiko-Warnung bei erforschten gefährlichen Technologien
                let crisis_risk_turns = research_state.crisis_risk_turn_offset(db);
                if crisis_risk_turns > 0 {
                    ui.separator();
                    ui.colored_label(
                        Color32::from_rgb(255, 95, 95),
                        RichText::new(i18n.tf(
                            "tech.crisis_risk_badge",
                            &[("turns", &crisis_risk_turns.to_string())],
                        ))
                        .strong(),
                    )
                    .on_hover_text(i18n.t("tech.crisis_risk_tip"));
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

            // M80: 3 parallele Forschungs-Disziplinen + Gewichtungs-Presets
            ui.horizontal_wrapped(|ui| {
                let w_p = research_state.discipline_weight(moo_core::ResearchDiscipline::Physics);
                let w_e =
                    research_state.discipline_weight(moo_core::ResearchDiscipline::Engineering);
                let w_s = research_state.discipline_weight(moo_core::ResearchDiscipline::Society);
                for (label_key, (p, e, s)) in [
                    ("tech.weights.balanced", (34_u8, 33_u8, 33_u8)),
                    ("tech.weights.physics", (60_u8, 20_u8, 20_u8)),
                    ("tech.weights.engineering", (20_u8, 60_u8, 20_u8)),
                    ("tech.weights.society", (20_u8, 20_u8, 60_u8)),
                ] {
                    if ui
                        .selectable_label((w_p, w_e, w_s) == (p, e, s), i18n.t(label_key))
                        .clicked()
                    {
                        command = Some(GameCommand::SetResearchWeights {
                            physics: p,
                            engineering: e,
                            society: s,
                        });
                    }
                }
            });
            ui.add_space(4.0);
            ui.columns(3, |cols| {
                let discs = [
                    (
                        moo_core::ResearchDiscipline::Physics,
                        "tech.discipline.physics",
                        Color32::from_rgb(110, 205, 255),
                    ),
                    (
                        moo_core::ResearchDiscipline::Engineering,
                        "tech.discipline.engineering",
                        Color32::from_rgb(245, 180, 90),
                    ),
                    (
                        moo_core::ResearchDiscipline::Society,
                        "tech.discipline.society",
                        Color32::from_rgb(130, 235, 165),
                    ),
                ];
                for (i, (disc, name_key, col)) in discs.into_iter().enumerate() {
                    let w = research_state.discipline_weight(disc);
                    egui::Frame::group(cols[i].style()).show(&mut cols[i], |ui| {
                        ui.colored_label(
                            col,
                            RichText::new(format!("{} ({w}%)", i18n.t(name_key))).strong(),
                        );
                        if let Some((tid, prog)) = research_state.active_slots.get(&disc) {
                            if let Some(t) = db.tech(tid) {
                                ui.small(i18n.tech_name(t));
                                let frac = if t.cost > 0 {
                                    (*prog as f32 / t.cost as f32).clamp(0.0, 1.0)
                                } else {
                                    0.0
                                };
                                ui.add(
                                    ProgressBar::new(frac)
                                        .desired_height(12.0)
                                        .text(format!("{prog}/{}", t.cost)),
                                );
                            }
                        } else {
                            ui.weak(i18n.t("tech.discipline.idle"));
                        }
                    });
                }
            });

            ui.add_space(6.0);

            // M86: Wiederholbare Endgame-Technologien (ab Tier 5/6 freigeschaltet)
            if research_state.has_unlocked_repeatables(db) {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.colored_label(
                            Color32::from_rgb(245, 210, 110),
                            RichText::new(i18n.t("tech.repeatable.heading")).strong(),
                        );
                        ui.separator();
                        ui.small(i18n.tf(
                            "tech.repeatable.rp_pool",
                            &[("rp", &engine.state().empire.research_points.to_string())],
                        ));
                    });
                    ui.horizontal_wrapped(|ui| {
                        for rep in moo_core::RepeatableTech::ALL {
                            let lvl = research_state.repeatable_level(rep);
                            let cost = moo_core::RepeatableTech::cost_for_level(lvl);
                            let can_afford = engine.state().empire.research_points >= cost;
                            let name_key = format!("tech.repeatable.{}", rep.key());
                            let btn_text = format!(
                                "{} Lv.{} ({} RP)",
                                i18n.t(&name_key),
                                lvl,
                                cost
                            );
                            if ui
                                .add_enabled(can_afford, egui::Button::new(btn_text))
                                .clicked()
                            {
                                command = Some(GameCommand::ResearchRepeatable { tech: rep });
                            }
                        }
                    });
                });
                ui.add_space(6.0);
            }

            // Feld-Filter (8 Forschungsfelder + Alle) & Live-Suche (M115) über egui-Memory persistiert
            let filter_id = egui::Id::new("orion_tech_field_filter");
            let mut selected_field: Option<String> =
                ui.ctx().data(|d| d.get_temp::<Option<String>>(filter_id)).unwrap_or(None);
            let search_id = egui::Id::new("orion_tech_search_query");
            let mut search_query: String =
                ui.ctx().data(|d| d.get_temp::<String>(search_id)).unwrap_or_default();

            let mut fields: Vec<String> = Vec::new();
            for tech in &db.techs {
                if !fields.contains(&tech.category) {
                    fields.push(tech.category.clone());
                }
            }

            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut search_query)
                        .hint_text(i18n.t("tech.search.placeholder"))
                        .desired_width(if layout.is_mobile { 130.0 } else { 170.0 }),
                );
                if !search_query.is_empty()
                    && ui.small_button(i18n.t("tech.search.clear")).clicked()
                {
                    search_query.clear();
                }
                ui.separator();
                if ui
                    .selectable_label(selected_field.is_none(), i18n.t("tech.field.all"))
                    .clicked()
                {
                    selected_field = None;
                }
                for field in &fields {
                    let active = selected_field.as_deref() == Some(field.as_str());
                    if ui
                        .selectable_label(active, i18n.tech_category(field))
                        .clicked()
                    {
                        selected_field = Some(field.clone());
                    }
                }
            });
            ui.ctx()
                .data_mut(|d| d.insert_temp(filter_id, selected_field.clone()));
            ui.ctx()
                .data_mut(|d| d.insert_temp(search_id, search_query.clone()));

            let query_lower = search_query.trim().to_lowercase();

            ui.separator();

            if tree_mode {
                if let Some(cmd) = draw_tech_tree_graph(
                    ui,
                    engine,
                    i18n,
                    &fields,
                    selected_field.as_deref(),
                    &query_lower,
                ) {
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

                        // Nach Tier innerhalb des Feldes gruppieren (mit M115-Suchfilter)
                        let mut by_tier: BTreeMap<u8, Vec<&TechDef>> = BTreeMap::new();
                        for tech in db.techs.iter().filter(|t| &t.category == field) {
                            if !query_lower.is_empty()
                                && !tech_matches_query(tech, i18n, &query_lower)
                            {
                                continue;
                            }
                            by_tier.entry(tech.tier).or_default().push(tech);
                        }
                        if by_tier.is_empty() {
                            continue;
                        }

                        ui.heading(
                            RichText::new(i18n.tech_category(field))
                                .color(Color32::from_rgb(175, 215, 255)),
                        );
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

fn tech_matches_query(tech: &TechDef, i18n: &I18n, query_lower: &str) -> bool {
    i18n.tech_name(tech).to_lowercase().contains(query_lower)
        || i18n.tech_desc(tech).to_lowercase().contains(query_lower)
        || tech.id.as_str().to_lowercase().contains(query_lower)
}

/// Zeichnet den interaktiven visuellen Forschungsbaum mit Stufen-Spalten, Farbbändern
/// und Verbindungslinien zwischen Voraussetzungen und Folge-Technologien (M45/M115).
fn draw_tech_tree_graph(
    ui: &mut Ui,
    engine: &GameEngine,
    i18n: &I18n,
    fields: &[String],
    selected_field: Option<&str>,
    query_lower: &str,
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

    // M79: Interaktiver Zoom & M87: Interaktive Tech-Pfad-Suche im Knoten-Baum
    let zoom_id = egui::Id::new("orion_tech_tree_zoom");
    let mut zoom: f32 = ui.ctx().data(|d| d.get_temp::<f32>(zoom_id)).unwrap_or(1.0);
    let target_id = egui::Id::new("orion_tech_path_target");
    let mut path_target: Option<TechId> = ui
        .ctx()
        .data(|d| d.get_temp::<Option<TechId>>(target_id))
        .unwrap_or(None);

    ui.horizontal_wrapped(|ui| {
        ui.weak(i18n.t("tech.zoom_label"));
        if ui.small_button("−").clicked() {
            zoom = (zoom - 0.1).clamp(0.65, 1.25);
        }
        ui.small(format!("{:.0}%", zoom * 100.0));
        if ui.small_button("+").clicked() {
            zoom = (zoom + 0.1).clamp(0.65, 1.25);
        }
        if ui.small_button("100%").clicked() {
            zoom = 1.0;
        }
        ui.separator();
        ui.weak(i18n.t("tech.path_search.label"));
        let selected_label = path_target
            .as_ref()
            .and_then(|id| db.tech(id))
            .map_or_else(|| i18n.t("tech.path_search.none"), |t| i18n.tech_name(t));
        egui::ComboBox::from_id_salt("orion_tech_path_combo")
            .selected_text(selected_label)
            .width(180.0)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(path_target.is_none(), i18n.t("tech.path_search.none"))
                    .clicked()
                {
                    path_target = None;
                }
                for tech in &db.techs {
                    if research_state.is_unlocked(&tech.id) {
                        continue;
                    }
                    let is_sel = path_target.as_ref() == Some(&tech.id);
                    if ui
                        .selectable_label(
                            is_sel,
                            format!("T{} · {}", tech.tier, i18n.tech_name(tech)),
                        )
                        .clicked()
                    {
                        path_target = Some(tech.id.clone());
                    }
                }
            });
        if path_target.is_some() && ui.small_button("×").clicked() {
            path_target = None;
        }
        ui.separator();
        ui.colored_label(
            Color32::from_rgb(255, 205, 95),
            i18n.t("tech.synergy_legend"),
        );
    });
    ui.ctx().data_mut(|d| {
        d.insert_temp(zoom_id, zoom);
        d.insert_temp(target_id, path_target.clone());
    });
    let highlighted_path = path_target
        .as_ref()
        .map(|tid| moo_core::compute_tech_path(tid, research_state, db))
        .unwrap_or_default();
    ui.add_space(4.0);

    let left_label_w = 115.0_f32 * zoom;
    let col_w = 215.0_f32 * zoom;
    let node_w = 168.0_f32 * zoom;
    let node_h = 52.0_f32 * zoom;
    let node_gap_y = 10.0_f32 * zoom;
    let header_h = 30.0_f32 * zoom;
    let lane_pad_y = 14.0_f32 * zoom;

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
                    i18n.tech_category(field_name),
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

            // M79: Geschwungene kubische Bézier-Verbindungslinien mit Pfeilspitzen & Quer-Synergien
            for (dst_id, (dst_local, dst_tech, _)) in &node_rects {
                let dst_r = dst_local.translate(origin);
                let dst_in = Pos2::new(dst_r.min.x, dst_r.center().y);

                let mut parents: Vec<(&TechId, bool)> = dst_tech
                    .prerequisites
                    .iter()
                    .map(|p| (p, false))
                    .collect();
                if let Some(req_grp) = &dst_tech.required_tier_group {
                    // Für Tier-Gruppen nur den mittleren Knoten als sauberen Sammel-Anker nutzen,
                    // um 3x3 Linien-Salat zu vermeiden (M79).
                    let grp_techs = db.techs_in_tier_group(req_grp);
                    if let Some(rep) = grp_techs.get(grp_techs.len() / 2) {
                        if !parents.iter().any(|(id, _)| *id == &rep.id) {
                            parents.push((&rep.id, true));
                        }
                    }
                }

                for (parent_id, is_group_link) in parents {
                    if let Some((src_local, src_tech, _)) = node_rects.get(parent_id) {
                        let src_r = src_local.translate(origin);
                        let src_out = Pos2::new(src_r.max.x, src_r.center().y);
                        let highlighted = hovered_tech_id.as_ref() == Some(dst_id)
                            || hovered_tech_id.as_ref() == Some(parent_id);
                        let is_cross_branch = src_tech.category != dst_tech.category;
                        let unlocked = if is_group_link {
                            dst_tech
                                .required_tier_group
                                .as_deref()
                                .is_some_and(|g| {
                                    db.techs_in_tier_group(g)
                                        .iter()
                                        .any(|t| research_state.is_unlocked(&t.id))
                                })
                        } else {
                            research_state.is_unlocked(parent_id)
                        };
                        let on_search_path = highlighted_path.contains(dst_id)
                            && highlighted_path.contains(parent_id);
                        let (col, width) = if on_search_path {
                            (Color32::from_rgb(255, 225, 80), 2.8_f32)
                        } else if highlighted {
                            (Color32::from_rgb(120, 235, 255), 2.4_f32)
                        } else if is_cross_branch {
                            (
                                if unlocked {
                                    Color32::from_rgba_unmultiplied(255, 210, 95, 210)
                                } else {
                                    Color32::from_rgba_unmultiplied(215, 165, 75, 115)
                                },
                                1.5_f32,
                            )
                        } else if unlocked {
                            (Color32::from_rgba_unmultiplied(95, 215, 135, 185), 1.8_f32)
                        } else {
                            (Color32::from_rgba_unmultiplied(95, 120, 165, 115), 1.2_f32)
                        };

                        let dx = ((dst_in.x - src_out.x).abs() * 0.48).max(24.0);
                        let ctrl1 = Pos2::new(src_out.x + dx, src_out.y);
                        let ctrl2 = Pos2::new(dst_in.x - dx, dst_in.y);
                        let bezier = egui::epaint::CubicBezierShape::from_points_stroke(
                            [src_out, ctrl1, ctrl2, dst_in],
                            false,
                            Color32::TRANSPARENT,
                            Stroke::new(width, col),
                        );
                        painter.add(bezier);

                        // Kleine Pfeilspitze am Ziel-Knoten
                        let arrow_len = 5.5_f32;
                        let tip = dst_in;
                        let a1 = Pos2::new(tip.x - arrow_len, tip.y - 3.2);
                        let a2 = Pos2::new(tip.x - arrow_len, tip.y + 3.2);
                        painter.add(egui::Shape::convex_polygon(
                            vec![tip, a1, a2],
                            col,
                            Stroke::NONE,
                        ));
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
                let on_path = highlighted_path.contains(tech_id);
                let search_match =
                    !query_lower.is_empty() && tech_matches_query(tech, i18n, query_lower);
                let border = if search_match {
                    Color32::from_rgb(80, 245, 255)
                } else if on_path {
                    Color32::from_rgb(255, 225, 80)
                } else {
                    match tech.rarity {
                        moo_core::TechRarity::Rare => Color32::from_rgb(195, 125, 255),
                        moo_core::TechRarity::Dangerous => Color32::from_rgb(255, 85, 85),
                        moo_core::TechRarity::Common => border,
                    }
                };

                painter.rect_filled(r, 5.0, bg);
                painter.rect_stroke(
                    r,
                    5.0,
                    Stroke::new(
                        if on_path {
                            2.6_f32
                        } else if is_hovered {
                            2.2_f32
                        } else {
                            1.3_f32
                        },
                        border,
                    ),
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
                        format!("{name} [OK]")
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
