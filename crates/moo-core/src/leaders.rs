use serde::{Deserialize, Serialize};

use crate::{
    colony::ColonyId,
    command::{GameError, GameEvent},
    data::GameDatabase,
    fleet::FleetId,
    state::GameState,
};

/// Maximales Erfahrungslevel eines Anführers.
pub const MAX_LEADER_LEVEL: u32 = 5;
/// XP-Gewinn pro Runde für zugewiesene Anführer.
pub const LEADER_XP_PER_TURN: u32 = 15;
/// Standard-Dienstzeit eines Anführers in Runden bis zur Nachfolge (M69).
pub const DEFAULT_LEADER_MAX_AGE: u32 = 80;

const fn default_leader_max_age() -> u32 {
    DEFAULT_LEADER_MAX_AGE
}

/// Individueller Charakter-Trait eines Anführers (M69).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LeaderTrait {
    Visionary,
    Logistician,
    MerchantPrince,
    Tactician,
    Inspiring,
}

impl LeaderTrait {
    /// Deterministischer Trait aus einem Hash-Seed.
    #[must_use]
    pub fn from_hash(seed: u64) -> Self {
        match seed % 5 {
            0 => Self::Visionary,
            1 => Self::Logistician,
            2 => Self::MerchantPrince,
            3 => Self::Tactician,
            _ => Self::Inspiring,
        }
    }
}

/// Wählbare Spezialisierung eines Anführers ab Level 2 (M69).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LeaderSpecialization {
    MasterArchitect,
    ChiefScientist,
    GrandTactician,
}

impl LeaderSpecialization {
    #[must_use]
    pub const fn all() -> [Self; 3] {
        [
            Self::MasterArchitect,
            Self::ChiefScientist,
            Self::GrandTactician,
        ]
    }
}

/// Minister-Posten im Imperiums-Rat mit reichsweiten Boni (M69).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CouncilPost {
    ResearchDirector,
    TradeMinister,
    FleetAdmiral,
}

impl CouncilPost {
    #[must_use]
    pub const fn all() -> [Self; 3] {
        [
            Self::ResearchDirector,
            Self::TradeMinister,
            Self::FleetAdmiral,
        ]
    }
}

/// Typisierte Anführer-ID aus `assets/data/leaders.ron`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct LeaderId(pub String);

impl LeaderId {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Einsatzrolle eines Anführers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LeaderRole {
    ColonyGovernor,
    FleetCommander,
}

/// Statische Definition eines Anführers aus `assets/data/leaders.ron`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaderDef {
    pub id: LeaderId,
    pub name: String,
    pub role: LeaderRole,
    pub title: String,
    pub description: String,
    pub hire_cost: i32,
    pub upkeep: i32,
    #[serde(default)]
    pub production_bonus: i32,
    #[serde(default)]
    pub research_bonus: i32,
    #[serde(default)]
    pub credits_bonus: i32,
    #[serde(default)]
    pub morale_bonus: i32,
    #[serde(default)]
    pub fleet_attack_bonus_pct: i32,
    #[serde(default)]
    pub espionage_bonus: i32,
}

/// Aktuelle Zuweisung eines angeheuerten Anführers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LeaderAssignment {
    Unassigned,
    Colony(ColonyId),
    Fleet(FleetId),
    /// Minister-Posten im Imperiums-Rat (M69).
    Council(CouncilPost),
}

/// Ein vom Spieler angeheuerter Anführer inkl. Level, XP, Trait, Spezialisierung & Alterung (M69).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HiredLeader {
    pub id: LeaderId,
    pub name: String,
    pub role: LeaderRole,
    pub level: u32,
    pub xp: u32,
    pub upkeep: i32,
    pub assignment: LeaderAssignment,
    pub production_bonus: i32,
    pub research_bonus: i32,
    pub credits_bonus: i32,
    pub morale_bonus: i32,
    pub fleet_attack_bonus_pct: i32,
    pub espionage_bonus: i32,
    #[serde(default)]
    pub trait_kind: Option<LeaderTrait>,
    #[serde(default)]
    pub specialization: Option<LeaderSpecialization>,
    #[serde(default)]
    pub age_turns: u32,
    #[serde(default = "default_leader_max_age")]
    pub max_age_turns: u32,
}

