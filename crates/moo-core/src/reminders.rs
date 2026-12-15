use serde::{Deserialize, Serialize};

use crate::{
    colony::{ColonyId, EmpireId},
    command::GameEvent,
    data::GameDatabase,
    fleet::{FleetId, FleetStatus},
    galaxy::SystemId,
    state::GameState,
};

/// Kategorie eines strukturierten Runden-Log-Ereignisses (M129).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TurnLogCategory {
    Build,
    Research,
    Combat,
    Diplomacy,
    TradePiracy,
    Exploration,
}

/// Anklickbares Ziel eines Runden-Log-Ereignisses (M129).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TurnLogTarget {
    System(SystemId),
    Colony(ColonyId),
    Fleet(FleetId),
    Tech,
    Diplomacy,
}

/// Strukturiertes Ereignis des Rundenwechsels mit Kategorie und Ziel-Referenz (M129).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnLogEvent {
    pub turn: u32,
    pub category: TurnLogCategory,
    pub target: Option<TurnLogTarget>,
    pub event: GameEvent,
}

/// Art einer offenen Pflicht- oder Hinweis-Aktion vor Rundenende (M129).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TurnReminderKind {
    /// Offenes Pflicht-Event, Ratsabstimmung oder laufender Taktikkampf.
    BlockingEvent,
    /// Keine aktive Forschung gewählt, obwohl mindestens eine Tech erforschbar ist.
    NoActiveResearch,
    /// Eigene Kolonie hat eine leere Bauschleife.
    IdleColony {
        colony_id: ColonyId,
        system_id: SystemId,
        colony_name: String,
    },
    /// Eigene Flotte steht im Orbit bereit (ohne Auto-Erkunden).
    IdleFleet {
        fleet_id: FleetId,
        system_id: SystemId,
        fleet_name: String,
    },
}

/// Einzelner priorisierter Hinweis für den intelligenten „Nächste Runde“-Button (M129).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnReminder {
    /// Niedrigere Zahl = höhere Priorität (1 = Pflicht/Blocker, 2 = Forschung, 3 = Kolonie, 4 = Flotte).
    pub priority: u8,
    pub blocking: bool,
    pub kind: TurnReminderKind,
}

/// Reine Prüf-Funktion für offene Pflicht- und Hinweis-Aktionen eines Spielers (M129).
/// Priorität: Ungeklärte Anomalie/Abstimmung -> Keine aktive Forschung -> Kolonie ohne Bauauftrag -> Untätige Flotte.
#[must_use]
pub fn collect_turn_reminders(
    state: &GameState,
    db: &GameDatabase,
    player_id: EmpireId,
) -> Vec<TurnReminder> {
    let mut reminders = Vec::new();

    // 1. Pflicht-Blocker (Anomalie/Event, Galaktischer Rat, Taktikkampf)
    if player_id == state.empire.id {
        let has_blocking = state.pending_events.iter().any(|ev| ev.mandatory)
            || state.active_council.is_some()
            || state.active_tactical_combat.is_some();
        if has_blocking {
            reminders.push(TurnReminder {
                priority: 1,
                blocking: true,
                kind: TurnReminderKind::BlockingEvent,
            });
        }

        // 2. Keine aktive Forschung (nur wenn mindestens eine Tech erforschbar ist)
        if state.empire.research.active_tech.is_none() {
            let any_available = db.techs.iter().any(|t| {
                !state.empire.research.is_unlocked(&t.id)
                    && !state.empire.research.is_skipped(&t.id)
                    && t.prerequisites
                        .iter()
                        .all(|req| state.empire.research.is_unlocked(req))
            });
            if any_available {
                reminders.push(TurnReminder {
                    priority: 2,
                    blocking: false,
                    kind: TurnReminderKind::NoActiveResearch,
                });
            }
        }
    }

    // 3. Eigene Kolonien ohne Bauauftrag (deterministisch nach ColonyId sortiert)
    let mut idle_colonies: Vec<_> = state
        .colonies
        .iter()
        .filter(|c| c.owner == player_id && c.build_queue.is_empty())
        .collect();
    idle_colonies.sort_by_key(|c| c.id);
    for col in idle_colonies {
        let name = state
            .galaxy
            .planet(col.planet_id)
            .map_or_else(|| format!("#{}", col.id.0), |p| p.name.clone());
        reminders.push(TurnReminder {
            priority: 3,
            blocking: false,
            kind: TurnReminderKind::IdleColony {
                colony_id: col.id,
                system_id: col.system_id,
                colony_name: name,
            },
        });
    }

    // 4. Eigene untätige Flotten im Orbit (ohne Auto-Erkunden und ohne Wartestatus)
    let mut idle_fleets: Vec<_> = state
        .fleets
        .iter()
        .filter(|f| {
            f.owner == player_id
                && !state.auto_explore_fleets.contains(&f.id)
                && !state.standby_fleets.contains(&f.id)
                && !f.ships.is_empty()
                && matches!(f.status, FleetStatus::Orbiting(_))
        })
        .collect();
    idle_fleets.sort_by_key(|f| f.id);
    for fleet in idle_fleets {
        if let FleetStatus::Orbiting(system_id) = fleet.status {
            reminders.push(TurnReminder {
                priority: 4,
                blocking: false,
                kind: TurnReminderKind::IdleFleet {
                    fleet_id: fleet.id,
                    system_id,
                    fleet_name: fleet.name.clone(),
                },
            });
        }
    }

    reminders
}

