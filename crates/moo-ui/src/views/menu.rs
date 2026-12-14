use egui::{Color32, RichText};
use moo_core::{
    Difficulty, GalaxySize, GameConfig, GameDatabase, RaceId, RaceSelection, TraitId,
    CUSTOM_RACE_POINT_BUDGET, DEFAULT_AI_COUNT, DEFAULT_GAME_SEED, MAX_AI_COUNT, MIN_AI_COUNT,
};

use crate::{
    i18n::{I18n, Language},
    responsive::{UiLayout, TOUCH_MIN_BUTTON_HEIGHT},
    sprites::SpriteAtlas,
    theme,
};

/// Aktive Bildschirm-Ansicht der UI-Anwendung.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppScreen {
    MainMenu,
    NewGameSetup,
    InGame,
}

/// UI-lokaler Zustand für die „Neues Spiel“-Konfigurationsmaske.
#[derive(Debug, Clone)]
pub struct NewGameSetupState {
    pub galaxy_size: GalaxySize,
    pub ai_count: usize,
    pub difficulty: Difficulty,
    pub random_seed: bool,
    pub seed_input: String,
    pub seed_error: Option<String>,
    pub custom_race_mode: bool,
    pub selected_race: RaceId,
    pub custom_race_name: String,
    pub custom_traits: Vec<TraitId>,
    /// Gespeicherte benutzerdefinierte Völker-Presets (Name + Traits, M104).
    pub saved_custom_presets: Vec<(String, Vec<TraitId>)>,
    pub hyperlane_mode: bool,
    pub galaxy_shape: moo_core::GalaxyShape,
    pub ethic: moo_core::EmpireEthic,
    pub emblem: moo_core::EmpireEmblem,
    pub crisis_strength: moo_core::CrisisStrength,
    seed_nonce: u64,
}

impl Default for NewGameSetupState {
    fn default() -> Self {
        Self {
            galaxy_size: GalaxySize::Medium,
            ai_count: DEFAULT_AI_COUNT,
            difficulty: Difficulty::Normal,
            random_seed: true,
            seed_input: DEFAULT_GAME_SEED.to_string(),
            seed_error: None,
            custom_race_mode: false,
            selected_race: RaceId("terrans".to_string()),
            custom_race_name: "Nova-Republik".to_string(),
            custom_traits: vec![TraitId("thrifty".to_string())],
            saved_custom_presets: Vec::new(),
            hyperlane_mode: false,
            galaxy_shape: moo_core::GalaxyShape::Elliptical,
            ethic: moo_core::EmpireEthic::default(),
            emblem: moo_core::EmpireEmblem::default(),
            crisis_strength: moo_core::CrisisStrength::Normal,
            seed_nonce: 1,
        }
    }
}

impl NewGameSetupState {
    fn remaining_custom_points(&self, db: &GameDatabase) -> i32 {
        let spent: i32 = self
            .custom_traits
            .iter()
            .filter_map(|id| db.trait_def(id))
            .map(|t| t.cost)
            .sum();
        CUSTOM_RACE_POINT_BUDGET - spent
    }

    fn toggle_custom_trait(&mut self, trait_id: &TraitId, db: &GameDatabase) {
        if let Some(pos) = self.custom_traits.iter().position(|id| id == trait_id) {
            self.custom_traits.remove(pos);
            return;
        }
        // Bei Exklusiv-Gruppen ggf. den bisherigen Trait derselben Gruppe ersetzen.
        if let Some(group) = db
            .trait_def(trait_id)
            .and_then(|t| t.exclusive_group.as_deref())
        {
            self.custom_traits.retain(|existing| {
                db.trait_def(existing)
                    .and_then(|t| t.exclusive_group.as_deref())
                    != Some(group)
            });
        }
        self.custom_traits.push(trait_id.clone());
    }

    fn generate_seed(&mut self, ui_time: f64) -> u64 {
        self.seed_nonce = self.seed_nonce.wrapping_add(1);
        let time_bits = (ui_time * 1_000_000.0) as u64;
        let mixed = time_bits
            .wrapping_mul(6364136223846793005)
            .wrapping_add(self.seed_nonce.wrapping_mul(1_442_695_040_888_963_407))
            .wrapping_add(0x9E37_79B9_7F4A_7C15);
        // Lesbare positive Seed-Zahl erzeugen.
        (mixed % 9_999_999).max(1)
    }

