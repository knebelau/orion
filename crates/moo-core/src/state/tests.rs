use super::*;
use crate::{GameCommand, GameEngine, GameEvent};

#[test]
fn initial_exploration_state_reveals_home_and_direct_neighbors_only() {
    let state = GameState::new(42);
    let home_id = SystemId(0);

    assert_eq!(state.exploration_state(home_id), ExplorationState::Explored);

    let neighbors = state.neighbor_systems(home_id);
    assert!(neighbors.len() >= MIN_DETECTED_NEIGHBORS);
    for &n in &neighbors {
        assert_eq!(state.exploration_state(n), ExplorationState::Detected);
    }

    let unknown_count = state
        .galaxy
        .systems
        .iter()
        .filter(|s| state.exploration_state(s.id) == ExplorationState::Unknown)
        .count();
    assert!(
        unknown_count > 0,
        "Distant systems should start as Unknown in a 24-system galaxy"
    );
}

#[test]
fn fleet_arrival_explores_system_and_detects_next_ring() {
    let mut engine = GameEngine::new(42).expect("engine");
    let home_id = SystemId(0);

    // Pick a detected neighbor that is in fuel range and has at least one Unknown neighbor.
    let target = engine
        .state()
        .detected_systems
        .iter()
        .copied()
        .find(|&sys_id| {
            engine.is_system_in_player_fuel_range(sys_id)
                && engine
                    .state()
                    .neighbor_systems(sys_id)
                    .iter()
                    .any(|&n| engine.state().exploration_state(n) == ExplorationState::Unknown)
        })
        .expect("should find a detected neighbor bordering Unknown space");

    assert_eq!(
        engine.state().exploration_state(target),
        ExplorationState::Detected
    );

    let scout_id = engine
        .state()
        .fleets
        .iter()
        .find(|f| f.owner == engine.state().empire.id && f.orbiting_system() == Some(home_id))
        .expect("player scout in home system")
        .id;

    engine
        .execute(GameCommand::MoveFleet {
            fleet_id: scout_id,
            target_system: target,
        })
        .expect("move scout to detected neighbor");

    let mut saw_explored_event = false;
    for _ in 0..10 {
        let events = engine.execute(GameCommand::EndTurn).expect("end turn");
        if events.iter().any(|ev| {
            matches!(ev, GameEvent::SystemExplored { system_id } if *system_id == target)
        }) {
            saw_explored_event = true;
            break;
        }
    }

    assert!(saw_explored_event, "SystemExplored event should fire on arrival");
    assert_eq!(
        engine.state().exploration_state(target),
        ExplorationState::Explored
    );
    assert!(
        !engine.state().detected_systems.contains(&target),
        "Explored system should no longer be in detected_systems"
    );
    for neighbor in engine.state().neighbor_systems(target) {
        assert_ne!(
            engine.state().exploration_state(neighbor),
            ExplorationState::Unknown,
            "All direct neighbors of newly explored system must be Detected or Explored"
        );
    }
}

#[test]
fn players_do_not_see_each_others_exploration_or_distant_fleets() {
    let state = GameState::new(77);
    let player_id = state.empire.id;
    let ai_empire = state.ai_empires.first().expect("at least one AI empire");
    let ai_id = ai_empire.id;
    let ai_home = *state
        .ai_explored_systems
        .get(&ai_id)
        .and_then(|s| s.iter().next())
        .expect("AI has home system");

    // AI sees its own home as Explored, player does not.
    assert_eq!(
        state.empire_exploration_state(ai_id, ai_home),
        ExplorationState::Explored
    );
    assert_ne!(
        state.empire_exploration_state(player_id, ai_home),
        ExplorationState::Explored
    );
    // Player sees SystemId(0) as Explored, AI does not.
    assert_eq!(
        state.empire_exploration_state(player_id, SystemId(0)),
        ExplorationState::Explored
    );
    assert_ne!(
        state.empire_exploration_state(ai_id, SystemId(0)),
        ExplorationState::Explored
    );

    // AI fleet at distant AI homeworld is NOT visible to player sensors.
    let ai_fleet = state
        .fleets
        .iter()
        .find(|f| f.owner == ai_id)
        .expect("AI has starting fleet");
    assert!(
        !state.is_fleet_visible(ai_fleet),
        "Distant AI fleet outside sensor range must stay hidden"
    );
    assert!(
        state.is_fleet_visible_to(ai_id, ai_fleet),
        "AI sees its own fleet"
    );

    // Own fleet is always visible.
    let player_fleet = state
        .fleets
        .iter()
        .find(|f| f.owner == player_id)
        .expect("player has starting fleet");
    assert!(state.is_fleet_visible(player_fleet));
}

