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
}

/// Ein vom Spieler angeheuerter Anführer inkl. Level, XP und Zuweisung.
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
}

impl HiredLeader {
    #[must_use]
    pub fn from_def(def: &LeaderDef) -> Self {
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
        }
    }

    /// Benötigte XP für das nächste Level.
    #[must_use]
    pub const fn xp_for_next_level(&self) -> u32 {
        self.level * 50
    }

    /// Effektiver Produktionsbonus (skaliert mit Level).
    #[must_use]
    pub const fn effective_production(&self) -> i32 {
        self.production_bonus * self.level as i32
    }

    /// Effektiver Forschungsbonus (skaliert mit Level).
    #[must_use]
    pub const fn effective_research(&self) -> i32 {
        self.research_bonus * self.level as i32
    }

    /// Effektiver Credits-Bonus (skaliert mit Level).
    #[must_use]
    pub const fn effective_credits(&self) -> i32 {
        self.credits_bonus * self.level as i32
    }

    /// Effektiver Flotten-Angriffsbonus in Prozent (skaliert mit Level).
    #[must_use]
    pub const fn effective_fleet_attack_pct(&self) -> i32 {
        self.fleet_attack_bonus_pct * self.level as i32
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
        LeaderAssignment::Unassigned => {}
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
            LeaderAssignment::Unassigned => {}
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
