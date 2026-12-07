use std::collections::BTreeMap;

use rand::{rngs::StdRng, Rng, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::{
    colony::EmpireId,
    command::{GameError, GameEvent},
    data::GameDatabase,
    state::{GameResult, GameState, VictoryKind},
};

/// Kosten zum Rekrutieren eines Spions.
pub const SPY_RECRUIT_COST: i32 = 30;
/// Unterhaltskosten pro Spion und Runde.
pub const SPY_UPKEEP: i32 = 1;
/// Erster Einberufungs-Zeitpunkt des Galaktischen Rats (ab Runde 200 für epische Mehr-Hundert-Runden-Partien).
pub const COUNCIL_FIRST_TURN: u32 = 200;
/// Intervall in Runden für den Galaktischen Rat.
pub const COUNCIL_INTERVAL_TURNS: u32 = 50;

/// Missionsart für zugewiesene Spione.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SpyMission {
    /// Spionageabwehr im eigenen Imperium.
    CounterEspionage,
    /// Versucht eine Technologie vom Ziel-Imperium zu stehlen (auch durch Tier-Wahl übersprungene!).
    StealTech,
    /// Sabotiert Infrastruktur / Gebäude einer gegnerischen Kolonie.
    Sabotage,
}

/// Spionage-Zustand des Spieler-Imperiums.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EspionageState {
    pub counter_spies: u32,
    pub assigned: BTreeMap<EmpireId, (u32, SpyMission)>,
}

impl EspionageState {
    /// Gesamtanzahl aller Spione des Spielers.
    #[must_use]
    pub fn total_spies(&self) -> u32 {
        let deployed: u32 = self.assigned.values().map(|(c, _)| *c).sum();
        self.counter_spies + deployed
    }
}

/// Laufende Sitzung des Galaktischen Rates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CouncilSession {
    pub turn: u32,
    /// Die 2 stärksten Kandidaten `(EmpireId, Name)`.
    pub candidates: Vec<(EmpireId, String)>,
    /// Stimmgewichte aller teilnehmenden Imperien `(EmpireId, Name, Votes)`.
    pub vote_weights: Vec<(EmpireId, String, u32)>,
}

/// Rekrutiert einen neuen Spion gegen Credits und weist ihn der Spionageabwehr zu.
pub fn recruit_spy(state: &mut GameState) -> Result<Vec<GameEvent>, GameError> {
    if state.empire.credits < SPY_RECRUIT_COST {
        return Err(GameError::InvalidCommand(format!(
            "Nicht genügend Credits für Spion ({SPY_RECRUIT_COST} benötigt, {} vorhanden).",
            state.empire.credits
        )));
    }
    state.empire.credits -= SPY_RECRUIT_COST;
    state.espionage.counter_spies += 1;
    Ok(vec![GameEvent::SpyRecruited {
        total_spies: state.espionage.total_spies(),
    }])
}

/// Sendet einen freien Abwehrspion auf eine Mission bei einer KI-Fraktion (oder ändert die Mission).
pub fn assign_spy(
    state: &mut GameState,
    target_empire: EmpireId,
    mission: SpyMission,
) -> Result<Vec<GameEvent>, GameError> {
    if state.ai_empires.iter().all(|e| e.id != target_empire) {
        return Err(GameError::InvalidCommand(format!(
            "Ziel-Fraktion {:?} nicht gefunden.",
            target_empire
        )));
    }
    if mission == SpyMission::CounterEspionage {
        return recall_spy(state, target_empire);
    }

    if state.espionage.counter_spies == 0 {
        // Falls bereits Spione vor Ort sind, nur Mission umschalten.
        if let Some((count, current_mission)) = state.espionage.assigned.get_mut(&target_empire) {
            if *count > 0 {
                *current_mission = mission;
                return Ok(vec![GameEvent::SpyAssigned {
                    target_empire,
                    mission,
                }]);
            }
        }
        return Err(GameError::InvalidCommand(
            "Keine freien Spione in der Spionageabwehr verfügbar.".to_string(),
        ));
    }

    state.espionage.counter_spies -= 1;
    let entry = state
        .espionage
        .assigned
        .entry(target_empire)
        .or_insert((0, mission));
    entry.0 += 1;
    entry.1 = mission;

    Ok(vec![GameEvent::SpyAssigned {
        target_empire,
        mission,
    }])
}

