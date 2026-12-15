mod new_game;

pub(crate) use new_game::ethic_i18n_keys;
pub use new_game::draw_new_game_setup;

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
    /// Erlaubt „1 Runde zurück“ (Default: `true`; deaktiviert für Ironman, M138).
    pub allow_turn_undo: bool,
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
            allow_turn_undo: true,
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
            allow_turn_undo: self.allow_turn_undo,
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

