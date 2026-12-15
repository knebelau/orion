use super::*;

/// Bewegt eine eigene Einheit in der aktiven 2D-Taktikschlacht.
pub fn tactical_move(
    state: &mut GameState,
    unit_id: u32,
    target_x: i32,
    target_y: i32,
) -> Result<Vec<GameEvent>, GameError> {
    let Some(battle) = state.active_tactical_combat.as_mut() else {
        return Err(GameError::InvalidCommand(
            "Keine aktive Taktikschlacht vorhanden.".to_string(),
        ));
    };

    if !(0..TACTICAL_GRID_W).contains(&target_x) || !(0..TACTICAL_GRID_H).contains(&target_y) {
        return Err(GameError::InvalidCommand(
            "Zielkoordinaten liegen außerhalb der Kampfarena.".to_string(),
        ));
    }

    if battle.is_occupied(target_x, target_y) {
        return Err(GameError::InvalidCommand(
            "Zielfeld ist bereits durch eine andere Einheit belegt.".to_string(),
        ));
    }

    let Some(idx) = battle.units.iter().position(|u| u.unit_id == unit_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Einheit #{unit_id} nicht gefunden."
        )));
    };

    if !battle.units[idx].is_attacker || !battle.units[idx].is_active() {
        return Err(GameError::InvalidCommand(
            "Nur eigene aktive Einheiten können bewegt werden.".to_string(),
        ));
    }

    let dist = TacticalBattle::manhattan(battle.units[idx].x, battle.units[idx].y, target_x, target_y);
    if dist == 0 || dist > battle.units[idx].move_points {
        return Err(GameError::InvalidCommand(format!(
            "Ziel zu weit entfernt (Distanz {dist}, Bewegung {}).",
            battle.units[idx].move_points
        )));
    }

    if battle.asteroids.contains(&(target_x, target_y)) {
        return Err(GameError::InvalidCommand(
            "Asteroidenfeld blockiert dieses Zielfeld.".to_string(),
        ));
    }

    let dx = target_x - battle.units[idx].x;
    let dy = target_y - battle.units[idx].y;
    if dx.abs() >= dy.abs() {
        battle.units[idx].facing = if dx >= 0 {
            TacticalFacing::East
        } else {
            TacticalFacing::West
        };
    } else {
        battle.units[idx].facing = if dy >= 0 {
            TacticalFacing::South
        } else {
            TacticalFacing::North
        };
    }
    battle.units[idx].x = target_x;
    battle.units[idx].y = target_y;
    battle.units[idx].move_points -= dist;

    Ok(vec![GameEvent::TacticalActionPerformed {
        system_id: battle.system_id,
    }])
}

/// Dreht eine eigene Einheit im 2D-Taktikkampf, um starke Front-Schilde auszurichten (M97).
pub fn tactical_rotate(
    state: &mut GameState,
    unit_id: u32,
    facing: TacticalFacing,
) -> Result<Vec<GameEvent>, GameError> {
    let Some(battle) = state.active_tactical_combat.as_mut() else {
        return Err(GameError::InvalidCommand(
            "Keine aktive Taktikschlacht vorhanden.".to_string(),
        ));
    };
    let Some(idx) = battle.units.iter().position(|u| u.unit_id == unit_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Einheit #{unit_id} nicht gefunden."
        )));
    };
    if !battle.units[idx].is_attacker || !battle.units[idx].is_active() {
        return Err(GameError::InvalidCommand(
            "Nur eigene aktive Einheiten können gedreht werden.".to_string(),
        ));
    }
    battle.units[idx].facing = facing;
    Ok(vec![GameEvent::TacticalActionPerformed {
        system_id: battle.system_id,
    }])
}

