use egui::{Color32, RichText};
use moo_core::{
    Difficulty, GalaxySize, GameConfig, DEFAULT_AI_COUNT, DEFAULT_GAME_SEED, MAX_AI_COUNT,
    MIN_AI_COUNT,
};

use crate::{
    i18n::{I18n, Language},
    responsive::{UiLayout, TOUCH_MIN_BUTTON_HEIGHT},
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
            seed_nonce: 1,
        }
    }
}

impl NewGameSetupState {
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

    fn build_config(&mut self, ui_time: f64, i18n: &I18n) -> Option<GameConfig> {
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

        Some(GameConfig {
            galaxy_size: self.galaxy_size,
            ai_count: self.ai_count.clamp(MIN_AI_COUNT, MAX_AI_COUNT),
            difficulty: self.difficulty,
            seed: Some(seed),
            custom_system_count: None,
        })
    }
}

/// Aktionen, die aus dem Hauptmenü oder der „Neues Spiel“-Maske ausgelöst werden.
#[derive(Debug, Clone)]
pub enum MenuAction {
    OpenNewGameSetup,
    ContinueGame,
    Back,
    StartNewGame(GameConfig),
    ChangeLanguage(Language),
}

/// Zeichnet das Hauptmenü (`AppScreen::MainMenu`).
pub fn draw_main_menu(
    ctx: &egui::Context,
    i18n: &I18n,
    has_active_game: bool,
) -> Option<MenuAction> {
    let mut action = None;
    let layout = UiLayout::from_ctx(ctx);
    let card_w = layout.card_width(360.0);
    let btn_w = (card_w - 48.0).clamp(180.0, 260.0);
    let btn_h = if layout.is_mobile {
        TOUCH_MIN_BUTTON_HEIGHT
    } else {
        38.0
    };

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(Color32::from_rgb(8, 11, 20)))
        .show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let top_pad = ((ui.available_height() - 320.0) * 0.4).max(16.0);
                ui.add_space(top_pad);

                egui::Frame::group(ui.style())
                    .fill(Color32::from_rgb(16, 22, 36))
                    .inner_margin(egui::Margin::same(if layout.is_mobile { 16 } else { 24 }))
                    .show(ui, |ui| {
                        ui.set_width(card_w);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new(i18n.t("app.title"))
                                    .size(if layout.is_mobile { 26.0 } else { 32.0 })
                                    .strong()
                                    .color(Color32::from_rgb(120, 215, 255)),
                            );
                            ui.add_space(4.0);
                            ui.weak(i18n.t("menu.subtitle"));
                            ui.add_space(20.0);

                            if ui
                                .add_sized(
                                    [btn_w, btn_h],
                                    egui::Button::new(
                                        RichText::new(i18n.t("menu.new_game")).size(16.0).strong(),
                                    ),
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
                                        egui::Button::new(
                                            RichText::new(i18n.t("menu.continue")).size(15.0),
                                        ),
                                    )
                                    .clicked()
                                {
                                    action = Some(MenuAction::ContinueGame);
                                }
                            }

                            ui.add_space(18.0);
                            ui.separator();
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label(i18n.t("app.lang.label"));
                                let current = i18n.language();
                                for lang in [Language::De, Language::En] {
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

    action
}

/// Zeichnet die „Neues Spiel“-Konfigurationsmaske (`AppScreen::NewGameSetup`).
pub fn draw_new_game_setup(
    ctx: &egui::Context,
    i18n: &I18n,
    setup: &mut NewGameSetupState,
) -> Option<MenuAction> {
    let mut action = None;
    let ui_time = ctx.input(|i| i.time);
    let layout = UiLayout::from_ctx(ctx);
    let card_w = layout.card_width(480.0);
    let action_btn_h = if layout.is_mobile {
        TOUCH_MIN_BUTTON_HEIGHT
    } else {
        36.0
    };

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(Color32::from_rgb(8, 11, 20)))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    let top_pad = if layout.is_mobile {
                        12.0
                    } else {
                        ((ui.available_height() - 480.0) * 0.35).max(20.0)
                    };
                    ui.add_space(top_pad);

                    egui::Frame::group(ui.style())
                        .fill(Color32::from_rgb(16, 22, 36))
                        .inner_margin(egui::Margin::same(if layout.is_mobile { 14 } else { 24 }))
                        .show(ui, |ui| {
                            ui.set_width(card_w);

                            ui.horizontal(|ui| {
                                ui.heading(
                                    RichText::new(i18n.t("setup.title"))
                                        .size(22.0)
                                        .color(Color32::from_rgb(120, 215, 255)),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let current = i18n.language();
                                        for lang in [Language::En, Language::De] {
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
                            ui.add_space(10.0);

                            // Galaxie-Größe
                            ui.label(RichText::new(i18n.t("setup.galaxy_size")).strong());
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                for size in GalaxySize::all() {
                                    let label = format!(
                                        "{} ({})",
                                        i18n.galaxy_size(size),
                                        size.system_count()
                                    );
                                    if ui
                                        .selectable_label(setup.galaxy_size == size, label)
                                        .clicked()
                                    {
                                        setup.galaxy_size = size;
                                    }
                                }
                            });

                            ui.add_space(12.0);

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

                            ui.add_space(12.0);

                            // Schwierigkeitsgrad
                            ui.label(RichText::new(i18n.t("setup.difficulty")).strong());
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                for diff in Difficulty::all() {
                                    if ui
                                        .selectable_label(
                                            setup.difficulty == diff,
                                            i18n.difficulty(diff),
                                        )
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

                            ui.add_space(12.0);

                            // Seed-Auswahl
                            ui.label(RichText::new(i18n.t("setup.seed")).strong());
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut setup.random_seed, i18n.t("setup.seed_random"));
                                if !setup.random_seed {
                                    ui.add(
                                        egui::TextEdit::singleline(&mut setup.seed_input)
                                            .desired_width(140.0),
                                    );
                                    if ui.button(i18n.t("setup.seed_roll")).clicked() {
                                        let rolled = setup.generate_seed(ui_time);
                                        setup.seed_input = rolled.to_string();
                                        setup.seed_error = None;
                                    }
                                }
                            });

                            if let Some(err) = &setup.seed_error {
                                ui.add_space(4.0);
                                ui.colored_label(Color32::from_rgb(255, 110, 110), err);
                            }

                            ui.add_space(18.0);
                            ui.separator();
                            ui.add_space(10.0);

                            ui.horizontal_wrapped(|ui| {
                                let back_w = if layout.is_mobile { 110.0 } else { 120.0 };
                                let start_w = if layout.is_mobile { 160.0 } else { 180.0 };
                                if ui
                                    .add_sized([back_w, action_btn_h], egui::Button::new(i18n.t("setup.back")))
                                    .clicked()
                                {
                                    action = Some(MenuAction::Back);
                                }

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .add_sized(
                                                [start_w, action_btn_h],
                                                egui::Button::new(
                                                    RichText::new(i18n.t("setup.start"))
                                                        .size(15.0)
                                                        .strong()
                                                        .color(Color32::from_rgb(120, 235, 155)),
                                                ),
                                            )
                                            .clicked()
                                        {
                                            if let Some(config) = setup.build_config(ui_time, i18n)
                                            {
                                                action = Some(MenuAction::StartNewGame(config));
                                            }
                                        }
                                    },
                                );
                            });
                        });
                });
            });
        });

    action
}
