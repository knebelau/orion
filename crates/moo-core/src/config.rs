use serde::{Deserialize, Serialize};

use crate::{
    colony::EmpireEmblem,
    data::GameDatabase,
    galaxy::{GalaxyShape, DEFAULT_SYSTEM_COUNT, MAX_SYSTEM_COUNT, MIN_SYSTEM_COUNT},
    politics::EmpireEthic,
    race::{validate_trait_selection, RaceSelection},
};

/// Minimale Anzahl an KI-Gegnern (0 = Solo-Sandbox, 1 = 2 Spieler insgesamt).
pub const MIN_AI_COUNT: usize = 0;
/// Maximale Anzahl an KI-Gegnern (7 = 8 Spieler insgesamt).
pub const MAX_AI_COUNT: usize = 7;
/// Standard-Anzahl an KI-Gegnern.
pub const DEFAULT_AI_COUNT: usize = 1;
/// Deterministischer Fallback-Seed, falls `GameConfig::seed` `None` ist.
pub const DEFAULT_GAME_SEED: u64 = 42;

/// Vordefinierte Galaxie-Größen für das „Neues Spiel“-Setup (M46/M77: bis 1.000 Systeme).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum GalaxySize {
    Small,
    #[default]
    Medium,
    Large,
    Huge,
    Massive,
    Colossal,
    Galactic,
    Supercluster,
    Quadrant,
    Universe,
}

impl GalaxySize {
    /// Alle verfügbaren Galaxie-Größen in aufsteigender Reihenfolge.
    #[must_use]
    pub const fn all() -> [Self; 10] {
        [
            Self::Small,
            Self::Medium,
            Self::Large,
            Self::Huge,
            Self::Massive,
            Self::Colossal,
            Self::Galactic,
            Self::Supercluster,
            Self::Quadrant,
            Self::Universe,
        ]
    }

    /// Anzahl der generierten Sternensysteme für diese Galaxie-Größe.
    #[must_use]
    pub const fn system_count(self) -> usize {
        match self {
            Self::Small => 16,
            Self::Medium => DEFAULT_SYSTEM_COUNT,
            Self::Large => 40,
            Self::Huge => 60,
            Self::Massive => 90,
            Self::Colossal => 130,
            Self::Galactic => 180,
            Self::Supercluster => 320,
            Self::Quadrant => 550,
            Self::Universe => 1000,
        }
    }
}

/// Konfigurierbare Stärke der Endgame-Krise im Spielstart-Menü (M102).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CrisisStrength {
    Off,
    #[default]
    Normal,
    Strong,
}

impl CrisisStrength {
    pub const ALL: [Self; 3] = [Self::Off, Self::Normal, Self::Strong];

    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Normal => "normal",
            Self::Strong => "strong",
        }
    }
}

/// Schwierigkeitsgrad einer Spielpartie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Difficulty {
    Easy,
    #[default]
    Normal,
    Hard,
    Impossible,
}

impl Difficulty {
    /// Alle verfügbaren Schwierigkeitsgrade in aufsteigender Reihenfolge.
    #[must_use]
    pub const fn all() -> [Self; 4] {
        [Self::Easy, Self::Normal, Self::Hard, Self::Impossible]
    }

    /// Start-Credits des Spielers abhängig vom Schwierigkeitsgrad.
    #[must_use]
    pub const fn player_starting_credits(self) -> i32 {
        match self {
            Self::Easy => 150,
            Self::Normal => 100,
            Self::Hard => 75,
            Self::Impossible => 50,
        }
    }

    /// Start-Credits jeder KI-Fraktion abhängig vom Schwierigkeitsgrad.
    #[must_use]
    pub const fn ai_starting_credits(self) -> i32 {
        match self {
            Self::Easy => 50,
            Self::Normal => 100,
            Self::Hard => 150,
            Self::Impossible => 220,
        }
    }

    /// Maximale Anzahl neutraler Piraten-Wächter-Flotten in reichen Systemen.
    #[must_use]
    pub const fn max_pirate_guardians(self) -> usize {
        match self {
            Self::Easy => 2,
            Self::Normal => 4,
            Self::Hard => 6,
            Self::Impossible => 8,
        }
    }
}