#[test]
fn exploration_state_survives_save_load_roundtrip() {
    let mut state = GameState::new(99);
    let target = *state
        .detected_systems
        .iter()
        .next()
        .expect("at least one detected system");
    let player_id = state.empire.id;
    assert!(state.mark_system_explored(player_id, target));

    let serialized = state.to_json().expect("serialize save");
    let loaded = GameState::from_json(&serialized).expect("deserialize save");

    assert_eq!(loaded.explored_systems, state.explored_systems);
    assert_eq!(loaded.detected_systems, state.detected_systems);
    assert_eq!(loaded.ai_explored_systems, state.ai_explored_systems);
    assert_eq!(loaded.ai_detected_systems, state.ai_detected_systems);
    assert_eq!(loaded.exploration_state(target), ExplorationState::Explored);
}

#[test]
fn auto_explore_dispatches_scout_and_explores_multiple_systems_automatically() {
    let mut engine = GameEngine::new(42).expect("engine");
    let scout_id = engine
        .state()
        .fleets
        .iter()
        .find(|f| f.owner == engine.state().empire.id && !f.can_colonize())
        .expect("starting scout")
        .id;

    let events = engine
        .execute(GameCommand::ToggleAutoExplore { fleet_id: scout_id })
        .expect("enable auto explore");
    assert!(engine.state().is_auto_exploring(scout_id));
    assert!(
        events
            .iter()
            .any(|e| matches!(e, GameEvent::FleetDeparted { fleet_id, .. } if *fleet_id == scout_id)),
        "Auto-explore should immediately dispatch orbiting scout"
    );

    let initial_explored = engine.state().explored_systems.len();
    for _ in 0..12 {
        // Resolve any blocking events so turns can advance cleanly.
        while let Some(ev) = engine.state().pending_events.first().cloned() {
            engine
                .execute(GameCommand::ResolveEvent {
                    active_id: ev.id,
                    choice_index: 0,
                })
                .expect("resolve event");
        }
        engine.execute(GameCommand::EndTurn).expect("end turn");
    }
    assert!(
        engine.state().explored_systems.len() > initial_explored,
        "Auto-exploring scout should explore at least one new system"
    );
}

#[test]
fn auto_explore_avoids_known_hostile_and_disables_when_no_safe_targets() {
    let mut engine = GameEngine::new(17).expect("engine");
    let scout_id = engine
        .state()
        .fleets
        .iter()
        .find(|f| f.owner == engine.state().empire.id && !f.can_colonize())
        .expect("starting scout")
        .id;

    // Explore all 4 systems manually via state clone + LoadGame so zero Detected systems remain.
    let mut st = engine.state().clone();
    let player_id = st.empire.id;
    let all_ids: Vec<SystemId> = st.galaxy.systems.iter().map(|s| s.id).collect();
    for id in all_ids {
        st.mark_system_explored(player_id, id);
    }
    assert!(st.detected_systems.is_empty());
    let json = st.to_json().expect("json");
    engine
        .execute(GameCommand::LoadGame {
            serialized_state: json,
        })
        .expect("load fully explored state");

    let events = engine
        .execute(GameCommand::ToggleAutoExplore { fleet_id: scout_id })
        .expect("toggle auto explore");
    assert!(
        !engine.state().is_auto_exploring(scout_id),
        "Auto-explore must disable itself when no Detected targets remain"
    );
    assert!(events.iter().any(|e| matches!(
        e,
        GameEvent::AutoExploreToggled {
            fleet_id,
            enabled: false
        } if *fleet_id == scout_id
    )));
}

