use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

const EMBEDDED_BUILDINGS_RON: &str = include_str!("../../../assets/data/buildings.ron");
const EMBEDDED_TECHS_RON: &str = include_str!("../../../assets/data/techs.ron");
const EMBEDDED_HULLS_RON: &str = include_str!("../../../assets/data/hulls.ron");
const EMBEDDED_WEAPONS_RON: &str = include_str!("../../../assets/data/weapons.ron");

/// Typisierte Gebäude-ID aus `assets/data/buildings.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct BuildingId(pub String);

impl BuildingId {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Typisierte Technologie-ID aus `assets/data/techs.ron`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TechId(pub String);

impl TechId {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Typisierte Schiffsrumpf-ID aus `assets/data/hulls.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct HullId(pub String);

/// Typisierte Waffen-ID aus `assets/data/weapons.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WeaponId(pub String);

/// Statische Definition eines Kolonie-Gebäudes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildingDef {
    pub id: BuildingId,
    pub name: String,
    pub description: String,
    pub cost: i32,
    pub maintenance: i32,
    pub food_bonus: i32,
    pub production_bonus: i32,
    pub research_bonus: i32,
    pub credits_bonus: i32,
    pub required_tech: Option<TechId>,
}

/// Statische Definition einer Technologie.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechDef {
    pub id: TechId,
    pub name: String,
    pub category: String,
    #[serde(default)]
    pub description: String,
    pub cost: i32,
    pub prerequisites: Vec<TechId>,
}

/// Statische Definition eines Schiffsrumpfs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HullDef {
    pub id: HullId,
    pub name: String,
    pub space: u32,
    pub hit_points: u32,
    pub cost: i32,
    pub required_tech: Option<TechId>,
}

/// Statische Definition einer Schiffswaffe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeaponDef {
    pub id: WeaponId,
    pub name: String,
    pub damage: u32,
    pub space: u32,
    pub cost: i32,
    pub required_tech: Option<TechId>,
}

/// Fehler beim Laden oder Validieren der statischen Spieldaten.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DataError {
    #[error("RON-Parsefehler in {file}: {message}")]
    ParseError { file: &'static str, message: String },
    #[error("Doppelte ID '{id}' in {table}")]
    DuplicateId { table: &'static str, id: String },
    #[error("Ungültige Referenz in {source_table} ('{source_id}'): unbekannte Tech '{missing_tech}'")]
    UnknownTechReference {
        source_table: &'static str,
        source_id: String,
        missing_tech: String,
    },
    #[error("Ungültige Kosten ({cost}) für '{id}' in {table}: muss > 0 sein")]
    InvalidCost {
        table: &'static str,
        id: String,
        cost: i32,
    },
    #[error("Zyklische Tech-Abhängigkeit entdeckt bei '{tech_id}'")]
    CyclicTechDependency { tech_id: String },
}

/// Read-only Datenbank aller statischen Spielinhalte (geladen aus `assets/data/*.ron`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameDatabase {
    pub buildings: Vec<BuildingDef>,
    pub techs: Vec<TechDef>,
    pub hulls: Vec<HullDef>,
    pub weapons: Vec<WeaponDef>,
}

impl GameDatabase {
    /// Lädt und validiert die per `include_str!` eingebetteten Spieldaten.
    pub fn load_embedded() -> Result<Self, DataError> {
        Self::from_ron_sources(
            EMBEDDED_BUILDINGS_RON,
            EMBEDDED_TECHS_RON,
            EMBEDDED_HULLS_RON,
            EMBEDDED_WEAPONS_RON,
        )
    }

    /// Parst und validiert Spieldaten aus RON-Strings (auch für Tests mit fehlerhaften Daten).
    pub fn from_ron_sources(
        buildings_ron: &str,
        techs_ron: &str,
        hulls_ron: &str,
        weapons_ron: &str,
    ) -> Result<Self, DataError> {
        let buildings: Vec<BuildingDef> =
            ron::from_str(buildings_ron).map_err(|e| DataError::ParseError {
                file: "buildings.ron",
                message: e.to_string(),
            })?;
        let techs: Vec<TechDef> = ron::from_str(techs_ron).map_err(|e| DataError::ParseError {
            file: "techs.ron",
            message: e.to_string(),
        })?;
        let hulls: Vec<HullDef> = ron::from_str(hulls_ron).map_err(|e| DataError::ParseError {
            file: "hulls.ron",
            message: e.to_string(),
        })?;
        let weapons: Vec<WeaponDef> =
            ron::from_str(weapons_ron).map_err(|e| DataError::ParseError {
                file: "weapons.ron",
                message: e.to_string(),
            })?;

        let db = Self {
            buildings,
            techs,
            hulls,
            weapons,
        };
        db.validate()?;
        Ok(db)
    }

    /// Sucht eine Gebäude-Definition anhand ihrer ID.
    #[must_use]
    pub fn building(&self, id: &BuildingId) -> Option<&BuildingDef> {
        self.buildings.iter().find(|b| &b.id == id)
    }

    /// Sucht eine Technologie-Definition anhand ihrer ID.
    #[must_use]
    pub fn tech(&self, id: &TechId) -> Option<&TechDef> {
        self.techs.iter().find(|t| &t.id == id)
    }

