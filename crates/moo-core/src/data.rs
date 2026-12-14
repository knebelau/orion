use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    events::{EventCondition, EventDef, EventEffect, EventId},
    leaders::{LeaderDef, LeaderId},
    market::{GoodDef, GoodId},
    megastructures::{MegastructureDef, MegastructureId},
    race::{validate_trait_selection, RaceDef, RaceId, TraitDef, TraitId},
};

const EMBEDDED_BUILDINGS_RON: &str = include_str!("../../../assets/data/buildings.ron");
const EMBEDDED_TECHS_RON: &str = include_str!("../../../assets/data/techs.ron");
const EMBEDDED_HULLS_RON: &str = include_str!("../../../assets/data/hulls.ron");
const EMBEDDED_WEAPONS_RON: &str = include_str!("../../../assets/data/weapons.ron");
const EMBEDDED_SYSTEMS_RON: &str = include_str!("../../../assets/data/systems.ron");
const EMBEDDED_EVENTS_RON: &str = include_str!("../../../assets/data/events.ron");
const EMBEDDED_TRAITS_RON: &str = include_str!("../../../assets/data/traits.ron");
const EMBEDDED_RACES_RON: &str = include_str!("../../../assets/data/races.ron");
const EMBEDDED_LEADERS_RON: &str = include_str!("../../../assets/data/leaders.ron");
const EMBEDDED_GOODS_JSON: &str = include_str!("../../../assets/data/goods.json");
const EMBEDDED_MEGASTRUCTURES_JSON: &str = include_str!("../../../assets/data/megastructures.json");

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

const fn default_hull_power() -> u32 {
    15
}

const fn default_hull_speed() -> f32 {
    120.0
}

const fn default_weapon_power() -> u32 {
    4
}

const fn default_tech_tier() -> u8 {
    1
}

/// Typisierte Schiffsrumpf-ID aus `assets/data/hulls.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct HullId(pub String);

impl HullId {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Typisierte Waffen-ID aus `assets/data/weapons.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct WeaponId(pub String);

impl WeaponId {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Typisierte Subsystem-ID aus `assets/data/systems.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ShipSystemId(pub String);

impl ShipSystemId {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Einbau-Slot eines Schiffs-Subsystems (pro Slot maximal 1 Modul pro Design).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ShipSystemSlot {
    Shield,
    Armor,
    Computer,
    Drive,
    FuelCell,
    Special,
}

impl ShipSystemSlot {
    /// Alle verfügbaren Subsystem-Slots in kanonischer Anzeigereihenfolge.
    pub const ALL: [Self; 6] = [
        Self::Shield,
        Self::Armor,
        Self::Computer,
        Self::Drive,
        Self::FuelCell,
        Self::Special,
    ];
}

/// Kategorie eines Kolonie-Gebäudes für Bau-Menü-Filter & Übersicht (M114).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum BuildingCategory {
    Food,
    #[default]
    Industry,
    Research,
    Economy,
    Defense,
    Wonder,
}

impl BuildingCategory {
    /// Alle 6 Gebäudekategorien in kanonischer Anzeigereihenfolge.
    pub const ALL: [Self; 6] = [
        Self::Food,
        Self::Industry,
        Self::Research,
        Self::Economy,
        Self::Defense,
        Self::Wonder,
    ];
}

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
    /// Kategorie für Filter im Bau-Menü (M114).
    #[serde(default)]
    pub category: BuildingCategory,
    /// Energie-Erzeugung pro Runde (Kraftwerke, M114).
    #[serde(default)]
    pub energy_output: i32,
    /// Energie-Verbrauch pro Runde (High-Tech-Gebäude, M114).
    #[serde(default)]
    pub energy_upkeep: i32,
    /// Verschmutzungs-Veränderung pro Runde (positiv = Schmutz, negativ = Filter/Reinigung, M114).
    #[serde(default)]
    pub pollution_delta: i32,
    /// Zusätzlicher Moral-Bonus in Prozentpunkten (M114).
    #[serde(default)]
    pub morale_bonus: i32,
    /// Prozentualer Bonus auf die Schiffsbau-Geschwindigkeit dieser Kolonie (M114).
    #[serde(default)]
    pub ship_build_bonus_pct: i32,
    /// Planetarer Verteidigungsbonus gegen Bombardement & Invasion (M114).
    #[serde(default)]
    pub defense_bonus: i32,
    /// Darf pro Imperium nur einmal gebaut werden (Reichs-Wunder, M114).
    #[serde(default)]
    pub unique_per_empire: bool,
    /// Darf in der gesamten Galaxie nur einmal gebaut werden (Galaktisches Wunder, M114).
    #[serde(default)]
    pub unique_per_galaxy: bool,
}

