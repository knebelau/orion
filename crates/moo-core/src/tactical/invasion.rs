use super::*;

/// Schätzt die Bodeninvasions-Erfolgschance in Prozent für das Belagerungs-Menü (M99).
#[must_use]
pub fn estimate_invasion_chance(troops: u32, garrison: u32) -> u8 {
    if troops == 0 {
        return 0;
    }
    let total = troops.saturating_add(garrison).max(1);
    ((troops * 100) / total).clamp(5, 99) as u8
}

/// Verhängt oder hebt eine Handels-Blockade über eine feindliche Kolonie im Orbit (M99).
pub fn blockade_colony(
    state: &mut GameState,
    fleet_id: FleetId,
    colony_id: ColonyId,
) -> Result<Vec<GameEvent>, GameError> {
    let player_id = state.empire.id;
    let Some(fleet) = state
        .fleets
        .iter()
        .find(|f| f.id == fleet_id && f.owner == player_id)
    else {
        return Err(GameError::InvalidCommand(
            "Eigene Flotte nicht gefunden.".to_string(),
        ));
    };
    let Some(orbit_sys) = fleet.orbiting_system() else {
        return Err(GameError::InvalidCommand(
            "Flotte muss sich im Orbit befinden.".to_string(),
        ));
    };
    if fleet.total_attack() == 0 {
        return Err(GameError::InvalidCommand(
            "Flotte benötigt Kampfschiffe für eine Blockade.".to_string(),
        ));
    }
    let Some(col) = state.colonies.iter().find(|c| c.id == colony_id) else {
        return Err(GameError::InvalidCommand(
            "Kolonie nicht gefunden.".to_string(),
        ));
    };
    if col.owner == player_id || col.system_id != orbit_sys {
        return Err(GameError::InvalidCommand(
            "Blockade nur auf feindlichen Kolonien im selben Orbit möglich.".to_string(),
        ));
    }
    let active = if state.blockaded_colonies.contains(&colony_id) {
        state.blockaded_colonies.remove(&colony_id);
        false
    } else {
        state.blockaded_colonies.insert(colony_id);
        state
            .market
            .trade_routes
            .retain(|r| r.from_colony != colony_id && r.to_colony != colony_id);
        true
    };
    Ok(vec![GameEvent::ColonyBlockaded { colony_id, active }])
}

/// Führt ein Orbital-Bombardement auf eine feindliche Kolonie im Orbit durch.
pub fn bombard_colony(
    state: &mut GameState,
    fleet_id: FleetId,
    colony_id: ColonyId,
) -> Result<Vec<GameEvent>, GameError> {
    let player_id = state.empire.id;
    bombard_colony_for(state, player_id, fleet_id, colony_id)
}

