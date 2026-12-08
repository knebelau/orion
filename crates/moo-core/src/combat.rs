use rand::{rngs::StdRng, Rng, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::{
    colony::EmpireId,
    command::GameEvent,
    galaxy::SystemId,
    state::GameState,
};

/// Imperiums-ID für neutrale Piraten-/Wächter-Flotten in reichen Systemen.
pub const PIRATE_EMPIRE_ID: EmpireId = EmpireId(99);
/// Imperiums-ID für den legendären Orion-Wächter im Orion-System.
pub const GUARDIAN_EMPIRE_ID: EmpireId = EmpireId(98);
/// Credits-Belohnung beim Sieg über den Orion-Wächter.
pub const ORION_REWARD_CREDITS: i32 = 300;
/// Maximale Runden pro Raumgefecht (verhindert Endlosschleifen bei unbewaffneten Flotten).
pub const MAX_COMBAT_ROUNDS: u32 = 20;

/// Eindeutige ID eines Kampfberichts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CombatReportId(pub u32);

/// Ausgang eines Raumkampfes aus Sicht des Angreifers (Spieler).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatOutcome {
    AttackerVictory,
    DefenderVictory,
    Draw,
}

/// Zusammenfassung einer einzelnen Gefechtsrunde im Kampfbericht.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CombatRoundLog {
    pub round: u32,
    pub attacker_damage_dealt: u32,
    pub defender_damage_dealt: u32,
    pub attacker_losses: u32,
    pub defender_losses: u32,
}

/// Vollständiger, serialisierbarer Kampfbericht für das UI-Modal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CombatReport {
    pub id: CombatReportId,
    pub turn: u32,
    pub system_id: SystemId,
    pub system_name: String,
    pub attacker_name: String,
    pub defender_name: String,
    pub outcome: CombatOutcome,
    pub rounds: Vec<CombatRoundLog>,
    pub attacker_ships_lost: Vec<String>,
    pub defender_ships_lost: Vec<String>,
    pub attacker_survivors: usize,
    pub defender_survivors: usize,
}

/// Prüft alle Sternensysteme auf feindliche Flotten-Begegnungen und wertet Kämpfe
/// deterministisch mittels geseedetem `StdRng` aus.
pub fn resolve_system_combats(state: &mut GameState) -> Vec<GameEvent> {
    let player_id = state.empire.id;
    let mut contested_systems = Vec::new();

    for system in &state.galaxy.systems {
        let has_player = state
            .fleets
            .iter()
            .any(|f| f.owner == player_id && f.orbiting_system() == Some(system.id) && !f.ships.is_empty());
        let has_hostile = state.fleets.iter().any(|f| {
            f.owner != player_id
                && !state.is_peaceful_with(f.owner)
                && f.orbiting_system() == Some(system.id)
                && !f.ships.is_empty()
        });

        if has_player && has_hostile {
            contested_systems.push((system.id, system.name.clone()));
        }
    }

    let mut events = Vec::new();
    for (system_id, system_name) in contested_systems {
        let had_guardian = state.fleets.iter().any(|f| {
            f.owner == GUARDIAN_EMPIRE_ID && f.orbiting_system() == Some(system_id)
        });
        let report = resolve_single_combat(state, system_id, system_name);
        let report_id = report.id;
        let outcome = report.outcome;
        let total_lost = report.attacker_ships_lost.len() + report.defender_ships_lost.len();
        state.combat_reports.push(report);
        crate::archaeology::spawn_debris_field(state, system_id, total_lost);
        events.push(GameEvent::CombatResolved {
            report_id,
            system_id,
            outcome,
        });
        if had_guardian
            && outcome == CombatOutcome::AttackerVictory
            && !state.orion_defeated
        {
            events.push(grant_orion_guardian_reward(state));
        }
    }

    events
}

/// Vergibt die Orion-Belohnung (Spitzen-Tech + Credits) beim Sieg über den Orion-Wächter.
pub fn grant_orion_guardian_reward(state: &mut GameState) -> GameEvent {
    state.orion_defeated = true;
    state.empire.credits += ORION_REWARD_CREDITS;
    let reward_candidates = [
        "phase_shields",
        "zortrium_alloys",
        "quantum_computing",
        "fusion_power",
    ];
    let bonus_tech = reward_candidates
        .iter()
        .map(|id| crate::TechId((*id).to_string()))
        .find(|tid| !state.empire.research.is_unlocked(tid));
    if let Some(tid) = &bonus_tech {
        state.empire.research.unlock_external(tid.clone());
    }
    GameEvent::OrionGuardianDefeated {
        bonus_tech,
        bonus_credits: ORION_REWARD_CREDITS,
    }
}

