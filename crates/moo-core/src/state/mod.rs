mod queries;

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    colony::{Colony, ColonyId, ColonyYields, Empire, EmpireId, EmpireIncome},
    combat::{CombatReport, CombatReportId, GUARDIAN_EMPIRE_ID, PIRATE_EMPIRE_ID},
    config::{Difficulty, GameConfig},
    data::{GameDatabase, TechId},
    diplomacy::{CrisisState, DiplomaticRelation, TRADE_AGREEMENT_CREDITS_BONUS},
    espionage::{CouncilSession, EspionageState, SPY_UPKEEP},
    events::{ActiveEvent, EventId},
    fleet::{
        starter_ship_designs, Fleet, FleetId, FleetStatus, Ship, ShipDesign, ShipDesignId, ShipId,
        BASE_FUEL_RANGE, FUSION_POWER_RANGE_BONUS, NUCLEAR_DRIVE_RANGE_BONUS,
    },
    galaxy::{Biome, Galaxy, MineralRichness, PlanetId, SystemId, DEFAULT_SYSTEM_COUNT},
    leaders::{HiredLeader, LeaderAssignment},
    market::MarketState,
    megastructures::MegastructureInstance,
    race::{RaceModifiers, RaceSelection},
    tactical::TacticalBattle,
};

/// Imperiums-ID der ersten KI-Fraktion.
pub const AI_EMPIRE_ID: EmpireId = EmpireId(1);

const AI_FACTION_NAMES: &[&str] = &[
    "Zeta-Kollektiv",
    "Vega-Syndikat",
    "Krell-Imperium",
    "Lyra-Konklave",
    "Draconis-Dominion",
    "Cygnus-Föderation",
    "Altair-Hegemonie",
];

/// Art des Spielendes (Sieg- oder Niederlage-Bedingung).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VictoryKind {
    /// Eroberung: Alle gegnerischen Kolonien wurden vernichtet.
    Conquest,
    /// Technologie: Alle Technologien im Tech-Tree wurden erforscht.
    Technology,
    /// Diplomatie: Wahl zum Galaktischen Imperator im Galaktischen Rat.
    Diplomatic,
    /// Punktesieg: Höchster Gesamtwert bei Erreichen des Rundenlimits (M102).
    Score,
}

/// Sensorradius (in Galaxie-Koordinaten), in dem Nachbarsysteme bei Erkundung aufgedeckt (`Detected`) werden.
pub const BASE_DETECTION_RADIUS: f32 = 340.0;
/// Mindestanzahl direkt angrenzender Systeme, die beim Erkunden eines Sterns als `Detected` sichtbar werden.
pub const MIN_DETECTED_NEIGHBORS: usize = 3;
/// Aktive Sensorreichweite eigener Kolonien und Flotten zur Ortung fremder Flotten.
pub const BASE_SENSOR_RANGE: f32 = 280.0;

/// Sichtbarkeits-Status eines Sternensystems für ein Reich (M54: 3-stufiger Fog of War).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub enum ExplorationState {
    /// Komplett verborgen (wird auf der Galaxiekarte nicht angezeigt).
    #[default]
    Unknown,
    /// Position und Stern als mögliches Flugziel sichtbar, aber Planeten & Gegner unbekannt.
    Detected,
    /// System wurde besucht; Planeten und Daten sind dauerhaft bekannt.
    Explored,
}

/// Ergebnis einer abgeschlossenen Spielpartie.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameResult {
    pub winner: EmpireId,
    pub winner_name: String,
    pub kind: VictoryKind,
    pub turn: u32,
}

/// Kennzahlen eines einzelnen Reiches zu einem Runden-Zeitpunkt (M59: Imperiums-Chronik).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmpireTurnMetrics {
    pub empire_id: EmpireId,
    pub colonies: u32,
    pub population: u32,
    pub credits_per_turn: i32,
    pub research_per_turn: i32,
    pub fleet_power: u32,
}

/// Ein historischer Meilenstein in der Kampagnen-Chronik (M93).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChronicleEntry {
    pub turn: u32,
    pub headline: String,
    pub system_id: Option<SystemId>,
}

