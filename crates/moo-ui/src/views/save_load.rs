use egui::{Color32, RichText, ScrollArea};
use moo_core::{GameCommand, GameEngine};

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
    ui_state: &mut SaveLoadState,
    open: &mut bool,
) -> Option<GameCommand> {
    if !*open {
        return None;
    }

    let mut command = None;

    egui::Window::new("Speichern & Laden")
        .open(open)
        .default_width(520.0)
        .default_height(420.0)
        .resizable(true)
        .show(ctx, |ui| {
            ui.label(RichText::new("Browser-Speicher (localStorage)").strong());
            ui.horizontal(|ui| {
                #[cfg(target_arch = "wasm32")]
                {
                    if ui.button("Im Browser speichern").clicked() {
                        match engine.save_to_ron() {
                            Ok(ron) => match save_to_local_storage(&ron) {
                                Ok(()) => {
                                    ui_state.ron_buffer = ron;
                                    ui_state.message =
                                        Some(("Spielstand im Browser gespeichert.".to_string(), false));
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

                    if ui.button("Aus Browser laden").clicked() {
                        match load_from_local_storage() {
                            Ok(Some(ron)) => {
                                ui_state.ron_buffer = ron.clone();
                                ui_state.message =
                                    Some(("Spielstand aus Browser geladen.".to_string(), false));
                                command = Some(GameCommand::LoadGame {
                                    serialized_state: ron,
                                });
                            }
                            Ok(None) => {
                                ui_state.message =
                                    Some(("Kein gespeicherter Spielstand im Browser gefunden.".to_string(), true));
                            }
                            Err(err) => {
                                ui_state.message = Some((err, true));
                            }
                        }
                    }
                }

                #[cfg(not(target_arch = "wasm32"))]
                {
                    ui.weak("Browser-localStorage ist in der WebAssembly-Version aktiv. Nutze unten RON Copy/Paste.");
                }
            });

            ui.add_space(8.0);
            ui.separator();
            ui.label(RichText::new("RON Export / Import (Copy & Paste)").strong());

            ui.horizontal(|ui| {
                if ui.button("Spielstand exportieren").clicked() {
                    match engine.save_to_ron() {
                        Ok(ron) => {
                            ui_state.ron_buffer = ron;
                            ui_state.message =
                                Some(("Aktueller Spielstand als RON exportiert.".to_string(), false));
                        }
                        Err(err) => {
                            ui_state.message = Some((err.to_string(), true));
                        }
                    }
                }

                let can_import = !ui_state.ron_buffer.trim().is_empty();
                if ui
                    .add_enabled(can_import, egui::Button::new("Aus Textfeld laden"))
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
fn save_to_local_storage(data: &str) -> Result<(), String> {
    let window = web_sys::window().ok_or_else(|| "Kein Browser-Window verfügbar.".to_string())?;
    let storage = window
        .local_storage()
        .map_err(|_| "Zugriff auf localStorage fehlgeschlagen.".to_string())?
        .ok_or_else(|| "localStorage ist im Browser deaktiviert.".to_string())?;
    storage
        .set_item(LOCAL_STORAGE_KEY, data)
        .map_err(|_| "Speichern in localStorage fehlgeschlagen (Speicher voll?).".to_string())
}

#[cfg(target_arch = "wasm32")]
fn load_from_local_storage() -> Result<Option<String>, String> {
    let window = web_sys::window().ok_or_else(|| "Kein Browser-Window verfügbar.".to_string())?;
    let storage = window
        .local_storage()
        .map_err(|_| "Zugriff auf localStorage fehlgeschlagen.".to_string())?
        .ok_or_else(|| "localStorage ist im Browser deaktiviert.".to_string())?;
    storage
        .get_item(LOCAL_STORAGE_KEY)
        .map_err(|_| "Lesen aus localStorage fehlgeschlagen.".to_string())
}
