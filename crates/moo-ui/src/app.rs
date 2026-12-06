use egui::{Color32, RichText};
use moo_core::{
    DataError, FleetId, GameCommand, GameEngine, SystemId, DEFAULT_SYSTEM_COUNT, MAX_SYSTEM_COUNT,
    MIN_SYSTEM_COUNT,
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
    selected_fleet: Option<FleetId>,
    seed_input: String,
    system_count_input: usize,
    status_error: Option<String>,
}

impl OrionApp {
    /// Initialisiert die UI-Anwendung mit einer frischen `GameEngine`.
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Result<Self, DataError> {
        let engine = GameEngine::new(DEFAULT_SEED)?;
        let selected_system = engine.state().galaxy.systems.first().map(|s| s.id);
        Ok(Self {
            engine,
            camera: StarmapCamera::default(),
            selected_system,
            selected_fleet: None,
            seed_input: DEFAULT_SEED.to_string(),
            system_count_input: DEFAULT_SYSTEM_COUNT,
            status_error: None,
        })
    }

    fn execute_command(&mut self, cmd: GameCommand) {
        let is_new_game = matches!(cmd, GameCommand::NewGame { .. });
        match self.engine.execute(cmd) {
            Ok(_) => {
                self.status_error = None;
                if is_new_game {
                    self.camera.reset();
                    self.selected_system =
                        self.engine.state().galaxy.systems.first().map(|s| s.id);
                    self.selected_fleet = None;
                }
                // Selektierte Flotte bereinigen, falls sie nicht mehr existiert oder im Transit ist.
                if let Some(fleet_id) = self.selected_fleet {
                    let still_orbiting = self
                        .engine
                        .state()
                        .fleet(fleet_id)
                        .and_then(|f| f.orbiting_system())
                        .is_some();
                    if !still_orbiting {
                        self.selected_fleet = None;
                    }
                }
            }
            Err(err) => {
                self.status_error = Some(err.to_string());
            }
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

        self.execute_command(GameCommand::NewGame {
            seed: parsed_seed,
            system_count: self.system_count_input,
        });
    }
}

impl eframe::App for OrionApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut generate_clicked = false;
        let mut end_turn_clicked = false;

        let turn = self.engine.state().turn;
        let credits = self.engine.state().empire.credits;
        let research = self.engine.state().empire.research_points;
        let income = self.engine.empire_income();

        egui::TopBottomPanel::top("orion_top_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.heading("Orion 4X");
                ui.separator();

                ui.label(RichText::new(format!("Runde: {turn}")).strong());
                ui.separator();

                ui.colored_label(
                    Color32::from_rgb(255, 215, 95),
                    format!("Credits: {credits} ({:+})", income.credits_per_turn),
                );
                ui.separator();

                ui.colored_label(
                    Color32::from_rgb(110, 200, 255),
                    format!("Forschung: {research} ({:+})", income.research_per_turn),
                );
                ui.separator();

                if ui
                    .button(RichText::new("Runde beenden").strong())
                    .clicked()
                {
                    end_turn_clicked = true;
                }

                ui.separator();
                ui.label("Seed:");
                let seed_resp = ui.add(
                    egui::TextEdit::singleline(&mut self.seed_input).desired_width(72.0),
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

        if end_turn_clicked {
            self.execute_command(GameCommand::EndTurn);
        }
        if generate_clicked {
            self.request_new_galaxy();
        }

        let mut panel_cmd = None;
        egui::SidePanel::right("system_detail_panel")
            .resizable(true)
            .default_width(320.0)
            .min_width(260.0)
            .show(ctx, |ui| {
                panel_cmd = draw_system_panel(
                    ui,
                    &self.engine,
                    self.selected_system,
                    &mut self.selected_fleet,
                );
            });

        if let Some(cmd) = panel_cmd {
            self.execute_command(cmd);
        }

        let mut map_cmd = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                map_cmd = draw_starmap(
                    ui,
                    &self.engine,
                    &mut self.camera,
                    &mut self.selected_system,
                    &mut self.selected_fleet,
                );
            });

        if let Some(cmd) = map_cmd {
            self.execute_command(cmd);
        }
    }
}
