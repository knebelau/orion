use rand::{rngs::StdRng, Rng, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::{
    colony::ColonyId,
    command::{GameError, GameEvent},
    data::{GameDatabase, TechId},
    galaxy::{Biome, MineralRichness, PlanetId, SystemId},
    state::GameState,
};

const fn default_true() -> bool {
    true
}

/// Typisierte Event-ID aus `assets/data/events.ron`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EventId(pub String);

impl EventId {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Laufzeit-ID einer aktuell offenen Event-Instanz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ActiveEventId(pub u32);

/// Zeitpunkt, zu dem ein Event im Spielablauf geprüft wird.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventTrigger {
    /// Zu Beginn einer neuen Runde (am Ende von `EndTurn`).
    OnTurnStart,
    /// Wenn ein bisher unerforschtes Sternensystem erstmals aufgedeckt wird.
    OnSystemExplored,
    /// Wenn eine neue Kolonie gegründet wird.
    OnColonyFounded,
    /// Wenn eine Technologie abgeschlossen wird.
    OnTechResearched,
    /// Wird ausschließlich explizit über `EventEffect::TriggerFollowUp` ausgelöst.
    FollowUpOnly,
}

/// Bedingung für das Auslösen eines Events oder die Verfügbarkeit einer Auswahloption.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EventCondition {
    MinTurn(u32),
    HasTech(TechId),
    MinCredits(i32),
    FlagSet(String),
    FlagNotSet(String),
    PlanetBiome(Biome),
    Chance(f32),
}

/// Auswirkung einer gewählten Event-Option auf den Spielzustand.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventEffect {
    AddCredits(i32),
    AddResearch(i32),
    SetFlag(String),
    ImproveMinerals,
    AddColonyPopulation(i32),
    TriggerFollowUp(EventId),
}

/// Einzelne Entscheidungsoption innerhalb eines Events.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventChoice {
    pub label: String,
    #[serde(default)]
    pub hint: String,
    #[serde(default)]
    pub conditions: Vec<EventCondition>,
    pub effects: Vec<EventEffect>,
}

/// Statische Definition eines Events aus `assets/data/events.ron`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventDef {
    pub id: EventId,
    pub title: String,
    pub description: String,
    pub trigger: EventTrigger,
    #[serde(default)]
    pub conditions: Vec<EventCondition>,
    #[serde(default)]
    pub repeatable: bool,
    #[serde(default = "default_true")]
    pub mandatory: bool,
    pub choices: Vec<EventChoice>,
}

/// Kontextinformationen zum Auslöser eines Events (System, Planet, Kolonie).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EventContext {
    pub system_id: Option<SystemId>,
    pub planet_id: Option<PlanetId>,
    pub colony_id: Option<ColonyId>,
}

/// Ein ausgelöstes, auf Spielerentscheidung wartendes Event im `GameState`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveEvent {
    pub id: ActiveEventId,
    pub event_id: EventId,
    pub context_system: Option<SystemId>,
    pub context_planet: Option<PlanetId>,
    pub context_colony: Option<ColonyId>,
    pub mandatory: bool,
}

impl ActiveEvent {
    #[must_use]
    pub fn context(&self) -> EventContext {
        EventContext {
            system_id: self.context_system,
            planet_id: self.context_planet,
            colony_id: self.context_colony,
        }
    }
}

/// Prüft deterministische Bedingungen (ohne Zufallswurf – geeignet für UI-Optionen).
#[must_use]
pub fn check_deterministic_conditions(
    conditions: &[EventCondition],
    state: &GameState,
    ctx: &EventContext,
) -> bool {
    conditions.iter().all(|cond| match cond {
        EventCondition::MinTurn(min_turn) => state.turn >= *min_turn,
        EventCondition::HasTech(tech_id) => state.empire.research.is_unlocked(tech_id),
        EventCondition::MinCredits(min_credits) => state.empire.credits >= *min_credits,
        EventCondition::FlagSet(flag) => state.event_flags.contains(flag),
        EventCondition::FlagNotSet(flag) => !state.event_flags.contains(flag),
        EventCondition::PlanetBiome(biome) => {
            if let Some(planet_id) = ctx.planet_id {
                state
                    .galaxy
                    .planet(planet_id)
                    .is_some_and(|p| p.biome == *biome)
            } else if let Some(system_id) = ctx.system_id {
                state
                    .galaxy
                    .system(system_id)
                    .is_some_and(|s| s.planets.iter().any(|p| p.biome == *biome))
            } else {
                false
            }
        }
        EventCondition::Chance(_) => true,
    })
}

