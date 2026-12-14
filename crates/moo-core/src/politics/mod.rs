use serde::{Deserialize, Serialize};

use crate::{
    command::{GameError, GameEvent},
    race::RaceModifiers,
    state::GameState,
};

/// Politische Ausrichtung / Ethik eines Imperiums beim Spielstart (M67).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum EmpireEthic {
    /// Neutrale Standard-Ausrichtung ohne Spezial-Modifikatoren.
    #[default]
    Balanced,
    /// Forschungsfokus (+2 Forschung pro Wissenschaftler).
    ResearchFocus,
    /// Handelsrepublik (+2 Credits pro Bevölkerung).
    TradeRepublic,
    /// Expansionistisch (+25 % Wachstum, +2 max. Bevölkerung).
    Expansionist,
    /// Pazifistisch (+15 % Wachstum, +1 Credits pro Bevölkerung, +10 Spionageabwehr).
    Pacifist,
    /// Kybernetisch (+1 Produktion pro Arbeiter, +1 Forschung pro Wissenschaftler).
    Cybernetic,
}

impl EmpireEthic {
    /// Alle wählbaren Imperiums-Ethiken.
    #[must_use]
    pub const fn all() -> [Self; 6] {
        [
            Self::Balanced,
            Self::ResearchFocus,
            Self::TradeRepublic,
            Self::Expansionist,
            Self::Pacifist,
            Self::Cybernetic,
        ]
    }

    /// Liefert die Modifikatoren dieser Ethik.
    #[must_use]
    pub fn modifiers(self) -> RaceModifiers {
        match self {
            Self::Balanced => RaceModifiers::default(),
            Self::ResearchFocus => RaceModifiers {
                research_per_scientist_bonus: 2,
                ..RaceModifiers::default()
            },
            Self::TradeRepublic => RaceModifiers {
                credits_per_pop_bonus: 2,
                ..RaceModifiers::default()
            },
            Self::Expansionist => RaceModifiers {
                growth_bonus_pct: 25,
                max_pop_bonus: 2,
                ..RaceModifiers::default()
            },
            Self::Pacifist => RaceModifiers {
                growth_bonus_pct: 15,
                credits_per_pop_bonus: 1,
                espionage_bonus: 10,
                ..RaceModifiers::default()
            },
            Self::Cybernetic => RaceModifiers {
                production_per_worker_bonus: 1,
                research_per_scientist_bonus: 1,
                ..RaceModifiers::default()
            },
        }
    }
}

/// Aktivierbares Imperiums-Edikt mit laufenden Credits-Kosten und globalen Effekten (M67).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EmpireEdict {
    /// Forschungsstipendien (-10 Cr/R, +2 Forschung pro Wissenschaftler).
    ResearchGrants,
    /// Industriesubventionen (-10 Cr/R, +1 Produktion pro Arbeiter).
    IndustrialSubsidies,
    /// Fest der Welten (-8 Cr/R, +25 % Wachstum, +1 max. Bevölkerung).
    FestivalOfWorlds,
    /// Flottenmobilmachung (-12 Cr/R, +20 % Flotten-Angriff).
    FleetMobilization,
    /// Freihandels-Charta (-6 Cr/R, +1 Credits pro Bevölkerung).
    FreeTradeCharter,
}

impl EmpireEdict {
    /// Alle verfügbaren Imperiums-Edikte.
    #[must_use]
    pub const fn all() -> [Self; 5] {
        [
            Self::ResearchGrants,
            Self::IndustrialSubsidies,
            Self::FestivalOfWorlds,
            Self::FleetMobilization,
            Self::FreeTradeCharter,
        ]
    }

    /// Laufende Credits-Kosten pro Runde.
    #[must_use]
    pub const fn upkeep(self) -> i32 {
        match self {
            Self::ResearchGrants => 10,
            Self::IndustrialSubsidies => 10,
            Self::FestivalOfWorlds => 8,
            Self::FleetMobilization => 12,
            Self::FreeTradeCharter => 6,
        }
    }

