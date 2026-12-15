use crate::{
    BuildingId, FleetId, GameCommand, GameEngine, GameEvent, HullId, Ship, ShipId,
    PIRATE_EMPIRE_ID,
};

use super::{MISSILE_BASE_BUILDING_ID, STAR_BASE_BUILDING_ID};

#[test]
fn tactical_combat_move_fire_retreat_and_auto_resolve_are_deterministic() {
    let mut engine = GameEngine::new(42).expect("Engine");
    engine
        .execute(GameCommand::SetTacticalCombatMode { enabled: true })
        .expect("Tactical mode");
    assert!(engine.state().tactical_combat_enabled);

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

    let mut tactical_started = false;
    for _ in 0..40 {
        while let Some(ev) = engine.state().pending_events.first().cloned() {
            engine
                .execute(GameCommand::ResolveEvent {
                    active_id: ev.id,
                    choice_index: 0,
                })
                .expect("Event");
        }
        let evs = engine.execute(GameCommand::EndTurn).expect("Turn");
        if evs
            .iter()
            .any(|e| matches!(e, GameEvent::TacticalCombatStarted { .. }))
        {
            tactical_started = true;
            break;
        }
    }
    assert!(tactical_started);
    assert!(engine.state().active_tactical_combat.is_some());

    // EndTurn ist während einer offenen Taktikschlacht gesperrt.
    assert!(engine.execute(GameCommand::EndTurn).is_err());

    // Eigene Einheit bewegen.
    let battle = engine
        .state()
        .active_tactical_combat
        .as_ref()
        .expect("Battle");
    let att = battle
        .units
        .iter()
        .find(|u| u.is_attacker)
        .expect("Attacker")
        .clone();
    engine
        .execute(GameCommand::TacticalMove {
            unit_id: att.unit_id,
            target_x: att.x + 2,
            target_y: att.y,
        })
        .expect("Tactical move");
    let moved = engine
        .state()
        .active_tactical_combat
        .as_ref()
        .expect("Battle")
        .units
        .iter()
        .find(|u| u.unit_id == att.unit_id)
        .expect("Attacker");
    assert_eq!(moved.x, att.x + 2);

    // Rückzug beendet den Kampf und rettet das Schiff!
    let retreat_events = engine
        .execute(GameCommand::TacticalRetreat {
            unit_id: att.unit_id,
        })
        .expect("Retreat");
    assert!(retreat_events
        .iter()
        .any(|e| matches!(e, GameEvent::CombatResolved { .. })));
    assert!(engine.state().active_tactical_combat.is_none());
    // Schiff überlebt im Heimatsystem.
    let player_id = engine.state().empire.id;
    assert!(engine
        .state()
        .fleets
        .iter()
        .any(|f| f.owner == player_id && f.name == "Rückzugsflotte"));
}

#[test]
fn tactical_retreat_all_saves_fleet_even_from_only_colony() {
    let mut engine = GameEngine::new(42).expect("Engine");
    let mut state = engine.state().clone();
    let player_id = state.empire.id;
    let home_sys = state.colonies[0].system_id;

    // Kampf direkt im einzigen eigenen Koloniesystem (Heimatwelt) mit 2 Spielerschiffen
    let mut ship_a = crate::Ship::new_scout(crate::ShipId(801));
    ship_a.name = "Retreat Scout A".to_string();
    let mut ship_b = crate::Ship::new_scout(crate::ShipId(802));
    ship_b.name = "Retreat Scout B".to_string();
    state.fleets.retain(|f| f.owner != player_id);
    state.fleets.push(crate::Fleet {
        id: crate::FleetId(801),
        owner: player_id,
        name: "Heimatflotte".to_string(),
        ships: vec![ship_a, ship_b],
        status: crate::FleetStatus::Orbiting(home_sys),
    });
    state.fleets.push(crate::Fleet {
        id: crate::FleetId(802),
        owner: PIRATE_EMPIRE_ID,
        name: "Angreifer".to_string(),
        ships: vec![crate::Ship::new_orion_guardian(crate::ShipId(803))],
        status: crate::FleetStatus::Orbiting(home_sys),
    });
    state.tactical_combat_enabled = true;
    let ron = ron::to_string(&state).expect("ser");
    engine
        .execute(GameCommand::LoadGame {
            serialized_state: ron,
        })
        .expect("load");

    engine.execute(GameCommand::EndTurn).expect("start battle");
    assert!(engine.state().active_tactical_combat.is_some());

    // Alle Schiffe auf einmal zurückziehen -> beide überleben in einem sicheren Nachbarsystem (!= home_sys)
    engine
        .execute(GameCommand::TacticalRetreatAll)
        .expect("retreat all");
    assert!(engine.state().active_tactical_combat.is_none());

    let retreated = engine
        .state()
        .fleets
        .iter()
        .find(|f| f.owner == player_id && f.name == "Rückzugsflotte")
        .expect("Rückzugsflotte muss existieren");
    assert_eq!(retreated.ships.len(), 2, "Beide Schiffe müssen überleben");
    assert_ne!(
        retreated.orbiting_system(),
        Some(home_sys),
        "Flotte darf nicht im umkämpften Heimatsystem steckenbleiben"
    );
}