/// Statische Definition einer Technologie.
/// Seltenheits- und Risikostufe einer Technologie (M82).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TechRarity {
    #[default]
    Common,
    /// Seltene Schlüsseltechnologie (violett hervorgehoben).
    Rare,
    /// Gefährliche Spitzentechnologie mit enormem Bonus & Krisenrisiko (rot hervorgehoben).
    Dangerous,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TechDef {
    pub id: TechId,
    pub name: String,
    pub category: String,
    #[serde(default)]
    pub description: String,
    pub cost: i32,
    #[serde(default = "default_tech_tier")]
    pub tier: u8,
    /// Optionale Tier-Gruppe für MoO2-Wahlprinzip (1 aus N pro Stufe, außer bei `Creative`).
    #[serde(default)]
    pub tier_group: Option<String>,
    /// Optionale Voraussetzung: Mindestens eine Tech aus dieser Tier-Gruppe muss erforscht sein.
    #[serde(default)]
    pub required_tier_group: Option<String>,
    pub prerequisites: Vec<TechId>,
    /// Seltenheits- & Risikostufe (M82).
    #[serde(default)]
    pub rarity: TechRarity,
}

/// Typ eines visuellen Modul-Slots im Rumpf-Blueprint-Raster (M61).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HullSlotKind {
    Weapon,
    Shield,
    Armor,
    Computer,
    Drive,
    FuelCell,
    Special,
}

impl HullSlotKind {
    /// Ordnet einen Subsystem-Slot dem entsprechenden Blueprint-Slot-Typ zu.
    #[must_use]
    pub const fn from_system_slot(slot: ShipSystemSlot) -> Self {
        match slot {
            ShipSystemSlot::Shield => Self::Shield,
            ShipSystemSlot::Armor => Self::Armor,
            ShipSystemSlot::Computer => Self::Computer,
            ShipSystemSlot::Drive => Self::Drive,
            ShipSystemSlot::FuelCell => Self::FuelCell,
            ShipSystemSlot::Special => Self::Special,
        }
    }

    /// Liefert den zugehörigen `ShipSystemSlot` (oder `None` für Waffen-Slots).
    #[must_use]
    pub const fn to_system_slot(self) -> Option<ShipSystemSlot> {
        match self {
            Self::Weapon => None,
            Self::Shield => Some(ShipSystemSlot::Shield),
            Self::Armor => Some(ShipSystemSlot::Armor),
            Self::Computer => Some(ShipSystemSlot::Computer),
            Self::Drive => Some(ShipSystemSlot::Drive),
            Self::FuelCell => Some(ShipSystemSlot::FuelCell),
            Self::Special => Some(ShipSystemSlot::Special),
        }
    }
}

/// Ein einzelner grafischer Modul-Sockel im Rumpf-Blueprint-Raster (M61).
/// Normalisierte Koordinaten `(x, y)` im Bereich `0.0..=1.0` auf der Schiffssilhouette.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HullBlueprintSlot {
    pub x: f32,
    pub y: f32,
    pub kind: HullSlotKind,
}

/// Statische Definition eines Schiffsrumpfs.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HullDef {
    pub id: HullId,
    pub name: String,
    pub space: u32,
    #[serde(default = "default_hull_power")]
    pub power: u32,
    pub hit_points: u32,
    #[serde(default = "default_hull_speed")]
    pub speed: f32,
    pub cost: i32,
    #[serde(default)]
    pub can_colonize: bool,
    #[serde(default)]
    pub troop_capacity: u32,
    pub required_tech: Option<TechId>,
    /// Optional explizites Blueprint-Slot-Raster aus `hulls.ron` (leer = Standard-Layout pro Rumpfklasse).
    #[serde(default)]
    pub slot_grid: Vec<HullBlueprintSlot>,
}