    fn build_config(&mut self, ui_time: f64, db: &GameDatabase, i18n: &I18n) -> Option<GameConfig> {
        let seed = if self.random_seed {
            let generated = self.generate_seed(ui_time);
            self.seed_input = generated.to_string();
            self.seed_error = None;
            generated
        } else {
            match self.seed_input.trim().parse::<u64>() {
                Ok(val) => {
                    self.seed_error = None;
                    val
                }
                Err(_) => {
                    self.seed_error = Some(i18n.t("app.error.invalid_seed").to_string());
                    return None;
                }
            }
        };

        let player_race = if self.custom_race_mode {
            if self.custom_race_name.trim().is_empty() {
                self.seed_error = Some(i18n.t("setup.race.error_empty_name").to_string());
                return None;
            }
            if self.remaining_custom_points(db) < 0 {
                self.seed_error = Some(i18n.t("setup.race.error_budget").to_string());
                return None;
            }
            RaceSelection::Custom {
                name: self.custom_race_name.trim().to_string(),
                traits: self.custom_traits.clone(),
            }
        } else {
            RaceSelection::Preset(self.selected_race.clone())
        };

        Some(GameConfig {
            galaxy_size: self.galaxy_size,
            ai_count: self.ai_count.clamp(MIN_AI_COUNT, MAX_AI_COUNT),
            difficulty: self.difficulty,
            seed: Some(seed),
            custom_system_count: None,
            player_race,
            hyperlane_mode: self.hyperlane_mode,
            galaxy_shape: self.galaxy_shape,
            ethic: self.ethic,
            emblem: self.emblem,
            crisis_strength: self.crisis_strength,
            turn_limit: None,
        })
    }
}

/// UI-Zustand für den direkten Spielstand-Import vom Startscreen (M126).
#[derive(Default)]
pub struct MainMenuImportState {
    pub open: bool,
    pub buffer: String,
    pub error: Option<String>,
    #[cfg(target_arch = "wasm32")]
    pub pending_file: std::rc::Rc<std::cell::RefCell<Option<String>>>,
}

/// Aktionen, die aus dem Hauptmenü oder der „Neues Spiel“-Maske ausgelöst werden.
#[derive(Debug, Clone)]
pub enum MenuAction {
    OpenNewGameSetup,
    ContinueGame,
    ImportSave(String),
    Back,
    StartNewGame(GameConfig),
    ChangeLanguage(Language),
}

/// Zeichnet den vollflächigen Pixelart-Galaxie-Hintergrund mit Cover-Skalierung (M52).
fn draw_menu_galaxy_backdrop(ui: &egui::Ui, sprites: &SpriteAtlas, scrim_alpha: u8) {
    let rect = ui.max_rect();
    let painter = ui.painter_at(rect);
    if let Some(tex) = sprites.menu_galaxy_bg() {
        let tex_size = tex.size_vec2();
        let tex_aspect = tex_size.x / tex_size.y.max(1.0);
        let rect_aspect = rect.width() / rect.height().max(1.0);
        let uv = if rect_aspect > tex_aspect {
            let visible_h = tex_aspect / rect_aspect;
            let margin = (1.0 - visible_h) * 0.5;
            egui::Rect::from_min_max(egui::Pos2::new(0.0, margin), egui::Pos2::new(1.0, 1.0 - margin))
        } else {
            let visible_w = rect_aspect / tex_aspect;
            let margin = (1.0 - visible_w) * 0.5;
            egui::Rect::from_min_max(egui::Pos2::new(margin, 0.0), egui::Pos2::new(1.0 - margin, 1.0))
        };
        painter.image(tex.id(), rect, uv, Color32::WHITE);
    }
    if scrim_alpha > 0 {
        painter.rect_filled(
            rect,
            0.0,
            Color32::from_rgba_unmultiplied(6, 10, 20, scrim_alpha),
        );
    }
}

