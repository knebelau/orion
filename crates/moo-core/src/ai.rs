use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{
    colony::{BuildTarget, EmpireId},
    command::GameCommand,
    data::GameDatabase,
    fleet::ShipDesignId,
    galaxy::SystemId,
    race::RaceId,
    state::GameState,
    tech::ResearchDiscipline,
};

/// KI-Persönlichkeits-Archetyp mit eigenen Forschungs-, Bau- und Flotten-Prioritäten (M95).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AiPersonality {
    #[default]
    Expansionist,
    Technocrat,
    MerchantGuild,
    Conqueror,
    Diplomat,
}

impl AiPersonality {
    /// Deterministische Zuordnung einer Persönlichkeit anhand von Volk und Reichs-ID.
    #[must_use]
    pub fn for_empire(empire_id: EmpireId, race_id: Option<&RaceId>) -> Self {
        if let Some(rid) = race_id {
            match rid.as_str() {
                "aetherians" => return Self::Technocrat,
                "torvaks" | "nyxari" => return Self::Conqueror,
                "virex" => return Self::Expansionist,
                "xylar" | "altair" => return Self::MerchantGuild,
                "terrans" | "umbrans" => return Self::Diplomat,
                _ => {}
            }
        }
        match empire_id.0 % 5 {
            0 => Self::Expansionist,
            1 => Self::Technocrat,
            2 => Self::MerchantGuild,
            3 => Self::Conqueror,
            _ => Self::Diplomat,
        }
    }

    /// i18n-Schlüssel-Suffix für die Anzeige im Diplomatie-Screen.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Expansionist => "expansionist",
            Self::Technocrat => "technocrat",
            Self::MerchantGuild => "merchant_guild",
            Self::Conqueror => "conqueror",
            Self::Diplomat => "diplomat",
        }
    }

    /// Bevorzugte Forschungsdisziplin dieser KI-Persönlichkeit.
    #[must_use]
    pub const fn preferred_discipline(self) -> ResearchDiscipline {
        match self {
            Self::Technocrat | Self::Conqueror => ResearchDiscipline::Physics,
            Self::Expansionist => ResearchDiscipline::Engineering,
            Self::MerchantGuild | Self::Diplomat => ResearchDiscipline::Society,
        }
    }

    /// Ziel-Flottengröße dieser KI-Persönlichkeit.
    #[must_use]
    pub const fn target_fleet_count(self) -> usize {
        match self {
            Self::Conqueror => 7,
            Self::Expansionist => 5,
            Self::Technocrat | Self::MerchantGuild | Self::Diplomat => 4,
        }
    }
}

/// Adaptives Konter-Profil für den KI-Schiffsbau basierend auf erkannten Gegner-Flotten (M95).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CounterDoctrine {
    /// Gegner nutzt starke Schilde → KI setzt auf schilddurchdringende Waffen (+Angriff, +Treffer).
    ShieldBreaker,
    /// Gegner nutzt hohen Rohschaden/Raketen → KI verstärkt Panzerung & Ausweichen (PD-Fokus).
    PointDefenseArmor,
    /// Ausgeglichener Schild-Ausbau.
    BalancedShields,
}

/// Analysiert gegnerische Flotten und bestimmt die optimale Konter-Doktrin (M95).
#[must_use]
pub fn analyze_enemy_counter_doctrine(state: &GameState, ai_id: EmpireId) -> CounterDoctrine {
    let mut ship_count = 0_u32;
    let mut total_shields = 0_u32;
    let mut total_attack = 0_u32;
    for fleet in state.fleets.iter().filter(|f| {
        f.owner != ai_id
            && (f.owner == state.empire.id || state.ai_empires.iter().any(|a| a.id == f.owner))
    }) {
        for ship in &fleet.ships {
            ship_count += 1;
            total_shields += ship.shields;
            total_attack += ship.attack;
        }
    }
    if ship_count == 0 {
        return CounterDoctrine::BalancedShields;
    }
    let avg_shields = total_shields / ship_count;
    let avg_attack = total_attack / ship_count;
    if avg_shields >= 12 {
        CounterDoctrine::ShieldBreaker
    } else if avg_attack >= 14 {
        CounterDoctrine::PointDefenseArmor
    } else {
        CounterDoctrine::BalancedShields
    }
}

