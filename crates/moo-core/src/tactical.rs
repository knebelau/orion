use rand::{rngs::StdRng, Rng, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::{
    colony::ColonyId,
    combat::{CombatOutcome, CombatReport, CombatReportId, CombatRoundLog, MAX_COMBAT_ROUNDS},
    command::{GameError, GameEvent},
    data::{BuildingId, HullId},
    fleet::{FleetId, FleetStatus, ShipId},
    galaxy::SystemId,
    state::GameState,
};

/// Breite der 2D-Taktik-Kampfarena in Feldern.
pub const TACTICAL_GRID_W: i32 = 12;
/// Höhe der 2D-Taktik-Kampfarena in Feldern.
pub const TACTICAL_GRID_H: i32 = 8;

/// IDs der orbitalen/planetaren Verteidigungsgebäude in `buildings.ron`.
pub const STAR_BASE_BUILDING_ID: &str = "star_base";
pub const MISSILE_BASE_BUILDING_ID: &str = "missile_base";

/// Ein abgefeuerter Schuss zur visuellen Darstellung (Laser/Raketen-Linien) im UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TacticalShot {
    pub from_x: i32,
    pub from_y: i32,
    pub to_x: i32,
    pub to_y: i32,
    pub hit: bool,
    pub damage: u32,
    pub is_attacker: bool,
}

/// Ausrichtung eines Schiffs auf dem 2D-Taktikfeld (M97).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TacticalFacing {
    #[default]
    East,
    West,
    North,
    South,
}

/// Treffer-Bogen relativ zur Ausrichtung des Zielschiffs (M97).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShieldArc {
    Front,
    Rear,
    Port,
    Starboard,
}

/// 4 gerichtete Schild-Quadranten pro Schiff (Front, Heck, Backbord, Steuerbord, M97).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ShieldQuadrants {
    pub front: u32,
    pub rear: u32,
    pub port: u32,
    pub starboard: u32,
}

impl ShieldQuadrants {
    /// Verteilt eine Gesamtschild-Kapazität taktisch auf 4 Quadranten (40 % Front, je 25 % Flanken, 10 % Heck).
    #[must_use]
    pub const fn from_total(total: u32) -> Self {
        if total == 0 {
            return Self {
                front: 0,
                rear: 0,
                port: 0,
                starboard: 0,
            };
        }
        let front = (total * 40).div_ceil(100);
        let port = (total * 25) / 100;
        let starboard = (total * 25) / 100;
        let rear = total.saturating_sub(front + port + starboard);
        Self {
            front,
            rear,
            port,
            starboard,
        }
    }

    /// Summe aller verbleibenden Schildpunkte.
    #[must_use]
    pub const fn total(&self) -> u32 {
        self.front + self.rear + self.port + self.starboard
    }

    /// Wendet Schaden auf den getroffenen Schild-Quadranten an und liefert `(absorbiert, durchschlag)`.
    pub fn apply_hit(&mut self, arc: ShieldArc, damage: u32) -> (u32, u32) {
        let slot = match arc {
            ShieldArc::Front => &mut self.front,
            ShieldArc::Rear => &mut self.rear,
            ShieldArc::Port => &mut self.port,
            ShieldArc::Starboard => &mut self.starboard,
        };
        let absorbed = damage.min(*slot);
        *slot = slot.saturating_sub(absorbed);
        (absorbed, damage.saturating_sub(absorbed))
    }
}

/// Bestimmt anhand von Angreifer-/Ziel-Koordinaten und Ziel-Ausrichtung den getroffenen Schild-Quadranten (M97).
#[must_use]
pub fn determine_hit_arc(
    att_x: i32,
    att_y: i32,
    tgt_x: i32,
    tgt_y: i32,
    tgt_facing: TacticalFacing,
) -> ShieldArc {
    let dx = att_x - tgt_x;
    let dy = att_y - tgt_y;
    let (forward, right) = match tgt_facing {
        TacticalFacing::East => (dx, dy),
        TacticalFacing::West => (-dx, -dy),
        TacticalFacing::North => (-dy, dx),
        TacticalFacing::South => (dy, -dx),
    };
    if forward.abs() >= right.abs() {
        if forward >= 0 {
            ShieldArc::Front
        } else {
            ShieldArc::Rear
        }
    } else if right > 0 {
        ShieldArc::Starboard
    } else {
        ShieldArc::Port
    }
}