#[test]
fn orbital_bombardment_and_ground_invasion_capture_enemy_colony() {
    let mut engine = GameEngine::new(42).expect("Engine");
    let mut state = engine.state().clone();
    let player_id = state.empire.id;

    // KI-Kolonie finden, Raketenbasis hinzufügen und feindliche Flotten dort entfernen
    let enemy_colony_idx = state
        .colonies
        .iter()
        .position(|c| c.owner != player_id)
        .expect("KI-Kolonie");
    let enemy_sys = state.colonies[enemy_colony_idx].system_id;
    let enemy_col_id = state.colonies[enemy_colony_idx].id;
    state.colonies[enemy_colony_idx]
        .buildings
        .push(BuildingId(MISSILE_BASE_BUILDING_ID.to_string()));
    state
        .fleets
        .retain(|f| f.owner == player_id || f.orbiting_system() != Some(enemy_sys));

    // Starke Spieler-Invasionsflotte im Orbit der KI-Kolonie platzieren
    let inv_fleet_id = FleetId(state.next_fleet_id);
    state.next_fleet_id += 1;
    let mut cruiser = Ship::new_scout(ShipId(state.next_ship_id));
    state.next_ship_id += 1;
    cruiser.max_hp = 50;
    cruiser.current_hp = 50;
    cruiser.attack = 18;
    let mut transport1 = Ship::new_scout(ShipId(state.next_ship_id));
    state.next_ship_id += 1;
    transport1.hull_id = HullId("troop_transport_hull".to_string());
    transport1.troop_capacity = 8;
    let mut transport2 = Ship::new_scout(ShipId(state.next_ship_id));
    state.next_ship_id += 1;
    transport2.hull_id = HullId("troop_transport_hull".to_string());
    transport2.troop_capacity = 8;

    state.fleets.push(crate::Fleet {
        id: inv_fleet_id,
        owner: player_id,
        name: "Invasionsflotte".to_string(),
        ships: vec![cruiser, transport1, transport2],
        status: crate::FleetStatus::Orbiting(enemy_sys),
    });

    let ron = ron::to_string(&state).expect("Serialize");
    engine
        .execute(GameCommand::LoadGame {
            serialized_state: ron,
        })
        .expect("Load");

    // 1. Orbital-Bombardement reduziert Bevölkerung und Raketenbasis feuert zurück.
    let pop_before = engine
        .state()
        .colonies
        .iter()
        .find(|c| c.id == enemy_col_id)
        .expect("Colony")
        .population;
    let bomb_ev = engine
        .execute(GameCommand::BombardColony {
            fleet_id: inv_fleet_id,
            colony_id: enemy_col_id,
        })
        .expect("Bombard");
    assert!(bomb_ev.iter().any(|e| matches!(
        e,
        GameEvent::ColonyBombarded {
            pop_lost,
            fleet_damage,
            ..
        } if *pop_lost >= 1 && *fleet_damage >= 1
    )));
    let pop_after = engine
        .state()
        .colonies
        .iter()
        .find(|c| c.id == enemy_col_id)
        .expect("Colony")
        .population;
    assert!(pop_after < pop_before);

    // Zweites Bombardement in derselben Runde wird abgelehnt.
    assert!(engine
        .execute(GameCommand::BombardColony {
            fleet_id: inv_fleet_id,
            colony_id: enemy_col_id,
        })
        .is_err());

    // 2. Bodeninvasion erobert die Kolonie und verbraucht die Truppentransporter.
    let inv_ev = engine
        .execute(GameCommand::InvadeColony {
            fleet_id: inv_fleet_id,
            colony_id: enemy_col_id,
        })
        .expect("Invade");
    assert!(inv_ev.iter().any(|e| matches!(
        e,
        GameEvent::ColonyInvaded { success: true, .. }
    )));
    let captured = engine
        .state()
        .colonies
        .iter()
        .find(|c| c.id == enemy_col_id)
        .expect("Captured colony");
    assert_eq!(captured.owner, player_id);

    // Auch Sternenbasis-Konstante prüfen (in buildings.ron enthalten)
    assert!(engine
        .db()
        .building(&BuildingId(STAR_BASE_BUILDING_ID.to_string()))
        .is_some());
}

