use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{galaxy::Biome, state::GameState};

/// 16 dauerhafte Erfolge / Meilenstein-Abzeichen für das Archiv (M112).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AchievementId {
    FirstColony,
    Explorer5,
    Explorer20,
    TechPioneer,
    TechMaster,
    FleetAdmiral,
    DysonArchitect,
    TradeBaron,
    RelicHunter,
    OrionConqueror,
    CrisisSlayer,
    EcopolisBuilder,
    GaiaMaker,
    AscendedEmpire,
    PlanetCracker,
    GalacticVictor,
}

impl AchievementId {
    /// Alle 16 Erfolge in fester Reihenfolge.
    pub const ALL: [Self; 16] = [
        Self::FirstColony,
        Self::Explorer5,
        Self::Explorer20,
        Self::TechPioneer,
        Self::TechMaster,
        Self::FleetAdmiral,
        Self::DysonArchitect,
        Self::TradeBaron,
        Self::RelicHunter,
        Self::OrionConqueror,
        Self::CrisisSlayer,
        Self::EcopolisBuilder,
        Self::GaiaMaker,
        Self::AscendedEmpire,
        Self::PlanetCracker,
        Self::GalacticVictor,
    ];

    /// i18n-Schlüssel-Suffix für Titel/Beschreibung.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::FirstColony => "first_colony",
            Self::Explorer5 => "explorer_5",
            Self::Explorer20 => "explorer_20",
            Self::TechPioneer => "tech_pioneer",
            Self::TechMaster => "tech_master",
            Self::FleetAdmiral => "fleet_admiral",
            Self::DysonArchitect => "dyson_architect",
            Self::TradeBaron => "trade_baron",
            Self::RelicHunter => "relic_hunter",
            Self::OrionConqueror => "orion_conqueror",
            Self::CrisisSlayer => "crisis_slayer",
            Self::EcopolisBuilder => "ecopolis_builder",
            Self::GaiaMaker => "gaia_maker",
            Self::AscendedEmpire => "ascended_empire",
            Self::PlanetCracker => "planet_cracker",
            Self::GalacticVictor => "galactic_victor",
        }
    }
}

/// Reine Auswertungsfunktion: prüft, welche neuen Erfolge im aktuellen Spielzustand erreicht wurden (M112).
#[must_use]
pub fn evaluate_achievements(
    state: &GameState,
    already_unlocked: &BTreeSet<AchievementId>,
) -> Vec<AchievementId> {
    let player_id = state.empire.id;
    let player_colonies: Vec<_> = state
        .colonies
        .iter()
        .filter(|c| c.owner == player_id)
        .collect();
    let player_ships: usize = state
        .fleets
        .iter()
        .filter(|f| f.owner == player_id)
        .map(|f| f.ships.len())
        .sum();

    let mut newly_unlocked = Vec::new();
    for id in AchievementId::ALL {
        if already_unlocked.contains(&id) {
            continue;
        }
        let met = match id {
            AchievementId::FirstColony => player_colonies.len() >= 2,
            AchievementId::Explorer5 => state.explored_systems.len() >= 5,
            AchievementId::Explorer20 => state.explored_systems.len() >= 20,
            AchievementId::TechPioneer => state.empire.research.unlocked_techs.len() >= 5,
            AchievementId::TechMaster => state.empire.research.unlocked_techs.len() >= 25,
            AchievementId::FleetAdmiral => player_ships >= 10,
            AchievementId::DysonArchitect => state.megastructures.values().any(|m| {
                m.owner == player_id
                    && m.structure_id.as_str() == "dyson_sphere"
                    && m.completed_stage >= 4
            }),
            AchievementId::TradeBaron => state.market.trade_routes.len() >= 3,
            AchievementId::RelicHunter => !state.relics.is_empty(),
            AchievementId::OrionConqueror => state.orion_defeated,
            AchievementId::CrisisSlayer => state.crisis.defeated || state.midgame_crisis.defeated,
            AchievementId::EcopolisBuilder => player_colonies.iter().any(|c| c.is_ecopolis),
            AchievementId::GaiaMaker => player_colonies.iter().any(|c| {
                state
                    .galaxy
                    .planet(c.planet_id)
                    .is_some_and(|p| p.biome == Biome::Gaia)
            }),
            AchievementId::AscendedEmpire => state.empire.ascension_path.is_some(),
            AchievementId::PlanetCracker => state
                .galaxy
                .systems
                .iter()
                .flat_map(|s| &s.planets)
                .any(|p| p.cracked),
            AchievementId::GalacticVictor => state
                .game_result
                .as_ref()
                .is_some_and(|r| r.winner == player_id),
        };
        if met {
            newly_unlocked.push(id);
        }
    }
    newly_unlocked
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{evaluate_achievements, AchievementId};
    use crate::{GameEngine, TechId};

    #[test]
    fn evaluate_achievements_detects_new_milestones_deterministically() {
        let engine = GameEngine::new(42).expect("engine");
        let mut st = engine.state().clone();
        for i in 0..5 {
            st.empire
                .research
                .unlocked_techs
                .insert(TechId(format!("t_{i}")));
        }
        st.orion_defeated = true;

        let mut unlocked = BTreeSet::new();
        let newly = evaluate_achievements(&st, &unlocked);
        assert!(newly.contains(&AchievementId::TechPioneer));
        assert!(newly.contains(&AchievementId::OrionConqueror));

        for id in newly {
            unlocked.insert(id);
        }
        assert!(
            evaluate_achievements(&st, &unlocked).is_empty(),
            "Already unlocked achievements must not fire twice"
        );
    }
}
