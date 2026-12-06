use serde::{Deserialize, Serialize};

use crate::galaxy::{Biome, MineralRichness, Planet, PlanetId, PlanetSize, SystemId};

/// Schwellwert für Bevölkerungswachstum (+1 Bevölkerung bei Erreichen).
pub const GROWTH_THRESHOLD: i32 = 20;
/// Schwellwert für Bevölkerungsschwund (-1 Bevölkerung bei Unterschreiten).
pub const STARVATION_THRESHOLD: i32 = -20;
/// Startbevölkerung der Heimatkolonie.
pub const HOME_START_POPULATION: u32 = 6;
/// Start-Credits eines Imperiums.
pub const STARTING_CREDITS: i32 = 100;

/// Eindeutige ID eines Imperiums.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EmpireId(pub u32);

/// Eindeutige ID einer Kolonie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ColonyId(pub u32);

/// Spieler- oder KI-Imperium mit globalen Ressourcen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Empire {
    pub id: EmpireId,
    pub name: String,
    pub credits: i32,
    pub research_points: i32,
}

impl Empire {
    #[must_use]
    pub fn new_player() -> Self {
        Self {
            id: EmpireId(0),
            name: "Terranische Föderation".to_string(),
            credits: STARTING_CREDITS,
            research_points: 0,
        }
    }
}

/// Berechnete Pro-Runde-Erträge einer einzelnen Kolonie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ColonyYields {
    pub food_produced: i32,
    pub food_consumed: i32,
    pub food_net: i32,
    pub production: i32,
    pub research: i32,
    pub credits: i32,
}

/// Aggregierte Pro-Runde-Erträge eines gesamten Imperiums.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EmpireIncome {
    pub credits_per_turn: i32,
    pub research_per_turn: i32,
    pub total_population: u32,
}

/// Eine besiedelte Kolonie auf einem Planeten.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Colony {
    pub id: ColonyId,
    pub system_id: SystemId,
    pub planet_id: PlanetId,
    pub owner: EmpireId,
    pub population: u32,
    pub max_population: u32,
    pub growth_progress: i32,
    pub farmers: u32,
    pub workers: u32,
    pub scientists: u32,
}

impl Colony {
    /// Erzeugt die Start-Heimatkolonie auf dem angegebenen Planeten.
    #[must_use]
    pub fn new_home(
        id: ColonyId,
        system_id: SystemId,
        planet: &Planet,
        owner: EmpireId,
    ) -> Self {
        let max_population = max_population_for_size(planet.size).max(HOME_START_POPULATION);
        let population = HOME_START_POPULATION.min(max_population);

        // Ausgewogene Startverteilung (z. B. bei 6 Pop: 3 Bauern -> genau 0 Überschuss oder 4/1/1).
        // Bei Terran (2 Nahrung/Bauer) liefern 4 Bauern 8 Nahrung -> +2 Überschuss für direktes Wachstum!
        let farmers = (population * 2 / 3).max(1);
        let remaining = population.saturating_sub(farmers);
        let workers = remaining.div_ceil(2);
        let scientists = remaining.saturating_sub(workers);

        Self {
            id,
            system_id,
            planet_id: planet.id,
            owner,
            population,
            max_population,
            growth_progress: 0,
            farmers,
            workers,
            scientists,
        }
    }

    /// Berechnet die Pro-Runde-Erträge dieser Kolonie anhand der Planeteneigenschaften.
    #[must_use]
    pub fn yields(&self, planet: &Planet) -> ColonyYields {
        let food_per_farmer = food_per_farmer_for_biome(planet.biome);
        let prod_per_worker = production_per_worker_for_minerals(planet.minerals);

        let food_produced = (self.farmers as i32) * food_per_farmer;
        let food_consumed = self.population as i32;
        let food_net = food_produced - food_consumed;
        let production = (self.workers as i32) * prod_per_worker;
        let research = (self.scientists as i32) * 3;
        // Grundsteuern pro Bevölkerungseinheit + Handelsgüter-Anteil aus überschüssiger Produktion.
        let credits = (self.population as i32) * 2 + production / 2;

        ColonyYields {
            food_produced,
            food_consumed,
            food_net,
            production,
            research,
            credits,
        }
    }

    /// Wendet das Bevölkerungswachstum für eine Runde an und gibt `Some(new_pop)` zurück,
    /// falls sich die Bevölkerung verändert hat.
    pub fn advance_population(&mut self, food_net: i32) -> Option<u32> {
        if food_net > 0 {
            if self.population >= self.max_population {
                self.growth_progress = 0;
                return None;
            }
            self.growth_progress += food_net * 5;
            if self.growth_progress >= GROWTH_THRESHOLD {
                self.growth_progress -= GROWTH_THRESHOLD;
                self.population += 1;
                // Neuer Bürger wird als Arbeiter eingesetzt.
                self.workers += 1;
                if self.population >= self.max_population {
                    self.growth_progress = 0;
                }
                return Some(self.population);
            }
        } else if food_net < 0 {
            self.growth_progress += food_net * 5;
            if self.growth_progress <= STARVATION_THRESHOLD && self.population > 1 {
                self.growth_progress = 0;
                self.population -= 1;
                // Bei Schwund zuerst Wissenschaftler, dann Arbeiter, zuletzt Bauern abziehen.
                if self.scientists > 0 {
                    self.scientists -= 1;
                } else if self.workers > 0 {
                    self.workers -= 1;
                } else if self.farmers > 0 {
                    self.farmers -= 1;
                }
                return Some(self.population);
            }
        }
        None
    }
}

/// Maximale Bevölkerungskapazität abhängig von der Planetengröße.
#[must_use]
pub const fn max_population_for_size(size: PlanetSize) -> u32 {
    match size {
        PlanetSize::Tiny => 4,
        PlanetSize::Small => 8,
        PlanetSize::Medium => 12,
        PlanetSize::Large => 16,
        PlanetSize::Huge => 20,
    }
}

/// Nahrungsertrag pro Bauer abhängig vom Planetenbiom.
#[must_use]
pub const fn food_per_farmer_for_biome(biome: Biome) -> i32 {
    match biome {
        Biome::Gaia => 3,
        Biome::Terran | Biome::Ocean | Biome::Swamp => 2,
        Biome::Arid | Biome::Tundra => 1,
        Biome::Barren | Biome::Desert | Biome::Toxic | Biome::Radiated => 0,
    }
}

/// Produktionsertrag pro Arbeiter abhängig vom Mineralienreichtum.
#[must_use]
pub const fn production_per_worker_for_minerals(minerals: MineralRichness) -> i32 {
    match minerals {
        MineralRichness::UltraPoor => 1,
        MineralRichness::Poor => 2,
        MineralRichness::Abundant => 3,
        MineralRichness::Rich => 4,
        MineralRichness::UltraRich => 5,
    }
}