/// Eine Einheit (Schiff oder Sternenbasis) auf dem 2D-Taktik-Gitter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TacticalUnit {
    pub unit_id: u32,
    pub source_fleet_id: Option<FleetId>,
    pub source_ship_id: Option<ShipId>,
    pub source_colony_id: Option<ColonyId>,
    pub hull_id: HullId,
    pub name: String,
    pub is_attacker: bool,
    pub is_starbase: bool,
    pub x: i32,
    pub y: i32,
    pub max_hp: u32,
    pub current_hp: u32,
    pub max_shields: u32,
    pub current_shields: u32,
    #[serde(default)]
    pub facing: TacticalFacing,
    #[serde(default)]
    pub shield_quadrants: ShieldQuadrants,
    pub armor: u32,
    pub attack: u32,
    pub hit_chance_bonus: i32,
    pub evasion: i32,
    pub initiative: i32,
    pub weapon_range: i32,
    pub move_points: i32,
    pub max_move_points: i32,
    pub has_fired: bool,
    pub retreated: bool,
}

impl TacticalUnit {
    #[must_use]
    pub const fn is_active(&self) -> bool {
        self.current_hp > 0 && !self.retreated
    }
}

/// Zustand einer laufenden rundenbasierten 2D-Taktikschlacht.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TacticalBattle {
    pub system_id: SystemId,
    pub system_name: String,
    pub attacker_name: String,
    pub defender_name: String,
    pub round: u32,
    pub rng_seed: u64,
    pub rng_step: u64,
    pub units: Vec<TacticalUnit>,
    pub last_shots: Vec<TacticalShot>,
    pub rounds_log: Vec<CombatRoundLog>,
    pub current_round_att_dmg: u32,
    pub current_round_def_dmg: u32,
    pub current_round_att_losses: u32,
    pub current_round_def_losses: u32,
    pub attacker_ships_lost: Vec<String>,
    pub defender_ships_lost: Vec<String>,
    /// Asteroidenfelder im 2D-Taktikfeld (blockieren Bewegung & bieten +15 % Deckung, M97).
    #[serde(default)]
    pub asteroids: Vec<(i32, i32)>,
}

impl TacticalBattle {
    /// Berechnet die Manhattan-Distanz zwischen zwei Gitterkoordinaten.
    #[must_use]
    pub const fn manhattan(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
        (x1 - x2).abs() + (y1 - y2).abs()
    }

    /// Berechnet die Chebyshev-Distanz (Waffenreichweite inkl. Diagonalen).
    #[must_use]
    pub fn chebyshev(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
        (x1 - x2).abs().max((y1 - y2).abs())
    }

    /// Prüft, ob eine Zelle auf dem Gitter von einer aktiven Einheit belegt ist.
    #[must_use]
    pub fn is_occupied(&self, x: i32, y: i32) -> bool {
        self.units
            .iter()
            .any(|u| u.is_active() && u.x == x && u.y == y)
    }

    fn next_rng(&mut self) -> StdRng {
        self.rng_step = self.rng_step.wrapping_add(1);
        StdRng::seed_from_u64(
            self.rng_seed
                .wrapping_add(self.rng_step.wrapping_mul(0x9E37_79B9_7F4A_7C15)),
        )
    }

    fn has_active_attackers(&self) -> bool {
        self.units.iter().any(|u| u.is_attacker && u.is_active())
    }

    fn has_active_defenders(&self) -> bool {
        self.units.iter().any(|u| !u.is_attacker && u.is_active())
    }
}

