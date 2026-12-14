use crate::{
    CombatOutcome, FleetId, GameCommand, GameEngine, GameError, GameEvent, HullId,
    ShipDesignId, WeaponId, PIRATE_EMPIRE_ID,
};

fn test_engine(seed: u64) -> GameEngine {
    GameEngine::new(seed).expect("Eingebettete Spieldaten müssen valide sein")
}

#[test]
fn ship_design_validation_checks_space_power_and_tech() {
    let mut engine = test_engine(42);

    // Zu viel Energie/Platz auf scout_hull (space 20, power 12): 4x laser_cannon = space 20, power 16 > 12.
    let err_power = engine.execute(GameCommand::SaveShipDesign {
        name: "Überladen".to_string(),
        hull_id: HullId("scout_hull".to_string()),
        weapons: vec![
            WeaponId("laser_cannon".to_string()),
            WeaponId("laser_cannon".to_string()),
            WeaponId("laser_cannon".to_string()),
            WeaponId("laser_cannon".to_string()),
        ],
        systems: Vec::new(),
    });
    assert!(matches!(err_power, Err(GameError::InvalidCommand(_))));

    // Gesperrter Rumpf (frigate_hull benötigt orbital_construction).
    let err_tech = engine.execute(GameCommand::SaveShipDesign {
        name: "Gesperrte Fregatte".to_string(),
        hull_id: HullId("frigate_hull".to_string()),
        weapons: vec![WeaponId("laser_cannon".to_string())],
        systems: Vec::new(),
    });
    assert!(matches!(err_tech, Err(GameError::InvalidCommand(_))));

    // Gültiges Design: scout_hull mit 2x laser_cannon (space 10/20, power 8/12).
    let events = engine
        .execute(GameCommand::SaveShipDesign {
            name: "Abfangjäger".to_string(),
            hull_id: HullId("scout_hull".to_string()),
            weapons: vec![
                WeaponId("laser_cannon".to_string()),
                WeaponId("laser_cannon".to_string()),
            ],
            systems: Vec::new(),
        })
        .expect("Gültiges Design muss speicherbar sein");

    assert!(matches!(
        events.as_slice(),
        [GameEvent::ShipDesignSaved { design_id: ShipDesignId(5), .. }]
    ));
    let saved = engine
        .state()
        .ship_design(ShipDesignId(5))
        .expect("Gespeichertes Design muss im State existieren");
    assert_eq!(saved.attack, 8);
    assert_eq!(saved.cost, 50);
}

#[test]
fn colony_builds_custom_ship_and_spawns_fleet_in_orbit() {
    let mut engine = test_engine(42);
    let colony_id = engine.state().colonies[0].id;
    let pop = engine.state().colonies[0].population;

    // Arbeiter maximieren für schnellen Schiffsbau.
    engine
        .execute(GameCommand::SetColonyFocus {
            colony_id,
            farmers: pop / 2,
            workers: pop - (pop / 2),
            scientists: 0,
        })
        .expect("Fokus setzen");

    engine
        .execute(GameCommand::SaveShipDesign {
            name: "Korvette I".to_string(),
            hull_id: HullId("scout_hull".to_string()),
            weapons: vec![WeaponId("missile_rack".to_string())],
            systems: Vec::new(),
        })
        .expect("Design speichern");

    let design_id = ShipDesignId(3);
    let player_id = engine.state().empire.id;
    let fleet_count_before = engine
        .state()
        .fleets
        .iter()
        .filter(|f| f.owner == player_id)
        .count();

    engine
        .execute(GameCommand::QueueShip {
            colony_id,
            design_id,
        })
        .expect("Schiff in Bauqueue einreihen");

    let mut built_event = None;
    for _ in 0..20 {
        let events = engine.execute(GameCommand::EndTurn).expect("EndTurn");
        for ev in events {
            if matches!(ev, GameEvent::ShipBuilt { design_id: d, .. } if d == design_id) {
                built_event = Some(ev);
                break;
            }
        }
        if built_event.is_some() {
            break;
        }
    }

    assert!(
        built_event.is_some(),
        "GameEvent::ShipBuilt muss bei Fertigstellung ausgelöst werden"
    );
    let fleet_count_after = engine
        .state()
        .fleets
        .iter()
        .filter(|f| f.owner == player_id)
        .count();
    assert_eq!(fleet_count_after, fleet_count_before + 1);
}

