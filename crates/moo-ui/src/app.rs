use egui::{Color32, RichText};
use moo_core::{
    ColonyId, CombatReportId, DataError, FleetId, GameCommand, GameEngine, GameEvent, GameState,
    PlanetId, SystemId, TurnLogTarget, TurnReminder, TurnReminderKind, MAX_TAX_RATE,
};

use crate::{
    audio::{AudioManager, SoundEffect},
    i18n::{
        load_persisted_language, save_language_to_browser_storage, I18n, Language,
        LANGUAGE_STORAGE_KEY,
    },
    responsive::UiLayout,
    sprites::SpriteAtlas,
    theme,
    views::{
        codex::{draw_codex_window, draw_tutorial_checklist, CodexState},
        combat_report::draw_combat_report_modal,
        empire_ledger::{draw_empire_ledger_window, EmpireLedgerState, LedgerAction},
        empire_screens::{draw_empire_screens_window, EmpireScreensState},
        event_ticker::{draw_event_ticker, EventTickerState},
        events::{draw_event_modal, EventLog},
        factions::{draw_factions_window, draw_game_over_modal},
        fleet_view::draw_fleet_view,
        leaders::{draw_council_modal, draw_leaders_window},
        market::draw_market_window,
        menu::{
            draw_main_menu, draw_new_game_setup, AppScreen, MainMenuImportState, MenuAction,
            NewGameSetupState,
        },
        planet_screen::{draw_planet_screen, open_planet_build_modal},
        save_load::{draw_save_load_window, trigger_browser_json_download, SaveLoadState},
        ship_designer::{draw_ship_designer_window, ShipDesignerState},
        starmap::{draw_starmap, StarmapCamera},
        system_panel::draw_system_panel,
        system_view::{draw_colonize_confirm_modal, draw_system_view},
        tactical_combat::{draw_tactical_combat_modal, TacticalUiState},
        tech::draw_tech_window,
        turn_report::{draw_turn_report_modal, TurnReportState, TurnReportTarget},
    },
};

const DEFAULT_SEED: u64 = 42;
const AUTO_SAVE_STORAGE_KEY: &str = "orion_4x_autosave_v1";

fn load_autosave_json(storage: Option<&dyn eframe::Storage>) -> Option<String> {
    if let Some(raw) = storage.and_then(|s| s.get_string(AUTO_SAVE_STORAGE_KEY)) {
        return Some(raw);
    }
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(win) = web_sys::window() {
            if let Ok(Some(ls)) = win.local_storage() {
                if let Ok(Some(raw)) = ls.get_item(AUTO_SAVE_STORAGE_KEY) {
                    return Some(raw);
                }
            }
        }
    }
    None
}

