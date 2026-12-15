mod economy;

pub use economy::*;

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    archaeology::RelicId,
    data::{BuildingId, GameDatabase},
    fleet::{ShipDesign, ShipDesignId},
    galaxy::{
        Biome, MineralRichness, Planet, PlanetId, PlanetSize, PlanetSpecial, ResourceDeposit,
        SystemId,
    },
    politics::{
        combine_modifiers, next_tradition_cost, AscensionPerk, ColonyEdict, EmpireEdict,
        EmpireEthic, EmpirePolicy, GalacticResolution, TraditionTree, MAX_TRADITION_LEVEL,
    },
    race::{RaceId, RaceModifiers, TraitId},
    tech::ResearchState,
};

/// Schwellwert für Bevölkerungswachstum (+1 Bevölkerung bei Erreichen).
pub const GROWTH_THRESHOLD: i32 = 20;
/// Schwellwert für Bevölkerungsschwund (-1 Bevölkerung bei Unterschreiten).
pub const STARVATION_THRESHOLD: i32 = -20;
/// Startbevölkerung der Heimatkolonie.
pub const HOME_START_POPULATION: u32 = 6;
/// Start-Credits eines Imperiums.
pub const STARTING_CREDITS: i32 = 100;
/// Maximaler globaler Steuersatz in Prozent.
pub const MAX_TAX_RATE: u8 = 50;
/// Produktions-Schwelle, ab der Umweltverschmutzung entsteht.
pub const POLLUTION_TOLERANCE: i32 = 12;
/// Basis-Energieversorgung jeder Kolonie ohne Kraftwerke (M114).
pub const BASE_COLONY_ENERGY: i32 = 6;

/// Planeten-Umweltlimit abhängig von der Planetengröße (M114).
/// Übersteigt die Gesamtverschmutzung dieses Limit, sinken Nahrung und Moral.
#[must_use]
pub const fn pollution_limit_for_size(size: PlanetSize) -> i32 {
    match size {
        PlanetSize::Tiny => 8,
        PlanetSize::Small => 10,
        PlanetSize::Medium => 12,
        PlanetSize::Large => 15,
        PlanetSize::Huge => 18,
    }
}
/// Credits-Kosten pro verbleibendem Produktionspunkt beim Sofortkauf (Buyout).
pub const BUYOUT_COST_PER_PROD: i32 = 3;
/// Produktionskosten für den Bau einer Frachter-Flottille (+5 Frachter).
pub const FREIGHTER_BUILD_COST: i32 = 30;
/// Produktionskosten für eine Terraforming-Stufe (M43).
pub const TERRAFORM_BUILD_COST: i32 = 260;
/// Credits-Kosten für den Ökopolis-Ausbau (+8 Max-Pop).
pub const ECOPOLIS_UPGRADE_COST: i32 = 1200;
/// Credits-Kosten für die Gaia-Synthese.
pub const GAIA_SYNTHESIS_COST: i32 = 1000;
/// Technologie-ID zum Freischalten von Planeten-Terraforming (M43).
pub const TERRAFORM_TECH_ID: &str = "planetary_terraforming";
/// Anzahl der Frachter, die ein Frachter-Bauauftrag liefert.
pub const FREIGHTERS_PER_BUILD: u32 = 5;
/// Start-Frachter jedes Imperiums.
pub const STARTING_FREIGHTERS: u32 = 5;

const fn default_starting_freighters() -> u32 {
    STARTING_FREIGHTERS
}

/// Eindeutige ID eines Imperiums.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct EmpireId(pub u32);

/// Eindeutige ID einer Kolonie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ColonyId(pub u32);

/// Wählbares Symbol für das Imperiums-Wappen (M94).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum EmblemIcon {
    #[default]
    Star,
    Shield,
    Nova,
    Crown,
    Wings,
    Gear,
}

impl EmblemIcon {
    /// Alle 6 verfügbaren Wappen-Symbole.
    pub const ALL: [Self; 6] = [
        Self::Star,
        Self::Shield,
        Self::Nova,
        Self::Crown,
        Self::Wings,
        Self::Gear,
    ];

    /// Unicode-Symbol für die Darstellung im UI.
    #[must_use]
    pub const fn glyph(self) -> &'static str {
        match self {
            Self::Star => "★",
            Self::Shield => "◆",
            Self::Nova => "✦",
            Self::Crown => "♛",
            Self::Wings => "⚶",
            Self::Gear => "⚙",
        }
    }
}

