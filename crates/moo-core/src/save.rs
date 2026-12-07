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
}
