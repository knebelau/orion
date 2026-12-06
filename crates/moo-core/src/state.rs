use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{
    colony::{Colony, ColonyId, ColonyYields, Empire, EmpireIncome},
    combat::{CombatReport, CombatReportId, PIRATE_EMPIRE_ID},
    data::GameDatabase,
    events::{ActiveEvent, EventId},
    fleet::{
        starter_ship_designs, Fleet, FleetId, FleetStatus, Ship, ShipDesign, ShipDesignId, ShipId,
    },
    galaxy::{Biome, Galaxy, MineralRichness, PlanetId, SystemId, DEFAULT_SYSTEM_COUNT},
};

/// Vollständiger, serialisierbarer Spielzustand von `moo-core`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    pub turn: u32,
    pub seed: u64,
    pub rng_counter: u64,
    pub galaxy: Galaxy,
    pub empire: Empire,
    pub colonies: Vec<Colony>,
    pub fleets: Vec<Fleet>,
    pub ship_designs: Vec<ShipDesign>,
    pub explored_systems: BTreeSet<SystemId>,
    pub pending_events: Vec<ActiveEvent>,
    pub event_flags: BTreeSet<String>,
    pub triggered_events: BTreeSet<EventId>,
    pub combat_reports: Vec<CombatReport>,
    pub next_colony_id: u32,
    pub next_fleet_id: u32,
    pub next_ship_id: u32,
    pub next_design_id: u32,
    pub next_active_event_id: u32,
    pub next_combat_report_id: u32,
}