/// Führt eine aktive Spezialfähigkeit (Raketen-Salve, EMP, Schild-Überladung, Reparatur, Sprung) aus (M98).
pub fn tactical_use_ability(
    state: &mut GameState,
    unit_id: u32,
    ability: TacticalAbility,
    target_unit_id: Option<u32>,
    target_pos: Option<(i32, i32)>,
) -> Result<Vec<GameEvent>, GameError> {
    let Some(battle) = state.active_tactical_combat.as_mut() else {
        return Err(GameError::InvalidCommand(
            "Keine aktive Taktikschlacht vorhanden.".to_string(),
        ));
    };
    let Some(idx) = battle.units.iter().position(|u| u.unit_id == unit_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Einheit #{unit_id} nicht gefunden."
        )));
    };
    if !battle.units[idx].is_attacker || !battle.units[idx].is_active() {
        return Err(GameError::InvalidCommand(
            "Nur eigene aktive Einheiten können Spezialfähigkeiten nutzen.".to_string(),
        ));
    }
    if battle.units[idx].ability_cooldown > 0 {
        return Err(GameError::InvalidCommand(format!(
            "Fähigkeit noch {} Runden auf Abklingzeit.",
            battle.units[idx].ability_cooldown
        )));
    }
    let system_id = battle.system_id;
    match ability {
        TacticalAbility::LaunchMissile => {
            if battle.units[idx].has_fired || battle.units[idx].attack == 0 {
                return Err(GameError::InvalidCommand(
                    "Einheit hat bereits gefeuert oder keine Bewaffnung.".to_string(),
                ));
            }
            let Some(tid) = target_unit_id else {
                return Err(GameError::InvalidCommand(
                    "Raketen-Salve benötigt ein Ziel.".to_string(),
                ));
            };
            if !battle
                .units
                .iter()
                .any(|u| u.unit_id == tid && !u.is_attacker && u.is_active())
            {
                return Err(GameError::InvalidCommand(
                    "Ziel-Einheit nicht aktiv.".to_string(),
                ));
            }
            let dmg = ((battle.units[idx].attack * 135) / 100).max(2);
            let pid = battle.next_projectile_id.max(1);
            battle.next_projectile_id = pid + 1;
            let ux = battle.units[idx].x;
            let uy = battle.units[idx].y;
            battle.projectiles.push(TacticalProjectile {
                id: pid,
                is_attacker: true,
                target_unit_id: tid,
                x: ux,
                y: uy,
                damage: dmg,
                turns_remaining: 2,
            });
            battle.units[idx].has_fired = true;
            battle.units[idx].ability_cooldown = 2;
        }
        TacticalAbility::EmpPulse => {
            if battle.units[idx].has_fired {
                return Err(GameError::InvalidCommand(
                    "Einheit hat in dieser Runde bereits gefeuert.".to_string(),
                ));
            }
            let Some(tid) = target_unit_id else {
                return Err(GameError::InvalidCommand(
                    "EMP-Impuls benötigt ein Ziel.".to_string(),
                ));
            };
            let Some(tidx) = battle
                .units
                .iter()
                .position(|u| u.unit_id == tid && !u.is_attacker && u.is_active())
            else {
                return Err(GameError::InvalidCommand(
                    "Ziel-Einheit nicht aktiv.".to_string(),
                ));
            };
            let sh_before = battle.units[tidx].current_shields;
            let from_x = battle.units[idx].x;
            let from_y = battle.units[idx].y;
            let to_x = battle.units[tidx].x;
            let to_y = battle.units[tidx].y;
            battle.units[tidx].current_shields /= 2;
            let sh_drained = sh_before.saturating_sub(battle.units[tidx].current_shields);
            battle.units[tidx].shield_quadrants =
                ShieldQuadrants::from_total(battle.units[tidx].current_shields);
            battle.units[tidx].emp_stunned_turns = 1;
            battle.units[idx].has_fired = true;
            battle.units[idx].ability_cooldown = 3;
            battle.last_shots.push(TacticalShot {
                from_x,
                from_y,
                to_x,
                to_y,
                hit: true,
                damage: sh_drained,
                is_attacker: true,
                weapon_kind: WeaponVfxKind::Emp,
                shield_damage: sh_drained,
                hull_damage: 0,
                hit_arc: Some(ShieldArc::Front),
                destroyed: false,
                is_crit: false,
            });
        }
        TacticalAbility::ShieldOvercharge => {
            let add = (battle.units[idx].max_shields / 2).max(4);
            battle.units[idx].shield_quadrants.front =
                battle.units[idx].shield_quadrants.front.saturating_add(add);
            battle.units[idx].current_shields = battle.units[idx].shield_quadrants.total();
            battle.units[idx].ability_cooldown = 3;
        }
        TacticalAbility::RepairDrones => {
            let heal = (battle.units[idx].max_hp / 4).max(3);
            battle.units[idx].current_hp =
                (battle.units[idx].current_hp + heal).min(battle.units[idx].max_hp);
            battle.units[idx].ability_cooldown = 3;
        }
        TacticalAbility::SubspaceJump => {
            let Some((tx, ty)) = target_pos else {
                return Err(GameError::InvalidCommand(
                    "Subraum-Sprung benötigt eine Zielkoordinate.".to_string(),
                ));
            };
            if !(0..TACTICAL_GRID_W).contains(&tx)
                || !(0..TACTICAL_GRID_H).contains(&ty)
                || battle.is_occupied(tx, ty)
                || battle.asteroids.contains(&(tx, ty))
            {
                return Err(GameError::InvalidCommand(
                    "Zielkoordinate für Subraum-Sprung blockiert.".to_string(),
                ));
            }
            battle.units[idx].x = tx;
            battle.units[idx].y = ty;
            battle.units[idx].ability_cooldown = 3;
        }
        TacticalAbility::AdmiralFocusFire => {
            for u in &mut battle.units {
                if u.is_attacker && u.is_active() {
                    u.attack = (u.attack * 125) / 100;
                    u.hit_chance_bonus += 10;
                }
            }
            battle.units[idx].ability_cooldown = 4;
        }
        TacticalAbility::AdmiralShieldBoost => {
            for u in &mut battle.units {
                if u.is_attacker && u.is_active() {
                    u.shield_quadrants.front = u.shield_quadrants.front.saturating_add(8);
                    u.current_shields = u.shield_quadrants.total();
                }
            }
            battle.units[idx].ability_cooldown = 4;
        }
    }
    Ok(vec![GameEvent::TacticalActionPerformed { system_id }])
}