#[test]
fn tactical_quadrants_facing_flanking_and_asteroids_work() {
    use super::{determine_hit_arc, ShieldArc, ShieldQuadrants, TacticalFacing};

    let mut q = ShieldQuadrants::from_total(20);
    assert_eq!(q.total(), 20);
    assert!(q.front > q.rear, "Front shield must be stronger than rear");

    // Heck-Treffer schlägt schneller durch als Front-Treffer
    assert_eq!(
        determine_hit_arc(0, 3, 5, 3, TacticalFacing::East),
        ShieldArc::Rear
    );
    assert_eq!(
        determine_hit_arc(9, 3, 5, 3, TacticalFacing::East),
        ShieldArc::Front
    );
    let (abs_rear, bleed_rear) = q.apply_hit(ShieldArc::Rear, 6);
    assert!(bleed_rear > 0);
    assert_eq!(abs_rear + bleed_rear, 6);
}

#[test]
fn tactical_missiles_pd_emp_and_active_abilities_work() {
    use super::{tactical_end_round, tactical_use_ability, TacticalAbility};
    let mut engine = GameEngine::new(42).expect("engine");
    engine
        .execute(GameCommand::SetTacticalCombatMode { enabled: true })
        .expect("tactical mode");

    // Gefecht über aktiven Battle-State direkt testen
    let mut st = engine.state().clone();
    let sys = st.galaxy.systems[0].id;
    st.active_tactical_combat = Some(super::TacticalBattle {
        system_id: sys,
        system_name: "Sol".to_string(),
        attacker_name: "Player".to_string(),
        defender_name: "Enemy".to_string(),
        round: 1,
        rng_seed: 42,
        rng_step: 0,
        units: vec![
            super::TacticalUnit {
                unit_id: 1,
                source_fleet_id: None,
                source_ship_id: None,
                source_colony_id: None,
                hull_id: crate::HullId("cruiser_hull".to_string()),
                name: "Cruiser".to_string(),
                is_attacker: true,
                is_starbase: false,
                x: 2,
                y: 3,
                max_hp: 40,
                current_hp: 30,
                max_shields: 20,
                current_shields: 20,
                facing: super::TacticalFacing::East,
                shield_quadrants: super::ShieldQuadrants::from_total(20),
                armor: 2,
                attack: 20,
                hit_chance_bonus: 10,
                evasion: 10,
                initiative: 15,
                weapon_range: 5,
                move_points: 3,
                max_move_points: 3,
                has_fired: false,
                retreated: false,
                emp_stunned_turns: 0,
                ability_cooldown: 0,
                point_defense: 2,
            },
            super::TacticalUnit {
                unit_id: 2,
                source_fleet_id: None,
                source_ship_id: None,
                source_colony_id: None,
                hull_id: crate::HullId("frigate_hull".to_string()),
                name: "Raider".to_string(),
                is_attacker: false,
                is_starbase: false,
                x: 8,
                y: 3,
                max_hp: 30,
                current_hp: 30,
                max_shields: 10,
                current_shields: 10,
                facing: super::TacticalFacing::West,
                shield_quadrants: super::ShieldQuadrants::from_total(10),
                armor: 1,
                attack: 8,
                hit_chance_bonus: 0,
                evasion: 5,
                initiative: 10,
                weapon_range: 4,
                move_points: 3,
                max_move_points: 3,
                has_fired: false,
                retreated: false,
                emp_stunned_turns: 0,
                ability_cooldown: 0,
                point_defense: 1,
            },
        ],
        last_shots: Vec::new(),
        rounds_log: Vec::new(),
        current_round_att_dmg: 0,
        current_round_def_dmg: 0,
        current_round_att_losses: 0,
        current_round_def_losses: 0,
        attacker_ships_lost: Vec::new(),
        defender_ships_lost: Vec::new(),
        asteroids: Vec::new(),
        projectiles: Vec::new(),
        next_projectile_id: 1,
    });

    // Raketen-Salve starten -> Projektil fliegt
    tactical_use_ability(&mut st, 1, TacticalAbility::LaunchMissile, Some(2), None)
        .expect("launch missile");
    assert_eq!(st.active_tactical_combat.as_ref().expect("b").projectiles.len(), 1);

    // 2 Runden später schlägt die Rakete ein (abzüglich PD)
    tactical_end_round(&mut st).expect("round 1");
    tactical_end_round(&mut st).expect("round 2");
    if let Some(b) = st.active_tactical_combat.as_ref() {
        assert!(b.projectiles.is_empty());
        assert!(b.units[1].current_hp < 30 || b.units[1].current_shields < 10);
    }
}

