use std::collections::VecDeque;

use egui::{Align2, Color32, RichText, ScrollArea, Vec2};
use moo_core::{CombatOutcome, DiplomaticStance, GameCommand, GameEngine, GameEvent, VictoryKind};

use crate::{i18n::I18n, responsive::UiLayout, sprites::SpriteAtlas};

const MAX_LOG_ENTRIES: usize = 40;

#[derive(Debug, Clone)]
enum LogEntry {
    Keyed {
        key: &'static str,
        args: Vec<(&'static str, String)>,
    },
    CombatResolved {
        turn: u32,
        system: String,
        outcome: CombatOutcome,
    },
    TreatyChanged {
        turn: u32,
        faction: String,
        stance: DiplomaticStance,
    },
    GameEnded {
        turn: u32,
        winner: String,
        kind: VictoryKind,
    },
}

impl LogEntry {
    fn render(&self, i18n: &I18n) -> String {
        match self {
            Self::Keyed { key, args } => {
                let borrowed: Vec<(&str, &str)> =
                    args.iter().map(|(k, v)| (*k, v.as_str())).collect();
                i18n.tf(key, &borrowed)
            }
            Self::CombatResolved {
                turn,
                system,
                outcome,
            } => i18n.tf(
                "events.log.combat_resolved",
                &[
                    ("turn", &turn.to_string()),
                    ("system", system),
                    ("outcome", i18n.combat_outcome_short(*outcome)),
                ],
            ),
            Self::TreatyChanged {
                turn,
                faction,
                stance,
            } => i18n.tf(
                "events.log.treaty_changed",
                &[
                    ("turn", &turn.to_string()),
                    ("faction", faction),
                    ("stance", i18n.stance(*stance)),
                ],
            ),
            Self::GameEnded { turn, winner, kind } => i18n.tf(
                "events.log.game_ended",
                &[
                    ("turn", &turn.to_string()),
                    ("winner", winner),
                    ("kind", i18n.victory_kind(*kind)),
                ],
            ),
        }
    }
}

/// Kompaktes UI-Ereignis-Log der letzten Runden-Highlights (rein lesend aus `GameEvent`s).
#[derive(Debug, Default)]
pub struct EventLog {
    entries: VecDeque<LogEntry>,
}

impl EventLog {
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn push_game_started(&mut self, seed: u64, systems: usize) {
        self.push_entry(LogEntry::Keyed {
            key: "events.log.game_started",
            args: vec![
                ("seed", seed.to_string()),
                ("systems", systems.to_string()),
            ],
        });
    }

    fn push_entry(&mut self, entry: LogEntry) {
        self.entries.push_front(entry);
        while self.entries.len() > MAX_LOG_ENTRIES {
            self.entries.pop_back();
        }
    }

