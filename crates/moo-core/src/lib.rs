pub mod command;
pub mod galaxy;
pub mod state;

pub use command::{GameCommand, GameError, GameEvent};
pub use galaxy::{
    Biome, Galaxy, MineralRichness, Planet, PlanetId, PlanetSize, StarSystem, StarType, SystemId,
    DEFAULT_SYSTEM_COUNT, MAX_SYSTEM_COUNT, MIN_STAR_DISTANCE, MIN_SYSTEM_COUNT,
};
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
            GameCommand::NewGame { seed, system_count } => {
                if !(MIN_SYSTEM_COUNT..=MAX_SYSTEM_COUNT).contains(&system_count) {
                    return Err(GameError::InvalidCommand(format!(
                        "Systemanzahl muss zwischen {MIN_SYSTEM_COUNT} und {MAX_SYSTEM_COUNT} liegen (erhalten: {system_count})."
                    )));
                }

                self.state = GameState::with_system_count(seed, system_count);
                Ok(vec![GameEvent::GalaxyGenerated { seed, system_count }])
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_state_starts_at_turn_one_with_default_galaxy() {
        let engine = GameEngine::new(42);
        assert_eq!(engine.state().turn, 1);
        assert_eq!(engine.state().seed, 42);
        assert_eq!(engine.state().galaxy.systems.len(), DEFAULT_SYSTEM_COUNT);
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

    #[test]
    fn new_game_is_deterministic_for_identical_seed() {
        let mut engine_a = GameEngine::new(1);
        let mut engine_b = GameEngine::new(999);

        let events_a = engine_a
            .execute(GameCommand::NewGame {
                seed: 2026,
                system_count: 32,
            })
            .expect("NewGame muss erfolgreich sein");
        let events_b = engine_b
            .execute(GameCommand::NewGame {
                seed: 2026,
                system_count: 32,
            })
            .expect("NewGame muss erfolgreich sein");

        assert_eq!(
            events_a,
            vec![GameEvent::GalaxyGenerated {
                seed: 2026,
                system_count: 32
            }]
        );
        assert_eq!(events_a, events_b);
        assert_eq!(engine_a.state(), engine_b.state());
    }

    #[test]
    fn different_seeds_produce_different_galaxies() {
        let galaxy_a = Galaxy::generate(10, 24);
        let galaxy_b = Galaxy::generate(11, 24);
        assert_ne!(galaxy_a, galaxy_b);
    }

    #[test]
    fn generated_stars_respect_minimum_distance_and_home_guarantee() {
        let galaxy = Galaxy::generate(777, 40);
        assert_eq!(galaxy.systems.len(), 40);

        // Mindestabstand zwischen allen Sternenpaaren prüfen.
        for (i, a) in galaxy.systems.iter().enumerate() {
            for b in &galaxy.systems[(i + 1)..] {
                let dist = ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt();
                assert!(
                    dist >= MIN_STAR_DISTANCE - 0.01,
                    "Sterne {} und {} sind zu nah beieinander ({dist:.2} < {MIN_STAR_DISTANCE})",
                    a.name,
                    b.name
                );
            }
        }

        // System 0 muss ein Gelber Stern mit garantierter terranischer Heimatwelt sein.
        let home = &galaxy.systems[0];
        assert_eq!(home.star_type, StarType::Yellow);
        assert!(
            home.planets.iter().any(|p| p.biome == Biome::Terran
                && p.size == PlanetSize::Medium
                && p.minerals == MineralRichness::Abundant),
            "Heimatsystem muss einen terranischen Startplaneten enthalten"
        );
    }

    #[test]
    fn invalid_system_count_returns_error_without_mutating_state() {
        let mut engine = GameEngine::new(5);
        let before = engine.state().clone();

        let err_zero = engine.execute(GameCommand::NewGame {
            seed: 99,
            system_count: 0,
        });
        assert!(matches!(err_zero, Err(GameError::InvalidCommand(_))));
        assert_eq!(engine.state(), &before);

        let err_too_many = engine.execute(GameCommand::NewGame {
            seed: 99,
            system_count: MAX_SYSTEM_COUNT + 1,
        });
        assert!(matches!(err_too_many, Err(GameError::InvalidCommand(_))));
        assert_eq!(engine.state(), &before);
    }
}
