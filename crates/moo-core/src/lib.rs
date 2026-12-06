pub mod colony;
pub mod command;
pub mod data;
pub mod galaxy;
pub mod state;

pub use colony::{
    BuildQueueItem, Colony, ColonyId, ColonyYields, Empire, EmpireId, EmpireIncome,
    GROWTH_THRESHOLD, HOME_START_POPULATION, STARVATION_THRESHOLD, STARTING_CREDITS,
};
pub use command::{GameCommand, GameError, GameEvent};
pub use data::{
    BuildingDef, BuildingId, DataError, GameDatabase, HullDef, HullId, TechDef, TechId, WeaponDef,
    WeaponId,
};
pub use galaxy::{
    Biome, Galaxy, MineralRichness, Planet, PlanetId, PlanetSize, StarSystem, StarType, SystemId,
    DEFAULT_SYSTEM_COUNT, MAX_SYSTEM_COUNT, MIN_STAR_DISTANCE, MIN_SYSTEM_COUNT,
};
pub use state::GameState;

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
        Ok(Self {
            state: GameState::new(seed),
            db,
        })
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

    /// Berechnet die Pro-Runde-Erträge einer Kolonie.
    #[must_use]
    pub fn colony_yields(&self, colony_id: ColonyId) -> Option<ColonyYields> {
        self.state.colony_yields(colony_id, &self.db)
    }

    /// Berechnet das aggregierte Einkommen des Spieler-Imperiums.
    #[must_use]
    pub fn empire_income(&self) -> EmpireIncome {
        self.state.empire_income(&self.db)
    }

    /// Liefert alle für eine Kolonie aktuell baubaren Gebäude (noch nicht gebaut,
    /// nicht in der Bauqueue und ohne unerreichte Tech-Voraussetzung).
    #[must_use]
    pub fn available_buildings_for_colony(&self, colony_id: ColonyId) -> Vec<&BuildingDef> {
        let Some(colony) = self.state.colonies.iter().find(|c| c.id == colony_id) else {
            return Vec::new();
        };

        self.db
            .buildings
            .iter()
            .filter(|def| {
                def.required_tech.is_none()
                    && !colony.buildings.contains(&def.id)
                    && !colony.build_queue.iter().any(|q| q.building_id == def.id)
            })
            .collect()
    }

    /// Schätzt die verbleibenden Runden für einen Bauauftrag auf einer Kolonie.
    /// Gibt `None` zurück, wenn die Kolonie aktuell keine Produktion erzeugt.
    #[must_use]
    pub fn estimated_turns_to_build(&self, colony_id: ColonyId, remaining_cost: i32) -> Option<u32> {
        let yields = self.colony_yields(colony_id)?;
        if yields.production <= 0 {
            return None;
        }
        let needed = remaining_cost.max(1) as u32;
        let prod = yields.production as u32;
        Some(needed.div_ceil(prod))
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
            GameCommand::QueueBuilding {
                colony_id,
                building_id,
            } => self.queue_building(colony_id, building_id),
            GameCommand::CancelBuildItem {
                colony_id,
                queue_index,
            } => self.cancel_build_item(colony_id, queue_index),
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

    fn queue_building(
        &mut self,
        colony_id: ColonyId,
        building_id: BuildingId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(def) = self.db.building(&building_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Unbekanntes Gebäude '{}'.",
                building_id.as_str()
            )));
        };

        if let Some(req_tech) = &def.required_tech {
            return Err(GameError::InvalidCommand(format!(
                "Gebäude '{}' benötigt Technologie '{}'.",
                def.name, req_tech.0
            )));
        }

        let Some(colony) = self.state.colonies.iter_mut().find(|c| c.id == colony_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };

        if colony.buildings.contains(&building_id) {
            return Err(GameError::InvalidCommand(format!(
                "Gebäude '{}' steht bereits auf dieser Kolonie.",
                def.name
            )));
        }

        if colony
            .build_queue
            .iter()
            .any(|item| item.building_id == building_id)
        {
            return Err(GameError::InvalidCommand(format!(
                "Gebäude '{}' ist bereits in der Bauqueue.",
                def.name
            )));
        }

        colony.build_queue.push(BuildQueueItem {
            building_id: building_id.clone(),
            progress: 0,
        });

        Ok(vec![GameEvent::BuildingQueued {
            colony_id,
            building_id,
        }])
    }

    fn cancel_build_item(
        &mut self,
        colony_id: ColonyId,
        queue_index: usize,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(colony) = self.state.colonies.iter_mut().find(|c| c.id == colony_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };

        if queue_index >= colony.build_queue.len() {
            return Err(GameError::InvalidCommand(format!(
                "Ungültiger Bauqueue-Index {queue_index}."
            )));
        }

        let removed = colony.build_queue.remove(queue_index);
        Ok(vec![GameEvent::BuildItemCancelled {
            colony_id,
            building_id: removed.building_id,
        }])
    }

    fn end_turn(&mut self) -> Vec<GameEvent> {
        let mut events = Vec::new();
        let mut credits_delta: i32 = 0;
        let mut research_delta: i32 = 0;

        for colony in &mut self.state.colonies {
            let Some(planet) = self.state.galaxy.planet(colony.planet_id) else {
                continue;
            };
            let yields = colony.yields(planet, &self.db);

            if colony.owner == self.state.empire.id {
                credits_delta += yields.credits;
                research_delta += yields.research;
            }

            let completed = colony.advance_build_queue(yields.production, &self.db);
            for building_id in completed {
                events.push(GameEvent::BuildingCompleted {
                    colony_id: colony.id,
                    building_id,
                });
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

    fn test_engine(seed: u64) -> GameEngine {
        GameEngine::new(seed).expect("Eingebettete Spieldaten müssen valide sein")
    }

    #[test]
    fn embedded_game_database_loads_and_validates() {
        let db = GameDatabase::load_embedded().expect("Eingebettete .ron-Dateien müssen valide sein");
        assert!(!db.buildings.is_empty());
        assert!(!db.techs.is_empty());
        assert!(!db.hulls.is_empty());
        assert!(!db.weapons.is_empty());
        assert!(db.building(&BuildingId("hydroponic_farm".to_string())).is_some());
    }

    #[test]
    fn database_rejects_broken_tech_reference_and_duplicate_ids() {
        let bad_buildings = r#"[(
            id: "bad_b",
            name: "Kaputt",
            description: "Fehlende Tech",
            cost: 10,
            maintenance: 0,
            food_bonus: 0,
            production_bonus: 0,
            research_bonus: 0,
            credits_bonus: 0,
            required_tech: Some("nonexistent_tech"),
        )]"#;

        let err = GameDatabase::from_ron_sources(bad_buildings, "[]", "[]", "[]");
        assert!(matches!(err, Err(DataError::UnknownTechReference { .. })));

        let dup_techs = r#"[
            (id: "t1", name: "A", category: "X", cost: 10, prerequisites: []),
            (id: "t1", name: "B", category: "X", cost: 20, prerequisites: []),
        ]"#;
        let err_dup = GameDatabase::from_ron_sources("[]", dup_techs, "[]", "[]");
        assert!(matches!(err_dup, Err(DataError::DuplicateId { .. })));
    }

    #[test]
    fn initial_state_starts_at_turn_one_with_default_galaxy_and_home_colony() {
        let engine = test_engine(42);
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
        let mut engine = test_engine(1337);
        let before = engine.state().clone();

        let events = engine
            .execute(GameCommand::NoOp)
            .expect("NoOp darf nicht fehlschlagen");

        assert_eq!(events, vec![GameEvent::NoOpExecuted]);
        assert_eq!(engine.state(), &before);
    }

    #[test]
    fn new_game_is_deterministic_for_identical_seed() {
        let mut engine_a = test_engine(1);
        let mut engine_b = test_engine(999);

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
        let mut engine = test_engine(5);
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
        let mut engine = test_engine(42);
        let expected_income = engine.empire_income();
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
        let mut engine = test_engine(42);
        let colony_id = engine.state().colonies[0].id;
        let start_pop = engine.state().colonies[0].population;
        let max_pop = engine.state().colonies[0].max_population;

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
        let mut engine = test_engine(42);
        let colony_id = engine.state().colonies[0].id;
        let start_pop = engine.state().colonies[0].population;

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
        let mut engine = test_engine(42);
        let before = engine.state().clone();
        let colony_id = engine.state().colonies[0].id;

        let err_sum = engine.execute(GameCommand::SetColonyFocus {
            colony_id,
            farmers: 1,
            workers: 1,
            scientists: 1,
        });
        assert!(matches!(err_sum, Err(GameError::InvalidCommand(_))));
        assert_eq!(engine.state(), &before);

        let err_id = engine.execute(GameCommand::SetColonyFocus {
            colony_id: ColonyId(999),
            farmers: 2,
            workers: 2,
            scientists: 2,
        });
        assert!(matches!(err_id, Err(GameError::InvalidCommand(_))));
        assert_eq!(engine.state(), &before);
    }

    #[test]
    fn queueing_and_completing_building_applies_bonuses_and_maintenance() {
        let mut engine = test_engine(42);
        let colony_id = engine.state().colonies[0].id;

        // 3 Bauern (genau 0 Nahrung-Überschuss -> stabile Pop 6), 3 Arbeiter -> 9 Produktion/Runde.
        engine
            .execute(GameCommand::SetColonyFocus {
                colony_id,
                farmers: 3,
                workers: 3,
                scientists: 0,
            })
            .expect("Fokus setzen");

        let yields_before = engine.colony_yields(colony_id).expect("Yields");
        let factory_id = BuildingId("automated_factory".to_string());

        // Kosten: 35, Produktion: 9 -> 4 Runden (9*3=27 < 35, 9*4=36 >= 35).
        let q_events = engine
            .execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: factory_id.clone(),
            })
            .expect("QueueBuilding muss klappen");
        assert_eq!(
            q_events,
            vec![GameEvent::BuildingQueued {
                colony_id,
                building_id: factory_id.clone(),
            }]
        );
        assert_eq!(engine.estimated_turns_to_build(colony_id, 35), Some(4));

        // 3 Runden: noch im Bau.
        for _ in 0..3 {
            let ev = engine.execute(GameCommand::EndTurn).expect("EndTurn");
            assert!(!ev
                .iter()
                .any(|e| matches!(e, GameEvent::BuildingCompleted { .. })));
        }
        assert_eq!(engine.state().colonies[0].build_queue.len(), 1);
        assert_eq!(engine.state().colonies[0].build_queue[0].progress, 27);

        // 4. Runde: fertiggestellt!
        let ev4 = engine.execute(GameCommand::EndTurn).expect("EndTurn");
        assert!(ev4.contains(&GameEvent::BuildingCompleted {
            colony_id,
            building_id: factory_id.clone(),
        }));
        assert!(engine.state().colonies[0].build_queue.is_empty());
        assert!(engine.state().colonies[0].buildings.contains(&factory_id));

        // Produktionsbonus (+3) und Unterhalt (1) müssen aktiv sein.
        let yields_after = engine.colony_yields(colony_id).expect("Yields");
        assert_eq!(yields_after.production, yields_before.production + 3);
        assert_eq!(yields_after.maintenance, 1);
    }

    #[test]
    fn queue_and_cancel_validation_rejects_invalid_requests() {
        let mut engine = test_engine(42);
        let colony_id = engine.state().colonies[0].id;
        let farm_id = BuildingId("hydroponic_farm".to_string());
        let locked_id = BuildingId("orbital_shipyard".to_string());

        // Unbekanntes Gebäude.
        assert!(matches!(
            engine.execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: BuildingId("does_not_exist".to_string()),
            }),
            Err(GameError::InvalidCommand(_))
        ));

        // Tech-gesperrtes Gebäude.
        assert!(matches!(
            engine.execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: locked_id,
            }),
            Err(GameError::InvalidCommand(_))
        ));

        // Einreihen klappt, doppeltes Einreihen wird abgelehnt.
        engine
            .execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: farm_id.clone(),
            })
            .expect("QueueBuilding");
        assert!(matches!(
            engine.execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: farm_id.clone(),
            }),
            Err(GameError::InvalidCommand(_))
        ));

        // Abbrechen mit ungültigem Index schlägt fehl.
        assert!(matches!(
            engine.execute(GameCommand::CancelBuildItem {
                colony_id,
                queue_index: 5,
            }),
            Err(GameError::InvalidCommand(_))
        ));

        // Gültiges Abbrechen entfernt das Gebäude wieder.
        let cancel_ev = engine
            .execute(GameCommand::CancelBuildItem {
                colony_id,
                queue_index: 0,
            })
            .expect("CancelBuildItem");
        assert_eq!(
            cancel_ev,
            vec![GameEvent::BuildItemCancelled {
                colony_id,
                building_id: farm_id,
            }]
        );
        assert!(engine.state().colonies[0].build_queue.is_empty());
    }
}
