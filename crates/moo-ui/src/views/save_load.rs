use egui::{Color32, RichText, ScrollArea};
use moo_core::{GameCommand, GameEngine};

use crate::{i18n::I18n, responsive::UiLayout};

#[cfg(target_arch = "wasm32")]
const LOCAL_STORAGE_KEY: &str = "orion_4x_save_v1";

/// UI-lokaler Zustand für das Speichern/Laden-Fenster.
#[derive(Debug, Default)]
pub struct SaveLoadState {
    pub ron_buffer: String,
    pub message: Option<(String, bool)>,
}

/// Zeichnet das Speichern/Laden-Fenster (Browser `localStorage` + RON Copy/Paste).
pub fn draw_save_load_window(
    ctx: &egui::Context,
    engine: &GameEngine,
    i18n: &I18n,
    ui_state: &mut SaveLoadState,
    open: &mut bool,
) -> Option<GameCommand> {
    if !*open {
        return None;
    }

    let mut command = None;
    let size = UiLayout::from_ctx(ctx).modal_size(520.0, 420.0);

    egui::Window::new(i18n.t("save.window_title"))
        .id(egui::Id::new("orion_save_load_window"))
        .open(open)
        .default_size(size)
        .max_size(size)
        .resizable(true)
        .show(ctx, |ui| {
            ui.label(RichText::new(i18n.t("save.browser_heading")).strong());
            ui.horizontal(|ui| {
                #[cfg(target_arch = "wasm32")]
                {
                    if ui.button(i18n.t("save.btn.browser_save")).clicked() {
                        match engine.save_to_ron() {
                            Ok(ron) => match save_to_local_storage(&ron, i18n) {
                                Ok(()) => {
                                    ui_state.ron_buffer = ron;
                                    ui_state.message =
                                        Some((i18n.t("save.msg.browser_saved").to_string(), false));
                                }
                                Err(err) => {
                                    ui_state.message = Some((err, true));
                                }
                            },
                            Err(err) => {
                                ui_state.message = Some((err.to_string(), true));
                            }
                        }
                    }

                    if ui.button(i18n.t("save.btn.browser_load")).clicked() {
                        match load_from_local_storage(i18n) {
                            Ok(Some(ron)) => {
                                ui_state.ron_buffer = ron.clone();
                                ui_state.message =
                                    Some((i18n.t("save.msg.browser_loaded").to_string(), false));
                                command = Some(GameCommand::LoadGame {
                                    serialized_state: ron,
                                });
                            }
                            Ok(None) => {
                                ui_state.message =
                                    Some((i18n.t("save.msg.browser_empty").to_string(), true));
                            }
                            Err(err) => {
                                ui_state.message = Some((err, true));
                            }
                        }
                    }
                }

                #[cfg(not(target_arch = "wasm32"))]
                {
                    ui.weak(i18n.t("save.msg.native_hint"));
                }
            });

            ui.add_space(8.0);
            ui.separator();
            ui.label(RichText::new(i18n.t("save.ron_heading")).strong());

            ui.horizontal(|ui| {
                if ui.button(i18n.t("save.btn.export")).clicked() {
                    match engine.save_to_ron() {
                        Ok(ron) => {
                            ui_state.ron_buffer = ron;
                            ui_state.message =
                                Some((i18n.t("save.msg.exported").to_string(), false));
                        }
                        Err(err) => {
                            ui_state.message = Some((err.to_string(), true));
                        }
                    }
                }

                let can_import = !ui_state.ron_buffer.trim().is_empty();
                if ui
                    .add_enabled(can_import, egui::Button::new(i18n.t("save.btn.import")))
                    .clicked()
                {
                    command = Some(GameCommand::LoadGame {
                        serialized_state: ui_state.ron_buffer.clone(),
                    });
                    ui_state.message = None;
                }
            });

            if let Some((msg, is_error)) = &ui_state.message {
                let color = if *is_error {
                    Color32::from_rgb(255, 115, 115)
                } else {
                    Color32::from_rgb(120, 230, 145)
                };
                ui.colored_label(color, msg);
            }

            ui.add_space(6.0);
            ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut ui_state.ron_buffer)
                        .code_editor()
                        .desired_rows(12)
                        .desired_width(f32::INFINITY),
                );
            });
        });

    command
}

#[cfg(target_arch = "wasm32")]
fn save_to_local_storage(data: &str, i18n: &I18n) -> Result<(), String> {
    let window = web_sys::window().ok_or_else(|| i18n.t("save.err.no_window").to_string())?;
    let storage = window
        .local_storage()
        .map_err(|_| i18n.t("save.err.storage_access").to_string())?
        .ok_or_else(|| i18n.t("save.err.storage_disabled").to_string())?;
    storage
        .set_item(LOCAL_STORAGE_KEY, data)
        .map_err(|_| i18n.t("save.err.storage_write").to_string())
}

#[cfg(target_arch = "wasm32")]
fn load_from_local_storage(i18n: &I18n) -> Result<Option<String>, String> {
    let window = web_sys::window().ok_or_else(|| i18n.t("save.err.no_window").to_string())?;
    let storage = window
        .local_storage()
        .map_err(|_| i18n.t("save.err.storage_access").to_string())?
        .ok_or_else(|| i18n.t("save.err.storage_disabled").to_string())?;
    storage
        .get_item(LOCAL_STORAGE_KEY)
        .map_err(|_| i18n.t("save.err.storage_read").to_string())
}