/// Individuelles Imperiums-Wappen (Symbol + Primär-/Sekundärfarbe, M94).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmpireEmblem {
    pub icon: EmblemIcon,
    pub primary_rgb: [u8; 3],
    pub secondary_rgb: [u8; 3],
}

impl Default for EmpireEmblem {
    fn default() -> Self {
        Self {
            icon: EmblemIcon::Star,
            primary_rgb: [80, 195, 255],
            secondary_rgb: [245, 210, 95],
        }
    }
}

/// Spieler- oder KI-Imperium mit globalen Ressourcen, Spezies-Traits & Forschungsstand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Empire {
    pub id: EmpireId,
    pub name: String,
    #[serde(default)]
    pub race_id: Option<RaceId>,
    #[serde(default)]
    pub traits: Vec<TraitId>,
    #[serde(default)]
    pub modifiers: RaceModifiers,
    pub credits: i32,
    pub research_points: i32,
    #[serde(default)]
    pub tax_rate: u8,
    #[serde(default = "default_starting_freighters")]
    pub freighters: u32,
    /// Politische Ausrichtung / Ethik dieses Imperiums (M67).
    #[serde(default)]
    pub ethic: EmpireEthic,
    /// Aktivierte Imperiums-Edikte mit laufendem Credits-Unterhalt (M67).
    #[serde(default)]
    pub active_edicts: BTreeSet<EmpireEdict>,
    /// Imperiums-Einfluss zum Freischalten von Traditionsbäumen (M68).
    #[serde(default)]
    pub influence: i32,
    /// Ausbaustufen (0..=3) der 4 Traditionsbäume (M68).
    #[serde(default)]
    pub traditions: BTreeMap<TraditionTree, u8>,
    /// Freigeschaltete Aufstiegspfade (M68).
    #[serde(default)]
    pub ascension_perks: BTreeSet<AscensionPerk>,
    /// Gewählter exklusiver 3-Stufen-Aufstiegspfad (M111).
    #[serde(default)]
    pub ascension_path: Option<(crate::politics::AscensionPath, u8)>,
    /// Entdeckte antike Relikte für passive Reichs-Modifikatoren (M70).
    #[serde(default)]
    pub unlocked_relics: BTreeSet<RelicId>,
    /// Aktive galaktische Resolutionen, die auf dieses Reich wirken (M73).
    #[serde(default)]
    pub active_resolutions: BTreeSet<GalacticResolution>,
    /// Individuelles Imperiums-Wappen (M94).
    #[serde(default)]
    pub emblem: EmpireEmblem,
    /// Aktive strategische Reichs-Politik (M117).
    #[serde(default)]
    pub active_policy: EmpirePolicy,
    /// Früheste Runde, ab der die Reichs-Politik wieder geändert werden darf (M117).
    #[serde(default)]
    pub policy_cooldown_until: u32,
    pub research: ResearchState,
}

impl Empire {
    #[must_use]
    pub fn new_player() -> Self {
        Self {
            id: EmpireId(0),
            name: "Terranische Föderation".to_string(),
            race_id: None,
            traits: Vec::new(),
            modifiers: RaceModifiers::default(),
            credits: STARTING_CREDITS,
            research_points: 0,
            tax_rate: 0,
            freighters: STARTING_FREIGHTERS,
            ethic: EmpireEthic::default(),
            active_edicts: BTreeSet::new(),
            influence: 0,
            traditions: BTreeMap::new(),
            ascension_perks: BTreeSet::new(),
            ascension_path: None,
            unlocked_relics: BTreeSet::new(),
            active_resolutions: BTreeSet::new(),
            emblem: EmpireEmblem::default(),
            active_policy: EmpirePolicy::Balanced,
            policy_cooldown_until: 0,
            research: ResearchState::default(),
        }
    }

