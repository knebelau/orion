use std::{cell::RefCell, rc::Rc};

use egui::{Color32, RichText, ScrollArea};
use moo_core::{GameCommand, GameEngine};

use crate::{i18n::I18n, responsive::UiLayout};

#[cfg(target_arch = "wasm32")]
const LOCAL_STORAGE_KEY: &str = "orion_4x_save_v1";

/// Anzahl benannter Speicher-Slots im Spielstand-Manager (M96).
pub const SAVE_SLOT_COUNT: usize = 5;

/// Metadaten + Inhalt eines Speicher-Slots (M96/M138).
#[derive(Debug, Clone, Default)]
pub struct SaveSlotEntry {
    pub label: String,
    pub turn: u32,
    pub faction: String,
    pub system_count: usize,
    pub saved_at: String,
    pub payload: Option<String>,
}

/// UI-lokaler Zustand für das Speichern/Laden-Fenster (inkl. Multi-Slots, Autosave & JSON-Datei-Import, M96).
#[derive(Debug)]
pub struct SaveLoadState {
    pub ron_buffer: String,
    pub message: Option<(String, bool)>,
    pub pending_imported_json: Rc<RefCell<Option<String>>>,
    pub slots: Vec<SaveSlotEntry>,
    /// Autosave-Intervall in Runden (0 = Aus, 1 = jede Runde, 5 = alle 5 Runden, 10 = alle 10 Runden).
    pub autosave_interval: u32,
}

impl Default for SaveLoadState {
    fn default() -> Self {
        let slots = (1..=SAVE_SLOT_COUNT)
            .map(|i| {
                let payload = load_slot_from_browser(i);
                let meta = payload
                    .as_deref()
                    .and_then(moo_core::peek_save_metadata);
                let (saved_label, saved_at) = load_slot_meta_from_browser(i);
                SaveSlotEntry {
                    label: saved_label.unwrap_or_else(|| format!("Slot {i}")),
                    turn: meta.as_ref().map_or(0, |m| m.turn),
                    faction: meta.as_ref().map_or_else(String::new, |m| m.faction_name.clone()),
                    system_count: meta.as_ref().map_or(0, |m| m.system_count),
                    saved_at: saved_at.unwrap_or_default(),
                    payload,
                }
            })
            .collect();
        Self {
            ron_buffer: String::new(),
            message: None,
            pending_imported_json: Rc::new(RefCell::new(None)),
            slots,
            autosave_interval: 1,
        }
    }
}

impl SaveLoadState {
    /// Prüft, ob in dieser Runde ein automatisches Speichern fällig ist (M96).
    #[must_use]
    pub const fn should_autosave(&self, turn: u32) -> bool {
        self.autosave_interval > 0 && turn.is_multiple_of(self.autosave_interval)
    }

    /// Speichert einen Spielstand in Slot `slot_idx` (0-basiert) inkl. Metadaten & Browser-`localStorage` (M96/M138).
    pub fn save_to_slot(&mut self, slot_idx: usize, turn: u32, json: String) {
        if let Some(slot) = self.slots.get_mut(slot_idx) {
            let meta = moo_core::peek_save_metadata(&json);
            slot.turn = meta.as_ref().map_or(turn, |m| m.turn);
            slot.faction = meta
                .as_ref()
                .map_or_else(String::new, |m| m.faction_name.clone());
            slot.system_count = meta.as_ref().map_or(0, |m| m.system_count);
            slot.saved_at = current_timestamp_label();
            slot.payload = Some(json.clone());
            persist_slot_to_browser(slot_idx + 1, &json);
            persist_slot_meta_to_browser(slot_idx + 1, &slot.label, &slot.saved_at);
        }
    }

    /// Löscht einen Speicher-Slot (M96/M138).
    pub fn delete_slot(&mut self, slot_idx: usize) {
        if let Some(slot) = self.slots.get_mut(slot_idx) {
            slot.turn = 0;
            slot.faction.clear();
            slot.system_count = 0;
            slot.saved_at.clear();
            slot.payload = None;
            delete_slot_from_browser(slot_idx + 1);
        }
    }
}

