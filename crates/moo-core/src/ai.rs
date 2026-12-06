use std::collections::BTreeSet;

use crate::{
    colony::{BuildTarget, EmpireId},
    command::GameCommand,
    data::GameDatabase,
    fleet::ShipDesignId,
    galaxy::SystemId,
    state::GameState,
};

/// Generiert pro Runde gültige, deterministische `GameCommand`s für eine KI-Fraktion
/// (Forschung, Kolonie-Bau, Schiffsbau, Erkundung & Kolonisierung).
#[must_use]
pub fn generate_ai_commands(
    state: &GameState,
    db: &GameDatabase,
    empire_id: EmpireId,
) -> Vec<GameCommand> {
    let mut commands = Vec::new();
    let Some(ai_empire) = state.empire_by_id(empire_id) else {
        return commands;
    };

    // 1. Forschung: Günstigste verfügbare Technologie wählen, falls keine aktiv ist.
    if ai_empire.research.active_tech.is_none() {
        if let Some(best_tech) = db
            .techs
            .iter()
            .filter(|t| ai_empire.research.can_research(t, db))
            .min_by_key(|t| t.cost)
        {
            commands.push(GameCommand::SelectResearch {
                tech_id: best_tech.id.clone(),
            });
        }
    }

    let ai_colonies_count = state
        .colonies
        .iter()
        .filter(|c| c.owner == empire_id)
        .count();
    let ai_fleets_count = state.fleets.iter().filter(|f| f.owner == empire_id).count();

    // 2. Kolonie-Bauqueue: Leere Bauqueues mit Gebäuden oder Schiffen befüllen.
    let mut queued_ships = 0_usize;
    for colony in state.colonies.iter().filter(|c| c.owner == empire_id) {
        if !colony.build_queue.is_empty() {
            continue;
        }

        // Bevorzugt günstige Wirtschafts-/Forschungsgebäude bauen.
        let next_building = db
            .buildings
            .iter()
            .filter(|b| {
                b.required_tech
                    .as_ref()
                    .is_none_or(|req| ai_empire.research.is_unlocked(req))
                    && !colony.buildings.contains(&b.id)
                    && !colony
                        .build_queue
                        .iter()
                        .any(|q| matches!(&q.target, BuildTarget::Building(id) if id == &b.id))
            })
            .min_by_key(|b| b.cost);

        if let Some(building) = next_building {
            commands.push(GameCommand::QueueBuilding {
                colony_id: colony.id,
                building_id: building.id.clone(),
            });
        } else if ai_fleets_count + queued_ships < 4 {
            let design_id = if ai_colonies_count < 3 {
                ShipDesignId(2)
            } else {
                ShipDesignId(1)
            };
            if state.ship_design(design_id).is_some() {
                queued_ships += 1;
                commands.push(GameCommand::QueueShip {
                    colony_id: colony.id,
                    design_id,
                });
            }
        }
    }

    // 3. Flottenbewegung, Erkundung & Kolonisierung.
    let explored = state
        .ai_explored_systems
        .get(&empire_id)
        .cloned()
        .unwrap_or_default();
    let mut claimed_targets: BTreeSet<SystemId> = BTreeSet::new();
    let mut claimed_planets = BTreeSet::new();

    for fleet in state.fleets.iter().filter(|f| f.owner == empire_id) {
        let Some(origin_id) = fleet.orbiting_system() else {
            continue;
        };
        let Some(origin_sys) = state.galaxy.system(origin_id) else {
            continue;
        };

        if fleet.can_colonize() {
            // Prüfen, ob im aktuellen System ein unbewohnter Planet liegt.
            let local_planet = origin_sys.planets.iter().find(|p| {
                state.colony_on_planet(p.id).is_none() && !claimed_planets.contains(&p.id)
            });

            if let Some(planet) = local_planet {
                claimed_planets.insert(planet.id);
                commands.push(GameCommand::ColonizePlanet {
                    fleet_id: fleet.id,
                    planet_id: planet.id,
                });
                continue;
            }

            // Sonst zum nächsten erkundeten System mit freiem Planeten fliegen.
            let target = state
                .galaxy
                .systems
                .iter()
                .filter(|s| {
                    s.id != origin_id
                        && explored.contains(&s.id)
                        && !claimed_targets.contains(&s.id)
                        && state.is_system_in_fuel_range(fleet.owner, s.id)
                        && s.planets
                            .iter()
                            .any(|p| state.colony_on_planet(p.id).is_none())
                })
                .min_by(|a, b| {
                    let da = (a.x - origin_sys.x).hypot(a.y - origin_sys.y);
                    let db = (b.x - origin_sys.x).hypot(b.y - origin_sys.y);
                    da.total_cmp(&db)
                });

            if let Some(dest) = target {
                claimed_targets.insert(dest.id);
                commands.push(GameCommand::MoveFleet {
                    fleet_id: fleet.id,
                    target_system: dest.id,
                });
            }
        } else {
            // Aufklärer / Kampfschiffe erkunden das nächste noch unerforschte System.
            let target = state
                .galaxy
                .systems
                .iter()
                .filter(|s| {
                    s.id != origin_id
                        && !explored.contains(&s.id)
                        && !claimed_targets.contains(&s.id)
                        && state.is_system_in_fuel_range(fleet.owner, s.id)
                })
                .min_by(|a, b| {
                    let da = (a.x - origin_sys.x).hypot(a.y - origin_sys.y);
                    let db = (b.x - origin_sys.x).hypot(b.y - origin_sys.y);
                    da.total_cmp(&db)
                });

            if let Some(dest) = target {
                claimed_targets.insert(dest.id);
                commands.push(GameCommand::MoveFleet {
                    fleet_id: fleet.id,
                    target_system: dest.id,
                });
            }
        }
    }

    commands
}