impl HullDef {
    /// Liefert das grafische Modul-Slot-Layout für diesen Schiffsrumpf (M61).
    #[must_use]
    pub fn blueprint_slots(&self) -> Vec<HullBlueprintSlot> {
        if !self.slot_grid.is_empty() {
            return self.slot_grid.clone();
        }
        use HullSlotKind::{Armor, Computer, Drive, FuelCell, Shield, Special, Weapon};
        let s = |x: f32, y: f32, kind: HullSlotKind| HullBlueprintSlot { x, y, kind };
        match self.id.as_str() {
            "scout_hull" | "corvette_hull" => vec![
                s(0.18, 0.50, Drive),
                s(0.35, 0.50, FuelCell),
                s(0.54, 0.50, Computer),
                s(0.45, 0.24, Shield),
                s(0.45, 0.76, Armor),
                s(0.78, 0.50, Weapon),
            ],
            "colony_hull" | "troop_transport_hull" | "science_vessel_hull" => vec![
                s(0.18, 0.50, Drive),
                s(0.34, 0.50, FuelCell),
                s(0.50, 0.24, Shield),
                s(0.50, 0.76, Armor),
                s(0.56, 0.50, Special),
                s(0.78, 0.50, Weapon),
            ],
            "frigate_hull" => vec![
                s(0.16, 0.50, Drive),
                s(0.32, 0.50, FuelCell),
                s(0.50, 0.50, Computer),
                s(0.42, 0.22, Shield),
                s(0.42, 0.78, Armor),
                s(0.66, 0.50, Special),
                s(0.76, 0.26, Weapon),
                s(0.76, 0.74, Weapon),
            ],
            "destroyer_hull" => vec![
                s(0.15, 0.50, Drive),
                s(0.30, 0.50, FuelCell),
                s(0.46, 0.50, Computer),
                s(0.38, 0.22, Shield),
                s(0.38, 0.78, Armor),
                s(0.62, 0.50, Special),
                s(0.76, 0.22, Weapon),
                s(0.84, 0.50, Weapon),
                s(0.76, 0.78, Weapon),
            ],
            "cruiser_hull" => vec![
                s(0.14, 0.50, Drive),
                s(0.28, 0.50, FuelCell),
                s(0.44, 0.50, Computer),
                s(0.36, 0.22, Shield),
                s(0.36, 0.78, Armor),
                s(0.58, 0.24, Special),
                s(0.58, 0.76, Special),
                s(0.74, 0.24, Weapon),
                s(0.84, 0.50, Weapon),
                s(0.74, 0.76, Weapon),
            ],
            "battleship_hull" => vec![
                s(0.14, 0.50, Drive),
                s(0.26, 0.50, FuelCell),
                s(0.40, 0.50, Computer),
                s(0.32, 0.22, Shield),
                s(0.32, 0.78, Armor),
                s(0.52, 0.34, Special),
                s(0.52, 0.66, Special),
                s(0.66, 0.18, Weapon),
                s(0.66, 0.82, Weapon),
                s(0.76, 0.34, Weapon),
                s(0.76, 0.66, Weapon),
                s(0.86, 0.50, Weapon),
            ],
            "titan_hull" => vec![
                s(0.13, 0.50, Drive),
                s(0.25, 0.50, FuelCell),
                s(0.38, 0.50, Computer),
                s(0.28, 0.22, Shield),
                s(0.28, 0.78, Armor),
                s(0.48, 0.24, Special),
                s(0.52, 0.50, Special),
                s(0.48, 0.76, Special),
                s(0.66, 0.18, Weapon),
                s(0.66, 0.82, Weapon),
                s(0.76, 0.32, Weapon),
                s(0.76, 0.68, Weapon),
                s(0.86, 0.22, Weapon),
                s(0.86, 0.78, Weapon),
            ],
            "doom_star_hull" => vec![
                s(0.18, 0.50, Drive),
                s(0.30, 0.50, FuelCell),
                s(0.50, 0.50, Computer),
                s(0.36, 0.24, Shield),
                s(0.36, 0.76, Armor),
                s(0.50, 0.22, Special),
                s(0.50, 0.78, Special),
                s(0.64, 0.50, Special),
                s(0.66, 0.18, Weapon),
                s(0.66, 0.82, Weapon),
                s(0.78, 0.28, Weapon),
                s(0.78, 0.72, Weapon),
                s(0.84, 0.50, Weapon),
                s(0.24, 0.28, Weapon),
                s(0.24, 0.72, Weapon),
                s(0.38, 0.38, Weapon),
            ],
            _ => vec![
                s(0.18, 0.50, Drive),
                s(0.36, 0.50, FuelCell),
                s(0.52, 0.50, Computer),
                s(0.46, 0.24, Shield),
                s(0.46, 0.76, Armor),
                s(0.76, 0.50, Weapon),
            ],
        }
    }
}

