use moo_core::GameEngine;

const DEFAULT_SEED: u64 = 1;

/// Haupt-UI-Anwendung (`eframe`/`egui`). Enthält keine Spiellogik.
pub struct OrionApp {
    engine: GameEngine,
}

impl OrionApp {
    /// Initialisiert die UI-Anwendung mit einer frischen `GameEngine`.
    #[must_use]
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            engine: GameEngine::new(DEFAULT_SEED),
        }
    }
}

impl eframe::App for OrionApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let state = self.engine.state();

        egui::TopBottomPanel::top("orion_top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Orion 4X");
                ui.separator();
                ui.label(format!("Runde: {}", state.turn));
                ui.separator();
                ui.label(format!("Seed: {}", state.seed));
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.centered_and_justified(|ui| {
                ui.label("Orion 4X – Bereit für die Galaxie-Generierung (M1)");
            });
        });
    }
}
