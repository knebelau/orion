use serde::{Deserialize, Serialize};

use crate::{
    colony::{Colony, ColonyId, ColonyYields, Empire, EmpireIncome},
    data::GameDatabase,
    galaxy::{Biome, Galaxy, PlanetId, SystemId, DEFAULT_SYSTEM_COUNT},
};

/// Vollständiger, serialisierbarer Spielzustand von `moo-core`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    pub turn: u32,
    pub seed: u64,
    pub galaxy: Galaxy,
    pub empire: Empire,
    pub colonies: Vec<Colony>,
}

impl GameState {
    /// Erzeugt den initialen Spielzustand für den angegebenen deterministischen Seed.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self::with_system_count(seed, DEFAULT_SYSTEM_COUNT)
    }

    /// Erzeugt einen neuen Spielzustand mit einer definierten Anzahl an Sternensystemen
    /// und einer initialen Heimatkolonie im Startsystem.
    #[must_use]
    pub fn with_system_count(seed: u64, system_count: usize) -> Self {
        let galaxy = Galaxy::generate(seed, system_count);
        let empire = Empire::new_player();
        let mut colonies = Vec::new();

        // Heimatkolonie auf dem garantierten terranischen Startplaneten in System 0 gründen.
        if let Some(home_system) = galaxy.systems.first() {
            let home_planet = home_system
                .planets
                .iter()
                .find(|p| p.biome == Biome::Terran)
                .or_else(|| home_system.planets.first());

            if let Some(planet) = home_planet {
                colonies.push(Colony::new_home(
                    ColonyId(1),
                    home_system.id,
                    planet,
                    empire.id,
                ));
            }
        }

        Self {
            turn: 1,
            seed,
            galaxy,
            empire,
            colonies,
        }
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