/// Statische Definition einer Schiffswaffe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeaponDef {
    pub id: WeaponId,
    pub name: String,
    pub damage: u32,
    pub space: u32,
    #[serde(default = "default_weapon_power")]
    pub power: u32,
    pub cost: i32,
    pub required_tech: Option<TechId>,
}

/// Statische Definition eines Schiffs-Subsystems aus `assets/data/systems.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShipSystemDef {
    pub id: ShipSystemId,
    pub name: String,
    pub slot: ShipSystemSlot,
    #[serde(default)]
    pub description: String,
    pub space: u32,
    pub power: u32,
    pub cost: i32,
    #[serde(default)]
    pub shield_bonus: u32,
    #[serde(default)]
    pub armor_bonus: u32,
    #[serde(default)]
    pub hit_chance_bonus: i32,
    #[serde(default)]
    pub evasion_bonus: i32,
    #[serde(default)]
    pub initiative_bonus: i32,
    #[serde(default)]
    pub speed_bonus: f32,
    #[serde(default)]
    pub fuel_range_bonus: f32,
    #[serde(default)]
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
    #[error("Event '{event_id}' in events.ron hat keine Auswahloptionen")]
    EmptyEventChoices { event_id: String },
    #[error("Ungültige Referenz in events.ron ('{source_id}'): unbekanntes Event '{missing_event}'")]
    UnknownEventReference {
        source_id: String,
        missing_event: String,
    },
    #[error("Ungültige Völker-Konfiguration für '{race_id}': {message}")]
    InvalidRaceConfig { race_id: String, message: String },
}

/// Read-only Datenbank aller statischen Spielinhalte (geladen aus `assets/data/*.ron`).
#[derive(Debug, Clone, PartialEq)]
pub struct GameDatabase {
    pub buildings: Vec<BuildingDef>,
    pub techs: Vec<TechDef>,
    pub hulls: Vec<HullDef>,
    pub weapons: Vec<WeaponDef>,
    pub systems: Vec<ShipSystemDef>,
    pub events: Vec<EventDef>,
    pub traits: Vec<TraitDef>,
    pub races: Vec<RaceDef>,
    pub leaders: Vec<LeaderDef>,
    pub goods: Vec<GoodDef>,
    pub megastructures: Vec<MegastructureDef>,
}

impl GameDatabase {
    /// Lädt und validiert die per `include_str!` eingebetteten Spieldaten.
    pub fn load_embedded() -> Result<Self, DataError> {
        let mut db = Self::from_all_ron_sources_with_systems(
            EMBEDDED_BUILDINGS_RON,
            EMBEDDED_TECHS_RON,
            EMBEDDED_HULLS_RON,
            EMBEDDED_WEAPONS_RON,
            EMBEDDED_SYSTEMS_RON,
            EMBEDDED_EVENTS_RON,
            EMBEDDED_TRAITS_RON,
            EMBEDDED_RACES_RON,
        )?;
        db.leaders = ron::from_str(EMBEDDED_LEADERS_RON).map_err(|e| DataError::ParseError {
            file: "leaders.ron",
            message: e.to_string(),
        })?;
        db.validate_leaders()?;
        db.goods = serde_json::from_str(EMBEDDED_GOODS_JSON).map_err(|e| DataError::ParseError {
            file: "goods.json",
            message: e.to_string(),
        })?;
        db.megastructures = serde_json::from_str(EMBEDDED_MEGASTRUCTURES_JSON).map_err(|e| {
            DataError::ParseError {
                file: "megastructures.json",
                message: e.to_string(),
            }
        })?;
        Ok(db)
    }

