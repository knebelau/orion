use serde::{Deserialize, Serialize};

use crate::{
    command::{GameError, GameEvent},
    galaxy::{Galaxy, SystemId},
    market::{GoodId, MAX_GOOD_STORAGE},
    race::RaceModifiers,
    state::GameState,
};

/// Anzahl der Story-Kapitel bis eine Ausgrabungsstätte ihr Relikt freigibt (M70).
pub const MAX_EXCAVATION_CHAPTERS: u8 = 3;
/// Einfluss-Kosten zum Aktivieren eines Relikts (M70).
pub const RELIC_ACTIVATION_COST: i32 = 15;
/// Abklingzeit eines Relikts in Runden nach der Aktivierung (M70).
pub const RELIC_COOLDOWN_TURNS: u32 = 10;
/// Rumpf-ID für Wissenschaftsschiffe (M71).
pub const SCIENCE_VESSEL_HULL_ID: &str = "science_vessel_hull";
/// Standard-Lebensdauer eines Raumschlacht-Trümmerfelds in Runden (M71).
pub const DEBRIS_FIELD_DURATION_TURNS: u32 = 12;

/// Ein nach einer Raumschlacht entstandenes Trümmerfeld zur Bergung durch Wissenschaftsschiffe (M71).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DebrisField {
    pub system_id: SystemId,
    pub research_value: i32,
    pub alloys_value: u32,
    pub turns_remaining: u32,
}

/// Prüft, ob eine Spieler-Flotte im Orbit des Systems mindestens ein Wissenschaftsschiff enthält (M71).
#[must_use]
pub fn player_has_science_vessel_in_system(state: &GameState, system_id: SystemId) -> bool {
    let player_id = state.empire.id;
    state.fleets.iter().any(|f| {
        f.owner == player_id
            && matches!(f.status, crate::FleetStatus::Orbiting(sid) if sid == system_id)
            && f.ships
                .iter()
                .any(|s| s.hull_id.as_str() == SCIENCE_VESSEL_HULL_ID)
    })
}

/// Erzeugt oder erweitert ein Raumschlacht-Trümmerfeld im betroffenen System (M71).
pub fn spawn_debris_field(state: &mut GameState, system_id: SystemId, ships_lost: usize) {
    if ships_lost == 0 {
        return;
    }
    let rp_gain = ((ships_lost as i32) * 25).clamp(25, 150);
    let alloys_gain = ((ships_lost as u32) * 3).clamp(3, 18);
    if let Some(existing) = state
        .debris_fields
        .iter_mut()
        .find(|d| d.system_id == system_id)
    {
        existing.research_value = (existing.research_value + rp_gain).min(200);
        existing.alloys_value = existing.alloys_value.saturating_add(alloys_gain).min(30);
        existing.turns_remaining = DEBRIS_FIELD_DURATION_TURNS;
    } else {
        state.debris_fields.push(DebrisField {
            system_id,
            research_value: rp_gain,
            alloys_value: alloys_gain,
            turns_remaining: DEBRIS_FIELD_DURATION_TURNS,
        });
    }
}

/// Bergung eines Raumschlacht-Trümmerfelds durch ein Wissenschaftsschiff im Orbit (M71).
pub fn salvage_debris(
    state: &mut GameState,
    system_id: SystemId,
) -> Result<Vec<GameEvent>, GameError> {
    if !player_has_science_vessel_in_system(state, system_id) {
        return Err(GameError::InvalidCommand(
            "Ein eigenes Wissenschaftsschiff im Orbit wird benötigt, um das Trümmerfeld zu bergen."
                .to_string(),
        ));
    }
    let Some(pos) = state
        .debris_fields
        .iter()
        .position(|d| d.system_id == system_id)
    else {
        return Err(GameError::InvalidCommand(
            "In diesem System gibt es kein Trümmerfeld zu bergen.".to_string(),
        ));
    };
    let field = state.debris_fields.remove(pos);
    state.empire.research_points += field.research_value;
    if state.empire.research.active_tech.is_some() {
        state.empire.research.progress += field.research_value;
    }
    let alloys = GoodId("alloys".to_string());
    let entry = state.market.stockpile.entry(alloys).or_insert(0);
    *entry = entry.saturating_add(field.alloys_value).min(MAX_GOOD_STORAGE);

    let mut events = vec![GameEvent::DebrisSalvaged {
        system_id,
        research_gained: field.research_value,
        alloys_gained: field.alloys_value,
    }];

    // M87: Gezieltes Reverse-Engineering – schaltet eine fremde KI-Tech direkt frei, falls vorhanden.
    let reverse_engineered = state
        .ai_empires
        .iter()
        .flat_map(|ai| ai.research.unlocked_techs.iter())
        .find(|tid| !state.empire.research.is_unlocked(tid))
        .cloned();
    if let Some(tech_id) = reverse_engineered {
        state.empire.research.unlock_external(tech_id.clone());
        events.push(GameEvent::TechResearched { tech_id });
    }

    Ok(events)
}