#[cfg(test)]
mod tests {
    use crate::{
        GameCommand, GameEngine, GameError, GameEvent, TechId, VictoryKind, AI_EMPIRE_ID,
    };

    fn test_engine(seed: u64) -> GameEngine {
        GameEngine::new(seed).expect("Eingebettete Spieldaten müssen valide sein")
    }

    #[test]
    fn ai_runs_multiple_turns_deterministically_and_progresses() {
        let mut engine_a = test_engine(42);
        let mut engine_b = test_engine(42);

        for _ in 0..8 {
            let ev_a = engine_a.execute(GameCommand::EndTurn).expect("Turn A");
            let ev_b = engine_b.execute(GameCommand::EndTurn).expect("Turn B");
            assert_eq!(ev_a, ev_b);
        }

        assert_eq!(engine_a.state(), engine_b.state());

        let ai = engine_a
            .state()
            .empire_by_id(AI_EMPIRE_ID)
            .expect("KI-Fraktion muss existieren");
        assert!(
            ai.research.active_tech.is_some() || !ai.research.unlocked_techs.is_empty(),
            "KI muss Forschung gestartet oder abgeschlossen haben"
        );

        let ai_colonies = engine_a
            .state()
            .colonies
            .iter()
            .filter(|c| c.owner == AI_EMPIRE_ID)
            .count();
        assert!(
            ai_colonies >= 1,
            "KI muss mindestens ihre Heimatkolonie betreiben"
        );
    }

    #[test]
    fn save_and_load_roundtrip_preserves_exact_game_state() {
        let mut engine = test_engine(12345);
        engine
            .execute(GameCommand::SelectResearch {
                tech_id: TechId("nuclear_drive".to_string()),
            })
            .expect("Tech wählen");
        engine.execute(GameCommand::EndTurn).expect("Runde 1");
        engine.execute(GameCommand::EndTurn).expect("Runde 2");

        let saved_ron = engine.save_to_ron().expect("Serialisierung muss klappen");
        let expected_state = engine.state().clone();

        let mut restored = test_engine(999);
        let events = restored
            .execute(GameCommand::LoadGame {
                serialized_state: saved_ron,
            })
            .expect("Deserialisierung muss klappen");

        assert_eq!(
            events,
            vec![GameEvent::GameLoaded {
                turn: expected_state.turn,
                seed: expected_state.seed,
            }]
        );
        assert_eq!(restored.state(), &expected_state);

        // Ungültiger Spielstand wird sauber abgewiesen.
        let err = restored.execute(GameCommand::LoadGame {
            serialized_state: "kein gültiges RON {{{".to_string(),
        });
        assert!(matches!(err, Err(GameError::InvalidCommand(_))));
    }

    #[test]
    fn technology_victory_triggers_when_all_techs_are_researched() {
        let mut engine = test_engine(42);
        let colony_id = engine.state().colonies[0].id;
        let pop = engine.state().colonies[0].population;

        // Alle verfügbaren Techs nacheinander erforschen (mit beschleunigtem Forschungsfokus).
        engine
            .execute(GameCommand::SetColonyFocus {
                colony_id,
                farmers: pop / 2,
                workers: 0,
                scientists: pop - (pop / 2),
            })
            .expect("Fokus setzen");

        // Alle Techs bis auf eine per Save/Load-State freischalten, um Tech-Sieg sauber zu testen.
        let mut state = engine.state().clone();
        let all_techs: Vec<TechId> = engine.db().techs.iter().map(|t| t.id.clone()).collect();
        let last_tech = all_techs.last().cloned().expect("Mindestens 1 Tech");
        for tech_id in &all_techs[..all_techs.len() - 1] {
            state.empire.research.unlocked_techs.insert(tech_id.clone());
        }
        state.empire.research.active_tech = Some(last_tech.clone());
        let last_cost = engine.db().tech(&last_tech).expect("Tech def").cost;
        state.empire.research.progress = last_cost - 1;

        let ron = ron::to_string(&state).expect("State serialisieren");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("State laden");

        let events = engine.execute(GameCommand::EndTurn).expect("Final Turn");
        assert!(events.iter().any(|e| matches!(
            e,
            GameEvent::GameEnded { result }
                if result.winner == engine.state().empire.id
                    && result.kind == VictoryKind::Technology
        )));
        assert!(engine.state().game_result.is_some());

        // Nach Spielende ist EndTurn gesperrt.
        assert!(matches!(
            engine.execute(GameCommand::EndTurn),
            Err(GameError::InvalidCommand(_))
        ));
    }
}