    /// Speichert relevante `GameEvent`s strukturiert, sodass Sprachwechsel sofort wirken.
    pub fn record_events(&mut self, events: &[GameEvent], engine: &GameEngine) {
        let turn = engine.state().turn;
        let db = engine.db();
        let galaxy = &engine.state().galaxy;

        for event in events {
            let entry = match event {
                GameEvent::GalaxyGenerated { seed, system_count } => Some(LogEntry::Keyed {
                    key: "events.log.galaxy_generated",
                    args: vec![
                        ("turn", turn.to_string()),
                        ("seed", seed.to_string()),
                        ("systems", system_count.to_string()),
                    ],
                }),
                GameEvent::BuildingCompleted { building_id, .. } => {
                    let name = db
                        .building(building_id)
                        .map_or_else(|| building_id.as_str().to_string(), |b| b.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.building_completed",
                        args: vec![("turn", turn.to_string()), ("name", name)],
                    })
                }
                GameEvent::BuildingDemolished {
                    building_id,
                    credits_refunded,
                    ..
                } => {
                    let name = db
                        .building(building_id)
                        .map_or_else(|| building_id.as_str().to_string(), |b| b.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.building_demolished",
                        args: vec![
                            ("turn", turn.to_string()),
                            ("name", name),
                            ("refund", credits_refunded.to_string()),
                        ],
                    })
                }
                GameEvent::FleetArrived {
                    fleet_id,
                    system_id,
                } => {
                    let is_player = engine
                        .state()
                        .fleet(*fleet_id)
                        .is_some_and(|f| f.owner == engine.state().empire.id);
                    if !is_player {
                        None
                    } else {
                        let sys = galaxy
                            .system(*system_id)
                            .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                        Some(LogEntry::Keyed {
                            key: "events.log.fleet_arrived",
                            args: vec![("turn", turn.to_string()), ("system", sys)],
                        })
                    }
                }
                GameEvent::SystemExplored { system_id } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.system_explored",
                        args: vec![("turn", turn.to_string()), ("system", sys)],
                    })
                }
                GameEvent::PlanetColonized { system_id, .. } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.planet_colonized",
                        args: vec![("turn", turn.to_string()), ("system", sys)],
                    })
                }
                GameEvent::ColonyPopulationChanged { new_population, .. } => {
                    Some(LogEntry::Keyed {
                        key: "events.log.pop_changed",
                        args: vec![
                            ("turn", turn.to_string()),
                            ("pop", new_population.to_string()),
                        ],
                    })
                }
                GameEvent::TechResearched { tech_id } => {
                    let name = db
                        .tech(tech_id)
                        .map_or_else(|| tech_id.as_str().to_string(), |t| t.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.tech_researched",
                        args: vec![("turn", turn.to_string()), ("name", name)],
                    })
                }
                GameEvent::EventTriggered { event_id, .. } => {
                    let title = db
                        .event(event_id)
                        .map_or_else(|| event_id.as_str().to_string(), |e| e.title.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.event_triggered",
                        args: vec![("turn", turn.to_string()), ("title", title)],
                    })
                }
                GameEvent::EventResolved { event_id, .. } => {
                    let title = db
                        .event(event_id)
                        .map_or_else(|| event_id.as_str().to_string(), |e| e.title.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.event_resolved",
                        args: vec![("turn", turn.to_string()), ("title", title)],
                    })
                }
                GameEvent::ShipBuilt { design_id, .. } => {
                    let name = engine
                        .state()
                        .ship_design(*design_id)
                        .map_or_else(|| format!("Design {}", design_id.0), |d| d.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.ship_built",
                        args: vec![("turn", turn.to_string()), ("name", name)],
                    })
                }
                GameEvent::ShipDesignSaved { name, .. } => Some(LogEntry::Keyed {
                    key: "events.log.design_saved",
                    args: vec![("turn", turn.to_string()), ("name", name.clone())],
                }),
                GameEvent::ShipRefitted {
                    new_design_id,
                    cost,
                    ..
                } => {
                    let name = engine
                        .state()
                        .ship_design(*new_design_id)
                        .map_or_else(|| format!("#{}", new_design_id.0), |d| d.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.ship_refitted",
                        args: vec![
                            ("turn", turn.to_string()),
                            ("name", name),
                            ("cost", cost.to_string()),
                        ],
                    })
                }
                GameEvent::CombatResolved {
                    system_id, outcome, ..
                } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    Some(LogEntry::CombatResolved {
                        turn,
                        system: sys,
                        outcome: *outcome,
                    })
                }
                GameEvent::ColonyBombarded {
                    pop_lost,
                    fleet_damage,
                    ..
                } => Some(LogEntry::Keyed {
                    key: "events.log.colony_bombarded",
                    args: vec![
                        ("turn", turn.to_string()),
                        ("pop", pop_lost.to_string()),
                        ("dmg", fleet_damage.to_string()),
                    ],
                }),
                GameEvent::ColonyInvaded {
                    success,
                    attacker_losses,
                    ..
                } => Some(LogEntry::Keyed {
                    key: if *success {
                        "events.log.colony_invaded_win"
                    } else {
                        "events.log.colony_invaded_loss"
                    },
                    args: vec![
                        ("turn", turn.to_string()),
                        ("att", attacker_losses.to_string()),
                    ],
                }),
                GameEvent::TreatyChanged {
                    target_empire,
                    new_stance,
                } => {
                    let name = engine
                        .state()
                        .empire_by_id(*target_empire)
                        .map_or_else(|| format!("Faction {}", target_empire.0), |e| e.name.clone());
                    Some(LogEntry::TreatyChanged {
                        turn,
                        faction: name,
                        stance: *new_stance,
                    })
                }
                GameEvent::GiftSent {
                    target_empire,
                    credits,
                    new_trust,
                } => {
                    let name = engine
                        .state()
                        .empire_by_id(*target_empire)
                        .map_or_else(|| format!("Faction {}", target_empire.0), |e| e.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.gift_sent",
                        args: vec![
                            ("turn", turn.to_string()),
                            ("faction", name),
                            ("credits", credits.to_string()),
                            ("trust", format!("{new_trust:+}")),
                        ],
                    })
                }
                GameEvent::TechTraded {
                    target_empire,
                    offered,
                    received,
                } => {
                    let name = engine
                        .state()
                        .empire_by_id(*target_empire)
                        .map_or_else(|| format!("Faction {}", target_empire.0), |e| e.name.clone());
                    let off = db
                        .tech(offered)
                        .map_or_else(|| offered.as_str().to_string(), |t| t.name.clone());
                    let rec = db
                        .tech(received)
                        .map_or_else(|| received.as_str().to_string(), |t| t.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.tech_traded",
                        args: vec![
                            ("turn", turn.to_string()),
                            ("faction", name),
                            ("offered", off),
                            ("received", rec),
                        ],
                    })
                }
                GameEvent::GameLoaded { turn, seed } => Some(LogEntry::Keyed {
                    key: "events.log.game_loaded",
                    args: vec![("turn", turn.to_string()), ("seed", seed.to_string())],
                }),
                GameEvent::GameEnded { result } => Some(LogEntry::GameEnded {
                    turn: result.turn,
                    winner: result.winner_name.clone(),
                    kind: result.kind,
                }),
                GameEvent::TurnEnded {
                    new_turn,
                    credits_delta,
                    research_delta,
                } => Some(LogEntry::Keyed {
                    key: "events.log.turn_ended",
                    args: vec![
                        ("turn", new_turn.to_string()),
                        ("credits", format!("{credits_delta:+}")),
                        ("research", format!("{research_delta:+}")),
                    ],
                }),
                GameEvent::BuildItemBoughtOut { cost, .. } => Some(LogEntry::Keyed {
                    key: "events.log.bought_out",
                    args: vec![("turn", turn.to_string()), ("cost", cost.to_string())],
                }),
                GameEvent::FreightersBuilt { count, .. } => Some(LogEntry::Keyed {
                    key: "events.log.freighters_built",
                    args: vec![("turn", turn.to_string()), ("count", count.to_string())],
                }),
                GameEvent::ColonistTransferred { .. } => Some(LogEntry::Keyed {
                    key: "events.log.colonist_transferred",
                    args: vec![("turn", turn.to_string())],
                }),
                GameEvent::ShipScrapped { credits_gained, .. } => Some(LogEntry::Keyed {
                    key: "events.log.ship_scrapped",
                    args: vec![
                        ("turn", turn.to_string()),
                        ("credits", credits_gained.to_string()),
                    ],
                }),
                GameEvent::LeaderHired { cost, .. } => Some(LogEntry::Keyed {
                    key: "events.log.leader_hired",
                    args: vec![("turn", turn.to_string()), ("cost", cost.to_string())],
                }),
                GameEvent::LeaderLeveledUp { new_level, .. } => Some(LogEntry::Keyed {
                    key: "events.log.leader_leveled",
                    args: vec![
                        ("turn", turn.to_string()),
                        ("level", new_level.to_string()),
                    ],
                }),
                GameEvent::SpyMissionResult {
                    success, detail, ..
                } => Some(LogEntry::Keyed {
                    key: if *success {
                        "events.log.spy_success"
                    } else {
                        "events.log.spy_failed"
                    },
                    args: vec![("turn", turn.to_string()), ("detail", detail.clone())],
                }),
                GameEvent::CouncilConvened { .. } => Some(LogEntry::Keyed {
                    key: "events.log.council_convened",
                    args: vec![("turn", turn.to_string())],
                }),
                GameEvent::CouncilResult {
                    winner: None,
                    winner_votes,
                    total_votes,
                } => Some(LogEntry::Keyed {
                    key: "events.log.council_no_winner",
                    args: vec![
                        ("turn", turn.to_string()),
                        ("votes", winner_votes.to_string()),
                        ("total", total_votes.to_string()),
                    ],
                }),
                GameEvent::OrionGuardianDefeated { bonus_credits, .. } => Some(LogEntry::Keyed {
                    key: "events.log.orion_defeated",
                    args: vec![
                        ("turn", turn.to_string()),
                        ("credits", bonus_credits.to_string()),
                    ],
                }),
                GameEvent::WanderingTraderArrived {
                    featured_good,
                    discount_pct,
                } => {
                    let g_name = db
                        .good(featured_good)
                        .map_or_else(|| featured_good.as_str().to_string(), |g| g.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.trader_arrived",
                        args: vec![
                            ("turn", turn.to_string()),
                            ("good", g_name),
                            ("discount", discount_pct.to_string()),
                        ],
                    })
                }
                GameEvent::MegastructureStageCompleted {
                    system_id, stage, ..
                } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.mega_completed",
                        args: vec![
                            ("turn", turn.to_string()),
                            ("stage", stage.to_string()),
                            ("system", sys),
                        ],
                    })
                }
                GameEvent::NoOpExecuted
                | GameEvent::GoodTraded { .. }
                | GameEvent::MegastructureStarted { .. }
                | GameEvent::MegastructureUpgradeStarted { .. }
                | GameEvent::ColonyFocusUpdated { .. }
                | GameEvent::BuildingQueued { .. }
                | GameEvent::BuildItemCancelled { .. }
                | GameEvent::ShipQueued { .. }
                | GameEvent::ShipBuildCancelled { .. }
                | GameEvent::OtherBuildCancelled { .. }
                | GameEvent::EndlessProjectQueued { .. }
                | GameEvent::TaxRateUpdated { .. }
                | GameEvent::FleetDeparted { .. }
                | GameEvent::FleetSplit { .. }
                | GameEvent::FleetsMerged { .. }
                | GameEvent::ResearchSelected { .. }
                | GameEvent::TacticalCombatStarted { .. }
                | GameEvent::TacticalActionPerformed { .. }
                | GameEvent::LeaderDismissed { .. }
                | GameEvent::LeaderAssigned { .. }
                | GameEvent::SpyRecruited { .. }
                | GameEvent::SpyAssigned { .. }
                | GameEvent::CouncilResult { winner: Some(_), .. }
                | GameEvent::ColonyAutoBuildUpdated { .. }
                | GameEvent::RallyPointUpdated { .. }
                | GameEvent::TerraformQueued { .. }
                | GameEvent::AutoExploreToggled { .. }
                | GameEvent::FleetStandbyToggled { .. }
                | GameEvent::TradeRouteCreated { .. }
                | GameEvent::TradeRouteCancelled { .. }
                | GameEvent::TradeEscortAssigned { .. }
                | GameEvent::AutoTradeRuleUpdated { .. }
                | GameEvent::EmpireEdictToggled { .. }
                | GameEvent::TraditionAdopted { .. }
                | GameEvent::AscensionPerkUnlocked { .. }
                | GameEvent::LeaderSpecialized { .. }
                | GameEvent::ExcavationStarted { .. }
                | GameEvent::ResearchWeightsUpdated { .. }
                | GameEvent::WeaponModApplied { .. }
                | GameEvent::StarlaneCreated { .. }
                | GameEvent::SubspaceSnareToggled { .. }
                | GameEvent::ColonyUpgradedToEcopolis { .. } => None,
                GameEvent::ExcavationChapterCompleted {
                    system_id, chapter, ..
                } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.excavation_chapter",
                        args: vec![
                            ("turn", turn.to_string()),
                            ("system", sys),
                            ("chapter", chapter.to_string()),
                        ],
                    })
                }
                GameEvent::RelicDiscovered { system_id, .. } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.relic_discovered",
                        args: vec![("turn", turn.to_string()), ("system", sys)],
                    })
                }
                GameEvent::RelicActivated { .. } => Some(LogEntry::Keyed {
                    key: "events.log.relic_activated",
                    args: vec![("turn", turn.to_string())],
                }),
                GameEvent::DebrisSalvaged {
                    system_id,
                    research_gained,
                    alloys_gained,
                } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.debris_salvaged",
                        args: vec![
                            ("turn", turn.to_string()),
                            ("system", sys),
                            ("rp", research_gained.to_string()),
                            ("alloys", alloys_gained.to_string()),
                        ],
                    })
                }
                GameEvent::ResolutionVoted {
                    passed,
                    yes_votes,
                    no_votes,
                    ..
                } => Some(LogEntry::Keyed {
                    key: if *passed {
                        "events.log.resolution_passed"
                    } else {
                        "events.log.resolution_rejected"
                    },
                    args: vec![
                        ("turn", turn.to_string()),
                        ("yes", yes_votes.to_string()),
                        ("no", no_votes.to_string()),
                    ],
                }),
                GameEvent::FederationFleetCalled { system_id, .. } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.federation_fleet",
                        args: vec![("turn", turn.to_string()), ("system", sys)],
                    })
                }
                GameEvent::MidGameCrisisStarted { kind, system_id } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    let key = match kind {
                        moo_core::MidGameCrisisKind::CorsairKhanate => "events.log.midgame_corsair",
                        moo_core::MidGameCrisisKind::SubspaceStorm => "events.log.midgame_storm",
                        moo_core::MidGameCrisisKind::AiRebellion => "events.log.midgame_ai",
                    };
                    Some(LogEntry::Keyed {
                        key,
                        args: vec![("turn", turn.to_string()), ("system", sys)],
                    })
                }
                GameEvent::MidGameCrisisResolved { reward_credits, .. } => Some(LogEntry::Keyed {
                    key: "events.log.midgame_resolved",
                    args: vec![
                        ("turn", turn.to_string()),
                        ("credits", reward_credits.to_string()),
                    ],
                }),
                GameEvent::PrecursorAwakened { system_id } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.precursor_awakened",
                        args: vec![("turn", turn.to_string()), ("system", sys)],
                    })
                }
                GameEvent::PrecursorDefeated { bonus_research } => Some(LogEntry::Keyed {
                    key: "events.log.precursor_defeated",
                    args: vec![
                        ("turn", turn.to_string()),
                        ("rp", bonus_research.to_string()),
                    ],
                }),
                GameEvent::LeaderRetired { successor_name, .. } => Some(LogEntry::Keyed {
                    key: "events.log.leader_retired",
                    args: vec![
                        ("turn", turn.to_string()),
                        ("name", successor_name.clone()),
                    ],
                }),
                GameEvent::TradeRouteRaided {
                    good_id,
                    by_war_enemy,
                    ..
                } => Some(LogEntry::Keyed {
                    key: if *by_war_enemy {
                        "events.log.trade_route_raided_war"
                    } else {
                        "events.log.trade_route_raided_pirates"
                    },
                    args: vec![
                        ("turn", turn.to_string()),
                        ("good", good_id.as_str().to_string()),
                    ],
                }),
                GameEvent::DeliveryContractOffered {
                    good_id,
                    quantity,
                    reward_credits,
                    ..
                } => Some(LogEntry::Keyed {
                    key: "events.log.delivery_contract_offered",
                    args: vec![
                        ("turn", turn.to_string()),
                        ("qty", quantity.to_string()),
                        ("good", good_id.as_str().to_string()),
                        ("credits", reward_credits.to_string()),
                    ],
                }),
                GameEvent::DeliveryContractFulfilled {
                    good_id,
                    quantity,
                    reward_credits,
                    reward_trust,
                    ..
                } => Some(LogEntry::Keyed {
                    key: "events.log.delivery_contract_fulfilled",
                    args: vec![
                        ("turn", turn.to_string()),
                        ("qty", quantity.to_string()),
                        ("good", good_id.as_str().to_string()),
                        ("credits", reward_credits.to_string()),
                        ("trust", reward_trust.to_string()),
                    ],
                }),
                GameEvent::PlanetTerraformed {
                    planet_id,
                    new_biome,
                    ..
                } => {
                    let planet_name = galaxy
                        .planet(*planet_id)
                        .map_or_else(|| format!("#{}", planet_id.0), |p| p.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.planet_terraformed",
                        args: vec![
                            ("turn", turn.to_string()),
                            ("planet", planet_name),
                            ("biome", format!("{new_biome:?}")),
                        ],
                    })
                }
                GameEvent::CrisisStarted { system_id } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.crisis_started",
                        args: vec![("turn", turn.to_string()), ("system", sys)],
                    })
                }
                GameEvent::CrisisDefeated { bonus_credits } => Some(LogEntry::Keyed {
                    key: "events.log.crisis_defeated",
                    args: vec![
                        ("turn", turn.to_string()),
                        ("credits", bonus_credits.to_string()),
                    ],
                }),
                GameEvent::RepeatableTechCompleted { tech, new_level } => Some(LogEntry::Keyed {
                    key: "events.log.repeatable_completed",
                    args: vec![
                        ("turn", turn.to_string()),
                        ("name", tech.key().to_string()),
                        ("level", new_level.to_string()),
                    ],
                }),
                GameEvent::EntityRenamed { new_name } => Some(LogEntry::Keyed {
                    key: "events.log.entity_renamed",
                    args: vec![("turn", turn.to_string()), ("name", new_name.clone())],
                }),
                GameEvent::ColonyBlockaded { active, .. } => Some(LogEntry::Keyed {
                    key: if *active {
                        "events.log.colony_blockaded"
                    } else {
                        "events.log.colony_unblockaded"
                    },
                    args: vec![("turn", turn.to_string())],
                }),
                GameEvent::OutpostBuilt { system_id } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.outpost_built",
                        args: vec![("turn", turn.to_string()), ("system", sys)],
                    })
                }
                GameEvent::PlanetCracked { system_id, .. } => {
                    let sys = galaxy
                        .system(*system_id)
                        .map_or_else(|| format!("System {}", system_id.0), |s| s.name.clone());
                    Some(LogEntry::Keyed {
                        key: "events.log.planet_cracked",
                        args: vec![("turn", turn.to_string()), ("system", sys)],
                    })
                }
                GameEvent::ColonyEdictToggled { .. } | GameEvent::EmpirePolicyChanged { .. } => {
                    None
                }
            };

            if let Some(entry) = entry {
                self.push_entry(entry);
            }
        }
    }

    /// Rendert das Ereignis-Log als schließbares Fenster (über den Log-Button in der oberen Leiste).
    pub fn draw_window(&self, ctx: &egui::Context, i18n: &I18n, open: &mut bool) {
        if !*open {
            return;
        }
        let layout = UiLayout::from_ctx(ctx);
        let size = layout.modal_size(560.0, 380.0);
        egui::Window::new(i18n.t("events.log_heading"))
            .id(egui::Id::new("orion_event_log_window"))
            .open(open)
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .collapsible(false)
            .resizable(true)
            .default_size(size)
            .show(ctx, |ui| {
                self.draw_contents(ui, i18n);
            });
    }

    /// Rendert den Inhalt des Ereignis-Logs innerhalb eines beliebigen Containers (z. B. Mobile-Bottom-Sheet).
    pub fn draw_contents(&self, ui: &mut egui::Ui, i18n: &I18n) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(i18n.t("events.log_heading")).strong());
            ui.weak(i18n.tf(
                "events.log_count",
                &[("count", &self.entries.len().to_string())],
            ));
        });
        ui.separator();
        ScrollArea::vertical().show(ui, |ui| {
            if self.entries.is_empty() {
                ui.weak(i18n.t("events.log_empty"));
            } else {
                for entry in &self.entries {
                    ui.small(entry.render(i18n));
                }
            }
        });
    }
}

