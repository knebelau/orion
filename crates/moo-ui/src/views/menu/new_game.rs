use super::*;

fn setup_section_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(18, 26, 44, 225))
        .stroke(egui::Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(85, 130, 185, 75),
        ))
        .corner_radius(8.0)
        .inner_margin(egui::Margin::same(14))
}

/// Dezente horizontale Trennlinie zwischen den einzelnen Optionsgruppen im Setup-Screen.
fn setup_option_divider(ui: &mut egui::Ui) {
    ui.add_space(7.0);
    let (rect, _) = ui.allocate_exact_size(
        egui::Vec2::new(ui.available_width(), 1.0),
        egui::Sense::hover(),
    );
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        egui::Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(95, 145, 200, 52)),
    );
    ui.add_space(7.0);
}

fn draw_galaxy_settings_card(
    ui: &mut egui::Ui,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    setup: &mut NewGameSetupState,
    ui_time: f64,
    min_content_h: Option<f32>,
) -> f32 {
    let mut natural_h = 0.0_f32;
    setup_section_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let start_y = ui.cursor().top();
        ui.label(
            RichText::new(i18n.t("setup.section.galaxy"))
                .strong()
                .size(15.0)
                .color(Color32::from_rgb(135, 215, 255)),
        );
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(8.0);

        // Galaxie-Größe
        ui.label(RichText::new(i18n.t("setup.galaxy_size")).strong());
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for size in GalaxySize::all() {
                let label = format!("{} ({})", i18n.galaxy_size(size), size.system_count());
                if ui
                    .selectable_label(setup.galaxy_size == size, label)
                    .clicked()
                {
                    setup.galaxy_size = size;
                }
            }
        });

        setup_option_divider(ui);
        ui.label(RichText::new(i18n.t("setup.galaxy_shape")).strong());
        ui.add_space(6.0);
        let avail_w = ui.available_width();
        let gap = 6.0_f32;
        let tile_w = ((avail_w - gap * 4.0) / 5.0).clamp(68.0, 86.0);
        let tile_h = 74.0_f32;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(gap, gap);
            for shape in moo_core::GalaxyShape::all() {
                let key = format!("setup.shape.{}", shape.key());
                let label = i18n.t(&key);
                let selected = setup.galaxy_shape == shape;
                let (rect, resp) =
                    ui.allocate_exact_size(egui::vec2(tile_w, tile_h), egui::Sense::click());
                let hovered = resp.hovered();
                let border = if selected {
                    egui::Stroke::new(2.0_f32, Color32::from_rgb(105, 215, 255))
                } else if hovered {
                    egui::Stroke::new(1.2_f32, Color32::from_rgb(95, 145, 200))
                } else {
                    egui::Stroke::new(1.0_f32, Color32::from_rgb(48, 66, 98))
                };
                let fill = if selected {
                    Color32::from_rgb(24, 44, 72)
                } else if hovered {
                    Color32::from_rgb(19, 30, 50)
                } else {
                    Color32::from_rgb(14, 21, 35)
                };
                let painter = ui.painter();
                painter.rect_filled(rect, 6.0, fill);
                painter.rect_stroke(rect, 6.0, border, egui::StrokeKind::Inside);

                if let Some(tex) = sprites.galaxy_shape(shape) {
                    let img_rect = egui::Rect::from_center_size(
                        egui::pos2(rect.center().x, rect.top() + 29.0),
                        egui::vec2(46.0, 46.0),
                    );
                    painter.image(
                        tex.id(),
                        img_rect,
                        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                }
                let text_col = if selected {
                    Color32::from_rgb(225, 245, 255)
                } else {
                    Color32::from_rgb(175, 195, 220)
                };
                painter.text(
                    egui::pos2(rect.center().x, rect.bottom() - 10.0),
                    egui::Align2::CENTER_CENTER,
                    label,
                    egui::FontId::proportional(10.5),
                    text_col,
                );

                if resp.on_hover_text(label).clicked() {
                    setup.galaxy_shape = shape;
                }
            }
        });

        setup_option_divider(ui);
        // Spieleranzahl / KI-Gegner
        ui.label(RichText::new(i18n.t("setup.players")).strong());
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for ai_count in MIN_AI_COUNT..=MAX_AI_COUNT {
                let total_players = ai_count + 1;
                let label = if ai_count == 0 {
                    i18n.t("setup.players_solo").to_string()
                } else {
                    i18n.tf(
                        "setup.players_option",
                        &[
                            ("total", &total_players.to_string()),
                            ("ai", &ai_count.to_string()),
                        ],
                    )
                };
                if ui
                    .selectable_label(setup.ai_count == ai_count, label)
                    .clicked()
                {
                    setup.ai_count = ai_count;
                }
            }
        });

        setup_option_divider(ui);
        // Schwierigkeitsgrad
        ui.label(RichText::new(i18n.t("setup.difficulty")).strong());
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for diff in Difficulty::all() {
                if ui
                    .selectable_label(setup.difficulty == diff, i18n.difficulty(diff))
                    .clicked()
                {
                    setup.difficulty = diff;
                }
            }
        });
        ui.weak(i18n.tf(
            "setup.difficulty_hint",
            &[
                (
                    "player_cr",
                    &setup.difficulty.player_starting_credits().to_string(),
                ),
                (
                    "ai_cr",
                    &setup.difficulty.ai_starting_credits().to_string(),
                ),
            ],
        ));

        setup_option_divider(ui);
        // Seed-Auswahl
        ui.label(RichText::new(i18n.t("setup.seed")).strong());
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut setup.random_seed, i18n.t("setup.seed_random"));
            if !setup.random_seed {
                ui.add(
                    egui::TextEdit::singleline(&mut setup.seed_input).desired_width(140.0),
                );
                if ui.button(i18n.t("setup.seed_roll")).clicked() {
                    let rolled = setup.generate_seed(ui_time);
                    setup.seed_input = rolled.to_string();
                    setup.seed_error = None;
                }
            }
        });

        natural_h = ui.cursor().top() - start_y;
        if let Some(target_h) = min_content_h {
            if target_h > natural_h {
                ui.add_space(target_h - natural_h);
            }
        }
    });
    natural_h
}

