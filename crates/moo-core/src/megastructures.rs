use serde::{Deserialize, Serialize};

use crate::{
    colony::EmpireId,
    command::{GameError, GameEvent},
    data::{GameDatabase, TechId},
    galaxy::SystemId,
    state::GameState,
};

/// ID des Orbital-Habitats (auch ohne Kolonie über unbewohnbaren Systemen baubar, M75).
pub const ORBITAL_HABITAT_ID: &str = "orbital_habitat";
/// ID des Sprungtor-Netzwerks (+250 Treibstoff-Reichweite ab Stufe 1, M75).
pub const JUMP_GATE_ID: &str = "jump_gate_network";
/// ID des Ringwelt-Sektors (+6 max. Bevölkerung im System ab Stufe 3, M75).
pub const RINGWORLD_ID: &str = "ringworld_sector";
/// ID des Materie-Dekompressors (nur an Schwarzen Löchern baubar, M109).
pub const MATTER_DECOMPRESSOR_ID: &str = "matter_decompressor";
/// Reichweiten-Bonus je fertiggestelltem Sprungtor-Netzwerk (M75).
pub const JUMP_GATE_RANGE_BONUS: f32 = 250.0;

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

    let is_habitat = structure_id.as_str() == ORBITAL_HABITAT_ID;
    let is_decompressor = structure_id.as_str() == MATTER_DECOMPRESSOR_ID;
    if is_decompressor
        && state
            .galaxy
            .system(system_id)
            .is_none_or(|s| s.hazard != Some(crate::galaxy::SystemHazard::BlackHole))
    {
        return Err(GameError::InvalidCommand(
            "Der Materie-Dekompressor kann nur an einem Schwarzen Loch errichtet werden."
                .to_string(),
        ));
    }
    let has_orbiting_fleet = state.is_explored(system_id)
        && state.fleets.iter().any(|f| {
            f.owner == player_id && f.orbiting_system() == Some(system_id)
        });
    if !state.system_has_colony(system_id) && !((is_habitat || is_decompressor) && has_orbiting_fleet)
    {
        return Err(GameError::InvalidCommand(
            "Megastrukturen können nur in Systemen mit eigener Kolonie (oder Habitat/Dekompressor mit Flotte im Orbit) gebaut werden.".to_string(),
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

    let mut ringworld_completed_systems = Vec::new();
    for (&system_id, inst) in &mut state.megastructures {
        if inst.upgrading {
            if inst.turns_remaining <= 1 {
                inst.turns_remaining = 0;
                inst.upgrading = false;
                inst.completed_stage += 1;
                if inst.owner == player_id
                    && inst.structure_id.as_str() == RINGWORLD_ID
                    && inst.completed_stage == 3
                {
                    ringworld_completed_systems.push(system_id);
                }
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

    for sys_id in ringworld_completed_systems {
        for col in state
            .colonies
            .iter_mut()
            .filter(|c| c.owner == player_id && c.system_id == sys_id)
        {
            col.max_population = col.max_population.saturating_add(6);
        }
    }

    (credits_bonus, research_bonus, events)
}

/// Liefert optionale strategische Ressourcen-Anforderung `(good_id, menge)` für Groß-Megastrukturen (M106).
#[must_use]
pub fn strategic_resource_requirement(id: &MegastructureId) -> Option<(&'static str, u32)> {
    match id.as_str() {
        "dyson_sphere" | "ringworld_sector" => Some(("alloys", 15)),
        "science_nexus" => Some(("electronics", 12)),
        "jump_gate_network" => Some(("antimatter_cells", 6)),
        _ => None,
    }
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
        state.empire.credits = 2500;
        let ron = ron::to_string(&state).expect("Ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("Load");

        let base_income = engine.empire_income();

        // Stufe 1 starten (7 Runden)
        engine
            .execute(GameCommand::StartMegastructure {
                system_id: home_sys,
                structure_id: dyson_id,
            })
            .expect("Start Dyson");

        for _ in 0..7 {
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

        // Stufe 2 (Strukturrahmen) ausbauen (9 Runden -> +25 Cr, +5 RP)
        engine
            .execute(GameCommand::UpgradeMegastructure {
                system_id: home_sys,
            })
            .expect("Upgrade Stage 2");

        let mut completed_s2 = false;
        for _ in 0..9 {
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

    #[test]
    fn extended_megastructures_orbital_habitat_and_jump_gate_work() {
        use crate::{FleetStatus, SystemId, JUMP_GATE_ID, JUMP_GATE_RANGE_BONUS, ORBITAL_HABITAT_ID};

        let mut engine = GameEngine::new(42).expect("Engine");
        assert!(engine.db().megastructures.len() >= 5);

        let home_sys = engine.state().colonies[0].system_id;
        let uncolonized_sys = engine
            .state()
            .galaxy
            .systems
            .iter()
            .find(|s| s.id != home_sys)
            .map(|s| s.id)
            .unwrap_or(SystemId(1));

        // Techs + Credits + Flotte im unbesiedelten System setzen
        let mut st = engine.state().clone();
        st.empire
            .research
            .unlock_external(TechId("orbital_construction".to_string()));
        st.empire
            .research
            .unlock_external(TechId("nuclear_drive".to_string()));
        st.empire.credits = 1500;
        st.explored_systems.insert(uncolonized_sys);
        st.fleets[0].status = FleetStatus::Orbiting(uncolonized_sys);
        let ron = ron::to_string(&st).expect("ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("load");

        // Orbital-Habitat im unbesiedelten System mit Flotte im Orbit bauen (2 Runden)
        engine
            .execute(GameCommand::StartMegastructure {
                system_id: uncolonized_sys,
                structure_id: MegastructureId(ORBITAL_HABITAT_ID.to_string()),
            })
            .expect("start orbital habitat");

        // Sprungtor-Netzwerk im Heimatsystem bauen (2 Runden)
        let range_before = engine.state().empire_fuel_range(engine.state().empire.id);
        engine
            .execute(GameCommand::StartMegastructure {
                system_id: home_sys,
                structure_id: MegastructureId(JUMP_GATE_ID.to_string()),
            })
            .expect("start jump gate");

        // Orbital-Habitat (5 Runden) & Sprungtor-Netzwerk (6 Runden) fertigstellen
        for _ in 0..6 {
            while let Some(ev) = engine.state().pending_events.first().cloned() {
                engine
                    .execute(GameCommand::ResolveEvent {
                        active_id: ev.id,
                        choice_index: 0,
                    })
                    .expect("event");
            }
            engine.execute(GameCommand::EndTurn).expect("turn");
        }

        let range_after = engine.state().empire_fuel_range(engine.state().empire.id);
        assert!(
            (range_after - (range_before + JUMP_GATE_RANGE_BONUS)).abs() < 0.01,
            "Completed Jump Gate must boost empire fuel range by +250"
        );
        assert_eq!(
            engine
                .state()
                .megastructures
                .get(&uncolonized_sys)
                .expect("habitat")
                .completed_stage,
            1
        );
    }

    #[test]
    fn strategic_resource_requirements_map_to_high_end_megastructures() {
        use super::{strategic_resource_requirement, MegastructureId};
        assert!(strategic_resource_requirement(&MegastructureId("dyson_sphere".to_string())).is_some());
        assert!(strategic_resource_requirement(&MegastructureId("science_nexus".to_string())).is_some());
        assert!(strategic_resource_requirement(&MegastructureId("ringworld_sector".to_string())).is_some());
    }

    #[test]
    fn planet_cracker_and_black_hole_decompressor_and_jump_gate_routing_work() {
        use crate::{GameCommand, GameEngine, MegastructureId, SystemHazard, TechId};

        let mut engine = GameEngine::new(42).expect("engine");
        let home_sys = engine.state().colonies[0].system_id;
        let other_sys = engine.state().galaxy.systems[1].id;
        let target_planet = engine
            .state()
            .galaxy
            .system(home_sys)
            .expect("home")
            .planets
            .iter()
            .find(|p| p.id != engine.state().colonies[0].planet_id)
            .expect("uncolonized planet")
            .id;

        let mut st = engine.state().clone();
        st.empire
            .research
            .unlock_external(TechId("megastructure_engineering".to_string()));
        st.empire.credits = 1500;
        st.galaxy.systems[1].hazard = Some(SystemHazard::BlackHole);
        st.explored_systems.insert(other_sys);
        st.fleets[0].status = crate::FleetStatus::Orbiting(home_sys);
        st.fleets[1].status = crate::FleetStatus::Orbiting(other_sys);
        let ron = ron::to_string(&st).expect("ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("load");

        // M108: Planeten-Cracker zerlegt unbewohnten Planeten
        engine
            .execute(GameCommand::CrackPlanet {
                system_id: home_sys,
                planet_id: target_planet,
            })
            .expect("crack planet");
        assert!(engine
            .state()
            .galaxy
            .planet(target_planet)
            .expect("p")
            .cracked);

        // M109: Materie-Dekompressor auf normalem System verboten, auf Schwarzem Loch erlaubt
        assert!(engine
            .execute(GameCommand::StartMegastructure {
                system_id: home_sys,
                structure_id: MegastructureId("matter_decompressor".to_string()),
            })
            .is_err());
        engine
            .execute(GameCommand::StartMegastructure {
                system_id: other_sys,
                structure_id: MegastructureId("matter_decompressor".to_string()),
            })
            .expect("build matter decompressor on black hole");
    }
}