/// Zieht einen Spion von einer KI-Fraktion zurück in die Spionageabwehr.
pub fn recall_spy(
    state: &mut GameState,
    target_empire: EmpireId,
) -> Result<Vec<GameEvent>, GameError> {
    let Some((count, _)) = state.espionage.assigned.get_mut(&target_empire) else {
        return Err(GameError::InvalidCommand(
            "Keine Spione bei dieser Fraktion stationiert.".to_string(),
        ));
    };
    if *count == 0 {
        return Err(GameError::InvalidCommand(
            "Keine Spione bei dieser Fraktion stationiert.".to_string(),
        ));
    }
    *count -= 1;
    if *count == 0 {
        state.espionage.assigned.remove(&target_empire);
    }
    state.espionage.counter_spies += 1;
    Ok(vec![GameEvent::SpyAssigned {
        target_empire,
        mission: SpyMission::CounterEspionage,
    }])
}

/// Wertet alle aktiven Spionage-Missionen am Rundenende deterministisch aus.
/// Gibt `(spy_upkeep, events)` zurück.
pub fn advance_espionage_turn(
    state: &mut GameState,
    db: &GameDatabase,
) -> (i32, Vec<GameEvent>) {
    let upkeep = (state.espionage.total_spies() as i32) * SPY_UPKEEP;
    let mut events = Vec::new();

    let leader_esp_bonus: i32 = state
        .hired_leaders
        .iter()
        .map(|l| l.espionage_bonus)
        .sum();
    let empire_esp_bonus = state.empire.modifiers.espionage_bonus + leader_esp_bonus;

    let assignments: Vec<(EmpireId, u32, SpyMission)> = state
        .espionage
        .assigned
        .iter()
        .filter(|(_, (c, _))| *c > 0)
        .map(|(&eid, &(c, m))| (eid, c, m))
        .collect();

    for (target_empire, count, mission) in assignments {
        state.rng_counter = state.rng_counter.wrapping_add(1);
        let mut rng = StdRng::seed_from_u64(
            state
                .seed
                .wrapping_add(state.rng_counter.wrapping_mul(0x369D_EA0F_31A5_3F85))
                ^ u64::from(target_empire.0),
        );

        let success_chance = (18 + (count as i32) * 14 + empire_esp_bonus).clamp(10, 88) as u32;
        let roll = rng.gen_range(0..100_u32);

        if roll < success_chance {
            match mission {
                SpyMission::StealTech => {
                    let stealable = state
                        .empire_by_id(target_empire)
                        .and_then(|ai| {
                            ai.research
                                .unlocked_techs
                                .iter()
                                .find(|tid| !state.empire.research.is_unlocked(tid))
                                .cloned()
                        });
                    if let Some(tech_id) = stealable {
                        let tech_name = db
                            .tech(&tech_id)
                            .map_or_else(|| tech_id.as_str().to_string(), |t| t.name.clone());
                        state.empire.research.unlock_external(tech_id);
                        events.push(GameEvent::SpyMissionResult {
                            target_empire,
                            mission,
                            success: true,
                            detail: tech_name,
                        });
                    }
                }
                SpyMission::Sabotage => {
                    if let Some(col) = state
                        .colonies
                        .iter_mut()
                        .find(|c| c.owner == target_empire && !c.buildings.is_empty())
                    {
                        let b_idx = rng.gen_range(0..col.buildings.len());
                        let removed = col.buildings.remove(b_idx);
                        let b_name = db
                            .building(&removed)
                            .map_or_else(|| removed.as_str().to_string(), |b| b.name.clone());
                        if let Some(rel) = state.relation_mut(target_empire) {
                            rel.adjust_trust(-10);
                        }
                        events.push(GameEvent::SpyMissionResult {
                            target_empire,
                            mission,
                            success: true,
                            detail: b_name,
                        });
                    }
                }
                SpyMission::CounterEspionage => {}
            }
        } else if rng.gen_range(0..100_u32) < 20 {
            // Spion wurde enttarnt!
            if let Some((c, _)) = state.espionage.assigned.get_mut(&target_empire) {
                *c = c.saturating_sub(1);
                if *c == 0 {
                    state.espionage.assigned.remove(&target_empire);
                }
            }
            if let Some(rel) = state.relation_mut(target_empire) {
                rel.adjust_trust(-8);
            }
            events.push(GameEvent::SpyMissionResult {
                target_empire,
                mission,
                success: false,
                detail: "Agent enttarnt".to_string(),
            });
        }
    }

    (upkeep, events)
}