    #[must_use]
    pub fn new_ai(id: EmpireId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            race_id: None,
            traits: Vec::new(),
            modifiers: RaceModifiers::default(),
            credits: STARTING_CREDITS,
            research_points: 0,
            tax_rate: 0,
            freighters: STARTING_FREIGHTERS,
            ethic: EmpireEthic::default(),
            active_edicts: BTreeSet::new(),
            influence: 0,
            traditions: BTreeMap::new(),
            ascension_perks: BTreeSet::new(),
            ascension_path: None,
            unlocked_relics: BTreeSet::new(),
            active_resolutions: BTreeSet::new(),
            emblem: EmpireEmblem::default(),
            active_policy: EmpirePolicy::Balanced,
            policy_cooldown_until: 0,
            research: ResearchState::default(),
        }
    }

    /// Aktuelle Stufe eines Traditionsbaums (0..=3, M68).
    #[must_use]
    pub fn tradition_level(&self, tree: TraditionTree) -> u8 {
        self.traditions.get(&tree).copied().unwrap_or(0)
    }

    /// Gesamtzahl aller bisher freigeschalteten Traditions-Stufen (M68).
    #[must_use]
    pub fn total_traditions_adopted(&self) -> u32 {
        self.traditions.values().map(|v| u32::from(*v)).sum()
    }

    /// Einfluss-Kosten für die nächste Traditions-Stufe (M68).
    #[must_use]
    pub fn next_tradition_cost(&self) -> i32 {
        next_tradition_cost(self.total_traditions_adopted())
    }

    /// Anzahl der vollständig abgeschlossenen Traditionsbäume (Stufe 3, M68).
    #[must_use]
    pub fn completed_tradition_trees(&self) -> usize {
        self.traditions
            .values()
            .filter(|&&lvl| lvl >= MAX_TRADITION_LEVEL)
            .count()
    }

    /// Freie Aufstiegs-Slots (abgeschlossene Bäume minus gewählte Aufstiegspfade, M68).
    #[must_use]
    pub fn available_ascension_slots(&self) -> usize {
        self.completed_tradition_trees()
            .saturating_sub(self.ascension_perks.len())
    }

    /// Kombinierte Modifikatoren aus Spezies-Traits, Ethik, Edikten, Traditionen & Aufstiegspfaden (M67/M68).
    #[must_use]
    pub fn effective_modifiers(&self) -> RaceModifiers {
        let mut mods = combine_modifiers(self.modifiers, self.ethic.modifiers());
        mods = combine_modifiers(mods, self.active_policy.modifiers());
        for edict in &self.active_edicts {
            mods = combine_modifiers(mods, edict.modifiers());
        }
        for (&tree, &lvl) in &self.traditions {
            mods = combine_modifiers(mods, tree.modifiers_for_level(lvl));
        }
        for perk in &self.ascension_perks {
            mods = combine_modifiers(mods, perk.modifiers());
        }
        if let Some((path, tier)) = self.ascension_path {
            mods = combine_modifiers(mods, path.modifiers_for_tier(tier));
        }
        for relic in &self.unlocked_relics {
            mods = combine_modifiers(mods, relic.passive_modifiers());
        }
        for res in &self.active_resolutions {
            mods = combine_modifiers(mods, res.modifiers());
        }
        // M82: Passive Boni aus seltenen & gefährlichen Technologien
        if self
            .research
            .is_unlocked(&crate::TechId("vacuum_zero_extractor".to_string()))
        {
            mods.credits_per_pop_bonus += 1;
            mods.production_per_worker_bonus += 1;
        }
        if self
            .research
            .is_unlocked(&crate::TechId("sentient_ai_matrix".to_string()))
        {
            mods.research_per_scientist_bonus += 2;
        }
        if self
            .research
            .is_unlocked(&crate::TechId("void_rift_harness".to_string()))
        {
            mods.combat_attack_bonus_pct += 25;
            mods.credits_per_pop_bonus += 2;
        }
        if self
            .research
            .is_unlocked(&crate::TechId("system_cloaking_field".to_string()))
        {
            mods.espionage_bonus += 15;
        }
        // M84: Klima-Engineering-Boni
        if self
            .research
            .is_unlocked(&crate::TechId("atmosphere_converter".to_string()))
        {
            mods.growth_bonus_pct += 15;
        }
        if self
            .research
            .is_unlocked(&crate::TechId("artificial_magnetosphere".to_string()))
        {
            mods.max_pop_bonus += 2;
        }
        // M115: Boni für neue gefährliche Spitzentechnologien
        if self
            .research
            .is_unlocked(&crate::TechId("unbound_ai_cores".to_string()))
        {
            mods.research_per_scientist_bonus += 3;
        }
        if self
            .research
            .is_unlocked(&crate::TechId("subspace_rift_drive".to_string()))
        {
            mods.combat_attack_bonus_pct += 15;
        }
        // M86/M115: Wiederholbare Endgame-Technologien
        for (&rep, &lvl) in &self.research.repeatable_levels {
            let n = lvl as i32;
            match rep {
                crate::tech::RepeatableTech::ReinforcedArmor => {
                    mods.combat_attack_bonus_pct += n * 5;
                }
                crate::tech::RepeatableTech::HighEnergyOptics => {
                    mods.research_per_scientist_bonus += n;
                }
                crate::tech::RepeatableTech::EfficientAdmin => {
                    mods.credits_per_pop_bonus += n;
                }
                crate::tech::RepeatableTech::LongevityTherapy => {
                    mods.growth_bonus_pct += n * 10;
                    mods.max_pop_bonus += n;
                }
                crate::tech::RepeatableTech::IndustrialOutput => {
                    mods.production_per_worker_bonus += n;
                }
                crate::tech::RepeatableTech::ShieldOvercharge => {
                    mods.combat_attack_bonus_pct += n * 5;
                    mods.credits_per_pop_bonus += n;
                }
            }
        }
        // M87: Forschungs-Durchbrüche aus verknüpften Zweigen
        for bt in self.research.active_breakthroughs() {
            match bt {
                crate::tech::ResearchBreakthrough::QuantumLogistics => {
                    mods.credits_per_pop_bonus += 2;
                    mods.production_per_worker_bonus += 1;
                }
                crate::tech::ResearchBreakthrough::BioCybernetics => {
                    mods.research_per_scientist_bonus += 2;
                    mods.growth_bonus_pct += 15;
                }
                crate::tech::ResearchBreakthrough::StellarFortress => {
                    mods.combat_attack_bonus_pct += 20;
                    mods.max_pop_bonus += 2;
                }
            }
        }
        mods
    }

    /// Laufender Credits-Unterhalt pro Runde für alle aktiven Imperiums-Edikte (M67).
    #[must_use]
    pub fn edict_upkeep(&self) -> i32 {
        self.active_edicts.iter().map(|e| e.upkeep()).sum()
    }
}