fn resolve_single_combat(
    state: &mut GameState,
    system_id: SystemId,
    system_name: String,
) -> CombatReport {
    let player_id = state.empire.id;
    state.rng_counter = state.rng_counter.wrapping_add(1);
    let combat_seed = state
        .seed
        .wrapping_add(state.rng_counter.wrapping_mul(0x517C_C1B7_2722_0A95))
        ^ u64::from(system_id.0);
    let mut rng = StdRng::seed_from_u64(combat_seed);

    // Indizes der beteiligten Flotten im Orbit dieses Systems sammeln.
    let attacker_fleet_indices: Vec<usize> = state
        .fleets
        .iter()
        .enumerate()
        .filter(|(_, f)| f.owner == player_id && f.orbiting_system() == Some(system_id))
        .map(|(i, _)| i)
        .collect();

    let defender_fleet_indices: Vec<usize> = state
        .fleets
        .iter()
        .enumerate()
        .filter(|(_, f)| {
            f.owner != player_id
                && !state.is_peaceful_with(f.owner)
                && f.orbiting_system() == Some(system_id)
        })
        .map(|(i, _)| i)
        .collect();

    let attacker_name = state.empire.name.clone();
    let defender_name = defender_fleet_indices
        .first()
        .and_then(|&idx| state.fleets.get(idx))
        .map_or_else(|| "Feindliche Flotte".to_string(), |f| f.name.clone());

    let mut rounds = Vec::new();
    let mut attacker_ships_lost = Vec::new();
    let mut defender_ships_lost = Vec::new();

    // Schild-Zustand pro Schiff (flotten_idx, schiff_idx) -> aktuelle Schilde (0 in Nebeln!)
    let in_nebula = state
        .galaxy
        .system(system_id)
        .is_some_and(|s| s.in_nebula || s.hazard == Some(crate::galaxy::SystemHazard::Pulsar));
    let mut shields_map: std::collections::BTreeMap<(usize, usize), u32> =
        std::collections::BTreeMap::new();
    for &(fi, si) in collect_alive_ships(state, &attacker_fleet_indices)
        .iter()
        .chain(collect_alive_ships(state, &defender_fleet_indices).iter())
    {
        let initial_shields = if in_nebula {
            0
        } else {
            state.fleets[fi].ships[si].shields
        };
        shields_map.insert((fi, si), initial_shields);
    }

    for round in 1..=MAX_COMBAT_ROUNDS {
        let att_alive: Vec<(usize, usize)> = collect_alive_ships(state, &attacker_fleet_indices);
        let def_alive: Vec<(usize, usize)> = collect_alive_ships(state, &defender_fleet_indices);

        if att_alive.is_empty() || def_alive.is_empty() {
            break;
        }

        // Ab Runde 2 laden Schilde teilweise nach (25%, mindestens 1 falls Schilde vorhanden; in Nebeln deaktiviert).
        if round > 1 && !in_nebula {
            for &(fi, si) in att_alive.iter().chain(def_alive.iter()) {
                let max_s = state.fleets[fi].ships[si].shields;
                if max_s > 0 {
                    let cur = shields_map.entry((fi, si)).or_insert(0);
                    let recharge = (max_s / 4).max(1);
                    *cur = (*cur + recharge).min(max_s);
                }
            }
        }

        // Alle lebenden Schiffe nach Initiative absteigend sortieren (deterministischer Tie-Breaker).
        let mut turn_order: Vec<(bool, usize, usize, i32)> = Vec::new();
        for &(fi, si) in &att_alive {
            turn_order.push((true, fi, si, state.fleets[fi].ships[si].initiative));
        }
        for &(fi, si) in &def_alive {
            turn_order.push((false, fi, si, state.fleets[fi].ships[si].initiative));
        }
        turn_order.sort_by(|a, b| {
            b.3.cmp(&a.3)
                .then_with(|| b.0.cmp(&a.0))
                .then_with(|| a.1.cmp(&b.1))
                .then_with(|| a.2.cmp(&b.2))
        });

        let mut att_dmg_total = 0_u32;
        let mut def_dmg_total = 0_u32;
        let mut att_losses = 0_u32;
        let mut def_losses = 0_u32;
        let mut any_weapon_fired = false;

        for (is_attacker, fi, si, _) in turn_order {
            if state.fleets[fi].ships[si].current_hp == 0 {
                continue;
            }
            let base_atk = state.fleets[fi].ships[si].attack;
            let owner = state.fleets[fi].owner;
            let fleet_id = state.fleets[fi].id;
            let leader_bonus = state.fleet_leader_attack_bonus_pct(fleet_id);
            let atk = scale_attack_for_empire(state, owner, base_atk, leader_bonus);
            if atk == 0 {
                continue;
            }

            let enemy_targets = if is_attacker {
                collect_alive_ships(state, &defender_fleet_indices)
            } else {
                collect_alive_ships(state, &attacker_fleet_indices)
            };
            if enemy_targets.is_empty() {
                break;
            }

            any_weapon_fired = true;
            let target_idx = rng.gen_range(0..enemy_targets.len());
            let (t_fi, t_si) = enemy_targets[target_idx];

            let hit_bonus = state.fleets[fi].ships[si].hit_chance_bonus;
            let target_evasion = state.fleets[t_fi].ships[t_si].evasion;
            let hit_chance = (70 + hit_bonus - target_evasion).clamp(15, 98) as u32;
            let roll = rng.gen_range(0..100_u32);
            if roll >= hit_chance {
                continue;
            }

            // Schilde absorbieren zuerst, danach reduziert Panzerung den Hüllenschaden (mind. 1).
            let target_shield = shields_map.entry((t_fi, t_si)).or_insert(0);
            let absorbed = atk.min(*target_shield);
            *target_shield = target_shield.saturating_sub(absorbed);
            let remaining = atk.saturating_sub(absorbed);

            let hull_dmg = if remaining > 0 {
                let armor = state.fleets[t_fi].ships[t_si].armor;
                remaining.saturating_sub(armor).max(1)
            } else {
                0
            };

            let effective_dmg = absorbed.saturating_add(hull_dmg);
            if is_attacker {
                att_dmg_total = att_dmg_total.saturating_add(effective_dmg);
            } else {
                def_dmg_total = def_dmg_total.saturating_add(effective_dmg);
            }

            if hull_dmg > 0 {
                let target_ship = &mut state.fleets[t_fi].ships[t_si];
                target_ship.current_hp = target_ship.current_hp.saturating_sub(hull_dmg);
                if target_ship.current_hp == 0 {
                    if is_attacker {
                        def_losses += 1;
                        defender_ships_lost.push(target_ship.name.clone());
                    } else {
                        att_losses += 1;
                        attacker_ships_lost.push(target_ship.name.clone());
                    }
                }
            }
        }

        rounds.push(CombatRoundLog {
            round,
            attacker_damage_dealt: att_dmg_total,
            defender_damage_dealt: def_dmg_total,
            attacker_losses: att_losses,
            defender_losses: def_losses,
        });

        // Falls keine Seite überhaupt Waffen abfeuern kann, Kampf beenden.
        if !any_weapon_fired {
            break;
        }
    }

    let attacker_survivors = collect_alive_ships(state, &attacker_fleet_indices).len();
    let defender_survivors = collect_alive_ships(state, &defender_fleet_indices).len();

    // Zerstörte Schiffe & leere Flotten aus dem Spielzustand entfernen.
    for fleet in &mut state.fleets {
        fleet.ships.retain(|s| s.current_hp > 0);
    }
    state.fleets.retain(|f| !f.ships.is_empty());

    let outcome = match (attacker_survivors > 0, defender_survivors > 0) {
        (true, false) => CombatOutcome::AttackerVictory,
        (false, true) => CombatOutcome::DefenderVictory,
        _ => CombatOutcome::Draw,
    };

    let report_id = CombatReportId(state.next_combat_report_id);
    state.next_combat_report_id += 1;

    CombatReport {
        id: report_id,
        turn: state.turn,
        system_id,
        system_name,
        attacker_name,
        defender_name,
        outcome,
        rounds,
        attacker_ships_lost,
        defender_ships_lost,
        attacker_survivors,
        defender_survivors,
    }
}

fn scale_attack_for_empire(
    state: &GameState,
    owner: EmpireId,
    base_atk: u32,
    extra_bonus_pct: i32,
) -> u32 {
    if base_atk == 0 {
        return 0;
    }
    let bonus_pct = state
        .empire_by_id(owner)
        .map_or(0, |e| e.effective_modifiers().combat_attack_bonus_pct)
        + extra_bonus_pct;
    let factor = (100 + bonus_pct).max(25) as u32;
    ((base_atk * factor) / 100).max(1)
}

fn collect_alive_ships(state: &GameState, fleet_indices: &[usize]) -> Vec<(usize, usize)> {
    let mut alive = Vec::new();
    for &fi in fleet_indices {
        if let Some(fleet) = state.fleets.get(fi) {
            for (si, ship) in fleet.ships.iter().enumerate() {
                if ship.current_hp > 0 {
                    alive.push((fi, si));
                }
            }
        }
    }
    alive
}

#[cfg(test)]
mod tests {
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
}