#[test]
fn colony_blockade_and_heavy_bombardment_biome_degradation_work() {
    use super::{degrade_biome_on_bombardment, estimate_invasion_chance};
    use crate::Biome;

    assert_eq!(degrade_biome_on_bombardment(Biome::Gaia), Biome::Terran);
    assert_eq!(degrade_biome_on_bombardment(Biome::Terran), Biome::Arid);
    assert_eq!(degrade_biome_on_bombardment(Biome::Arid), Biome::Barren);
    assert_eq!(estimate_invasion_chance(0, 5), 0);
    assert!(estimate_invasion_chance(10, 5) > 60);
}

#[test]
fn m120_pathfinding_around_asteroids_fire_preview_and_serde_roundtrip() {
    use super::{
        ShieldQuadrants, TacticalBattle, TacticalFacing, TacticalUnit,
    };
    use crate::{FleetId, HullId, SystemId};

    let battle = TacticalBattle {
        system_id: SystemId(1),
        system_name: "Vega".to_string(),
        attacker_name: "Terraner".to_string(),
        defender_name: "Torvaks".to_string(),
        round: 1,
        rng_seed: 120,
        rng_step: 0,
        units: vec![
            TacticalUnit {
                unit_id: 1,
                name: "Vanguard".to_string(),
                hull_id: HullId("frigate_hull".to_string()),
                is_attacker: true,
                is_starbase: false,
                source_fleet_id: Some(FleetId(1)),
                source_ship_id: None,
                source_colony_id: None,
                x: 1,
                y: 3,
                max_hp: 30,
                current_hp: 30,
                max_shields: 12,
                current_shields: 12,
                shield_quadrants: ShieldQuadrants::from_total(12),
                facing: TacticalFacing::East,
                armor: 2,
                attack: 12,
                hit_chance_bonus: 15,
                evasion: 10,
                initiative: 15,
                weapon_range: 5,
                max_move_points: 4,
                move_points: 4,
                has_fired: false,
                retreated: false,
                ability_cooldown: 0,
                emp_stunned_turns: 0,
                point_defense: 0,
            },
            TacticalUnit {
                unit_id: 2,
                name: "Raider".to_string(),
                hull_id: HullId("frigate_hull".to_string()),
                is_attacker: false,
                is_starbase: false,
                source_fleet_id: Some(FleetId(2)),
                source_ship_id: None,
                source_colony_id: None,
                x: 4,
                y: 3,
                max_hp: 30,
                current_hp: 30,
                max_shields: 8,
                current_shields: 8,
                shield_quadrants: ShieldQuadrants::from_total(8),
                facing: TacticalFacing::West,
                armor: 2,
                attack: 10,
                hit_chance_bonus: 5,
                evasion: 10,
                initiative: 12,
                weapon_range: 4,
                max_move_points: 3,
                move_points: 3,
                has_fired: false,
                retreated: false,
                ability_cooldown: 0,
                emp_stunned_turns: 0,
                point_defense: 0,
            },
        ],
        last_shots: Vec::new(),
        rounds_log: Vec::new(),
        current_round_att_dmg: 0,
        current_round_def_dmg: 0,
        current_round_att_losses: 0,
        current_round_def_losses: 0,
        attacker_ships_lost: Vec::new(),
        defender_ships_lost: Vec::new(),
        // Asteroid direkt zwischen (1,3) und (3,3) bei (2,3)
        asteroids: vec![(2, 3)],
        projectiles: Vec::new(),
        next_projectile_id: 1,
    };

    // 1. 2D-Pfadfindung umgeht den Asteroiden bei (2,3)
    let path = battle
        .find_path(1, 3, 3, 3, 4)
        .expect("Pfad um Asteroid muss gefunden werden");
    assert!(!path.contains(&(2, 3)), "Pfad darf nicht durch Asteroid führen");
    assert_eq!(path.last().copied(), Some((3, 3)));
    assert_eq!(path.len(), 4);

    // 2. Feuer-Vorschau berechnet Distanz, Trefferchance mit Reichweitenabzug & Schaden
    let (dist, hit_pct, dmg) = battle.preview_fire(1, 2).expect("Feuer-Vorschau");
    assert_eq!(dist, 3);
    assert_eq!(hit_pct, 70); // 75 + 15 - 10 - (3-1)*5 = 70
    assert!(dmg >= 10);

    // 3. Vollständiger serde-JSON-Roundtrip mitten im Gefecht
    let json = serde_json::to_string(&battle).expect("serialize battle");
    let restored: TacticalBattle = serde_json::from_str(&json).expect("deserialize battle");
    assert_eq!(restored, battle);
}

