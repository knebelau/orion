use serde::{Deserialize, Serialize};

use crate::{
    colony::EmpireId,
    command::{GameError, GameEvent},
    data::{GameDatabase, TechId},
    galaxy::SystemId,
    state::GameState,
};

/// Typisierte Megastruktur-ID aus `assets/data/megastructures.json`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MegastructureId(pub String);

impl MegastructureId {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Definition einer einzelnen Baustufe einer Megastruktur.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MegastructureStageDef {
    pub stage: u8,
    pub name: String,
    pub cost_credits: i32,
    pub build_turns: u32,
    pub credits_per_turn: i32,
    pub research_per_turn: i32,
}

/// Statische Definition einer mehrstufigen Megastruktur (z. B. Dyson-Sphäre).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MegastructureDef {
    pub id: MegastructureId,
    pub name: String,
    pub description: String,
    pub required_tech: Option<TechId>,
    pub stages: Vec<MegastructureStageDef>,
}

/// Laufende oder fertiggestellte Megastruktur an einem Sternensystem.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MegastructureInstance {
    pub structure_id: MegastructureId,
    pub owner: EmpireId,
    /// Zuletzt abgeschlossene Baustufe (0 = Fundament im Bau, 1..=4 = abgeschlossene Stufen).
    pub completed_stage: u8,
    /// Läuft aktuell der Bau/Ausbau zur nächsten Stufe?
    pub upgrading: bool,
    pub turns_remaining: u32,
}

impl MegastructureInstance {
    /// Liefert die aktuellen Pro-Runde-Boni `(credits, research)` der zuletzt abgeschlossenen Stufe.
    #[must_use]
    pub fn current_yields(&self, db: &GameDatabase) -> (i32, i32) {
        if self.completed_stage == 0 {
            return (0, 0);
        }
        let Some(def) = db.megastructure(&self.structure_id) else {
            return (0, 0);
        };
        def.stages
            .iter()
            .find(|s| s.stage == self.completed_stage)
            .map_or((0, 0), |s| (s.credits_per_turn, s.research_per_turn))
    }
}

/// Startet Stufe 1 einer Megastruktur in einem eigenen Sternensystem.
pub fn start_megastructure(
    state: &mut GameState,
    db: &GameDatabase,
    system_id: SystemId,
    structure_id: MegastructureId,
) -> Result<Vec<GameEvent>, GameError> {
    let player_id = state.empire.id;
    let Some(def) = db.megastructure(&structure_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Unbekannte Megastruktur '{}'.",
            structure_id.as_str()
        )));
    };
    let Some(stage1) = def.stages.first() else {
        return Err(GameError::InvalidCommand(
            "Megastruktur besitzt keine Baustufen.".to_string(),
        ));
    };

    if let Some(req_tech) = &def.required_tech {
        if !state.empire.research.is_unlocked(req_tech) {
            return Err(GameError::InvalidCommand(format!(
                "Megastruktur '{}' benötigt Technologie '{}'.",
                def.name,
                req_tech.as_str()
            )));
        }
    }

    if !state.system_has_colony(system_id) {
        return Err(GameError::InvalidCommand(
            "Megastrukturen können nur in Systemen mit eigener Kolonie gebaut werden.".to_string(),
        ));
    }

    if state.megastructures.contains_key(&system_id) {
        return Err(GameError::InvalidCommand(
            "In diesem Sternensystem existiert bereits eine Megastruktur.".to_string(),
        ));
    }

    if state.empire.credits < stage1.cost_credits {
        return Err(GameError::InvalidCommand(format!(
            "Nicht genügend Credits für '{}' ({} benötigt, {} vorhanden).",
            stage1.name, stage1.cost_credits, state.empire.credits
        )));
    }

    state.empire.credits -= stage1.cost_credits;
    state.megastructures.insert(
        system_id,
        MegastructureInstance {
            structure_id: structure_id.clone(),
            owner: player_id,
            completed_stage: 0,
            upgrading: true,
            turns_remaining: stage1.build_turns.max(1),
        },
    );

    Ok(vec![GameEvent::MegastructureStarted {
        system_id,
        structure_id,
    }])
}