/// Rundenweiser Statistik-Schnappschuss aller Reiche für Verlaufsgraphen (M59).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TurnSnapshot {
    pub turn: u32,
    pub empires: Vec<EmpireTurnMetrics>,
}

/// Vollständiger, serialisierbarer Spielzustand von `moo-core`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    pub turn: u32,
    pub seed: u64,
    #[serde(default)]
    pub difficulty: Difficulty,
    pub rng_counter: u64,
    pub galaxy: Galaxy,
    pub empire: Empire,
    pub ai_empires: Vec<Empire>,
    pub colonies: Vec<Colony>,
    pub fleets: Vec<Fleet>,
    pub ship_designs: Vec<ShipDesign>,
    pub explored_systems: BTreeSet<SystemId>,
    #[serde(default)]
    pub detected_systems: BTreeSet<SystemId>,
    pub ai_explored_systems: BTreeMap<EmpireId, BTreeSet<SystemId>>,
    #[serde(default)]
    pub ai_detected_systems: BTreeMap<EmpireId, BTreeSet<SystemId>>,
    pub pending_events: Vec<ActiveEvent>,
    pub event_flags: BTreeSet<String>,
    pub triggered_events: BTreeSet<EventId>,
    pub combat_reports: Vec<CombatReport>,
    #[serde(default)]
    pub tactical_combat_enabled: bool,
    #[serde(default)]
    pub active_tactical_combat: Option<TacticalBattle>,
    #[serde(default)]
    pub bombarded_fleets_this_turn: BTreeSet<FleetId>,
    #[serde(default)]
    pub hired_leaders: Vec<HiredLeader>,
    #[serde(default)]
    pub espionage: EspionageState,
    #[serde(default)]
    pub active_council: Option<CouncilSession>,
    #[serde(default)]
    pub orion_defeated: bool,
    #[serde(default)]
    pub market: MarketState,
    #[serde(default)]
    pub megastructures: BTreeMap<SystemId, MegastructureInstance>,
    #[serde(default)]
    pub rally_fleets: BTreeSet<FleetId>,
    #[serde(default)]
    pub auto_explore_fleets: BTreeSet<FleetId>,
    #[serde(default)]
    pub standby_fleets: BTreeSet<FleetId>,
    #[serde(default)]
    pub fleet_routes: BTreeMap<FleetId, Vec<SystemId>>,
    #[serde(default)]
    pub history: Vec<TurnSnapshot>,
    /// Historische System-Zugehörigkeiten je Runde für den Galaxie-Zeitraffer (M93).
    #[serde(default)]
    pub territory_history: Vec<(u32, Vec<(SystemId, EmpireId)>)>,
    /// Kampagnen-Chronik großer Schlachten, Gründungen & Wunder (M93).
    #[serde(default)]
    pub chronicle: Vec<ChronicleEntry>,
    /// Archäologische Ausgrabungsstätten in der Galaxie (M70).
    #[serde(default)]
    pub excavation_sites: Vec<crate::archaeology::ExcavationSite>,
    /// Entdeckte antike Relikte im Relikt-Tresor des Spielers (M70).
    #[serde(default)]
    pub relics: Vec<crate::archaeology::OwnedRelic>,
    /// Raumschlacht-Trümmerfelder zur Bergung durch Wissenschaftsschiffe (M71).
    #[serde(default)]
    pub debris_fields: Vec<crate::archaeology::DebrisField>,
    /// Aktive galaxisweite Gesetze der Galaktischen Gemeinschaft (M73).
    #[serde(default)]
    pub active_resolutions: BTreeSet<crate::politics::GalacticResolution>,
    /// Abklingzeit in Runden für die nächste Föderations-Flotte (M73).
    #[serde(default)]
    pub federation_fleet_cooldown: u32,
    #[serde(default)]
    pub crisis: CrisisState,
    /// Zustand der dynamischen Mid-Game-Krise (M74).
    #[serde(default)]
    pub midgame_crisis: crate::diplomacy::MidGameCrisisState,
    /// Zustand des erwachenden Vorläufer-Reichs (M74).
    #[serde(default)]
    pub precursor: crate::diplomacy::PrecursorState,
    /// Systeme mit aktivem Subraum-Blockierer (M83).
    #[serde(default)]
    pub snared_systems: BTreeSet<SystemId>,
    /// Blockierte Kolonien (Handelsrouten & Markt-Zugang gekappt, M99).
    #[serde(default)]
    pub blockaded_colonies: BTreeSet<ColonyId>,
    /// Konfigurierte Endgame-Krisen-Stärke (M102).
    #[serde(default)]
    pub crisis_strength: crate::config::CrisisStrength,
    /// Optionales Rundenlimit für den Punktesieg (M102).
    #[serde(default)]
    pub turn_limit: Option<u32>,
    /// Endlos-Modus nach Klick auf „Weiterspielen“ nach Sieg (M102).
    #[serde(default)]
    pub endless_mode: bool,
    /// Erlaubt „1 Runde zurück“ über Rolling-Autosaves (M138).
    #[serde(default = "crate::config::default_allow_turn_undo")]
    pub allow_turn_undo: bool,
    /// Versorgungs-Außenposten des Spielers an unbesiedelten Systemen (erweitert Treibstoff-Reichweite, M105).
    #[serde(default)]
    pub outposts: BTreeSet<SystemId>,
    pub relations: Vec<DiplomaticRelation>,
    pub game_result: Option<GameResult>,
    pub next_colony_id: u32,
    pub next_fleet_id: u32,
    pub next_ship_id: u32,
    pub next_design_id: u32,
    pub next_active_event_id: u32,
    pub next_combat_report_id: u32,
}