/// Zeichnet das Popup-Modal für das erste offene Event (Pflicht-Events zuerst).
/// Enthält keine Spiellogik – sendet bei Klick `GameCommand::ResolveEvent`.
pub fn draw_event_modal(
    ctx: &egui::Context,
    engine: &GameEngine,
    sprites: &SpriteAtlas,
    i18n: &I18n,
) -> Option<GameCommand> {
    let active = engine
        .state()
        .pending_events
        .iter()
        .find(|e| e.mandatory)
        .or_else(|| engine.state().pending_events.first())?;

    let def = engine.db().event(&active.event_id)?;
    let mut command = None;
    let modal_w = UiLayout::from_ctx(ctx).card_width(460.0);

    egui::Window::new(i18n.event_title(def))
        .id(egui::Id::new(("orion_event_modal", active.id.0)))
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .default_width(modal_w)
        .max_width(modal_w)
        .show(ctx, |ui| {
            if let Some(tex) = sprites.event(&active.event_id) {
                ui.vertical_centered(|ui| {
                    ui.add(egui::Image::new((tex.id(), Vec2::new(192.0, 128.0))));
                });
                ui.add_space(6.0);
            }

            ui.horizontal(|ui| {
                if active.mandatory {
                    ui.colored_label(
                        Color32::from_rgb(255, 200, 95),
                        RichText::new(i18n.t("events.modal.mandatory")).strong(),
                    );
                } else {
                    ui.colored_label(
                        Color32::from_rgb(130, 210, 255),
                        RichText::new(i18n.t("events.modal.optional")).strong(),
                    );
                }

                if let Some(sys_id) = active.context_system {
                    if let Some(sys) = engine.state().galaxy.system(sys_id) {
                        ui.separator();
                        ui.weak(i18n.tf("events.modal.location", &[("system", &sys.name)]));
                    }
                }
            });

            ui.add_space(6.0);
            ui.label(i18n.event_desc(def));
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);

            for (idx, choice) in def.choices.iter().enumerate() {
                let available = engine.is_event_choice_available(active.id, idx);
                ui.add_enabled_ui(available, |ui| {
                    let button_text = if choice.hint.is_empty() {
                        choice.label.clone()
                    } else {
                        format!("{}  —  {}", choice.label, choice.hint)
                    };
                    if ui
                        .add_sized([ui.available_width(), 30.0], egui::Button::new(button_text))
                        .clicked()
                    {
                        command = Some(GameCommand::ResolveEvent {
                            active_id: active.id,
                            choice_index: idx,
                        });
                    }
                });
                ui.add_space(4.0);
            }
        });

    command
}