    /// Liefert die Modifikatoren dieses Edikts.
    #[must_use]
    pub fn modifiers(self) -> RaceModifiers {
        match self {
            Self::ResearchGrants => RaceModifiers {
                research_per_scientist_bonus: 2,
                ..RaceModifiers::default()
            },
            Self::IndustrialSubsidies => RaceModifiers {
                production_per_worker_bonus: 1,
                ..RaceModifiers::default()
            },
            Self::FestivalOfWorlds => RaceModifiers {
                growth_bonus_pct: 25,
                max_pop_bonus: 1,
                ..RaceModifiers::default()
            },
            Self::FleetMobilization => RaceModifiers {
                combat_attack_bonus_pct: 20,
                ..RaceModifiers::default()
            },
            Self::FreeTradeCharter => RaceModifiers {
                credits_per_pop_bonus: 1,
                ..RaceModifiers::default()
            },
        }
    }
}

/// Cooldown in Runden gegen ständiges Hin- und Herschalten von Kolonie-Edikten & Reichs-Politiken (M117).
pub const EDICT_COOLDOWN_TURNS: u32 = 5;

/// Lokales Kolonie-Edikt mit klaren Vor- und Nachteilen (M117).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ColonyEdict {
    /// Kriegswirtschaft: +25 % Schiffsbau, -15 % Moral.
    WarEconomy,
    /// Forschungs-Offensive: +20 % Forschung, +20 % Gebäude-Unterhalt.
    ResearchDrive,
    /// Freihandelszone: +25 % Credits, -10 % Produktion.
    FreeTradeZone,
    /// Umweltschutz-Pakt: -50 % Verschmutzung, -10 % Produktion.
    EcoProtectionPact,
    /// Kriegsrecht: +20 Verteidigung, -15 % Forschung, -10 % Moral.
    MartialLaw,
    /// Sonderschichten: +20 % Produktion, -10 % Moral, +2 Verschmutzung.
    OvertimeShifts,
    /// Agrar-Förderung: +3 Nahrung, -3 Credits.
    AgriculturalSubsidies,
    /// Kulturfestival: +15 % Moral, -4 Credits.
    CulturalFestival,
}

impl ColonyEdict {
    /// Alle 8 Kolonie-Edikte in fester Reihenfolge.
    pub const ALL: [Self; 8] = [
        Self::WarEconomy,
        Self::ResearchDrive,
        Self::FreeTradeZone,
        Self::EcoProtectionPact,
        Self::MartialLaw,
        Self::OvertimeShifts,
        Self::AgriculturalSubsidies,
        Self::CulturalFestival,
    ];

    /// i18n-Schlüssel-Suffix.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::WarEconomy => "war_economy",
            Self::ResearchDrive => "research_drive",
            Self::FreeTradeZone => "free_trade_zone",
            Self::EcoProtectionPact => "eco_protection_pact",
            Self::MartialLaw => "martial_law",
            Self::OvertimeShifts => "overtime_shifts",
            Self::AgriculturalSubsidies => "agricultural_subsidies",
            Self::CulturalFestival => "cultural_festival",
        }
    }
}

/// Globale Reichs-Politik mit Cooldown gegen ständiges Umschalten (M117).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum EmpirePolicy {
    /// Ausgewogene Verwaltung (Standard).
    #[default]
    Balanced,
    /// Totale Mobilmachung: +15 % Flotten-Angriff, +1 Prod./Arb., -1 Cr/Pop.
    TotalMobilization,
    /// Wissenschafts-Vorrang: +2 Forschung/Wiss., -1 Prod./Arb.
    ScientificPriority,
    /// Handels-Offensive: +2 Cr/Pop, +10 % Wachstum, -10 % Flotten-Angriff.
    MercantileBoom,
}