/// Prüft, ob der Galaktische Rat einberufen werden soll (alle `COUNCIL_INTERVAL_TURNS` Runden).
pub fn maybe_convene_council(state: &mut GameState) -> Option<GameEvent> {
    if state.active_council.is_some()
        || state.game_result.is_some()
        || state.ai_empires.is_empty()
        || state.turn < COUNCIL_FIRST_TURN
        || !state.turn.is_multiple_of(COUNCIL_INTERVAL_TURNS)
    {
        return None;
    }

    let mut weights: Vec<(EmpireId, String, u32)> = Vec::new();
    let player_pop: u32 = state
        .colonies
        .iter()
        .filter(|c| c.owner == state.empire.id)
        .map(|c| c.population)
        .sum();
    weights.push((
        state.empire.id,
        state.empire.name.clone(),
        player_pop.max(1),
    ));

    for ai in &state.ai_empires {
        let pop: u32 = state
            .colonies
            .iter()
            .filter(|c| c.owner == ai.id)
            .map(|c| c.population)
            .sum();
        if pop > 0 {
            weights.push((ai.id, ai.name.clone(), pop));
        }
    }

    if weights.len() < 2 {
        return None;
    }

    let mut sorted = weights.clone();
    sorted.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0 .0.cmp(&b.0 .0)));
    let candidates: Vec<(EmpireId, String)> = sorted
        .iter()
        .take(2)
        .map(|(id, name, _)| (*id, name.clone()))
        .collect();

    state.active_council = Some(CouncilSession {
        turn: state.turn,
        candidates,
        vote_weights: weights,
    });

    Some(GameEvent::CouncilConvened { turn: state.turn })
}

/// Wertet die Abstimmung im Galaktischen Rat aus (`candidate: None` = Enthaltung).
pub fn vote_council(
    state: &mut GameState,
    player_vote: Option<EmpireId>,
) -> Result<Vec<GameEvent>, GameError> {
    let Some(session) = state.active_council.take() else {
        return Err(GameError::InvalidCommand(
            "Der Galaktische Rat tagt derzeit nicht.".to_string(),
        ));
    };

    if let Some(cid) = player_vote {
        if !session.candidates.iter().any(|(id, _)| *id == cid) {
            state.active_council = Some(session);
            return Err(GameError::InvalidCommand(
                "Gewählter Kandidat steht nicht zur Wahl.".to_string(),
            ));
        }
    }

    let player_id = state.empire.id;
    let mut tally: BTreeMap<EmpireId, u32> = BTreeMap::new();
    let mut total_votes = 0_u32;

    for (voter_id, _, weight) in &session.vote_weights {
        total_votes += *weight;
        let choice: Option<EmpireId> = if *voter_id == player_id {
            player_vote
        } else if session.candidates.iter().any(|(id, _)| id == voter_id) {
            // Kandidat stimmt für sich selbst
            Some(*voter_id)
        } else {
            // KI entscheidet nach diplomatischem Vertrauen zum Spieler
            let player_is_cand = session.candidates.iter().any(|(id, _)| *id == player_id);
            let trust = state.relation(*voter_id).map_or(0, |r| r.trust);
            if player_is_cand && trust >= 25 {
                Some(player_id)
            } else {
                session
                    .candidates
                    .iter()
                    .find(|(id, _)| *id != player_id)
                    .map(|(id, _)| *id)
            }
        };

        if let Some(target) = choice {
            *tally.entry(target).or_insert(0) += *weight;
        }
    }

    // 3/4-Supermehrheit (75 %) erforderlich (votes * 4 >= total_votes * 3)
    let winner = tally
        .iter()
        .max_by_key(|(_, &v)| v)
        .and_then(|(&cid, &votes)| {
            if total_votes > 0 && votes * 4 >= total_votes * 3 {
                Some((cid, votes))
            } else {
                None
            }
        });

    let mut events = Vec::new();
    if let Some((winner_id, winner_votes)) = winner {
        let winner_name = session
            .candidates
            .iter()
            .find(|(id, _)| *id == winner_id)
            .map_or_else(|| format!("#{}", winner_id.0), |(_, n)| n.clone());
        let result = GameResult {
            winner: winner_id,
            winner_name,
            kind: VictoryKind::Diplomatic,
            turn: state.turn,
        };
        state.game_result = Some(result.clone());
        events.push(GameEvent::CouncilResult {
            winner: Some(winner_id),
            winner_votes,
            total_votes,
        });
        events.push(GameEvent::GameEnded { result });
    } else {
        let top_votes = tally.values().copied().max().unwrap_or(0);
        events.push(GameEvent::CouncilResult {
            winner: None,
            winner_votes: top_votes,
            total_votes,
        });
    }

    Ok(events)
}

#[cfg(test)]
mod tests {
    use crate::{
        leaders::{LeaderAssignment, LeaderId},
        GameCommand, GameEngine, GameEvent, TechId, VictoryKind, AI_EMPIRE_ID,
    };

    use super::{SpyMission, COUNCIL_FIRST_TURN};

