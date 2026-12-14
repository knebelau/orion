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
pub const TERRAFORM_BUILD_COST: i32 = 80;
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

        // Bei Terran (2 Nahrung/Bauer) liefern 4 Bauern 8 Nahrung -> +2 Überschuss für direktes Wachstum.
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
            buildings: Vec::new(),
            build_queue: Vec::new(),
            auto_build: ColonyAutoBuild::Manual,
            rally_point: None,
            citizen_tier: CitizenTier::Pioneers,
            goods_supplied: false,
            is_ecopolis: false,
            active_edicts: BTreeSet::new(),
            edict_cooldown_until: 0,
        }
    }

    /// Erzeugt eine neu gegründete Kolonie (Außenposten mit Startbevölkerung 2).
    #[must_use]
    pub fn new_outpost(
        id: ColonyId,
        system_id: SystemId,
        planet: &Planet,
        owner: EmpireId,
    ) -> Self {
        let max_population = max_population_for_size(planet.size).max(2);
        let population = 2_u32.min(max_population);
        let farmers = 1_u32.min(population);
        let workers = population.saturating_sub(farmers);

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
            scientists: 0,
            buildings: Vec::new(),
            build_queue: Vec::new(),
            auto_build: ColonyAutoBuild::Manual,
            rally_point: None,
            citizen_tier: CitizenTier::Pioneers,
            goods_supplied: false,
            is_ecopolis: false,
            active_edicts: BTreeSet::new(),
            edict_cooldown_until: 0,
        }
    }

    /// Wendet einen Spezies-Bonus auf die maximale Bevölkerung an (mindestens 1).
    pub fn apply_max_pop_bonus(&mut self, bonus: i32) {
        let adjusted = (self.max_population as i32 + bonus).max(1) as u32;
        self.max_population = adjusted;
    }

    /// Berechnet die Pro-Runde-Erträge dieser Kolonie anhand von Planet und gebauten Strukturen.
    #[must_use]
    pub fn yields(&self, planet: &Planet, db: &GameDatabase) -> ColonyYields {
        self.yields_with_modifiers(planet, db, &RaceModifiers::default())
    }

    /// Berechnet die Pro-Runde-Erträge dieser Kolonie inkl. Spezies-Modifikatoren.
    #[must_use]
    pub fn yields_with_modifiers(
        &self,
        planet: &Planet,
        db: &GameDatabase,
        modifiers: &RaceModifiers,
    ) -> ColonyYields {
        self.yields_with_economy(planet, db, modifiers, 0)
    }

    /// Berechnet die Pro-Runde-Erträge inkl. Spezies-Modifikatoren, Steuersatz, Moral und Verschmutzung.
    #[must_use]
    pub fn yields_with_economy(
        &self,
        planet: &Planet,
        db: &GameDatabase,
        modifiers: &RaceModifiers,
        tax_rate: u8,
    ) -> ColonyYields {
        let food_per_farmer = food_per_farmer_for_biome(planet.biome);
        let prod_per_worker =
            (production_per_worker_for_minerals(planet.minerals) + modifiers.production_per_worker_bonus)
                .max(1);
        let research_per_scientist = (3 + modifiers.research_per_scientist_bonus).max(1);
        let credits_per_pop = (2 + modifiers.credits_per_pop_bonus).max(1);

        // M114: Energie-Bilanz zuerst ermitteln, da High-Tech-Gebäude bei Defizit mit 50 % arbeiten.
        let mut energy_produced = BASE_COLONY_ENERGY;
        let mut energy_consumed = 0;
        for building_id in &self.buildings {
            if let Some(def) = db.building(building_id) {
                energy_produced += def.energy_output;
                energy_consumed += def.energy_upkeep;
            }
        }
        let energy_net = energy_produced - energy_consumed;
        let energy_deficit = energy_net < 0;

        let mut food_bonus = 0;
        let mut production_bonus = 0;
        let mut research_bonus = 0;
        let mut credits_bonus = 0;
        let mut maintenance = 0;
        let mut building_pollution_delta = 0;
        let mut building_morale_bonus = 0;
        let mut ship_build_bonus_pct = 0;
        let mut defense_bonus = 0;

        for building_id in &self.buildings {
            if let Some(def) = db.building(building_id) {
                let scale = |val: i32| -> i32 {
                    if energy_deficit && def.energy_upkeep > 0 {
                        val / 2
                    } else {
                        val
                    }
                };
                food_bonus += scale(def.food_bonus);
                production_bonus += scale(def.production_bonus);
                research_bonus += scale(def.research_bonus);
                credits_bonus += scale(def.credits_bonus);
                building_morale_bonus += scale(def.morale_bonus);
                ship_build_bonus_pct += scale(def.ship_build_bonus_pct);
                defense_bonus += scale(def.defense_bonus);
                // Verschmutzungs-Reduktion (negativ) leidet bei Energiedefizit, Schmutz-Ausstoß bleibt voll.
                building_pollution_delta += if def.pollution_delta < 0 {
                    scale(def.pollution_delta)
                } else {
                    def.pollution_delta
                };
                maintenance += def.maintenance;
            }
        }

        // M57: Einzigartige Planeten-Besonderheiten auf Erträge anrechnen.
        if let Some(special) = planet.special {
            match special {
                PlanetSpecial::AncientArtifacts => research_bonus += 2,
                PlanetSpecial::PreciousCore => credits_bonus += 3,
                PlanetSpecial::LushBiosphere => food_bonus += 2,
                PlanetSpecial::GravityAnomaly => production_bonus += 2,
                PlanetSpecial::OrbitalDebris => {
                    production_bonus += 1;
                    research_bonus += 1;
                }
            }
        }

        // M62: Boni durch versorgte Bevölkerungsstufen (Spezialisten / Elite).
        let mut tier_morale_bonus = 0_i32;
        if self.goods_supplied {
            match self.citizen_tier {
                CitizenTier::Pioneers => {}
                CitizenTier::Specialists => {
                    tier_morale_bonus = 10;
                    credits_bonus += 2;
                    research_bonus += 2;
                }
                CitizenTier::Elite => {
                    tier_morale_bonus = 20;
                    credits_bonus += 5;
                    research_bonus += 4;
                    production_bonus += 2;
                }
            }
        }

        // M117: Lokale Kolonie-Edikte (klare Vor- und Nachteile)
        let mut edict_morale = 0_i32;
        let mut edict_prod_pct = 100_i32;
        let mut edict_res_pct = 100_i32;
        let mut edict_cred_pct = 100_i32;
        let mut edict_maint_pct = 100_i32;
        let mut edict_poll_halved = false;
        let mut edict_poll_add = 0_i32;
        for &edict in &self.active_edicts {
            match edict {
                ColonyEdict::WarEconomy => {
                    ship_build_bonus_pct += 25;
                    edict_morale -= 15;
                }
                ColonyEdict::ResearchDrive => {
                    edict_res_pct += 20;
                    edict_maint_pct += 20;
                }
                ColonyEdict::FreeTradeZone => {
                    edict_cred_pct += 25;
                    edict_prod_pct -= 10;
                }
                ColonyEdict::EcoProtectionPact => {
                    edict_poll_halved = true;
                    edict_prod_pct -= 10;
                }
                ColonyEdict::MartialLaw => {
                    defense_bonus += 20;
                    edict_res_pct -= 15;
                    edict_morale -= 10;
                }
                ColonyEdict::OvertimeShifts => {
                    edict_prod_pct += 20;
                    edict_morale -= 10;
                    edict_poll_add += 2;
                }
                ColonyEdict::AgriculturalSubsidies => {
                    food_bonus += 3;
                    credits_bonus -= 3;
                }
                ColonyEdict::CulturalFestival => {
                    edict_morale += 15;
                    credits_bonus -= 4;
                }
            }
        }
        maintenance = (maintenance * edict_maint_pct) / 100;

        let clamped_tax = i32::from(tax_rate.min(MAX_TAX_RATE));
        let base_morale_pct =
            (100 - clamped_tax + tier_morale_bonus + building_morale_bonus + edict_morale)
                .clamp(40, 135);

        let raw_production =
            ((((self.workers as i32) * prod_per_worker + production_bonus) * base_morale_pct) / 100
                * edict_prod_pct)
                / 100;
        let industrial_pollution = if raw_production > POLLUTION_TOLERANCE {
            (raw_production - POLLUTION_TOLERANCE) / 2
        } else {
            0
        };
        let mut pollution = (industrial_pollution + building_pollution_delta + edict_poll_add).max(0);
        if edict_poll_halved {
            pollution /= 2;
        }
        let pollution_limit = pollution_limit_for_size(planet.size);
        let pollution_excess = (pollution - pollution_limit).max(0);
        let pollution_morale_penalty = (pollution_excess * 2).min(30);
        let pollution_food_penalty = (pollution_excess + 2) / 3;
        let morale_pct = (base_morale_pct - pollution_morale_penalty).clamp(40, 135);

        let food_produced =
            ((self.farmers as i32) * food_per_farmer + food_bonus - pollution_food_penalty).max(0);
        let food_consumed = self.population as i32;
        let food_net = food_produced - food_consumed;
        let production = (raw_production - pollution).max(0);

        let mut research =
            ((((self.scientists as i32) * research_per_scientist + research_bonus) * morale_pct)
                / 100
                * edict_res_pct)
                / 100;
        if modifiers.creative && research > 0 {
            research += (research * 15 + 99) / 100;
        }

        let front_endless = self.build_queue.first().and_then(|item| match item.target {
            BuildTarget::Endless(project) => Some(project),
            _ => None,
        });

        let trade_goods = match front_endless {
            Some(EndlessProject::TradeGoods) => production,
            Some(EndlessProject::Housing) => 0,
            None if self.build_queue.is_empty() => production / 2,
            None => 0,
        };
        let housing_growth_bonus = if front_endless == Some(EndlessProject::Housing) {
            (production / 2).max(0)
        } else {
            0
        };
        let tax_credits = ((self.population as i32) * clamped_tax) / 10;
        let gross_credits = (self.population as i32) * credits_per_pop
            + tax_credits
            + trade_goods
            + credits_bonus;
        let credits = (gross_credits * edict_cred_pct) / 100 - maintenance;

        ColonyYields {
            food_produced,
            food_consumed,
            food_net,
            production,
            pollution,
            pollution_limit,
            pollution_excess,
            energy_produced,
            energy_consumed,
            energy_net,
            energy_deficit,
            research,
            maintenance,
            credits,
            morale_pct,
            housing_growth_bonus,
            ship_build_bonus_pct,
            defense_bonus,
        }
    }

    /// Verarbeitet die Bauqueue mit der verfügbaren Produktion einer Runde und liefert
    /// alle in dieser Runde fertiggestellten Bauaufträge (Gebäude & Schiffe) zurück.
    pub fn advance_build_queue(
        &mut self,
        production: i32,
        db: &GameDatabase,
        ship_designs: &[ShipDesign],
    ) -> Vec<BuildTarget> {
        let mut completed = Vec::new();
        if production <= 0 || self.build_queue.is_empty() {
            return completed;
        }

        let ship_build_bonus_pct: i32 = self
            .buildings
            .iter()
            .filter_map(|id| db.building(id))
            .map(|b| b.ship_build_bonus_pct)
            .sum();

        let mut remaining_production = production;
        while remaining_production > 0 {
            let Some(front) = self.build_queue.first_mut() else {
                break;
            };
            let is_ship = matches!(&front.target, BuildTarget::Ship(_));
            let cost = match &front.target {
                BuildTarget::Building(id) => db.building(id).map(|b| b.cost),
                BuildTarget::Ship(id) => ship_designs.iter().find(|d| d.id == *id).map(|d| d.cost),
                BuildTarget::Freighter => Some(FREIGHTER_BUILD_COST),
                BuildTarget::Terraform => Some(TERRAFORM_BUILD_COST),
                BuildTarget::Endless(_) => break,
            };
            let Some(item_cost) = cost else {
                self.build_queue.remove(0);
                continue;
            };

            let effective_prod = if is_ship && ship_build_bonus_pct > 0 {
                (remaining_production * (100 + ship_build_bonus_pct)) / 100
            } else {
                remaining_production
            };

            let needed = (item_cost - front.progress).max(0);
            if effective_prod >= needed {
                let consumed_base = if is_ship && ship_build_bonus_pct > 0 {
                    (needed * 100 + 99 + ship_build_bonus_pct) / (100 + ship_build_bonus_pct)
                } else {
                    needed
                };
                remaining_production = (remaining_production - consumed_base).max(0);
                let done = self.build_queue.remove(0);
                if let BuildTarget::Building(ref building_id) = done.target {
                    self.buildings.push(building_id.clone());
                }
                completed.push(done.target);
            } else {
                front.progress += effective_prod;
                remaining_production = 0;
            }
        }

        completed
    }

    /// Wendet das Bevölkerungswachstum für eine Runde an und gibt `Some(new_pop)` zurück,
    /// falls sich die Bevölkerung verändert hat.
    pub fn advance_population(&mut self, food_net: i32) -> Option<u32> {
        self.advance_population_with_modifiers(food_net, &RaceModifiers::default())
    }

    /// Wendet das Bevölkerungswachstum inkl. Spezies-Wachstumsbonus an.
    pub fn advance_population_with_modifiers(
        &mut self,
        food_net: i32,
        modifiers: &RaceModifiers,
    ) -> Option<u32> {
        if food_net > 0 {
            if self.population >= self.max_population {
                self.growth_progress = 0;
                return None;
            }
            let base_growth = food_net * 5;
            let scaled_growth = ((base_growth * (100 + modifiers.growth_bonus_pct).max(20)) / 100)
                .max(1);
            self.growth_progress += scaled_growth;
            if self.growth_progress >= GROWTH_THRESHOLD {
                self.growth_progress -= GROWTH_THRESHOLD;
                self.population += 1;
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
    /// Wählt deterministisch das nächste Gebäude für den Auto-Verwalter (M41).
    #[must_use]
    pub fn pick_auto_build_building(
        &self,
        unlocked_techs: &std::collections::BTreeSet<crate::data::TechId>,
        db: &GameDatabase,
    ) -> Option<BuildingId> {
        if self.auto_build == ColonyAutoBuild::Manual {
            return None;
        }
        let mut best: Option<(i32, i32, &BuildingId)> = None;
        for b in &db.buildings {
            if self.buildings.contains(&b.id) {
                continue;
            }
            let already_queued = self
                .build_queue
                .iter()
                .any(|q| matches!(&q.target, BuildTarget::Building(id) if id == &b.id));
            if already_queued {
                continue;
            }
            if let Some(req) = &b.required_tech {
                if !unlocked_techs.contains(req) {
                    continue;
                }
            }
            let score = match self.auto_build {
                ColonyAutoBuild::Manual => continue,
                ColonyAutoBuild::Research => {
                    b.research_bonus * 12 + b.production_bonus * 2 - b.cost / 25
                }
                ColonyAutoBuild::Industry => {
                    b.production_bonus * 12 + b.food_bonus * 2 - b.cost / 25
                }
                ColonyAutoBuild::Growth => b.food_bonus * 12 + b.production_bonus * 2 - b.cost / 25,
                ColonyAutoBuild::Balanced => {
                    (b.food_bonus + b.production_bonus + b.research_bonus + b.credits_bonus) * 6
                        - b.cost / 20
                }
            };
            let is_better = match best {
                None => true,
                Some((best_score, best_cost, best_id)) => {
                    score > best_score
                        || (score == best_score
                            && (b.cost < best_cost
                                || (b.cost == best_cost && b.id.as_str() < best_id.as_str())))
                }
            };
            if is_better {
                best = Some((score, b.cost, &b.id));
            }
        }
        best.map(|(_, _, id)| id.clone())
    }
}

/// Liefert die nächste verbesserte Biom-Stufe für Planeten-Terraforming (M43).
#[must_use]
pub const fn next_terraform_biome(biome: Biome) -> Option<Biome> {
    match biome {
        Biome::Radiated | Biome::Toxic => Some(Biome::Barren),
        Biome::Barren => Some(Biome::Desert),
        Biome::Desert => Some(Biome::Arid),
        Biome::Arid => Some(Biome::Tundra),
        Biome::Tundra => Some(Biome::Swamp),
        Biome::Swamp | Biome::Ocean => Some(Biome::Terran),
        Biome::Terran => Some(Biome::Gaia),
        Biome::Gaia => None,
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

#[cfg(test)]
mod tests {
    use crate::{BuildingId, ColonyId, GameCommand, GameEngine};

    #[test]
    fn colony_overview_returns_planet_details_and_updates_after_building() {
        let mut engine = GameEngine::new(42).expect("Engine startet");
        let player_colonies = engine.player_colony_ids();
        assert_eq!(player_colonies.len(), 1);
        let home_id = player_colonies[0];

        let overview_before = engine
            .colony_overview(home_id)
            .expect("Heimatkolonie-Übersicht vorhanden");
        assert_eq!(overview_before.colony_id, home_id);
        assert_eq!(overview_before.yields.maintenance, 0);
        assert!(engine.colony_overview(ColonyId(9999)).is_none());

        // Automatisierte Fabrik bauen und fertigstellen -> Produktion +3, Unterhalt +1.
        engine
            .execute(GameCommand::QueueBuilding {
                colony_id: home_id,
                building_id: BuildingId("automated_factory".to_string()),
            })
            .expect("Fabrik einreihen");

        for _ in 0..15 {
            while let Some(ev) = engine.state().pending_events.first().cloned() {
                engine
                    .execute(GameCommand::ResolveEvent {
                        active_id: ev.id,
                        choice_index: 0,
                    })
                    .expect("Event lösen");
            }
            engine.execute(GameCommand::EndTurn).expect("Runde");
            if engine
                .state()
                .colonies
                .iter()
                .find(|c| c.id == home_id)
                .is_some_and(|c| c.buildings.contains(&BuildingId("automated_factory".to_string())))
            {
                break;
            }
        }

        let overview_after = engine
            .colony_overview(home_id)
            .expect("Übersicht nach Bau vorhanden");
        assert!(
            overview_after.yields.maintenance >= 1,
            "Unterhalt der fertigen Fabrik muss reflektiert sein"
        );
        assert!(
            overview_after.yields.production >= overview_before.yields.production + 3,
            "Produktionsbonus der Fabrik muss in ColonyOverview enthalten sein"
        );
    }

    #[test]
    fn tax_rate_increases_credits_and_lowers_morale() {
        let mut engine = GameEngine::new(42).expect("Engine");
        let home_id = engine.player_colony_ids()[0];
        let base_yields = engine.colony_yields(home_id).expect("Yields");
        assert_eq!(base_yields.morale_pct, 100);

        assert!(engine.execute(GameCommand::SetTaxRate { rate: 60 }).is_err());
        engine
            .execute(GameCommand::SetTaxRate { rate: 30 })
            .expect("30% Steuer gültig");

        let taxed_yields = engine.colony_yields(home_id).expect("Yields");
        assert_eq!(taxed_yields.morale_pct, 70);
        assert!(taxed_yields.credits > base_yields.credits);
        assert!(taxed_yields.research < base_yields.research);
    }

    #[test]
    fn high_industrial_output_creates_pollution_and_buyout_completes_building() {
        let mut engine = GameEngine::new(42).expect("Engine");
        let home_id = engine.player_colony_ids()[0];

        // Alle 6 Bürger auf Arbeiter -> hohe Rohproduktion -> Umweltverschmutzung.
        engine
            .execute(GameCommand::SetColonyFocus {
                colony_id: home_id,
                farmers: 0,
                workers: 6,
                scientists: 0,
            })
            .expect("Fokus");
        let yields = engine.colony_yields(home_id).expect("Yields");
        assert!(
            yields.pollution > 0,
            "Hohe Industrieproduktion muss Umweltverschmutzung erzeugen"
        );

        // Hydroponik-Farm (25 P -> 75 Cr Buyout) sofort kaufen (Start-Credits = 100).
        engine
            .execute(GameCommand::QueueBuilding {
                colony_id: home_id,
                building_id: BuildingId("hydroponic_farm".to_string()),
            })
            .expect("Queue");
        let cost = engine
            .buyout_cost_for_colony(home_id)
            .expect("Buyout-Kosten");
        assert_eq!(cost, 75);

        engine
            .execute(GameCommand::BuyoutBuildItem { colony_id: home_id })
            .expect("Buyout erfolgreich");
        assert_eq!(engine.state().empire.credits, 25);
        let home = engine
            .state()
            .colonies
            .iter()
            .find(|c| c.id == home_id)
            .expect("Heimatkolonie");
        assert!(home
            .buildings
            .contains(&BuildingId("hydroponic_farm".to_string())));
    }

    #[test]
    fn endless_projects_and_freighter_transfer_work() {
        use crate::EndlessProject;

        let mut engine = GameEngine::new(42).expect("Engine");
        let home_id = engine.player_colony_ids()[0];

        let idle_yields = engine.colony_yields(home_id).expect("Idle");
        engine
            .execute(GameCommand::QueueEndlessProject {
                colony_id: home_id,
                project: EndlessProject::TradeGoods,
            })
            .expect("Trade Goods");
        let trade_yields = engine.colony_yields(home_id).expect("Trade");
        assert!(trade_yields.credits > idle_yields.credits);
        assert!(engine.buyout_cost_for_colony(home_id).is_none());

        engine
            .execute(GameCommand::QueueEndlessProject {
                colony_id: home_id,
                project: EndlessProject::Housing,
            })
            .expect("Housing");
        let housing_yields = engine.colony_yields(home_id).expect("Housing");
        assert!(housing_yields.housing_growth_bonus > 0);

        // Frachter-Bau + Buyout erhöht Frachter-Pool um +5.
        engine
            .execute(GameCommand::CancelBuildItem {
                colony_id: home_id,
                queue_index: 0,
            })
            .expect("Cancel Housing");
        let before_freighters = engine.state().empire.freighters;
        engine
            .execute(GameCommand::QueueFreighter { colony_id: home_id })
            .expect("Queue Freighter");
        engine
            .execute(GameCommand::BuyoutBuildItem { colony_id: home_id })
            .expect("Buyout Freighter");
        assert_eq!(engine.state().empire.freighters, before_freighters + 5);
    }

    #[test]
    fn demolish_building_removes_structure_and_refunds_credits() {
        use crate::GameEvent;

        let mut engine = GameEngine::new(42).expect("Engine");
        let colony_id = engine.player_colony_ids()[0];
        let farm_id = BuildingId("hydroponic_farm".to_string());

        assert!(engine
            .execute(GameCommand::DemolishBuilding {
                colony_id,
                building_id: farm_id.clone(),
            })
            .is_err());

        engine
            .execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: farm_id.clone(),
            })
            .expect("Queue");
        engine
            .execute(GameCommand::BuyoutBuildItem { colony_id })
            .expect("Buyout");
        assert!(engine.state().colonies[0].buildings.contains(&farm_id));

        let credits_before = engine.state().empire.credits;
        let evs = engine
            .execute(GameCommand::DemolishBuilding {
                colony_id,
                building_id: farm_id.clone(),
            })
            .expect("Demolish");
        assert!(!engine.state().colonies[0].buildings.contains(&farm_id));
        assert!(engine.state().empire.credits > credits_before);
        assert!(evs.iter().any(|e| matches!(
            e,
            GameEvent::BuildingDemolished {
                credits_refunded,
                ..
            } if *credits_refunded > 0
        )));
    }

    #[test]
    fn auto_build_governor_queues_priority_buildings_automatically() {
        use super::{BuildTarget, ColonyAutoBuild};
        let mut engine = GameEngine::new(42).expect("Engine");
        let colony_id = engine.state().colonies[0].id;
        assert!(engine.state().colonies[0].build_queue.is_empty());

        engine
            .execute(GameCommand::SetColonyAutoBuild {
                colony_id,
                mode: ColonyAutoBuild::Research,
            })
            .expect("Set auto build");

        assert_eq!(
            engine.state().colonies[0].auto_build,
            ColonyAutoBuild::Research
        );
        assert_eq!(
            engine.state().colonies[0].build_queue[0].target,
            BuildTarget::Building(BuildingId("research_lab".to_string()))
        );
    }

    #[test]
    fn rally_point_dispatches_new_ship_and_merges_with_orbiting_fleet() {
        let mut engine = GameEngine::new(42).expect("Engine");
        let colony_id = engine.state().colonies[0].id;
        let home_sys = engine.state().colonies[0].system_id;
        let rally_sys = engine
            .state()
            .galaxy
            .systems
            .iter()
            .find(|s| s.id != home_sys && engine.is_system_in_player_fuel_range(s.id))
            .expect("Zielsystem in Reichweite")
            .id;

        // Bestehende eigene Flotte ins Sammelpunkt-System bewegen.
        let scout_fleet_id = engine.state().fleets[0].id;
        engine
            .execute(GameCommand::MoveFleet {
                fleet_id: scout_fleet_id,
                target_system: rally_sys,
            })
            .expect("Scout losgeschickt");

        // Sammelpunkt auf der Heimatkolonie setzen & ein Schiff in die Bauqueue legen.
        engine
            .execute(GameCommand::SetRallyPoint {
                colony_id,
                target_system: Some(rally_sys),
            })
            .expect("Rally point gesetzt");
        assert_eq!(engine.state().colonies[0].rally_point, Some(rally_sys));

        let design_id = engine.state().ship_designs[0].id;
        engine
            .execute(GameCommand::QueueShip {
                colony_id,
                design_id,
            })
            .expect("Schiff gequeued");

        // Genug Runden simulieren, bis das Schiff gebaut, angekommen und mit der Scout-Flotte vereint ist.
        for _ in 0..35 {
            if let Some(ev) = engine.state().pending_events.first().cloned() {
                let _ = engine.execute(GameCommand::ResolveEvent {
                    active_id: ev.id,
                    choice_index: 0,
                });
            }
            if engine.state().active_council.is_some() {
                let _ = engine.execute(GameCommand::VoteCouncil { candidate: None });
            }
            let _ = engine.execute(GameCommand::EndTurn);
            if let Some(f) = engine.state().fleet(scout_fleet_id) {
                if f.orbiting_system() == Some(rally_sys) && f.ships.len() >= 2 {
                    break;
                }
            }
        }

        let merged = engine
            .state()
            .fleet(scout_fleet_id)
            .expect("Ziel-Flotte muss existieren");
        assert_eq!(merged.orbiting_system(), Some(rally_sys));
        assert!(
            merged.ships.len() >= 2,
            "Neu gebautes Schiff hätte sich am Sammelpunkt mit der Flotte vereinen müssen (aktuell: {})",
            merged.ships.len()
        );
    }

    #[test]
    fn terraforming_upgrades_planet_biome_and_increases_max_population() {
        use super::{next_terraform_biome, TERRAFORM_TECH_ID};
        use crate::{Biome, GameEvent, TechId};

        let mut engine = GameEngine::new(42).expect("Engine");
        let colony_id = engine.state().colonies[0].id;

        // Ohne Tech abgelehnt
        assert!(engine
            .execute(GameCommand::QueueTerraform { colony_id })
            .is_err());

        // Schneller direkter Unit-Check der Biom-Kette
        assert_eq!(next_terraform_biome(Biome::Barren), Some(Biome::Desert));
        assert_eq!(next_terraform_biome(Biome::Terran), Some(Biome::Gaia));
        assert_eq!(next_terraform_biome(Biome::Gaia), None);

        // Terraforming-Tech via Save/Load-State freischalten und Buyout testen
        let mut state = engine.state().clone();
        state
            .empire
            .research
            .unlocked_techs
            .insert(TechId(TERRAFORM_TECH_ID.to_string()));
        state.empire.credits = 500;
        let serialized = ron::to_string(&state).expect("Serialize");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: serialized,
            })
            .expect("Load");

        let planet_id = engine.state().colonies[0].planet_id;
        let old_biome = engine
            .state()
            .galaxy
            .planet(planet_id)
            .expect("Planet")
            .biome;
        let expected_biome = next_terraform_biome(old_biome).expect("Nicht Gaia");
        let old_max_pop = engine.state().colonies[0].max_population;

        engine
            .execute(GameCommand::QueueTerraform { colony_id })
            .expect("Queue Terraform");
        let evs = engine
            .execute(GameCommand::BuyoutBuildItem { colony_id })
            .expect("Buyout Terraform");

        let new_biome = engine
            .state()
            .galaxy
            .planet(planet_id)
            .expect("Planet")
            .biome;
        assert_eq!(new_biome, expected_biome);
        assert_eq!(engine.state().colonies[0].max_population, old_max_pop + 2);
        assert!(evs.iter().any(|e| matches!(
            e,
            GameEvent::PlanetTerraformed { new_biome, .. } if *new_biome == expected_biome
        )));
    }

    #[test]
    fn planetary_specials_boost_colony_yields_and_generate_deterministically() {
        use super::*;
        let db = GameDatabase::load_embedded().expect("db");
        let base_planet = Planet {
            id: PlanetId(900),
            orbit_index: 2,
            name: "Test II".to_string(),
            size: PlanetSize::Medium,
            biome: Biome::Terran,
            minerals: MineralRichness::Abundant,
            special: None,
            deposit: None,
            cracked: false,
        };
        let colony = Colony::new_home(ColonyId(99), SystemId(0), &base_planet, EmpireId(0));
        let base_y = colony.yields(&base_planet, &db);

        let mut p_art = base_planet.clone();
        p_art.special = Some(PlanetSpecial::AncientArtifacts);
        assert_eq!(colony.yields(&p_art, &db).research, base_y.research + 2);

        let mut p_core = base_planet.clone();
        p_core.special = Some(PlanetSpecial::PreciousCore);
        assert_eq!(colony.yields(&p_core, &db).credits, base_y.credits + 3);

        let mut p_bio = base_planet.clone();
        p_bio.special = Some(PlanetSpecial::LushBiosphere);
        assert_eq!(colony.yields(&p_bio, &db).food_produced, base_y.food_produced + 2);

        let mut p_grav = base_planet.clone();
        p_grav.special = Some(PlanetSpecial::GravityAnomaly);
        assert_eq!(colony.yields(&p_grav, &db).production, base_y.production + 2);

        let mut p_deb = base_planet.clone();
        p_deb.special = Some(PlanetSpecial::OrbitalDebris);
        let deb_y = colony.yields(&p_deb, &db);
        assert_eq!(deb_y.production, base_y.production + 1);
        assert_eq!(deb_y.research, base_y.research + 1);

        // Deterministische Verteilung in der Galaxie & Orion Prime Garantie
        let g1 = crate::Galaxy::generate(42, 24);
        let g2 = crate::Galaxy::generate(42, 24);
        assert_eq!(g1, g2);
        let specials_count = g1
            .systems
            .iter()
            .flat_map(|s| &s.planets)
            .filter(|p| p.special.is_some())
            .count();
        assert!(specials_count >= 2, "Galaxy should contain planetary specials");

        let orion_sys = g1.systems.iter().find(|s| s.is_orion).expect("Orion system");
        assert_eq!(
            orion_sys.planets[0].special,
            Some(PlanetSpecial::AncientArtifacts)
        );
    }

    #[test]
    fn custom_renaming_and_emblem_update_persist_and_validate() {
        use super::{EmblemIcon, EmpireEmblem};

        let mut engine = GameEngine::new(42).expect("engine");
        let sys_id = engine.state().colonies[0].system_id;
        let planet_id = engine.state().colonies[0].planet_id;
        let fleet_id = engine.state().fleets[0].id;
        let ship_id = engine.state().fleets[0].ships[0].id;

        // Leerer Name wird abgelehnt
        assert!(engine
            .execute(GameCommand::RenameSystem {
                system_id: sys_id,
                new_name: "   ".to_string(),
            })
            .is_err());

        engine
            .execute(GameCommand::RenameSystem {
                system_id: sys_id,
                new_name: "Nova Sol".to_string(),
            })
            .expect("rename system");
        engine
            .execute(GameCommand::RenamePlanet {
                planet_id,
                new_name: "Terra Prime".to_string(),
            })
            .expect("rename planet");
        engine
            .execute(GameCommand::RenameFleet {
                fleet_id,
                new_name: "1st Vanguard".to_string(),
            })
            .expect("rename fleet");
        engine
            .execute(GameCommand::RenameShip {
                fleet_id,
                ship_id,
                new_name: "ISS Horizon".to_string(),
            })
            .expect("rename ship");
        let emblem = EmpireEmblem {
            icon: EmblemIcon::Crown,
            primary_rgb: [240, 90, 90],
            secondary_rgb: [255, 220, 95],
        };
        engine
            .execute(GameCommand::SetEmpireEmblem { emblem })
            .expect("set emblem");

        assert_eq!(engine.state().galaxy.system(sys_id).expect("sys").name, "Nova Sol");
        assert_eq!(engine.state().galaxy.planet(planet_id).expect("p").name, "Terra Prime");
        assert_eq!(engine.state().fleet(fleet_id).expect("f").name, "1st Vanguard");
        assert_eq!(engine.state().fleet(fleet_id).expect("f").ships[0].name, "ISS Horizon");
        assert_eq!(engine.state().empire.emblem, emblem);
    }

    #[test]
    fn m114_energy_deficit_halves_hightech_bonuses_until_power_plant_built() {
        use super::*;
        let db = GameDatabase::load_embedded().expect("embedded db");
        let planet = Planet {
            id: PlanetId(1),
            name: "Testia".to_string(),
            orbit_index: 1,
            biome: Biome::Terran,
            size: PlanetSize::Medium,
            minerals: MineralRichness::Abundant,
            special: None,
            deposit: None,
            cracked: false,
        };
        let mut colony = Colony::new_home(ColonyId(1), SystemId(0), &planet, EmpireId(0));
        colony.farmers = 3;
        colony.workers = 2;
        colony.scientists = 1;
        // Zwei High-Tech-Forschungsgebäude mit zusammen 7 Energiebedarf > BASE_COLONY_ENERGY (6)
        colony.buildings.push(BuildingId("quantum_datacenter".to_string())); // +9 Res, 3 Energy
        colony.buildings.push(BuildingId("positronic_think_tank".to_string())); // +12 Res, 4 Energy

        let deficit_yields = colony.yields(&planet, &db);
        assert!(deficit_yields.energy_deficit);
        assert_eq!(deficit_yields.energy_produced, BASE_COLONY_ENERGY);
        assert_eq!(deficit_yields.energy_consumed, 7);
        assert_eq!(deficit_yields.energy_net, -1);

        // Fusionsreaktor (+12 Energie) behebt das Energiedefizit und stellt 100 % Forschungsbonus her
        colony.buildings.push(BuildingId("fusion_reactor".to_string()));
        let powered_yields = colony.yields(&planet, &db);
        assert!(!powered_yields.energy_deficit);
        assert!(powered_yields.energy_net > 0);
        assert!(
            powered_yields.research > deficit_yields.research + 8,
            "Behebung des Energiedefizits muss High-Tech-Forschung deutlich steigern: {} vs {}",
            powered_yields.research,
            deficit_yields.research
        );
    }

    #[test]
    fn m114_pollution_excess_penalizes_food_and_morale_and_cleaners_mitigate() {
        use super::*;
        let db = GameDatabase::load_embedded().expect("embedded db");
        let planet = Planet {
            id: PlanetId(1),
            name: "Smog Prime".to_string(),
            orbit_index: 1,
            biome: Biome::Terran,
            size: PlanetSize::Tiny, // pollution_limit = 8
            minerals: MineralRichness::Rich,
            special: None,
            deposit: None,
            cracked: false,
        };
        let mut colony = Colony::new_home(ColonyId(1), SystemId(0), &planet, EmpireId(0));
        colony.farmers = 2;
        colony.workers = 4;
        colony.scientists = 0;
        // Schwere Industrie + genug Energie, um Umweltlimit (8) klar zu überschreiten
        colony.buildings.push(BuildingId("fusion_reactor".to_string()));
        colony.buildings.push(BuildingId("gravity_forge".to_string())); // +4 Pollution
        colony.buildings.push(BuildingId("automated_foundry".to_string())); // +3 Pollution
        colony.buildings.push(BuildingId("robotic_manufacturing".to_string())); // +3 Pollution

        let polluted = colony.yields(&planet, &db);
        assert_eq!(polluted.pollution_limit, 8);
        assert!(polluted.pollution_excess > 0, "erwarteter Umwelt-Überschuss");
        assert!(polluted.morale_pct < 100, "Umwelt-Überschuss muss Moral senken");

        // Atmosphären-Reiniger (-10 Pollution, +5 % Moral) + Öko-Filter (-4 Pollution)
        colony.buildings.push(BuildingId("atmosphere_purifier".to_string()));
        colony.buildings.push(BuildingId("eco_filter".to_string()));
        let cleaned = colony.yields(&planet, &db);
        assert!(cleaned.pollution < polluted.pollution);
        assert!(cleaned.food_produced >= polluted.food_produced);
        assert!(cleaned.morale_pct > polluted.morale_pct);
    }

    #[test]
    fn m114_unique_per_empire_and_unique_per_galaxy_wonders_are_enforced() {
        use super::*;
        let mut engine = GameEngine::new(77).expect("new game");
        let all_tech_ids: Vec<_> = engine.db().techs.iter().map(|t| t.id.clone()).collect();
        let mut st = engine.state().clone();
        for tid in &all_tech_ids {
            st.empire.research.unlocked_techs.insert(tid.clone());
            if let Some(ai) = st.ai_empires.first_mut() {
                ai.research.unlocked_techs.insert(tid.clone());
            }
        }

        // Zweite eigene Kolonie erzeugen
        let home_id = st.colonies[0].id;
        let home_sys = st.colonies[0].system_id;
        let second_planet = Planet {
            id: PlanetId(9999),
            name: "Nova".to_string(),
            orbit_index: 2,
            biome: Biome::Terran,
            size: PlanetSize::Medium,
            minerals: MineralRichness::Abundant,
            special: None,
            deposit: None,
            cracked: false,
        };
        let second_col_id = ColonyId(9999);
        st.colonies
            .push(Colony::new_home(second_col_id, home_sys, &second_planet, EmpireId(0)));
        let serialized_state = st.to_json().expect("serialize state");
        engine
            .execute(GameCommand::LoadGame { serialized_state })
            .expect("load state");

        // 1. Reichs-Wunder auf Kolonie 1 einreihen klappt
        let bank_id = BuildingId("galactic_central_bank".to_string());
        engine
            .execute(GameCommand::QueueBuilding {
                colony_id: home_id,
                building_id: bank_id.clone(),
            })
            .expect("Erstes Reichs-Wunder muss baubar sein");

        // 2. Dasselbe Reichs-Wunder auf Kolonie 2 desselben Imperiums wird blockiert
        assert!(
            engine
                .execute(GameCommand::QueueBuilding {
                    colony_id: second_col_id,
                    building_id: bank_id.clone(),
                })
                .is_err(),
            "Reichs-Wunder darf nicht zweimal im selben Imperium eingereiht werden"
        );
        assert!(
            !engine
                .available_buildings_for_colony(second_col_id)
                .iter()
                .any(|b| b.id == bank_id),
            "Reichs-Wunder darf auf zweiter Kolonie nicht mehr als verfügbar erscheinen"
        );

        // 3. Galaktisches Wunder wird in der gesamten Galaxie nur einmal erlaubt
        let mono_id = BuildingId("galactic_monolith".to_string());
        engine
            .execute(GameCommand::QueueBuilding {
                colony_id: home_id,
                building_id: mono_id.clone(),
            })
            .expect("Galaktisches Wunder muss erstmals baubar sein");
        if let Some(ai_col_id) = engine
            .state()
            .colonies
            .iter()
            .find(|c| c.owner != EmpireId(0))
            .map(|c| c.id)
        {
            assert!(
                !engine
                    .available_buildings_for_colony(ai_col_id)
                    .iter()
                    .any(|b| b.id == mono_id),
                "Galaktisches Wunder darf für kein anderes Imperium mehr verfügbar sein"
            );
        }
    }

    #[test]
    fn m121_mixed_build_queue_reorder_batch_ships_and_cancel_work() {
        use super::*;
        let mut engine = GameEngine::new(121).expect("engine");
        let home_id = engine.player_colony_ids()[0];
        let ship_design_id = engine.state().ship_designs[0].id;

        // Gemischte Bauschleife: Gebäude + 3 Schiffe (Batch) + zweites Gebäude
        engine
            .execute(GameCommand::QueueBuilding {
                colony_id: home_id,
                building_id: BuildingId("hydroponic_farm".to_string()),
            })
            .expect("farm");
        engine
            .execute(GameCommand::QueueShipBatch {
                colony_id: home_id,
                design_id: ship_design_id,
                count: 3,
            })
            .expect("ship batch");
        engine
            .execute(GameCommand::QueueBuilding {
                colony_id: home_id,
                building_id: BuildingId("research_lab".to_string()),
            })
            .expect("lab");

        let q_len = engine.state().colonies[0].build_queue.len();
        assert_eq!(q_len, 5);

        // Letzten Eintrag (research_lab) auf Position 0 verschieben
        engine
            .execute(GameCommand::ReorderBuildQueue {
                colony_id: home_id,
                from: 4,
                to: 0,
            })
            .expect("reorder to front");
        assert!(matches!(
            &engine.state().colonies[0].build_queue[0].target,
            BuildTarget::Building(id) if id.as_str() == "research_lab"
        ));

        // Ungültiger Index wird sauber abgelehnt
        assert!(engine
            .execute(GameCommand::ReorderBuildQueue {
                colony_id: home_id,
                from: 0,
                to: 99,
            })
            .is_err());

        // Abbruch ohne Verlust anderer Einträge
        engine
            .execute(GameCommand::CancelBuildItem {
                colony_id: home_id,
                queue_index: 0,
            })
            .expect("cancel");
        assert_eq!(engine.state().colonies[0].build_queue.len(), 4);
    }

    #[test]
    fn m128_empire_ledger_snapshot_aggregates_rows_totals_and_turns_left() {
        let mut engine = GameEngine::new(42).expect("engine");
        let home_id = engine.player_colony_ids()[0];

        // Anfangszustand: 1 Kolonie, Bauschleife leer -> idle_colonies == 1
        let snap_idle = engine.empire_ledger();
        assert_eq!(snap_idle.rows.len(), 1);
        assert_eq!(snap_idle.totals.colony_count, 1);
        assert_eq!(snap_idle.totals.idle_colonies, 1);
        assert!(snap_idle.rows[0].is_build_idle());
        assert_eq!(snap_idle.rows[0].current_build_turns_left, None);
        assert_eq!(snap_idle.totals.total_population, snap_idle.rows[0].population);
        assert_eq!(snap_idle.totals.total_credits, snap_idle.rows[0].credits);
        assert_eq!(snap_idle.totals.total_research, snap_idle.rows[0].research);
        assert_eq!(snap_idle.totals.avg_morale_pct, snap_idle.rows[0].morale_pct);

        // Gebäude einreihen -> nicht mehr idle, Restrunden > 0
        engine
            .execute(GameCommand::QueueBuilding {
                colony_id: home_id,
                building_id: BuildingId("research_lab".to_string()),
            })
            .expect("queue lab");

        let snap_busy = engine.empire_ledger();
        assert_eq!(snap_busy.totals.idle_colonies, 0);
        assert!(!snap_busy.rows[0].is_build_idle());
        assert!(snap_busy.rows[0].current_build_turns_left.unwrap_or(0) >= 1);
        assert_eq!(snap_busy.rows[0].build_queue_len, 1);
    }

    #[test]
    fn m128_set_colony_governor_focus_updates_batch_and_validates_atomically() {
        use super::ColonyAutoBuild;
        let mut engine = GameEngine::new(42).expect("engine");
        let home_id = engine.player_colony_ids()[0];

        // Leere Liste wird abgelehnt
        assert!(engine
            .execute(GameCommand::SetColonyGovernorFocus {
                colony_ids: vec![],
                mode: ColonyAutoBuild::Research,
            })
            .is_err());

        // Ungültige Kolonie-ID bricht atomar ab, ohne gültige Kolonien zu verändern
        assert!(engine
            .execute(GameCommand::SetColonyGovernorFocus {
                colony_ids: vec![home_id, ColonyId(9999)],
                mode: ColonyAutoBuild::Industry,
            })
            .is_err());
        assert_eq!(
            engine.empire_ledger().rows[0].governor_focus,
            ColonyAutoBuild::Manual
        );

        // Gültiger Aufruf setzt Fokus und reiht bei leerer Bauschleife automatisch ein Gebäude ein
        let events = engine
            .execute(GameCommand::SetColonyGovernorFocus {
                colony_ids: vec![home_id],
                mode: ColonyAutoBuild::Research,
            })
            .expect("set governor focus");
        assert!(!events.is_empty());
        let snap = engine.empire_ledger();
        assert_eq!(snap.rows[0].governor_focus, ColonyAutoBuild::Research);
        assert!(!snap.rows[0].is_build_idle());
    }
}