impl EmpirePolicy {
    /// Alle 4 Reichs-Politiken.
    pub const ALL: [Self; 4] = [
        Self::Balanced,
        Self::TotalMobilization,
        Self::ScientificPriority,
        Self::MercantileBoom,
    ];

    /// i18n-Schlüssel-Suffix.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Balanced => "balanced",
            Self::TotalMobilization => "total_mobilization",
            Self::ScientificPriority => "scientific_priority",
            Self::MercantileBoom => "mercantile_boom",
        }
    }

    /// Globale Modifikatoren dieser Reichs-Politik.
    #[must_use]
    pub fn modifiers(self) -> RaceModifiers {
        match self {
            Self::Balanced => RaceModifiers::default(),
            Self::TotalMobilization => RaceModifiers {
                combat_attack_bonus_pct: 15,
                production_per_worker_bonus: 1,
                credits_per_pop_bonus: -1,
                ..RaceModifiers::default()
            },
            Self::ScientificPriority => RaceModifiers {
                research_per_scientist_bonus: 2,
                production_per_worker_bonus: -1,
                ..RaceModifiers::default()
            },
            Self::MercantileBoom => RaceModifiers {
                credits_per_pop_bonus: 2,
                growth_bonus_pct: 10,
                combat_attack_bonus_pct: -10,
                ..RaceModifiers::default()
            },
        }
    }
}

/// Addiert zwei `RaceModifiers`-Sets zusammen.
#[must_use]
pub const fn combine_modifiers(a: RaceModifiers, b: RaceModifiers) -> RaceModifiers {
    RaceModifiers {
        growth_bonus_pct: a.growth_bonus_pct + b.growth_bonus_pct,
        max_pop_bonus: a.max_pop_bonus + b.max_pop_bonus,
        production_per_worker_bonus: a.production_per_worker_bonus + b.production_per_worker_bonus,
        research_per_scientist_bonus: a.research_per_scientist_bonus
            + b.research_per_scientist_bonus,
        credits_per_pop_bonus: a.credits_per_pop_bonus + b.credits_per_pop_bonus,
        combat_attack_bonus_pct: a.combat_attack_bonus_pct + b.combat_attack_bonus_pct,
        espionage_bonus: a.espionage_bonus + b.espionage_bonus,
        creative: a.creative || b.creative,
        repulsive: a.repulsive || b.repulsive,
    }
}

/// Maximale Stufe je Traditionsbaum (M68).
pub const MAX_TRADITION_LEVEL: u8 = 3;

/// Traditionsbäume, die über *Einfluss* freigeschaltet werden (M68).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TraditionTree {
    /// Entdeckung (+1 Forschung pro Wissenschaftler je Stufe).
    Discovery,
    /// Wohlstand (+1 Credits pro Bevölkerung je Stufe).
    Prosperity,
    /// Vorherrschaft (+10 % Flotten-Angriff je Stufe).
    Supremacy,
    /// Harmonie (+15 % Wachstum, +1 max. Bevölkerung je Stufe).
    Harmony,
}

impl TraditionTree {
    /// Alle 4 Traditionsbäume.
    #[must_use]
    pub const fn all() -> [Self; 4] {
        [
            Self::Discovery,
            Self::Prosperity,
            Self::Supremacy,
            Self::Harmony,
        ]
    }

    /// Modifikatoren für die angegebene Ausbaustufe (`0..=3`).
    #[must_use]
    pub fn modifiers_for_level(self, level: u8) -> RaceModifiers {
        let lvl = i32::from(level.min(MAX_TRADITION_LEVEL));
        if lvl == 0 {
            return RaceModifiers::default();
        }
        match self {
            Self::Discovery => RaceModifiers {
                research_per_scientist_bonus: lvl,
                ..RaceModifiers::default()
            },
            Self::Prosperity => RaceModifiers {
                credits_per_pop_bonus: lvl,
                ..RaceModifiers::default()
            },
            Self::Supremacy => RaceModifiers {
                combat_attack_bonus_pct: lvl * 10,
                ..RaceModifiers::default()
            },
            Self::Harmony => RaceModifiers {
                growth_bonus_pct: lvl * 15,
                max_pop_bonus: lvl,
                ..RaceModifiers::default()
            },
        }
    }
}