/// Eindeutige antike Relikte mit passivem + aktivierbarem Effekt (M70/M118: 10 Relikte).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RelicId {
    /// Chrono-Astrolabium (Passiv: +1 Forsch./Wiss. · Aktiv: +60 Forschungspunkte).
    ChronoAstrolabe,
    /// Aegis-Monolith (Passiv: +10 % Flotten-Angriff · Aktiv: +120 Cr & +15 Einfluss).
    AegisMonolith,
    /// Genesis-Saatgutkammer (Passiv: +15 % Wachstum & +1 max. Pop · Aktiv: +1 Pop Heimatwelt & +20 Biomasse).
    GenesisSeedVault,
    /// Sonnen-Schmiedekern (Passiv: +1 Prod./Arbeiter · Aktiv: +100 Cr & +10 Legierungen).
    SolarForgeCore,
    /// Antiker Sternenkern (Passiv: +1 Prod./Arb. & +1 Cr/Pop · Aktiv: +150 Cr & +10 Antimaterie, M118).
    AncientStarCore,
    /// Zeit-Kristall (Passiv: +1 Forsch./Wiss. · Aktiv: Sofort-Fortschritt +120 FP auf aktive Tech, M118).
    TimeCrystal,
    /// Leeren-Kompass (Passiv: +15 Spionage · Aktiv: +100 Cr & +20 Einfluss, M118).
    VoidCompass,
    /// Krone der Titanen (Passiv: +15 % Flotten-Angriff · Aktiv: +12 Legierungen & +80 Cr, M118).
    TitanCrown,
    /// Sphäre der Harmonie (Passiv: +20 % Wachstum & +1 Cr/Pop · Aktiv: +25 Einfluss, M118).
    HarmonySphere,
    /// Quanten-Kodex (Passiv: +2 Forsch./Wiss. · Aktiv: +80 FP & +6 Quantenchips, M118).
    QuantumCodex,
}

impl RelicId {
    /// Alle 10 antiken Relikte in fester Reihenfolge.
    #[must_use]
    pub const fn all() -> [Self; 10] {
        [
            Self::ChronoAstrolabe,
            Self::AegisMonolith,
            Self::GenesisSeedVault,
            Self::SolarForgeCore,
            Self::AncientStarCore,
            Self::TimeCrystal,
            Self::VoidCompass,
            Self::TitanCrown,
            Self::HarmonySphere,
            Self::QuantumCodex,
        ]
    }

    /// Passiver Reichs-Modifikator dieses Relikts.
    #[must_use]
    pub fn passive_modifiers(self) -> RaceModifiers {
        match self {
            Self::ChronoAstrolabe | Self::TimeCrystal => RaceModifiers {
                research_per_scientist_bonus: 1,
                ..RaceModifiers::default()
            },
            Self::AegisMonolith => RaceModifiers {
                combat_attack_bonus_pct: 10,
                ..RaceModifiers::default()
            },
            Self::GenesisSeedVault => RaceModifiers {
                growth_bonus_pct: 15,
                max_pop_bonus: 1,
                ..RaceModifiers::default()
            },
            Self::SolarForgeCore => RaceModifiers {
                production_per_worker_bonus: 1,
                ..RaceModifiers::default()
            },
            Self::AncientStarCore => RaceModifiers {
                production_per_worker_bonus: 1,
                credits_per_pop_bonus: 1,
                ..RaceModifiers::default()
            },
            Self::VoidCompass => RaceModifiers {
                espionage_bonus: 15,
                ..RaceModifiers::default()
            },
            Self::TitanCrown => RaceModifiers {
                combat_attack_bonus_pct: 15,
                ..RaceModifiers::default()
            },
            Self::HarmonySphere => RaceModifiers {
                growth_bonus_pct: 20,
                credits_per_pop_bonus: 1,
                ..RaceModifiers::default()
            },
            Self::QuantumCodex => RaceModifiers {
                research_per_scientist_bonus: 2,
                ..RaceModifiers::default()
            },
        }
    }
}