impl HiredLeader {
    #[must_use]
    pub fn from_def(def: &LeaderDef) -> Self {
        let id_hash: u64 = def
            .id
            .as_str()
            .bytes()
            .fold(0x517C_C1B7_2722_0A95_u64, |acc, b| {
                acc.wrapping_mul(31).wrapping_add(u64::from(b))
            });
        Self {
            id: def.id.clone(),
            name: def.name.clone(),
            role: def.role,
            level: 1,
            xp: 0,
            upkeep: def.upkeep,
            assignment: LeaderAssignment::Unassigned,
            production_bonus: def.production_bonus,
            research_bonus: def.research_bonus,
            credits_bonus: def.credits_bonus,
            morale_bonus: def.morale_bonus,
            fleet_attack_bonus_pct: def.fleet_attack_bonus_pct,
            espionage_bonus: def.espionage_bonus,
            trait_kind: Some(LeaderTrait::from_hash(id_hash)),
            specialization: None,
            age_turns: 0,
            max_age_turns: DEFAULT_LEADER_MAX_AGE,
        }
    }

    /// Benötigte XP für das nächste Level.
    #[must_use]
    pub const fn xp_for_next_level(&self) -> u32 {
        self.level * 50
    }

    /// Effektiver Produktionsbonus (skaliert mit Level, inkl. Trait & Spezialisierung).
    #[must_use]
    pub const fn effective_production(&self) -> i32 {
        let base = self.production_bonus * self.level as i32;
        let trait_b = match self.trait_kind {
            Some(LeaderTrait::Logistician) => 2,
            _ => 0,
        };
        let spec_b = match self.specialization {
            Some(LeaderSpecialization::MasterArchitect) => 3,
            _ => 0,
        };
        base + trait_b + spec_b
    }

    /// Effektiver Forschungsbonus (skaliert mit Level, inkl. Trait & Spezialisierung).
    #[must_use]
    pub const fn effective_research(&self) -> i32 {
        let base = self.research_bonus * self.level as i32;
        let trait_b = match self.trait_kind {
            Some(LeaderTrait::Visionary) => 2,
            _ => 0,
        };
        let spec_b = match self.specialization {
            Some(LeaderSpecialization::ChiefScientist) => 4,
            _ => 0,
        };
        base + trait_b + spec_b
    }

    /// Effektiver Credits-Bonus (skaliert mit Level, inkl. Trait & Spezialisierung).
    #[must_use]
    pub const fn effective_credits(&self) -> i32 {
        let base = self.credits_bonus * self.level as i32;
        let trait_b = match self.trait_kind {
            Some(LeaderTrait::MerchantPrince) => 3,
            _ => 0,
        };
        let spec_b = match self.specialization {
            Some(LeaderSpecialization::GrandTactician) => 3,
            _ => 0,
        };
        base + trait_b + spec_b
    }

    /// Effektiver Moralbonus (inkl. Trait & Spezialisierung).
    #[must_use]
    pub const fn effective_morale(&self) -> i32 {
        let trait_b = match self.trait_kind {
            Some(LeaderTrait::Inspiring) => 10,
            _ => 0,
        };
        let spec_b = match self.specialization {
            Some(LeaderSpecialization::MasterArchitect) => 10,
            _ => 0,
        };
        self.morale_bonus + trait_b + spec_b
    }

    /// Effektiver Flotten-Angriffsbonus in Prozent (skaliert mit Level, inkl. Trait & Spezialisierung).
    #[must_use]
    pub const fn effective_fleet_attack_pct(&self) -> i32 {
        let base = self.fleet_attack_bonus_pct * self.level as i32;
        let trait_b = match self.trait_kind {
            Some(LeaderTrait::Tactician) => 10,
            _ => 0,
        };
        let spec_b = match self.specialization {
            Some(LeaderSpecialization::GrandTactician) => 15,
            _ => 0,
        };
        base + trait_b + spec_b
    }

    /// Reichsweiter Bonus als Minister im Imperiums-Rat: `(credits, research, fleet_attack_pct)`.
    #[must_use]
    pub const fn council_bonuses(&self) -> (i32, i32, i32) {
        match self.assignment {
            LeaderAssignment::Council(CouncilPost::ResearchDirector) => {
                (0, 4 * self.level as i32 + self.effective_research(), 0)
            }
            LeaderAssignment::Council(CouncilPost::TradeMinister) => {
                (6 * self.level as i32 + self.effective_credits(), 0, 0)
            }
            LeaderAssignment::Council(CouncilPost::FleetAdmiral) => (0, 0, 5 * self.level as i32),
            _ => (0, 0, 0),
        }
    }
}

/// Heuert einen Anführer aus dem Pool gegen Credits an.
pub fn hire_leader(
    state: &mut GameState,
    db: &GameDatabase,
    leader_id: LeaderId,
) -> Result<Vec<GameEvent>, GameError> {
    let Some(def) = db.leader(&leader_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Unbekannter Anführer '{}'.",
            leader_id.as_str()
        )));
    };
    if state.hired_leaders.iter().any(|l| l.id == leader_id) {
        return Err(GameError::InvalidCommand(format!(
            "Anführer '{}' wurde bereits angeheuert.",
            def.name
        )));
    }
    if state.empire.credits < def.hire_cost {
        return Err(GameError::InvalidCommand(format!(
            "Nicht genügend Credits für '{}' ({} benötigt, {} vorhanden).",
            def.name, def.hire_cost, state.empire.credits
        )));
    }

    state.empire.credits -= def.hire_cost;
    state.hired_leaders.push(HiredLeader::from_def(def));

    Ok(vec![GameEvent::LeaderHired {
        leader_id,
        cost: def.hire_cost,
    }])
}