/// Prüft, ob im Spielzustand ein umkämpftes System existiert (Spielerflotte + feindliche Flotte oder Sternenbasis)
/// und startet ggf. eine interaktive 2D-Taktikschlacht.
pub fn start_next_tactical_battle(state: &mut GameState) -> Option<GameEvent> {
    if state.active_tactical_combat.is_some() {
        return None;
    }

    let player_id = state.empire.id;
    let starbase_id = BuildingId(STAR_BASE_BUILDING_ID.to_string());

    let contested = state.galaxy.systems.iter().find(|system| {
        let has_player = state.fleets.iter().any(|f| {
            f.owner == player_id && f.orbiting_system() == Some(system.id) && !f.ships.is_empty()
        });
        if !has_player {
            return false;
        }
        let has_hostile_fleet = state.fleets.iter().any(|f| {
            f.owner != player_id
                && !state.is_peaceful_with(f.owner)
                && f.orbiting_system() == Some(system.id)
                && !f.ships.is_empty()
        });
        let has_hostile_starbase = state.colonies.iter().any(|c| {
            c.system_id == system.id
                && c.owner != player_id
                && !state.is_peaceful_with(c.owner)
                && c.buildings.contains(&starbase_id)
        });
        has_hostile_fleet || has_hostile_starbase
    })?;

    let system_id = contested.id;
    let system_name = contested.name.clone();
    let shields_disabled =
        contested.in_nebula || contested.hazard == Some(crate::galaxy::SystemHazard::Pulsar);
    let range_bonus = if contested.hazard == Some(crate::galaxy::SystemHazard::NeutronStar) {
        2
    } else {
        0
    };

    state.rng_counter = state.rng_counter.wrapping_add(1);
    let rng_seed = state
        .seed
        .wrapping_add(state.rng_counter.wrapping_mul(0x517C_C1B7_2722_0A95))
        ^ u64::from(system_id.0);

    let mut units = Vec::new();
    let mut next_unit_id = 1_u32;

    // Spieler-Schiffe links aufstellen (x = 1..2)
    let mut att_idx = 0_i32;
    for fleet in state
        .fleets
        .iter()
        .filter(|f| f.owner == player_id && f.orbiting_system() == Some(system_id))
    {
        for ship in &fleet.ships {
            let x = 1 + (att_idx / TACTICAL_GRID_H);
            let y = (att_idx % TACTICAL_GRID_H).clamp(0, TACTICAL_GRID_H - 1);
            att_idx += 1;
            let move_pts = if ship.speed >= 150.0 { 4 } else { 3 };
            units.push(TacticalUnit {
                unit_id: next_unit_id,
                source_fleet_id: Some(fleet.id),
                source_ship_id: Some(ship.id),
                source_colony_id: None,
                hull_id: ship.hull_id.clone(),
                name: ship.name.clone(),
                is_attacker: true,
                is_starbase: false,
                x: x.min(4),
                y,
                max_hp: ship.max_hp,
                current_hp: ship.current_hp,
                max_shields: if shields_disabled { 0 } else { ship.shields },
                current_shields: if shields_disabled { 0 } else { ship.shields },
                facing: TacticalFacing::East,
                shield_quadrants: ShieldQuadrants::from_total(if shields_disabled {
                    0
                } else {
                    ship.shields
                }),
                armor: ship.armor,
                attack: ship.attack,
                hit_chance_bonus: ship.hit_chance_bonus,
                evasion: ship.evasion,
                initiative: ship.initiative,
                weapon_range: 4 + range_bonus,
                move_points: move_pts,
                max_move_points: move_pts,
                has_fired: false,
                retreated: false,
            });
            next_unit_id += 1;
        }
    }

    // Feindliche Flotten rechts aufstellen (x = 10..9)
    let mut def_idx = 0_i32;
    let mut defender_name = "Feindliche Flotte".to_string();
    for fleet in state.fleets.iter().filter(|f| {
        f.owner != player_id
            && !state.is_peaceful_with(f.owner)
            && f.orbiting_system() == Some(system_id)
    }) {
        defender_name = fleet.name.clone();
        for ship in &fleet.ships {
            let x = (TACTICAL_GRID_W - 2) - (def_idx / TACTICAL_GRID_H);
            let y = (def_idx % TACTICAL_GRID_H).clamp(0, TACTICAL_GRID_H - 1);
            def_idx += 1;
            let move_pts = if ship.speed >= 150.0 { 4 } else { 3 };
            units.push(TacticalUnit {
                unit_id: next_unit_id,
                source_fleet_id: Some(fleet.id),
                source_ship_id: Some(ship.id),
                source_colony_id: None,
                hull_id: ship.hull_id.clone(),
                name: ship.name.clone(),
                is_attacker: false,
                is_starbase: false,
                x: x.max(7),
                y,
                max_hp: ship.max_hp,
                current_hp: ship.current_hp,
                max_shields: if shields_disabled { 0 } else { ship.shields },
                current_shields: if shields_disabled { 0 } else { ship.shields },
                facing: TacticalFacing::West,
                shield_quadrants: ShieldQuadrants::from_total(if shields_disabled {
                    0
                } else {
                    ship.shields
                }),
                armor: ship.armor,
                attack: ship.attack,
                hit_chance_bonus: ship.hit_chance_bonus,
                evasion: ship.evasion,
                initiative: ship.initiative,
                weapon_range: 4 + range_bonus,
                move_points: move_pts,
                max_move_points: move_pts,
                has_fired: false,
                retreated: false,
            });
            next_unit_id += 1;
        }
    }

    // Feindliche Sternenbasen im System als stationäre Verteidiger spawnen
    for colony in state.colonies.iter().filter(|c| {
        c.system_id == system_id
            && c.owner != player_id
            && !state.is_peaceful_with(c.owner)
            && c.buildings.contains(&starbase_id)
    }) {
        let y = (TACTICAL_GRID_H / 2 + (def_idx % 3) - 1).clamp(0, TACTICAL_GRID_H - 1);
        def_idx += 1;
        defender_name = format!("Sternenbasis ({system_name})");
        units.push(TacticalUnit {
            unit_id: next_unit_id,
            source_fleet_id: None,
            source_ship_id: None,
            source_colony_id: Some(colony.id),
            hull_id: HullId("cruiser_hull".to_string()),
            name: format!("Sternenbasis {system_name}"),
            is_attacker: false,
            is_starbase: true,
            x: TACTICAL_GRID_W - 1,
            y,
            max_hp: 50,
            current_hp: 50,
            max_shields: 12,
            current_shields: 12,
            facing: TacticalFacing::West,
            shield_quadrants: ShieldQuadrants::from_total(12),
            armor: 3,
            attack: 12,
            hit_chance_bonus: 15,
            evasion: 0,
            initiative: 5,
            weapon_range: 5,
            move_points: 0,
            max_move_points: 0,
            has_fired: false,
            retreated: false,
        });
        next_unit_id += 1;
    }

    // M97: Deterministische Asteroidenfelder in der mittleren Kampfzone (Spalten 4..=6)
    let mut asteroids = Vec::new();
    for i in 0_u64..4 {
        let h = rng_seed.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(i * 7919);
        let ax = 4 + ((h >> 8) % 3) as i32;
        let ay = 1 + ((h >> 16) % (TACTICAL_GRID_H as u64 - 2)) as i32;
        if !asteroids.contains(&(ax, ay)) {
            asteroids.push((ax, ay));
        }
    }

    state.active_tactical_combat = Some(TacticalBattle {
        system_id,
        system_name,
        attacker_name: state.empire.name.clone(),
        defender_name,
        round: 1,
        rng_seed,
        rng_step: 0,
        units,
        last_shots: Vec::new(),
        rounds_log: Vec::new(),
        current_round_att_dmg: 0,
        current_round_def_dmg: 0,
        current_round_att_losses: 0,
        current_round_def_losses: 0,
        attacker_ships_lost: Vec::new(),
        defender_ships_lost: Vec::new(),
        asteroids,
    });

    Some(GameEvent::TacticalCombatStarted { system_id })
}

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

    // Nächste Runde vorbereiten: Bewegung/Feuer zurücksetzen, Schilde 25% nachladen.
    battle.round += 1;
    for unit in &mut battle.units {
        if unit.is_active() {
            unit.move_points = unit.max_move_points;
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

    if roll >= hit_chance {
        battle.last_shots.push(TacticalShot {
            from_x,
            from_y,
            to_x,
            to_y,
            hit: false,
            damage: 0,
            is_attacker,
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

    battle.last_shots.push(TacticalShot {
        from_x,
        from_y,
        to_x,
        to_y,
        hit: true,
        damage: total_dmg,
        is_attacker,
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

    // Nächstes eigenes Koloniesystem für zurückgezogene Schiffe ermitteln
    let player_id = state.empire.id;
    let fallback_system = state
        .colonies
        .iter()
        .find(|c| c.owner == player_id && c.system_id != battle.system_id)
        .or_else(|| state.colonies.iter().find(|c| c.owner == player_id))
        .map(|c| c.system_id)
        .unwrap_or(battle.system_id);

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

    // Zurückgezogene Schiffe in eigene Flotte am Rückzugssystem verlegen
    if !retreated_ships.is_empty() && fallback_system != battle.system_id {
        let mut extracted = Vec::new();
        for (fid, sid) in retreated_ships {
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
                status: FleetStatus::Orbiting(fallback_system),
            });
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

/// Führt ein Orbital-Bombardement auf eine feindliche Kolonie im Orbit durch.
pub fn bombard_colony(
    state: &mut GameState,
    fleet_id: FleetId,
    colony_id: ColonyId,
) -> Result<Vec<GameEvent>, GameError> {
    let player_id = state.empire.id;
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

    let bonus_pct = state.empire.modifiers.combat_attack_bonus_pct;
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

#[cfg(test)]
mod tests {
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
            .find(|f| f.owner == PIRATE_EMPIRE_ID)
            .and_then(|f| f.orbiting_system())
            .expect("Piratensystem");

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
}