    /// Liefert alle Gebäude, die durch diese Technologie freigeschaltet werden.
    #[must_use]
    pub fn buildings_unlocked_by(&self, tech_id: &TechId) -> Vec<&BuildingDef> {
        self.buildings
            .iter()
            .filter(|b| b.required_tech.as_ref() == Some(tech_id))
            .collect()
    }

    /// Liefert alle Schiffsrümpfe, die durch diese Technologie freigeschaltet werden.
    #[must_use]
    pub fn hulls_unlocked_by(&self, tech_id: &TechId) -> Vec<&HullDef> {
        self.hulls
            .iter()
            .filter(|h| h.required_tech.as_ref() == Some(tech_id))
            .collect()
    }

    /// Liefert alle Waffen, die durch diese Technologie freigeschaltet werden.
    #[must_use]
    pub fn weapons_unlocked_by(&self, tech_id: &TechId) -> Vec<&WeaponDef> {
        self.weapons
            .iter()
            .filter(|w| w.required_tech.as_ref() == Some(tech_id))
            .collect()
    }

    fn validate(&self) -> Result<(), DataError> {
        let mut tech_ids = HashSet::new();
        for tech in &self.techs {
            if tech.cost <= 0 {
                return Err(DataError::InvalidCost {
                    table: "techs.ron",
                    id: tech.id.0.clone(),
                    cost: tech.cost,
                });
            }
            if !tech_ids.insert(&tech.id) {
                return Err(DataError::DuplicateId {
                    table: "techs.ron",
                    id: tech.id.0.clone(),
                });
            }
        }

        for tech in &self.techs {
            for prereq in &tech.prerequisites {
                if !tech_ids.contains(prereq) {
                    return Err(DataError::UnknownTechReference {
                        source_table: "techs.ron",
                        source_id: tech.id.0.clone(),
                        missing_tech: prereq.0.clone(),
                    });
                }
            }
        }

        // Zyklusprüfung im Tech-Abhängigkeitsgraphen (DFS).
        for tech in &self.techs {
            let mut visiting = HashSet::new();
            let mut visited = HashSet::new();
            if self.has_tech_cycle(&tech.id, &mut visiting, &mut visited) {
                return Err(DataError::CyclicTechDependency {
                    tech_id: tech.id.0.clone(),
                });
            }
        }

        let mut building_ids = HashSet::new();
        for building in &self.buildings {
            if building.cost <= 0 {
                return Err(DataError::InvalidCost {
                    table: "buildings.ron",
                    id: building.id.0.clone(),
                    cost: building.cost,
                });
            }
            if !building_ids.insert(&building.id) {
                return Err(DataError::DuplicateId {
                    table: "buildings.ron",
                    id: building.id.0.clone(),
                });
            }
            if let Some(req) = &building.required_tech {
                if !tech_ids.contains(req) {
                    return Err(DataError::UnknownTechReference {
                        source_table: "buildings.ron",
                        source_id: building.id.0.clone(),
                        missing_tech: req.0.clone(),
                    });
                }
            }
        }

        let mut hull_ids = HashSet::new();
        for hull in &self.hulls {
            if hull.cost <= 0 {
                return Err(DataError::InvalidCost {
                    table: "hulls.ron",
                    id: hull.id.0.clone(),
                    cost: hull.cost,
                });
            }
            if !hull_ids.insert(&hull.id) {
                return Err(DataError::DuplicateId {
                    table: "hulls.ron",
                    id: hull.id.0.clone(),
                });
            }
            if let Some(req) = &hull.required_tech {
                if !tech_ids.contains(req) {
                    return Err(DataError::UnknownTechReference {
                        source_table: "hulls.ron",
                        source_id: hull.id.0.clone(),
                        missing_tech: req.0.clone(),
                    });
                }
            }
        }

        let mut weapon_ids = HashSet::new();
        for weapon in &self.weapons {
            if weapon.cost <= 0 {
                return Err(DataError::InvalidCost {
                    table: "weapons.ron",
                    id: weapon.id.0.clone(),
                    cost: weapon.cost,
                });
            }
            if !weapon_ids.insert(&weapon.id) {
                return Err(DataError::DuplicateId {
                    table: "weapons.ron",
                    id: weapon.id.0.clone(),
                });
            }
            if let Some(req) = &weapon.required_tech {
                if !tech_ids.contains(req) {
                    return Err(DataError::UnknownTechReference {
                        source_table: "weapons.ron",
                        source_id: weapon.id.0.clone(),
                        missing_tech: req.0.clone(),
                    });
                }
            }
        }

        Ok(())
    }

    fn has_tech_cycle<'a>(
        &'a self,
        tech_id: &'a TechId,
        visiting: &mut HashSet<&'a TechId>,
        visited: &mut HashSet<&'a TechId>,
    ) -> bool {
        if visited.contains(tech_id) {
            return false;
        }
        if !visiting.insert(tech_id) {
            return true;
        }
        if let Some(tech) = self.tech(tech_id) {
            for prereq in &tech.prerequisites {
                if self.has_tech_cycle(prereq, visiting, visited) {
                    return true;
                }
            }
        }
        visiting.remove(tech_id);
        visited.insert(tech_id);
        false
    }
}
