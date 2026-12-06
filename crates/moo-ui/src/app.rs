use egui::{Color32, RichText};
use moo_core::{
    CombatReportId, DataError, FleetId, GameCommand, GameEngine, GameEvent, SystemId,
    DEFAULT_SYSTEM_COUNT, MAX_SYSTEM_COUNT, MIN_SYSTEM_COUNT,
};

use crate::{
    sprites::SpriteAtlas,
    views::{
        combat_report::draw_combat_report_modal,
        events::{draw_event_modal, EventLog},
        factions::{draw_factions_window, draw_game_over_modal},
        save_load::{draw_save_load_window, SaveLoadState},
        ship_designer::{draw_ship_designer_window, ShipDesignerState},
        starmap::{draw_starmap, StarmapCamera},
        system_panel::draw_system_panel,
        tech::draw_tech_window,
    },
};

const DEFAULT_SEED: u64 = 42;

/// Haupt-UI-Anwendung (`eframe`/`egui`). Enthält keine Spiellogik.
pub struct OrionApp {
    engine: GameEngine,
    sprites: SpriteAtlas,
    camera: StarmapCamera,
    selected_system: Option<SystemId>,
    selected_fleet: Option<FleetId>,
    seed_input: String,
    system_count_input: usize,
    show_tech_window: bool,
    show_ship_designer: bool,
    show_factions: bool,
    show_save_load: bool,
    save_load_state: SaveLoadState,
    ship_designer: ShipDesignerState,
    active_combat_report: Option<CombatReportId>,
    show_event_log: bool,
    event_log: EventLog,
    status_notice: Option<String>,
    status_error: Option<String>,
}