    /// Parst und validiert Spieldaten aus RON-Strings (ohne Events, kompatibel mit Basis-Tests).
    pub fn from_ron_sources(
        buildings_ron: &str,
        techs_ron: &str,
        hulls_ron: &str,
        weapons_ron: &str,
    ) -> Result<Self, DataError> {
        Self::from_all_ron_sources_with_systems(
            buildings_ron,
            techs_ron,
            hulls_ron,
            weapons_ron,
            "[]",
            "[]",
            "[]",
            "[]",
        )
    }

    /// Parst und validiert alle Spieldaten inkl. `events.ron` aus RON-Strings.
    pub fn from_ron_sources_with_events(
        buildings_ron: &str,
        techs_ron: &str,
        hulls_ron: &str,
        weapons_ron: &str,
        events_ron: &str,
    ) -> Result<Self, DataError> {
        Self::from_all_ron_sources_with_systems(
            buildings_ron,
            techs_ron,
            hulls_ron,
            weapons_ron,
            "[]",
            events_ron,
            "[]",
            "[]",
        )
    }

    /// Parst und validiert alle Spieldaten inkl. Events, Traits und Völker.
    pub fn from_all_ron_sources(
        buildings_ron: &str,
        techs_ron: &str,
        hulls_ron: &str,
        weapons_ron: &str,
        events_ron: &str,
        traits_ron: &str,
        races_ron: &str,
    ) -> Result<Self, DataError> {
        Self::from_all_ron_sources_with_systems(
            buildings_ron,
            techs_ron,
            hulls_ron,
            weapons_ron,
            "[]",
            events_ron,
            traits_ron,
            races_ron,
        )
    }

    /// Parst und validiert alle Spieldaten inkl. Schiffs-Subsystemen, Events, Traits und Völker.
    #[allow(clippy::too_many_arguments)]
    pub fn from_all_ron_sources_with_systems(
        buildings_ron: &str,
        techs_ron: &str,
        hulls_ron: &str,
        weapons_ron: &str,
        systems_ron: &str,
        events_ron: &str,
        traits_ron: &str,
        races_ron: &str,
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
        let systems: Vec<ShipSystemDef> =
            ron::from_str(systems_ron).map_err(|e| DataError::ParseError {
                file: "systems.ron",
                message: e.to_string(),
            })?;
        let events: Vec<EventDef> =
            ron::from_str(events_ron).map_err(|e| DataError::ParseError {
                file: "events.ron",
                message: e.to_string(),
            })?;
        let traits: Vec<TraitDef> =
            ron::from_str(traits_ron).map_err(|e| DataError::ParseError {
                file: "traits.ron",
                message: e.to_string(),
            })?;
        let races: Vec<RaceDef> = ron::from_str(races_ron).map_err(|e| DataError::ParseError {
            file: "races.ron",
            message: e.to_string(),
        })?;

        let db = Self {
            buildings,
            techs,
            hulls,
            weapons,
            systems,
            events,
            traits,
            races,
            leaders: Vec::new(),
            goods: Vec::new(),
            megastructures: Vec::new(),
        };
        db.validate()?;
        Ok(db)
    }

    /// Sucht eine Trait-Definition anhand ihrer ID.
    #[must_use]
    pub fn trait_def(&self, id: &TraitId) -> Option<&TraitDef> {
        self.traits.iter().find(|t| &t.id == id)
    }

    /// Sucht eine Völker-Definition anhand ihrer ID.
    #[must_use]
    pub fn race(&self, id: &RaceId) -> Option<&RaceDef> {
        self.races.iter().find(|r| &r.id == id)
    }

    /// Sucht eine Anführer-Definition anhand ihrer ID.
    #[must_use]
    pub fn leader(&self, id: &LeaderId) -> Option<&LeaderDef> {
        self.leaders.iter().find(|l| &l.id == id)
    }

    /// Sucht eine Güter-Definition anhand ihrer ID.
    #[must_use]
    pub fn good(&self, id: &GoodId) -> Option<&GoodDef> {
        self.goods.iter().find(|g| &g.id == id)
    }