/// Entlässt einen angeheuerten Anführer.
pub fn dismiss_leader(
    state: &mut GameState,
    leader_id: LeaderId,
) -> Result<Vec<GameEvent>, GameError> {
    let Some(pos) = state.hired_leaders.iter().position(|l| l.id == leader_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Anführer '{}' ist nicht angeheuert.",
            leader_id.as_str()
        )));
    };
    state.hired_leaders.remove(pos);
    Ok(vec![GameEvent::LeaderDismissed { leader_id }])
}

/// Weist einen angeheuerten Anführer einer Kolonie, einer Flotte oder dem Pool (`Unassigned`) zu.
pub fn assign_leader(
    state: &mut GameState,
    leader_id: LeaderId,
    assignment: LeaderAssignment,
) -> Result<Vec<GameEvent>, GameError> {
    let player_id = state.empire.id;
    let Some(idx) = state.hired_leaders.iter().position(|l| l.id == leader_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Anführer '{}' ist nicht angeheuert.",
            leader_id.as_str()
        )));
    };
    let role = state.hired_leaders[idx].role;

    match assignment {
        LeaderAssignment::Unassigned | LeaderAssignment::Council(_) => {}
        LeaderAssignment::Colony(colony_id) => {
            if role != LeaderRole::ColonyGovernor {
                return Err(GameError::InvalidCommand(
                    "Nur Kolonie-Verwalter können Kolonien zugewiesen werden.".to_string(),
                ));
            }
            let valid = state
                .colonies
                .iter()
                .any(|c| c.id == colony_id && c.owner == player_id);
            if !valid {
                return Err(GameError::InvalidCommand(format!(
                    "Eigene Kolonie {:?} nicht gefunden.",
                    colony_id
                )));
            }
        }
        LeaderAssignment::Fleet(fleet_id) => {
            if role != LeaderRole::FleetCommander {
                return Err(GameError::InvalidCommand(
                    "Nur Flotten-Kommandanten können Flotten zugewiesen werden.".to_string(),
                ));
            }
            let valid = state
                .fleets
                .iter()
                .any(|f| f.id == fleet_id && f.owner == player_id);
            if !valid {
                return Err(GameError::InvalidCommand(format!(
                    "Eigene Flotte {:?} nicht gefunden.",
                    fleet_id
                )));
            }
        }
    }

    // Falls bereits ein anderer Anführer auf demselben Ziel sitzt, diesen abziehen.
    if assignment != LeaderAssignment::Unassigned {
        for other in &mut state.hired_leaders {
            if other.assignment == assignment {
                other.assignment = LeaderAssignment::Unassigned;
            }
        }
    }

    state.hired_leaders[idx].assignment = assignment;
    Ok(vec![GameEvent::LeaderAssigned {
        leader_id,
        assignment,
    }])
}

/// Wählt eine dauerhafte Spezialisierung für einen angeheuerten Anführer ab Level 2 (M69).
pub fn choose_leader_specialization(
    state: &mut GameState,
    leader_id: LeaderId,
    specialization: LeaderSpecialization,
) -> Result<Vec<GameEvent>, GameError> {
    let Some(leader) = state.hired_leaders.iter_mut().find(|l| l.id == leader_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Anführer '{}' ist nicht angeheuert.",
            leader_id.as_str()
        )));
    };
    if leader.level < 2 {
        return Err(GameError::InvalidCommand(
            "Spezialisierung ist erst ab Level 2 verfügbar.".to_string(),
        ));
    }
    if leader.specialization.is_some() {
        return Err(GameError::InvalidCommand(
            "Dieser Anführer hat bereits eine Spezialisierung gewählt.".to_string(),
        ));
    }
    leader.specialization = Some(specialization);
    Ok(vec![GameEvent::LeaderSpecialized {
        leader_id,
        specialization,
    }])
}