/// Endlos-Bauprojekt für Kolonien (MoO2: Housing / Trade Goods).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EndlessProject {
    /// Wandelt Produktion in zusätzliches Bevölkerungswachstum um.
    Housing,
    /// Wandelt 100 % der Produktion in Credits um.
    TradeGoods,
}

/// Auto-Bau-Priorität für den Kolonie-Verwalter (M41).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ColonyAutoBuild {
    #[default]
    Manual,
    Balanced,
    Research,
    Industry,
    Growth,
}

impl ColonyAutoBuild {
    #[must_use]
    pub const fn all() -> [Self; 5] {
        [
            Self::Manual,
            Self::Balanced,
            Self::Research,
            Self::Industry,
            Self::Growth,
        ]
    }
}

/// Ziel eines Eintrags in der Kolonie-Bauqueue (Gebäude, Schiff, Frachter oder Endlos-Projekt).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildTarget {
    Building(BuildingId),
    Ship(ShipDesignId),
    Freighter,
    Terraform,
    Endless(EndlessProject),
}

/// Ein laufender oder wartender Bauauftrag in einer Kolonie-Bauqueue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildQueueItem {
    pub target: BuildTarget,
    pub progress: i32,
}

/// Berechnete Pro-Runde-Erträge einer einzelnen Kolonie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ColonyYields {
    pub food_produced: i32,
    pub food_consumed: i32,
    pub food_net: i32,
    pub production: i32,
    pub pollution: i32,
    pub pollution_limit: i32,
    pub pollution_excess: i32,
    pub energy_produced: i32,
    pub energy_consumed: i32,
    pub energy_net: i32,
    pub energy_deficit: bool,
    pub research: i32,
    pub maintenance: i32,
    pub credits: i32,
    pub morale_pct: i32,
    pub housing_growth_bonus: i32,
    pub ship_build_bonus_pct: i32,
    pub defense_bonus: i32,
}

/// Aggregierte Pro-Runde-Erträge eines gesamten Imperiums.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EmpireIncome {
    pub credits_per_turn: i32,
    pub research_per_turn: i32,
    pub total_population: u32,
    pub freighters_total: u32,
    pub freighters_used: u32,
}

/// Bevölkerungsstufe einer Kolonie (M62: Pioniere -> Spezialisten -> Elite).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum CitizenTier {
    /// Basis-Siedler (keine Konsumgüter benötigt).
    #[default]
    Pioneers,
    /// Spezialisten (Pop >= 6 + versorgt mit Bio-Masse & Legierungen/Luxusgütern): +10 % Moral, +2 Cr, +2 FP.
    Specialists,
    /// Elite (Pop >= 10 + versorgt mit Luxusgütern & Mikrochips): +20 % Moral, +5 Cr, +4 FP, +2 Prod.
    Elite,
}

