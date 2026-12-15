mod app;
mod audio;
mod i18n;
mod nebula;
mod responsive;
mod sprites;
mod theme;
mod views;

use app::OrionApp;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Orion 4X")
            .with_inner_size([1280.0, 720.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Orion 4X",
        native_options,
        Box::new(|cc| Ok(Box::new(OrionApp::new(cc)?))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::{JsCast, JsValue};

    let web_options = eframe::WebOptions::default();

    wasm_bindgen_futures::spawn_local(async {
        let Some(window) = web_sys::window() else {
            web_sys::console::error_1(&JsValue::from_str("Kein Browser-Window gefunden."));
            return;
        };

        let Some(document) = window.document() else {
            web_sys::console::error_1(&JsValue::from_str("Kein DOM-Document gefunden."));
            return;
        };

        let Some(element) = document.get_element_by_id("orion_canvas") else {
            web_sys::console::error_1(&JsValue::from_str(
                "Canvas-Element #orion_canvas nicht gefunden.",
            ));
            return;
        };

        let Ok(canvas) = element.dyn_into::<web_sys::HtmlCanvasElement>() else {
            web_sys::console::error_1(&JsValue::from_str(
                "#orion_canvas ist kein HTMLCanvasElement.",
            ));
            return;
        };

        match eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(|cc| Ok(Box::new(OrionApp::new(cc)?))),
            )
            .await
        {
            Ok(()) => {
                // Sci-Fi WASM-Ladescreen sauber ausblenden (M139).
                if let Some(loader) = document.get_element_by_id("orion_loader") {
                    loader.set_class_name("hidden");
                }
            }
            Err(err) => {
                web_sys::console::error_1(&JsValue::from_str(&format!(
                    "Start von eframe fehlgeschlagen: {err:?}"
                )));
            }
        }
    });
}