/// Feuert mit einer eigenen Einheit auf ein feindliches Ziel in Waffenreichweite.
pub fn tactical_fire(
    state: &mut GameState,
    attacker_unit_id: u32,
    target_unit_id: u32,
) -> Result<Vec<GameEvent>, GameError> {
    let Some(battle) = state.active_tactical_combat.as_mut() else {
        return Err(GameError::InvalidCommand(
            "Keine aktive Taktikschlacht vorhanden.".to_string(),
        ));
    };

    let Some(att_idx) = battle.units.iter().position(|u| u.unit_id == attacker_unit_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Angreifer-Einheit #{attacker_unit_id} nicht gefunden."
        )));
    };
    let Some(tgt_idx) = battle.units.iter().position(|u| u.unit_id == target_unit_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Ziel-Einheit #{target_unit_id} nicht gefunden."
        )));
    };

    if !battle.units[att_idx].is_attacker || !battle.units[att_idx].is_active() {
        return Err(GameError::InvalidCommand(
            "Nur eigene aktive Einheiten können feuern.".to_string(),
        ));
    }
    if battle.units[tgt_idx].is_attacker || !battle.units[tgt_idx].is_active() {
        return Err(GameError::InvalidCommand(
            "Ziel muss eine lebende feindliche Einheit sein.".to_string(),
        ));
    }
    if battle.units[att_idx].has_fired {
        return Err(GameError::InvalidCommand(
            "Diese Einheit hat in dieser Runde bereits gefeuert.".to_string(),
        ));
    }
    if battle.units[att_idx].attack == 0 {
        return Err(GameError::InvalidCommand(
            "Diese Einheit besitzt keine Bewaffnung.".to_string(),
        ));
    }

    let dist = TacticalBattle::chebyshev(
        battle.units[att_idx].x,
        battle.units[att_idx].y,
        battle.units[tgt_idx].x,
        battle.units[tgt_idx].y,
    );
    if dist > battle.units[att_idx].weapon_range {
        return Err(GameError::InvalidCommand(format!(
            "Ziel außerhalb der Waffenreichweite ({dist} > {}).",
            battle.units[att_idx].weapon_range
        )));
    }

    let system_id = battle.system_id;
    let attack_bonus_pct = state.empire.effective_modifiers().combat_attack_bonus_pct;
    resolve_single_shot(battle, att_idx, tgt_idx, attack_bonus_pct);

    if !battle.has_active_defenders() {
        return Ok(vec![finalize_tactical_battle(state)]);
    }

    Ok(vec![GameEvent::TacticalActionPerformed { system_id }])
}

/// Zieht eine eigene Einheit aus der 2D-Taktikschlacht zurück (Schiff überlebt und kehrt zur Basis zurück).
pub fn tactical_retreat(state: &mut GameState, unit_id: u32) -> Result<Vec<GameEvent>, GameError> {
    let Some(battle) = state.active_tactical_combat.as_mut() else {
        return Err(GameError::InvalidCommand(
            "Keine aktive Taktikschlacht vorhanden.".to_string(),
        ));
    };

    let Some(idx) = battle.units.iter().position(|u| u.unit_id == unit_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Einheit #{unit_id} nicht gefunden."
        )));
    };
    if !battle.units[idx].is_attacker || !battle.units[idx].is_active() {
        return Err(GameError::InvalidCommand(
            "Nur eigene aktive Schiffe können sich zurückziehen.".to_string(),
        ));
    }

    battle.units[idx].retreated = true;
    let system_id = battle.system_id;

    if !battle.has_active_attackers() {
        return Ok(vec![finalize_tactical_battle(state)]);
    }

    Ok(vec![GameEvent::TacticalActionPerformed { system_id }])
}

