mod colony_ops;
mod commands;
mod fleet_ops;
mod queries;
#[cfg(test)]
mod tests;
mod turn;

use std::collections::VecDeque;

use crate::*;

/// Maximale Anzahl gespeicherter Rolling-Autosave-Runden für „1 Runde zurück“ (M138).
pub const MAX_TURN_UNDO_SNAPSHOTS: usize = 5;

/// Zentrale, headless Spiel-Engine. Mutationen erfolgen ausschließlich über `execute`.
#[derive(Debug, Clone)]
pub struct GameEngine {
    state: GameState,
    db: GameDatabase,
    turn_snapshots: VecDeque<GameState>,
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
        Ok(Self {
            state,
            db,
            turn_snapshots: VecDeque::new(),
        })
    }

    /// Erstellt eine `GameEngine` mit einer bereits geladenen `GameDatabase` (z. B. für Tests).
    #[must_use]
    pub fn with_database(seed: u64, db: GameDatabase) -> Self {
        let mut state = GameState::new(seed);
        state.record_history_snapshot(&db);
        Self {
            state,
            db,
            turn_snapshots: VecDeque::new(),
        }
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

    /// Prüft, ob aktuell ein Zurückspringen auf eine vorherige Runde möglich ist (M138).
    #[must_use]
    pub fn can_undo_turn(&self) -> bool {
        self.state.allow_turn_undo && !self.turn_snapshots.is_empty()
    }

    /// Anzahl verfügbarer Rolling-Autosave-Snapshots im Ringpuffer (M138).
    #[must_use]
    pub fn undo_snapshots_available(&self) -> usize {
        if self.state.allow_turn_undo {
            self.turn_snapshots.len()
        } else {
            0
        }
    }

    /// Rundennummer des zuletzt gesicherten Undo-Snapshots (M138).
    #[must_use]
    pub fn last_undo_turn(&self) -> Option<u32> {
        if self.state.allow_turn_undo {
            self.turn_snapshots.back().map(|s| s.turn)
        } else {
            None
        }
    }

    /// Sichert den aktuellen Spielstand im Ringpuffer, sofern `allow_turn_undo` aktiv ist (M138).
    pub(super) fn push_turn_snapshot(&mut self) {
        if !self.state.allow_turn_undo {
            return;
        }
        if self.turn_snapshots.len() >= MAX_TURN_UNDO_SNAPSHOTS {
            self.turn_snapshots.pop_front();
        }
        self.turn_snapshots.push_back(self.state.clone());
    }

    /// Stellt den vorherigen Runden-Snapshot aus dem Ringpuffer wieder her (M138).
    pub(super) fn undo_last_turn(&mut self) -> Result<Vec<GameEvent>, GameError> {
        if !self.state.allow_turn_undo {
            return Err(GameError::InvalidCommand(
                "Runde zurück ist in dieser Partie deaktiviert.".to_string(),
            ));
        }
        let Some(prev_state) = self.turn_snapshots.pop_back() else {
            return Err(GameError::InvalidCommand(
                "Kein vorheriger Runden-Autosave vorhanden.".to_string(),
            ));
        };
        let turn = prev_state.turn;
        let seed = prev_state.seed;
        self.state = prev_state;
        Ok(vec![GameEvent::GameLoaded { turn, seed }])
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
        self.turn_snapshots.clear();
        Ok(vec![GameEvent::GameLoaded { turn, seed }])
    }

}
