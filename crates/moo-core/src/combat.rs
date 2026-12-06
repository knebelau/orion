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
        let report = resolve_single_combat(state, system_id, system_name);
        let report_id = report.id;
        let outcome = report.outcome;
        state.combat_reports.push(report);
        events.push(GameEvent::CombatResolved {
            report_id,
            system_id,
            outcome,
        });
    }

    events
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

    for round in 1..=MAX_COMBAT_ROUNDS {
        let att_targets: Vec<(usize, usize)> = collect_alive_ships(state, &attacker_fleet_indices);
        let def_targets: Vec<(usize, usize)> = collect_alive_ships(state, &defender_fleet_indices);

        if att_targets.is_empty() || def_targets.is_empty() {
            break;
        }

        let mut att_dmg_total = 0_u32;
        let mut def_dmg_total = 0_u32;

        // Angreifer schießen auf zufällige lebende Verteidiger.
        let mut pending_def_damage = vec![0_u32; def_targets.len()];
        for &(fi, si) in &att_targets {
            let base_atk = state.fleets[fi].ships[si].attack;
            let owner = state.fleets[fi].owner;
            let atk = scale_attack_for_empire(state, owner, base_atk);
            if atk > 0 {
                let target_idx = rng.gen_range(0..def_targets.len());
                pending_def_damage[target_idx] = pending_def_damage[target_idx].saturating_add(atk);
                att_dmg_total = att_dmg_total.saturating_add(atk);
            }
        }

        // Verteidiger schießen auf zufällige lebende Angreifer.
        let mut pending_att_damage = vec![0_u32; att_targets.len()];
        for &(fi, si) in &def_targets {
            let base_atk = state.fleets[fi].ships[si].attack;
            let owner = state.fleets[fi].owner;
            let atk = scale_attack_for_empire(state, owner, base_atk);
            if atk > 0 {
                let target_idx = rng.gen_range(0..att_targets.len());
                pending_att_damage[target_idx] = pending_att_damage[target_idx].saturating_add(atk);
                def_dmg_total = def_dmg_total.saturating_add(atk);
            }
        }

        // Schaden anwenden und Verluste zählen.
        let mut def_losses = 0_u32;
        for (idx, &(fi, si)) in def_targets.iter().enumerate() {
            let dmg = pending_def_damage[idx];
            if dmg > 0 {
                let ship = &mut state.fleets[fi].ships[si];
                ship.current_hp = ship.current_hp.saturating_sub(dmg);
                if ship.current_hp == 0 {
                    def_losses += 1;
                    defender_ships_lost.push(ship.name.clone());
                }
            }
        }

        let mut att_losses = 0_u32;
        for (idx, &(fi, si)) in att_targets.iter().enumerate() {
            let dmg = pending_att_damage[idx];
            if dmg > 0 {
                let ship = &mut state.fleets[fi].ships[si];
                ship.current_hp = ship.current_hp.saturating_sub(dmg);
                if ship.current_hp == 0 {
                    att_losses += 1;
                    attacker_ships_lost.push(ship.name.clone());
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

        // Falls keine Seite mehr Schaden austeilen kann, Kampf beenden.
        if att_dmg_total == 0 && def_dmg_total == 0 {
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

fn scale_attack_for_empire(state: &GameState, owner: EmpireId, base_atk: u32) -> u32 {
    if base_atk == 0 {
        return 0;
    }
    let bonus_pct = state
        .empire_by_id(owner)
        .map_or(0, |e| e.modifiers.combat_attack_bonus_pct);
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
        });
        assert!(matches!(err_power, Err(GameError::InvalidCommand(_))));

        // Gesperrter Rumpf (frigate_hull benötigt orbital_construction).
        let err_tech = engine.execute(GameCommand::SaveShipDesign {
            name: "Gesperrte Fregatte".to_string(),
            hull_id: HullId("frigate_hull".to_string()),
            weapons: vec![WeaponId("laser_cannon".to_string())],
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
            })
            .expect("Gültiges Design muss speicherbar sein");

        assert!(matches!(
            events.as_slice(),
            [GameEvent::ShipDesignSaved { design_id: ShipDesignId(3), .. }]
        ));
        let saved = engine
            .state()
            .ship_design(ShipDesignId(3))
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

        // Ein Piratensystem finden.
        let pirate_system = engine_a
            .state()
            .fleets
            .iter()
            .find(|f| f.owner == PIRATE_EMPIRE_ID)
            .and_then(|f| f.orbiting_system())
            .expect("Galaxie muss mindestens ein Piraten-Wächtersystem enthalten");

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
}
