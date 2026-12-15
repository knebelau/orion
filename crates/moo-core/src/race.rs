use std::collections::HashSet;

use serde::{Deserialize, Serialize};

/// Start-Punktebudget im MoO2-inspirierten Custom Race Designer.
pub const CUSTOM_RACE_POINT_BUDGET: i32 = 10;

/// Typisierte Trait-ID aus `assets/data/traits.ron`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TraitId(pub String);

impl TraitId {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Typisierte Völker-ID aus `assets/data/races.ron`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct RaceId(pub String);

impl RaceId {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Statische Definition eines Spezies-Traits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TraitDef {
    pub id: TraitId,
    pub name: String,
    pub description: String,
    /// Punktkosten (positiv = kostet Punkte, negativ = liefert Bonus-Punkte).
    pub cost: i32,
    /// Optionale Exklusiv-Gruppe (Traits derselben Gruppe schließen sich gegenseitig aus).
    pub exclusive_group: Option<String>,
    pub growth_bonus_pct: i32,
    pub max_pop_bonus: i32,
    pub production_per_worker_bonus: i32,
    pub research_per_scientist_bonus: i32,
    pub credits_per_pop_bonus: i32,
    pub combat_attack_bonus_pct: i32,
    pub espionage_bonus: i32,
    pub creative: bool,
    pub repulsive: bool,
}

/// Statische Definition eines vorgefertigten Volkes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RaceDef {
    pub id: RaceId,
    pub name: String,
    pub description: String,
    pub traits: Vec<TraitId>,
}

/// Auswahl des Spieler-Volks beim Spielstart (vorgefertigt oder Custom).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RaceSelection {
    Preset(RaceId),
    Custom {
        name: String,
        traits: Vec<TraitId>,
    },
}

impl Default for RaceSelection {
    fn default() -> Self {
        Self::Preset(RaceId("terrans".to_string()))
    }
}

/// Aggregierte Spezies-Modifikatoren eines Imperiums (gespeichert am `Empire`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RaceModifiers {
    pub growth_bonus_pct: i32,
    pub max_pop_bonus: i32,
    pub production_per_worker_bonus: i32,
    pub research_per_scientist_bonus: i32,
    pub credits_per_pop_bonus: i32,
    pub combat_attack_bonus_pct: i32,
    pub espionage_bonus: i32,
    pub creative: bool,
    pub repulsive: bool,
}

impl RaceModifiers {
    /// Berechnet die aggregierten Modifikatoren aus einer Liste von Trait-IDs.
    #[must_use]
    pub fn from_traits(trait_ids: &[TraitId], all_traits: &[TraitDef]) -> Self {
        let mut mods = Self::default();
        for id in trait_ids {
            if let Some(def) = all_traits.iter().find(|t| &t.id == id) {
                mods.growth_bonus_pct += def.growth_bonus_pct;
                mods.max_pop_bonus += def.max_pop_bonus;
                mods.production_per_worker_bonus += def.production_per_worker_bonus;
                mods.research_per_scientist_bonus += def.research_per_scientist_bonus;
                mods.credits_per_pop_bonus += def.credits_per_pop_bonus;
                mods.combat_attack_bonus_pct += def.combat_attack_bonus_pct;
                mods.espionage_bonus += def.espionage_bonus;
                mods.creative |= def.creative;
                mods.repulsive |= def.repulsive;
            }
        }
        mods
    }
}

/// Validiert eine Trait-Kombination gegen das Punktebudget (`CUSTOM_RACE_POINT_BUDGET`)
/// sowie Exklusiv-Gruppen und gibt bei Erfolg die verbleibenden Punkte zurück.
pub fn validate_trait_selection(
    trait_ids: &[TraitId],
    all_traits: &[TraitDef],
) -> Result<i32, String> {
    let mut seen = HashSet::new();
    let mut seen_groups = HashSet::new();
    let mut total_cost = 0_i32;

    for id in trait_ids {
        if !seen.insert(id) {
            return Err(format!("Trait '{}' wurde doppelt ausgewählt.", id.as_str()));
        }
        let Some(def) = all_traits.iter().find(|t| &t.id == id) else {
            return Err(format!("Unbekannter Trait '{}'.", id.as_str()));
        };
        if let Some(group) = &def.exclusive_group {
            if !seen_groups.insert(group.as_str()) {
                return Err(format!(
                    "Trait '{}' steht im Konflikt mit einem anderen Trait derselben Gruppe ({group}).",
                    def.name
                ));
            }
        }
        total_cost += def.cost;
    }

    let remaining = CUSTOM_RACE_POINT_BUDGET - total_cost;
    if remaining < 0 {
        return Err(format!(
            "Trait-Punktebudget überschritten ({total_cost} / {CUSTOM_RACE_POINT_BUDGET} Punkte)."
        ));
    }

    Ok(remaining)
}

