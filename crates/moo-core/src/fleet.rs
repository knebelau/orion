use serde::{Deserialize, Serialize};

use crate::{
    colony::EmpireId,
    data::HullId,
    galaxy::{StarSystem, SystemId},
};

/// Standard-Geschwindigkeit eines Aufklärers (Galaxie-Einheiten pro Runde).
pub const SCOUT_SPEED: f32 = 150.0;
/// Standard-Geschwindigkeit eines Kolonieschiffs (Galaxie-Einheiten pro Runde).
pub const COLONY_SHIP_SPEED: f32 = 110.0;

/// Eindeutige ID einer Flotte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct FleetId(pub u32);

/// Eindeutige ID eines einzelnen Schiffs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ShipId(pub u32);

/// Ein einzelnes Raumschiff innerhalb einer Flotte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ship {
    pub id: ShipId,
    pub name: String,
    pub hull_id: HullId,
    pub speed: f32,
    pub can_colonize: bool,
}

impl Ship {
    #[must_use]
    pub fn new_scout(id: ShipId) -> Self {
        Self {
            id,
            name: "Aufklärer".to_string(),
            hull_id: HullId("scout_hull".to_string()),
            speed: SCOUT_SPEED,
            can_colonize: false,
        }
    }

    #[must_use]
    pub fn new_colony_ship(id: ShipId) -> Self {
        Self {
            id,
            name: "Kolonieschiff".to_string(),
            hull_id: HullId("colony_hull".to_string()),
            speed: COLONY_SHIP_SPEED,
            can_colonize: true,
        }
    }
}

/// Aktueller Bewegungszustand einer Flotte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FleetStatus {
    /// Die Flotte befindet sich im Orbit eines Sternensystems.
    Orbiting(SystemId),
    /// Die Flotte befindet sich auf dem Flug zwischen zwei Systemen.
    InTransit {
        origin: SystemId,
        destination: SystemId,
        turns_remaining: u32,
        total_turns: u32,
    },
}

/// Eine Flotte aus einem oder mehreren Raumschiffen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fleet {
    pub id: FleetId,
    pub owner: EmpireId,
    pub name: String,
    pub ships: Vec<Ship>,
    pub status: FleetStatus,
}

impl Fleet {
    /// Geschwindigkeit der Flotte (bestimmt durch das langsamste Schiff).
    #[must_use]
    pub fn speed(&self) -> f32 {
        self.ships
            .iter()
            .map(|s| s.speed)
            .fold(f32::INFINITY, f32::min)
            .min(1000.0)
    }

    /// Prüft, ob mindestens ein Schiff dieser Flotte Planeten kolonisieren kann.
    #[must_use]
    pub fn can_colonize(&self) -> bool {
        self.ships.iter().any(|s| s.can_colonize)
    }

    /// Liefert die aktuelle System-ID, falls die Flotte im Orbit ist.
    #[must_use]
    pub const fn orbiting_system(&self) -> Option<SystemId> {
        match self.status {
            FleetStatus::Orbiting(sys) => Some(sys),
            FleetStatus::InTransit { .. } => None,
        }
    }
}

/// Berechnet die Reisezeit in Runden zwischen zwei Sternensystemen.
#[must_use]
pub fn calculate_travel_turns(origin: &StarSystem, destination: &StarSystem, speed: f32) -> u32 {
    if origin.id == destination.id {
        return 0;
    }
    let dx = destination.x - origin.x;
    let dy = destination.y - origin.y;
    let distance = (dx * dx + dy * dy).sqrt();
    let effective_speed = speed.max(1.0);
    (distance / effective_speed).ceil().max(1.0) as u32
}