/// Zieht alle aktiven eigenen Schiffe sofort aus der 2D-Taktikschlacht zurück.
pub fn tactical_retreat_all(state: &mut GameState) -> Result<Vec<GameEvent>, GameError> {
    let Some(battle) = state.active_tactical_combat.as_mut() else {
        return Err(GameError::InvalidCommand(
            "Keine aktive Taktikschlacht vorhanden.".to_string(),
        ));
    };

    let mut any_retreated = false;
    for unit in &mut battle.units {
        if unit.is_attacker && unit.is_active() {
            unit.retreated = true;
            any_retreated = true;
        }
    }
    if !any_retreated {
        return Err(GameError::InvalidCommand(
            "Keine eigenen aktiven Schiffe zum Zurückziehen vorhanden.".to_string(),
        ));
    }

    Ok(vec![finalize_tactical_battle(state)])
}

/// Beendet die Spieler-Phase einer Taktikrunde: KI-Verteidiger ziehen & feuern, Schilde laden nach.
pub fn tactical_end_round(state: &mut GameState) -> Result<Vec<GameEvent>, GameError> {
    let Some(battle) = state.active_tactical_combat.as_mut() else {
        return Err(GameError::InvalidCommand(
            "Keine aktive Taktikschlacht vorhanden.".to_string(),
        ));
    };

    let system_id = battle.system_id;
    run_ai_side_turn(battle, false, 0);

    // Runden-Log abschließen
    battle.rounds_log.push(CombatRoundLog {
        round: battle.round,
        attacker_damage_dealt: battle.current_round_att_dmg,
        defender_damage_dealt: battle.current_round_def_dmg,
        attacker_losses: battle.current_round_att_losses,
        defender_losses: battle.current_round_def_losses,
    });
    battle.current_round_att_dmg = 0;
    battle.current_round_def_dmg = 0;
    battle.current_round_att_losses = 0;
    battle.current_round_def_losses = 0;

    if !battle.has_active_attackers()
        || !battle.has_active_defenders()
        || battle.round >= MAX_COMBAT_ROUNDS
    {
        return Ok(vec![finalize_tactical_battle(state)]);
    }

    // M98: Fliegende Raketen/Torpedos weiterbewegen & Punktverteidigung (PD) auswerten
    let mut surviving_projectiles = Vec::new();
    for mut proj in std::mem::take(&mut battle.projectiles) {
        if let Some(tidx) = battle
            .units
            .iter()
            .position(|u| u.unit_id == proj.target_unit_id && u.is_active())
        {
            let tx = battle.units[tidx].x;
            let ty = battle.units[tidx].y;
            proj.x = (proj.x + tx) / 2;
            proj.y = (proj.y + ty) / 2;
            proj.turns_remaining = proj.turns_remaining.saturating_sub(1);
            if proj.turns_remaining == 0 {
                // Punktverteidigung (PD) fängt bis zu pd * 3 Schaden ab
                let pd_mitigation = battle.units[tidx].point_defense.saturating_mul(3);
                let final_dmg = proj.damage.saturating_sub(pd_mitigation);
                if final_dmg > 0 {
                    let (abs, bleed) = battle.units[tidx]
                        .shield_quadrants
                        .apply_hit(ShieldArc::Front, final_dmg);
                    battle.units[tidx].current_shields = battle.units[tidx].shield_quadrants.total();
                    let hull_dmg = bleed.saturating_sub(battle.units[tidx].armor);
                    battle.units[tidx].current_hp =
                        battle.units[tidx].current_hp.saturating_sub(hull_dmg);
                    let destroyed = battle.units[tidx].current_hp == 0;
                    if proj.is_attacker {
                        battle.current_round_att_dmg =
                            battle.current_round_att_dmg.saturating_add(abs + hull_dmg);
                        if destroyed {
                            battle.current_round_def_losses += 1;
                            battle
                                .defender_ships_lost
                                .push(battle.units[tidx].name.clone());
                        }
                    }
                    battle.last_shots.push(TacticalShot {
                        from_x: proj.x,
                        from_y: proj.y,
                        to_x: tx,
                        to_y: ty,
                        hit: true,
                        damage: abs + hull_dmg,
                        is_attacker: proj.is_attacker,
                        weapon_kind: WeaponVfxKind::Missile,
                        shield_damage: abs,
                        hull_damage: hull_dmg,
                        hit_arc: Some(ShieldArc::Front),
                        destroyed,
                        is_crit: false,
                    });
                } else {
                    battle.last_shots.push(TacticalShot {
                        from_x: tx,
                        from_y: ty,
                        to_x: proj.x,
                        to_y: proj.y,
                        hit: false,
                        damage: 0,
                        is_attacker: !proj.is_attacker,
                        weapon_kind: WeaponVfxKind::PointDefense,
                        shield_damage: 0,
                        hull_damage: 0,
                        hit_arc: None,
                        destroyed: false,
                        is_crit: false,
                    });
                }
            } else {
                surviving_projectiles.push(proj);
            }
        }
    }
    battle.projectiles = surviving_projectiles;

    // Nächste Runde vorbereiten: Bewegung/Feuer zurücksetzen, EMP & Cooldowns herunterzählen, Schilde 25% nachladen.
    battle.round += 1;
    for unit in &mut battle.units {
        if unit.is_active() {
            if unit.emp_stunned_turns > 0 {
                unit.emp_stunned_turns -= 1;
                unit.move_points = 0;
            } else {
                unit.move_points = unit.max_move_points;
            }
            unit.ability_cooldown = unit.ability_cooldown.saturating_sub(1);
            unit.has_fired = false;
            if unit.max_shields > 0 {
                let recharge = (unit.max_shields / 4).max(1);
                unit.current_shields = (unit.current_shields + recharge).min(unit.max_shields);
            }
        }
    }

    Ok(vec![GameEvent::TacticalActionPerformed { system_id }])
}

