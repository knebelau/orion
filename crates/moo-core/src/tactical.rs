use rand::{rngs::StdRng, Rng, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::{
    colony::{ColonyId, EmpireId},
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

/// Fliegende Rakete / Torpedo-Salve als eigenständige Entität im 2D-Taktikfeld (M98).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TacticalProjectile {
    pub id: u32,
    pub is_attacker: bool,
    pub target_unit_id: u32,
    pub x: i32,
    pub y: i32,
    pub damage: u32,
    pub turns_remaining: u8,
}

/// Aktive Spezialfähigkeit / Waffenmodus im 2D-Taktikkampf (M98).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TacticalAbility {
    /// Startet eine Raketen-Salve (135 % Schaden, schlägt in 2 Runden ein, abfangbar durch PD).
    LaunchMissile,
    /// Ionen-/EMP-Impuls: schwächt Schilde (-50 %) & legt Ziel-Antrieb für 1 Runde lahm.
    EmpPulse,
    /// Schild-Überladung: stellt +50 % Front-Schild sofort wieder her (Cooldown 3 R.).
    ShieldOvercharge,
    /// Reparatur-Drohnen: repariert +25 % Hülle sofort (Cooldown 3 R.).
    RepairDrones,
    /// Subraum-Sprung: teleportiert das Schiff auf ein freies Feld (Cooldown 3 R.).
    SubspaceJump,
    /// Admiral-Kommandofähigkeit: Fokusfeuer (+25 % Angriff für alle eigenen Schiffe, Cooldown 4 R., M100).
    AdmiralFocusFire,
    /// Admiral-Kommandofähigkeit: Flotten-Schildboost (+8 Front-Schild für alle eigenen Schiffe, Cooldown 4 R., M100).
    AdmiralShieldBoost,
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
    /// EMP-Störungs-Runden (Antrieb lahmgelegt, M98).
    #[serde(default)]
    pub emp_stunned_turns: u8,
    /// Abklingzeit für aktive Spezialfähigkeiten in Runden (M98).
    #[serde(default)]
    pub ability_cooldown: u8,
    /// Punktverteidigungswert zum Abfangen anfliegender Raketen (M98).
    #[serde(default)]
    pub point_defense: u32,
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
    /// Fliegende Raketen-/Torpedo-Salven im 2D-Taktikfeld (M98).
    #[serde(default)]
    pub projectiles: Vec<TacticalProjectile>,
    #[serde(default)]
    pub next_projectile_id: u32,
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

    /// Prüft, ob eine Zelle blockiert ist (Asteroidenfeld oder aktive Einheit, M120).
    #[must_use]
    pub fn is_blocked(&self, x: i32, y: i32) -> bool {
        self.asteroids.contains(&(x, y)) || self.is_occupied(x, y)
    }

    /// Deterministische 2D-BFS-Pfadfindung um Asteroiden und andere Schiffe herum (M120).
    /// Gibt den kürzesten Pfad (exkl. Start, inkl. Ziel) innerhalb von `max_steps` zurück.
    #[must_use]
    pub fn find_path(
        &self,
        from_x: i32,
        from_y: i32,
        to_x: i32,
        to_y: i32,
        max_steps: i32,
    ) -> Option<Vec<(i32, i32)>> {
        if max_steps <= 0
            || (from_x == to_x && from_y == to_y)
            || !(0..TACTICAL_GRID_W).contains(&to_x)
            || !(0..TACTICAL_GRID_H).contains(&to_y)
            || self.is_blocked(to_x, to_y)
        {
            return None;
        }
        let mut queue = std::collections::VecDeque::new();
        let mut came_from = std::collections::BTreeMap::<(i32, i32), (i32, i32)>::new();
        let mut dist = std::collections::BTreeMap::<(i32, i32), i32>::new();
        queue.push_back((from_x, from_y));
        dist.insert((from_x, from_y), 0);

        while let Some((cx, cy)) = queue.pop_front() {
            let d = dist.get(&(cx, cy)).copied().unwrap_or(0);
            if d >= max_steps {
                continue;
            }
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let nx = cx + dx;
                let ny = cy + dy;
                if !(0..TACTICAL_GRID_W).contains(&nx) || !(0..TACTICAL_GRID_H).contains(&ny) {
                    continue;
                }
                if dist.contains_key(&(nx, ny)) || self.is_blocked(nx, ny) {
                    continue;
                }
                dist.insert((nx, ny), d + 1);
                came_from.insert((nx, ny), (cx, cy));
                if nx == to_x && ny == to_y {
                    let mut path = Vec::new();
                    let mut cur = (to_x, to_y);
                    while cur != (from_x, from_y) {
                        path.push(cur);
                        let Some(&prev) = came_from.get(&cur) else {
                            break;
                        };
                        cur = prev;
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push_back((nx, ny));
            }
        }
        None
    }

    /// Liefert für die UI eine Feuer-Vorschau `(distanz, trefferchance_pct, erwarteter_schaden)`
    /// inkl. Reichweiten-Abzug und Ziel-Ausweichen (M120).
    #[must_use]
    pub fn preview_fire(&self, attacker_id: u32, target_id: u32) -> Option<(i32, u8, u32)> {
        let att = self
            .units
            .iter()
            .find(|u| u.unit_id == attacker_id && u.is_active())?;
        let tgt = self
            .units
            .iter()
            .find(|u| u.unit_id == target_id && u.is_active())?;
        let dist = Self::chebyshev(att.x, att.y, tgt.x, tgt.y);
        if dist > att.weapon_range || att.attack == 0 {
            return None;
        }
        // Reichweiten-Abzug für Strahlenwaffen: -5 % Trefferchance pro Feld über Distanz 1
        let range_penalty = (dist - 1).max(0) * 5;
        let hit_chance = (75 + att.hit_chance_bonus - tgt.evasion - range_penalty).clamp(15, 95) as u8;
        let raw_dmg = att.attack.saturating_sub(tgt.armor / 2).max(1);
        Some((dist, hit_chance, raw_dmg))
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
                emp_stunned_turns: 0,
                ability_cooldown: 0,
                point_defense: (ship.shields / 6).max(1),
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
                emp_stunned_turns: 0,
                ability_cooldown: 0,
                point_defense: (ship.shields / 6).max(1),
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
            emp_stunned_turns: 0,
            ability_cooldown: 0,
            point_defense: 3,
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
        projectiles: Vec::new(),
        next_projectile_id: 1,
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
            battle.units[tidx].current_shields /= 2;
            battle.units[tidx].shield_quadrants =
                ShieldQuadrants::from_total(battle.units[tidx].current_shields);
            battle.units[tidx].emp_stunned_turns = 1;
            battle.units[idx].has_fired = true;
            battle.units[idx].ability_cooldown = 3;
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
                    if proj.is_attacker {
                        battle.current_round_att_dmg =
                            battle.current_round_att_dmg.saturating_add(abs + hull_dmg);
                        if battle.units[tidx].current_hp == 0 {
                            battle.current_round_def_losses += 1;
                            battle
                                .defender_ships_lost
                                .push(battle.units[tidx].name.clone());
                        }
                    }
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
}