    /// Sucht eine Megastruktur-Definition anhand ihrer ID.
    #[must_use]
    pub fn megastructure(&self, id: &MegastructureId) -> Option<&MegastructureDef> {
        self.megastructures.iter().find(|m| &m.id == id)
    }

    fn validate_leaders(&self) -> Result<(), DataError> {
        let mut leader_ids = HashSet::new();
        for leader in &self.leaders {
            if leader.hire_cost <= 0 {
                return Err(DataError::InvalidCost {
                    table: "leaders.ron",
                    id: leader.id.0.clone(),
                    cost: leader.hire_cost,
                });
            }
            if !leader_ids.insert(&leader.id) {
                return Err(DataError::DuplicateId {
                    table: "leaders.ron",
                    id: leader.id.0.clone(),
                });
            }
        }
        Ok(())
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

    /// Sucht eine Event-Definition anhand ihrer ID.
    #[must_use]
    pub fn event(&self, id: &EventId) -> Option<&EventDef> {
        self.events.iter().find(|e| &e.id == id)
    }

    /// Sucht eine Rumpf-Definition anhand ihrer ID.
    #[must_use]
    pub fn hull(&self, id: &HullId) -> Option<&HullDef> {
        self.hulls.iter().find(|h| &h.id == id)
    }

    /// Sucht eine Waffen-Definition anhand ihrer ID.
    #[must_use]
    pub fn weapon(&self, id: &WeaponId) -> Option<&WeaponDef> {
        self.weapons.iter().find(|w| &w.id == id)
    }

    /// Sucht eine Subsystem-Definition anhand ihrer ID.
    #[must_use]
    pub fn ship_system(&self, id: &ShipSystemId) -> Option<&ShipSystemDef> {
        self.systems.iter().find(|s| &s.id == id)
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

    /// Liefert alle Schiffs-Subsysteme, die durch diese Technologie freigeschaltet werden.
    #[must_use]
    pub fn systems_unlocked_by(&self, tech_id: &TechId) -> Vec<&ShipSystemDef> {
        self.systems
            .iter()
            .filter(|s| s.required_tech.as_ref() == Some(tech_id))
            .collect()
    }

    /// Liefert alle Technologien einer bestimmten Tier-Gruppe.
    #[must_use]
    pub fn techs_in_tier_group(&self, group: &str) -> Vec<&TechDef> {
        self.techs
            .iter()
            .filter(|t| t.tier_group.as_deref() == Some(group))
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

        let mut system_ids = HashSet::new();
        for sys in &self.systems {
            if sys.cost <= 0 {
                return Err(DataError::InvalidCost {
                    table: "systems.ron",
                    id: sys.id.0.clone(),
                    cost: sys.cost,
                });
            }
            if !system_ids.insert(&sys.id) {
                return Err(DataError::DuplicateId {
                    table: "systems.ron",
                    id: sys.id.0.clone(),
                });
            }
            if let Some(req) = &sys.required_tech {
                if !tech_ids.contains(req) {
                    return Err(DataError::UnknownTechReference {
                        source_table: "systems.ron",
                        source_id: sys.id.0.clone(),
                        missing_tech: req.0.clone(),
                    });
                }
            }
        }

        let mut event_ids = HashSet::new();
        for event in &self.events {
            if !event_ids.insert(&event.id) {
                return Err(DataError::DuplicateId {
                    table: "events.ron",
                    id: event.id.0.clone(),
                });
            }
            if event.choices.is_empty() {
                return Err(DataError::EmptyEventChoices {
                    event_id: event.id.0.clone(),
                });
            }
        }

        for event in &self.events {
            for cond in &event.conditions {
                if let EventCondition::HasTech(req) = cond {
                    if !tech_ids.contains(req) {
                        return Err(DataError::UnknownTechReference {
                            source_table: "events.ron",
                            source_id: event.id.0.clone(),
                            missing_tech: req.0.clone(),
                        });
                    }
                }
            }
            for choice in &event.choices {
                for cond in &choice.conditions {
                    if let EventCondition::HasTech(req) = cond {
                        if !tech_ids.contains(req) {
                            return Err(DataError::UnknownTechReference {
                                source_table: "events.ron",
                                source_id: event.id.0.clone(),
                                missing_tech: req.0.clone(),
                            });
                        }
                    }
                }
                for effect in &choice.effects {
                    if let EventEffect::TriggerFollowUp(target_id) = effect {
                        if !event_ids.contains(target_id) {
                            return Err(DataError::UnknownEventReference {
                                source_id: event.id.0.clone(),
                                missing_event: target_id.0.clone(),
                            });
                        }
                    }
                }
            }
        }

        // Traits & Völker validieren
        let mut trait_ids = HashSet::new();
        for trait_def in &self.traits {
            if !trait_ids.insert(&trait_def.id) {
                return Err(DataError::DuplicateId {
                    table: "traits.ron",
                    id: trait_def.id.0.clone(),
                });
            }
        }

        let mut race_ids = HashSet::new();
        for race in &self.races {
            if !race_ids.insert(&race.id) {
                return Err(DataError::DuplicateId {
                    table: "races.ron",
                    id: race.id.0.clone(),
                });
            }
            if let Err(message) = validate_trait_selection(&race.traits, &self.traits) {
                return Err(DataError::InvalidRaceConfig {
                    race_id: race.id.0.clone(),
                    message,
                });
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

#[cfg(test)]
mod ip_tests {
    const PROTECTED_IP_TERMS: &[&str] = &[
        "psilon",
        "bulrathi",
        "sakkra",
        "klackon",
        "darlok",
        "mrrshan",
        "alkari",
        "meklar",
        "silicoid",
        "trilarian",
        "gnolam",
        "elerian",
        "antaran",
    ];

    #[test]
    fn embedded_data_files_contain_no_protected_ip_terms() {
        let files: &[(&str, &str)] = &[
            ("techs.ron", include_str!("../../../assets/data/techs.ron")),
            (
                "buildings.ron",
                include_str!("../../../assets/data/buildings.ron"),
            ),
            ("hulls.ron", include_str!("../../../assets/data/hulls.ron")),
            (
                "weapons.ron",
                include_str!("../../../assets/data/weapons.ron"),
            ),
            (
                "systems.ron",
                include_str!("../../../assets/data/systems.ron"),
            ),
            (
                "events.ron",
                include_str!("../../../assets/data/events.ron"),
            ),
            (
                "traits.ron",
                include_str!("../../../assets/data/traits.ron"),
            ),
            ("races.ron", include_str!("../../../assets/data/races.ron")),
            (
                "leaders.ron",
                include_str!("../../../assets/data/leaders.ron"),
            ),
            (
                "goods.json",
                include_str!("../../../assets/data/goods.json"),
            ),
            (
                "megastructures.json",
                include_str!("../../../assets/data/megastructures.json"),
            ),
        ];

        for (file_name, content) in files {
            let lower = content.to_lowercase();
            for term in PROTECTED_IP_TERMS {
                assert!(
                    !lower.contains(term),
                    "Geschützter Begriff '{term}' gefunden in assets/data/{file_name}"
                );
            }
        }
    }

    #[test]
    fn all_hulls_have_valid_blueprint_slot_grids() {
        let db = super::GameDatabase::load_embedded().expect("embedded db");
        assert!(!db.hulls.is_empty());
        for hull in &db.hulls {
            let slots = hull.blueprint_slots();
            assert!(
                slots.len() >= 6,
                "Hull '{}' must provide at least 6 blueprint slots",
                hull.id.as_str()
            );
            assert!(
                slots.iter().any(|s| s.kind == super::HullSlotKind::Weapon),
                "Hull '{}' must have at least 1 weapon slot",
                hull.id.as_str()
            );
            assert!(
                slots.iter().any(|s| s.kind == super::HullSlotKind::Drive),
                "Hull '{}' must have at least 1 drive slot",
                hull.id.as_str()
            );
            for slot in &slots {
                assert!(
                    (0.05..=0.95).contains(&slot.x) && (0.05..=0.95).contains(&slot.y),
                    "Hull '{}' slot coords out of bounds: ({}, {})",
                    hull.id.as_str(),
                    slot.x,
                    slot.y
                );
            }
        }
    }
}