fn persist_autosave_to_browser(json: &str) {
    #[cfg(target_arch = "wasm32")]
    {
        if let Some(win) = web_sys::window() {
            if let Ok(Some(ls)) = win.local_storage() {
                let _ = ls.set_item(AUTO_SAVE_STORAGE_KEY, json);
            }
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = json;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MobileSheetTab {
    Hidden,
    System,
    Log,
}

/// Haupt-UI-Anwendung (`eframe`/`egui`). Enthält keine Spiellogik.
pub struct OrionApp {
    screen: AppScreen,
    previous_screen: AppScreen,
    has_started_game: bool,
    new_game_setup: NewGameSetupState,
    main_menu_import: MainMenuImportState,
    engine: GameEngine,
    sprites: SpriteAtlas,
    i18n: I18n,
    audio: AudioManager,
    camera: StarmapCamera,
    selected_system: Option<SystemId>,
    selected_fleet: Option<FleetId>,
    open_system_view: Option<SystemId>,
    pending_colonize: Option<(FleetId, PlanetId)>,
    open_colony: Option<ColonyId>,
    open_fleet_view: Option<FleetId>,
    show_tech_window: bool,
    show_empire_screens: bool,
    show_empire_ledger: bool,
    show_ship_designer: bool,
    show_leaders: bool,
    show_market: bool,
    show_factions: bool,
    show_save_load: bool,
    show_codex: bool,
    show_shortcuts_help: bool,
    show_settings: bool,
    display_settings: theme::DisplaySettings,
    turn_flash_time: f64,
    last_turn_seen: u32,
    last_end_turn_hotkey_time: f64,
    tutorial_dismissed: bool,
    codex_state: CodexState,
    show_mobile_menu: bool,
    mobile_sheet_tab: MobileSheetTab,
    empire_screens: EmpireScreensState,
    empire_ledger: EmpireLedgerState,
    save_load_state: SaveLoadState,
    ship_designer: ShipDesignerState,
    tactical_ui: TacticalUiState,
    active_combat_report: Option<CombatReportId>,
    show_event_log: bool,
    event_log: EventLog,
    event_ticker: EventTickerState,
    reminder_cursor: usize,
    turn_report: TurnReportState,
    status_notice: Option<String>,
    status_error: Option<String>,
    migration_toast: Option<String>,
    save_error_dialog: Option<(String, String)>,
}

impl OrionApp {
    /// Initialisiert die UI-Anwendung mit einer frischen `GameEngine`.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Result<Self, DataError> {
        theme::apply_dark_theme(&cc.egui_ctx);
        let mut engine = GameEngine::new(DEFAULT_SEED)?;
        let mut has_started_game = false;
        let mut migration_toast: Option<String> = None;
        let mut save_error_dialog: Option<(String, String)> = None;
        let initial_lang = load_persisted_language(cc.storage);
        let i18n = I18n::load_embedded(initial_lang);
        if let Some(raw_save) = load_autosave_json(cc.storage) {
            if raw_save.trim_start().starts_with('{') {
                match GameState::from_json_with_migration(&raw_save) {
                    Ok(migrated) => {
                        if migrated.was_migrated() {
                            migration_toast = Some(i18n.tf(
                                "save.migration.toast",
                                &[("version", &migrated.migrated_to_version.to_string())],
                            ));
                        }
                        if engine
                            .execute(GameCommand::LoadGame {
                                serialized_state: raw_save,
                            })
                            .is_ok()
                        {
                            has_started_game = true;
                        }
                    }
                    Err(err) => {
                        save_error_dialog = Some((err.to_string(), raw_save));
                    }
                }
            } else if engine
                .execute(GameCommand::LoadGame {
                    serialized_state: raw_save,
                })
                .is_ok()
            {
                has_started_game = true;
            }
        }
        if !has_started_game {
            let _ = engine.execute(GameCommand::SetTacticalCombatMode { enabled: true });
        }
        let sprites = SpriteAtlas::load(&cc.egui_ctx);
        let display_settings = theme::DisplaySettings::load(cc.storage);
        cc.egui_ctx.set_zoom_factor(display_settings.ui_scale);
        let last_turn_seen = engine.state().turn;
        let selected_system = engine.state().galaxy.systems.first().map(|s| s.id);
        let mut event_log = EventLog::default();
        event_log.push_game_started(engine.state().seed, engine.state().galaxy.systems.len());
        Ok(Self {
            screen: AppScreen::MainMenu,
            previous_screen: AppScreen::MainMenu,
            has_started_game,
            new_game_setup: NewGameSetupState::default(),
            main_menu_import: MainMenuImportState::default(),
            engine,
            sprites,
            i18n,
            audio: AudioManager::default(),
            camera: StarmapCamera::default(),
            selected_system,
            selected_fleet: None,
            open_system_view: None,
            pending_colonize: None,
            open_colony: None,
            open_fleet_view: None,
            show_tech_window: false,
            show_empire_screens: false,
            show_empire_ledger: false,
            show_ship_designer: false,
            show_leaders: false,
            show_market: false,
            show_factions: false,
            show_save_load: false,
            show_codex: false,
            show_shortcuts_help: false,
            show_settings: false,
            display_settings,
            turn_flash_time: -10.0,
            last_turn_seen,
            last_end_turn_hotkey_time: -10.0,
            tutorial_dismissed: false,
            codex_state: CodexState::default(),
            show_mobile_menu: false,
            mobile_sheet_tab: MobileSheetTab::Hidden,
            empire_screens: EmpireScreensState::default(),
            empire_ledger: EmpireLedgerState::default(),
            save_load_state: SaveLoadState::default(),
            ship_designer: ShipDesignerState::default(),
            tactical_ui: TacticalUiState::default(),
            active_combat_report: None,
            show_event_log: false,
            event_log,
            event_ticker: EventTickerState::default(),
            reminder_cursor: 0,
            turn_report: TurnReportState::default(),
            status_notice: None,
            status_error: None,
            migration_toast,
            save_error_dialog,
        })
    }

    /// Prüft, ob aktuell ein Modal, Overlay oder eine Unteransicht über der Galaxiekarte offen ist (M137).
    fn has_open_modal_or_subview(&self) -> bool {
        self.show_shortcuts_help
            || self.show_settings
            || self.pending_colonize.is_some()
            || self.active_combat_report.is_some()
            || self.turn_report.open
            || self.show_codex
            || self.show_event_log
            || self.show_save_load
            || self.show_ship_designer
            || self.show_leaders
            || self.show_market
            || self.show_factions
            || self.show_tech_window
            || self.show_empire_ledger
            || self.show_empire_screens
            || self.open_fleet_view.is_some()
            || self.open_colony.is_some()
            || self.open_system_view.is_some()
    }

    /// Schließt alle Haupt-Screen-Overlays (für Schnellwechsel `1`-`5`, M137).
    fn close_all_main_screens(&mut self) {
        self.show_shortcuts_help = false;
        self.show_settings = false;
        self.show_codex = false;
        self.show_event_log = false;
        self.show_save_load = false;
        self.show_ship_designer = false;
        self.show_leaders = false;
        self.show_market = false;
        self.show_factions = false;
        self.show_tech_window = false;
        self.show_empire_ledger = false;
        self.show_empire_screens = false;
        self.open_fleet_view = None;
        self.open_colony = None;
        self.open_system_view = None;
    }

    /// Schließt genau die oberste geöffnete Ebene (Build-Modal -> Planet -> System -> Galaxie) (M137).
    fn close_topmost_overlay(&mut self, ctx: &egui::Context) -> bool {
        if self.show_shortcuts_help {
            self.show_shortcuts_help = false;
            return true;
        }
        if self.show_settings {
            self.show_settings = false;
            return true;
        }
        if self.pending_colonize.is_some() {
            self.pending_colonize = None;
            return true;
        }
        if self.active_combat_report.is_some() {
            self.active_combat_report = None;
            return true;
        }
        if self.turn_report.open {
            self.turn_report.open = false;
            return true;
        }
        for flag in [
            &mut self.show_event_log,
            &mut self.show_codex,
            &mut self.show_save_load,
            &mut self.show_ship_designer,
            &mut self.show_leaders,
            &mut self.show_market,
            &mut self.show_factions,
            &mut self.show_tech_window,
            &mut self.show_empire_ledger,
            &mut self.show_empire_screens,
        ] {
            if *flag {
                *flag = false;
                return true;
            }
        }
        if self.open_fleet_view.is_some() {
            self.open_fleet_view = None;
            return true;
        }
        if self.open_colony.is_some() {
            if crate::views::planet_screen::close_planet_build_modal(ctx) {
                return true;
            }
            self.open_colony = None;
            return true;
        }
        if self.open_system_view.is_some() {
            self.open_system_view = None;
            return true;
        }
        if self.selected_fleet.is_some() {
            self.selected_fleet = None;
            return true;
        }
        if self.selected_system.is_some() {
            self.selected_system = None;
            return true;
        }
        false
    }

    fn execute_command(&mut self, cmd: GameCommand) {
        let is_new_game = matches!(
            cmd,
            GameCommand::NewGame { .. } | GameCommand::NewGameWithConfig { .. }
        );
        let is_load_game = matches!(cmd, GameCommand::LoadGame { .. });
        if let GameCommand::LoadGame {
            ref serialized_state,
        } = cmd
        {
            if serialized_state.trim_start().starts_with('{') {
                match GameState::from_json_with_migration(serialized_state) {
                    Ok(migrated) if migrated.was_migrated() => {
                        self.migration_toast = Some(self.i18n.tf(
                            "save.migration.toast",
                            &[("version", &migrated.migrated_to_version.to_string())],
                        ));
                    }
                    Err(err) => {
                        self.save_error_dialog =
                            Some((err.to_string(), serialized_state.clone()));
                    }
                    _ => {}
                }
            }
        }
        let is_end_turn = matches!(cmd, GameCommand::EndTurn);
        let is_tactical_fire = matches!(cmd, GameCommand::TacticalFire { .. });
        let is_torpedo = matches!(
            cmd,
            GameCommand::BombardColony { .. } | GameCommand::InvadeColony { .. }
        );
        match self.engine.execute(cmd) {
            Ok(events) => {
                if is_new_game
                    || is_load_game
                    || (is_end_turn
                        && self
                            .save_load_state
                            .should_autosave(self.engine.state().turn))
                {
                    if let Ok(json) = self.engine.save_to_json() {
                        persist_autosave_to_browser(&json);
                    }
                }
                if is_end_turn {
                    self.audio.play(SoundEffect::EndTurn);
                } else if is_torpedo {
                    self.audio.play(SoundEffect::Torpedo);
                } else if is_tactical_fire {
                    self.audio.play(SoundEffect::Laser);
                } else {
                    self.audio.play(SoundEffect::Click);
                }
                self.audio
                    .set_mood(AudioManager::mood_for_state(self.engine.state()));
                self.status_error = None;
                self.status_notice = None;
                if is_new_game {
                    let _ = self
                        .engine
                        .execute(GameCommand::SetTacticalCombatMode { enabled: true });
                }
                if is_new_game || is_load_game {
                    self.camera.reset();
                    self.selected_system =
                        self.engine.state().galaxy.systems.first().map(|s| s.id);
                    self.selected_fleet = None;
                    self.open_system_view = None;
                    self.pending_colonize = None;
                    self.open_colony = None;
                    self.open_fleet_view = None;
                    self.show_tech_window = false;
                    self.show_empire_screens = false;
                    self.show_empire_ledger = false;
                    self.show_ship_designer = false;
                    self.show_leaders = false;
                    self.show_market = false;
                    self.show_factions = false;
                    self.active_combat_report = None;
                    self.turn_report.open = false;
                    self.turn_report.entries.clear();
                    self.event_ticker.clear();
                    self.reminder_cursor = 0;
                    if is_new_game {
                        self.event_log.clear();
                    }
                }
                if is_end_turn {
                    self.turn_report
                        .populate_from_events(&events, &self.engine, &self.i18n);
                    self.event_ticker.populate(&events, &self.engine);
                    self.reminder_cursor = 0;
                }
                self.event_log.record_events(&events, &self.engine);
                for event in events {
                    match event {
                        GameEvent::TechResearched { tech_id } => {
                            self.audio.play(SoundEffect::Discovery);
                            let tech_name = self
                                .engine
                                .db()
                                .tech(&tech_id)
                                .map_or_else(|| tech_id.as_str().to_string(), |t| t.name.clone());
                            self.status_notice = Some(
                                self.i18n
                                    .tf("app.notice.tech_researched", &[("name", &tech_name)]),
                            );
                        }
                        GameEvent::ShipDesignSaved { name, .. } => {
                            self.status_notice = Some(
                                self.i18n
                                    .tf("app.notice.design_saved", &[("name", &name)]),
                            );
                        }
                        GameEvent::ShipRefitted {
                            new_design_id,
                            cost,
                            ..
                        } => {
                            let name = self
                                .engine
                                .state()
                                .ship_design(new_design_id)
                                .map_or_else(|| format!("#{}", new_design_id.0), |d| d.name.clone());
                            self.status_notice = Some(self.i18n.tf(
                                "app.notice.ship_refitted",
                                &[("name", &name), ("cost", &cost.to_string())],
                            ));
                        }
                        GameEvent::GameLoaded { turn, .. } => {
                            self.status_notice = Some(
                                self.i18n
                                    .tf("app.notice.game_loaded", &[("turn", &turn.to_string())]),
                            );
                        }
                        GameEvent::CombatResolved { report_id, .. } => {
                            self.audio.play(SoundEffect::Torpedo);
                            self.active_combat_report = Some(report_id);
                        }
                        GameEvent::SystemExplored { .. }
                        | GameEvent::RelicDiscovered { .. }
                        | GameEvent::DebrisSalvaged { .. } => {
                            self.audio.play(SoundEffect::Discovery);
                        }
                        GameEvent::EventTriggered { .. }
                        | GameEvent::ResolutionVoted { .. }
                        | GameEvent::DeliveryContractOffered { .. } => {
                            self.audio.play(SoundEffect::EventChime);
                        }
                        GameEvent::CouncilConvened { .. }
                        | GameEvent::OrionGuardianDefeated { .. }
                        | GameEvent::CrisisStarted { .. }
                        | GameEvent::MidGameCrisisStarted { .. }
                        | GameEvent::PrecursorAwakened { .. } => {
                            self.audio.play(SoundEffect::Alert);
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

    fn handle_menu_action(&mut self, action: MenuAction) {
        match action {
            MenuAction::OpenNewGameSetup => {
                self.previous_screen = self.screen;
                self.screen = AppScreen::NewGameSetup;
            }
            MenuAction::ContinueGame => {
                self.screen = AppScreen::InGame;
            }
            MenuAction::ImportSave(serialized_state) => {
                self.execute_command(GameCommand::LoadGame { serialized_state });
                if let Some(err) = self.status_error.clone() {
                    self.main_menu_import.error = Some(err);
                } else {
                    self.main_menu_import.open = false;
                    self.main_menu_import.buffer.clear();
                    self.main_menu_import.error = None;
                    self.has_started_game = true;
                    self.screen = AppScreen::InGame;
                }
            }
            MenuAction::Back => {
                self.screen = if self.previous_screen == AppScreen::InGame && self.has_started_game
                {
                    AppScreen::InGame
                } else {
                    AppScreen::MainMenu
                };
            }
            MenuAction::StartNewGame(config) => {
                self.execute_command(GameCommand::NewGameWithConfig { config });
                self.has_started_game = true;
                self.screen = AppScreen::InGame;
            }
            MenuAction::ChangeLanguage(lang) => {
                self.i18n.set_language(lang);
                save_language_to_browser_storage(lang);
            }
        }
    }
}

impl eframe::App for OrionApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        storage.set_string(LANGUAGE_STORAGE_KEY, self.i18n.language().code().to_string());
        self.display_settings.save(storage);
        if self.has_started_game {
            if let Ok(json) = self.engine.save_to_json() {
                storage.set_string(AUTO_SAVE_STORAGE_KEY, json);
            }
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // M140: Persistierte UI-Skalierung (80% - 150%) sofort anwenden.
        ctx.set_zoom_factor(self.display_settings.ui_scale);
        let layout = UiLayout::from_ctx(ctx);
        layout.apply_style(ctx);

        // Generativen Ambient-Soundtrack weiterplanen (läuft auch ohne Nutzereingaben weiter).
        if self.audio.ambient_active() {
            self.audio.tick_ambient();
            ctx.request_repaint_after(std::time::Duration::from_millis(1000));
        }

        match self.screen {
            AppScreen::MainMenu => {
                if let Some(action) = draw_main_menu(
                    ctx,
                    &self.sprites,
                    &self.i18n,
                    self.has_started_game,
                    &mut self.main_menu_import,
                ) {
                    self.handle_menu_action(action);
                }
                if self.display_settings.crt_filter {
                    theme::draw_crt_scanline_overlay(ctx);
                }
                return;
            }
            AppScreen::NewGameSetup => {
                if let Some(action) = draw_new_game_setup(
                    ctx,
                    self.engine.db(),
                    &self.sprites,
                    &self.i18n,
                    &mut self.new_game_setup,
                ) {
                    self.handle_menu_action(action);
                }
                if self.display_settings.crt_filter {
                    theme::draw_crt_scanline_overlay(ctx);
                }
                return;
            }
            AppScreen::InGame => {}
        }

        let mut open_new_game_setup = false;
        let mut end_turn_clicked = false;
        let mut undo_turn_clicked = false;
        let mut jump_to_reminder: Option<TurnReminderKind> = None;
        let mut new_tax_rate: Option<u8> = None;
        let mut toggle_tactical: Option<bool> = None;
        let mut new_language: Option<Language> = None;

        let turn = self.engine.state().turn;
        let now = ctx.input(|i| i.time);
        if turn != self.last_turn_seen {
            if turn > self.last_turn_seen {
                self.turn_flash_time = now;
            }
            self.last_turn_seen = turn;
        }
        let turn_flash = (1.0 - ((now - self.turn_flash_time) / 1.15) as f32).clamp(0.0, 1.0);
        if turn_flash > 0.0 {
            ctx.request_repaint();
        }
        let credits = self.engine.state().empire.credits;
        let tax_rate = self.engine.state().empire.tax_rate;
        let research = &self.engine.state().empire.research;
        let income = self.engine.empire_income();
        let active_tech_label = research
            .active_tech
            .as_ref()
            .and_then(|id| self.engine.db().tech(id))
            .map(|t| format!("{} ({}/{})", t.name, research.progress, t.cost));

        egui::TopBottomPanel::top("orion_top_bar").show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if !layout.is_mobile {
                    // Wappen + Volk (Fraktion) links oben statt Spieltitel (M95)
                    let empire = &self.engine.state().empire;
                    let emblem = &empire.emblem;
                    let emblem_col = Color32::from_rgb(
                        emblem.primary_rgb[0],
                        emblem.primary_rgb[1],
                        emblem.primary_rgb[2],
                    );
                    let emblem_tex = self.sprites.emblem(emblem.icon);
                    let race_name = empire
                        .race_id
                        .as_ref()
                        .and_then(|id| self.engine.db().race(id))
                        .map(|r| self.i18n.race_name(r).to_string())
                        .unwrap_or_else(|| self.i18n.t("app.title").to_string());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (rect, _) =
                            ui.allocate_exact_size(egui::Vec2::splat(24.0), egui::Sense::empty());
                        crate::views::emblem::draw_emblem(
                            ui.painter(),
                            emblem_tex,
                            emblem.icon,
                            rect.center(),
                            22.0,
                            emblem_col,
                        );
                        ui.label(RichText::new(race_name).strong().size(14.0));
                    });
                    ui.separator();
                }

                let turn_col = theme::lerp_color(
                    theme::TEXT_PRIMARY,
                    theme::ACCENT_CYAN,
                    turn_flash,
                );
                ui.label(
                    RichText::new(self.i18n.tf("app.turn", &[("turn", &turn.to_string())]))
                        .strong()
                        .color(turn_col),
                );
                ui.separator();

                let cr_badge = self.display_settings.delta_badge(income.credits_per_turn);
                let cr_delta = format!("{cr_badge}{:+}", income.credits_per_turn);
                let cr_base_col = if self.display_settings.colorblind_mode {
                    if income.credits_per_turn < 0 {
                        self.display_settings.negative_color()
                    } else {
                        self.display_settings.positive_color()
                    }
                } else {
                    Color32::from_rgb(255, 215, 95)
                };
                let cr_col = theme::lerp_color(cr_base_col, Color32::WHITE, turn_flash * 0.75);
                let credits_resp = ui.colored_label(
                    cr_col,
                    self.i18n.tf(
                        "app.credits",
                        &[("credits", &credits.to_string()), ("delta", &cr_delta)],
                    ),
                );
                credits_resp.on_hover_ui(|ui| {
                    let bd = self.engine.empire_breakdown();
                    crate::views::tooltips::draw_breakdown_tooltip(
                        ui,
                        self.i18n.t("breakdown.title.credits"),
                        &bd.credits,
                        &self.i18n,
                    );
                });
                ui.separator();

                let has_blocking = self.engine.has_blocking_events()
                    || self.engine.state().game_result.is_some()
                    || self.engine.state().active_tactical_combat.is_some()
                    || self.engine.state().active_council.is_some();
                let reminders = self.engine.turn_reminders();
                let non_blocking_reminders: Vec<&TurnReminder> =
                    reminders.iter().filter(|r| !r.blocking).collect();
                if self.reminder_cursor >= non_blocking_reminders.len() {
                    self.reminder_cursor = 0;
                }
                let active_reminder = non_blocking_reminders.get(self.reminder_cursor).copied();

                if self.engine.state().allow_turn_undo {
                    let can_undo = self.engine.can_undo_turn();
                    let undo_tip = if let Some(prev_t) = self.engine.last_undo_turn() {
                        self.i18n
                            .tf("save.undo.btn_turn", &[("turn", &prev_t.to_string())])
                    } else {
                        self.i18n.t("save.undo.none_available").to_string()
                    };
                    if ui
                        .add_enabled(can_undo, egui::Button::new(RichText::new("⏮").strong()))
                        .on_hover_text(&undo_tip)
                        .on_disabled_hover_text(undo_tip)
                        .clicked()
                    {
                        undo_turn_clicked = true;
                    }
                }

                if has_blocking {
                    let end_turn_resp = ui.add_enabled(
                        false,
                        egui::Button::new(RichText::new(self.i18n.t("app.end_turn")).strong()),
                    );
                    let reason = if self.engine.state().game_result.is_some() {
                        self.i18n.t("app.end_turn_blocked_game_over")
                    } else {
                        self.i18n.t("app.end_turn_blocked_event")
                    };
                    end_turn_resp.on_disabled_hover_text(reason);
                } else if let Some(rem) = active_reminder {
                    let idle_colonies = non_blocking_reminders
                        .iter()
                        .filter(|r| matches!(r.kind, TurnReminderKind::IdleColony { .. }))
                        .count();
                    let idle_fleets = non_blocking_reminders
                        .iter()
                        .filter(|r| matches!(r.kind, TurnReminderKind::IdleFleet { .. }))
                        .count();
                    let label = match &rem.kind {
                        TurnReminderKind::NoActiveResearch => {
                            self.i18n.t("reminder.choose_research").to_string()
                        }
                        TurnReminderKind::IdleColony { .. } => self.i18n.tf(
                            "reminder.idle_colony",
                            &[("count", &idle_colonies.to_string())],
                        ),
                        TurnReminderKind::IdleFleet { .. } => self.i18n.tf(
                            "reminder.idle_fleet",
                            &[("count", &idle_fleets.to_string())],
                        ),
                        TurnReminderKind::BlockingEvent => self.i18n.t("app.end_turn").to_string(),
                    };
                    let smart_btn = egui::Button::new(
                        RichText::new(label)
                            .strong()
                            .color(Color32::from_rgb(255, 220, 120)),
                    )
                    .fill(Color32::from_rgb(46, 56, 86));
                    if ui
                        .add(smart_btn)
                        .on_hover_text(self.i18n.t("reminder.smart_tooltip"))
                        .clicked()
                    {
                        jump_to_reminder = Some(rem.kind.clone());
                    }
                    if ui
                        .button(RichText::new("⏭").strong())
                        .on_hover_text(self.i18n.t("reminder.force_end_turn"))
                        .clicked()
                    {
                        end_turn_clicked = true;
                    }
                } else {
                    let end_turn_resp = ui.button(
                        RichText::new(self.i18n.t("app.end_turn"))
                            .strong()
                            .color(Color32::from_rgb(130, 235, 170)),
                    );
                    if end_turn_resp.clicked() {
                        end_turn_clicked = true;
                    }
                }

                if layout.is_mobile {
                    ui.separator();
                    if ui
                        .selectable_label(self.show_mobile_menu, self.i18n.t("mobile.menu"))
                        .clicked()
                    {
                        self.show_mobile_menu = !self.show_mobile_menu;
                    }
                } else {
                    ui.separator();
                    let rp_badge = self.display_settings.delta_badge(income.research_per_turn);
                    let rp_delta = format!("{rp_badge}{:+}", income.research_per_turn);
                    let tech_btn_text = match &active_tech_label {
                        Some(active) => self.i18n.tf(
                            "app.research_active",
                            &[("active", active), ("delta", &rp_delta)],
                        ),
                        None => self.i18n.tf("app.research_none", &[("delta", &rp_delta)]),
                    };
                    let rp_col = theme::lerp_color(
                        Color32::from_rgb(110, 200, 255),
                        Color32::WHITE,
                        turn_flash * 0.7,
                    );
                    let tech_resp = ui.selectable_label(
                        self.show_tech_window,
                        RichText::new(tech_btn_text).color(rp_col),
                    );
                    if tech_resp.clicked() {
                        self.show_tech_window = !self.show_tech_window;
                    }
                    tech_resp.on_hover_ui(|ui| {
                        let bd = self.engine.empire_breakdown();
                        crate::views::tooltips::draw_breakdown_tooltip(
                            ui,
                            self.i18n.t("breakdown.title.research"),
                            &bd.research,
                            &self.i18n,
                        );
                    });

                    ui.separator();
                    ui.label(self.i18n.tf("app.tax", &[("rate", &tax_rate.to_string())]));
                    if ui
                        .add_enabled(tax_rate >= 10, egui::Button::new("−").small())
                        .clicked()
                    {
                        new_tax_rate = Some(tax_rate.saturating_sub(10));
                    }
                    if ui
                        .add_enabled(tax_rate + 10 <= MAX_TAX_RATE, egui::Button::new("+").small())
                        .clicked()
                    {
                        new_tax_rate = Some((tax_rate + 10).min(MAX_TAX_RATE));
                    }
                    ui.separator();
                    ui.label(self.i18n.tf(
                        "app.freighters",
                        &[
                            ("used", &income.freighters_used.to_string()),
                            ("total", &income.freighters_total.to_string()),
                        ],
                    ));

                    ui.separator();
                    if ui
                        .selectable_label(self.show_empire_screens, self.i18n.t("app.nav.empire"))
                        .clicked()
                    {
                        self.show_empire_screens = !self.show_empire_screens;
                    }
                    if ui
                        .selectable_label(self.show_empire_ledger, self.i18n.t("app.nav.ledger"))
                        .clicked()
                    {
                        self.show_empire_ledger = !self.show_empire_ledger;
                    }
                    if ui
                        .selectable_label(self.show_leaders, self.i18n.t("app.nav.leaders"))
                        .clicked()
                    {
                        self.show_leaders = !self.show_leaders;
                    }
                    if ui
                        .selectable_label(self.show_market, self.i18n.t("app.nav.market"))
                        .clicked()
                    {
                        self.show_market = !self.show_market;
                    }
                    let mut tac_enabled = self.engine.state().tactical_combat_enabled;
                    if ui
                        .checkbox(&mut tac_enabled, self.i18n.t("tactical.toggle"))
                        .changed()
                    {
                        toggle_tactical = Some(tac_enabled);
                    }
                    if ui
                        .selectable_label(
                            self.show_ship_designer,
                            self.i18n.t("app.nav.ship_designer"),
                        )
                        .clicked()
                    {
                        self.show_ship_designer = !self.show_ship_designer;
                    }
                    if ui
                        .selectable_label(self.show_factions, self.i18n.t("app.nav.diplomacy"))
                        .clicked()
                    {
                        self.show_factions = !self.show_factions;
                    }
                    if ui
                        .selectable_label(self.show_save_load, self.i18n.t("app.nav.save_load"))
                        .clicked()
                    {
                        self.show_save_load = !self.show_save_load;
                    }
                    if ui
                        .selectable_label(self.show_codex, self.i18n.t("codex.nav_button"))
                        .clicked()
                    {
                        self.show_codex = !self.show_codex;
                    }
                    if ui
                        .selectable_label(self.show_event_log, self.i18n.t("app.nav.log"))
                        .clicked()
                    {
                        self.show_event_log = !self.show_event_log;
                    }

                    ui.separator();
                    if ui.button(self.i18n.t("app.new_game")).clicked() {
                        open_new_game_setup = true;
                    }

                    if ui.button(self.i18n.t("app.center")).clicked() {
                        self.camera.reset();
                    }

                    if ui
                        .selectable_label(
                            self.show_settings,
                            self.i18n.t("settings.nav_btn"),
                        )
                        .clicked()
                    {
                        self.show_settings = !self.show_settings;
                    }

                    if ui
                        .selectable_label(
                            self.show_shortcuts_help,
                            RichText::new("?").strong(),
                        )
                        .on_hover_text(self.i18n.t("shortcuts.btn_tooltip"))
                        .clicked()
                    {
                        self.show_shortcuts_help = !self.show_shortcuts_help;
                    }

                    ui.separator();
                    let audio_label = if self.audio.muted {
                        self.i18n.t("app.audio.off")
                    } else {
                        self.i18n.t("app.audio.on")
                    };
                    if ui.selectable_label(!self.audio.muted, audio_label).clicked() {
                        self.audio.toggle_muted();
                    }
                    let mut vol = self.audio.master_volume;
                    if ui
                        .add(
                            egui::Slider::new(&mut vol, 0.0..=1.0)
                                .show_value(false)
                                .max_decimals(1),
                        )
                        .changed()
                    {
                        self.audio.set_volume(vol);
                    }
                    let ambient_label = if self.audio.ambient_enabled && !self.audio.muted {
                        self.i18n.t("app.ambient.on")
                    } else {
                        self.i18n.t("app.ambient.off")
                    };
                    if ui
                        .selectable_label(
                            self.audio.ambient_enabled && !self.audio.muted,
                            ambient_label,
                        )
                        .clicked()
                    {
                        self.audio.toggle_ambient();
                    }

                    ui.separator();
                    let current_lang = self.i18n.language();
                    egui::ComboBox::from_id_salt("topbar_lang_picker")
                        .width(48.0)
                        .selected_text(current_lang.label())
                        .show_ui(ui, |ui| {
                            for lang in Language::ALL {
                                if ui
                                    .selectable_label(current_lang == lang, lang.label())
                                    .clicked()
                                    && current_lang != lang
                                {
                                    new_language = Some(lang);
                                }
                            }
                        });
                }

                if self.engine.state().crisis.spawned && !self.engine.state().crisis.defeated {
                    ui.separator();
                    ui.colored_label(
                        Color32::from_rgb(255, 95, 95),
                        RichText::new(self.i18n.t("crisis.top_alert")).strong(),
                    );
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

            // Aufklappbare Touch-Menüleiste im Mobile-Modus
            if layout.is_mobile && self.show_mobile_menu {
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    let rp_delta = format!("{:+}", income.research_per_turn);
                    let tech_btn_text = match &active_tech_label {
                        Some(active) => self.i18n.tf(
                            "app.research_active",
                            &[("active", active), ("delta", &rp_delta)],
                        ),
                        None => self.i18n.tf("app.research_none", &[("delta", &rp_delta)]),
                    };
                    if ui
                        .selectable_label(
                            self.show_tech_window,
                            RichText::new(tech_btn_text).color(Color32::from_rgb(110, 200, 255)),
                        )
                        .clicked()
                    {
                        self.show_tech_window = !self.show_tech_window;
                        self.show_mobile_menu = false;
                    }
                    if ui
                        .selectable_label(self.show_empire_screens, self.i18n.t("app.nav.empire"))
                        .clicked()
                    {
                        self.show_empire_screens = !self.show_empire_screens;
                        self.show_mobile_menu = false;
                    }
                    if ui
                        .selectable_label(self.show_empire_ledger, self.i18n.t("app.nav.ledger"))
                        .clicked()
                    {
                        self.show_empire_ledger = !self.show_empire_ledger;
                        self.show_mobile_menu = false;
                    }
                    let mut tac_enabled = self.engine.state().tactical_combat_enabled;
                    if ui
                        .checkbox(&mut tac_enabled, self.i18n.t("tactical.toggle"))
                        .changed()
                    {
                        toggle_tactical = Some(tac_enabled);
                    }
                    if ui
                        .selectable_label(
                            self.show_ship_designer,
                            self.i18n.t("app.nav.ship_designer"),
                        )
                        .clicked()
                    {
                        self.show_ship_designer = !self.show_ship_designer;
                        self.show_mobile_menu = false;
                    }
                    if ui
                        .selectable_label(self.show_factions, self.i18n.t("app.nav.diplomacy"))
                        .clicked()
                    {
                        self.show_factions = !self.show_factions;
                        self.show_mobile_menu = false;
                    }
                    if ui
                        .selectable_label(self.show_save_load, self.i18n.t("app.nav.save_load"))
                        .clicked()
                    {
                        self.show_save_load = !self.show_save_load;
                        self.show_mobile_menu = false;
                    }
                    if ui
                        .selectable_label(self.show_codex, self.i18n.t("codex.nav_button"))
                        .clicked()
                    {
                        self.show_codex = !self.show_codex;
                        self.show_mobile_menu = false;
                    }
                    if ui
                        .selectable_label(self.show_shortcuts_help, "?")
                        .on_hover_text(self.i18n.t("shortcuts.btn_tooltip"))
                        .clicked()
                    {
                        self.show_shortcuts_help = !self.show_shortcuts_help;
                        self.show_mobile_menu = false;
                    }
                    if ui.button(self.i18n.t("app.new_game")).clicked() {
                        open_new_game_setup = true;
                        self.show_mobile_menu = false;
                    }
                    let audio_label = if self.audio.muted {
                        self.i18n.t("app.audio.off")
                    } else {
                        self.i18n.t("app.audio.on")
                    };
                    if ui.selectable_label(!self.audio.muted, audio_label).clicked() {
                        self.audio.toggle_muted();
                    }
                    let mut vol = self.audio.master_volume;
                    if ui
                        .add(
                            egui::Slider::new(&mut vol, 0.0..=1.0)
                                .show_value(false)
                                .max_decimals(1),
                        )
                        .changed()
                    {
                        self.audio.set_volume(vol);
                    }
                    let ambient_label = if self.audio.ambient_enabled && !self.audio.muted {
                        self.i18n.t("app.ambient.on")
                    } else {
                        self.i18n.t("app.ambient.off")
                    };
                    if ui
                        .selectable_label(
                            self.audio.ambient_enabled && !self.audio.muted,
                            ambient_label,
                        )
                        .clicked()
                    {
                        self.audio.toggle_ambient();
                    }

                    ui.separator();
                    let current_lang = self.i18n.language();
                    for lang in Language::ALL {
                        if ui
                            .selectable_label(current_lang == lang, lang.label())
                            .clicked()
                            && current_lang != lang
                        {
                            new_language = Some(lang);
                        }
                    }
                });
            }
        });

        if let Some(lang) = new_language {
            self.i18n.set_language(lang);
            save_language_to_browser_storage(lang);
        }

        if let Some(rate) = new_tax_rate {
            self.execute_command(GameCommand::SetTaxRate { rate });
        }
        if let Some(enabled) = toggle_tactical {
            self.execute_command(GameCommand::SetTacticalCombatMode { enabled });
        }

        // Globale Tastenkürzel (M21/M129/M137) — automatisch deaktiviert während Texteingabe aktiv ist.
        if !ctx.wants_keyboard_input() {
            let blocked = self.engine.has_blocking_events()
                || self.engine.state().game_result.is_some()
                || self.engine.state().active_tactical_combat.is_some()
                || self.engine.state().active_council.is_some();
            let reminders = self.engine.turn_reminders();
            let non_blocking: Vec<TurnReminderKind> = reminders
                .into_iter()
                .filter(|r| !r.blocking)
                .map(|r| r.kind)
                .collect();

            let mut esc_pressed = false;
            let mut f1_pressed = false;
            let mut screen_hotkey: Option<u8> = None;

            ctx.input(|i| {
                let now = i.time;
                // Frische, nicht-wiederholte Tastenanschläge für Rundenwechsel (Schutz vor Doppel-Trigger, M137)
                let fresh_key = |target: egui::Key| -> bool {
                    i.events.iter().any(|ev| {
                        matches!(
                            ev,
                            egui::Event::Key {
                                key,
                                pressed: true,
                                repeat: false,
                                ..
                            } if *key == target
                        )
                    })
                };
                let end_turn_cooldown_ok = (now - self.last_end_turn_hotkey_time) >= 0.35;

                if i.key_pressed(egui::Key::F1) {
                    f1_pressed = true;
                }
                if i.key_pressed(egui::Key::Escape) {
                    esc_pressed = true;
                }

                // 1-5 (ohne Alt): Haupt-Screens (Galaxie, Kolonien, Flotten, Forschung, Diplomatie) (M137)
                if !i.modifiers.alt && !i.modifiers.ctrl && !i.modifiers.command {
                    if i.key_pressed(egui::Key::Num1) {
                        screen_hotkey = Some(1);
                    } else if i.key_pressed(egui::Key::Num2) {
                        screen_hotkey = Some(2);
                    } else if i.key_pressed(egui::Key::Num3) {
                        screen_hotkey = Some(3);
                    } else if i.key_pressed(egui::Key::Num4) {
                        screen_hotkey = Some(4);
                    } else if i.key_pressed(egui::Key::Num5) {
                        screen_hotkey = Some(5);
                    }
                }

                if !blocked && i.key_pressed(egui::Key::Tab) && !non_blocking.is_empty() {
                    self.reminder_cursor = (self.reminder_cursor + 1) % non_blocking.len();
                }
                if !blocked
                    && end_turn_cooldown_ok
                    && i.modifiers.shift
                    && fresh_key(egui::Key::Enter)
                {
                    end_turn_clicked = true;
                    self.last_end_turn_hotkey_time = now;
                } else if !blocked
                    && end_turn_cooldown_ok
                    && (fresh_key(egui::Key::Space) || fresh_key(egui::Key::Enter))
                {
                    if let Some(rem) = non_blocking
                        .get(self.reminder_cursor)
                        .or_else(|| non_blocking.first())
                    {
                        jump_to_reminder = Some(rem.clone());
                    } else {
                        end_turn_clicked = true;
                    }
                    self.last_end_turn_hotkey_time = now;
                }
                if i.key_pressed(egui::Key::T) {
                    self.show_tech_window = !self.show_tech_window;
                }
                if i.key_pressed(egui::Key::B) {
                    self.show_ship_designer = !self.show_ship_designer;
                }
                if i.key_pressed(egui::Key::E) {
                    self.show_empire_screens = !self.show_empire_screens;
                }
                if i.key_pressed(egui::Key::G) {
                    self.show_empire_ledger = !self.show_empire_ledger;
                }
                if i.key_pressed(egui::Key::L) {
                    self.show_leaders = !self.show_leaders;
                }
                if i.key_pressed(egui::Key::F) {
                    self.show_factions = !self.show_factions;
                }
                if i.key_pressed(egui::Key::C) {
                    self.show_codex = !self.show_codex;
                }
            });

            if f1_pressed {
                self.show_shortcuts_help = !self.show_shortcuts_help;
            }
            if esc_pressed {
                self.close_topmost_overlay(ctx);
            }
            if let Some(slot) = screen_hotkey {
                self.close_all_main_screens();
                match slot {
                    1 => {} // Galaxie (alle Overlays geschlossen)
                    2 => self.show_empire_ledger = true,
                    3 => {
                        self.empire_screens.active_tab =
                            crate::views::empire_screens::EmpireTab::Fleets;
                        self.show_empire_screens = true;
                    }
                    4 => self.show_tech_window = true,
                    5 => self.show_factions = true,
                    _ => {}
                }
            }
        }

        if let Some(rem_kind) = jump_to_reminder {
            match rem_kind {
                TurnReminderKind::NoActiveResearch => {
                    self.show_tech_window = true;
                }
                TurnReminderKind::IdleColony {
                    colony_id,
                    system_id,
                    ..
                } => {
                    self.selected_system = Some(system_id);
                    self.camera
                        .focus_on_system(&self.engine.state().galaxy, system_id);
                    self.open_colony = Some(colony_id);
                }
                TurnReminderKind::IdleFleet {
                    fleet_id,
                    system_id,
                    ..
                } => {
                    self.selected_system = Some(system_id);
                    self.camera
                        .focus_on_system(&self.engine.state().galaxy, system_id);
                    self.selected_fleet = Some(fleet_id);
                    self.open_fleet_view = Some(fleet_id);
                }
                TurnReminderKind::BlockingEvent => {}
            }
        }
        if end_turn_clicked {
            self.execute_command(GameCommand::EndTurn);
        }
        if undo_turn_clicked {
            self.execute_command(GameCommand::UndoLastTurn);
        }
        if open_new_game_setup {
            self.previous_screen = AppScreen::InGame;
            self.screen = AppScreen::NewGameSetup;
        }

        let mut panel_cmd = None;
        if layout.is_mobile {
            // Mobile: Einklappbares Bottom-Sheet statt fester Seitenleiste
            let max_sheet_h = (layout.screen_size.y * 0.48).max(160.0);
            egui::TopBottomPanel::bottom("mobile_bottom_sheet")
                .resizable(false)
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let sys_active = self.mobile_sheet_tab == MobileSheetTab::System;
                        if ui
                            .selectable_label(sys_active, self.i18n.t("mobile.sheet.system"))
                            .clicked()
                        {
                            self.mobile_sheet_tab = if sys_active {
                                MobileSheetTab::Hidden
                            } else {
                                MobileSheetTab::System
                            };
                        }
                        let log_active = self.mobile_sheet_tab == MobileSheetTab::Log;
                        if ui
                            .selectable_label(log_active, self.i18n.t("app.nav.log"))
                            .clicked()
                        {
                            self.mobile_sheet_tab = if log_active {
                                MobileSheetTab::Hidden
                            } else {
                                MobileSheetTab::Log
                            };
                        }
                        if self.mobile_sheet_tab != MobileSheetTab::Hidden {
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.button(self.i18n.t("mobile.sheet.hide")).clicked() {
                                        self.mobile_sheet_tab = MobileSheetTab::Hidden;
                                    }
                                },
                            );
                        }
                    });

                    match self.mobile_sheet_tab {
                        MobileSheetTab::Hidden => {}
                        MobileSheetTab::System => {
                            ui.separator();
                            egui::ScrollArea::vertical()
                                .id_salt("mobile_system_sheet_scroll")
                                .max_height(max_sheet_h)
                                .show(ui, |ui| {
                                    panel_cmd = draw_system_panel(
                                        ui,
                                        &self.engine,
                                        &self.sprites,
                                        &self.i18n,
                                        self.selected_system,
                                        &mut self.selected_fleet,
                                        &mut self.open_colony,
                                        &mut self.open_system_view,
                                        &mut self.open_fleet_view,
                                    );
                                });
                        }
                        MobileSheetTab::Log => {
                            ui.separator();
                            ui.set_max_height(max_sheet_h);
                            self.event_log.draw_contents(ui, &self.i18n);
                        }
                    }
                });
        } else {
            egui::SidePanel::right("system_detail_panel")
                .resizable(true)
                .default_width(320.0)
                .min_width(260.0)
                .show(ctx, |ui| {
                    panel_cmd = draw_system_panel(
                        ui,
                        &self.engine,
                        &self.sprites,
                        &self.i18n,
                        self.selected_system,
                        &mut self.selected_fleet,
                        &mut self.open_colony,
                        &mut self.open_system_view,
                        &mut self.open_fleet_view,
                    );
                });
        }

        if let Some(cmd) = panel_cmd {
            if let GameCommand::ColonizePlanet {
                fleet_id,
                planet_id,
            } = cmd
            {
                self.pending_colonize = Some((fleet_id, planet_id));
            } else {
                self.execute_command(cmd);
            }
        }

        let prev_selected = self.selected_system;
        let map_hotkeys_enabled = !self.has_open_modal_or_subview();
        let mut map_cmd = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                map_cmd = draw_starmap(
                    ui,
                    &self.engine,
                    &self.sprites,
                    &self.i18n,
                    &mut self.camera,
                    &mut self.selected_system,
                    &mut self.selected_fleet,
                    &mut self.open_system_view,
                    &mut self.open_fleet_view,
                    map_hotkeys_enabled,
                );
            });

        // Auf Mobile öffnet ein Tipp auf ein Sternensystem automatisch das System-Bottom-Sheet.
        if layout.is_mobile
            && self.selected_system.is_some()
            && self.selected_system != prev_selected
        {
            self.mobile_sheet_tab = MobileSheetTab::System;
        }

        if let Some(cmd) = map_cmd {
            self.execute_command(cmd);
        }

        if let Some(tac_cmd) = draw_tactical_combat_modal(
            ctx,
            &self.engine,
            &self.sprites,
            &self.i18n,
            &mut self.tactical_ui,
        ) {
            self.execute_command(tac_cmd);
        }

        if let Some(sys_cmd) = draw_system_view(
            ctx,
            &self.engine,
            &self.sprites,
            &self.i18n,
            &self.display_settings,
            &mut self.open_system_view,
            &mut self.open_colony,
            &mut self.open_fleet_view,
        ) {
            if let GameCommand::ColonizePlanet {
                fleet_id,
                planet_id,
            } = sys_cmd
            {
                self.pending_colonize = Some((fleet_id, planet_id));
            } else {
                self.execute_command(sys_cmd);
            }
        }

        if let Some(col_cmd) = draw_colonize_confirm_modal(
            ctx,
            &self.engine,
            &self.sprites,
            &self.i18n,
            &mut self.pending_colonize,
        ) {
            self.execute_command(col_cmd);
        }

        let mut fleet_jump_sys = None;
        if let Some(fleet_cmd) = draw_fleet_view(
            ctx,
            &self.engine,
            &self.sprites,
            &self.i18n,
            &mut self.open_fleet_view,
            &mut self.selected_fleet,
            &mut self.open_system_view,
            &mut fleet_jump_sys,
        ) {
            self.execute_command(fleet_cmd);
        }
        if let Some(sid) = fleet_jump_sys {
            self.selected_system = Some(sid);
            self.camera.focus_on_system(&self.engine.state().galaxy, sid);
        }

        if let Some(planet_cmd) = draw_planet_screen(
            ctx,
            &self.engine,
            &self.sprites,
            &self.i18n,
            &mut self.open_colony,
        ) {
            self.execute_command(planet_cmd);
        }

        let prev_empire_sys = self.selected_system;
        if let Some(empire_cmd) = draw_empire_screens_window(
            ctx,
            &self.engine,
            &self.sprites,
            &self.i18n,
            &mut self.empire_screens,
            &mut self.show_empire_screens,
            &mut self.selected_system,
            &mut self.selected_fleet,
            &mut self.open_colony,
        ) {
            self.execute_command(empire_cmd);
        }
        if self.selected_system != prev_empire_sys {
            if let Some(sid) = self.selected_system {
                self.camera.focus_on_system(&self.engine.state().galaxy, sid);
            }
        }

        if let Some(ledger_action) = draw_empire_ledger_window(
            ctx,
            &self.engine,
            &self.sprites,
            &self.i18n,
            &mut self.empire_ledger,
            &mut self.show_empire_ledger,
        ) {
            match ledger_action {
                LedgerAction::Command(cmd) => self.execute_command(cmd),
                LedgerAction::OpenColony {
                    system_id,
                    colony_id,
                } => {
                    self.selected_system = Some(system_id);
                    self.camera
                        .focus_on_system(&self.engine.state().galaxy, system_id);
                    self.open_colony = Some(colony_id);
                    self.show_empire_ledger = false;
                }
                LedgerAction::OpenBuildMenu {
                    system_id,
                    colony_id,
                    modal,
                } => {
                    self.selected_system = Some(system_id);
                    self.camera
                        .focus_on_system(&self.engine.state().galaxy, system_id);
                    self.open_colony = Some(colony_id);
                    open_planet_build_modal(ctx, modal);
                    self.show_empire_ledger = false;
                }
            }
        }

        let tech_cmd = draw_tech_window(ctx, &self.engine, &self.i18n, &mut self.show_tech_window);
        if let Some(cmd) = tech_cmd {
            self.execute_command(cmd);
        }

        let design_cmd = draw_ship_designer_window(
            ctx,
            &self.engine,
            &self.sprites,
            &self.i18n,
            &mut self.ship_designer,
            &mut self.show_ship_designer,
        );
        if let Some(cmd) = design_cmd {
            self.execute_command(cmd);
        }

        if let Some(council_cmd) = draw_council_modal(ctx, &self.engine, &self.i18n) {
            self.execute_command(council_cmd);
        }

        if let Some(leader_cmd) =
            draw_leaders_window(ctx, &self.engine, &self.i18n, &mut self.show_leaders)
        {
            self.execute_command(leader_cmd);
        }

        if let Some(market_cmd) =
            draw_market_window(ctx, &self.engine, &self.i18n, &mut self.show_market)
        {
            self.execute_command(market_cmd);
        }

        if let Some(diplo_cmd) = draw_factions_window(
            ctx,
            &self.engine,
            &self.sprites,
            &self.i18n,
            &mut self.show_factions,
        ) {
            self.execute_command(diplo_cmd);
        }

        if let Some(load_cmd) = draw_save_load_window(
            ctx,
            &self.engine,
            &self.i18n,
            &mut self.save_load_state,
            &mut self.show_save_load,
        ) {
            self.execute_command(load_cmd);
        }

        draw_combat_report_modal(ctx, &self.engine, &self.i18n, &mut self.active_combat_report);

        if let Some(target) =
            draw_event_ticker(ctx, &self.engine, &self.i18n, &mut self.event_ticker)
        {
            match target {
                TurnLogTarget::Colony(cid) => {
                    if let Some(col) = self.engine.state().colonies.iter().find(|c| c.id == cid) {
                        self.selected_system = Some(col.system_id);
                        self.camera
                            .focus_on_system(&self.engine.state().galaxy, col.system_id);
                    }
                    self.open_colony = Some(cid);
                }
                TurnLogTarget::System(sid) => {
                    self.selected_system = Some(sid);
                    self.camera.focus_on_system(&self.engine.state().galaxy, sid);
                    self.open_system_view = Some(sid);
                }
                TurnLogTarget::Fleet(fid) => {
                    if let Some(sid) = self
                        .engine
                        .state()
                        .fleet(fid)
                        .and_then(|f| f.orbiting_system())
                    {
                        self.selected_system = Some(sid);
                        self.camera.focus_on_system(&self.engine.state().galaxy, sid);
                    }
                    self.selected_fleet = Some(fid);
                    self.open_fleet_view = Some(fid);
                }
                TurnLogTarget::Tech => {
                    self.show_tech_window = true;
                }
                TurnLogTarget::Diplomacy => {
                    self.show_factions = true;
                }
            }
        }

        if let Some(target) = draw_turn_report_modal(ctx, &self.i18n, &mut self.turn_report) {
            match target {
                TurnReportTarget::Colony(cid) => {
                    if let Some(col) = self.engine.state().colonies.iter().find(|c| c.id == cid) {
                        self.selected_system = Some(col.system_id);
                        self.camera
                            .focus_on_system(&self.engine.state().galaxy, col.system_id);
                    }
                    self.open_colony = Some(cid);
                }
                TurnReportTarget::System(sid) => {
                    self.selected_system = Some(sid);
                    self.camera.focus_on_system(&self.engine.state().galaxy, sid);
                    self.open_system_view = Some(sid);
                }
                TurnReportTarget::Fleet(fid) => {
                    if let Some(sid) = self
                        .engine
                        .state()
                        .fleet(fid)
                        .and_then(|f| f.orbiting_system())
                    {
                        self.selected_system = Some(sid);
                        self.camera.focus_on_system(&self.engine.state().galaxy, sid);
                    }
                    self.selected_fleet = Some(fid);
                    self.open_fleet_view = Some(fid);
                }
                TurnReportTarget::Tech => {
                    self.show_tech_window = true;
                }
                TurnReportTarget::Leaders => {
                    self.show_leaders = true;
                }
            }
        }

        if let Some(event_cmd) = draw_event_modal(ctx, &self.engine, &self.sprites, &self.i18n) {
            self.execute_command(event_cmd);
        }

        // M131: Dezenter Migrations-Toast & Fehler-Dialog mit Roh-Save-Export
        if let Some(toast) = self.migration_toast.clone() {
            let mut dismiss = false;
            egui::Area::new(egui::Id::new("orion_save_migration_toast"))
                .anchor(egui::Align2::CENTER_TOP, [0.0, 44.0])
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    egui::Frame::NONE
                        .fill(Color32::from_rgba_unmultiplied(18, 42, 34, 240))
                        .stroke(egui::Stroke::new(1.0_f32, Color32::from_rgb(80, 220, 150)))
                        .corner_radius(8.0)
                        .inner_margin(egui::Margin::symmetric(12, 6))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.colored_label(Color32::from_rgb(130, 245, 180), &toast);
                                if ui.small_button("×").clicked() {
                                    dismiss = true;
                                }
                            });
                        });
                });
            if dismiss {
                self.migration_toast = None;
            }
        }

        if let Some((err_msg, raw_backup)) = self.save_error_dialog.clone() {
            let mut close_dialog = false;
            egui::Window::new(self.i18n.t("save.error.title"))
                .id(egui::Id::new("orion_save_error_dialog"))
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .collapsible(false)
                .resizable(false)
                .max_width(480.0)
                .show(ctx, |ui| {
                    ui.colored_label(Color32::from_rgb(255, 130, 120), &err_msg);
                    ui.add_space(6.0);
                    ui.weak(self.i18n.t("save.error.backup_hint"));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button(self.i18n.t("save.error.export_raw")).clicked() {
                            ctx.copy_text(raw_backup.clone());
                            let _ = trigger_browser_json_download(
                                "orion4x-corrupt-backup.json",
                                &raw_backup,
                            );
                        }
                        if ui.button(self.i18n.t("save.error.close")).clicked() {
                            close_dialog = true;
                        }
                    });
                });
            if close_dialog {
                self.save_error_dialog = None;
            }
        }

        if let Some(game_over_cmd) = draw_game_over_modal(ctx, &self.engine, &self.i18n) {
            self.execute_command(game_over_cmd);
        }

        // Einsteiger-Checkliste nur zeigen, wenn kein Vollbild-Overlay offen ist (M40)
        if self.open_system_view.is_none()
            && self.open_colony.is_none()
            && self.open_fleet_view.is_none()
            && !self.show_codex
        {
            draw_tutorial_checklist(
                ctx,
                &self.engine,
                &self.i18n,
                &mut self.tutorial_dismissed,
                &mut self.show_tech_window,
                &mut self.show_codex,
            );
        }

        draw_codex_window(
            ctx,
            &self.engine,
            &self.sprites,
            &self.i18n,
            &mut self.codex_state,
            &mut self.show_codex,
        );

        crate::views::settings::draw_settings_modal(
            ctx,
            &self.i18n,
            &mut self.display_settings,
            &mut self.show_settings,
        );

        crate::views::shortcuts_help::draw_shortcuts_help_modal(
            ctx,
            &self.i18n,
            &mut self.show_shortcuts_help,
        );

        self.event_log
            .draw_window(ctx, &self.i18n, &mut self.show_event_log);

        if self.display_settings.crt_filter {
            theme::draw_crt_scanline_overlay(ctx);
        }
    }
}
