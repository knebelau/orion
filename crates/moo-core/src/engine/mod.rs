mod colony_ops;
mod commands;
mod fleet_ops;
mod queries;
#[cfg(test)]
mod tests;
mod turn;

use crate::*;

/// Zentrale, headless Spiel-Engine. Mutationen erfolgen ausschließlich über `execute`.
#[derive(Debug, Clone)]
pub struct GameEngine {
    state: GameState,
    db: GameDatabase,
}

impl GameEngine {
    /// Erstellt eine neue `GameEngine` mit einem deterministischen Seed und eingebetteten Spieldaten.
    pub fn new(seed: u64) -> Result<Self, DataError> {
        let db = GameDatabase::load_embedded()?;
        Ok(Self::with_database(seed, db))
    }

    /// Erstellt eine neue `GameEngine` anhand einer `GameConfig`.
    pub fn from_config(config: &GameConfig) -> Result<Self, DataError> {
        let db = GameDatabase::load_embedded()?;
        let mut state = GameState::from_config_with_db(config, &db);
        state.record_history_snapshot(&db);
        Ok(Self { state, db })
    }

    /// Erstellt eine `GameEngine` mit einer bereits geladenen `GameDatabase` (z. B. für Tests).
    #[must_use]
    pub fn with_database(seed: u64, db: GameDatabase) -> Self {
        let mut state = GameState::new(seed);
        state.record_history_snapshot(&db);
        Self { state, db }
    }

    /// Liefert eine unveränderliche Referenz auf den aktuellen Spielzustand.
    #[must_use]
    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Liefert eine unveränderliche Referenz auf die statische Spieldatenbank.
    #[must_use]
    pub fn db(&self) -> &GameDatabase {
        &self.db
    }


    pub(super) fn load_from_ron(&mut self, serialized_state: &str) -> Result<Vec<GameEvent>, GameError> {
        let trimmed = serialized_state.trim();
        let loaded: GameState = if trimmed.starts_with('{') {
            GameState::from_json(trimmed)?
        } else {
            ron::from_str(trimmed).map_err(|e| {
                GameError::InvalidCommand(format!("Ungültiger Spielstand (RON-Fehler): {e}"))
            })?
        };

        if loaded.galaxy.systems.is_empty() || loaded.turn == 0 {
            return Err(GameError::InvalidCommand(
                "Geladener Spielstand ist unvollständig.".to_string(),
            ));
        }

        let turn = loaded.turn;
        let seed = loaded.seed;
        self.state = loaded;
        Ok(vec![GameEvent::GameLoaded { turn, seed }])
    }

}