/// Vollständige Spielstart-Konfiguration für `GameState::from_config`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameConfig {
    pub galaxy_size: GalaxySize,
    /// Anzahl der KI-Gegner (`0..=7`, Gesamtspieler = `ai_count + 1`).
    pub ai_count: usize,
    pub difficulty: Difficulty,
    /// Optionaler deterministischer Seed (`None` nutzt deterministischen Fallback-Seed).
    pub seed: Option<u64>,
    /// Optionale explizite Systemanzahl (überschreibt `galaxy_size.system_count()`).
    pub custom_system_count: Option<usize>,
    /// Gewähltes Spieler-Volk (vorgefertigt oder Custom Race).
    #[serde(default)]
    pub player_race: RaceSelection,
    /// Optionaler Hyperraum-Korridor-Modus mit strategischen Engpässen (M60).
    #[serde(default)]
    pub hyperlane_mode: bool,
    /// Politische Ausrichtung / Ethik des Spieler-Imperiums (M67).
    #[serde(default)]
    pub ethic: EmpireEthic,
    /// Galaxie-Topologie / Form (M91).
    #[serde(default)]
    pub galaxy_shape: GalaxyShape,
    /// Individuelles Imperiums-Wappen (M94).
    #[serde(default)]
    pub emblem: EmpireEmblem,
    /// Konfigurierbare Stärke der Endgame-Krise (M102).
    #[serde(default)]
    pub crisis_strength: CrisisStrength,
    /// Optionales Rundenlimit für den Punktesieg (M102).
    #[serde(default)]
    pub turn_limit: Option<u32>,
    /// Erlaubt das Zurückspringen auf vorherige Runden-Autosaves (Default: `true`; deaktiviert für Ironman, M138).
    #[serde(default = "default_allow_turn_undo")]
    pub allow_turn_undo: bool,
}

pub(crate) const fn default_allow_turn_undo() -> bool {
    true
}

impl Default for GameConfig {
    fn default() -> Self {
        Self {
            galaxy_size: GalaxySize::Medium,
            ai_count: DEFAULT_AI_COUNT,
            difficulty: Difficulty::Normal,
            seed: Some(DEFAULT_GAME_SEED),
            custom_system_count: None,
            player_race: RaceSelection::default(),
            hyperlane_mode: false,
            ethic: EmpireEthic::default(),
            galaxy_shape: GalaxyShape::Elliptical,
            emblem: EmpireEmblem::default(),
            crisis_strength: CrisisStrength::Normal,
            turn_limit: None,
            allow_turn_undo: true,
        }
    }
}

impl GameConfig {
    /// Liefert die effektive Systemanzahl dieser Konfiguration.
    #[must_use]
    pub fn effective_system_count(&self) -> usize {
        self.custom_system_count
            .unwrap_or_else(|| self.galaxy_size.system_count())
    }

    /// Liefert den effektiven deterministischen Seed.
    #[must_use]
    pub fn resolved_seed(&self) -> u64 {
        self.seed.unwrap_or_else(|| {
            let size_bits = self.effective_system_count() as u64;
            let ai_bits = self.ai_count as u64;
            let diff_bits = match self.difficulty {
                Difficulty::Easy => 1,
                Difficulty::Normal => 2,
                Difficulty::Hard => 3,
                Difficulty::Impossible => 4,
            };
            DEFAULT_GAME_SEED
                .wrapping_mul(6364136223846793005)
                .wrapping_add(size_bits * 1_000_003 + ai_bits * 97 + diff_bits)
        })
    }

    /// Prüft, ob alle Konfigurationsparameter innerhalb gültiger Grenzen liegen.
    pub fn validate(&self) -> Result<(), String> {
        let count = self.effective_system_count();
        if !(MIN_SYSTEM_COUNT..=MAX_SYSTEM_COUNT).contains(&count) {
            return Err(format!(
                "Systemanzahl muss zwischen {MIN_SYSTEM_COUNT} und {MAX_SYSTEM_COUNT} liegen (erhalten: {count})."
            ));
        }
        if self.ai_count > MAX_AI_COUNT {
            return Err(format!(
                "KI-Anzahl darf höchstens {MAX_AI_COUNT} betragen (erhalten: {}).",
                self.ai_count
            ));
        }
        Ok(())
    }