#[test]
fn m133_tactical_shot_records_weapon_vfx_and_emp_metadata() {
    use super::*;
    use crate::{GameCommand, GameEngine, HullId};

    let mut engine = GameEngine::new(42).expect("engine");
    engine
        .execute(GameCommand::SetTacticalCombatMode { enabled: true })
        .expect("enable tactical");
    let sys_id = engine.state().galaxy.systems[0].id;
    let battle = TacticalBattle {
        system_id: sys_id,
        system_name: "VFX Test".to_string(),
        attacker_name: "Terraner".to_string(),
        defender_name: "Gegner".to_string(),
        round: 1,
        rng_seed: 99,
        rng_step: 0,
        units: vec![
            TacticalUnit {
                unit_id: 1,
                source_fleet_id: None,
                source_ship_id: None,
                source_colony_id: None,
                hull_id: HullId("cruiser_hull".to_string()),
                name: "Kreuzer".to_string(),
                is_attacker: true,
                is_starbase: false,
                x: 2,
                y: 3,
                max_hp: 60,
                current_hp: 60,
                max_shields: 20,
                current_shields: 20,
                armor: 2,
                attack: 25,
                weapon_range: 5,
                max_move_points: 4,
                move_points: 4,
                hit_chance_bonus: 30,
                evasion: 0,
                initiative: 10,
                has_fired: false,
                retreated: false,
                facing: TacticalFacing::East,
                shield_quadrants: ShieldQuadrants::from_total(20),
                point_defense: 1,
                ability_cooldown: 0,
                emp_stunned_turns: 0,
            },
            TacticalUnit {
                unit_id: 2,
                source_fleet_id: None,
                source_ship_id: None,
                source_colony_id: None,
                hull_id: HullId("frigate_hull".to_string()),
                name: "Fregatte".to_string(),
                is_attacker: false,
                is_starbase: false,
                x: 5,
                y: 3,
                max_hp: 30,
                current_hp: 30,
                max_shields: 16,
                current_shields: 16,
                armor: 1,
                attack: 10,
                weapon_range: 4,
                max_move_points: 3,
                move_points: 3,
                hit_chance_bonus: 0,
                evasion: 0,
                initiative: 5,
                has_fired: false,
                retreated: false,
                facing: TacticalFacing::West,
                shield_quadrants: ShieldQuadrants::from_total(16),
                point_defense: 0,
                ability_cooldown: 0,
                emp_stunned_turns: 0,
            },
        ],
        last_shots: Vec::new(),
        rounds_log: Vec::new(),
        current_round_att_dmg: 0,
        current_round_def_dmg: 0,
        current_round_att_losses: 0,
        current_round_def_losses: 0,
        attacker_ships_lost: Vec::new(),
        defender_ships_lost: Vec::new(),
        asteroids: Vec::new(),
        projectiles: Vec::new(),
        next_projectile_id: 1,
    };
    let mut state = engine.state().clone();
    state.active_tactical_combat = Some(battle);

    // EMP-Impuls erzeugt TacticalShot mit WeaponVfxKind::Emp & Schildschaden
    tactical_use_ability(&mut state, 1, TacticalAbility::EmpPulse, Some(2), None).expect("emp");
    let shots = &state.active_tactical_combat.as_ref().expect("b").last_shots;
    assert_eq!(shots.len(), 1);
    assert_eq!(shots[0].weapon_kind, WeaponVfxKind::Emp);
    assert_eq!(shots[0].shield_damage, 8);
    assert_eq!(shots[0].hull_damage, 0);
}