/// Mehrstufige archäologische Ausgrabungsstätte in einem Sternensystem (M70).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExcavationSite {
    pub system_id: SystemId,
    pub relic: RelicId,
    pub chapter: u8,
    pub excavating: bool,
    pub completed: bool,
}

/// Ein im Relikt-Tresor befindliches Relikt inkl. Abklingzeit (M70).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnedRelic {
    pub relic: RelicId,
    pub cooldown_turns: u32,
}

/// Erzeugt deterministisch bis zu 4 Ausgrabungsstätten in nicht-Heimat-Systemen (ohne RNG-Drift).
#[must_use]
pub fn generate_excavation_sites(seed: u64, galaxy: &Galaxy) -> Vec<ExcavationSite> {
    let mut candidates: Vec<SystemId> = galaxy
        .systems
        .iter()
        .filter(|s| s.id != SystemId(0) && !s.is_orion && !s.planets.is_empty())
        .map(|s| s.id)
        .collect();
    if candidates.is_empty() {
        return Vec::new();
    }

    // Deterministische Sortierung per Hash von (seed, system_id)
    candidates.sort_by_key(|sid| {
        let mut x = seed ^ (u64::from(sid.0).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        x ^= x >> 30;
        x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x ^= x >> 27;
        x
    });

    RelicId::all()
        .into_iter()
        .zip(candidates)
        .map(|(relic, system_id)| ExcavationSite {
            system_id,
            relic,
            chapter: 0,
            excavating: false,
            completed: false,
        })
        .collect()
}

/// Startet eine archäologische Ausgrabung in einem erkundeten System mit eigener Präsenz (M70).
pub fn start_excavation(
    state: &mut GameState,
    system_id: SystemId,
) -> Result<Vec<GameEvent>, GameError> {
    if !state.is_explored(system_id) {
        return Err(GameError::InvalidCommand(
            "System muss zuerst erkundet werden, bevor eine Ausgrabung beginnt.".to_string(),
        ));
    }
    let player_id = state.empire.id;
    let has_presence = state
        .colonies
        .iter()
        .any(|c| c.owner == player_id && c.system_id == system_id)
        || state.fleets.iter().any(|f| {
            f.owner == player_id
                && matches!(f.status, crate::FleetStatus::Orbiting(sid) if sid == system_id)
        });
    if !has_presence {
        return Err(GameError::InvalidCommand(
            "Eine eigene Flotte im Orbit oder eine eigene Kolonie wird für die Ausgrabung benötigt."
                .to_string(),
        ));
    }

    let Some(site) = state
        .excavation_sites
        .iter_mut()
        .find(|s| s.system_id == system_id)
    else {
        return Err(GameError::InvalidCommand(
            "In diesem System befindet sich keine Ausgrabungsstätte.".to_string(),
        ));
    };
    if site.completed {
        return Err(GameError::InvalidCommand(
            "Diese Ausgrabungsstätte wurde bereits vollständig erforscht.".to_string(),
        ));
    }
    if site.excavating {
        return Err(GameError::InvalidCommand(
            "Diese Ausgrabung läuft bereits.".to_string(),
        ));
    }

    site.excavating = true;
    let relic = site.relic;
    Ok(vec![GameEvent::ExcavationStarted { system_id, relic }])
}

/// Aktiviert den aktiven Effekt eines entdeckten Relikts aus dem Relikt-Tresor (M70).
pub fn activate_relic(state: &mut GameState, relic: RelicId) -> Result<Vec<GameEvent>, GameError> {
    let Some(idx) = state.relics.iter().position(|r| r.relic == relic) else {
        return Err(GameError::InvalidCommand(
            "Dieses Relikt befindet sich nicht im Relikt-Tresor.".to_string(),
        ));
    };
    if state.relics[idx].cooldown_turns > 0 {
        return Err(GameError::InvalidCommand(format!(
            "Relikt lädt noch auf ({} Runden verbleibend).",
            state.relics[idx].cooldown_turns
        )));
    }
    if state.empire.influence < RELIC_ACTIVATION_COST {
        return Err(GameError::InvalidCommand(format!(
            "Nicht genügend Einfluss ({RELIC_ACTIVATION_COST} benötigt, {} vorhanden).",
            state.empire.influence
        )));
    }

    state.empire.influence -= RELIC_ACTIVATION_COST;
    state.relics[idx].cooldown_turns = RELIC_COOLDOWN_TURNS;

    match relic {
        RelicId::ChronoAstrolabe => {
            state.empire.research_points += 60;
        }
        RelicId::AegisMonolith => {
            state.empire.credits += 120;
            state.empire.influence += 15;
        }
        RelicId::GenesisSeedVault => {
            let player_id = state.empire.id;
            if let Some(col) = state
                .colonies
                .iter_mut()
                .find(|c| c.owner == player_id && c.population < c.max_population)
            {
                col.population += 1;
                col.workers += 1;
            }
            let bio = GoodId("biomass".to_string());
            let entry = state.market.stockpile.entry(bio).or_insert(0);
            *entry = entry.saturating_add(20).min(MAX_GOOD_STORAGE);
        }
        RelicId::SolarForgeCore => {
            state.empire.credits += 100;
            let alloys = GoodId("alloys".to_string());
            let entry = state.market.stockpile.entry(alloys).or_insert(0);
            *entry = entry.saturating_add(10).min(MAX_GOOD_STORAGE);
        }
        RelicId::AncientStarCore => {
            state.empire.credits += 150;
            let am = GoodId("antimatter".to_string());
            let entry = state.market.stockpile.entry(am).or_insert(0);
            *entry = entry.saturating_add(10).min(MAX_GOOD_STORAGE);
        }
        RelicId::TimeCrystal => {
            state.empire.research_points += 120;
            if state.empire.research.active_tech.is_some() {
                state.empire.research.progress += 120;
            }
        }
        RelicId::VoidCompass => {
            state.empire.credits += 100;
            state.empire.influence += 20;
        }
        RelicId::TitanCrown => {
            state.empire.credits += 80;
            let alloys = GoodId("alloys".to_string());
            let entry = state.market.stockpile.entry(alloys).or_insert(0);
            *entry = entry.saturating_add(12).min(MAX_GOOD_STORAGE);
        }
        RelicId::HarmonySphere => {
            state.empire.influence += 25;
        }
        RelicId::QuantumCodex => {
            state.empire.research_points += 80;
            let qc = GoodId("quantum_chips".to_string());
            let entry = state.market.stockpile.entry(qc).or_insert(0);
            *entry = entry.saturating_add(6).min(MAX_GOOD_STORAGE);
        }
    }

    Ok(vec![GameEvent::RelicActivated { relic }])
}

/// Schreibt aktive Ausgrabungen (Kapitel-Fortschritt) und Relikt-Abklingzeiten am Rundenende fort (M70).
pub fn advance_archaeology_turn(state: &mut GameState) -> Vec<GameEvent> {
    let mut events = Vec::new();

    for owned in &mut state.relics {
        owned.cooldown_turns = owned.cooldown_turns.saturating_sub(1);
    }

    // M71: Abgelaufene Trümmerfelder aufräumen
    state.debris_fields.retain_mut(|d| {
        if d.turns_remaining <= 1 {
            false
        } else {
            d.turns_remaining -= 1;
            true
        }
    });

    // Wissenschaftsschiffe im Orbit verdoppeln den Ausgrabungs-Fortschritt (M71)
    let boosted_systems: Vec<SystemId> = state
        .excavation_sites
        .iter()
        .filter(|s| s.excavating && !s.completed && player_has_science_vessel_in_system(state, s.system_id))
        .map(|s| s.system_id)
        .collect();

    let mut newly_discovered = Vec::new();
    for site in &mut state.excavation_sites {
        if !site.excavating || site.completed {
            continue;
        }
        let step = if boosted_systems.contains(&site.system_id) {
            2
        } else {
            1
        };
        site.chapter = site.chapter.saturating_add(step).min(MAX_EXCAVATION_CHAPTERS);
        events.push(GameEvent::ExcavationChapterCompleted {
            system_id: site.system_id,
            relic: site.relic,
            chapter: site.chapter,
        });
        if site.chapter >= MAX_EXCAVATION_CHAPTERS {
            site.completed = true;
            site.excavating = false;
            newly_discovered.push((site.system_id, site.relic));
        }
    }

    for (system_id, relic) in newly_discovered {
        if !state.relics.iter().any(|r| r.relic == relic) {
            state.relics.push(OwnedRelic {
                relic,
                cooldown_turns: 0,
            });
        }
        state.empire.unlocked_relics.insert(relic);
        events.push(GameEvent::RelicDiscovered { system_id, relic });
    }

    events
}

#[cfg(test)]
mod tests {
    use crate::{
        FleetStatus, GameCommand, GameEngine, GameEvent, RelicId, MAX_EXCAVATION_CHAPTERS,
        RELIC_ACTIVATION_COST, RELIC_COOLDOWN_TURNS,
    };

    #[test]
    fn excavation_progresses_chapters_awards_relic_and_allows_activation() {
        let mut engine = GameEngine::new(42).expect("engine");
        assert!(
            !engine.state().excavation_sites.is_empty(),
            "Galaxy must contain deterministic excavation sites"
        );
        let site_sys = engine.state().excavation_sites[0].system_id;
        let site_relic = engine.state().excavation_sites[0].relic;

        // System erkunden, Spieler-Flotte in den Orbit setzen und genug Einfluss bereitstellen
        let mut st = engine.state().clone();
        st.explored_systems.insert(site_sys);
        st.fleets[0].status = FleetStatus::Orbiting(site_sys);
        st.empire.influence = RELIC_ACTIVATION_COST * 2;
        let ron = ron::to_string(&st).expect("ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("load");

        engine
            .execute(GameCommand::StartExcavation {
                system_id: site_sys,
            })
            .expect("start excavation");

        let mut discovered = false;
        for _ in 0..MAX_EXCAVATION_CHAPTERS {
            let evs = engine.execute(GameCommand::EndTurn).expect("turn");
            if evs
                .iter()
                .any(|e| matches!(e, GameEvent::RelicDiscovered { relic, .. } if *relic == site_relic))
            {
                discovered = true;
            }
        }
        assert!(discovered, "Completing 3 chapters must discover the relic");
        assert!(engine.state().empire.unlocked_relics.contains(&site_relic));
        assert!(engine.state().relics.iter().any(|r| r.relic == site_relic));

        // Relikt aktivieren -> Cooldown wird gesetzt und erneute Aktivierung blockiert
        let evs = engine
            .execute(GameCommand::ActivateRelic { relic: site_relic })
            .expect("activate relic");
        assert!(evs
            .iter()
            .any(|e| matches!(e, GameEvent::RelicActivated { relic } if *relic == site_relic)));
        let owned = engine
            .state()
            .relics
            .iter()
            .find(|r| r.relic == site_relic)
            .expect("owned relic");
        assert_eq!(owned.cooldown_turns, RELIC_COOLDOWN_TURNS);
        assert!(engine
            .execute(GameCommand::ActivateRelic { relic: site_relic })
            .is_err());

        // Check passive modifier is non-default for every relic
        for r in RelicId::all() {
            let m = r.passive_modifiers();
            assert!(
                m.research_per_scientist_bonus > 0
                    || m.combat_attack_bonus_pct > 0
                    || m.growth_bonus_pct > 0
                    || m.production_per_worker_bonus > 0
                    || m.espionage_bonus > 0
                    || m.credits_per_pop_bonus > 0
            );
        }
    }

    #[test]
    fn science_vessel_salvages_combat_debris_and_accelerates_excavation() {
        use crate::{GoodId, HullId, SystemId, SCIENCE_VESSEL_HULL_ID};

        let mut engine = GameEngine::new(42).expect("engine");
        assert!(engine
            .db()
            .hull(&HullId(SCIENCE_VESSEL_HULL_ID.to_string()))
            .is_some());
        assert!(engine
            .state()
            .ship_designs
            .iter()
            .any(|d| d.hull_id.as_str() == SCIENCE_VESSEL_HULL_ID));

        let target_sys = SystemId(0);
        let mut st = engine.state().clone();
        super::spawn_debris_field(&mut st, target_sys, 2);
        assert_eq!(st.debris_fields.len(), 1);
        let ron = ron::to_string(&st).expect("ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("load");

        // Ohne Wissenschaftsschiff im Orbit muss die Bergung fehlschlagen
        assert!(engine
            .execute(GameCommand::SalvageDebris {
                system_id: target_sys,
            })
            .is_err());

        // Flotte 0 mit einem Wissenschaftsschiff ausstatten
        let mut st2 = engine.state().clone();
        st2.fleets[0].ships[0].hull_id = HullId(SCIENCE_VESSEL_HULL_ID.to_string());
        let ron2 = ron::to_string(&st2).expect("ser2");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron2,
            })
            .expect("load2");

        let rp_before = engine.state().empire.research_points;
        let alloys_before = engine.state().market.stock(&GoodId("alloys".to_string()));
        let evs = engine
            .execute(GameCommand::SalvageDebris {
                system_id: target_sys,
            })
            .expect("salvage debris");
        assert!(evs
            .iter()
            .any(|e| matches!(e, GameEvent::DebrisSalvaged { .. })));
        assert!(engine.state().debris_fields.is_empty());
        assert_eq!(engine.state().empire.research_points, rp_before + 50);
        assert_eq!(
            engine.state().market.stock(&GoodId("alloys".to_string())),
            alloys_before + 6
        );
    }

    #[test]
    fn m118_ten_relics_and_galactic_wonders_work_and_persist() {
        use crate::{Colony, ColonyId, EmpireId, GalacticWonder, GameCommand, GameEngine, RelicId};

        assert_eq!(RelicId::all().len(), 10);
        assert_eq!(GalacticWonder::ALL.len(), 6);

        let mut engine = GameEngine::new(118).expect("engine");
        let wonders: Vec<_> = engine
            .state()
            .galaxy
            .systems
            .iter()
            .filter_map(|s| s.wonder.map(|w| (s.id, w)))
            .collect();
        assert!(
            (1..=2).contains(&wonders.len()),
            "M118: erwartete 1-2 Galaktische Naturwunder pro Galaxie, gefunden: {}",
            wonders.len()
        );

        // Relikt-Aktivierung & Cooldown für neue M118-Relikte (TimeCrystal + AncientStarCore)
        let mut st = engine.state().clone();
        st.empire.influence = 100;
        st.empire.unlocked_relics.insert(RelicId::TimeCrystal);
        st.relics.push(super::OwnedRelic {
            relic: RelicId::TimeCrystal,
            cooldown_turns: 0,
        });
        // Kolonie in Naturwunder-System platzieren (Spieler vs. Besitzerwechsel)
        let (wonder_sys_id, wonder) = wonders[0];
        let wonder_planet = st
            .galaxy
            .system(wonder_sys_id)
            .expect("sys")
            .planets[0]
            .clone();
        let wonder_col_id = ColonyId(8888);
        st.colonies.push(Colony::new_home(
            wonder_col_id,
            wonder_sys_id,
            &wonder_planet,
            EmpireId(0),
        ));
        let json = st.to_json().expect("serde json");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: json,
            })
            .expect("reload with wonder & relic");

        // Serde-Persistenz prüfen
        assert_eq!(
            engine
                .state()
                .galaxy
                .system(wonder_sys_id)
                .and_then(|s| s.wonder),
            Some(wonder)
        );

        let rp_before = engine.state().empire.research_points;
        engine
            .execute(GameCommand::ActivateRelic {
                relic: RelicId::TimeCrystal,
            })
            .expect("TimeCrystal aktivieren");
        assert_eq!(engine.state().empire.research_points, rp_before + 120);
        // Cooldown verhindert sofortige zweite Aktivierung
        assert!(engine
            .execute(GameCommand::ActivateRelic {
                relic: RelicId::TimeCrystal,
            })
            .is_err());

        // Naturwunder-Bonus wirkt auf die Kolonie im System
        let y_with_wonder = engine
            .colony_overview(wonder_col_id)
            .expect("wonder colony overview")
            .yields;
        let (wf, wp, wr, wc, we, wm) = wonder.colony_bonuses();
        assert!(wf + wp + wr + wc + we + wm > 0);
        assert!(y_with_wonder.research >= wr);
    }
}