/// Prüft alle Bedingungen inkl. deterministischer Zufallswahrscheinlichkeiten (`Chance`).
pub fn evaluate_conditions(
    conditions: &[EventCondition],
    state: &GameState,
    ctx: &EventContext,
    rng: &mut StdRng,
) -> bool {
    if !check_deterministic_conditions(conditions, state, ctx) {
        return false;
    }
    for cond in conditions {
        if let EventCondition::Chance(prob) = cond {
            let clamped = prob.clamp(0.0, 1.0);
            let roll: f32 = rng.gen();
            if roll >= clamped {
                return false;
            }
        }
    }
    true
}

/// Erzeugt einen deterministischen `StdRng` aus dem Spiel-Seed und dem fortschreitenden RNG-Zähler.
fn next_deterministic_rng(state: &mut GameState) -> StdRng {
    state.rng_counter = state.rng_counter.wrapping_add(1);
    let mixed_seed = state
        .seed
        .wrapping_add(state.rng_counter.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    StdRng::seed_from_u64(mixed_seed)
}

/// Basis-Wahrscheinlichkeit (25 %), dass das Erkunden eines neuen Systems überhaupt ein Zufalls-Event auslöst.
pub const EXPLORATION_EVENT_BASE_CHANCE: f32 = 0.25;

/// Prüft alle Events für einen Trigger und reiht maximal ein passendes Event in `pending_events` ein.
pub fn trigger_events(
    trigger: EventTrigger,
    ctx: EventContext,
    state: &mut GameState,
    db: &GameDatabase,
) -> Vec<GameEvent> {
    let mut rng = next_deterministic_rng(state);

    // Bei System-Erkundung zuerst global würfeln (25 %), damit nicht fast jedes System ein Event auslöst,
    // und anschließend zufällig eines der passenden Events wählen.
    if trigger == EventTrigger::OnSystemExplored {
        if rng.gen::<f32>() >= EXPLORATION_EVENT_BASE_CHANCE {
            return Vec::new();
        }
        let eligible: Vec<&EventDef> = db
            .events
            .iter()
            .filter(|def| {
                def.trigger == trigger
                    && (def.repeatable || !state.triggered_events.contains(&def.id))
                    && !state
                        .pending_events
                        .iter()
                        .any(|pending| pending.event_id == def.id)
                    && check_deterministic_conditions(&def.conditions, state, &ctx)
            })
            .collect();
        if eligible.is_empty() {
            return Vec::new();
        }
        let chosen = eligible[rng.gen_range(0..eligible.len())];
        let active_id = enqueue_active_event(state, chosen, ctx);
        return vec![GameEvent::EventTriggered {
            active_id,
            event_id: chosen.id.clone(),
        }];
    }

    for def in &db.events {
        if def.trigger != trigger {
            continue;
        }
        if !def.repeatable && state.triggered_events.contains(&def.id) {
            continue;
        }
        if state
            .pending_events
            .iter()
            .any(|pending| pending.event_id == def.id)
        {
            continue;
        }
        if evaluate_conditions(&def.conditions, state, &ctx, &mut rng) {
            let active_id = enqueue_active_event(state, def, ctx);
            return vec![GameEvent::EventTriggered {
                active_id,
                event_id: def.id.clone(),
            }];
        }
    }

    Vec::new()
}

fn enqueue_active_event(
    state: &mut GameState,
    def: &EventDef,
    ctx: EventContext,
) -> ActiveEventId {
    let active_id = ActiveEventId(state.next_active_event_id);
    state.next_active_event_id += 1;
    state.triggered_events.insert(def.id.clone());
    state.pending_events.push(ActiveEvent {
        id: active_id,
        event_id: def.id.clone(),
        context_system: ctx.system_id,
        context_planet: ctx.planet_id,
        context_colony: ctx.colony_id,
        mandatory: def.mandatory,
    });
    active_id
}

/// Löst ein offenes Event durch Auswahl einer Option auf und wendet deren Effekte an.
pub fn resolve_event(
    active_id: ActiveEventId,
    choice_index: usize,
    state: &mut GameState,
    db: &GameDatabase,
) -> Result<Vec<GameEvent>, GameError> {
    let Some(pos) = state.pending_events.iter().position(|e| e.id == active_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Aktives Event {:?} existiert nicht.",
            active_id
        )));
    };

    let active = state.pending_events[pos].clone();
    let Some(def) = db.event(&active.event_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Event-Definition '{}' nicht gefunden.",
            active.event_id.as_str()
        )));
    };

    let Some(choice) = def.choices.get(choice_index) else {
        return Err(GameError::InvalidCommand(format!(
            "Ungültige Auswahl {choice_index} für Event '{}'.",
            def.title
        )));
    };

    let ctx = active.context();
    if !check_deterministic_conditions(&choice.conditions, state, &ctx) {
        return Err(GameError::InvalidCommand(format!(
            "Voraussetzungen für Option '{}' sind nicht erfüllt.",
            choice.label
        )));
    }

    state.pending_events.remove(pos);

    let mut emitted = vec![GameEvent::EventResolved {
        active_id,
        event_id: active.event_id.clone(),
        choice_index,
    }];

    for effect in &choice.effects {
        match effect {
            EventEffect::AddCredits(delta) => {
                state.empire.credits += *delta;
            }
            EventEffect::AddResearch(delta) => {
                state.empire.research_points += *delta;
                let is_creative = state.empire.modifiers.creative;
                if let Some(tech_id) = state.empire.research.advance(*delta, db, is_creative) {
                    emitted.push(GameEvent::TechResearched { tech_id });
                }
            }
            EventEffect::SetFlag(flag) => {
                state.event_flags.insert(flag.clone());
            }
            EventEffect::ImproveMinerals => {
                improve_context_planet_minerals(state, ctx);
            }
            EventEffect::AddColonyPopulation(delta) => {
                if let Some((colony_id, new_population)) = apply_population_delta(state, ctx, *delta)
                {
                    emitted.push(GameEvent::ColonyPopulationChanged {
                        colony_id,
                        new_population,
                    });
                }
            }
            EventEffect::TriggerFollowUp(follow_up_id) => {
                if let Some(follow_up_def) = db.event(follow_up_id) {
                    let follow_up_active_id = enqueue_active_event(state, follow_up_def, ctx);
                    emitted.push(GameEvent::EventTriggered {
                        active_id: follow_up_active_id,
                        event_id: follow_up_def.id.clone(),
                    });
                }
            }
        }
    }

    Ok(emitted)
}