/// Klassifiziert Rundenwechsel-`GameEvent`s in strukturierte `TurnLogEvent`s mit Kategorie & Ziel (M129).
#[must_use]
pub fn classify_turn_events(
    turn: u32,
    events: &[GameEvent],
    state: &GameState,
    player_id: EmpireId,
) -> Vec<TurnLogEvent> {
    let mut out = Vec::new();
    let is_player_colony = |cid: ColonyId| -> bool {
        state
            .colonies
            .iter()
            .any(|c| c.id == cid && c.owner == player_id)
    };
    let is_player_fleet = |fid: FleetId| -> bool {
        state.fleet(fid).is_some_and(|f| f.owner == player_id)
    };

    for ev in events {
        let classified: Option<(TurnLogCategory, Option<TurnLogTarget>)> = match ev {
            GameEvent::BuildingCompleted { colony_id, .. }
            | GameEvent::FreightersBuilt { colony_id, .. }
            | GameEvent::PlanetTerraformed { colony_id, .. }
            | GameEvent::ColonyPopulationChanged { colony_id, .. }
                if is_player_colony(*colony_id) =>
            {
                Some((TurnLogCategory::Build, Some(TurnLogTarget::Colony(*colony_id))))
            }
            GameEvent::ShipBuilt {
                colony_id,
                fleet_id,
                ..
            } if is_player_colony(*colony_id) => {
                let target = if is_player_fleet(*fleet_id) {
                    TurnLogTarget::Fleet(*fleet_id)
                } else {
                    TurnLogTarget::Colony(*colony_id)
                };
                Some((TurnLogCategory::Build, Some(target)))
            }
            GameEvent::MegastructureStageCompleted { system_id, .. } => {
                Some((TurnLogCategory::Build, Some(TurnLogTarget::System(*system_id))))
            }
            GameEvent::TechResearched { .. } | GameEvent::RepeatableTechCompleted { .. } => {
                Some((TurnLogCategory::Research, Some(TurnLogTarget::Tech)))
            }
            GameEvent::CombatResolved { system_id, .. }
            | GameEvent::TacticalCombatStarted { system_id, .. }
            | GameEvent::CrisisStarted { system_id, .. }
            | GameEvent::MidGameCrisisStarted { system_id, .. } => Some((
                TurnLogCategory::Combat,
                Some(TurnLogTarget::System(*system_id)),
            )),
            GameEvent::ColonyBombarded { colony_id, .. }
            | GameEvent::ColonyInvaded { colony_id, .. } => Some((
                TurnLogCategory::Combat,
                Some(TurnLogTarget::Colony(*colony_id)),
            )),
            GameEvent::TreatyChanged { .. }
            | GameEvent::TechTraded { .. }
            | GameEvent::CouncilConvened { .. }
            | GameEvent::CouncilResult { .. }
            | GameEvent::SpyMissionResult { .. } => {
                Some((TurnLogCategory::Diplomacy, Some(TurnLogTarget::Diplomacy)))
            }
            GameEvent::WanderingTraderArrived { .. }
            | GameEvent::TradeRouteRaided { .. }
            | GameEvent::DeliveryContractOffered { .. }
            | GameEvent::DeliveryContractFulfilled { .. } => {
                Some((TurnLogCategory::TradePiracy, None))
            }
            GameEvent::SystemExplored { system_id, .. }
            | GameEvent::ExcavationChapterCompleted { system_id, .. }
            | GameEvent::RelicDiscovered { system_id, .. }
            | GameEvent::DebrisSalvaged { system_id, .. } => Some((
                TurnLogCategory::Exploration,
                Some(TurnLogTarget::System(*system_id)),
            )),
            GameEvent::FleetArrived {
                fleet_id,
                system_id,
            } if is_player_fleet(*fleet_id) => Some((
                TurnLogCategory::Exploration,
                Some(TurnLogTarget::System(*system_id)),
            )),
            GameEvent::PlanetColonized { colony_id, .. } if is_player_colony(*colony_id) => Some((
                TurnLogCategory::Exploration,
                Some(TurnLogTarget::Colony(*colony_id)),
            )),
            _ => None,
        };

        if let Some((category, target)) = classified {
            out.push(TurnLogEvent {
                turn,
                category,
                target,
                event: ev.clone(),
            });
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BuildingId, GameCommand, GameEngine, TechId};

    #[test]
    fn m129_collect_turn_reminders_prioritizes_research_colony_then_fleet() {
        let mut engine = GameEngine::new(42).expect("engine");
        let player_id = engine.state().empire.id;

        // Startzustand: keine Forschung, Heimatkolonie untätig, Startflotten im Orbit
        let reminders = collect_turn_reminders(engine.state(), engine.db(), player_id);
        assert!(reminders.len() >= 3);
        assert_eq!(reminders[0].priority, 2);
        assert_eq!(reminders[0].kind, TurnReminderKind::NoActiveResearch);
        assert!(reminders
            .iter()
            .any(|r| matches!(r.kind, TurnReminderKind::IdleColony { .. })));
        assert!(reminders
            .iter()
            .any(|r| matches!(r.kind, TurnReminderKind::IdleFleet { .. })));
        // Streng nach Priorität geordnet
        assert!(reminders.windows(2).all(|w| w[0].priority <= w[1].priority));

        // Forschung wählen -> NoActiveResearch verschwindet
        engine
            .execute(GameCommand::SelectResearch {
                tech_id: TechId("nuclear_drive".to_string()),
            })
            .expect("select tech");
        let after_tech = collect_turn_reminders(engine.state(), engine.db(), player_id);
        assert!(!after_tech
            .iter()
            .any(|r| matches!(r.kind, TurnReminderKind::NoActiveResearch)));

        // Gebäude einreihen -> IdleColony verschwindet
        let home_id = engine.player_colony_ids()[0];
        engine
            .execute(GameCommand::QueueBuilding {
                colony_id: home_id,
                building_id: BuildingId("research_lab".to_string()),
            })
            .expect("queue building");
        let after_build = collect_turn_reminders(engine.state(), engine.db(), player_id);
        assert!(!after_build
            .iter()
            .any(|r| matches!(r.kind, TurnReminderKind::IdleColony { .. })));
    }

    #[test]
    fn m129_classify_turn_events_maps_categories_targets_and_serializes() {
        let engine = GameEngine::new(42).expect("engine");
        let player_id = engine.state().empire.id;
        let home_id = engine.player_colony_ids()[0];
        let home_sys = engine.state().colonies[0].system_id;

        let raw_events = vec![
            GameEvent::BuildingCompleted {
                colony_id: home_id,
                building_id: BuildingId("research_lab".to_string()),
            },
            GameEvent::TechResearched {
                tech_id: TechId("nuclear_drive".to_string()),
            },
            GameEvent::SystemExplored {
                system_id: home_sys,
            },
            GameEvent::WanderingTraderArrived {
                featured_good: crate::GoodId("alloys".to_string()),
                discount_pct: 25,
            },
        ];

        let logs = classify_turn_events(5, &raw_events, engine.state(), player_id);
        assert_eq!(logs.len(), 4);
        assert_eq!(logs[0].category, TurnLogCategory::Build);
        assert_eq!(logs[0].target, Some(TurnLogTarget::Colony(home_id)));
        assert_eq!(logs[1].category, TurnLogCategory::Research);
        assert_eq!(logs[1].target, Some(TurnLogTarget::Tech));
        assert_eq!(logs[2].category, TurnLogCategory::Exploration);
        assert_eq!(logs[2].target, Some(TurnLogTarget::System(home_sys)));
        assert_eq!(logs[3].category, TurnLogCategory::TradePiracy);
        assert_eq!(logs[3].target, None);

        // Serde-Roundtrip
        let json = serde_json::to_string(&logs).expect("serialize");
        let restored: Vec<TurnLogEvent> = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(logs, restored);
    }

    #[test]
    fn fleet_standby_hides_idle_reminder_and_survives_save_load() {
        let mut engine = GameEngine::new(42).expect("engine");
        let player_id = engine.state().empire.id;
        let fleet_ids: Vec<FleetId> = engine
            .state()
            .fleets
            .iter()
            .filter(|f| f.owner == player_id)
            .map(|f| f.id)
            .collect();
        assert!(!fleet_ids.is_empty());

        // Alle eigenen Flotten in Wartestatus setzen -> kein IdleFleet-Hinweis mehr
        for &fid in &fleet_ids {
            let evs = engine
                .execute(GameCommand::ToggleFleetStandby { fleet_id: fid })
                .expect("enable standby");
            assert!(evs.contains(&GameEvent::FleetStandbyToggled {
                fleet_id: fid,
                enabled: true,
            }));
            assert!(engine.state().is_fleet_standby(fid));
        }

        let reminders = collect_turn_reminders(engine.state(), engine.db(), player_id);
        assert!(
            !reminders
                .iter()
                .any(|r| matches!(r.kind, TurnReminderKind::IdleFleet { .. })),
            "standby fleets must not trigger IdleFleet reminders"
        );

        // Save/Load-Roundtrip erhält den Wartestatus
        let saved = engine.state().to_json().expect("save");
        let loaded = GameState::from_json(&saved).expect("load");
        for &fid in &fleet_ids {
            assert!(loaded.is_fleet_standby(fid));
        }

        // Wartestatus bei der ersten Flotte wieder aufheben -> Hinweis erscheint wieder
        let first = fleet_ids[0];
        let evs = engine
            .execute(GameCommand::ToggleFleetStandby { fleet_id: first })
            .expect("disable standby");
        assert!(evs.contains(&GameEvent::FleetStandbyToggled {
            fleet_id: first,
            enabled: false,
        }));
        assert!(!engine.state().is_fleet_standby(first));
        let reminders_after = collect_turn_reminders(engine.state(), engine.db(), player_id);
        assert!(reminders_after
            .iter()
            .any(|r| matches!(r.kind, TurnReminderKind::IdleFleet { fleet_id, .. } if fleet_id == first)));
    }
}