/// Wertet den Rest einer laufenden 2D-Taktikschlacht automatisch aus.
pub fn tactical_auto_resolve(state: &mut GameState) -> Result<Vec<GameEvent>, GameError> {
    if state.active_tactical_combat.is_none() {
        return Err(GameError::InvalidCommand(
            "Keine aktive Taktikschlacht vorhanden.".to_string(),
        ));
    }

    let attack_bonus_pct = state.empire.effective_modifiers().combat_attack_bonus_pct;
    while let Some(battle) = state.active_tactical_combat.as_mut() {
        run_ai_side_turn(battle, true, attack_bonus_pct);
        if !battle.has_active_defenders() {
            return Ok(vec![finalize_tactical_battle(state)]);
        }
        let events = tactical_end_round(state)?;
        if state.active_tactical_combat.is_none() {
            return Ok(events);
        }
    }

    Ok(Vec::new())
}

fn run_ai_side_turn(battle: &mut TacticalBattle, is_attacker_side: bool, attack_bonus_pct: i32) {
    let unit_indices: Vec<usize> = battle
        .units
        .iter()
        .enumerate()
        .filter(|(_, u)| u.is_attacker == is_attacker_side && u.is_active())
        .map(|(i, _)| i)
        .collect();

    for idx in unit_indices {
        if !battle.units[idx].is_active() {
            continue;
        }
        // Nächstes lebendes Ziel finden
        let ux = battle.units[idx].x;
        let uy = battle.units[idx].y;
        let target = battle
            .units
            .iter()
            .enumerate()
            .filter(|(_, u)| u.is_attacker != is_attacker_side && u.is_active())
            .min_by_key(|(_, u)| TacticalBattle::manhattan(ux, uy, u.x, u.y))
            .map(|(i, _)| i);

        let Some(tgt_idx) = target else {
            break;
        };

        // Schrittweise auf Ziel zubewegen, falls außer Waffenreichweite
        while battle.units[idx].move_points > 0 {
            let cur_x = battle.units[idx].x;
            let cur_y = battle.units[idx].y;
            let tx = battle.units[tgt_idx].x;
            let ty = battle.units[tgt_idx].y;
            if TacticalBattle::chebyshev(cur_x, cur_y, tx, ty) <= battle.units[idx].weapon_range {
                break;
            }
            let step_x = (tx - cur_x).signum();
            let step_y = (ty - cur_y).signum();
            let candidates = [
                (cur_x + step_x, cur_y),
                (cur_x, cur_y + step_y),
                (cur_x + step_x, cur_y + step_y),
            ];
            let mut moved = false;
            for (nx, ny) in candidates {
                if (nx != cur_x || ny != cur_y)
                    && (0..TACTICAL_GRID_W).contains(&nx)
                    && (0..TACTICAL_GRID_H).contains(&ny)
                    && !battle.is_occupied(nx, ny)
                    && TacticalBattle::manhattan(cur_x, cur_y, nx, ny)
                        <= battle.units[idx].move_points
                {
                    let cost = TacticalBattle::manhattan(cur_x, cur_y, nx, ny);
                    battle.units[idx].x = nx;
                    battle.units[idx].y = ny;
                    battle.units[idx].move_points -= cost;
                    moved = true;
                    break;
                }
            }
            if !moved {
                break;
            }
        }

        // Feuern, falls in Reichweite
        if !battle.units[idx].has_fired && battle.units[idx].attack > 0 {
            let dist = TacticalBattle::chebyshev(
                battle.units[idx].x,
                battle.units[idx].y,
                battle.units[tgt_idx].x,
                battle.units[tgt_idx].y,
            );
            if dist <= battle.units[idx].weapon_range {
                resolve_single_shot(battle, idx, tgt_idx, attack_bonus_pct);
            }
        }
    }
}

