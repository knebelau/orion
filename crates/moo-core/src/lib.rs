pub mod command;
pub mod state;

pub use command::{GameCommand, GameError, GameEvent};
pub use state::GameState;

/// Zentrale, headless Spiel-Engine. Mutationen erfolgen ausschließlich über `execute`.
#[derive(Debug, Clone)]
pub struct GameEngine {
    state: GameState,
}

impl GameEngine {
    /// Erstellt eine neue `GameEngine` mit einem deterministischen Seed.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            state: GameState::new(seed),
        }
    }

    /// Liefert eine unveränderliche Referenz auf den aktuellen Spielzustand.
    #[must_use]
    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Führt ein `GameCommand` aus und gibt resultierende `GameEvent`s zurück.
    pub fn execute(&mut self, cmd: GameCommand) -> Result<Vec<GameEvent>, GameError> {
        match cmd {
            GameCommand::NoOp => Ok(vec![GameEvent::NoOpExecuted]),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_state_starts_at_turn_one_with_seed() {
        let engine = GameEngine::new(42);
        assert_eq!(engine.state().turn, 1);
        assert_eq!(engine.state().seed, 42);
    }

    #[test]
    fn noop_command_keeps_state_and_emits_event() {
        let mut engine = GameEngine::new(1337);
        let before = engine.state().clone();

        let events = engine
            .execute(GameCommand::NoOp)
            .expect("NoOp darf nicht fehlschlagen");

        assert_eq!(events, vec![GameEvent::NoOpExecuted]);
        assert_eq!(engine.state(), &before);
    }
}