impl GameState {
    /// Erzeugt den initialen Spielzustand für den angegebenen deterministischen Seed.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self::with_system_count(seed, DEFAULT_SYSTEM_COUNT)
    }

    /// Erzeugt einen neuen Spielzustand mit einer definierten Anzahl an Sternensystemen,
    /// einer initialen Heimatkolonie und den Startflotten im Heimatsystem.
    #[must_use]
    pub fn with_system_count(seed: u64, system_count: usize) -> Self {
        let config = GameConfig {
            seed: Some(seed),
            custom_system_count: Some(system_count),
            ..GameConfig::default()
        };
        Self::from_config(&config)
    }

    /// Erzeugt einen neuen Spielzustand entsprechend einer `GameConfig`
    /// (ohne Völker-Traits aus der Datenbank – für Basis-Tests).
    #[must_use]
    pub fn from_config(config: &GameConfig) -> Self {
        Self::build_from_config(config, None)
    }

    /// Erzeugt einen neuen Spielzustand entsprechend einer `GameConfig` inkl. Völker- & Trait-Boni.
    #[must_use]
    pub fn from_config_with_db(config: &GameConfig, db: &GameDatabase) -> Self {
        Self::build_from_config(config, Some(db))
    }

    fn build_from_config(config: &GameConfig, db: Option<&GameDatabase>) -> Self {
        let seed = config.resolved_seed();
        let system_count = config.effective_system_count();
        let galaxy = Galaxy::generate_with_options(
            seed,
            system_count,
            config.hyperlane_mode,
            config.galaxy_shape,
        );
        let mut empire = Empire::new_player();
        empire.credits = config.difficulty.player_starting_credits();
        empire.ethic = config.ethic;
        empire.emblem = config.emblem;

        // Spieler-Volk & Traits anwenden, wenn eine GameDatabase übergeben wurde.
        if let Some(database) = db {
            match &config.player_race {
                RaceSelection::Preset(race_id) => {
                    if let Some(race) = database.race(race_id) {
                        empire.name = race.name.clone();
                        empire.race_id = Some(race.id.clone());
                        empire.traits = race.traits.clone();
                        empire.modifiers =
                            RaceModifiers::from_traits(&race.traits, &database.traits);
                    }
                }
                RaceSelection::Custom { name, traits } => {
                    let trimmed = name.trim();
                    if !trimmed.is_empty() {
                        empire.name = trimmed.to_string();
                    }
                    empire.race_id = None;
                    empire.traits = traits.clone();
                    empire.modifiers = RaceModifiers::from_traits(traits, &database.traits);
                }
            }
        }

        let mut colonies = Vec::new();
        let mut fleets = Vec::new();
        let mut explored_systems = BTreeSet::new();
        let mut ai_empires = Vec::new();
        let mut ai_explored_systems = BTreeMap::new();
        let mut next_colony_id = 1_u32;
        let mut next_fleet_id = 1_u32;
        let mut next_ship_id = 1_u32;
        let mut occupied_home_systems: Vec<(SystemId, f32, f32)> = Vec::new();

        // Heimatkolonie & Startflotten in System 0 anlegen.
        if let Some(home_system) = galaxy.systems.first() {
            explored_systems.insert(home_system.id);
            occupied_home_systems.push((home_system.id, home_system.x, home_system.y));

            let home_planet = home_system
                .planets
                .iter()
                .find(|p| p.biome == Biome::Terran)
                .or_else(|| home_system.planets.first());

            if let Some(planet) = home_planet {
                let mut home_colony = Colony::new_home(
                    ColonyId(next_colony_id),
                    home_system.id,
                    planet,
                    empire.id,
                );
                home_colony.apply_max_pop_bonus(empire.modifiers.max_pop_bonus);
                colonies.push(home_colony);
                next_colony_id += 1;
            }

            fleets.push(Fleet {
                id: FleetId(next_fleet_id),
                owner: empire.id,
                name: "Aufklärer I".to_string(),
                ships: vec![Ship::new_scout(ShipId(next_ship_id))],
                status: FleetStatus::Orbiting(home_system.id),
            });
            next_fleet_id += 1;
            next_ship_id += 1;

            fleets.push(Fleet {
                id: FleetId(next_fleet_id),
                owner: empire.id,
                name: "Kolonieflotte I".to_string(),
                ships: vec![Ship::new_colony_ship(ShipId(next_ship_id))],
                status: FleetStatus::Orbiting(home_system.id),
            });
            next_fleet_id += 1;
            next_ship_id += 1;

            // KI-Fraktionen mit größtmöglichem Abstand zu bereits belegten Heimatsystemen platzieren.
            for ai_idx in 0..config.ai_count {
                let candidate = galaxy
                    .systems
                    .iter()
                    .filter(|s| {
                        s.id.0 >= 2
                            && !s.is_orion
                            && !s.planets.is_empty()
                            && !occupied_home_systems.iter().any(|(id, _, _)| *id == s.id)
                    })
                    .max_by(|a, b| {
                        let min_dist = |sys: &crate::galaxy::StarSystem| -> f32 {
                            occupied_home_systems
                                .iter()
                                .map(|(_, hx, hy)| (sys.x - hx).hypot(sys.y - hy))
                                .fold(f32::INFINITY, f32::min)
                        };
                        min_dist(a).total_cmp(&min_dist(b))
                    });

                let Some(ai_sys) = candidate else {
                    break;
                };

                let ai_id = EmpireId((ai_idx as u32) + 1);
                let mut ai_empire = if let Some(database) = db {
                    let available_ai_races: Vec<_> = database
                        .races
                        .iter()
                        .filter(|r| empire.race_id.as_ref() != Some(&r.id))
                        .collect();
                    if let Some(ai_race) = available_ai_races.get(ai_idx) {
                        let mut e = Empire::new_ai(ai_id, &ai_race.name);
                        e.race_id = Some(ai_race.id.clone());
                        e.traits = ai_race.traits.clone();
                        e.modifiers = RaceModifiers::from_traits(&ai_race.traits, &database.traits);
                        e
                    } else {
                        let fallback = AI_FACTION_NAMES
                            .get(ai_idx)
                            .copied()
                            .unwrap_or("Sektor-Koalition");
                        Empire::new_ai(ai_id, fallback)
                    }
                } else {
                    let fallback = AI_FACTION_NAMES
                        .get(ai_idx)
                        .copied()
                        .unwrap_or("Sektor-Koalition");
                    Empire::new_ai(ai_id, fallback)
                };
                let ai_name = ai_empire.name.clone();
                ai_empire.credits = config.difficulty.ai_starting_credits();
                occupied_home_systems.push((ai_sys.id, ai_sys.x, ai_sys.y));

                let mut ai_seen = BTreeSet::new();
                ai_seen.insert(ai_sys.id);
                ai_explored_systems.insert(ai_empire.id, ai_seen);

                if let Some(ai_planet) = ai_sys.planets.first() {
                    let mut ai_colony = Colony::new_home(
                        ColonyId(next_colony_id),
                        ai_sys.id,
                        ai_planet,
                        ai_empire.id,
                    );
                    ai_colony.apply_max_pop_bonus(ai_empire.modifiers.max_pop_bonus);
                    colonies.push(ai_colony);
                    next_colony_id += 1;
                }

                let prefix = ai_name.split('-').next().unwrap_or(&ai_name);
                fleets.push(Fleet {
                    id: FleetId(next_fleet_id),
                    owner: ai_empire.id,
                    name: format!("{prefix}-Späher I"),
                    ships: vec![Ship::new_scout(ShipId(next_ship_id))],
                    status: FleetStatus::Orbiting(ai_sys.id),
                });
                next_fleet_id += 1;
                next_ship_id += 1;

                fleets.push(Fleet {
                    id: FleetId(next_fleet_id),
                    owner: ai_empire.id,
                    name: format!("{prefix}-Kolonieschiff I"),
                    ships: vec![Ship::new_colony_ship(ShipId(next_ship_id))],
                    status: FleetStatus::Orbiting(ai_sys.id),
                });
                next_fleet_id += 1;
                next_ship_id += 1;

                ai_empires.push(ai_empire);
            }
        }

        // Neutrale Piraten-/Wächter-Flotten in reichen Systemen (SystemId >= 2, keine Heimatsysteme) platzieren.
        let max_guardians = config.difficulty.max_pirate_guardians();
        let mut guardian_count = 0_usize;
        for system in &galaxy.systems {
            if system.is_orion {
                fleets.push(Fleet {
                    id: FleetId(next_fleet_id),
                    owner: GUARDIAN_EMPIRE_ID,
                    name: "Orion-Wächter".to_string(),
                    ships: vec![Ship::new_orion_guardian(ShipId(next_ship_id))],
                    status: FleetStatus::Orbiting(system.id),
                });
                next_fleet_id += 1;
                next_ship_id += 1;
                continue;
            }
            if system.id.0 < 2
                || occupied_home_systems.iter().any(|(id, _, _)| *id == system.id)
                || guardian_count >= max_guardians
            {
                continue;
            }
            let has_rich_planet = system.planets.iter().any(|p| {
                matches!(
                    p.minerals,
                    MineralRichness::Rich | MineralRichness::UltraRich
                )
            });
            if has_rich_planet {
                guardian_count += 1;
                let (g_name, g_ship) = if guardian_count == 2 && galaxy.systems.len() >= 24 {
                    (
                        "Kristall-Entität".to_string(),
                        Ship::new_crystal_entity(ShipId(next_ship_id)),
                    )
                } else if guardian_count == 3 && galaxy.systems.len() >= 30 {
                    (
                        "Leeren-Leviathan".to_string(),
                        Ship::new_void_leviathan(ShipId(next_ship_id)),
                    )
                } else {
                    (
                        format!("Piraten-Wächter {}", guardian_count),
                        Ship::new_pirate_raider(ShipId(next_ship_id)),
                    )
                };
                fleets.push(Fleet {
                    id: FleetId(next_fleet_id),
                    owner: PIRATE_EMPIRE_ID,
                    name: g_name,
                    ships: vec![g_ship],
                    status: FleetStatus::Orbiting(system.id),
                });
                next_fleet_id += 1;
                next_ship_id += 1;
            }
        }

        let ship_designs = starter_ship_designs();
        let next_design_id = (ship_designs.len() as u32) + 1;
        let relations = ai_empires
            .iter()
            .map(|ai| {
                let mut rel = DiplomaticRelation::new(ai.id);
                if empire.modifiers.repulsive || ai.modifiers.repulsive {
                    rel.trust -= 20;
                }
                rel
            })
            .collect();

        let excavation_sites = crate::archaeology::generate_excavation_sites(seed, &galaxy);
        let initial_chronicle = vec![ChronicleEntry {
            turn: 1,
            headline: format!("{} founded in the galaxy", empire.name),
            system_id: galaxy.systems.first().map(|s| s.id),
        }];
        let mut state = Self {
            turn: 1,
            seed,
            difficulty: config.difficulty,
            rng_counter: 0,
            galaxy,
            empire,
            ai_empires,
            colonies,
            fleets,
            ship_designs,
            explored_systems,
            detected_systems: BTreeSet::new(),
            ai_explored_systems,
            ai_detected_systems: BTreeMap::new(),
            pending_events: Vec::new(),
            event_flags: BTreeSet::new(),
            triggered_events: BTreeSet::new(),
            combat_reports: Vec::new(),
            tactical_combat_enabled: false,
            active_tactical_combat: None,
            bombarded_fleets_this_turn: BTreeSet::new(),
            hired_leaders: Vec::new(),
            espionage: EspionageState::default(),
            active_council: None,
            orion_defeated: false,
            market: MarketState::default(),
            megastructures: BTreeMap::new(),
            rally_fleets: BTreeSet::new(),
            auto_explore_fleets: BTreeSet::new(),
            standby_fleets: BTreeSet::new(),
            fleet_routes: BTreeMap::new(),
            history: Vec::new(),
            territory_history: Vec::new(),
            chronicle: initial_chronicle,
            excavation_sites,
            relics: Vec::new(),
            debris_fields: Vec::new(),
            active_resolutions: BTreeSet::new(),
            federation_fleet_cooldown: 0,
            crisis: CrisisState::default(),
            midgame_crisis: crate::diplomacy::MidGameCrisisState::default(),
            precursor: crate::diplomacy::PrecursorState::default(),
            snared_systems: BTreeSet::new(),
            blockaded_colonies: BTreeSet::new(),
            crisis_strength: config.crisis_strength,
            turn_limit: config.turn_limit,
            endless_mode: false,
            allow_turn_undo: config.allow_turn_undo,
            outposts: BTreeSet::new(),
            relations,
            game_result: None,
            next_colony_id,
            next_fleet_id,
            next_ship_id,
            next_design_id,
            next_active_event_id: 1,
            next_combat_report_id: 1,
        };

        // M54: Direkt angrenzende Systeme der Heimatsysteme als `Detected` initialisieren.
        let player_id = state.empire.id;
        let player_explored: Vec<SystemId> = state.explored_systems.iter().copied().collect();
        for sys_id in player_explored {
            state.detect_neighbors(player_id, sys_id);
        }
        let ai_starts: Vec<(EmpireId, Vec<SystemId>)> = state
            .ai_explored_systems
            .iter()
            .map(|(&id, set)| (id, set.iter().copied().collect()))
            .collect();
        for (ai_id, systems) in ai_starts {
            for sys_id in systems {
                state.detect_neighbors(ai_id, sys_id);
            }
        }

        state
    }

    /// Liefert ein Imperium (Spieler oder KI) anhand seiner `EmpireId`.
    #[must_use]
    pub fn empire_by_id(&self, id: EmpireId) -> Option<&Empire> {
        if self.empire.id == id {
            Some(&self.empire)
        } else {
            self.ai_empires.iter().find(|e| e.id == id)
        }
    }

    /// Liefert eine veränderliche Referenz auf ein Imperium (Spieler oder KI).
    pub fn empire_by_id_mut(&mut self, id: EmpireId) -> Option<&mut Empire> {
        if self.empire.id == id {
            Some(&mut self.empire)
        } else {
            self.ai_empires.iter_mut().find(|e| e.id == id)
        }
    }

    /// Liefert ein gespeichertes Schiffsdesign anhand seiner ID.
    #[must_use]
    pub fn ship_design(&self, id: ShipDesignId) -> Option<&ShipDesign> {
        self.ship_designs.iter().find(|d| d.id == id)
    }

    /// Liefert einen gespeicherten Kampfbericht anhand seiner ID.
    #[must_use]
    pub fn combat_report(&self, id: CombatReportId) -> Option<&CombatReport> {
        self.combat_reports.iter().find(|r| r.id == id)
    }

}

#[cfg(test)]
mod tests;