fn resolve_single_shot(
    battle: &mut TacticalBattle,
    att_idx: usize,
    tgt_idx: usize,
    attack_bonus_pct: i32,
) {
    let mut rng = battle.next_rng();
    let base_atk = battle.units[att_idx].attack;
    let factor = (100 + attack_bonus_pct).max(25) as u32;
    let atk = ((base_atk * factor) / 100).max(1);
    let is_attacker = battle.units[att_idx].is_attacker;
    let from_x = battle.units[att_idx].x;
    let from_y = battle.units[att_idx].y;
    let to_x = battle.units[tgt_idx].x;
    let to_y = battle.units[tgt_idx].y;

    let dist = TacticalBattle::chebyshev(from_x, from_y, to_x, to_y);
    let range_penalty = (dist - 2).max(0) * 5;
    let asteroid_cover = if battle
        .asteroids
        .iter()
        .any(|&(ax, ay)| (ax - to_x).abs() <= 1 && (ay - to_y).abs() <= 1)
    {
        15
    } else {
        0
    };
    let hit_chance = (70 + battle.units[att_idx].hit_chance_bonus
        - battle.units[tgt_idx].evasion
        - range_penalty
        - asteroid_cover)
        .clamp(15, 98) as u32;
    let roll = rng.gen_range(0..100_u32);
    battle.units[att_idx].has_fired = true;

    let weapon_kind = if battle.units[att_idx].is_starbase
        || matches!(
            battle.units[att_idx].hull_id.as_str(),
            "titan_hull" | "doom_star_hull" | "cruiser_hull"
        ) {
        WeaponVfxKind::Plasma
    } else if matches!(
        battle.units[att_idx].hull_id.as_str(),
        "destroyer_hull" | "battleship_hull"
    ) {
        WeaponVfxKind::Railgun
    } else {
        WeaponVfxKind::Beam
    };

    if roll >= hit_chance {
        battle.last_shots.push(TacticalShot {
            from_x,
            from_y,
            to_x,
            to_y,
            hit: false,
            damage: 0,
            is_attacker,
            weapon_kind,
            shield_damage: 0,
            hull_damage: 0,
            hit_arc: None,
            destroyed: false,
            is_crit: false,
        });
        return;
    }

    // M97: Schild-Quadranten & Flankier-Bonus (+20 % Schaden bei Heck-Treffer)
    let hit_arc = determine_hit_arc(
        from_x,
        from_y,
        to_x,
        to_y,
        battle.units[tgt_idx].facing,
    );
    let effective_atk = if hit_arc == ShieldArc::Rear {
        (atk * 120) / 100
    } else {
        atk
    };
    let (absorbed, rem) = if battle.units[tgt_idx].shield_quadrants.total() > 0 {
        let (abs, bleed) = battle.units[tgt_idx]
            .shield_quadrants
            .apply_hit(hit_arc, effective_atk);
        battle.units[tgt_idx].current_shields = battle.units[tgt_idx].shield_quadrants.total();
        (abs, bleed)
    } else {
        let abs = effective_atk.min(battle.units[tgt_idx].current_shields);
        battle.units[tgt_idx].current_shields =
            battle.units[tgt_idx].current_shields.saturating_sub(abs);
        (abs, effective_atk.saturating_sub(abs))
    };
    let hull_dmg = if rem > 0 {
        rem.saturating_sub(battle.units[tgt_idx].armor).max(1)
    } else {
        0
    };
    let total_dmg = absorbed.saturating_add(hull_dmg);

    if is_attacker {
        battle.current_round_att_dmg = battle.current_round_att_dmg.saturating_add(total_dmg);
    } else {
        battle.current_round_def_dmg = battle.current_round_def_dmg.saturating_add(total_dmg);
    }

    if hull_dmg > 0 {
        battle.units[tgt_idx].current_hp = battle.units[tgt_idx].current_hp.saturating_sub(hull_dmg);
        if battle.units[tgt_idx].current_hp == 0 {
            let lost_name = battle.units[tgt_idx].name.clone();
            if is_attacker {
                battle.current_round_def_losses += 1;
                battle.defender_ships_lost.push(lost_name);
            } else {
                battle.current_round_att_losses += 1;
                battle.attacker_ships_lost.push(lost_name);
            }
        }
    }

    let destroyed = battle.units[tgt_idx].current_hp == 0;
    battle.last_shots.push(TacticalShot {
        from_x,
        from_y,
        to_x,
        to_y,
        hit: true,
        damage: total_dmg,
        is_attacker,
        weapon_kind,
        shield_damage: absorbed,
        hull_damage: hull_dmg,
        hit_arc: Some(hit_arc),
        destroyed,
        is_crit: hit_arc == ShieldArc::Rear,
    });
}

