mod actions;
mod invasion;

pub use actions::*;
pub use invasion::*;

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

/// Visueller Waffentyp für 2D-Taktikkampf-VFX (M133).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WeaponVfxKind {
    #[default]
    Beam,
    Plasma,
    Railgun,
    Missile,
    Emp,
    PointDefense,
}

/// Ein abgefeuerter Schuss zur visuellen Darstellung (Waffenstrahlen, Projektile, Treffer-VFX) im UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TacticalShot {
    pub from_x: i32,
    pub from_y: i32,
    pub to_x: i32,
    pub to_y: i32,
    pub hit: bool,
    pub damage: u32,
    pub is_attacker: bool,
    #[serde(default)]
    pub weapon_kind: WeaponVfxKind,
    #[serde(default)]
    pub shield_damage: u32,
    #[serde(default)]
    pub hull_damage: u32,
    #[serde(default)]
    pub hit_arc: Option<ShieldArc>,
    #[serde(default)]
    pub destroyed: bool,
    #[serde(default)]
    pub is_crit: bool,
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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


#[cfg(test)]
mod tests;