/// Exklusiver 3-Stufen-Aufstiegspfad eines Imperiums (M111).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AscensionPath {
    /// Genetischer Aufstieg (+20/+40/+60 % Wachstum, +1/+2/+3 max. Pop).
    Genetic,
    /// Synthetischer Aufstieg (Maschinen-Umwandlung, +1/+2/+3 Prod. & Forschung).
    Synthetic,
    /// Psionischer Aufstieg (+15/+30/+45 Spionage, +10/+20/+30 % Flotten-Angriff).
    Psionic,
}

impl AscensionPath {
    pub const ALL: [Self; 3] = [Self::Genetic, Self::Synthetic, Self::Psionic];
    pub const MAX_TIER: u8 = 3;

    #[must_use]
    pub const fn cost_for_next_tier(current_tier: u8) -> i32 {
        25 * (current_tier as i32 + 1)
    }

    #[must_use]
    pub fn modifiers_for_tier(self, tier: u8) -> RaceModifiers {
        let t = i32::from(tier.min(Self::MAX_TIER));
        match self {
            Self::Genetic => RaceModifiers {
                growth_bonus_pct: t * 20,
                max_pop_bonus: t,
                ..RaceModifiers::default()
            },
            Self::Synthetic => RaceModifiers {
                production_per_worker_bonus: t,
                research_per_scientist_bonus: t,
                ..RaceModifiers::default()
            },
            Self::Psionic => RaceModifiers {
                espionage_bonus: t * 15,
                combat_attack_bonus_pct: t * 10,
                ..RaceModifiers::default()
            },
        }
    }
}

/// Mächtige Aufstiegspfade, die je abgeschlossenem Traditionsbaum freigeschaltet werden (M68).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AscensionPerk {
    /// Kybernetische Evolution (+2 Produktion/Arbeiter, +2 Forschung/Wissenschaftler).
    CyberneticEvolution,
    /// Psionisches Erwachen (+25 % Flotten-Angriff, +25 Spionageabwehr).
    PsionicAwakening,
    /// Weltenformer (+40 % Wachstum, +4 max. Bevölkerung).
    WorldShaper,
    /// Megastruktur-Meister (+2 Credits/Bev., +2 Produktion/Arbeiter).
    MegastructureMaster,
}

impl AscensionPerk {
    /// Alle 4 Aufstiegspfade.
    #[must_use]
    pub const fn all() -> [Self; 4] {
        [
            Self::CyberneticEvolution,
            Self::PsionicAwakening,
            Self::WorldShaper,
            Self::MegastructureMaster,
        ]
    }

    /// Liefert die Modifikatoren dieses Aufstiegspfades.
    #[must_use]
    pub fn modifiers(self) -> RaceModifiers {
        match self {
            Self::CyberneticEvolution => RaceModifiers {
                production_per_worker_bonus: 2,
                research_per_scientist_bonus: 2,
                ..RaceModifiers::default()
            },
            Self::PsionicAwakening => RaceModifiers {
                combat_attack_bonus_pct: 25,
                espionage_bonus: 25,
                ..RaceModifiers::default()
            },
            Self::WorldShaper => RaceModifiers {
                growth_bonus_pct: 40,
                max_pop_bonus: 4,
                ..RaceModifiers::default()
            },
            Self::MegastructureMaster => RaceModifiers {
                credits_per_pop_bonus: 2,
                production_per_worker_bonus: 2,
                ..RaceModifiers::default()
            },
        }
    }
}

/// Berechnet die Einfluss-Kosten für den nächsten Traditions-Schritt.
#[must_use]
pub const fn next_tradition_cost(total_adopted: u32) -> i32 {
    25 + (total_adopted as i32) * 15
}