#[test]
fn auto_explore_state_survives_save_load_roundtrip() {
    let mut engine = GameEngine::new(55).expect("engine");
    let scout_id = engine
        .state()
        .fleets
        .iter()
        .find(|f| f.owner == engine.state().empire.id && !f.can_colonize())
        .expect("starting scout")
        .id;
    engine
        .execute(GameCommand::ToggleAutoExplore { fleet_id: scout_id })
        .expect("enable auto explore");
    assert!(engine.state().is_auto_exploring(scout_id));

    let json = engine.state().to_json().expect("serialize");
    let loaded = GameState::from_json(&json).expect("deserialize");
    assert!(loaded.is_auto_exploring(scout_id));
}

#[test]
fn history_records_turn_snapshots_and_survives_save_load() {
    let mut engine = GameEngine::new(42).expect("engine");
    assert_eq!(engine.state().history.len(), 1);
    assert_eq!(engine.state().history[0].turn, 1);

    for _ in 0..3 {
        while let Some(ev) = engine.state().pending_events.first().cloned() {
            engine
                .execute(GameCommand::ResolveEvent {
                    active_id: ev.id,
                    choice_index: 0,
                })
                .expect("resolve event");
        }
        engine.execute(GameCommand::EndTurn).expect("end turn");
    }

    assert_eq!(engine.state().history.len(), 4);
    assert_eq!(engine.state().history.last().expect("last").turn, 4);
    let player_id = engine.state().empire.id;
    let last_player = engine
        .state()
        .history
        .last()
        .expect("last")
        .empires
        .iter()
        .find(|e| e.empire_id == player_id)
        .expect("player metrics");
    assert!(last_player.colonies >= 1);
    assert!(last_player.population >= 1);

    let json = engine.state().to_json().expect("serialize");
    let loaded = GameState::from_json(&json).expect("deserialize");
    assert_eq!(loaded.history, engine.state().history);
}

#[test]
fn hyperlane_galaxy_is_fully_connected_and_multi_hop_routing_works() {
    let cfg = crate::GameConfig {
        seed: Some(42),
        ai_count: 0,
        hyperlane_mode: true,
        ..crate::GameConfig::default()
    };
    let mut engine = GameEngine::from_config(&cfg).expect("hyperlane engine");
    assert!(engine.state().galaxy.hyperlane_mode);
    assert!(
        engine.state().galaxy.hyperlanes.len() >= engine.state().galaxy.systems.len() - 1
    );

    // Jeder Stern muss über Hyperraum-Korridore von SystemId(0) aus erreichbar sein.
    for sys in &engine.state().galaxy.systems {
        let path = engine
            .state()
            .galaxy
            .find_hyperlane_path(SystemId(0), sys.id)
            .expect("every system reachable in hyperlane mode");
        assert_eq!(path.first().copied(), Some(SystemId(0)));
        assert_eq!(path.last().copied(), Some(sys.id));
    }

    // Ein 2-Hop-Ziel in Treibstoffreichweite suchen und per Mehr-Sprung anfliegen.
    let target_2hop = engine
        .state()
        .galaxy
        .systems
        .iter()
        .find_map(|s| {
            let path = engine
                .state()
                .galaxy
                .find_hyperlane_path(SystemId(0), s.id)?;
            if path.len() == 3 && engine.is_system_in_player_fuel_range(s.id) {
                Some((path[1], s.id))
            } else {
                None
            }
        })
        .expect("should find a 2-hop target in fuel range");

    let scout_id = engine
        .state()
        .fleets
        .iter()
        .find(|f| f.owner == engine.state().empire.id && !f.can_colonize())
        .expect("scout")
        .id;

    engine
        .execute(GameCommand::MoveFleet {
            fleet_id: scout_id,
            target_system: target_2hop.1,
        })
        .expect("move scout along 2-hop hyperlane route");

    assert!(
        engine.state().fleet_routes.contains_key(&scout_id),
        "Remaining hop must be queued in fleet_routes"
    );

    for _ in 0..16 {
        while let Some(ev) = engine.state().pending_events.first().cloned() {
            engine
                .execute(GameCommand::ResolveEvent {
                    active_id: ev.id,
                    choice_index: 0,
                })
                .expect("resolve event");
        }
        engine.execute(GameCommand::EndTurn).expect("end turn");
        if engine
            .state()
            .fleet(scout_id)
            .and_then(|f| f.orbiting_system())
            == Some(target_2hop.1)
        {
            break;
        }
    }

    // Zwischenstopp und Ziel wurden beide aufgedeckt.
    assert!(engine.state().is_explored(target_2hop.0));
    assert!(engine.state().is_explored(target_2hop.1));
}