impl GameState {
    /// Erzeugt den initialen Spielzustand für den angegebenen deterministischen Seed.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self::with_system_count(seed, DEFAULT_SYSTEM_COUNT)
    }

    /// Erzeugt einen neuen Spielzustand mit einer definierten Anzahl an Sternensystemen,
    /// einer initialen Heimatkolonie und den Startflotten im Heimatsystem.
    #[must_use]
    pub fn with_system_count(seed: u64, system_count: usize) -> Self {
        let galaxy = Galaxy::generate(seed, system_count);
        let empire = Empire::new_player();
        let mut colonies = Vec::new();
        let mut fleets = Vec::new();
        let mut explored_systems = BTreeSet::new();
        let mut next_colony_id = 1_u32;
        let mut next_fleet_id = 1_u32;
        let mut next_ship_id = 1_u32;

        // Heimatkolonie & Startflotten in System 0 anlegen.
        if let Some(home_system) = galaxy.systems.first() {
            explored_systems.insert(home_system.id);

            let home_planet = home_system
                .planets
                .iter()
                .find(|p| p.biome == Biome::Terran)
                .or_else(|| home_system.planets.first());

            if let Some(planet) = home_planet {
                colonies.push(Colony::new_home(
                    ColonyId(next_colony_id),
                    home_system.id,
                    planet,
                    empire.id,
                ));
                next_colony_id += 1;
            }

            fleets.push(Fleet {
                id: FleetId(next_fleet_id),
                owner: empire.id,
                name: "Aufklärer I".to_string(),
                ships: vec![Ship::new_scout(ShipId(next_ship_id))],
                status: FleetStatus::Orbiting(home_system.id),
            });
            next_fleet_id += 1;
            next_ship_id += 1;

            fleets.push(Fleet {
                id: FleetId(next_fleet_id),
                owner: empire.id,
                name: "Kolonieflotte I".to_string(),
                ships: vec![Ship::new_colony_ship(ShipId(next_ship_id))],
                status: FleetStatus::Orbiting(home_system.id),
            });
            next_fleet_id += 1;
            next_ship_id += 1;
        }

        // Neutrale Piraten-/Wächter-Flotten in bis zu 4 reichen Systemen (SystemId >= 2) platzieren.
        let mut guardian_count = 0_usize;
        for system in &galaxy.systems {
            if system.id.0 < 2 || guardian_count >= 4 {
                continue;
            }
            let has_rich_planet = system.planets.iter().any(|p| {
                matches!(
                    p.minerals,
                    MineralRichness::Rich | MineralRichness::UltraRich
                )
            });
            if has_rich_planet {
                guardian_count += 1;
                fleets.push(Fleet {
                    id: FleetId(next_fleet_id),
                    owner: PIRATE_EMPIRE_ID,
                    name: format!("Piraten-Wächter {}", guardian_count),
                    ships: vec![Ship::new_pirate_raider(ShipId(next_ship_id))],
                    status: FleetStatus::Orbiting(system.id),
                });
                next_fleet_id += 1;
                next_ship_id += 1;
            }
        }

        let ship_designs = starter_ship_designs();
        let next_design_id = (ship_designs.len() as u32) + 1;

        Self {
            turn: 1,
            seed,
            rng_counter: 0,
            galaxy,
            empire,
            colonies,
            fleets,
            ship_designs,
            explored_systems,
            pending_events: Vec::new(),
            event_flags: BTreeSet::new(),
            triggered_events: BTreeSet::new(),
            combat_reports: Vec::new(),
            next_colony_id,
            next_fleet_id,
            next_ship_id,
            next_design_id,
            next_active_event_id: 1,
            next_combat_report_id: 1,
        }
    }

    /// Liefert ein gespeichertes Schiffsdesign anhand seiner ID.
    #[must_use]
    pub fn ship_design(&self, id: ShipDesignId) -> Option<&ShipDesign> {
        self.ship_designs.iter().find(|d| d.id == id)
    }

    /// Liefert einen gespeicherten Kampfbericht anhand seiner ID.
    #[must_use]
    pub fn combat_report(&self, id: CombatReportId) -> Option<&CombatReport> {
        self.combat_reports.iter().find(|r| r.id == id)
    }

    /// Prüft, ob mindestens ein offenes Pflicht-Event vorliegt, das `EndTurn` blockiert.
    #[must_use]
    pub fn has_blocking_events(&self) -> bool {
        self.pending_events.iter().any(|e| e.mandatory)
    }

    /// Prüft, ob ein Sternensystem bereits vom Spieler erkundet wurde.
    #[must_use]
    pub fn is_explored(&self, system_id: SystemId) -> bool {
        self.explored_systems.contains(&system_id)
    }

    /// Liefert eine Flotte anhand ihrer `FleetId`.
    #[must_use]
    pub fn fleet(&self, fleet_id: FleetId) -> Option<&Fleet> {
        self.fleets.iter().find(|f| f.id == fleet_id)
    }

    /// Liefert alle Flotten, die sich aktuell im Orbit eines Systems befinden.
    #[must_use]
    pub fn fleets_orbiting(&self, system_id: SystemId) -> Vec<&Fleet> {
        self.fleets
            .iter()
            .filter(|f| f.orbiting_system() == Some(system_id))
            .collect()
    }

    /// Liefert die erste Spieler-Flotte mit Kolonieschiff im Orbit des angegebenen Systems.
    #[must_use]
    pub fn colonizer_fleet_in_system(&self, system_id: SystemId) -> Option<FleetId> {
        self.fleets
            .iter()
            .find(|f| {
                f.owner == self.empire.id
                    && f.orbiting_system() == Some(system_id)
                    && f.can_colonize()
            })
            .map(|f| f.id)
    }

    /// Liefert die Kolonie auf einem bestimmten Planeten (falls vorhanden).
    #[must_use]
    pub fn colony_on_planet(&self, planet_id: PlanetId) -> Option<&Colony> {
        self.colonies.iter().find(|c| c.planet_id == planet_id)
    }

    /// Prüft, ob in einem Sternensystem mindestens eine Kolonie des Spielers existiert.
    #[must_use]
    pub fn system_has_colony(&self, system_id: SystemId) -> bool {
        self.colonies
            .iter()
            .any(|c| c.system_id == system_id && c.owner == self.empire.id)
    }

    /// Berechnet die aktuellen Pro-Runde-Erträge einer Kolonie.
    #[must_use]
    pub fn colony_yields(&self, colony_id: ColonyId, db: &GameDatabase) -> Option<ColonyYields> {
        let colony = self.colonies.iter().find(|c| c.id == colony_id)?;
        let planet = self.galaxy.planet(colony.planet_id)?;
        Some(colony.yields(planet, db))
    }

    /// Berechnet das gesamte Pro-Runde-Einkommen des Spieler-Imperiums.
    #[must_use]
    pub fn empire_income(&self, db: &GameDatabase) -> EmpireIncome {
        let mut income = EmpireIncome::default();
        for colony in &self.colonies {
            if colony.owner != self.empire.id {
                continue;
            }
            income.total_population += colony.population;
            if let Some(planet) = self.galaxy.planet(colony.planet_id) {
                let y = colony.yields(planet, db);
                income.credits_per_turn += y.credits;
                income.research_per_turn += y.research;
            }
        }
        income
    }
}