/// Kompakte Optionsleiste über die volle Breite unterhalb der beiden Hauptkarten.
fn draw_match_options_bar(ui: &mut egui::Ui, i18n: &I18n, setup: &mut NewGameSetupState) {
    egui::Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(18, 26, 44, 225))
        .stroke(egui::Stroke::new(
            1.0_f32,
            Color32::from_rgba_unmultiplied(85, 130, 185, 75),
        ))
        .corner_radius(8.0)
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                ui.label(RichText::new(i18n.t("setup.crisis_strength")).strong());
                for cs in moo_core::CrisisStrength::ALL {
                    let k = format!("setup.crisis.{}", cs.key());
                    if ui
                        .selectable_label(setup.crisis_strength == cs, i18n.t(&k))
                        .clicked()
                    {
                        setup.crisis_strength = cs;
                    }
                }
                ui.separator();
                ui.checkbox(&mut setup.hyperlane_mode, i18n.t("setup.hyperlane_mode"));
                ui.separator();
                ui.checkbox(&mut setup.allow_turn_undo, i18n.t("setup.allow_turn_undo"))
                    .on_hover_text(i18n.t("setup.allow_turn_undo_hint"));
            });
        });
}

fn draw_empire_settings_card(
    ui: &mut egui::Ui,
    db: &GameDatabase,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    setup: &mut NewGameSetupState,
    min_content_h: Option<f32>,
) -> f32 {
    let mut natural_h = 0.0_f32;
    setup_section_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let start_y = ui.cursor().top();
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(i18n.t("setup.section.empire"))
                    .strong()
                    .size(15.0)
                    .color(Color32::from_rgb(135, 215, 255)),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .selectable_label(setup.custom_race_mode, i18n.t("setup.race.custom"))
                    .clicked()
                {
                    setup.custom_race_mode = true;
                }
                if ui
                    .selectable_label(!setup.custom_race_mode, i18n.t("setup.race.preset"))
                    .clicked()
                {
                    setup.custom_race_mode = false;
                }
            });
        });
        ui.add_space(6.0);
        ui.separator();
        ui.add_space(8.0);

        // Volk & Spezies-Traits prominent oben
        ui.label(RichText::new(i18n.t("setup.race")).strong());
        ui.add_space(4.0);
        if !setup.custom_race_mode {
            ui.horizontal_wrapped(|ui| {
                for race in &db.races {
                    if ui
                        .selectable_label(
                            setup.selected_race == race.id,
                            i18n.race_name(race),
                        )
                        .clicked()
                    {
                        setup.selected_race = race.id.clone();
                    }
                }
            });
            if let Some(race) = db.race(&setup.selected_race) {
                ui.add_space(8.0);
                egui::Frame::NONE
                    .fill(Color32::from_rgba_unmultiplied(12, 18, 32, 210))
                    .stroke(egui::Stroke::new(
                        1.0_f32,
                        Color32::from_rgba_unmultiplied(90, 145, 200, 65),
                    ))
                    .corner_radius(6.0)
                    .inner_margin(egui::Margin::same(8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            if let Some(tex) = sprites.race_portrait(race.id.as_str()) {
                                egui::Frame::NONE
                                    .stroke(egui::Stroke::new(
                                        1.5_f32,
                                        Color32::from_rgba_unmultiplied(90, 200, 255, 130),
                                    ))
                                    .corner_radius(6.0)
                                    .inner_margin(egui::Margin::same(2))
                                    .show(ui, |ui| {
                                        ui.add(egui::Image::new((
                                            tex.id(),
                                            egui::Vec2::splat(88.0),
                                        )));
                                    });
                            }
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(i18n.race_name(race))
                                        .strong()
                                        .size(14.0)
                                        .color(Color32::from_rgb(230, 240, 255)),
                                );
                                ui.add_space(2.0);
                                ui.weak(i18n.race_desc(race));
                                ui.add_space(6.0);
                                ui.horizontal_wrapped(|ui| {
                                    for tid in &race.traits {
                                        if let Some(t) = db.trait_def(tid) {
                                            let pill_col = if t.cost >= 0 {
                                                Color32::from_rgb(125, 230, 165)
                                            } else {
                                                Color32::from_rgb(255, 145, 135)
                                            };
                                            egui::Frame::NONE
                                                .fill(Color32::from_rgba_unmultiplied(24, 36, 58, 220))
                                                .stroke(egui::Stroke::new(
                                                    1.0_f32,
                                                    Color32::from_rgba_unmultiplied(
                                                        pill_col.r(),
                                                        pill_col.g(),
                                                        pill_col.b(),
                                                        95,
                                                    ),
                                                ))
                                                .corner_radius(4.0)
                                                .inner_margin(egui::Margin::symmetric(6, 2))
                                                .show(ui, |ui| {
                                                    ui.label(
                                                        RichText::new(i18n.trait_name(t))
                                                            .small()
                                                            .color(pill_col),
                                                    )
                                                    .on_hover_text(i18n.trait_desc(t));
                                                });
                                        }
                                    }
                                });
                            });
                        });
                    });
            }
        } else {
            ui.horizontal(|ui| {
                ui.label(i18n.t("setup.race.custom_name"));
                ui.text_edit_singleline(&mut setup.custom_race_name);
                if ui
                    .small_button(i18n.t("setup.race.save_preset"))
                    .clicked()
                    && !setup.custom_race_name.trim().is_empty()
                {
                    let name = setup.custom_race_name.trim().to_string();
                    setup.saved_custom_presets.retain(|(n, _)| n != &name);
                    setup
                        .saved_custom_presets
                        .push((name, setup.custom_traits.clone()));
                }
            });
            if !setup.saved_custom_presets.is_empty() {
                let mut load_preset = None;
                let mut del_idx = None;
                ui.horizontal_wrapped(|ui| {
                    for (i, (pname, ptrait)) in setup.saved_custom_presets.iter().enumerate() {
                        if ui.small_button(pname).clicked() {
                            load_preset = Some((pname.clone(), ptrait.clone()));
                        }
                        if ui.small_button("×").clicked() {
                            del_idx = Some(i);
                        }
                    }
                });
                if let Some((pname, ptraits)) = load_preset {
                    setup.custom_race_name = pname;
                    setup.custom_traits = ptraits;
                }
                if let Some(i) = del_idx {
                    setup.saved_custom_presets.remove(i);
                }
            }
            ui.add_space(4.0);
            let rem = setup.remaining_custom_points(db);
            let pts_color = if rem >= 0 {
                Color32::from_rgb(120, 230, 145)
            } else {
                Color32::from_rgb(255, 110, 110)
            };
            ui.colored_label(
                pts_color,
                RichText::new(i18n.tf(
                    "setup.race.points_remaining",
                    &[
                        ("rem", &rem.to_string()),
                        ("max", &CUSTOM_RACE_POINT_BUDGET.to_string()),
                    ],
                ))
                .strong(),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for trait_def in &db.traits {
                    let is_selected = setup.custom_traits.contains(&trait_def.id);
                    let cost_str = if trait_def.cost > 0 {
                        format!("-{}", trait_def.cost)
                    } else {
                        format!("+{}", -trait_def.cost)
                    };
                    let label = format!("{} ({cost_str})", i18n.trait_name(trait_def));
                    let resp = ui
                        .selectable_label(is_selected, label)
                        .on_hover_text(i18n.trait_desc(trait_def));
                    if resp.clicked() {
                        setup.toggle_custom_trait(&trait_def.id, db);
                    }
                }
            });
        }

        setup_option_divider(ui);
        // Imperiums-Wappen & Farbe
        ui.label(RichText::new(i18n.t("setup.emblem")).strong());
        ui.add_space(4.0);
        let pcol = Color32::from_rgb(
            setup.emblem.primary_rgb[0],
            setup.emblem.primary_rgb[1],
            setup.emblem.primary_rgb[2],
        );
        ui.horizontal_wrapped(|ui| {
            let (preview_rect, _) =
                ui.allocate_exact_size(egui::Vec2::splat(52.0), egui::Sense::hover());
            ui.painter()
                .rect_filled(preview_rect, 8.0, Color32::from_rgb(14, 22, 38));
            ui.painter().rect_stroke(
                preview_rect,
                8.0,
                egui::Stroke::new(1.5_f32, pcol),
                egui::StrokeKind::Inside,
            );
            let preview_tex = sprites.emblem(setup.emblem.icon);
            crate::views::emblem::draw_emblem(
                ui.painter(),
                preview_tex,
                setup.emblem.icon,
                preview_rect.center(),
                42.0,
                pcol,
            );
            ui.add_space(6.0);
            for icon in moo_core::EmblemIcon::ALL {
                let tex = sprites.emblem(icon);
                if crate::views::emblem::emblem_icon_button(
                    ui,
                    tex,
                    icon,
                    setup.emblem.icon == icon,
                    pcol,
                ) {
                    setup.emblem.icon = icon;
                }
            }
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for (rgb, label) in [
                ([80, 195, 255], "Cyan"),
                ([245, 195, 75], "Gold"),
                ([115, 230, 145], "Emerald"),
                ([245, 95, 95], "Crimson"),
                ([195, 120, 255], "Violet"),
            ] {
                let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                let active = setup.emblem.primary_rgb == rgb;
                let btn = egui::Button::new(
                    RichText::new(label)
                        .color(if active { Color32::WHITE } else { c })
                        .strong(),
                )
                .fill(if active {
                    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 65)
                } else {
                    Color32::from_rgba_unmultiplied(20, 30, 48, 210)
                })
                .stroke(egui::Stroke::new(
                    if active { 1.5_f32 } else { 1.0_f32 },
                    if active {
                        c
                    } else {
                        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 110)
                    },
                ));
                if ui.add(btn).clicked() {
                    setup.emblem.primary_rgb = rgb;
                }
            }
        });

        setup_option_divider(ui);
        // Imperiums-Ethik & Ausrichtung
        ui.label(RichText::new(i18n.t("setup.ethic")).strong());
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for ethic in moo_core::EmpireEthic::all() {
                let (name_key, _) = ethic_i18n_keys(ethic);
                if ui
                    .selectable_label(setup.ethic == ethic, i18n.t(name_key))
                    .clicked()
                {
                    setup.ethic = ethic;
                }
            }
        });
        let (_, ethic_desc_key) = ethic_i18n_keys(setup.ethic);
        ui.add_space(2.0);
        ui.weak(i18n.t(ethic_desc_key));

        natural_h = ui.cursor().top() - start_y;
        if let Some(target_h) = min_content_h {
            if target_h > natural_h {
                ui.add_space(target_h - natural_h);
            }
        }
    });
    natural_h
}

