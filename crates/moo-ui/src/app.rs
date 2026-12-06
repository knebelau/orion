use egui::Color32;
use moo_core::{
    GameCommand, GameEngine, SystemId, DEFAULT_SYSTEM_COUNT, MAX_SYSTEM_COUNT, MIN_SYSTEM_COUNT,
};

use crate::views::{
    starmap::{draw_starmap, StarmapCamera},
    system_panel::draw_system_panel,
};

const DEFAULT_SEED: u64 = 42;

/// Haupt-UI-Anwendung (`eframe`/`egui`). Enthält keine Spiellogik.
pub struct OrionApp {
    engine: GameEngine,
    camera: StarmapCamera,
    selected_system: Option<SystemId>,
    seed_input: String,
    system_count_input: usize,
    status_error: Option<String>,
}

impl OrionApp {
    /// Initialisiert die UI-Anwendung mit einer frischen `GameEngine`.
    #[must_use]
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let engine = GameEngine::new(DEFAULT_SEED);
        let selected_system = engine.state().galaxy.systems.first().map(|s| s.id);
        Self {
            engine,
            camera: StarmapCamera::default(),
            selected_system,
            seed_input: DEFAULT_SEED.to_string(),
            system_count_input: DEFAULT_SYSTEM_COUNT,
            status_error: None,
        }
    }

    fn request_new_galaxy(&mut self) {
        let parsed_seed = match self.seed_input.trim().parse::<u64>() {
            Ok(seed) => seed,
            Err(_) => {
                self.status_error =
                    Some("Seed muss eine positive Ganzzahl (u64) sein.".to_string());
                return;
            }
        };

        let cmd = GameCommand::NewGame {
            seed: parsed_seed,
            system_count: self.system_count_input,
        };

        match self.engine.execute(cmd) {
            Ok(_) => {
                self.status_error = None;
                self.camera.reset();
                self.selected_system = self.engine.state().galaxy.systems.first().map(|s| s.id);
            }
            Err(err) => {
                self.status_error = Some(err.to_string());
            }
        }
    }
}

impl eframe::App for OrionApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut generate_clicked = false;

        egui::TopBottomPanel::top("orion_top_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading("Orion 4X");
                ui.separator();
                ui.label(format!("Runde: {}", self.engine.state().turn));
                ui.separator();

                ui.label("Seed:");
                let seed_resp = ui.add(
                    egui::TextEdit::singleline(&mut self.seed_input).desired_width(80.0),
                );
                if seed_resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    generate_clicked = true;
                }

                ui.label("Systeme:");
                ui.add(
                    egui::DragValue::new(&mut self.system_count_input)
                        .range(MIN_SYSTEM_COUNT..=MAX_SYSTEM_COUNT),
                );

                if ui.button("Neue Galaxie").clicked() {
                    generate_clicked = true;
                }

                if ui.button("Zentrieren").clicked() {
                    self.camera.reset();
                }

                if let Some(err) = &self.status_error {
                    ui.separator();
                    ui.colored_label(Color32::from_rgb(255, 110, 110), err);
                }
            });
        });

        if generate_clicked {
            self.request_new_galaxy();
        }

        let state = self.engine.state();

        egui::SidePanel::right("system_detail_panel")
            .resizable(true)
            .default_width(270.0)
            .min_width(220.0)
            .show(ctx, |ui| {
                draw_system_panel(ui, &state.galaxy, self.selected_system);
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                draw_starmap(ui, &state.galaxy, &mut self.camera, &mut self.selected_system);
            });
    }
}