/// Berechnet den Einfluss-Ertrag pro Runde anhand der eigenen Kolonieanzahl (M68).
#[must_use]
pub const fn influence_per_turn_for_colonies(colony_count: usize) -> i32 {
    3 + (colony_count as i32) * 2
}

/// Aktiviert oder deaktiviert ein Imperiums-Edikt für den Spieler (M67).
pub fn toggle_empire_edict(
    state: &mut GameState,
    edict: EmpireEdict,
) -> Result<Vec<GameEvent>, GameError> {
    let active = if state.empire.active_edicts.contains(&edict) {
        state.empire.active_edicts.remove(&edict);
        false
    } else {
        state.empire.active_edicts.insert(edict);
        true
    };
    Ok(vec![GameEvent::EmpireEdictToggled { edict, active }])
}

/// Schaltet die nächste Stufe eines Traditionsbaums gegen Einfluss frei (M68).
pub fn adopt_tradition(
    state: &mut GameState,
    tree: TraditionTree,
) -> Result<Vec<GameEvent>, GameError> {
    let current = state.empire.tradition_level(tree);
    if current >= MAX_TRADITION_LEVEL {
        return Err(GameError::InvalidCommand(
            "Dieser Traditionsbaum ist bereits vollständig abgeschlossen.".to_string(),
        ));
    }
    let cost = state.empire.next_tradition_cost();
    if state.empire.influence < cost {
        return Err(GameError::InvalidCommand(format!(
            "Nicht genügend Einfluss ({cost} benötigt, {} vorhanden).",
            state.empire.influence
        )));
    }
    state.empire.influence -= cost;
    let new_level = current + 1;
    state.empire.traditions.insert(tree, new_level);
    Ok(vec![GameEvent::TraditionAdopted {
        tree,
        new_level,
        cost,
    }])
}

/// Schaltet einen Aufstiegspfad frei, sobald ein Traditionsbaum abgeschlossen wurde (M68).
pub fn unlock_ascension_perk(
    state: &mut GameState,
    perk: AscensionPerk,
) -> Result<Vec<GameEvent>, GameError> {
    if state.empire.ascension_perks.contains(&perk) {
        return Err(GameError::InvalidCommand(
            "Dieser Aufstiegspfad ist bereits freigeschaltet.".to_string(),
        ));
    }
    if state.empire.available_ascension_slots() == 0 {
        return Err(GameError::InvalidCommand(
            "Kein freier Aufstiegs-Slot verfügbar (schließe zuerst einen Traditionsbaum ab)."
                .to_string(),
        ));
    }
    state.empire.ascension_perks.insert(perk);
    Ok(vec![GameEvent::AscensionPerkUnlocked { perk }])
}

/// Politische Interessengruppen im eigenen Imperium (M72).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PoliticalFaction {
    TradeGuild,
    Academy,
    FleetCommand,
    Ecologists,
}

impl PoliticalFaction {
    /// Alle 4 innenpolitischen Fraktionen.
    #[must_use]
    pub const fn all() -> [Self; 4] {
        [
            Self::TradeGuild,
            Self::Academy,
            Self::FleetCommand,
            Self::Ecologists,
        ]
    }
}

/// Berechneter Zufriedenheits- und Einfluss-Status einer innenpolitischen Fraktion (M72).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactionStatus {
    pub faction: PoliticalFaction,
    /// Zustimmung in Prozent (`0..=100`).
    pub approval: i32,
    /// Zusätzlicher Einfluss pro Runde (`-1..=+2`).
    pub influence_delta: i32,
}