/// Zeichnet das Hauptmenü (`AppScreen::MainMenu`) mit Pixelart-Galaxie & Hero-Planet (M52)
/// sowie direktem Spielstand-Import (M126).
pub fn draw_main_menu(
    ctx: &egui::Context,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    has_active_game: bool,
    import_state: &mut MainMenuImportState,
) -> Option<MenuAction> {
    let mut action = None;
    let layout = UiLayout::from_ctx(ctx);
    let card_w = layout.card_width(420.0);

    #[cfg(target_arch = "wasm32")]
    if let Some(uploaded) = import_state.pending_file.borrow_mut().take() {
        import_state.buffer = uploaded.clone();
        import_state.error = None;
        return Some(MenuAction::ImportSave(uploaded));
    }
    let btn_w = (card_w - 48.0).clamp(180.0, 260.0);
    let btn_h = if layout.is_mobile {
        TOUCH_MIN_BUTTON_HEIGHT
    } else {
        38.0
    };
    let planet_px = if layout.is_mobile { 88.0 } else { 128.0 };

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(theme::BG_SPACE))
        .show(ctx, |ui| {
            draw_menu_galaxy_backdrop(ui, sprites, 65);

            ui.vertical_centered(|ui| {
                let card_est_h = if layout.is_mobile { 390.0 } else { 440.0 };
                let top_pad = ((ui.available_height() - card_est_h) * 0.42).max(16.0);
                ui.add_space(top_pad);

                egui::Frame::group(ui.style())
                    .fill(Color32::from_rgba_unmultiplied(12, 18, 32, 224))
                    .stroke(egui::Stroke::new(
                        1.2_f32,
                        Color32::from_rgba_unmultiplied(90, 210, 255, 115),
                    ))
                    .corner_radius(10.0)
                    .inner_margin(egui::Margin::same(if layout.is_mobile { 16 } else { 24 }))
                    .show(ui, |ui| {
                        ui.set_width(card_w);
                        ui.vertical_centered(|ui| {
                            // Pixelart-Planet direkt vor/über dem Titel „Orion 4X“ (M52)
                            if let Some(planet_tex) = sprites.menu_hero_planet() {
                                ui.add(egui::Image::new((
                                    planet_tex.id(),
                                    egui::Vec2::splat(planet_px),
                                )));
                                ui.add_space(6.0);
                            }

                            ui.label(
                                RichText::new(i18n.t("app.title"))
                                    .size(if layout.is_mobile { 28.0 } else { 36.0 })
                                    .strong()
                                    .color(theme::ACCENT_CYAN),
                            );
                            ui.add_space(4.0);
                            ui.colored_label(theme::TEXT_MUTED, i18n.t("menu.subtitle"));
                            ui.add_space(20.0);

                            if ui
                                .add_sized(
                                    [btn_w, btn_h],
                                    theme::primary_button(i18n.t("menu.new_game"), 16.0),
                                )
                                .clicked()
                            {
                                action = Some(MenuAction::OpenNewGameSetup);
                            }

                            if has_active_game {
                                ui.add_space(10.0);
                                if ui
                                    .add_sized(
                                        [btn_w, btn_h],
                                        theme::secondary_button(i18n.t("menu.continue"), 15.0),
                                    )
                                    .clicked()
                                {
                                    action = Some(MenuAction::ContinueGame);
                                }
                            }

                            ui.add_space(10.0);
                            if ui
                                .add_sized(
                                    [btn_w, btn_h],
                                    theme::secondary_button(i18n.t("menu.import_save"), 15.0),
                                )
                                .clicked()
                            {
                                import_state.open = true;
                                import_state.error = None;
                            }

                            ui.add_space(18.0);
                            ui.separator();
                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.label(i18n.t("app.lang.label"));
                                let current = i18n.language();
                                for lang in Language::ALL {
                                    if ui
                                        .selectable_label(current == lang, lang.label())
                                        .clicked()
                                        && current != lang
                                    {
                                        action = Some(MenuAction::ChangeLanguage(lang));
                                    }
                                }
                            });
                        });
                    });
            });
        });

    // Direkter Spielstand-Import-Dialog auf dem Startscreen (M126)
    if import_state.open {
        let mut win_open = true;
        let modal_w = layout.card_width(520.0);
        egui::Window::new(i18n.t("menu.import_title"))
            .id(egui::Id::new("orion_main_menu_import_modal"))
            .open(&mut win_open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .default_width(modal_w)
            .max_width(modal_w)
            .show(ctx, |ui| {
                ui.weak(i18n.t("menu.import_hint"));
                ui.add_space(8.0);

                #[cfg(target_arch = "wasm32")]
                {
                    if ui
                        .add_sized(
                            [ui.available_width(), btn_h],
                            theme::secondary_button(i18n.t("save.btn.import_file"), 14.0),
                        )
                        .clicked()
                    {
                        if let Err(err) = crate::views::save_load::trigger_browser_json_upload(
                            std::rc::Rc::clone(&import_state.pending_file),
                            ctx.clone(),
                        ) {
                            import_state.error = Some(err);
                        }
                    }
                    ui.add_space(8.0);
                }

                egui::ScrollArea::vertical()
                    .max_height(180.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut import_state.buffer)
                                .desired_width(f32::INFINITY)
                                .desired_rows(7)
                                .code_editor(),
                        );
                    });

                if let Some(err) = &import_state.error {
                    ui.add_space(6.0);
                    ui.colored_label(theme::ACCENT_RED, err);
                }

                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui
                        .add_sized(
                            [110.0, 34.0],
                            theme::secondary_button(i18n.t("setup.back"), 13.5),
                        )
                        .clicked()
                    {
                        import_state.open = false;
                        import_state.error = None;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let can_import = !import_state.buffer.trim().is_empty();
                        if ui
                            .add_enabled(
                                can_import,
                                theme::primary_button(i18n.t("menu.import_load_play"), 14.0),
                            )
                            .clicked()
                        {
                            action = Some(MenuAction::ImportSave(import_state.buffer.clone()));
                        }
                    });
                });
            });
        if !win_open {
            import_state.open = false;
            import_state.error = None;
        }
    }

    action
}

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
) {
    setup_section_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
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
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
            for shape in moo_core::GalaxyShape::all() {
                let key = format!("setup.shape.{}", shape.key());
                let selected = setup.galaxy_shape == shape;
                let border = if selected {
                    egui::Stroke::new(2.0_f32, Color32::from_rgb(105, 215, 255))
                } else {
                    egui::Stroke::new(1.0_f32, Color32::from_rgb(48, 66, 98))
                };
                let fill = if selected {
                    Color32::from_rgb(24, 44, 72)
                } else {
                    Color32::from_rgb(14, 21, 35)
                };
                let resp = egui::Frame::NONE
                    .fill(fill)
                    .stroke(border)
                    .corner_radius(6.0)
                    .inner_margin(egui::Margin::symmetric(6, 5))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            if let Some(tex) = sprites.galaxy_shape(shape) {
                                ui.add(egui::Image::new((tex.id(), egui::vec2(48.0, 48.0))));
                            }
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(i18n.t(&key))
                                    .small()
                                    .color(if selected {
                                        Color32::from_rgb(225, 245, 255)
                                    } else {
                                        Color32::from_rgb(175, 195, 220)
                                    }),
                            );
                        });
                    })
                    .response
                    .interact(egui::Sense::click());
                if resp.clicked() {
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
        // Endgame-Krise & Hyperraum
        ui.label(RichText::new(i18n.t("setup.crisis_strength")).strong());
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for cs in moo_core::CrisisStrength::ALL {
                let k = format!("setup.crisis.{}", cs.key());
                if ui
                    .selectable_label(setup.crisis_strength == cs, i18n.t(&k))
                    .clicked()
                {
                    setup.crisis_strength = cs;
                }
            }
        });
        ui.add_space(4.0);
        ui.checkbox(&mut setup.hyperlane_mode, i18n.t("setup.hyperlane_mode"));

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
    });
}

fn draw_empire_settings_card(
    ui: &mut egui::Ui,
    db: &GameDatabase,
    sprites: &SpriteAtlas,
    i18n: &I18n,
    setup: &mut NewGameSetupState,
) {
    setup_section_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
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
    });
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
                                    ui.columns(2, |cols| {
                                        draw_galaxy_settings_card(
                                            &mut cols[0],
                                            sprites,
                                            i18n,
                                            setup,
                                            ui_time,
                                        );
                                        draw_empire_settings_card(
                                            &mut cols[1],
                                            db,
                                            sprites,
                                            i18n,
                                            setup,
                                        );
                                    });
                                } else {
                                    draw_empire_settings_card(ui, db, sprites, i18n, setup);
                                    ui.add_space(10.0);
                                    draw_galaxy_settings_card(ui, sprites, i18n, setup, ui_time);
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