    #[test]
    fn hiring_assigning_and_leveling_leader_boosts_colony_yields() {
        let mut engine = GameEngine::new(42).expect("Engine");
        let colony_id = engine.state().colonies[0].id;
        let base_yields = engine.colony_yields(colony_id).expect("Yields");

        let leader_id = LeaderId("gov_elena_vance".to_string());
        engine
            .execute(GameCommand::HireLeader {
                leader_id: leader_id.clone(),
            })
            .expect("Hire leader");
        engine
            .execute(GameCommand::AssignLeader {
                leader_id: leader_id.clone(),
                assignment: LeaderAssignment::Colony(colony_id),
            })
            .expect("Assign leader");

        let boosted = engine.colony_yields(colony_id).expect("Boosted yields");
        assert!(
            boosted.production > base_yields.production,
            "Kolonie-Verwalter muss Produktion erhöhen"
        );

        // Nach 4 Runden erreicht der Anführer 60 XP >= 50 -> Level 2!
        for _ in 0..4 {
            while let Some(ev) = engine.state().pending_events.first().cloned() {
                engine
                    .execute(GameCommand::ResolveEvent {
                        active_id: ev.id,
                        choice_index: 0,
                    })
                    .expect("Event");
            }
            engine.execute(GameCommand::EndTurn).expect("Turn");
        }
        let hired = engine
            .state()
            .hired_leaders
            .iter()
            .find(|l| l.id == leader_id)
            .expect("Hired");
        assert_eq!(hired.level, 2);

        engine
            .execute(GameCommand::DismissLeader { leader_id })
            .expect("Dismiss");
        assert!(engine.state().hired_leaders.is_empty());
    }

    #[test]
    fn espionage_recruits_assigns_and_steals_tech_deterministically() {
        let mut engine = GameEngine::new(42).expect("Engine");
        // KI eine Tech geben, die der Spieler nicht hat, und Spieler Credits geben
        let mut state = engine.state().clone();
        state.empire.credits = 500;
        let stolen_tech = TechId("reinforced_hulls".to_string());
        if let Some(ai) = state.empire_by_id_mut(AI_EMPIRE_ID) {
            ai.research.unlocked_techs.insert(stolen_tech.clone());
        }
        let ron = ron::to_string(&state).expect("Ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("Load");

        for _ in 0..4 {
            engine.execute(GameCommand::RecruitSpy).expect("Recruit");
            engine
                .execute(GameCommand::AssignSpy {
                    target_empire: AI_EMPIRE_ID,
                    mission: SpyMission::StealTech,
                })
                .expect("Assign");
        }

        let mut stolen = false;
        for _ in 0..15 {
            while let Some(ev) = engine.state().pending_events.first().cloned() {
                engine
                    .execute(GameCommand::ResolveEvent {
                        active_id: ev.id,
                        choice_index: 0,
                    })
                    .expect("Event");
            }
            let evs = engine.execute(GameCommand::EndTurn).expect("Turn");
            if evs.iter().any(|e| {
                matches!(
                    e,
                    GameEvent::SpyMissionResult {
                        mission: SpyMission::StealTech,
                        success: true,
                        ..
                    }
                )
            }) {
                stolen = true;
                break;
            }
        }
        assert!(stolen, "Spione müssen innerhalb von 15 Runden die KI-Tech stehlen");
        assert!(engine.state().empire.research.is_unlocked(&stolen_tech));
    }

    #[test]
    fn galactic_council_convenes_and_awards_diplomatic_victory_on_supermajority() {
        let mut engine = GameEngine::new(42).expect("Engine");
        let mut state = engine.state().clone();
        state.turn = COUNCIL_FIRST_TURN - 1;
        // Spieler-Heimatkolonie sehr bevölkerungsreich machen (>= 3/4 aller Stimmen)
        state.colonies[0].population = 30;
        state.colonies[0].max_population = 30;
        state.colonies[0].farmers = 30;
        state.colonies[0].workers = 0;
        state.colonies[0].scientists = 0;

        let ron = ron::to_string(&state).expect("Ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("Load");

        let evs = engine.execute(GameCommand::EndTurn).expect("Turn 25");
        assert!(evs
            .iter()
            .any(|e| matches!(e, GameEvent::CouncilConvened { .. })));
        assert!(engine.state().active_council.is_some());

        // EndTurn ist gesperrt bis abgestimmt wurde
        assert!(engine.execute(GameCommand::EndTurn).is_err());

        let player_id = engine.state().empire.id;
        let vote_evs = engine
            .execute(GameCommand::VoteCouncil {
                candidate: Some(player_id),
            })
            .expect("Vote");
        assert!(vote_evs.iter().any(|e| matches!(
            e,
            GameEvent::GameEnded { result }
                if result.winner == player_id && result.kind == VictoryKind::Diplomatic
        )));
    }
}