#[test]
fn space_combat_is_deterministic_and_produces_combat_report() {
    let mut engine_a = test_engine(42);
    let mut engine_b = test_engine(42);

    // Ein erreichbares Piratensystem finden.
    let pirate_system = engine_a
        .state()
        .fleets
        .iter()
        .filter(|f| f.owner == PIRATE_EMPIRE_ID)
        .filter_map(|f| f.orbiting_system())
        .find(|&sid| engine_a.is_system_in_player_fuel_range(sid))
        .expect("Galaxie muss mindestens ein erreichbares Piraten-Wächtersystem enthalten");

    // Scout-Flotte (FleetId 1) in beiden Engines zum Piratensystem schicken.
    engine_a
        .execute(GameCommand::MoveFleet {
            fleet_id: FleetId(1),
            target_system: pirate_system,
        })
        .expect("Move A");
    engine_b
        .execute(GameCommand::MoveFleet {
            fleet_id: FleetId(1),
            target_system: pirate_system,
        })
        .expect("Move B");

    let mut combat_seen = false;
    for _ in 0..40 {
        let ev_a = engine_a.execute(GameCommand::EndTurn).expect("Turn A");
        let ev_b = engine_b.execute(GameCommand::EndTurn).expect("Turn B");
        assert_eq!(ev_a, ev_b);

        if ev_a
            .iter()
            .any(|e| matches!(e, GameEvent::CombatResolved { .. }))
        {
            combat_seen = true;
            break;
        }

        // Eventuelle Pflicht-Events auf beiden Engines identisch auflösen.
        if let Some(active) = engine_a.state().pending_events.first().cloned() {
            engine_a
                .execute(GameCommand::ResolveEvent {
                    active_id: active.id,
                    choice_index: 0,
                })
                .expect("Resolve A");
            engine_b
                .execute(GameCommand::ResolveEvent {
                    active_id: active.id,
                    choice_index: 0,
                })
                .expect("Resolve B");
        }
    }

    assert!(combat_seen, "Raumkampf muss bei Ankunft im Piratensystem stattfinden");
    assert_eq!(engine_a.state().combat_reports, engine_b.state().combat_reports);
    let report = engine_a
        .state()
        .combat_reports
        .last()
        .expect("Kampfbericht muss gespeichert sein");
    assert!(!report.rounds.is_empty());
    assert_eq!(report.system_id, pirate_system);
    // Einzelner Scout (10 HP, 4 ATK) verliert gegen Piraten-Jäger (14 HP, 5 ATK).
    assert_eq!(report.outcome, CombatOutcome::DefenderVictory);
}