/// Vollständige Lese-Ansicht einer Kolonie inkl. Planeten- und Systemdaten (für den Planeten-Screen).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColonyOverview {
    pub colony_id: ColonyId,
    pub system_id: SystemId,
    pub system_name: String,
    pub planet_id: PlanetId,
    pub planet_name: String,
    pub orbit_index: u8,
    pub biome: Biome,
    pub size: PlanetSize,
    pub minerals: MineralRichness,
    pub special: Option<PlanetSpecial>,
    pub deposit: Option<ResourceDeposit>,
    pub citizen_tier: CitizenTier,
    pub goods_supplied: bool,
    pub yields: ColonyYields,
}

/// Einzelzeile für die zentrale Reichs-Übersicht (M128: Empire Ledger).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmpireLedgerRow {
    pub colony_id: ColonyId,
    pub system_id: SystemId,
    pub system_name: String,
    pub planet_id: PlanetId,
    pub planet_name: String,
    pub biome: Biome,
    pub population: u32,
    pub max_population: u32,
    pub food_net: i32,
    pub production: i32,
    pub research: i32,
    pub credits: i32,
    pub energy_net: i32,
    pub energy_deficit: bool,
    pub pollution: i32,
    pub pollution_limit: i32,
    pub pollution_excess: i32,
    pub morale_pct: i32,
    pub current_build: Option<BuildTarget>,
    pub current_build_turns_left: Option<u32>,
    pub build_queue_len: usize,
    pub governor_focus: ColonyAutoBuild,
}

impl EmpireLedgerRow {
    #[must_use]
    pub const fn has_food_deficit(&self) -> bool {
        self.food_net < 0
    }

    #[must_use]
    pub const fn is_build_idle(&self) -> bool {
        self.current_build.is_none()
    }

    #[must_use]
    pub const fn has_high_pollution(&self) -> bool {
        self.pollution_excess > 0
    }

    #[must_use]
    pub const fn has_low_morale(&self) -> bool {
        self.morale_pct < 75
    }

    #[must_use]
    pub const fn has_energy_deficit(&self) -> bool {
        self.energy_deficit
    }

    #[must_use]
    pub const fn warning_count(&self) -> u8 {
        let mut count = 0;
        if self.has_food_deficit() {
            count += 1;
        }
        if self.is_build_idle() {
            count += 1;
        }
        if self.has_high_pollution() {
            count += 1;
        }
        if self.has_low_morale() {
            count += 1;
        }
        if self.has_energy_deficit() {
            count += 1;
        }
        count
    }
}

/// Aggregierte Gesamtsummen aller eigenen Kolonien für die Summenzeile im Empire Ledger (M128).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EmpireLedgerTotals {
    pub colony_count: usize,
    pub total_population: u32,
    pub total_max_population: u32,
    pub total_food_net: i32,
    pub total_production: i32,
    pub total_research: i32,
    pub total_credits: i32,
    pub total_energy_net: i32,
    pub total_pollution: i32,
    pub avg_morale_pct: i32,
    pub idle_colonies: usize,
    pub warning_colonies: usize,
}

/// Read-Only-Snapshot aller eigenen Kolonien samt Gesamtsummen (M128: Empire Ledger).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EmpireLedgerSnapshot {
    pub rows: Vec<EmpireLedgerRow>,
    pub totals: EmpireLedgerTotals,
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
    pub buildings: Vec<BuildingId>,
    pub build_queue: Vec<BuildQueueItem>,
    #[serde(default)]
    pub auto_build: ColonyAutoBuild,
    #[serde(default)]
    pub rally_point: Option<SystemId>,
    /// Aktuelle Bevölkerungsstufe der Kolonie (M62).
    #[serde(default)]
    pub citizen_tier: CitizenTier,
    /// Ob die Konsumgüter-Bedürfnisse der aktuellen Bevölkerungsstufe gedeckt sind (M62).
    #[serde(default)]
    pub goods_supplied: bool,
    /// Ob diese Kolonie zur Hochdichte-Ökopolis ausgebaut wurde (M84).
    #[serde(default)]
    pub is_ecopolis: bool,
    /// Aktive lokale Kolonie-Edikte (M117).
    #[serde(default)]
    pub active_edicts: BTreeSet<ColonyEdict>,
    /// Früheste Runde, ab der lokale Edikte wieder umgeschaltet werden dürfen (M117).
    #[serde(default)]
    pub edict_cooldown_until: u32,
}


#[cfg(test)]
mod tests;