    /// Validiert zusätzlich die Völker- und Trait-Auswahl gegen die `GameDatabase`.
    pub fn validate_with_db(&self, db: &GameDatabase) -> Result<(), String> {
        self.validate()?;
        match &self.player_race {
            RaceSelection::Preset(race_id) => {
                if !db.races.is_empty() && db.race(race_id).is_none() {
                    return Err(format!("Unbekanntes Volk '{}'.", race_id.as_str()));
                }
            }
            RaceSelection::Custom { name, traits } => {
                if name.trim().is_empty() {
                    return Err("Name des eigenen Volkes darf nicht leer sein.".to_string());
                }
                validate_trait_selection(traits, &db.traits)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use crate::{GameCommand, GameEngine, GameState, PIRATE_EMPIRE_ID};

    use super::*;

    #[test]
    fn galaxy_sizes_generate_expected_system_counts() {
        for size in GalaxySize::all() {
            let cfg = GameConfig {
                galaxy_size: size,
                ai_count: 1,
                difficulty: Difficulty::Normal,
                seed: Some(123),
                custom_system_count: None,
                ..GameConfig::default()
            };
            let state = GameState::from_config(&cfg);
            assert_eq!(state.galaxy.systems.len(), size.system_count());
            let unique_names: std::collections::HashSet<&str> = state
                .galaxy
                .systems
                .iter()
                .map(|s| s.name.as_str())
                .collect();
            assert_eq!(
                unique_names.len(),
                size.system_count(),
                "Doppelte Systemnamen bei Größe {size:?}"
            );
        }
    }

    #[test]
    fn multi_ai_setup_places_distinct_home_colonies_and_relations() {
        let cfg = GameConfig {
            galaxy_size: GalaxySize::Large,
            ai_count: 4,
            difficulty: Difficulty::Hard,
            seed: Some(777),
            custom_system_count: None,
            ..GameConfig::default()
        };
        let state = GameState::from_config(&cfg);

        assert_eq!(state.ai_empires.len(), 4);
        assert_eq!(state.relations.len(), 4);
        assert_eq!(state.colonies.len(), 5); // 1 Spieler + 4 KI

        let home_systems: BTreeSet<_> = state.colonies.iter().map(|c| c.system_id).collect();
        assert_eq!(
            home_systems.len(),
            5,
            "Spieler und alle KI-Imperien müssen auf unterschiedlichen Heimatsystemen starten"
        );

        assert_eq!(state.empire.credits, Difficulty::Hard.player_starting_credits());
        for ai in &state.ai_empires {
            assert_eq!(ai.credits, Difficulty::Hard.ai_starting_credits());
            let ai_fleets = state.fleets.iter().filter(|f| f.owner == ai.id).count();
            assert_eq!(ai_fleets, 2);
        }
    }

    #[test]
    fn solo_sandbox_config_spawns_zero_ai_empires() {
        let cfg = GameConfig {
            galaxy_size: GalaxySize::Small,
            ai_count: 0,
            difficulty: Difficulty::Easy,
            seed: None,
            custom_system_count: None,
            ..GameConfig::default()
        };
        let state_a = GameState::from_config(&cfg);
        let state_b = GameState::from_config(&cfg);

        assert_eq!(state_a, state_b, "Seed=None muss deterministisch bleiben");
        assert!(state_a.ai_empires.is_empty());
        assert!(state_a.relations.is_empty());
        assert_eq!(state_a.colonies.len(), 1);
        assert_eq!(
            state_a.empire.credits,
            Difficulty::Easy.player_starting_credits()
        );
        let guardians = state_a
            .fleets
            .iter()
            .filter(|f| f.owner == PIRATE_EMPIRE_ID)
            .count();
        assert!(guardians <= Difficulty::Easy.max_pirate_guardians());
    }

    #[test]
    fn new_game_with_config_command_validates_and_runs_multi_ai_turns() {
        let mut engine = GameEngine::new(1).expect("Engine startet");

        let invalid = GameConfig {
            ai_count: MAX_AI_COUNT + 1,
            ..GameConfig::default()
        };
        assert!(engine
            .execute(GameCommand::NewGameWithConfig { config: invalid })
            .is_err());

        let valid = GameConfig {
            galaxy_size: GalaxySize::Huge,
            ai_count: 3,
            difficulty: Difficulty::Impossible,
            seed: Some(9001),
            custom_system_count: None,
            ..GameConfig::default()
        };
        let events = engine
            .execute(GameCommand::NewGameWithConfig { config: valid })
            .expect("Gültige Config startet Spiel");
        assert!(!events.is_empty());
        assert_eq!(engine.state().galaxy.systems.len(), 60);
        assert_eq!(engine.state().ai_empires.len(), 3);
        assert_eq!(engine.state().difficulty, Difficulty::Impossible);

        for _ in 0..5 {
            while let Some(ev) = engine.state().pending_events.first().cloned() {
                engine
                    .execute(GameCommand::ResolveEvent {
                        active_id: ev.id,
                        choice_index: 0,
                    })
                    .expect("Event lösbar");
            }
            engine.execute(GameCommand::EndTurn).expect("Runde läuft durch");
        }
        assert_eq!(engine.state().turn, 6);
    }

    #[test]
    fn ultra_galaxy_universe_generates_1000_unique_systems_deterministically() {
        use std::collections::BTreeSet;
        assert_eq!(GalaxySize::Supercluster.system_count(), 320);
        assert_eq!(GalaxySize::Quadrant.system_count(), 550);
        assert_eq!(GalaxySize::Universe.system_count(), 1000);

        let g1 = crate::Galaxy::generate(777, GalaxySize::Universe.system_count());
        let g2 = crate::Galaxy::generate(777, GalaxySize::Universe.system_count());
        assert_eq!(g1.systems.len(), 1000);
        assert_eq!(g1, g2, "1,000-system galaxy must be deterministic");

        let unique_names: BTreeSet<&str> = g1.systems.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(
            unique_names.len(),
            1000,
            "All 1,000 star systems must have unique names"
        );
    }

    #[test]
    fn galaxy_shapes_generate_distinct_deterministic_topologies() {
        use crate::{Galaxy, GalaxyShape};

        for shape in GalaxyShape::all() {
            let g1 = Galaxy::generate_with_options(123, 40, true, shape);
            let g2 = Galaxy::generate_with_options(123, 40, true, shape);
            assert_eq!(g1.systems.len(), 40);
            assert_eq!(g1, g2, "Shape {:?} must be deterministic", shape);
        }

        // Ring-Galaxie lässt das Zentrum frei
        let ring = Galaxy::generate_with_options(123, 40, false, GalaxyShape::Ring);
        let cx = ring.width * 0.5;
        let cy = ring.height * 0.5;
        let in_core = ring
            .systems
            .iter()
            .filter(|s| (s.x - cx).hypot(s.y - cy) < ring.height * 0.18)
            .count();
        assert_eq!(in_core, 0, "Ring galaxy must keep the galactic core empty");
    }

    #[test]
    fn special_star_hazards_apply_travel_and_research_rules() {
        use crate::{calculate_travel_turns, Galaxy, SystemHazard};

        let g = Galaxy::generate(42, 60);
        assert!(
            g.systems.iter().any(|s| s.hazard.is_some()),
            "60-system galaxy must contain special star hazards"
        );
        // Heimat-System darf nie eine Gefahr erhalten
        assert_eq!(g.systems[0].hazard, None);

        // Ionen-Sturm erhöht die Reisezeit exakt um +1 Runde
        let mut a = g.systems[0].clone();
        let mut b = g.systems[1].clone();
        a.hazard = None;
        b.hazard = None;
        let normal = calculate_travel_turns(&a, &b, 120.0);
        b.hazard = Some(SystemHazard::IonStorm);
        let stormy = calculate_travel_turns(&a, &b, 120.0);
        assert_eq!(stormy, normal + 1);
    }

    #[test]
    fn crisis_strength_score_victory_and_continue_after_victory_work() {
        use super::CrisisStrength;
        use crate::{GameCommand, GameEngine, VictoryKind};

        let cfg = GameConfig {
            ai_count: 1,
            crisis_strength: CrisisStrength::Off,
            turn_limit: Some(2),
            ..GameConfig::default()
        };
        let mut engine = GameEngine::from_config(&cfg).expect("engine");
        assert!(engine.state().empire_score(engine.state().empire.id) > 0);

        while let Some(ev) = engine.state().pending_events.first().cloned() {
            engine
                .execute(GameCommand::ResolveEvent {
                    active_id: ev.id,
                    choice_index: 0,
                })
                .expect("ev");
        }
        engine.execute(GameCommand::EndTurn).expect("turn 2");
        assert!(
            matches!(
                engine.state().game_result,
                Some(ref r) if r.kind == VictoryKind::Score
            ),
            "Score victory must trigger at turn_limit"
        );

        engine
            .execute(GameCommand::ContinueAfterVictory)
            .expect("continue playing");
        assert!(engine.state().game_result.is_none());
        assert!(engine.state().endless_mode);
    }
}