fn improve_context_planet_minerals(state: &mut GameState, ctx: EventContext) {
    let target_planet_id = ctx.planet_id.or_else(|| {
        ctx.system_id.and_then(|sys_id| {
            state
                .galaxy
                .system(sys_id)
                .and_then(|sys| sys.planets.first().map(|p| p.id))
        })
    });

    let Some(planet_id) = target_planet_id else {
        return;
    };

    for system in &mut state.galaxy.systems {
        if let Some(planet) = system.planets.iter_mut().find(|p| p.id == planet_id) {
            planet.minerals = next_mineral_tier(planet.minerals);
            return;
        }
    }
}

const fn next_mineral_tier(current: MineralRichness) -> MineralRichness {
    match current {
        MineralRichness::UltraPoor => MineralRichness::Poor,
        MineralRichness::Poor => MineralRichness::Abundant,
        MineralRichness::Abundant => MineralRichness::Rich,
        MineralRichness::Rich | MineralRichness::UltraRich => MineralRichness::UltraRich,
    }
}

fn apply_population_delta(
    state: &mut GameState,
    ctx: EventContext,
    delta: i32,
) -> Option<(ColonyId, u32)> {
    if delta == 0 {
        return None;
    }

    let colony = if let Some(cid) = ctx.colony_id {
        state.colonies.iter_mut().find(|c| c.id == cid)
    } else {
        state
            .colonies
            .iter_mut()
            .find(|c| c.owner == state.empire.id)
    }?;

    let old_pop = colony.population;
    if delta > 0 {
        let added = (delta as u32).min(colony.max_population.saturating_sub(colony.population));
        if added == 0 {
            return None;
        }
        colony.population += added;
        colony.workers += added;
    } else {
        let mut to_remove = delta.unsigned_abs().min(colony.population.saturating_sub(1));
        if to_remove == 0 {
            return None;
        }
        colony.population -= to_remove;
        while to_remove > 0 {
            if colony.scientists > 0 {
                colony.scientists -= 1;
            } else if colony.workers > 0 {
                colony.workers -= 1;
            } else if colony.farmers > 0 {
                colony.farmers -= 1;
            }
            to_remove -= 1;
        }
    }

    if colony.population != old_pop {
        Some((colony.id, colony.population))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        DataError, EventId, FleetId, GameCommand, GameDatabase, GameEngine, GameError, GameEvent,
        SystemId, TechId,
    };

    fn test_engine(seed: u64) -> GameEngine {
        GameEngine::new(seed).expect("Eingebettete Spieldaten müssen valide sein")
    }

    #[test]
    fn embedded_events_load_and_validate() {
        let db = GameDatabase::load_embedded().expect("Eingebettete Daten müssen valide sein");
        assert!(db.events.len() >= 5, "Mindestens 5 Events erwartet");
        assert!(db.event(&EventId("derelict_probe".to_string())).is_some());
        assert!(db.event(&EventId("ruins_vault".to_string())).is_some());
    }

    #[test]
    fn database_rejects_broken_event_follow_up_and_empty_choices() {
        let bad_follow_up = r#"[(
            id: "broken_evt",
            title: "Kaputt",
            description: "Fehlendes Follow-Up",
            trigger: OnTurnStart,
            choices: [
                (
                    label: "Weiter",
                    effects: [TriggerFollowUp("does_not_exist")],
                ),
            ],
        )]"#;

        let err = GameDatabase::from_ron_sources_with_events("[]", "[]", "[]", "[]", bad_follow_up);
        assert!(matches!(err, Err(DataError::UnknownEventReference { .. })));

        let empty_choices = r#"[(
            id: "empty_evt",
            title: "Leer",
            description: "Keine Auswahl",
            trigger: OnTurnStart,
            choices: [],
        )]"#;

        let err_empty =
            GameDatabase::from_ron_sources_with_events("[]", "[]", "[]", "[]", empty_choices);
        assert!(matches!(err_empty, Err(DataError::EmptyEventChoices { .. })));
    }

    #[test]
    fn tech_researched_triggers_mandatory_event_blocking_end_turn_until_resolved() {
        let mut engine = test_engine(42);
        let colony_id = engine.state().colonies[0].id;
        let pop = engine.state().colonies[0].population;

        engine
            .execute(GameCommand::SetColonyFocus {
                colony_id,
                farmers: pop / 2,
                workers: 0,
                scientists: pop - (pop / 2),
            })
            .expect("Fokus setzen");

        engine
            .execute(GameCommand::SelectResearch {
                tech_id: TechId("orbital_construction".to_string()),
            })
            .expect("Orbitalbau wählen");

        let mut triggered_active_id = None;
        for _ in 0..20 {
            let events = engine.execute(GameCommand::EndTurn).expect("EndTurn");
            for ev in &events {
                if let GameEvent::EventTriggered {
                    active_id,
                    event_id,
                } = ev
                {
                    if event_id.as_str() == "orbital_breakthrough" {
                        triggered_active_id = Some(*active_id);
                    }
                }
            }
            if triggered_active_id.is_some() {
                break;
            }
        }

        let active_id = triggered_active_id
            .expect("orbital_breakthrough muss nach Abschluss von orbital_construction triggern");
        assert!(engine.has_blocking_events());

        // Pflicht-Event blockiert EndTurn.
        let blocked = engine.execute(GameCommand::EndTurn);
        assert!(matches!(blocked, Err(GameError::InvalidCommand(_))));

        // Option 0: +50 Credits.
        let credits_before = engine.state().empire.credits;
        let resolve_events = engine
            .execute(GameCommand::ResolveEvent {
                active_id,
                choice_index: 0,
            })
            .expect("Event muss auflösbar sein");

        assert!(resolve_events.contains(&GameEvent::EventResolved {
            active_id,
            event_id: EventId("orbital_breakthrough".to_string()),
            choice_index: 0,
        }));
        assert_eq!(engine.state().empire.credits, credits_before + 50);
        assert!(!engine.has_blocking_events());

        // Jetzt ist EndTurn wieder erlaubt.
        engine
            .execute(GameCommand::EndTurn)
            .expect("EndTurn nach Event-Auflösung");
    }

    #[test]
    fn exploration_event_is_deterministic_and_supports_follow_up_chain() {
        // Determinismus prüfen: Zwei Engines mit gleichem Seed erhalten exakt identische Events.
        let mut engine_a = test_engine(100);
        let mut engine_b = test_engine(100);

        let target = SystemId(1);
        engine_a
            .execute(GameCommand::MoveFleet {
                fleet_id: FleetId(1),
                target_system: target,
            })
            .expect("Move A");
        engine_b
            .execute(GameCommand::MoveFleet {
                fleet_id: FleetId(1),
                target_system: target,
            })
            .expect("Move B");

        for _ in 0..30 {
            let ev_a = engine_a.execute(GameCommand::EndTurn).expect("Turn A");
            let ev_b = engine_b.execute(GameCommand::EndTurn).expect("Turn B");
            assert_eq!(ev_a, ev_b);
            if engine_a.state().is_explored(target) {
                break;
            }
        }
        assert_eq!(engine_a.state(), engine_b.state());

        // Follow-Up-Kette mit deterministischem Custom-DB-Event prüfen.
        let custom_events = r#"[
            (
                id: "step_one",
                title: "Schritt 1",
                description: "Start einer Kette",
                trigger: OnTurnStart,
                conditions: [MinTurn(2)],
                repeatable: false,
                mandatory: true,
                choices: [
                    (
                        label: "Weitergehen",
                        hint: "-10 Credits, Follow-Up",
                        conditions: [MinCredits(10)],
                        effects: [
                            AddCredits(-10),
                            SetFlag("chain_started"),
                            TriggerFollowUp("step_two"),
                        ],
                    ),
                ],
            ),
            (
                id: "step_two",
                title: "Schritt 2",
                description: "Folge-Event",
                trigger: FollowUpOnly,
                conditions: [],
                repeatable: false,
                mandatory: true,
                choices: [
                    (
                        label: "Belohnung nehmen",
                        hint: "+40 Credits",
                        conditions: [FlagSet("chain_started")],
                        effects: [AddCredits(40)],
                    ),
                ],
            ),
        ]"#;

        let db = GameDatabase::from_ron_sources_with_events("[]", "[]", "[]", "[]", custom_events)
            .expect("Custom DB valide");
        let mut custom_engine = GameEngine::with_database(7, db);

        let turn_events = custom_engine.execute(GameCommand::EndTurn).expect("EndTurn");
        let step_one_id = turn_events
            .iter()
            .find_map(|e| match e {
                GameEvent::EventTriggered {
                    active_id,
                    event_id,
                } if event_id.as_str() == "step_one" => Some(*active_id),
                _ => None,
            })
            .expect("step_one muss an Runde 2 triggern");

        let credits_before = custom_engine.state().empire.credits;
        let res1 = custom_engine
            .execute(GameCommand::ResolveEvent {
                active_id: step_one_id,
                choice_index: 0,
            })
            .expect("step_one auflösen");

        assert!(custom_engine.state().event_flags.contains("chain_started"));
        let step_two_id = res1
            .iter()
            .find_map(|e| match e {
                GameEvent::EventTriggered {
                    active_id,
                    event_id,
                } if event_id.as_str() == "step_two" => Some(*active_id),
                _ => None,
            })
            .expect("step_two muss als Follow-Up ausgelöst werden");

        custom_engine
            .execute(GameCommand::ResolveEvent {
                active_id: step_two_id,
                choice_index: 0,
            })
            .expect("step_two auflösen");

        assert_eq!(custom_engine.state().empire.credits, credits_before - 10 + 40);
        assert!(custom_engine.state().pending_events.is_empty());
    }

    #[test]
    fn m58_exploration_story_chains_exist_and_validate() {
        use super::EventTrigger;
        let db = GameDatabase::load_embedded().expect("embedded database");
        assert!(
            db.events.len() >= 19,
            "M58 should provide at least 19 total events, found {}",
            db.events.len()
        );
        let expected_chains = [
            ("drifting_generation_ship", "ark_awakening"),
            ("singing_crystal_moon", "crystal_choir_vault"),
            ("ancient_ai_vault", "vault_ai_bargain"),
            ("lost_research_station", "station_core_breakthrough"),
        ];
        for (start_id, follow_up_id) in expected_chains {
            let start = db
                .event(&EventId(start_id.to_string()))
                .unwrap_or_else(|| panic!("Missing start event {start_id}"));
            assert_eq!(start.trigger, EventTrigger::OnSystemExplored);
            let follow = db
                .event(&EventId(follow_up_id.to_string()))
                .unwrap_or_else(|| panic!("Missing follow-up event {follow_up_id}"));
            assert_eq!(follow.trigger, EventTrigger::FollowUpOnly);
        }
    }

    #[test]
    fn exploration_events_trigger_only_occasionally_not_on_every_system() {
        let engine = test_engine(42);
        let db = engine.db().clone();
        let mut state = engine.state().clone();
        let mut triggered = 0_usize;
        let samples = 40_usize;

        for i in 0..samples {
            // Zurücksetzen, damit immer genug Kandidaten verfügbar sind und wir die reine Auslöserate testen
            state.triggered_events.clear();
            state.pending_events.clear();
            let evs = super::trigger_events(
                super::EventTrigger::OnSystemExplored,
                super::EventContext {
                    system_id: Some(SystemId(i as u32)),
                    ..super::EventContext::default()
                },
                &mut state,
                &db,
            );
            if !evs.is_empty() {
                triggered += 1;
            }
        }

        assert!(
            triggered > 0 && triggered < samples / 2,
            "Erwartet gelegentliche Erkundungs-Events (~25 %), aber {triggered}/{samples} ausgelöst"
        );
    }
}