fn finalize_tactical_battle(state: &mut GameState) -> GameEvent {
    let Some(mut battle) = state.active_tactical_combat.take() else {
        return GameEvent::NoOpExecuted;
    };

    if battle.current_round_att_dmg > 0
        || battle.current_round_def_dmg > 0
        || battle.current_round_att_losses > 0
        || battle.current_round_def_losses > 0
    {
        battle.rounds_log.push(CombatRoundLog {
            round: battle.round,
            attacker_damage_dealt: battle.current_round_att_dmg,
            defender_damage_dealt: battle.current_round_def_dmg,
            attacker_losses: battle.current_round_att_losses,
            defender_losses: battle.current_round_def_losses,
        });
    }

    // Nächstes sicheres Rückzugssystem ermitteln (1. eigene Kolonie, 2. erkundetes System, 3. beliebiges sicheres System)
    let player_id = state.empire.id;
    let fallback_system = find_safe_retreat_system(state, player_id, battle.system_id);

    let starbase_id = BuildingId(STAR_BASE_BUILDING_ID.to_string());
    let mut retreated_ships: Vec<(FleetId, ShipId)> = Vec::new();

    for unit in &battle.units {
        if unit.is_starbase {
            if unit.current_hp == 0 {
                if let Some(col_id) = unit.source_colony_id {
                    if let Some(col) = state.colonies.iter_mut().find(|c| c.id == col_id) {
                        col.buildings.retain(|b| b != &starbase_id);
                    }
                }
            }
            continue;
        }
        if let (Some(fid), Some(sid)) = (unit.source_fleet_id, unit.source_ship_id) {
            if let Some(fleet) = state.fleets.iter_mut().find(|f| f.id == fid) {
                if let Some(ship) = fleet.ships.iter_mut().find(|s| s.id == sid) {
                    ship.current_hp = unit.current_hp;
                }
            }
            if unit.retreated && unit.current_hp > 0 {
                retreated_ships.push((fid, sid));
            }
        }
    }

    // Zurückgezogene Schiffe in eigene Flotte am sicheren Rückzugssystem verlegen
    if !retreated_ships.is_empty() {
        if let Some(retreat_sys) = fallback_system {
            let mut extracted = Vec::new();
            for (fid, sid) in retreated_ships {
                state.auto_explore_fleets.remove(&fid);
                state.fleet_routes.remove(&fid);
                if let Some(fleet) = state.fleets.iter_mut().find(|f| f.id == fid) {
                    if let Some(pos) = fleet.ships.iter().position(|s| s.id == sid) {
                        extracted.push(fleet.ships.remove(pos));
                    }
                }
            }
            if !extracted.is_empty() {
                let new_fid = FleetId(state.next_fleet_id);
                state.next_fleet_id += 1;
                state.fleets.push(crate::fleet::Fleet {
                    id: new_fid,
                    owner: player_id,
                    name: "Rückzugsflotte".to_string(),
                    ships: extracted,
                    status: FleetStatus::Orbiting(retreat_sys),
                });
            }
        }
    }

    // Zerstörte Schiffe & leere Flotten bereinigen
    for fleet in &mut state.fleets {
        fleet.ships.retain(|s| s.current_hp > 0);
    }
    state.fleets.retain(|f| !f.ships.is_empty());

    let att_active = battle.has_active_attackers();
    let def_active = battle.has_active_defenders();
    let outcome = match (att_active, def_active) {
        (true, false) => CombatOutcome::AttackerVictory,
        (false, true) => CombatOutcome::DefenderVictory,
        _ => CombatOutcome::Draw,
    };

    let attacker_survivors = battle
        .units
        .iter()
        .filter(|u| u.is_attacker && u.current_hp > 0)
        .count();
    let defender_survivors = battle
        .units
        .iter()
        .filter(|u| !u.is_attacker && u.current_hp > 0)
        .count();

    let report_id = CombatReportId(state.next_combat_report_id);
    state.next_combat_report_id += 1;
    let system_id = battle.system_id;

    let total_lost = battle.attacker_ships_lost.len() + battle.defender_ships_lost.len();
    state.combat_reports.push(CombatReport {
        id: report_id,
        turn: state.turn,
        system_id,
        system_name: battle.system_name,
        attacker_name: battle.attacker_name,
        defender_name: battle.defender_name,
        outcome,
        rounds: battle.rounds_log,
        attacker_ships_lost: battle.attacker_ships_lost,
        defender_ships_lost: battle.defender_ships_lost,
        attacker_survivors,
        defender_survivors,
    });
    crate::archaeology::spawn_debris_field(state, system_id, total_lost);

    GameEvent::CombatResolved {
        report_id,
        system_id,
        outcome,
    }
}

