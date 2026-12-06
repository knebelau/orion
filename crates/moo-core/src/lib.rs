pub mod colony;
pub mod command;
pub mod galaxy;
pub mod state;

pub use colony::{
    Colony, ColonyId, ColonyYields, Empire, EmpireId, EmpireIncome, GROWTH_THRESHOLD,
    HOME_START_POPULATION, STARVATION_THRESHOLD, STARTING_CREDITS,
};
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
            GameCommand::SetColonyFocus {
                colony_id,
                farmers,
                workers,
                scientists,
            } => self.set_colony_focus(colony_id, farmers, workers, scientists),
            GameCommand::EndTurn => Ok(self.end_turn()),
        }
    }

    fn set_colony_focus(
        &mut self,
        colony_id: ColonyId,
        farmers: u32,
        workers: u32,
        scientists: u32,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(colony) = self.state.colonies.iter_mut().find(|c| c.id == colony_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };

        let assigned = farmers
            .checked_add(workers)
            .and_then(|sum| sum.checked_add(scientists));

        if assigned != Some(colony.population) {
            return Err(GameError::InvalidCommand(format!(
                "Zugewiesene Bevölkerung ({farmers}+{workers}+{scientists}) muss exakt der Kolonie-Bevölkerung ({}) entsprechen.",
                colony.population
            )));
        }

        colony.farmers = farmers;
        colony.workers = workers;
        colony.scientists = scientists;

        Ok(vec![GameEvent::ColonyFocusUpdated { colony_id }])
    }

    fn end_turn(&mut self) -> Vec<GameEvent> {
        let mut events = Vec::new();
        let mut credits_delta: i32 = 0;
        let mut research_delta: i32 = 0;

        for colony in &mut self.state.colonies {
            let Some(planet) = self.state.galaxy.planet(colony.planet_id) else {
                continue;
            };
            let yields = colony.yields(planet);

            if colony.owner == self.state.empire.id {
                credits_delta += yields.credits;
                research_delta += yields.research;
            }

            if let Some(new_population) = colony.advance_population(yields.food_net) {
                events.push(GameEvent::ColonyPopulationChanged {
                    colony_id: colony.id,
                    new_population,
                });
            }
        }

        self.state.empire.credits += credits_delta;
        self.state.empire.research_points += research_delta;
        self.state.turn += 1;

        events.push(GameEvent::TurnEnded {
            new_turn: self.state.turn,
            credits_delta,
            research_delta,
        });

        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_state_starts_at_turn_one_with_default_galaxy_and_home_colony() {
        let engine = GameEngine::new(42);
        assert_eq!(engine.state().turn, 1);
        assert_eq!(engine.state().seed, 42);
        assert_eq!(engine.state().galaxy.systems.len(), DEFAULT_SYSTEM_COUNT);
        assert_eq!(engine.state().colonies.len(), 1);

        let home = &engine.state().colonies[0];
        assert_eq!(home.system_id, SystemId(0));
        assert_eq!(home.population, HOME_START_POPULATION);
        assert_eq!(home.farmers + home.workers + home.scientists, home.population);
        assert!(engine.state().system_has_colony(SystemId(0)));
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

    #[test]
    fn end_turn_advances_turn_and_accumulates_resources() {
        let mut engine = GameEngine::new(42);
        let expected_income = engine.state().empire_income();
        let initial_credits = engine.state().empire.credits;
        let initial_research = engine.state().empire.research_points;

        let events = engine
            .execute(GameCommand::EndTurn)
            .expect("EndTurn darf nicht fehlschlagen");

        assert_eq!(engine.state().turn, 2);
        assert_eq!(
            engine.state().empire.credits,
            initial_credits + expected_income.credits_per_turn
        );
        assert_eq!(
            engine.state().empire.research_points,
            initial_research + expected_income.research_per_turn
        );
        assert!(events.contains(&GameEvent::TurnEnded {
            new_turn: 2,
            credits_delta: expected_income.credits_per_turn,
            research_delta: expected_income.research_per_turn,
        }));
    }

    #[test]
    fn colony_grows_with_food_surplus_and_respects_max_population() {
        let mut engine = GameEngine::new(42);
        let colony_id = engine.state().colonies[0].id;
        let start_pop = engine.state().colonies[0].population;
        let max_pop = engine.state().colonies[0].max_population;

        // 5 Bauern auf Terran -> 10 Nahrung vs 6 Verbrauch = +4 Netto (+20 Wachstum/Runde -> sofort +1 Pop).
        engine
            .execute(GameCommand::SetColonyFocus {
                colony_id,
                farmers: 5,
                workers: 1,
                scientists: 0,
            })
            .expect("Fokus setzen muss klappen");

        let events = engine.execute(GameCommand::EndTurn).expect("EndTurn");
        assert_eq!(engine.state().colonies[0].population, start_pop + 1);
        assert!(events.contains(&GameEvent::ColonyPopulationChanged {
            colony_id,
            new_population: start_pop + 1,
        }));

        // Viele Runden laufen lassen: Bevölkerung darf max_population nie überschreiten.
        for _ in 0..30 {
            let pop = engine.state().colonies[0].population;
            engine
                .execute(GameCommand::SetColonyFocus {
                    colony_id,
                    farmers: pop,
                    workers: 0,
                    scientists: 0,
                })
                .expect("Alle als Bauern");
            engine.execute(GameCommand::EndTurn).expect("EndTurn");
        }
        assert_eq!(engine.state().colonies[0].population, max_pop);
    }

    #[test]
    fn colony_shrinks_on_starvation_but_never_below_one() {
        let mut engine = GameEngine::new(42);
        let colony_id = engine.state().colonies[0].id;
        let start_pop = engine.state().colonies[0].population;

        // 0 Bauern -> -6 Nahrung/Runde -> -30 Fortschritt -> sofort -1 Pop.
        engine
            .execute(GameCommand::SetColonyFocus {
                colony_id,
                farmers: 0,
                workers: start_pop,
                scientists: 0,
            })
            .expect("Fokus setzen");

        engine.execute(GameCommand::EndTurn).expect("EndTurn");
        assert_eq!(engine.state().colonies[0].population, start_pop - 1);

        for _ in 0..20 {
            let pop = engine.state().colonies[0].population;
            engine
                .execute(GameCommand::SetColonyFocus {
                    colony_id,
                    farmers: 0,
                    workers: pop,
                    scientists: 0,
                })
                .expect("0 Bauern");
            engine.execute(GameCommand::EndTurn).expect("EndTurn");
        }
        assert_eq!(engine.state().colonies[0].population, 1);
    }

    #[test]
    fn invalid_colony_focus_returns_error_without_mutating_state() {
        let mut engine = GameEngine::new(42);
        let before = engine.state().clone();
        let colony_id = engine.state().colonies[0].id;

        // Falsche Summe.
        let err_sum = engine.execute(GameCommand::SetColonyFocus {
            colony_id,
            farmers: 1,
            workers: 1,
            scientists: 1,
        });
        assert!(matches!(err_sum, Err(GameError::InvalidCommand(_))));
        assert_eq!(engine.state(), &before);

        // Unbekannte Kolonie-ID.
        let err_id = engine.execute(GameCommand::SetColonyFocus {
            colony_id: ColonyId(999),
            farmers: 2,
            workers: 2,
            scientists: 2,
        });
        assert!(matches!(err_id, Err(GameError::InvalidCommand(_))));
        assert_eq!(engine.state(), &before);
    }
}
