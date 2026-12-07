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
}