#[test]
fn ship_subsystems_refit_and_combat_bonuses_work() {
    use crate::ShipSystemId;

    let mut engine = test_engine(42);
    // Doppelter Shield-Slot muss abgelehnt werden.
    assert!(engine
        .execute(GameCommand::SaveShipDesign {
            name: "Doppelschild".to_string(),
            hull_id: HullId("scout_hull".to_string()),
            weapons: vec![WeaponId("laser_cannon".to_string())],
            systems: vec![
                ShipSystemId("deflector_shield".to_string()),
                ShipSystemId("deflector_shield".to_string()),
            ],
        })
        .is_err());

    // Gültiges Upgrade-Design für scout_hull: 2x Laser (10 space, 8 power) + Deflektor (4, 3) + Titan (3, 0) + Treibstoffzelle (3, 0) = 20/20 space, 11/12 power.
    engine
        .execute(GameCommand::SaveShipDesign {
            name: "Aufklärer Mk II".to_string(),
            hull_id: HullId("scout_hull".to_string()),
            weapons: vec![
                WeaponId("laser_cannon".to_string()),
                WeaponId("laser_cannon".to_string()),
            ],
            systems: vec![
                ShipSystemId("deflector_shield".to_string()),
                ShipSystemId("titanium_armor".to_string()),
                ShipSystemId("standard_fuel_cells".to_string()),
            ],
        })
        .expect("Subsystem-Design speichern");

    let new_design_id = ShipDesignId(5);
    let design = engine.state().ship_design(new_design_id).expect("Design");
    assert_eq!(design.shields, 5);
    assert_eq!(design.armor, 2);
    assert!(design.fuel_range_bonus > 100.0);

    // Start-Scout per Refit auf Mk II aufrüsten.
    let scout_ship_id = engine.state().fleet(FleetId(1)).expect("Fleet 1").ships[0].id;
    let credits_before = engine.state().empire.credits;
    let refit_events = engine
        .execute(GameCommand::RefitShip {
            fleet_id: FleetId(1),
            ship_id: scout_ship_id,
            new_design_id,
        })
        .expect("Refit muss im Heimatorbit klappen");
    assert!(refit_events
        .iter()
        .any(|e| matches!(e, GameEvent::ShipRefitted { .. })));
    assert!(engine.state().empire.credits < credits_before);

    let upgraded = &engine.state().fleet(FleetId(1)).expect("Fleet 1").ships[0];
    assert_eq!(upgraded.shields, 5);
    assert_eq!(upgraded.armor, 2);
    assert_eq!(upgraded.attack, 8);

    // Der aufgerüstete Scout besiegt nun den Piraten-Jäger!
    let pirate_system = engine
        .state()
        .fleets
        .iter()
        .filter(|f| f.owner == PIRATE_EMPIRE_ID)
        .filter_map(|f| f.orbiting_system())
        .find(|&sid| engine.is_system_in_player_fuel_range(sid))
        .expect("Erreichbares Piratensystem");
    engine
        .execute(GameCommand::MoveFleet {
            fleet_id: FleetId(1),
            target_system: pirate_system,
        })
        .expect("Move");

    let mut outcome = None;
    for _ in 0..40 {
        while let Some(active) = engine.state().pending_events.first().cloned() {
            engine
                .execute(GameCommand::ResolveEvent {
                    active_id: active.id,
                    choice_index: 0,
                })
                .expect("Resolve");
        }
        let evs = engine.execute(GameCommand::EndTurn).expect("Turn");
        for ev in evs {
            if let GameEvent::CombatResolved { outcome: o, .. } = ev {
                outcome = Some(o);
            }
        }
        if outcome.is_some() {
            break;
        }
    }
    assert_eq!(
        outcome,
        Some(CombatOutcome::AttackerVictory),
        "Mit Schilden & Panzerung ausgerüsteter Scout Mk II muss Piraten-Jäger besiegen"
    );
}

