use crate::*;

    fn test_engine(seed: u64) -> GameEngine {
        GameEngine::new(seed).expect("Eingebettete Spieldaten müssen valide sein")
    }

    #[test]
    fn embedded_game_database_loads_and_validates() {
        let db =
            GameDatabase::load_embedded().expect("Eingebettete .ron-Dateien müssen valide sein");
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
    fn initial_state_starts_with_home_colony_starter_fleets_and_fog_of_war() {
        let engine = test_engine(42);
        assert_eq!(engine.state().turn, 1);
        assert_eq!(engine.state().seed, 42);
        assert_eq!(engine.state().galaxy.systems.len(), DEFAULT_SYSTEM_COUNT);
        let player_colonies = engine
            .state()
            .colonies
            .iter()
            .filter(|c| c.owner == engine.state().empire.id)
            .count();
        assert_eq!(player_colonies, 1);
        assert_eq!(engine.state().ai_empires.len(), 1);
        let player_fleets = engine
            .state()
            .fleets
            .iter()
            .filter(|f| f.owner == engine.state().empire.id)
            .count();
        assert_eq!(player_fleets, 2);

        // Nur Heimatsystem ist initial erkundet.
        assert!(engine.state().is_explored(SystemId(0)));
        assert!(!engine.state().is_explored(SystemId(1)));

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

        for _ in 0..3 {
            let ev = engine.execute(GameCommand::EndTurn).expect("EndTurn");
            assert!(!ev
                .iter()
                .any(|e| matches!(e, GameEvent::BuildingCompleted { .. })));
        }
        assert_eq!(engine.state().colonies[0].build_queue.len(), 1);
        assert_eq!(engine.state().colonies[0].build_queue[0].progress, 27);

        let ev4 = engine.execute(GameCommand::EndTurn).expect("EndTurn");
        assert!(ev4.contains(&GameEvent::BuildingCompleted {
            colony_id,
            building_id: factory_id.clone(),
        }));
        assert!(engine.state().colonies[0].build_queue.is_empty());
        assert!(engine.state().colonies[0].buildings.contains(&factory_id));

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

        assert!(matches!(
            engine.execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: BuildingId("does_not_exist".to_string()),
            }),
            Err(GameError::InvalidCommand(_))
        ));

        assert!(matches!(
            engine.execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: locked_id,
            }),
            Err(GameError::InvalidCommand(_))
        ));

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

        assert!(matches!(
            engine.execute(GameCommand::CancelBuildItem {
                colony_id,
                queue_index: 5,
            }),
            Err(GameError::InvalidCommand(_))
        ));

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

    #[test]
    fn fleet_moves_over_multiple_turns_and_explores_target_system() {
        let mut engine = test_engine(42);
        let scout_id = FleetId(1);
        let home = engine.state().galaxy.system(SystemId(0)).expect("Home");
        let target = engine
            .state()
            .galaxy
            .systems
            .iter()
            .filter(|s| {
                s.id != SystemId(0)
                    && engine.state().fleets_orbiting(s.id).is_empty()
            })
            .min_by(|a, b| {
                let da = (a.x - home.x).hypot(a.y - home.y);
                let db = (b.x - home.x).hypot(b.y - home.y);
                da.total_cmp(&db)
            })
            .expect("Nachbarsystem muss existieren")
            .id;

        assert!(!engine.state().is_explored(target));
        let expected_turns = engine
            .estimate_fleet_travel_turns(scout_id, target)
            .expect("Reisezeit muss berechenbar sein");
        assert!(expected_turns >= 1);

        let dep_events = engine
            .execute(GameCommand::MoveFleet {
                fleet_id: scout_id,
                target_system: target,
            })
            .expect("MoveFleet muss klappen");
        assert_eq!(
            dep_events,
            vec![GameEvent::FleetDeparted {
                fleet_id: scout_id,
                origin: SystemId(0),
                destination: target,
                turns: expected_turns,
            }]
        );

        // Während des Transits darf kein weiterer MoveFleet akzeptiert werden.
        assert!(matches!(
            engine.execute(GameCommand::MoveFleet {
                fleet_id: scout_id,
                target_system: SystemId(2),
            }),
            Err(GameError::InvalidCommand(_))
        ));

        let mut arrived = false;
        let mut explored = false;
        for _ in 0..expected_turns {
            let ev = engine.execute(GameCommand::EndTurn).expect("EndTurn");
            if ev.contains(&GameEvent::FleetArrived {
                fleet_id: scout_id,
                system_id: target,
            }) {
                arrived = true;
            }
            if ev.contains(&GameEvent::SystemExplored { system_id: target }) {
                explored = true;
            }
        }

        assert!(arrived);
        assert!(explored);
        assert!(engine.state().is_explored(target));
        assert_eq!(
            engine.state().fleet(scout_id).and_then(|f| f.orbiting_system()),
            Some(target)
        );
    }

    #[test]
    fn colonize_planet_creates_colony_and_consumes_colony_ship() {
        let mut engine = test_engine(42);
        let scout_id = FleetId(1);
        let colony_fleet_id = FleetId(2);

        // Einen unbewohnten Planeten im Heimatsystem finden.
        let home_system = engine.state().galaxy.system(SystemId(0)).expect("System 0");
        let uninhabited = home_system
            .planets
            .iter()
            .find(|p| engine.state().colony_on_planet(p.id).is_none())
            .expect("Heimatsystem hat unbewohnte Planeten")
            .id;

        // Scout ohne Kolonieschiff darf nicht kolonisieren.
        assert!(matches!(
            engine.execute(GameCommand::ColonizePlanet {
                fleet_id: scout_id,
                planet_id: uninhabited,
            }),
            Err(GameError::InvalidCommand(_))
        ));

        // Bereits besiedelter Planet darf nicht erneut kolonisiert werden.
        let occupied = engine.state().colonies[0].planet_id;
        assert!(matches!(
            engine.execute(GameCommand::ColonizePlanet {
                fleet_id: colony_fleet_id,
                planet_id: occupied,
            }),
            Err(GameError::InvalidCommand(_))
        ));

        // Kolonieschiff kolonisiert erfolgreich und wird verbraucht (leere Flotte entfernt).
        let ev = engine
            .execute(GameCommand::ColonizePlanet {
                fleet_id: colony_fleet_id,
                planet_id: uninhabited,
            })
            .expect("Kolonisierung muss klappen");

        assert!(ev.iter().any(|e| matches!(
            e,
            GameEvent::PlanetColonized {
                system_id: SystemId(0),
                planet_id,
                ..
            } if *planet_id == uninhabited
        )));
        let player_colonies = engine
            .state()
            .colonies
            .iter()
            .filter(|c| c.owner == engine.state().empire.id)
            .count();
        assert_eq!(player_colonies, 2);
        assert!(engine.state().colony_on_planet(uninhabited).is_some());
        assert!(engine.state().fleet(colony_fleet_id).is_none());
    }

    #[test]
    fn m138_turn_undo_default_ring_buffer_and_determinism() {
        let cfg = GameConfig::default();
        assert!(cfg.allow_turn_undo, "allow_turn_undo muss standardmäßig true sein");

        let mut engine = GameEngine::from_config(&cfg).expect("Engine aus Default-Config");
        assert!(!engine.can_undo_turn());
        assert_eq!(engine.undo_snapshots_available(), 0);

        // 7 Runden weiterspielen -> Ringpuffer behält maximal MAX_TURN_UNDO_SNAPSHOTS (5).
        for _ in 0..7 {
            engine.execute(GameCommand::EndTurn).expect("EndTurn");
        }
        assert_eq!(engine.state().turn, 8);
        assert!(engine.can_undo_turn());
        assert_eq!(engine.undo_snapshots_available(), MAX_TURN_UNDO_SNAPSHOTS);
        assert_eq!(engine.last_undo_turn(), Some(7));

        let turn8_before_undo = engine.state().clone();

        // 1 Runde zurück -> exakt Runde 7.
        engine.execute(GameCommand::UndoLastTurn).expect("UndoLastTurn");
        assert_eq!(engine.state().turn, 7);
        assert_eq!(engine.undo_snapshots_available(), MAX_TURN_UNDO_SNAPSHOTS - 1);

        // Erneutes EndTurn ab Runde 7 muss deterministisch exakt denselben Zustand ergeben.
        engine.execute(GameCommand::EndTurn).expect("EndTurn Replay");
        assert_eq!(engine.state().turn, 8);
        assert_eq!(engine.state().empire.credits, turn8_before_undo.empire.credits);
        assert_eq!(engine.state().empire.research, turn8_before_undo.empire.research);
        assert_eq!(engine.state().colonies, turn8_before_undo.colonies);

        // Metadaten-Peek für Slot-Anzeige prüfen.
        let json = engine.save_to_json().expect("Save JSON");
        let meta = peek_save_metadata(&json).expect("SaveMetadata muss lesbar sein");
        assert_eq!(meta.turn, 8);
        assert_eq!(meta.system_count, engine.state().galaxy.systems.len());
        assert!(!meta.faction_name.is_empty());
    }

    #[test]
    fn m138_turn_undo_disabled_in_ironman_mode() {
        let cfg = GameConfig {
            allow_turn_undo: false,
            ..GameConfig::default()
        };
        let mut engine = GameEngine::from_config(&cfg).expect("Ironman Engine");
        assert!(!engine.state().allow_turn_undo);

        for _ in 0..3 {
            engine.execute(GameCommand::EndTurn).expect("EndTurn");
        }
        assert!(!engine.can_undo_turn());
        assert_eq!(engine.undo_snapshots_available(), 0);
        assert_eq!(engine.last_undo_turn(), None);
        assert!(matches!(
            engine.execute(GameCommand::UndoLastTurn),
            Err(GameError::InvalidCommand(_))
        ));
    }
