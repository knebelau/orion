use std::{cell::RefCell, rc::Rc};

use egui::{Color32, RichText, ScrollArea};
use moo_core::{GameCommand, GameEngine};

use crate::{i18n::I18n, responsive::UiLayout};

#[cfg(target_arch = "wasm32")]
const LOCAL_STORAGE_KEY: &str = "orion_4x_save_v1";

/// UI-lokaler Zustand für das Speichern/Laden-Fenster (inkl. asynchronem JSON-Datei-Import).
#[derive(Debug, Default)]
pub struct SaveLoadState {
    pub ron_buffer: String,
    pub message: Option<(String, bool)>,
    pub pending_imported_json: Rc<RefCell<Option<String>>>,
}

/// Zeichnet das Speichern/Laden-Fenster (Browser `localStorage`, JSON-Datei Export/Import & Copy/Paste).
pub fn draw_save_load_window(
    ctx: &egui::Context,
    engine: &GameEngine,
    i18n: &I18n,
    ui_state: &mut SaveLoadState,
    open: &mut bool,
) -> Option<GameCommand> {
    // Asynchron über Browser-Dateidialog eingelesenes JSON sofort als LoadGame-Command ausliefern.
    if let Some(imported) = ui_state.pending_imported_json.borrow_mut().take() {
        ui_state.ron_buffer = imported.clone();
        ui_state.message = Some((i18n.t("save.msg.file_imported").to_string(), false));
        return Some(GameCommand::LoadGame {
            serialized_state: imported,
        });
    }

    if !*open {
        return None;
    }

    let mut command = None;
    let size = UiLayout::from_ctx(ctx).modal_size(540.0, 460.0);

    egui::Window::new(i18n.t("save.window_title"))
        .id(egui::Id::new("orion_save_load_window"))
        .open(open)
        .default_size(size)
        .max_size(size)
        .resizable(true)
        .show(ctx, |ui| {
            // 1. JSON-Datei Export & Import (M24)
            ui.label(RichText::new(i18n.t("save.file_heading")).strong());
            ui.horizontal_wrapped(|ui| {
                if ui.button(i18n.t("save.btn.export_file")).clicked() {
                    match engine.save_to_json() {
                        Ok(json) => {
                            let filename =
                                format!("orion4x-save-turn-{}.json", engine.state().turn);
                            ui_state.ron_buffer = json.clone();
                            #[cfg(target_arch = "wasm32")]
                            match trigger_browser_json_download(&filename, &json) {
                                Ok(()) => {
                                    ui_state.message = Some((
                                        i18n.tf("save.msg.file_exported", &[("file", &filename)]),
                                        false,
                                    ));
                                }
                                Err(err) => {
                                    ui_state.message = Some((err, true));
                                }
                            }
                            #[cfg(not(target_arch = "wasm32"))]
                            {
                                ui_state.message = Some((
                                    i18n.tf("save.msg.file_exported", &[("file", &filename)]),
                                    false,
                                ));
                            }
                        }
                        Err(err) => {
                            ui_state.message = Some((err.to_string(), true));
                        }
                    }
                }

                #[cfg(target_arch = "wasm32")]
                if ui.button(i18n.t("save.btn.import_file")).clicked() {
                    if let Err(err) = trigger_browser_json_upload(
                        Rc::clone(&ui_state.pending_imported_json),
                        ctx.clone(),
                    ) {
                        ui_state.message = Some((err, true));
                    }
                }
            });

            ui.add_space(8.0);
            ui.separator();

            // 2. Browser localStorage
            ui.label(RichText::new(i18n.t("save.browser_heading")).strong());
            ui.horizontal(|ui| {
                #[cfg(target_arch = "wasm32")]
                {
                    if ui.button(i18n.t("save.btn.browser_save")).clicked() {
                        match engine.save_to_json() {
                            Ok(json) => match save_to_local_storage(&json, i18n) {
                                Ok(()) => {
                                    ui_state.ron_buffer = json;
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
                            Ok(Some(saved)) => {
                                ui_state.ron_buffer = saved.clone();
                                ui_state.message =
                                    Some((i18n.t("save.msg.browser_loaded").to_string(), false));
                                command = Some(GameCommand::LoadGame {
                                    serialized_state: saved,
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

            // 3. Copy/Paste-Export (JSON oder RON)
            ui.label(RichText::new(i18n.t("save.ron_heading")).strong());
            ui.horizontal(|ui| {
                if ui.button(i18n.t("save.btn.export")).clicked() {
                    match engine.save_to_json() {
                        Ok(json) => {
                            ui_state.ron_buffer = json;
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
                    Color32::from_rgb(115, 225, 150)
                };
                ui.colored_label(color, msg);
            }

            ui.add_space(6.0);
            ScrollArea::vertical().max_height(210.0).show(ui, |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut ui_state.ron_buffer)
                        .code_editor()
                        .desired_width(f32::INFINITY)
                        .desired_rows(11),
                );
            });
        });

    command
}

#[cfg(target_arch = "wasm32")]
fn trigger_browser_json_download(filename: &str, json: &str) -> Result<(), String> {
    use wasm_bindgen::JsCast;

    let window = web_sys::window().ok_or_else(|| "No browser window".to_string())?;
    let document = window
        .document()
        .ok_or_else(|| "No browser document".to_string())?;

    let parts = js_sys::Array::new();
    parts.push(&wasm_bindgen::JsValue::from_str(json));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type("application/json");
    let blob = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts)
        .map_err(|_| "Blob creation failed".to_string())?;
    let url = web_sys::Url::create_object_url_with_blob(&blob)
        .map_err(|_| "Object URL creation failed".to_string())?;

    let element = document
        .create_element("a")
        .map_err(|_| "Anchor creation failed".to_string())?;
    let anchor: web_sys::HtmlAnchorElement = element
        .dyn_into()
        .map_err(|_| "Anchor cast failed".to_string())?;
    anchor.set_href(&url);
    anchor.set_download(filename);
    anchor.click();
    let _ = web_sys::Url::revoke_object_url(&url);
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn trigger_browser_json_upload(
    slot: Rc<RefCell<Option<String>>>,
    ctx: egui::Context,
) -> Result<(), String> {
    use wasm_bindgen::{closure::Closure, JsCast};

    let window = web_sys::window().ok_or_else(|| "No browser window".to_string())?;
    let document = window
        .document()
        .ok_or_else(|| "No browser document".to_string())?;
    let element = document
        .create_element("input")
        .map_err(|_| "Input creation failed".to_string())?;
    let input: web_sys::HtmlInputElement = element
        .dyn_into()
        .map_err(|_| "Input cast failed".to_string())?;
    input.set_type("file");
    input.set_accept(".json,application/json");

    let input_clone = input.clone();
    let onchange = Closure::<dyn FnMut(web_sys::Event)>::new(move |_ev: web_sys::Event| {
        if let Some(files) = input_clone.files() {
            if let Some(file) = files.get(0) {
                if let Ok(reader) = web_sys::FileReader::new() {
                    let reader_clone = reader.clone();
                    let slot_inner = Rc::clone(&slot);
                    let ctx_inner = ctx.clone();
                    let onload =
                        Closure::<dyn FnMut(web_sys::Event)>::new(move |_e: web_sys::Event| {
                            if let Ok(res) = reader_clone.result() {
                                if let Some(text) = res.as_string() {
                                    *slot_inner.borrow_mut() = Some(text);
                                    ctx_inner.request_repaint();
                                }
                            }
                        });
                    reader.set_onload(Some(onload.as_ref().unchecked_ref()));
                    onload.forget();
                    let _ = reader.read_as_text(&file);
                }
            }
        }
    });
    input.set_onchange(Some(onchange.as_ref().unchecked_ref()));
    onchange.forget();
    input.click();
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn save_to_local_storage(data: &str, i18n: &I18n) -> Result<(), String> {
    let window = web_sys::window().ok_or_else(|| i18n.t("save.err.no_window").to_string())?;
    let storage = window
        .local_storage()
        .map_err(|_| i18n.t("save.err.storage_unavailable").to_string())?
        .ok_or_else(|| i18n.t("save.err.storage_missing").to_string())?;
    storage
        .set_item(LOCAL_STORAGE_KEY, data)
        .map_err(|_| i18n.t("save.err.write_failed").to_string())
}

#[cfg(target_arch = "wasm32")]
fn load_from_local_storage(i18n: &I18n) -> Result<Option<String>, String> {
    let window = web_sys::window().ok_or_else(|| i18n.t("save.err.no_window").to_string())?;
    let storage = window
        .local_storage()
        .map_err(|_| i18n.t("save.err.storage_unavailable").to_string())?
        .ok_or_else(|| i18n.t("save.err.storage_missing").to_string())?;
    storage
        .get_item(LOCAL_STORAGE_KEY)
        .map_err(|_| i18n.t("save.err.read_failed").to_string())
}