#[cfg(test)]
mod tests {
    use crate::{Difficulty, GalaxySize, GameCommand, GameConfig, GameDatabase, GameEngine};

    use super::*;

    #[test]
    fn embedded_races_and_traits_load_and_validate() {
        let db = GameDatabase::load_embedded().expect("Eingebettete DB muss valide sein");
        assert!(db.traits.len() >= 10);
        assert!(db.races.len() >= 6);
        assert!(db.race(&RaceId("aetherians".to_string())).is_some());
        assert!(db.trait_def(&TraitId("creative".to_string())).is_some());
    }

    #[test]
    fn trait_validation_checks_budget_duplicates_and_exclusive_groups() {
        let db = GameDatabase::load_embedded().expect("DB");

        // Gültige Kombination: creative (6) + scholarly (4) = 10 -> 0 übrig
        let remaining = validate_trait_selection(
            &[
                TraitId("creative".to_string()),
                TraitId("scholarly".to_string()),
            ],
            &db.traits,
        )
        .expect("Exakt im Budget");
        assert_eq!(remaining, 0);

        // Über Budget: creative (6) + industrious (5) = 11 > 10
        assert!(validate_trait_selection(
            &[
                TraitId("creative".to_string()),
                TraitId("industrious".to_string()),
            ],
            &db.traits,
        )
        .is_err());

        // Exklusiv-Gruppen-Konflikt: fertile + slow_breeders
        assert!(validate_trait_selection(
            &[
                TraitId("fertile".to_string()),
                TraitId("slow_breeders".to_string()),
            ],
            &db.traits,
        )
        .is_err());

        // Duplikat
        assert!(validate_trait_selection(
            &[
                TraitId("fertile".to_string()),
                TraitId("fertile".to_string()),
            ],
            &db.traits,
        )
        .is_err());
    }

    #[test]
    fn preset_and_custom_races_apply_colony_and_diplomacy_modifiers() {
        let baseline_cfg = GameConfig {
            galaxy_size: GalaxySize::Small,
            ai_count: 1,
            difficulty: Difficulty::Normal,
            seed: Some(42),
            custom_system_count: None,
            player_race: RaceSelection::Custom {
                name: "Baseline".to_string(),
                traits: Vec::new(),
            },
            hyperlane_mode: false,
            ethic: crate::EmpireEthic::default(),
            galaxy_shape: crate::GalaxyShape::Elliptical,
            emblem: crate::EmpireEmblem::default(),
            crisis_strength: crate::CrisisStrength::Normal,
            turn_limit: None,
            allow_turn_undo: true,
        };
        let baseline = GameEngine::from_config(&baseline_cfg).expect("Baseline");
        let base_home_id = baseline.player_colony_ids()[0];
        let base_yields = baseline.colony_yields(base_home_id).expect("Yields");
        let base_max_pop = baseline.state().colonies[0].max_population;

        let custom_cfg = GameConfig {
            galaxy_size: GalaxySize::Small,
            ai_count: 1,
            difficulty: Difficulty::Normal,
            seed: Some(42),
            custom_system_count: None,
            player_race: RaceSelection::Custom {
                name: "Sternen-Ingenieure".to_string(),
                traits: vec![
                    TraitId("industrious".to_string()),
                    TraitId("subterranean".to_string()),
                    TraitId("scholarly".to_string()),
                    TraitId("repulsive".to_string()),
                ],
            },
            hyperlane_mode: false,
            ethic: crate::EmpireEthic::default(),
            galaxy_shape: crate::GalaxyShape::Elliptical,
            emblem: crate::EmpireEmblem::default(),
            crisis_strength: crate::CrisisStrength::Normal,
            turn_limit: None,
            allow_turn_undo: true,
        };
        let mut custom = GameEngine::new(1).expect("Engine");
        custom
            .execute(GameCommand::NewGameWithConfig { config: custom_cfg })
            .expect("Custom Race startet");

        assert_eq!(custom.state().empire.name, "Sternen-Ingenieure");
        let custom_home_id = custom.player_colony_ids()[0];
        let custom_yields = custom.colony_yields(custom_home_id).expect("Yields");
        let custom_max_pop = custom.state().colonies[0].max_population;

        assert_eq!(custom_max_pop, base_max_pop + 2);
        assert!(custom_yields.production > base_yields.production);
        assert!(custom_yields.research > base_yields.research);
        let base_trust = baseline.state().relations[0].trust;
        let custom_trust = custom.state().relations[0].trust;
        assert_eq!(
            custom_trust,
            base_trust - 20,
            "Repulsive muss initiales Vertrauen um -20 senken"
        );
    }
}