/// Zeichnet die „Neues Spiel“-Konfigurationsmaske (`AppScreen::NewGameSetup`, M124: 2-Spalten-Dashboard).
pub fn draw_new_game_setup(
    ctx: &egui::Context,
    db: &GameDatabase,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    setup: &mut NewGameSetupState,
) -> Option<MenuAction> {
    let mut action = None;
    let ui_time = ctx.input(|i| i.time);
    let layout = UiLayout::from_ctx(ctx);
    let two_columns = !layout.is_mobile && layout.screen_size.x >= 860.0;
    let card_w = if two_columns {
        layout.card_width(980.0)
    } else {
        layout.card_width(580.0)
    };
    let action_btn_h = if layout.is_mobile {
        TOUCH_MIN_BUTTON_HEIGHT
    } else {
        38.0
    };

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(theme::BG_SPACE))
        .show(ctx, |ui| {
            draw_menu_galaxy_backdrop(ui, sprites, 125);
            let viewport_h = ui.available_height();
            let card_h_id = egui::Id::new("new_game_setup_card_height");
            let prev_card_h: f32 = ui
                .ctx()
                .data(|d| d.get_temp::<f32>(card_h_id))
                .unwrap_or(640.0);

            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    let top_pad = if layout.is_mobile {
                        12.0
                    } else {
                        ((viewport_h - prev_card_h) * 0.5).max(16.0)
                    };
                    ui.add_space(top_pad);

                    let card_resp = egui::Frame::group(ui.style())
                        .fill(Color32::from_rgba_unmultiplied(12, 18, 32, 236))
                        .stroke(egui::Stroke::new(
                            1.0_f32,
                            Color32::from_rgba_unmultiplied(90, 210, 255, 105),
                        ))
                        .corner_radius(12.0)
                        .inner_margin(egui::Margin::same(if layout.is_mobile { 14 } else { 22 }))
                        .show(ui, |ui| {
                            ui.set_width(card_w);
                            ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                                // Kopfzeile mit Titel & Sprach-Umschalter
                                ui.horizontal(|ui| {
                                    ui.heading(
                                        RichText::new(i18n.t("setup.title"))
                                            .size(22.0)
                                            .color(theme::ACCENT_CYAN),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let current = i18n.language();
                                            for &lang in Language::ALL.iter().rev() {
                                                if ui
                                                    .selectable_label(current == lang, lang.label())
                                                    .clicked()
                                                    && current != lang
                                                {
                                                    action = Some(MenuAction::ChangeLanguage(lang));
                                                }
                                            }
                                        },
                                    );
                                });

                                ui.add_space(8.0);
                                ui.separator();
                                ui.add_space(12.0);

                                // 2-Spalten-Dashboard (Desktop) oder gestapelt (Mobile)
                                if two_columns {
                                    let col_h_id = egui::Id::new("new_game_setup_col_heights");
                                    let (prev_left_h, prev_right_h): (f32, f32) = ui
                                        .ctx()
                                        .data(|d| d.get_temp::<(f32, f32)>(col_h_id))
                                        .unwrap_or((0.0, 0.0));
                                    let target_h = prev_left_h.max(prev_right_h);
                                    let min_h = (target_h > 0.0).then_some(target_h);
                                    let mut left_h = 0.0_f32;
                                    let mut right_h = 0.0_f32;
                                    ui.columns(2, |cols| {
                                        left_h = draw_galaxy_settings_card(
                                            &mut cols[0],
                                            sprites,
                                            i18n,
                                            setup,
                                            ui_time,
                                            min_h,
                                        );
                                        right_h = draw_empire_settings_card(
                                            &mut cols[1],
                                            db,
                                            sprites,
                                            i18n,
                                            setup,
                                            min_h,
                                        );
                                    });
                                    ui.ctx()
                                        .data_mut(|d| d.insert_temp(col_h_id, (left_h, right_h)));
                                    if (left_h - prev_left_h).abs() > 0.5
                                        || (right_h - prev_right_h).abs() > 0.5
                                    {
                                        ui.ctx().request_repaint();
                                    }
                                    ui.add_space(10.0);
                                    draw_match_options_bar(ui, i18n, setup);
                                } else {
                                    draw_empire_settings_card(ui, db, sprites, i18n, setup, None);
                                    ui.add_space(10.0);
                                    draw_galaxy_settings_card(ui, sprites, i18n, setup, ui_time, None);
                                    ui.add_space(10.0);
                                    draw_match_options_bar(ui, i18n, setup);
                                }

                                if let Some(err) = &setup.seed_error {
                                    ui.add_space(8.0);
                                    ui.colored_label(theme::ACCENT_RED, err);
                                }

                                ui.add_space(14.0);
                                ui.separator();
                                ui.add_space(10.0);

                                // Fußzeile: Zurück | Live-Zusammenfassung | Spiel starten
                                let race_label = if setup.custom_race_mode {
                                    setup.custom_race_name.trim().to_string()
                                } else {
                                    db.race(&setup.selected_race)
                                        .map(|r| i18n.race_name(r).to_string())
                                        .unwrap_or_default()
                                };
                                let summary = format!(
                                    "{} · {} ({}) · {} · {}",
                                    race_label,
                                    i18n.galaxy_size(setup.galaxy_size),
                                    setup.galaxy_size.system_count(),
                                    if setup.ai_count == 0 {
                                        i18n.t("setup.players_solo").to_string()
                                    } else {
                                        i18n.tf(
                                            "setup.players_option",
                                            &[
                                                ("total", &(setup.ai_count + 1).to_string()),
                                                ("ai", &setup.ai_count.to_string()),
                                            ],
                                        )
                                    },
                                    i18n.difficulty(setup.difficulty),
                                );

                                ui.horizontal(|ui| {
                                    let back_w = if layout.is_mobile { 110.0 } else { 130.0 };
                                    let start_w = if layout.is_mobile { 160.0 } else { 190.0 };
                                    if ui
                                        .add_sized(
                                            [back_w, action_btn_h],
                                            theme::secondary_button(i18n.t("setup.back"), 14.0),
                                        )
                                        .clicked()
                                    {
                                        action = Some(MenuAction::Back);
                                    }

                                    if two_columns {
                                        ui.add_space(12.0);
                                        ui.weak(summary);
                                    }

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui
                                                .add_sized(
                                                    [start_w, action_btn_h],
                                                    theme::primary_button(
                                                        i18n.t("setup.start"),
                                                        15.0,
                                                    ),
                                                )
                                                .clicked()
                                            {
                                                if let Some(config) =
                                                    setup.build_config(ui_time, db, i18n)
                                                {
                                                    action =
                                                        Some(MenuAction::StartNewGame(config));
                                                }
                                            }
                                        },
                                    );
                                });
                            });
                        });
                    ui.ctx()
                        .data_mut(|d| d.insert_temp(card_h_id, card_resp.response.rect.height()));
                    ui.add_space(16.0);
                });
            });
        });

    action
}

pub(crate) fn ethic_i18n_keys(ethic: moo_core::EmpireEthic) -> (&'static str, &'static str) {
    match ethic {
        moo_core::EmpireEthic::Balanced => ("ethic.balanced.name", "ethic.balanced.desc"),
        moo_core::EmpireEthic::ResearchFocus => {
            ("ethic.research_focus.name", "ethic.research_focus.desc")
        }
        moo_core::EmpireEthic::TradeRepublic => {
            ("ethic.trade_republic.name", "ethic.trade_republic.desc")
        }
        moo_core::EmpireEthic::Expansionist => {
            ("ethic.expansionist.name", "ethic.expansionist.desc")
        }
        moo_core::EmpireEthic::Pacifist => ("ethic.pacifist.name", "ethic.pacifist.desc"),
        moo_core::EmpireEthic::Cybernetic => ("ethic.cybernetic.name", "ethic.cybernetic.desc"),
    }
}