fn current_timestamp_label() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        let d = js_sys::Date::new_0();
        let y = d.get_full_year();
        let mo = d.get_month() + 1;
        let day = d.get_date();
        let h = d.get_hours();
        let m = d.get_minutes();
        return format!("{y:04}-{mo:02}-{day:02} {h:02}:{m:02}");
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        String::new()
    }
}

fn load_slot_meta_from_browser(slot_num: usize) -> (Option<String>, Option<String>) {
    #[cfg(target_arch = "wasm32")]
    {
        let key = format!("orion_4x_slot_{slot_num}_meta_v1");
        if let Some(win) = web_sys::window() {
            if let Ok(Some(ls)) = win.local_storage() {
                if let Ok(Some(raw)) = ls.get_item(&key) {
                    let mut parts = raw.splitn(2, '\n');
                    let label = parts
                        .next()
                        .filter(|s| !s.trim().is_empty())
                        .map(str::to_string);
                    let ts = parts
                        .next()
                        .filter(|s| !s.trim().is_empty())
                        .map(str::to_string);
                    return (label, ts);
                }
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = slot_num;
    (None, None)
}

fn persist_slot_meta_to_browser(slot_num: usize, label: &str, saved_at: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        let key = format!("orion_4x_slot_{slot_num}_meta_v1");
        let val = format!("{}\n{}", label.replace('\n', " "), saved_at);
        if let Some(win) = web_sys::window() {
            if let Ok(Some(ls)) = win.local_storage() {
                let _ = ls.set_item(&key, &val);
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (slot_num, label, saved_at);
}

fn load_slot_from_browser(slot_num: usize) -> Option<String> {
    #[cfg(target_arch = "wasm32")]
    {
        let key = format!("orion_4x_slot_{slot_num}_v1");
        if let Some(win) = web_sys::window() {
            if let Ok(Some(ls)) = win.local_storage() {
                if let Ok(Some(raw)) = ls.get_item(&key) {
                    return Some(raw);
                }
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = slot_num;
    None
}

fn persist_slot_to_browser(slot_num: usize, json: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        let key = format!("orion_4x_slot_{slot_num}_v1");
        if let Some(win) = web_sys::window() {
            if let Ok(Some(ls)) = win.local_storage() {
                let _ = ls.set_item(&key, json);
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (slot_num, json);
}

fn delete_slot_from_browser(slot_num: usize) {
    #[cfg(target_arch = "wasm32")]
    {
        let key = format!("orion_4x_slot_{slot_num}_v1");
        if let Some(win) = web_sys::window() {
            if let Ok(Some(ls)) = win.local_storage() {
                let _ = ls.remove_item(&key);
                let _ = ls.remove_item(&format!("orion_4x_slot_{slot_num}_meta_v1"));
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = slot_num;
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
            // 0. Rolling Autosaves / „1 Runde zurück“ (M138)
            ui.label(RichText::new(i18n.t("save.undo.heading")).strong());
            ui.horizontal_wrapped(|ui| {
                let allow_undo = engine.state().allow_turn_undo;
                let can_undo = engine.can_undo_turn();
                let btn_label = if let Some(prev_turn) = engine.last_undo_turn() {
                    i18n.tf("save.undo.btn_turn", &[("turn", &prev_turn.to_string())])
                } else {
                    i18n.t("save.undo.btn").to_string()
                };
                let btn = ui.add_enabled(can_undo, egui::Button::new(btn_label));
                let hint = if !allow_undo {
                    i18n.t("save.undo.disabled_ironman").to_string()
                } else if !can_undo {
                    i18n.t("save.undo.none_available").to_string()
                } else {
                    i18n.tf(
                        "save.undo.available_count",
                        &[("count", &engine.undo_snapshots_available().to_string())],
                    )
                };
                if btn.on_hover_text(&hint).clicked() {
                    ui_state.message = Some((i18n.t("save.undo.restored").to_string(), false));
                    command = Some(GameCommand::UndoLastTurn);
                }
                ui.weak(hint);
            });

            ui.add_space(8.0);
            ui.separator();

            // 1. JSON-Datei Export & Import (M24/M138)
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

            // 2. Mehrere benannte Speicher-Slots & Autosave-Intervall (M96)
            ui.label(RichText::new(i18n.t("save.slots_heading")).strong());
            ui.horizontal_wrapped(|ui| {
                ui.weak(i18n.t("save.autosave_label"));
                for (iv, key) in [
                    (0_u32, "save.autosave.off"),
                    (1, "save.autosave.every1"),
                    (5, "save.autosave.every5"),
                    (10, "save.autosave.every10"),
                ] {
                    if ui
                        .selectable_label(ui_state.autosave_interval == iv, i18n.t(key))
                        .clicked()
                    {
                        ui_state.autosave_interval = iv;
                    }
                }
            });
            ui.add_space(4.0);
            let mut slot_save_idx = None;
            let mut slot_load_json = None;
            let mut slot_del_idx = None;
            for (idx, slot) in ui_state.slots.iter_mut().enumerate() {
                ui.horizontal_wrapped(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut slot.label).desired_width(96.0));
                    if slot.payload.is_some() {
                        let mut meta_parts = Vec::new();
                        if !slot.faction.is_empty() {
                            meta_parts.push(slot.faction.clone());
                        }
                        meta_parts.push(format!("R{}", slot.turn.max(1)));
                        if slot.system_count > 0 {
                            meta_parts.push(format!("{}*", slot.system_count));
                        }
                        if !slot.saved_at.is_empty() {
                            meta_parts.push(slot.saved_at.clone());
                        }
                        ui.small(meta_parts.join(" | "));
                    } else {
                        ui.weak("—");
                    }
                    if ui.small_button(i18n.t("save.slot.save")).clicked() {
                        slot_save_idx = Some(idx);
                    }
                    if ui
                        .add_enabled(slot.payload.is_some(), egui::Button::new(i18n.t("save.slot.load")).small())
                        .clicked()
                    {
                        slot_load_json = slot.payload.clone();
                    }
                    if ui
                        .add_enabled(slot.payload.is_some(), egui::Button::new("×").small())
                        .clicked()
                    {
                        slot_del_idx = Some(idx);
                    }
                });
            }
            if let Some(idx) = slot_save_idx {
                if let Ok(json) = engine.save_to_json() {
                    ui_state.save_to_slot(idx, engine.state().turn, json);
                    ui_state.message =
                        Some((i18n.t("save.msg.browser_saved").to_string(), false));
                }
            }
            if let Some(json) = slot_load_json {
                ui_state.ron_buffer = json.clone();
                ui_state.message = Some((i18n.t("save.msg.browser_loaded").to_string(), false));
                command = Some(GameCommand::LoadGame {
                    serialized_state: json,
                });
            }
            if let Some(idx) = slot_del_idx {
                ui_state.delete_slot(idx);
            }

            ui.add_space(8.0);
            ui.separator();

            // 3. Browser localStorage (Quick-Slot)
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
pub fn trigger_browser_json_download(filename: &str, json: &str) -> Result<(), String> {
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

#[cfg(not(target_arch = "wasm32"))]
pub fn trigger_browser_json_download(_filename: &str, _json: &str) -> Result<(), String> {
    Ok(())
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn trigger_browser_json_upload(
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

#[cfg(test)]
mod tests {
    use super::{SaveLoadState, SAVE_SLOT_COUNT};

    #[test]
    fn multi_slot_save_delete_and_autosave_interval_work() {
        let mut st = SaveLoadState::default();
        assert_eq!(st.slots.len(), SAVE_SLOT_COUNT);
        assert!(st.should_autosave(5));
        st.autosave_interval = 5;
        assert!(!st.should_autosave(4));
        assert!(st.should_autosave(5));
        st.autosave_interval = 0;
        assert!(!st.should_autosave(5));

        st.save_to_slot(2, 12, "{\"ok\":true}".to_string());
        assert_eq!(st.slots[2].turn, 12);
        assert_eq!(st.slots[2].payload.as_deref(), Some("{\"ok\":true}"));

        st.delete_slot(2);
        assert!(st.slots[2].payload.is_none());
        assert_eq!(st.slots[2].turn, 0);
    }
}