/// Startet die nächste Ausbaustufe einer bestehenden Megastruktur.
pub fn upgrade_megastructure(
    state: &mut GameState,
    db: &GameDatabase,
    system_id: SystemId,
) -> Result<Vec<GameEvent>, GameError> {
    let player_id = state.empire.id;
    let Some(inst) = state.megastructures.get(&system_id).cloned() else {
        return Err(GameError::InvalidCommand(
            "Keine Megastruktur in diesem System vorhanden.".to_string(),
        ));
    };
    if inst.owner != player_id {
        return Err(GameError::InvalidCommand(
            "Nur eigene Megastrukturen können ausgebaut werden.".to_string(),
        ));
    }
    if inst.upgrading {
        return Err(GameError::InvalidCommand(
            "Ausbau dieser Megastruktur läuft bereits.".to_string(),
        ));
    }
    let Some(def) = db.megastructure(&inst.structure_id) else {
        return Err(GameError::InvalidCommand(
            "Definition der Megastruktur nicht gefunden.".to_string(),
        ));
    };
    let next_stage_num = inst.completed_stage + 1;
    let Some(next_stage) = def.stages.iter().find(|s| s.stage == next_stage_num) else {
        return Err(GameError::InvalidCommand(
            "Megastruktur ist bereits vollständig ausgebaut.".to_string(),
        ));
    };

    if state.empire.credits < next_stage.cost_credits {
        return Err(GameError::InvalidCommand(format!(
            "Nicht genügend Credits für Stufe {} ({} benötigt, {} vorhanden).",
            next_stage_num, next_stage.cost_credits, state.empire.credits
        )));
    }

    state.empire.credits -= next_stage.cost_credits;
    if let Some(m) = state.megastructures.get_mut(&system_id) {
        m.upgrading = true;
        m.turns_remaining = next_stage.build_turns.max(1);
    }

    Ok(vec![GameEvent::MegastructureUpgradeStarted {
        system_id,
        target_stage: next_stage_num,
    }])
}

/// Schreibt alle Megastrukturen am Rundenende fort und liefert `(credits_bonus, research_bonus, events)`.
pub fn advance_megastructures_turn(
    state: &mut GameState,
    db: &GameDatabase,
) -> (i32, i32, Vec<GameEvent>) {
    let player_id = state.empire.id;
    let mut credits_bonus = 0_i32;
    let mut research_bonus = 0_i32;
    let mut events = Vec::new();

    for (&system_id, inst) in &mut state.megastructures {
        if inst.upgrading {
            if inst.turns_remaining <= 1 {
                inst.turns_remaining = 0;
                inst.upgrading = false;
                inst.completed_stage += 1;
                events.push(GameEvent::MegastructureStageCompleted {
                    system_id,
                    structure_id: inst.structure_id.clone(),
                    stage: inst.completed_stage,
                });
            } else {
                inst.turns_remaining -= 1;
            }
        }
        if inst.owner == player_id {
            let (cr, rp) = inst.current_yields(db);
            credits_bonus += cr;
            research_bonus += rp;
        }
    }

    (credits_bonus, research_bonus, events)
}

#[cfg(test)]
mod tests {
    use crate::{GameCommand, GameEngine, GameEvent, TechId};

    use super::MegastructureId;

    #[test]
    fn dyson_sphere_builds_upgrades_and_grants_global_income_bonuses() {
        let mut engine = GameEngine::new(42).expect("Engine");
        let home_sys = engine.state().colonies[0].system_id;
        let dyson_id = MegastructureId("dyson_sphere".to_string());

        // Ohne fusion_power gesperrt
        assert!(engine
            .execute(GameCommand::StartMegastructure {
                system_id: home_sys,
                structure_id: dyson_id.clone(),
            })
            .is_err());

        // fusion_power + Credits geben
        let mut state = engine.state().clone();
        state
            .empire
            .research
            .unlock_external(TechId("fusion_power".to_string()));
        state.empire.credits = 1500;
        let ron = ron::to_string(&state).expect("Ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("Load");

        let base_income = engine.empire_income();

        // Stufe 1 starten (3 Runden)
        engine
            .execute(GameCommand::StartMegastructure {
                system_id: home_sys,
                structure_id: dyson_id,
            })
            .expect("Start Dyson");

        for _ in 0..3 {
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
        assert_eq!(
            engine
                .state()
                .megastructures
                .get(&home_sys)
                .expect("Inst")
                .completed_stage,
            1
        );

        // Stufe 2 (Strukturrahmen) ausbauen (4 Runden -> +25 Cr, +5 RP)
        engine
            .execute(GameCommand::UpgradeMegastructure {
                system_id: home_sys,
            })
            .expect("Upgrade Stage 2");

        let mut completed_s2 = false;
        for _ in 0..4 {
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
                    GameEvent::MegastructureStageCompleted { stage: 2, .. }
                )
            }) {
                completed_s2 = true;
            }
        }
        assert!(completed_s2);
        let boosted = engine.empire_income();
        assert!(
            boosted.credits_per_turn >= base_income.credits_per_turn + 20,
            "Dyson-Sphäre Stufe 2 muss globales Credits-Einkommen deutlich steigern"
        );
    }
}