/// Berechnet Zustimmung und Einfluss-Beitrag aller 4 innenpolitischen Fraktionen live aus dem State (M72).
#[must_use]
pub fn evaluate_domestic_factions(state: &GameState) -> Vec<FactionStatus> {
    let empire = &state.empire;
    let at_war = state
        .relations
        .iter()
        .any(|r| r.stance == crate::DiplomaticStance::War);
    let armed_ships: usize = state
        .fleets
        .iter()
        .filter(|f| f.owner == empire.id)
        .flat_map(|f| &f.ships)
        .filter(|s| s.attack > 0)
        .count();
    let has_research_director = state
        .hired_leaders
        .iter()
        .any(|l| l.assignment == crate::LeaderAssignment::Council(crate::CouncilPost::ResearchDirector));
    let has_fleet_admiral = state
        .hired_leaders
        .iter()
        .any(|l| l.assignment == crate::LeaderAssignment::Council(crate::CouncilPost::FleetAdmiral));
    let has_advanced_citizens = state
        .colonies
        .iter()
        .any(|c| c.owner == empire.id && c.citizen_tier != crate::CitizenTier::Pioneers);

    PoliticalFaction::all()
        .into_iter()
        .map(|faction| {
            let mut approval: i32 = match faction {
                PoliticalFaction::TradeGuild => {
                    let mut a = 55;
                    if empire.tax_rate <= 10 {
                        a += 15;
                    } else if empire.tax_rate >= 30 {
                        a -= 20;
                    }
                    a += ((state.market.trade_routes.len() as i32) * 10).min(20);
                    if empire.active_edicts.contains(&EmpireEdict::FreeTradeCharter)
                        || empire.ethic == EmpireEthic::TradeRepublic
                    {
                        a += 10;
                    }
                    if at_war {
                        a -= 10;
                    }
                    a
                }
                PoliticalFaction::Academy => {
                    let mut a = 55;
                    if empire.research.active_tech.is_some() {
                        a += 15;
                    }
                    if empire.active_edicts.contains(&EmpireEdict::ResearchGrants)
                        || empire.ethic == EmpireEthic::ResearchFocus
                    {
                        a += 15;
                    }
                    if has_research_director {
                        a += 10;
                    }
                    a += ((state.relics.len() as i32) * 5).min(15);
                    a
                }
                PoliticalFaction::FleetCommand => {
                    let mut a = 55;
                    if empire.active_edicts.contains(&EmpireEdict::FleetMobilization)
                        || empire.ethic == EmpireEthic::Expansionist
                    {
                        a += 15;
                    }
                    if armed_ships >= 3 {
                        a += 10;
                    } else if armed_ships == 0 {
                        a -= 15;
                    }
                    if has_fleet_admiral {
                        a += 10;
                    }
                    if at_war {
                        a += 10;
                    }
                    if empire.ethic == EmpireEthic::Pacifist {
                        a -= 10;
                    }
                    a
                }
                PoliticalFaction::Ecologists => {
                    let mut a = 60;
                    if empire.active_edicts.contains(&EmpireEdict::FestivalOfWorlds)
                        || empire.ethic == EmpireEthic::Pacifist
                    {
                        a += 15;
                    }
                    if has_advanced_citizens {
                        a += 10;
                    }
                    if empire.tax_rate >= 30 {
                        a -= 15;
                    }
                    if at_war {
                        a -= 15;
                    }
                    a
                }
            };
            approval = approval.clamp(0, 100);
            let influence_delta = if approval >= 75 {
                2
            } else if approval >= 55 {
                1
            } else if approval >= 35 {
                0
            } else {
                -1
            };
            FactionStatus {
                faction,
                approval,
                influence_delta,
            }
        })
        .collect()
}

/// Summierter Einfluss-Beitrag pro Runde aller innenpolitischen Fraktionen (M72).
#[must_use]
pub fn total_faction_influence_delta(state: &GameState) -> i32 {
    evaluate_domestic_factions(state)
        .into_iter()
        .map(|f| f.influence_delta)
        .sum()
}