impl OrionApp {
    /// Initialisiert die UI-Anwendung mit einer frischen `GameEngine`.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, DataError> {
        let engine = GameEngine::new(DEFAULT_SEED)?;
        let sprites = SpriteAtlas::load(&cc.egui_ctx);
        let selected_system = engine.state().galaxy.systems.first().map(|s| s.id);
        let mut event_log = EventLog::default();
        event_log.push(format!(
            "[R1] Spiel gestartet (Seed {DEFAULT_SEED}, {} Systeme).",
            engine.state().galaxy.systems.len()
        ));
        Ok(Self {
            engine,
            sprites,
            camera: StarmapCamera::default(),
            selected_system,
            selected_fleet: None,
            seed_input: DEFAULT_SEED.to_string(),
            system_count_input: DEFAULT_SYSTEM_COUNT,
            show_tech_window: false,
            show_ship_designer: false,
            show_factions: false,
            show_save_load: false,
            save_load_state: SaveLoadState::default(),
            ship_designer: ShipDesignerState::default(),
            active_combat_report: None,
            show_event_log: true,
            event_log,
            status_notice: None,
            status_error: None,
        })
    }

    fn execute_command(&mut self, cmd: GameCommand) {
        let is_new_game = matches!(cmd, GameCommand::NewGame { .. });
        let is_load_game = matches!(cmd, GameCommand::LoadGame { .. });
        match self.engine.execute(cmd) {
            Ok(events) => {
                self.status_error = None;
                self.status_notice = None;
                if is_new_game || is_load_game {
                    self.camera.reset();
                    self.selected_system =
                        self.engine.state().galaxy.systems.first().map(|s| s.id);
                    self.selected_fleet = None;
                    self.show_tech_window = false;
                    self.show_ship_designer = false;
                    self.active_combat_report = None;
                    self.seed_input = self.engine.state().seed.to_string();
                    self.system_count_input = self.engine.state().galaxy.systems.len();
                    if is_new_game {
                        self.event_log.clear();
                    }
                }
                self.event_log.record_events(&events, &self.engine);
                for event in events {
                    match event {
                        GameEvent::TechResearched { tech_id } => {
                            let tech_name = self
                                .engine
                                .db()
                                .tech(&tech_id)
                                .map_or_else(|| tech_id.as_str().to_string(), |t| t.name.clone());
                            self.status_notice =
                                Some(format!("Technologie erforscht: {tech_name}!"));
                        }
                        GameEvent::ShipDesignSaved { name, .. } => {
                            self.status_notice =
                                Some(format!("Schiffsdesign '{name}' gespeichert."));
                        }
                        GameEvent::GameLoaded { turn, .. } => {
                            self.status_notice =
                                Some(format!("Spielstand geladen (Runde {turn})."));
                        }
                        GameEvent::CombatResolved { report_id, .. } => {
                            self.active_combat_report = Some(report_id);
                        }
                        _ => {}
                    }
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
        let research = &self.engine.state().empire.research;
        let income = self.engine.empire_income();
        let active_tech_label = research
            .active_tech
            .as_ref()
            .and_then(|id| self.engine.db().tech(id))
            .map(|t| format!("{} ({}/{})", t.name, research.progress, t.cost));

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

                let tech_btn_text = match &active_tech_label {
                    Some(active) => format!("Forschung: {active} ({:+})", income.research_per_turn),
                    None => format!("Forschung: Keine ({:+})", income.research_per_turn),
                };
                if ui
                    .selectable_label(
                        self.show_tech_window,
                        RichText::new(tech_btn_text).color(Color32::from_rgb(110, 200, 255)),
                    )
                    .clicked()
                {
                    self.show_tech_window = !self.show_tech_window;
                }
                ui.separator();

                let has_blocking =
                    self.engine.has_blocking_events() || self.engine.state().game_result.is_some();
                let end_turn_resp = ui.add_enabled(
                    !has_blocking,
                    egui::Button::new(RichText::new("Runde beenden").strong()),
                );
                if has_blocking {
                    let reason = if self.engine.state().game_result.is_some() {
                        "Die Partie ist beendet."
                    } else {
                        "Offenes Pflicht-Event muss zuerst entschieden werden."
                    };
                    end_turn_resp.on_disabled_hover_text(reason);
                } else if end_turn_resp.clicked() {
                    end_turn_clicked = true;
                }

                ui.separator();
                if ui
                    .selectable_label(self.show_ship_designer, "Schiffsdesigner")
                    .clicked()
                {
                    self.show_ship_designer = !self.show_ship_designer;
                }
                if ui
                    .selectable_label(self.show_factions, "Diplomatie")
                    .clicked()
                {
                    self.show_factions = !self.show_factions;
                }
                if ui
                    .selectable_label(self.show_save_load, "Speichern/Laden")
                    .clicked()
                {
                    self.show_save_load = !self.show_save_load;
                }
                if ui
                    .selectable_label(self.show_event_log, "Log")
                    .clicked()
                {
                    self.show_event_log = !self.show_event_log;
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

                if let Some(notice) = &self.status_notice {
                    ui.separator();
                    ui.colored_label(Color32::from_rgb(120, 230, 145), notice);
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
                    &self.sprites,
                    self.selected_system,
                    &mut self.selected_fleet,
                );
            });

        if let Some(cmd) = panel_cmd {
            self.execute_command(cmd);
        }

        if self.show_event_log {
            self.event_log.draw_panel(ctx);
        }

        let mut map_cmd = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                map_cmd = draw_starmap(
                    ui,
                    &self.engine,
                    &self.sprites,
                    &mut self.camera,
                    &mut self.selected_system,
                    &mut self.selected_fleet,
                );
            });

        if let Some(cmd) = map_cmd {
            self.execute_command(cmd);
        }

        let tech_cmd = draw_tech_window(ctx, &self.engine, &mut self.show_tech_window);
        if let Some(cmd) = tech_cmd {
            self.execute_command(cmd);
        }

        let design_cmd = draw_ship_designer_window(
            ctx,
            &self.engine,
            &self.sprites,
            &mut self.ship_designer,
            &mut self.show_ship_designer,
        );
        if let Some(cmd) = design_cmd {
            self.execute_command(cmd);
        }

        if let Some(diplo_cmd) =
            draw_factions_window(ctx, &self.engine, &mut self.show_factions)
        {
            self.execute_command(diplo_cmd);
        }

        if let Some(load_cmd) = draw_save_load_window(
            ctx,
            &self.engine,
            &mut self.save_load_state,
            &mut self.show_save_load,
        ) {
            self.execute_command(load_cmd);
        }

        draw_combat_report_modal(ctx, &self.engine, &mut self.active_combat_report);

        if let Some(event_cmd) = draw_event_modal(ctx, &self.engine, &self.sprites) {
            self.execute_command(event_cmd);
        }

        if let Some(game_over_cmd) = draw_game_over_modal(ctx, &self.engine) {
            self.execute_command(game_over_cmd);
        }
    }
}