#[test]
fn orion_system_guardian_nebulae_and_wormholes_work_deterministically() {
    use crate::{Biome, MineralRichness, PlanetSize, Ship, ShipId, GUARDIAN_EMPIRE_ID};

    let mut engine = test_engine(42);
    let galaxy = &engine.state().galaxy;
    assert!(!galaxy.nebulae.is_empty(), "Galaxie muss Nebel enthalten");
    assert!(!galaxy.wormholes.is_empty(), "Galaxie muss Wurmlöcher enthalten");

    let orion = galaxy
        .systems
        .iter()
        .find(|s| s.is_orion)
        .expect("Orion-System muss existieren");
    assert_eq!(orion.name, "Orion");
    assert_eq!(orion.planets[0].size, PlanetSize::Huge);
    assert_eq!(orion.planets[0].biome, Biome::Gaia);
    assert_eq!(orion.planets[0].minerals, MineralRichness::UltraRich);
    let orion_id = orion.id;

    // Orion-Wächter-Flotte muss im Orbit von Orion stehen.
    assert!(engine
        .state()
        .fleets
        .iter()
        .any(|f| f.owner == GUARDIAN_EMPIRE_ID && f.orbiting_system() == Some(orion_id)));

    // Wurmloch-Sprung dauert immer genau 1 Runde.
    let wh = engine.state().galaxy.wormholes[0];
    let mut state = engine.state().clone();
    let wh_fleet_id = FleetId(state.next_fleet_id);
    state.next_fleet_id += 1;
    state.fleets.push(crate::Fleet {
        id: wh_fleet_id,
        owner: state.empire.id,
        name: "Wurmloch-Späher".to_string(),
        ships: vec![Ship::new_scout(ShipId(state.next_ship_id))],
        status: crate::FleetStatus::Orbiting(wh.from),
    });
    state.next_ship_id += 1;

    // Starke Spieler-Flotte bei Orion platzieren, um den Wächter zu besiegen.
    let armada_id = FleetId(state.next_fleet_id);
    state.next_fleet_id += 1;
    let mut dreadnoughts = Vec::new();
    for _ in 0..4 {
        let mut s = Ship::new_scout(ShipId(state.next_ship_id));
        state.next_ship_id += 1;
        s.max_hp = 100;
        s.current_hp = 100;
        s.attack = 35;
        s.shields = 20;
        s.armor = 5;
        s.hit_chance_bonus = 25;
        dreadnoughts.push(s);
    }
    state.fleets.push(crate::Fleet {
        id: armada_id,
        owner: state.empire.id,
        name: "Orion-Armada".to_string(),
        ships: dreadnoughts,
        status: crate::FleetStatus::Orbiting(orion_id),
    });

    let ron = ron::to_string(&state).expect("Ser");
    engine
        .execute(GameCommand::LoadGame {
            serialized_state: ron,
        })
        .expect("Load");

    let move_ev = engine
        .execute(GameCommand::MoveFleet {
            fleet_id: wh_fleet_id,
            target_system: wh.to,
        })
        .expect("Wurmloch-Flug");
    assert!(move_ev.iter().any(|e| matches!(
        e,
        GameEvent::FleetDeparted { turns: 1, .. }
    )));

    let credits_before = engine.state().empire.credits;
    let turn_ev = engine.execute(GameCommand::EndTurn).expect("Orion-Kampf");
    assert!(turn_ev.iter().any(|e| matches!(
        e,
        GameEvent::OrionGuardianDefeated {
            bonus_tech: Some(_),
            bonus_credits: 300,
        }
    )));
    assert!(engine.state().orion_defeated);
    assert!(engine.state().empire.credits >= credits_before + 250);
}

#[test]
fn capital_ships_and_doom_star_design_validate_space_power_and_cost() {
    use crate::{ShipSystemId, TechId};

    let mut engine = test_engine(42);
    let mut state = engine.state().clone();
    state
        .empire
        .research
        .unlock_external(TechId("zero_point_cells".to_string()));
    state
        .empire
        .research
        .unlock_external(TechId("phase_shields".to_string()));
    let ron = ron::to_string(&state).expect("Ser");
    engine
        .execute(GameCommand::LoadGame {
            serialized_state: ron,
        })
        .expect("Load");

    let weapons = vec![
        WeaponId("stellar_converter".to_string()),
        WeaponId("stellar_converter".to_string()),
    ];
    let systems = vec![
        ShipSystemId("phase_barrier".to_string()),
        ShipSystemId("damper_field".to_string()),
    ];

    let preview = engine
        .preview_ship_design(
            "Todesstern Alpha",
            &HullId("doom_star_hull".to_string()),
            &weapons,
            &systems,
        )
        .expect("Preview");
    assert!(preview.validation_error.is_none());
    assert_eq!(preview.max_hp, 400);
    assert_eq!(preview.attack, 130);
    assert_eq!(preview.shields, 38);
    assert_eq!(preview.armor, 8);
    assert!(preview.space_used <= preview.space_max);

    engine
        .execute(GameCommand::SaveShipDesign {
            name: "Todesstern Alpha".to_string(),
            hull_id: HullId("doom_star_hull".to_string()),
            weapons,
            systems,
        })
        .expect("Doom Star speichern");
}