/// Einfluss-Kosten für einen Antrag in der Galaktischen Gemeinschaft (M73).
pub const RESOLUTION_PROPOSAL_COST: i32 = 20;
/// Einfluss-Kosten für das Anfordern einer gemeinsamen Föderations-Flotte (M73).
pub const FEDERATION_FLEET_COST: i32 = 25;
/// Abklingzeit für das Anfordern einer Föderations-Flotte in Runden (M73).
pub const FEDERATION_FLEET_COOLDOWN: u32 = 15;

/// Galaxisweite Gesetze der Galaktischen Gemeinschaft (M73).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum GalacticResolution {
    /// Freihandelszone (+1 Credits pro Bevölkerung galaxisweit).
    FreeTradeZone,
    /// Wissenschafts-Charta (+1 Forschung pro Wissenschaftler galaxisweit).
    ScienceCharter,
    /// Flottenbegrenzung (+15 % Wachstum, -10 % Flotten-Angriff galaxisweit).
    FleetLimitation,
    /// Krisen-Mobilmachung (+20 % Flotten-Angriff, +1 Produktion/Arbeiter galaxisweit).
    CrisisMobilization,
}

impl GalacticResolution {
    /// Alle 4 abstimmbaren galaktischen Resolutionen.
    #[must_use]
    pub const fn all() -> [Self; 4] {
        [
            Self::FreeTradeZone,
            Self::ScienceCharter,
            Self::FleetLimitation,
            Self::CrisisMobilization,
        ]
    }

    /// Galaxisweite Modifikatoren dieser Resolution.
    #[must_use]
    pub fn modifiers(self) -> RaceModifiers {
        match self {
            Self::FreeTradeZone => RaceModifiers {
                credits_per_pop_bonus: 1,
                ..RaceModifiers::default()
            },
            Self::ScienceCharter => RaceModifiers {
                research_per_scientist_bonus: 1,
                ..RaceModifiers::default()
            },
            Self::FleetLimitation => RaceModifiers {
                growth_bonus_pct: 15,
                combat_attack_bonus_pct: -10,
                ..RaceModifiers::default()
            },
            Self::CrisisMobilization => RaceModifiers {
                combat_attack_bonus_pct: 20,
                production_per_worker_bonus: 1,
                ..RaceModifiers::default()
            },
        }
    }
}

/// Beantragt eine galaxisweite Resolution (Aktivierung oder Aufhebung) in der Galaktischen Gemeinschaft (M73).
pub fn propose_resolution(
    state: &mut GameState,
    resolution: GalacticResolution,
) -> Result<Vec<GameEvent>, GameError> {
    if state.empire.influence < RESOLUTION_PROPOSAL_COST {
        return Err(GameError::InvalidCommand(format!(
            "Nicht genügend Einfluss ({RESOLUTION_PROPOSAL_COST} benötigt, {} vorhanden).",
            state.empire.influence
        )));
    }
    state.empire.influence -= RESOLUTION_PROPOSAL_COST;

    let player_id = state.empire.id;
    let player_votes: u32 = state
        .colonies
        .iter()
        .filter(|c| c.owner == player_id)
        .map(|c| c.population)
        .sum::<u32>()
        .max(1);

    let mut yes_votes = player_votes;
    let mut no_votes = 0_u32;

    for ai in &state.ai_empires {
        let ai_votes: u32 = state
            .colonies
            .iter()
            .filter(|c| c.owner == ai.id)
            .map(|c| c.population)
            .sum();
        if ai_votes == 0 {
            continue;
        }
        let rel = state.relations.iter().find(|r| r.empire_id == ai.id);
        let at_war = rel.is_some_and(|r| r.stance == crate::DiplomaticStance::War);
        let trust = rel.map_or(0, |r| r.trust);
        let supports = !at_war
            && (trust >= 0
                || (resolution == GalacticResolution::CrisisMobilization && state.crisis.spawned));
        if supports {
            yes_votes += ai_votes;
        } else {
            no_votes += ai_votes;
        }
    }

    let passed = yes_votes > no_votes;
    let now_active = if passed {
        if state.active_resolutions.contains(&resolution) {
            state.active_resolutions.remove(&resolution);
            state.empire.active_resolutions.remove(&resolution);
            for ai in &mut state.ai_empires {
                ai.active_resolutions.remove(&resolution);
            }
            false
        } else {
            state.active_resolutions.insert(resolution);
            state.empire.active_resolutions.insert(resolution);
            for ai in &mut state.ai_empires {
                ai.active_resolutions.insert(resolution);
            }
            true
        }
    } else {
        state.active_resolutions.contains(&resolution)
    };

    Ok(vec![GameEvent::ResolutionVoted {
        resolution,
        passed,
        active: now_active,
        yes_votes,
        no_votes,
    }])
}