/// Berechnet Konter-Stat-Boni `(attack_bonus, shields_bonus, armor_bonus, evasion_bonus)` für KI-Schiffe (M95).
#[must_use]
pub const fn counter_ship_bonuses(doctrine: CounterDoctrine) -> (u32, u32, u32, i32) {
    match doctrine {
        CounterDoctrine::ShieldBreaker => (4, 0, 0, 5),
        CounterDoctrine::PointDefenseArmor => (0, 0, 5, 12),
        CounterDoctrine::BalancedShields => (1, 6, 1, 0),
    }
}

/// Generiert pro Runde gültige, deterministische `GameCommand`s für eine KI-Fraktion
/// (Forschung, Kolonie-Bau, Schiffsbau, Erkundung & Kolonisierung).
#[must_use]
pub fn generate_ai_commands(
    state: &GameState,
    db: &GameDatabase,
    empire_id: EmpireId,
) -> Vec<GameCommand> {
    let mut commands = Vec::new();
    let Some(ai_empire) = state.empire_by_id(empire_id) else {
        return commands;
    };
    let personality = AiPersonality::for_empire(empire_id, ai_empire.race_id.as_ref());
    let pref_disc = personality.preferred_discipline();

    // 1. Forschung: Bevorzugte Disziplin der Persönlichkeit priorisieren, ab Midgame
    //    Treibstoff-Reichweiten-Techs bevorzugen (verhindert Patt auf großen Galaxien),
    //    und deterministischer Tie-Breaker über (Seed, EmpireId, TechId) für Tech-Vielfalt.
    if ai_empire.research.active_tech.is_none() {
        let seed_mix = state.seed ^ (u64::from(empire_id.0).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        if let Some(best_tech) = db
            .techs
            .iter()
            .filter(|t| ai_empire.research.can_research(t, db))
            .min_by_key(|t| {
                let disc_penalty = if ResearchDiscipline::for_category(&t.category) == pref_disc {
                    0
                } else {
                    120
                };
                let range_bonus = if state.turn >= 60
                    && matches!(
                        t.id.as_str(),
                        "nuclear_drive" | "fusion_power" | "deuterium_cells" | "iridium_cells"
                    ) {
                    250
                } else {
                    0
                };
                let mut h = seed_mix;
                for b in t.id.as_str().bytes() {
                    h = h.wrapping_mul(0x1000_0000_01B3) ^ u64::from(b);
                }
                ((t.cost + disc_penalty).saturating_sub(range_bonus), h)
            })
        {
            commands.push(GameCommand::SelectResearch {
                tech_id: best_tech.id.clone(),
            });
        }
    }

    let ai_colonies_count = state
        .colonies
        .iter()
        .filter(|c| c.owner == empire_id)
        .count();
    let ai_fleets_count = state.fleets.iter().filter(|f| f.owner == empire_id).count();

    // 2. Kolonie-Fokus & Bauqueue: Wissenschaftler ausgewogen zuweisen und leere Bauqueues befüllen.
    let mut queued_ships = 0_usize;
    for colony in state.colonies.iter().filter(|c| c.owner == empire_id) {
        if colony.population >= 3 {
            let pop = colony.population;
            let farmers = (pop / 3).max(1);
            let rem = pop - farmers;
            let scientists = if personality == AiPersonality::Technocrat {
                (rem * 2).div_ceil(3).min(rem)
            } else {
                rem.div_ceil(2)
            };
            let workers = rem - scientists;
            if colony.farmers != farmers
                || colony.workers != workers
                || colony.scientists != scientists
            {
                commands.push(GameCommand::SetColonyFocus {
                    colony_id: colony.id,
                    farmers,
                    workers,
                    scientists,
                });
            }
        }
        if !colony.build_queue.is_empty() {
            continue;
        }

        // Bevorzugt günstige Wirtschafts-/Forschungsgebäude bauen.
        let next_building = db
            .buildings
            .iter()
            .filter(|b| {
                b.required_tech
                    .as_ref()
                    .is_none_or(|req| ai_empire.research.is_unlocked(req))
                    && !colony.buildings.contains(&b.id)
                    && !colony
                        .build_queue
                        .iter()
                        .any(|q| matches!(&q.target, BuildTarget::Building(id) if id == &b.id))
            })
            .min_by_key(|b| b.cost);

        if let Some(building) = next_building {
            commands.push(GameCommand::QueueBuilding {
                colony_id: colony.id,
                building_id: building.id.clone(),
            });
        } else if ai_fleets_count + queued_ships < personality.target_fleet_count() + 4 {
            let colony_target = if personality == AiPersonality::Expansionist {
                11
            } else {
                8
            };
            let has_transports = state
                .fleets
                .iter()
                .filter(|f| f.owner == empire_id)
                .any(|f| f.troop_capacity() > 0);
            let design_id = if ai_colonies_count < colony_target && queued_ships == 0 {
                ShipDesignId(2)
            } else if state.turn >= 110
                && (!has_transports || (ai_fleets_count + queued_ships) % 2 == 1)
            {
                ShipDesignId(4)
            } else {
                ShipDesignId(1)
            };
            if state.ship_design(design_id).is_some() {
                queued_ships += 1;
                commands.push(GameCommand::QueueShip {
                    colony_id: colony.id,
                    design_id,
                });
            }
        }
    }

    // 3. Flottenbewegung, Erkundung & Kolonisierung.
    let explored = if empire_id == state.empire.id {
        state.explored_systems.clone()
    } else {
        state
            .ai_explored_systems
            .get(&empire_id)
            .cloned()
            .unwrap_or_default()
    };
    let mut claimed_targets: BTreeSet<SystemId> = BTreeSet::new();
    let mut claimed_planets = BTreeSet::new();

    for fleet in state.fleets.iter().filter(|f| f.owner == empire_id) {
        let Some(origin_id) = fleet.orbiting_system() else {
            continue;
        };
        let Some(origin_sys) = state.galaxy.system(origin_id) else {
            continue;
        };

        if fleet.can_colonize() {
            // Prüfen, ob im aktuellen System ein unbewohnter Planet liegt.
            let local_planet = origin_sys.planets.iter().find(|p| {
                state.colony_on_planet(p.id).is_none() && !claimed_planets.contains(&p.id)
            });

            if let Some(planet) = local_planet {
                claimed_planets.insert(planet.id);
                commands.push(GameCommand::ColonizePlanet {
                    fleet_id: fleet.id,
                    planet_id: planet.id,
                });
                continue;
            }

            // Sonst zum nächsten erkundeten System mit freiem Planeten fliegen.
            let target = state
                .galaxy
                .systems
                .iter()
                .filter(|s| {
                    s.id != origin_id
                        && explored.contains(&s.id)
                        && !claimed_targets.contains(&s.id)
                        && state.is_system_in_fuel_range(fleet.owner, s.id)
                        && s.planets
                            .iter()
                            .any(|p| state.colony_on_planet(p.id).is_none())
                })
                .min_by(|a, b| {
                    let da = (a.x - origin_sys.x).hypot(a.y - origin_sys.y);
                    let db = (b.x - origin_sys.x).hypot(b.y - origin_sys.y);
                    da.total_cmp(&db)
                });

            if let Some(dest) = target {
                claimed_targets.insert(dest.id);
                commands.push(GameCommand::MoveFleet {
                    fleet_id: fleet.id,
                    target_system: dest.id,
                });
            }
        } else {
            // Auf Schwierigkeitsgrad "Leicht" greift die KI den Spieler nicht von alleine an (nur im aktiven Krieg).
            let easy_passive_vs_player = empire_id != state.empire.id
                && state.difficulty == crate::config::Difficulty::Easy
                && !matches!(
                    state.relation(empire_id).map(|r| r.stance),
                    Some(crate::diplomacy::DiplomaticStance::War)
                );

            // Kampfschiffe & Truppentransporter im Orbit einer feindlichen Kolonie bombardieren / erobern direkt.
            let has_combat_ships = fleet.ships.iter().any(|s| s.attack >= 4);
            let has_troops = fleet.troop_capacity() > 0;
            if has_combat_ships || has_troops {
                if let Some(enemy_col) = state.colonies.iter().find(|c| {
                    c.system_id == origin_id
                        && c.owner != empire_id
                        && !(easy_passive_vs_player && c.owner == state.empire.id)
                }) {
                    if has_troops && enemy_col.population <= 4 {
                        commands.push(GameCommand::InvadeColony {
                            fleet_id: fleet.id,
                            colony_id: enemy_col.id,
                        });
                    } else if has_combat_ships {
                        commands.push(GameCommand::BombardColony {
                            fleet_id: fleet.id,
                            colony_id: enemy_col.id,
                        });
                    }
                    continue;
                }
            }

            // Aufklärer / Kampfschiffe erkunden das nächste noch unerforschte System.
            let target = state
                .galaxy
                .systems
                .iter()
                .filter(|s| {
                    s.id != origin_id
                        && !explored.contains(&s.id)
                        && !claimed_targets.contains(&s.id)
                        && state.is_system_in_fuel_range(fleet.owner, s.id)
                })
                .min_by(|a, b| {
                    let da = (a.x - origin_sys.x).hypot(a.y - origin_sys.y);
                    let db = (b.x - origin_sys.x).hypot(b.y - origin_sys.y);
                    da.total_cmp(&db)
                });

            if let Some(dest) = target {
                claimed_targets.insert(dest.id);
                commands.push(GameCommand::MoveFleet {
                    fleet_id: fleet.id,
                    target_system: dest.id,
                });
            } else if has_combat_ships && state.turn >= 120 {
                // Wenn Erkundung abgeschlossen (ab Runde 120): Kampfflotten rücken gegen erreichbare feindliche Kolonien vor.
                let enemy_sys = state
                    .colonies
                    .iter()
                    .filter(|c| {
                        c.owner != empire_id
                            && !(easy_passive_vs_player && c.owner == state.empire.id)
                            && c.system_id != origin_id
                            && state.is_system_in_fuel_range(fleet.owner, c.system_id)
                    })
                    .filter_map(|c| state.galaxy.system(c.system_id))
                    .min_by(|a, b| {
                        let da = (a.x - origin_sys.x).hypot(a.y - origin_sys.y);
                        let db = (b.x - origin_sys.x).hypot(b.y - origin_sys.y);
                        da.total_cmp(&db)
                    });
                if let Some(dest) = enemy_sys {
                    commands.push(GameCommand::MoveFleet {
                        fleet_id: fleet.id,
                        target_system: dest.id,
                    });
                }
            }
        }
    }

    commands
}

#[cfg(test)]
mod tests {
    use crate::{
        GameCommand, GameEngine, GameError, GameEvent, TechId, VictoryKind, AI_EMPIRE_ID,
    };

    fn test_engine(seed: u64) -> GameEngine {
        GameEngine::new(seed).expect("Eingebettete Spieldaten müssen valide sein")
    }

    #[test]
    fn ai_runs_multiple_turns_deterministically_and_progresses() {
        let mut engine_a = test_engine(42);
        let mut engine_b = test_engine(42);

        for _ in 0..8 {
            let ev_a = engine_a.execute(GameCommand::EndTurn).expect("Turn A");
            let ev_b = engine_b.execute(GameCommand::EndTurn).expect("Turn B");
            assert_eq!(ev_a, ev_b);
        }

        assert_eq!(engine_a.state(), engine_b.state());

        let ai = engine_a
            .state()
            .empire_by_id(AI_EMPIRE_ID)
            .expect("KI-Fraktion muss existieren");
        assert!(
            ai.research.active_tech.is_some() || !ai.research.unlocked_techs.is_empty(),
            "KI muss Forschung gestartet oder abgeschlossen haben"
        );

        let ai_colonies = engine_a
            .state()
            .colonies
            .iter()
            .filter(|c| c.owner == AI_EMPIRE_ID)
            .count();
        assert!(
            ai_colonies >= 1,
            "KI muss mindestens ihre Heimatkolonie betreiben"
        );
    }

    #[test]
    fn save_and_load_roundtrip_preserves_exact_game_state() {
        let mut engine = test_engine(12345);
        engine
            .execute(GameCommand::SelectResearch {
                tech_id: TechId("nuclear_drive".to_string()),
            })
            .expect("Tech wählen");
        engine.execute(GameCommand::EndTurn).expect("Runde 1");
        engine.execute(GameCommand::EndTurn).expect("Runde 2");

        let saved_ron = engine.save_to_ron().expect("Serialisierung muss klappen");
        let expected_state = engine.state().clone();

        let mut restored = test_engine(999);
        let events = restored
            .execute(GameCommand::LoadGame {
                serialized_state: saved_ron,
            })
            .expect("Deserialisierung muss klappen");

        assert_eq!(
            events,
            vec![GameEvent::GameLoaded {
                turn: expected_state.turn,
                seed: expected_state.seed,
            }]
        );
        assert_eq!(restored.state(), &expected_state);

        // Ungültiger Spielstand wird sauber abgewiesen.
        let err = restored.execute(GameCommand::LoadGame {
            serialized_state: "kein gültiges RON {{{".to_string(),
        });
        assert!(matches!(err, Err(GameError::InvalidCommand(_))));
    }

    #[test]
    fn technology_victory_triggers_when_all_techs_are_researched() {
        let mut engine = test_engine(42);
        let colony_id = engine.state().colonies[0].id;
        let pop = engine.state().colonies[0].population;

        // Alle verfügbaren Techs nacheinander erforschen (mit beschleunigtem Forschungsfokus).
        engine
            .execute(GameCommand::SetColonyFocus {
                colony_id,
                farmers: pop / 2,
                workers: 0,
                scientists: pop - (pop / 2),
            })
            .expect("Fokus setzen");

        // Alle Techs bis auf eine per Save/Load-State freischalten, um Tech-Sieg sauber zu testen.
        let mut state = engine.state().clone();
        let all_techs: Vec<TechId> = engine.db().techs.iter().map(|t| t.id.clone()).collect();
        let last_tech = all_techs.last().cloned().expect("Mindestens 1 Tech");
        for tech_id in &all_techs[..all_techs.len() - 1] {
            state.empire.research.unlocked_techs.insert(tech_id.clone());
        }
        state.empire.research.active_tech = Some(last_tech.clone());
        let last_cost = engine.db().tech(&last_tech).expect("Tech def").cost;
        state.empire.research.progress = last_cost - 1;

        let ron = ron::to_string(&state).expect("State serialisieren");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("State laden");

        let events = engine.execute(GameCommand::EndTurn).expect("Final Turn");
        assert!(events.iter().any(|e| matches!(
            e,
            GameEvent::GameEnded { result }
                if result.winner == engine.state().empire.id
                    && result.kind == VictoryKind::Technology
        )));
        assert!(engine.state().game_result.is_some());

        // Nach Spielende ist EndTurn gesperrt.
        assert!(matches!(
            engine.execute(GameCommand::EndTurn),
            Err(GameError::InvalidCommand(_))
        ));
    }

    #[test]
    fn ai_personalities_and_adaptive_counter_shipbuilding_work() {
        use super::{
            analyze_enemy_counter_doctrine, counter_ship_bonuses, AiPersonality, CounterDoctrine,
        };
        use crate::{EmpireId, RaceId};

        assert_eq!(
            AiPersonality::for_empire(EmpireId(1), Some(&RaceId("aetherians".to_string()))),
            AiPersonality::Technocrat
        );
        assert_eq!(
            AiPersonality::for_empire(EmpireId(2), Some(&RaceId("torvaks".to_string()))),
            AiPersonality::Conqueror
        );
        assert!(
            AiPersonality::Conqueror.target_fleet_count()
                > AiPersonality::Technocrat.target_fleet_count()
        );

        let engine = GameEngine::new(42).expect("engine");
        let mut st = engine.state().clone();
        // Hohe Schilde beim Spieler -> KI wählt ShieldBreaker
        for f in &mut st.fleets {
            if f.owner == st.empire.id {
                for s in &mut f.ships {
                    s.shields = 24;
                    s.attack = 6;
                }
            }
        }
        let doc = analyze_enemy_counter_doctrine(&st, EmpireId(1));
        assert_eq!(doc, CounterDoctrine::ShieldBreaker);
        assert!(counter_ship_bonuses(doc).0 >= 4);

        // Hoher Angriff beim Spieler -> KI wählt PointDefenseArmor
        for f in &mut st.fleets {
            if f.owner == st.empire.id {
                for s in &mut f.ships {
                    s.shields = 2;
                    s.attack = 28;
                }
            }
        }
        let doc2 = analyze_enemy_counter_doctrine(&st, EmpireId(1));
        assert_eq!(doc2, CounterDoctrine::PointDefenseArmor);
        assert!(counter_ship_bonuses(doc2).2 >= 5);
    }

    #[test]
    fn easy_difficulty_ai_does_not_attack_player_unprovoked() {
        use crate::{
            ai::generate_ai_commands,
            config::{Difficulty, GalaxySize, GameConfig},
            diplomacy::DiplomaticStance,
            fleet::FleetStatus,
        };

        let cfg = GameConfig {
            galaxy_size: GalaxySize::Small,
            ai_count: 1,
            difficulty: Difficulty::Easy,
            seed: Some(77),
            ..GameConfig::default()
        };
        let engine = GameEngine::from_config(&cfg).expect("Easy Engine");
        let mut st = engine.state().clone();
        st.turn = 150;
        let player_home_sys = st.colonies[0].system_id;
        // KI-Kampfflotte direkt in den Spieler-Heimat-Orbit setzen (Frieden/Neutral)
        if let Some(ai_fleet) = st.fleets.iter_mut().find(|f| f.owner == AI_EMPIRE_ID) {
            ai_fleet.status = FleetStatus::Orbiting(player_home_sys);
            for s in &mut ai_fleet.ships {
                s.attack = 10;
            }
        }
        let cmds_peace = generate_ai_commands(&st, engine.db(), AI_EMPIRE_ID);
        assert!(
            !cmds_peace.iter().any(|c| matches!(
                c,
                GameCommand::BombardColony { .. } | GameCommand::InvadeColony { .. }
            )),
            "Auf Schwierigkeit Leicht darf die KI ohne Krieg nicht bombardieren/invadieren"
        );

        // Im aktiven Krieg darf die KI sich wehren / bombardieren
        if let Some(rel) = st.relations.iter_mut().find(|r| r.empire_id == AI_EMPIRE_ID) {
            rel.stance = DiplomaticStance::War;
        }
        let cmds_war = generate_ai_commands(&st, engine.db(), AI_EMPIRE_ID);
        assert!(
            cmds_war.iter().any(|c| matches!(
                c,
                GameCommand::BombardColony { .. } | GameCommand::InvadeColony { .. }
            )),
            "Im aktiven Krieg muss die KI auch auf Leicht reagieren können"
        );
    }

    #[test]
    fn eight_player_setup_spawns_seven_distinct_ai_empires() {
        use crate::config::{GalaxySize, GameConfig, MAX_AI_COUNT};

        assert_eq!(MAX_AI_COUNT, 7);
        let cfg = GameConfig {
            galaxy_size: GalaxySize::Large,
            ai_count: 7,
            seed: Some(123),
            ..GameConfig::default()
        };
        let engine = GameEngine::from_config(&cfg).expect("8-Spieler-Galaxie");
        assert_eq!(engine.state().ai_empires.len(), 7);
    }
}