/// Berechnet XP-Fortschritt, Level-Ups und Unterhaltskosten aller Anführer am Rundenende.
/// Gibt `(total_upkeep, level_up_events)` zurück.
pub fn advance_leaders_turn(state: &mut GameState) -> (i32, Vec<GameEvent>) {
    let player_id = state.empire.id;
    let mut events = Vec::new();
    let mut total_upkeep = 0_i32;

    for leader in &mut state.hired_leaders {
        total_upkeep += leader.upkeep;

        // Zuweisung bereinigen, falls Kolonie/Flotte nicht mehr existiert
        match leader.assignment {
            LeaderAssignment::Colony(cid) => {
                if !state
                    .colonies
                    .iter()
                    .any(|c| c.id == cid && c.owner == player_id)
                {
                    leader.assignment = LeaderAssignment::Unassigned;
                }
            }
            LeaderAssignment::Fleet(fid) => {
                if !state
                    .fleets
                    .iter()
                    .any(|f| f.id == fid && f.owner == player_id)
                {
                    leader.assignment = LeaderAssignment::Unassigned;
                }
            }
            LeaderAssignment::Unassigned | LeaderAssignment::Council(_) => {}
        }

        // M69: Alterung & Nachfolge
        leader.age_turns = leader.age_turns.saturating_add(1);
        if leader.max_age_turns > 0 && leader.age_turns >= leader.max_age_turns {
            leader.age_turns = 0;
            leader.level = (leader.level / 2).max(1);
            leader.xp = 0;
            leader.specialization = None;
            let next_hash = state
                .seed
                .wrapping_add(u64::from(state.turn).wrapping_mul(37))
                .wrapping_add(leader.name.len() as u64);
            leader.trait_kind = Some(LeaderTrait::from_hash(next_hash));
            if !leader.name.ends_with(" II") {
                leader.name = format!("{} II", leader.name);
            }
            events.push(GameEvent::LeaderRetired {
                leader_id: leader.id.clone(),
                successor_name: leader.name.clone(),
            });
            continue;
        }

        if leader.assignment != LeaderAssignment::Unassigned && leader.level < MAX_LEADER_LEVEL {
            leader.xp += LEADER_XP_PER_TURN;
            let needed = leader.xp_for_next_level();
            if leader.xp >= needed {
                leader.xp -= needed;
                leader.level += 1;
                events.push(GameEvent::LeaderLeveledUp {
                    leader_id: leader.id.clone(),
                    new_level: leader.level,
                });
            }
        }
    }

    (total_upkeep, events)
}

#[cfg(test)]
mod tests {
    use crate::{
        CouncilPost, GameCommand, GameEngine, GameEvent, LeaderAssignment, LeaderSpecialization,
    };

    #[test]
    fn leader_traits_specialization_council_posts_and_retirement_work() {
        let mut engine = GameEngine::new(42).expect("engine");
        let leader_id = engine.db().leaders[0].id.clone();

        engine
            .execute(GameCommand::HireLeader {
                leader_id: leader_id.clone(),
            })
            .expect("hire leader");
        assert!(engine.state().hired_leaders[0].trait_kind.is_some());

        // Vor Level 2 darf keine Spezialisierung gewählt werden
        assert!(engine
            .execute(GameCommand::ChooseLeaderSpecialization {
                leader_id: leader_id.clone(),
                specialization: LeaderSpecialization::ChiefScientist,
            })
            .is_err());

        // Minister-Posten im Imperiums-Rat zuweisen -> globaler Forschungsbonus
        let rp_before = engine.state().empire_income(engine.db()).research_per_turn;
        engine
            .execute(GameCommand::AssignLeader {
                leader_id: leader_id.clone(),
                assignment: LeaderAssignment::Council(CouncilPost::ResearchDirector),
            })
            .expect("assign council");
        let rp_after = engine.state().empire_income(engine.db()).research_per_turn;
        assert!(
            rp_after > rp_before,
            "ResearchDirector council post must boost empire research per turn"
        );

        // Auf Level 2 und kurz vor Ruhestand setzen -> Spezialisierung & Nachfolge prüfen
        let mut st = engine.state().clone();
        st.hired_leaders[0].level = 2;
        st.hired_leaders[0].age_turns = st.hired_leaders[0].max_age_turns - 1;
        let ron = ron::to_string(&st).expect("ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("load");

        engine
            .execute(GameCommand::ChooseLeaderSpecialization {
                leader_id: leader_id.clone(),
                specialization: LeaderSpecialization::ChiefScientist,
            })
            .expect("specialize");
        assert_eq!(
            engine.state().hired_leaders[0].specialization,
            Some(LeaderSpecialization::ChiefScientist)
        );

        let evs = engine.execute(GameCommand::EndTurn).expect("turn");
        assert!(
            evs.iter()
                .any(|e| matches!(e, GameEvent::LeaderRetired { .. })),
            "Leader reaching max_age_turns must retire and hand over to successor"
        );
        assert_eq!(engine.state().hired_leaders[0].age_turns, 0);
        assert!(engine.state().hired_leaders[0].name.ends_with(" II"));
    }
}