/// Prüft, ob der Spieler aktuell berechtigt ist, eine gemeinsame Föderations-Flotte anzufordern (M73).
#[must_use]
pub fn can_call_federation_fleet(state: &GameState) -> bool {
    let has_alliance = state
        .relations
        .iter()
        .any(|r| r.stance == crate::DiplomaticStance::Alliance);
    let has_mobilization = state
        .active_resolutions
        .contains(&GalacticResolution::CrisisMobilization);
    has_alliance || has_mobilization
}

/// Fordert eine gemeinsame Föderations-Flotte im Orbit der eigenen Heimatkolonie an (M73).
pub fn call_federation_fleet(state: &mut GameState) -> Result<Vec<GameEvent>, GameError> {
    if !can_call_federation_fleet(state) {
        return Err(GameError::InvalidCommand(
            "Föderations-Flotte erfordert eine Allianz oder die aktive Resolution 'Krisen-Mobilmachung'."
                .to_string(),
        ));
    }
    if state.federation_fleet_cooldown > 0 {
        return Err(GameError::InvalidCommand(format!(
            "Föderations-Flotte ist noch {} Runden in Abklingzeit.",
            state.federation_fleet_cooldown
        )));
    }
    if state.empire.influence < FEDERATION_FLEET_COST {
        return Err(GameError::InvalidCommand(format!(
            "Nicht genügend Einfluss ({FEDERATION_FLEET_COST} benötigt, {} vorhanden).",
            state.empire.influence
        )));
    }
    let player_id = state.empire.id;
    let Some(home_sys) = state
        .colonies
        .iter()
        .find(|c| c.owner == player_id)
        .map(|c| c.system_id)
    else {
        return Err(GameError::InvalidCommand(
            "Keine eigene Kolonie für die Föderations-Flotte vorhanden.".to_string(),
        ));
    };

    state.empire.influence -= FEDERATION_FLEET_COST;
    state.federation_fleet_cooldown = FEDERATION_FLEET_COOLDOWN;

    let fleet_id = crate::FleetId(state.next_fleet_id);
    state.next_fleet_id += 1;
    let mut ships = Vec::with_capacity(2);
    for idx in 1..=2 {
        let ship_id = crate::ShipId(state.next_ship_id);
        state.next_ship_id += 1;
        ships.push(crate::Ship {
            id: ship_id,
            name: format!("Föderations-Kreuzer {idx}"),
            hull_id: crate::HullId("cruiser_hull".to_string()),
            design_id: None,
            max_hp: 60,
            current_hp: 60,
            attack: 22,
            shields: 12,
            armor: 8,
            hit_chance_bonus: 10,
            evasion: 5,
            initiative: 4,
            fuel_range_bonus: 80.0,
            speed: 120.0,
            can_colonize: false,
            troop_capacity: 0,
            combat_xp: 0,
        });
    }
    state.fleets.push(crate::Fleet {
        id: fleet_id,
        owner: player_id,
        name: format!("Föderations-Flotte #{}", fleet_id.0),
        ships,
        status: crate::FleetStatus::Orbiting(home_sys),
    });

    Ok(vec![GameEvent::FederationFleetCalled {
        system_id: home_sys,
        fleet_id,
    }])
}

#[cfg(test)]
mod tests;