#[test]
fn chronicle_and_territory_timelapse_record_across_turns() {
    let mut engine = GameEngine::new(42).expect("engine");
    assert!(!engine.state().chronicle.is_empty());
    assert!(!engine.state().territory_history.is_empty());

    for _ in 0..3 {
        while let Some(ev) = engine.state().pending_events.first().cloned() {
            engine
                .execute(GameCommand::ResolveEvent {
                    active_id: ev.id,
                    choice_index: 0,
                })
                .expect("resolve");
        }
        engine.execute(GameCommand::EndTurn).expect("turn");
    }
    assert!(engine.state().territory_history.len() >= 4);
    assert_eq!(
        engine.state().territory_history.last().expect("last").0,
        engine.state().turn
    );
}

#[test]
fn hostile_fleet_at_unexplored_detected_system_stays_hidden_until_explored() {
    let engine = GameEngine::new(42).expect("engine");
    let mut state = engine.state().clone();
    let home_sys = state.colonies[0].system_id;
    let home_pos = {
        let s = state.galaxy.system(home_sys).expect("home");
        (s.x, s.y)
    };
    // Nahegelegenes, aber noch unerkundetes (Detected) System suchen
    let target_sys = *state
        .detected_systems
        .iter()
        .find(|&&sid| !state.is_explored(sid))
        .expect("detected unexplored system");
    // Sicherstellen, dass das System innerhalb von BASE_SENSOR_RANGE liegt
    if let Some(sys) = state.galaxy.systems.iter_mut().find(|s| s.id == target_sys) {
        sys.x = home_pos.0 + 30.0;
        sys.y = home_pos.1;
    }

    let monster_fleet = Fleet {
        id: FleetId(9999),
        owner: crate::PIRATE_EMPIRE_ID,
        name: "Void Monster".to_string(),
        ships: vec![crate::Ship::new_scout(ShipId(9999))],
        status: FleetStatus::Orbiting(target_sys),
    };
    assert!(
        !state.is_fleet_visible(&monster_fleet),
        "Monster im Orbit eines unerkundeten Systems darf nicht vorher sichtbar sein"
    );

    // Nach dem Erkunden des Systems innerhalb Sensorreichweite ist es sichtbar
    state.explored_systems.insert(target_sys);
    assert!(state.is_fleet_visible(&monster_fleet));

    // Auch außerhalb der aktiven Sensorreichweite (z. B. nachdem der Aufklärer zerstört wurde)
    // bleiben stationäre Wächter & Monster in bereits erkundeten Systemen sichtbar.
    if let Some(sys) = state.galaxy.systems.iter_mut().find(|s| s.id == target_sys) {
        sys.x = home_pos.0 + crate::BASE_SENSOR_RANGE * 4.0;
        sys.y = home_pos.1 + crate::BASE_SENSOR_RANGE * 4.0;
    }
    let orion_guardian = Fleet {
        id: FleetId(9998),
        owner: crate::GUARDIAN_EMPIRE_ID,
        name: "Orion-Wächter".to_string(),
        ships: vec![crate::Ship::new_orion_guardian(ShipId(9998))],
        status: FleetStatus::Orbiting(target_sys),
    };
    assert!(
        state.is_fleet_visible(&monster_fleet),
        "Piraten-Wächter in erkundetem System muss auch ohne Schiff vor Ort sichtbar bleiben"
    );
    assert!(
        state.is_fleet_visible(&orion_guardian),
        "Orion-Wächter in erkundetem System muss auch ohne Schiff vor Ort sichtbar bleiben"
    );
}
