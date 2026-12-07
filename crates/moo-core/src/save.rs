use serde::{Deserialize, Serialize};

use crate::{command::GameError, state::GameState};

/// Aktuelle Version des JSON-Spielstand-Formats (M23).
pub const CURRENT_SAVE_VERSION: u32 = 1;

/// Versionierter Wrapper für persistierte & exportierte Spielstände.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveFile {
    pub save_version: u32,
    pub state: GameState,
}

impl SaveFile {
    #[must_use]
    pub fn new(state: GameState) -> Self {
        Self {
            save_version: CURRENT_SAVE_VERSION,
            state,
        }
    }
}

impl GameState {
    /// Serialisiert den Spielzustand als versioniertes JSON (`SaveFile`).
    pub fn to_json(&self) -> Result<String, GameError> {
        let wrapper = SaveFile::new(self.clone());
        serde_json::to_string_pretty(&wrapper).map_err(|e| {
            GameError::InvalidCommand(format!("Spielstand konnte nicht als JSON gespeichert werden: {e}"))
        })
    }

    /// Deserialisiert einen Spielzustand aus versioniertem JSON (`SaveFile`) und prüft `save_version`.
    pub fn from_json(raw: &str) -> Result<Self, GameError> {
        let wrapper: SaveFile = serde_json::from_str(raw).map_err(|e| {
            GameError::InvalidCommand(format!("Ungültiges JSON-Spielstandformat: {e}"))
        })?;
        if wrapper.save_version != CURRENT_SAVE_VERSION {
            return Err(GameError::InvalidCommand(format!(
                "Nicht unterstützte Spielstand-Version {} (erwartet {}).",
                wrapper.save_version, CURRENT_SAVE_VERSION
            )));
        }
        Ok(wrapper.state)
    }
}

#[cfg(test)]
mod tests {
    use crate::{GameCommand, GameEngine, GameError, GameState, TechId};

    use super::{SaveFile, CURRENT_SAVE_VERSION};

    #[test]
    fn json_save_file_roundtrip_preserves_exact_state() {
        let mut engine = GameEngine::new(77).expect("Engine");
        engine
            .execute(GameCommand::SelectResearch {
                tech_id: TechId("nuclear_drive".to_string()),
            })
            .expect("Research");
        engine.execute(GameCommand::EndTurn).expect("Turn 1");
        engine.execute(GameCommand::EndTurn).expect("Turn 2");

        let json = engine.save_to_json().expect("JSON-Save");
        let parsed = GameState::from_json(&json).expect("JSON-Load");
        assert_eq!(&parsed, engine.state());

        let mut restored = GameEngine::new(1).expect("Engine 2");
        restored
            .execute(GameCommand::LoadGame {
                serialized_state: json,
            })
            .expect("LoadGame mit JSON");
        assert_eq!(restored.state(), engine.state());
    }

    #[test]
    fn json_save_file_rejects_wrong_version_and_corrupt_json() {
        let engine = GameEngine::new(42).expect("Engine");
        let outdated = SaveFile {
            save_version: CURRENT_SAVE_VERSION + 99,
            state: engine.state().clone(),
        };
        let raw_outdated = serde_json::to_string(&outdated).expect("Ser");
        let err_ver = GameState::from_json(&raw_outdated);
        assert!(matches!(err_ver, Err(GameError::InvalidCommand(_))));

        let err_corrupt = GameState::from_json("{ kaputtes json !!!");
        assert!(matches!(err_corrupt, Err(GameError::InvalidCommand(_))));
    }

    #[test]
    fn e2e_playtest_scenario_new_game_build_explore_ten_turns_and_reload() {
        use crate::{BuildingId, Difficulty, FleetId, GalaxySize, GameConfig, RaceId, RaceSelection};

        let cfg = GameConfig {
            galaxy_size: GalaxySize::Small,
            ai_count: 1,
            difficulty: Difficulty::Normal,
            seed: Some(2026),
            custom_system_count: None,
            player_race: RaceSelection::Preset(RaceId("terrans".to_string())),
            hyperlane_mode: false,
            ethic: crate::EmpireEthic::default(),
            galaxy_shape: crate::GalaxyShape::Elliptical,
            emblem: crate::EmpireEmblem::default(),
            crisis_strength: crate::CrisisStrength::Normal,
            turn_limit: None,
        };
        let mut engine = GameEngine::from_config(&cfg).expect("New game");
        let colony_id = engine.player_colony_ids()[0];
        assert!(engine.colony_overview(colony_id).is_some());

        engine
            .execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: BuildingId("automated_factory".to_string()),
            })
            .expect("Queue building");
        engine
            .execute(GameCommand::SelectResearch {
                tech_id: TechId("nuclear_drive".to_string()),
            })
            .expect("Select research");

        // Nachbarstern in Treibstoff-Reichweite finden und Aufklärer losschicken
        let home_sys = engine.state().colonies[0].system_id;
        let neighbor = engine
            .state()
            .galaxy
            .systems
            .iter()
            .find(|s| s.id != home_sys && engine.is_system_in_player_fuel_range(s.id))
            .map(|s| s.id)
            .expect("Nachbarstern in Reichweite");
        engine
            .execute(GameCommand::MoveFleet {
                fleet_id: FleetId(1),
                target_system: neighbor,
            })
            .expect("Move fleet");

        for _ in 0..10 {
            while let Some(ev) = engine.state().pending_events.first().cloned() {
                engine
                    .execute(GameCommand::ResolveEvent {
                        active_id: ev.id,
                        choice_index: 0,
                    })
                    .expect("Resolve event");
            }
            if engine.state().game_result.is_some() {
                break;
            }
            engine.execute(GameCommand::EndTurn).expect("EndTurn");
        }

        assert!(engine.state().turn >= 10);
        let saved = engine.save_to_json().expect("Save JSON");
        let mut reloaded = GameEngine::new(1).expect("Fresh engine");
        reloaded
            .execute(GameCommand::LoadGame {
                serialized_state: saved,
            })
            .expect("Reload JSON");
        assert_eq!(reloaded.state(), engine.state());
    }
}