/// Führt ein Orbital-Bombardement für ein beliebiges Imperium (Spieler oder KI) aus.
pub fn bombard_colony_for(
    state: &mut GameState,
    player_id: EmpireId,
    fleet_id: FleetId,
    colony_id: ColonyId,
) -> Result<Vec<GameEvent>, GameError> {
    let Some(fleet_idx) = state.fleets.iter().position(|f| f.id == fleet_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Flotte {:?} existiert nicht.",
            fleet_id
        )));
    };
    if state.fleets[fleet_idx].owner != player_id {
        return Err(GameError::InvalidCommand(
            "Nur eigene Flotten können bombardieren.".to_string(),
        ));
    }
    if state.bombarded_fleets_this_turn.contains(&fleet_id) {
        return Err(GameError::InvalidCommand(
            "Diese Flotte hat in dieser Runde bereits bombardiert.".to_string(),
        ));
    }
    let Some(orbit_sys) = state.fleets[fleet_idx].orbiting_system() else {
        return Err(GameError::InvalidCommand(
            "Flotte muss sich im Orbit des Zielsystems befinden.".to_string(),
        ));
    };
    let fleet_attack = state.fleets[fleet_idx].total_attack();
    if fleet_attack == 0 {
        return Err(GameError::InvalidCommand(
            "Flotte hat keine Waffen für ein Orbital-Bombardement.".to_string(),
        ));
    }

    // Feindliche Flotten im Orbit blockieren Bombardement
    let has_hostile_fleet = state.fleets.iter().any(|f| {
        f.owner != player_id
            && !state.is_peaceful_with(f.owner)
            && f.orbiting_system() == Some(orbit_sys)
            && !f.ships.is_empty()
    });
    if has_hostile_fleet {
        return Err(GameError::InvalidCommand(
            "Feindliche Flotten im Orbit verhindern ein Bombardement.".to_string(),
        ));
    }

    let Some(col_idx) = state.colonies.iter().position(|c| c.id == colony_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Kolonie {:?} nicht gefunden.",
            colony_id
        )));
    };
    if state.colonies[col_idx].system_id != orbit_sys {
        return Err(GameError::InvalidCommand(
            "Flotte befindet sich nicht im System dieser Kolonie.".to_string(),
        ));
    }
    let col_owner = state.colonies[col_idx].owner;
    if col_owner == player_id || state.is_peaceful_with(col_owner) {
        return Err(GameError::InvalidCommand(
            "Eigene oder befreundete Kolonien können nicht bombardiert werden.".to_string(),
        ));
    }

    state.rng_counter = state.rng_counter.wrapping_add(1);
    let mut rng = StdRng::seed_from_u64(
        state
            .seed
            .wrapping_add(state.rng_counter.wrapping_mul(0x2545_F491_4F6C_DD1D)),
    );

    let missile_base_id = BuildingId(MISSILE_BASE_BUILDING_ID.to_string());
    let has_missile_base = state.colonies[col_idx].buildings.contains(&missile_base_id);

    // Raketenbasis feuert beim Bombardement auf ein Schiff der Flotte zurück
    let mut fleet_damage = 0_u32;
    if has_missile_base && !state.fleets[fleet_idx].ships.is_empty() {
        let ship_idx = rng.gen_range(0..state.fleets[fleet_idx].ships.len());
        let dmg = 6_u32.saturating_sub(state.fleets[fleet_idx].ships[ship_idx].armor).max(1);
        state.fleets[fleet_idx].ships[ship_idx].current_hp =
            state.fleets[fleet_idx].ships[ship_idx].current_hp.saturating_sub(dmg);
        fleet_damage = dmg;
    }

    // Schaden an Kolonie (Bevölkerung & Gebäude)
    let raw_pop_loss = (fleet_attack / 6).clamp(1, 3);
    let pop_loss = if has_missile_base {
        (raw_pop_loss.saturating_sub(1)).max(1)
    } else {
        raw_pop_loss
    };
    let actual_pop_loss = pop_loss.min(state.colonies[col_idx].population);
    state.colonies[col_idx].population =
        state.colonies[col_idx].population.saturating_sub(actual_pop_loss);
    // Fokus anpassen
    let new_pop = state.colonies[col_idx].population;
    if new_pop > 0 {
        state.colonies[col_idx].farmers = state.colonies[col_idx].farmers.min(new_pop);
        let rem = new_pop - state.colonies[col_idx].farmers;
        state.colonies[col_idx].workers = state.colonies[col_idx].workers.min(rem);
        state.colonies[col_idx].scientists = rem - state.colonies[col_idx].workers;
    }

    let mut building_destroyed = None;
    if !state.colonies[col_idx].buildings.is_empty() && rng.gen_bool(0.5) {
        let b_idx = rng.gen_range(0..state.colonies[col_idx].buildings.len());
        building_destroyed = Some(state.colonies[col_idx].buildings.remove(b_idx));
    }

    // M99: Schweres Bombardement (Angriff >= 25) kann das Planeten-Biom verschlechtern.
    if fleet_attack >= 25 {
        let pid = state.colonies[col_idx].planet_id;
        if let Some(planet) = state.galaxy.planet_mut(pid) {
            planet.biome = degrade_biome_on_bombardment(planet.biome);
        }
    }

    if state.colonies[col_idx].population == 0 {
        state.colonies.remove(col_idx);
    }

    // Zerstörte Schiffe bereinigen
    state.fleets[fleet_idx].ships.retain(|s| s.current_hp > 0);
    if state.fleets[fleet_idx].ships.is_empty() {
        state.fleets.remove(fleet_idx);
    } else {
        state.bombarded_fleets_this_turn.insert(fleet_id);
    }

    Ok(vec![GameEvent::ColonyBombarded {
        colony_id,
        pop_lost: actual_pop_loss,
        building_destroyed,
        fleet_damage,
    }])
}

/// Führt eine Bodeninvasion mit Truppentransportern zur Eroberung einer feindlichen Kolonie durch.
pub fn invade_colony(
    state: &mut GameState,
    fleet_id: FleetId,
    colony_id: ColonyId,
) -> Result<Vec<GameEvent>, GameError> {
    let player_id = state.empire.id;
    invade_colony_for(state, player_id, fleet_id, colony_id)
}