/// Ermittelt das nächste sichere Rückzugssystem für zurückgezogene Spieler-Schiffe:
/// 1. Nächste eigene Kolonie ohne feindliche Flotten (`!= battle_system_id`),
/// 2. Nächstes erkundetes System ohne feindliche Flotten/Sternenbasen,
/// 3. Nächstes sicheres System in der Galaxie (`!= battle_system_id`).
fn find_safe_retreat_system(
    state: &GameState,
    player_id: EmpireId,
    battle_system_id: SystemId,
) -> Option<SystemId> {
    let origin = state.galaxy.system(battle_system_id)?;
    let starbase_id = BuildingId(STAR_BASE_BUILDING_ID.to_string());
    let is_safe = |sys_id: SystemId| -> bool {
        if sys_id == battle_system_id {
            return false;
        }
        let has_hostile_fleet = state.fleets.iter().any(|f| {
            f.owner != player_id
                && !state.is_peaceful_with(f.owner)
                && f.orbiting_system() == Some(sys_id)
                && !f.ships.is_empty()
        });
        if has_hostile_fleet {
            return false;
        }
        !state.colonies.iter().any(|c| {
            c.system_id == sys_id
                && c.owner != player_id
                && !state.is_peaceful_with(c.owner)
                && c.buildings.contains(&starbase_id)
        })
    };
    let dist_sq = |sys_id: SystemId| -> f32 {
        state
            .galaxy
            .system(sys_id)
            .map_or(f32::MAX, |s| (s.x - origin.x).powi(2) + (s.y - origin.y).powi(2))
    };

    // 1. Nächste sichere eigene Kolonie
    if let Some(sys_id) = state
        .colonies
        .iter()
        .filter(|c| c.owner == player_id && is_safe(c.system_id))
        .map(|c| c.system_id)
        .min_by(|&a, &b| dist_sq(a).total_cmp(&dist_sq(b)).then_with(|| a.cmp(&b)))
    {
        return Some(sys_id);
    }

    // 2. Nächstes sicheres erkundetes System
    if let Some(sys_id) = state
        .explored_systems
        .iter()
        .copied()
        .filter(|&sid| is_safe(sid))
        .min_by(|&a, &b| dist_sq(a).total_cmp(&dist_sq(b)).then_with(|| a.cmp(&b)))
    {
        return Some(sys_id);
    }

    // 3. Nächstes sicheres System in der Galaxie
    state
        .galaxy
        .systems
        .iter()
        .map(|s| s.id)
        .filter(|&sid| is_safe(sid))
        .min_by(|&a, &b| dist_sq(a).total_cmp(&dist_sq(b)).then_with(|| a.cmp(&b)))
}

/// Verschlechtert ein Planeten-Biom bei schwerem Orbital-Bombardement um 1 Stufe (M99).
#[must_use]
pub const fn degrade_biome_on_bombardment(biome: crate::galaxy::Biome) -> crate::galaxy::Biome {
    use crate::galaxy::Biome;
    match biome {
        Biome::Gaia => Biome::Terran,
        Biome::Terran | Biome::Ocean | Biome::Swamp => Biome::Arid,
        Biome::Arid | Biome::Desert | Biome::Tundra => Biome::Barren,
        Biome::Barren | Biome::Toxic | Biome::Radiated => Biome::Radiated,
    }
}

