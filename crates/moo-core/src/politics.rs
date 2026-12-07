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

#[cfg(test)]
mod tests {
    use crate::{EmpireEdict, EmpireEthic, GameCommand, GameConfig, GameEngine};

    #[test]
    fn ethic_and_edicts_apply_effective_modifiers_and_upkeep() {
        let cfg = GameConfig {
            ethic: EmpireEthic::ResearchFocus,
            ..GameConfig::default()
        };
        let mut engine = GameEngine::from_config(&cfg).expect("engine");
        assert_eq!(engine.state().empire.ethic, EmpireEthic::ResearchFocus);
        assert!(engine.state().empire.effective_modifiers().research_per_scientist_bonus >= 2);

        let income_before = engine.state().empire_income(engine.db());
        engine
            .execute(GameCommand::ToggleEmpireEdict {
                edict: EmpireEdict::ResearchGrants,
            })
            .expect("enable edict");
        assert!(engine
            .state()
            .empire
            .active_edicts
            .contains(&EmpireEdict::ResearchGrants));

        let income_after = engine.state().empire_income(engine.db());
        assert_eq!(
            income_after.credits_per_turn,
            income_before.credits_per_turn - EmpireEdict::ResearchGrants.upkeep(),
            "Enabling ResearchGrants must deduct its per-turn upkeep from empire income"
        );
        assert!(
            income_after.research_per_turn > income_before.research_per_turn,
            "ResearchGrants must boost per-turn research"
        );

        // Toggle off -> zurück auf Ausgangswert
        engine
            .execute(GameCommand::ToggleEmpireEdict {
                edict: EmpireEdict::ResearchGrants,
            })
            .expect("disable edict");
        assert!(!engine
            .state()
            .empire
            .active_edicts
            .contains(&EmpireEdict::ResearchGrants));
        assert_eq!(
            engine.state().empire_income(engine.db()).credits_per_turn,
            income_before.credits_per_turn
        );
    }

    #[test]
    fn traditions_and_ascension_perks_consume_influence_and_grant_bonuses() {
        use crate::{AscensionPerk, TraditionTree};
        let mut engine = GameEngine::new(42).expect("engine");
        assert_eq!(engine.state().empire.influence, 0);

        // Nach EndTurn erhält der Spieler Einfluss (+5 bei 1 Kolonie)
        engine.execute(GameCommand::EndTurn).expect("turn 1");
        assert!(engine.state().empire.influence >= 5);

        // Aufstiegspfad vor Abschluss eines Baumes muss fehlschlagen
        assert!(engine
            .execute(GameCommand::UnlockAscensionPerk {
                perk: AscensionPerk::CyberneticEvolution,
            })
            .is_err());

        // Genügend Einfluss für alle 3 Stufen von Discovery laden (25 + 40 + 55 = 120)
        let mut st = engine.state().clone();
        st.empire.influence = 150;
        let ron = ron::to_string(&st).expect("ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("load");

        let rp_mod_before = engine
            .state()
            .empire
            .effective_modifiers()
            .research_per_scientist_bonus;
        for expected_lvl in 1..=3 {
            engine
                .execute(GameCommand::AdoptTradition {
                    tree: TraditionTree::Discovery,
                })
                .expect("adopt discovery");
            assert_eq!(
                engine.state().empire.tradition_level(TraditionTree::Discovery),
                expected_lvl
            );
        }
        assert_eq!(engine.state().empire.influence, 30);
        assert_eq!(engine.state().empire.available_ascension_slots(), 1);
        assert_eq!(
            engine
                .state()
                .empire
                .effective_modifiers()
                .research_per_scientist_bonus,
            rp_mod_before + 3
        );

        // Jetzt Aufstiegspfad freischalten -> Slot verbraucht, +2 Prod & +2 Forschung
        engine
            .execute(GameCommand::UnlockAscensionPerk {
                perk: AscensionPerk::CyberneticEvolution,
            })
            .expect("unlock ascension");
        assert_eq!(engine.state().empire.available_ascension_slots(), 0);
        assert!(engine
            .state()
            .empire
            .ascension_perks
            .contains(&AscensionPerk::CyberneticEvolution));
        assert_eq!(
            engine
                .state()
                .empire
                .effective_modifiers()
                .research_per_scientist_bonus,
            rp_mod_before + 5
        );
    }

    #[test]
    fn domestic_factions_react_to_taxes_edicts_and_affect_influence() {
        use crate::{evaluate_domestic_factions, total_faction_influence_delta, PoliticalFaction};

        let mut engine = GameEngine::new(42).expect("engine");
        let base_factions = evaluate_domestic_factions(engine.state());
        assert_eq!(base_factions.len(), 4);

        let guild_low_tax = base_factions
            .iter()
            .find(|f| f.faction == PoliticalFaction::TradeGuild)
            .expect("guild")
            .approval;
        let eco_low_tax = base_factions
            .iter()
            .find(|f| f.faction == PoliticalFaction::Ecologists)
            .expect("eco")
            .approval;

        // Hohe Steuern senken Zufriedenheit von Handelsgilde & Ökologen deutlich
        engine
            .execute(GameCommand::SetTaxRate { rate: 40 })
            .expect("high tax");
        let high_tax_factions = evaluate_domestic_factions(engine.state());
        let guild_high_tax = high_tax_factions
            .iter()
            .find(|f| f.faction == PoliticalFaction::TradeGuild)
            .expect("guild")
            .approval;
        let eco_high_tax = high_tax_factions
            .iter()
            .find(|f| f.faction == PoliticalFaction::Ecologists)
            .expect("eco")
            .approval;
        assert!(guild_high_tax < guild_low_tax);
        assert!(eco_high_tax < eco_low_tax);

        // Steuern senken + Freihandels-Charta -> Handelsgilde steigt & liefert positiven Einfluss
        engine
            .execute(GameCommand::SetTaxRate { rate: 5 })
            .expect("low tax");
        engine
            .execute(GameCommand::ToggleEmpireEdict {
                edict: EmpireEdict::FreeTradeCharter,
            })
            .expect("edict");
        let boosted = evaluate_domestic_factions(engine.state());
        let guild_boosted = boosted
            .iter()
            .find(|f| f.faction == PoliticalFaction::TradeGuild)
            .expect("guild");
        assert!(guild_boosted.approval >= 75);
        assert_eq!(guild_boosted.influence_delta, 2);
        assert!(total_faction_influence_delta(engine.state()) > 0);
    }
}