/// Führt eine Bodeninvasion für ein beliebiges Imperium (Spieler oder KI) aus.
pub fn invade_colony_for(
    state: &mut GameState,
    player_id: EmpireId,
    fleet_id: FleetId,
    colony_id: ColonyId,
) -> Result<Vec<GameEvent>, GameError> {
    let Some(fleet_idx) = state.fleets.iter().position(|f| f.id == fleet_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Flotte {:?} existiert nicht.",
            fleet_id
        )));
    };
    if state.fleets[fleet_idx].owner != player_id {
        return Err(GameError::InvalidCommand(
            "Nur eigene Flotten können Kolonien einnehmen.".to_string(),
        ));
    }
    let Some(orbit_sys) = state.fleets[fleet_idx].orbiting_system() else {
        return Err(GameError::InvalidCommand(
            "Flotte muss sich im Orbit des Zielsystems befinden.".to_string(),
        ));
    };
    let troops = state.fleets[fleet_idx].troop_capacity();
    if troops == 0 {
        return Err(GameError::InvalidCommand(
            "Flotte benötigt mindestens einen Truppentransporter für eine Invasion.".to_string(),
        ));
    }

    let has_hostile_fleet = state.fleets.iter().any(|f| {
        f.owner != player_id
            && !state.is_peaceful_with(f.owner)
            && f.orbiting_system() == Some(orbit_sys)
            && !f.ships.is_empty()
    });
    if has_hostile_fleet {
        return Err(GameError::InvalidCommand(
            "Feindliche Flotten im Orbit verhindern eine Bodeninvasion.".to_string(),
        ));
    }

    let Some(col_idx) = state.colonies.iter().position(|c| c.id == colony_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Kolonie {:?} nicht gefunden.",
            colony_id
        )));
    };
    if state.colonies[col_idx].system_id != orbit_sys {
        return Err(GameError::InvalidCommand(
            "Flotte befindet sich nicht im System dieser Kolonie.".to_string(),
        ));
    }
    let col_owner = state.colonies[col_idx].owner;
    if col_owner == player_id || state.is_peaceful_with(col_owner) {
        return Err(GameError::InvalidCommand(
            "Eigene oder befreundete Kolonien können nicht angegriffen werden.".to_string(),
        ));
    }

    state.rng_counter = state.rng_counter.wrapping_add(1);
    let mut rng = StdRng::seed_from_u64(
        state
            .seed
            .wrapping_add(state.rng_counter.wrapping_mul(0x6C62_272E_07BB_0142)),
    );

    let missile_base_id = BuildingId(MISSILE_BASE_BUILDING_ID.to_string());
    let has_missile_base = state.colonies[col_idx].buildings.contains(&missile_base_id);

    let bonus_pct = state
        .empire_by_id(player_id)
        .map_or(0, |e| e.modifiers.combat_attack_bonus_pct);
    let att_factor = (100 + bonus_pct).max(50) as u32;
    let mut att_strength = ((troops * 2 * att_factor) / 100).max(1);
    let mut def_strength = state.colonies[col_idx].population.max(1) * 2
        + if has_missile_base { 3 } else { 0 };

    let initial_att = att_strength;
    let initial_def = def_strength;

    while att_strength > 0 && def_strength > 0 {
        let att_roll = rng.gen_range(1..=10_u32);
        let def_roll = rng.gen_range(1..=10_u32);
        if att_roll >= def_roll {
            def_strength = def_strength.saturating_sub(1);
        } else {
            att_strength = att_strength.saturating_sub(1);
        }
    }

    let attacker_losses = initial_att.saturating_sub(att_strength);
    let defender_losses = initial_def.saturating_sub(def_strength);
    let success = att_strength > 0;

    // Eingesetzte Truppentransporter werden bei der Landung verbraucht
    state.fleets[fleet_idx].ships.retain(|s| s.troop_capacity == 0);
    if state.fleets[fleet_idx].ships.is_empty() {
        state.fleets.remove(fleet_idx);
    }

    if success {
        let col = &mut state.colonies[col_idx];
        col.owner = player_id;
        col.population = (col.population / 2).max(1);
        col.farmers = col.population;
        col.workers = 0;
        col.scientists = 0;
        col.build_queue.clear();
    } else {
        let col = &mut state.colonies[col_idx];
        let pop_loss = (defender_losses / 3).min(col.population.saturating_sub(1));
        col.population = col.population.saturating_sub(pop_loss).max(1);
        col.farmers = col.farmers.min(col.population);
        let rem = col.population - col.farmers;
        col.workers = col.workers.min(rem);
        col.scientists = rem - col.workers;
    }

    Ok(vec![GameEvent::ColonyInvaded {
        colony_id,
        success,
        attacker_losses,
        defender_losses,
    }])
}

