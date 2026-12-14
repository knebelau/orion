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

    /// Prüft, ob mindestens ein offenes Pflicht-Event vorliegt, das `EndTurn` blockiert.
    #[must_use]
    pub fn has_blocking_events(&self) -> bool {
        self.pending_events.iter().any(|e| e.mandatory)
    }

    /// Prüft, ob ein Sternensystem bereits vom Spieler erkundet wurde.
    #[must_use]
    pub fn is_explored(&self, system_id: SystemId) -> bool {
        self.explored_systems.contains(&system_id)
    }

    /// Liefert den 3-stufigen Sichtbarkeits-Status eines Systems für den menschlichen Spieler (M54).
    #[must_use]
    pub fn exploration_state(&self, system_id: SystemId) -> ExplorationState {
        self.empire_exploration_state(self.empire.id, system_id)
    }

    /// Liefert den 3-stufigen Sichtbarkeits-Status eines Systems für ein beliebiges Reich (M54).
    #[must_use]
    pub fn empire_exploration_state(
        &self,
        empire_id: EmpireId,
        system_id: SystemId,
    ) -> ExplorationState {
        if empire_id == self.empire.id {
            if self.explored_systems.contains(&system_id) {
                ExplorationState::Explored
            } else if self.detected_systems.contains(&system_id) {
                ExplorationState::Detected
            } else {
                ExplorationState::Unknown
            }
        } else if self
            .ai_explored_systems
            .get(&empire_id)
            .is_some_and(|set| set.contains(&system_id))
        {
            ExplorationState::Explored
        } else if self
            .ai_detected_systems
            .get(&empire_id)
            .is_some_and(|set| set.contains(&system_id))
        {
            ExplorationState::Detected
        } else {
            ExplorationState::Unknown
        }
    }

    /// Prüft, ob ein Sternensystem für den Spieler zumindest entdeckt (`Detected` oder `Explored`) ist.
    #[must_use]
    pub fn is_detected_or_explored(&self, system_id: SystemId) -> bool {
        self.exploration_state(system_id) != ExplorationState::Unknown
    }

    /// Liefert die direkt angrenzenden Nachbarsysteme eines Sterns (im Hyperraum-Modus exakt die
    /// Hyperraum-Nachbarn + Wurmloch-Partner; im freien Modus innerhalb `BASE_DETECTION_RADIUS` bzw. Top-3).
    #[must_use]
    pub fn neighbor_systems(&self, origin_id: SystemId) -> Vec<SystemId> {
        let Some(origin) = self.galaxy.system(origin_id) else {
            return Vec::new();
        };

        let mut neighbors = BTreeSet::new();
        if self.galaxy.hyperlane_mode {
            for sys_id in self.galaxy.hyperlane_neighbors(origin_id) {
                neighbors.insert(sys_id);
            }
        } else {
            let mut distances: Vec<(SystemId, f32)> = self
                .galaxy
                .systems
                .iter()
                .filter(|s| s.id != origin_id)
                .map(|s| (s.id, (s.x - origin.x).hypot(s.y - origin.y)))
                .collect();
            distances.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));

            for (idx, &(sys_id, dist)) in distances.iter().enumerate() {
                if dist <= BASE_DETECTION_RADIUS || idx < MIN_DETECTED_NEIGHBORS {
                    neighbors.insert(sys_id);
                }
            }
        }
        for wh in &self.galaxy.wormholes {
            if wh.from == origin_id {
                neighbors.insert(wh.to);
            } else if wh.to == origin_id {
                neighbors.insert(wh.from);
            }
        }

        neighbors.into_iter().collect()
    }

    /// Markiert alle direkten Nachbarn von `origin_id` für `empire_id` als `Detected` (sofern noch `Unknown`).
    pub fn detect_neighbors(&mut self, empire_id: EmpireId, origin_id: SystemId) {
        let neighbors = self.neighbor_systems(origin_id);
        if empire_id == self.empire.id {
            for sys_id in neighbors {
                if !self.explored_systems.contains(&sys_id) {
                    self.detected_systems.insert(sys_id);
                }
            }
        } else {
            let explored = self.ai_explored_systems.get(&empire_id).cloned();
            let detected = self.ai_detected_systems.entry(empire_id).or_default();
            for sys_id in neighbors {
                let already_explored = explored
                    .as_ref()
                    .is_some_and(|set| set.contains(&sys_id));
                if !already_explored {
                    detected.insert(sys_id);
                }
            }
        }
    }

    /// Markiert `system_id` für `empire_id` als `Explored` und deckt alle direkten Nachbarsysteme
    /// als `Detected` auf. Gibt `true` zurück, falls das System erstmals erkundet wurde.
    pub fn mark_system_explored(&mut self, empire_id: EmpireId, system_id: SystemId) -> bool {
        let newly_explored = if empire_id == self.empire.id {
            self.detected_systems.remove(&system_id);
            self.explored_systems.insert(system_id)
        } else {
            if let Some(detected) = self.ai_detected_systems.get_mut(&empire_id) {
                detected.remove(&system_id);
            }
            self.ai_explored_systems
                .entry(empire_id)
                .or_default()
                .insert(system_id)
        };
        self.detect_neighbors(empire_id, system_id);
        newly_explored
    }

    /// Berechnet die aktuelle Weltposition einer Flotte (Orbit-System oder interpolierte Transit-Position).
    #[must_use]
    pub fn fleet_world_position(&self, fleet: &Fleet) -> Option<(f32, f32)> {
        match fleet.status {
            FleetStatus::Orbiting(sys_id) => self.galaxy.system(sys_id).map(|s| (s.x, s.y)),
            FleetStatus::InTransit {
                origin,
                destination,
                turns_remaining,
                total_turns,
            } => {
                let orig = self.galaxy.system(origin)?;
                let dest = self.galaxy.system(destination)?;
                let progress = if total_turns > 0 {
                    1.0 - (turns_remaining as f32 / total_turns as f32)
                } else {
                    0.5
                }
                .clamp(0.0, 1.0);
                Some((
                    orig.x + (dest.x - orig.x) * progress,
                    orig.y + (dest.y - orig.y) * progress,
                ))
            }
        }
    }

    /// Prüft, ob eine Flotte für das angegebene Reich sichtbar ist (eigene Flotte, Verbündeter
    /// oder innerhalb der aktiven Sensorreichweite `BASE_SENSOR_RANGE` einer eigenen/verbündeten Kolonie oder Flotte).
    #[must_use]
    pub fn is_fleet_visible_to(&self, viewer: EmpireId, fleet: &Fleet) -> bool {
        if fleet.owner == viewer {
            return true;
        }
        let is_allied_empire = |emp_id: EmpireId| -> bool {
            if emp_id == viewer {
                return true;
            }
            if viewer == self.empire.id {
                self.relations
                    .iter()
                    .any(|r| r.empire_id == emp_id && r.stance == crate::DiplomaticStance::Alliance)
            } else {
                false
            }
        };
        if is_allied_empire(fleet.owner) {
            return true;
        }

        let Some((fx, fy)) = self.fleet_world_position(fleet) else {
            return false;
        };

        // Sensor-Check gegen eigene/alliierten Kolonien.
        for colony in &self.colonies {
            if is_allied_empire(colony.owner) {
                if let Some(sys) = self.galaxy.system(colony.system_id) {
                    if (fx - sys.x).hypot(fy - sys.y) <= BASE_SENSOR_RANGE {
                        return true;
                    }
                }
            }
        }

        // Sensor-Check gegen eigene/alliierten Flotten.
        for own_fleet in &self.fleets {
            if is_allied_empire(own_fleet.owner) {
                if let Some((sx, sy)) = self.fleet_world_position(own_fleet) {
                    if (fx - sx).hypot(fy - sy) <= BASE_SENSOR_RANGE {
                        return true;
                    }
                }
            }
        }

        false
    }

    /// Prüft, ob eine Flotte für den menschlichen Spieler sichtbar ist (M54).
    #[must_use]
    pub fn is_fleet_visible(&self, fleet: &Fleet) -> bool {
        self.is_fleet_visible_to(self.empire.id, fleet)
    }

    /// Prüft, ob eine Flotte aktuell im Auto-Erkunden-Modus aktiv ist (M55).
    #[must_use]
    pub fn is_auto_exploring(&self, fleet_id: FleetId) -> bool {
        self.auto_explore_fleets.contains(&fleet_id)
    }

    /// Liefert eine Flotte anhand ihrer `FleetId`.
    #[must_use]
    pub fn fleet(&self, fleet_id: FleetId) -> Option<&Fleet> {
        self.fleets.iter().find(|f| f.id == fleet_id)
    }

    /// Liefert alle Flotten, die sich aktuell im Orbit eines Systems befinden.
    #[must_use]
    pub fn fleets_orbiting(&self, system_id: SystemId) -> Vec<&Fleet> {
        self.fleets
            .iter()
            .filter(|f| f.orbiting_system() == Some(system_id))
            .collect()
    }

    /// Liefert die erste Spieler-Flotte mit Kolonieschiff im Orbit des angegebenen Systems.
    #[must_use]
    pub fn colonizer_fleet_in_system(&self, system_id: SystemId) -> Option<FleetId> {
        self.fleets
            .iter()
            .find(|f| {
                f.owner == self.empire.id
                    && f.orbiting_system() == Some(system_id)
                    && f.can_colonize()
            })
            .map(|f| f.id)
    }

    /// Liefert die Kolonie auf einem bestimmten Planeten (falls vorhanden).
    #[must_use]
    pub fn colony_on_planet(&self, planet_id: PlanetId) -> Option<&Colony> {
        self.colonies.iter().find(|c| c.planet_id == planet_id)
    }

    /// Prüft, ob in einem Sternensystem mindestens eine Kolonie des Spielers existiert.
    #[must_use]
    pub fn system_has_colony(&self, system_id: SystemId) -> bool {
        self.colonies
            .iter()
            .any(|c| c.system_id == system_id && c.owner == self.empire.id)
    }

    /// Berechnet die aktuellen Pro-Runde-Erträge einer Kolonie inkl. Spezies-Modifikatoren, Steuersatz & Kolonie-Verwalter.
    #[must_use]
    pub fn colony_yields(&self, colony_id: ColonyId, db: &GameDatabase) -> Option<ColonyYields> {
        let colony = self.colonies.iter().find(|c| c.id == colony_id)?;
        let planet = self.galaxy.planet(colony.planet_id)?;
        let (modifiers, tax_rate) = self
            .empire_by_id(colony.owner)
            .map(|e| (e.effective_modifiers(), e.tax_rate))
            .unwrap_or_default();
        let mut yields = colony.yields_with_economy(planet, db, &modifiers, tax_rate);
        if let Some(sys) = self.galaxy.system(colony.system_id) {
            if sys.hazard == Some(crate::galaxy::SystemHazard::BlackHole) {
                yields.research += 4;
            }
            // M118: Galaktische Naturwunder gewähren dem Besitzer massive System-Boni
            if let Some(wonder) = sys.wonder {
                let (w_food, w_prod, w_res, w_cred, w_energy, w_morale) = wonder.colony_bonuses();
                yields.food_produced += w_food;
                yields.food_net += w_food;
                yields.production += w_prod;
                yields.research += w_res;
                yields.credits += w_cred;
                yields.energy_produced += w_energy;
                yields.energy_net += w_energy;
                yields.energy_deficit = yields.energy_net < 0;
                yields.morale_pct = (yields.morale_pct + w_morale).clamp(40, 140);
            }
        }
        if colony.owner == self.empire.id {
            if let Some(gov) = self
                .hired_leaders
                .iter()
                .find(|l| l.assignment == LeaderAssignment::Colony(colony_id))
            {
                yields.production += gov.effective_production();
                yields.research += gov.effective_research();
                yields.credits += gov.effective_credits();
                yields.morale_pct = (yields.morale_pct + gov.effective_morale()).clamp(50, 130);
            }
        }
        Some(yields)
    }

    /// Liefert den zusätzlichen Flotten-Angriffsbonus (in %) durch Kommandanten & Flottenadmiral im Rat.
    #[must_use]
    pub fn fleet_leader_attack_bonus_pct(&self, fleet_id: FleetId) -> i32 {
        let direct = self
            .hired_leaders
            .iter()
            .find(|l| l.assignment == LeaderAssignment::Fleet(fleet_id))
            .map_or(0, HiredLeader::effective_fleet_attack_pct);
        let admiral: i32 = self
            .hired_leaders
            .iter()
            .map(|l| l.council_bonuses().2)
            .sum();
        direct + admiral
    }

    /// Liefert die diplomatische Beziehung zu einer KI-Fraktion.
    #[must_use]
    pub fn relation(&self, empire_id: EmpireId) -> Option<&DiplomaticRelation> {
        self.relations.iter().find(|r| r.empire_id == empire_id)
    }

    /// Liefert eine veränderliche Referenz auf die diplomatische Beziehung zu einer KI-Fraktion.
    pub fn relation_mut(&mut self, empire_id: EmpireId) -> Option<&mut DiplomaticRelation> {
        self.relations.iter_mut().find(|r| r.empire_id == empire_id)
    }

    /// Prüft, ob zwischen Spieler und einem anderen Imperium ein Kampfverbot (NAP/Handel) besteht.
    #[must_use]
    pub fn is_peaceful_with(&self, other: EmpireId) -> bool {
        self.relation(other)
            .is_some_and(|r| r.stance.prevents_combat())
    }

    /// Berechnet die maximale Treibstoff-Reichweite eines Imperiums ab eigenen Kolonien.
    #[must_use]
    pub fn empire_fuel_range(&self, empire_id: EmpireId) -> f32 {
        let mut range = BASE_FUEL_RANGE;
        if let Some(empire) = self.empire_by_id(empire_id) {
            if empire
                .research
                .is_unlocked(&TechId("nuclear_drive".to_string()))
            {
                range += NUCLEAR_DRIVE_RANGE_BONUS;
            }
            if empire
                .research
                .is_unlocked(&TechId("fusion_power".to_string()))
            {
                range += FUSION_POWER_RANGE_BONUS;
            }
            if empire
                .research
                .is_unlocked(&TechId("spacetime_folding".to_string()))
            {
                range += 150.0;
            }
        }
        // M75: Fertiggestellte Sprungtor-Netzwerke erweitern die Reichweite um +250 je Tor
        let jump_gates = self
            .megastructures
            .values()
            .filter(|m| {
                m.owner == empire_id
                    && m.completed_stage >= 1
                    && m.structure_id.as_str() == crate::megastructures::JUMP_GATE_ID
            })
            .count();
        range += (jump_gates as f32) * crate::megastructures::JUMP_GATE_RANGE_BONUS;
        range
    }

    /// Prüft, ob ein Zielsystem innerhalb der Treibstoff-Reichweite eines Imperiums liegt.
    #[must_use]
    pub fn is_system_in_fuel_range(&self, empire_id: EmpireId, target_system: SystemId) -> bool {
        let max_range = self.empire_fuel_range(empire_id);
        self.is_system_within_range_of_empire(empire_id, target_system, max_range)
    }

    /// Berechnet die effektive Treibstoff-Reichweite einer konkreten Flotte (Imperiums-Basis + Treibstoffzellen).
    #[must_use]
    pub fn fleet_fuel_range(&self, fleet_id: FleetId) -> f32 {
        let Some(fleet) = self.fleet(fleet_id) else {
            return BASE_FUEL_RANGE;
        };
        self.empire_fuel_range(fleet.owner) + fleet.fuel_range_bonus()
    }

    /// Prüft, ob ein Zielsystem innerhalb der Reichweite einer konkreten Flotte liegt.
    #[must_use]
    pub fn is_system_in_fleet_fuel_range(
        &self,
        fleet_id: FleetId,
        target_system: SystemId,
    ) -> bool {
        let Some(fleet) = self.fleet(fleet_id) else {
            return false;
        };
        let max_range = self.empire_fuel_range(fleet.owner) + fleet.fuel_range_bonus();
        self.is_system_within_range_of_empire(fleet.owner, target_system, max_range)
    }

    fn is_system_within_range_of_empire(
        &self,
        empire_id: EmpireId,
        target_system: SystemId,
        max_range: f32,
    ) -> bool {
        let Some(target) = self.galaxy.system(target_system) else {
            return false;
        };
        let mut own_colony_systems: Vec<SystemId> = self
            .colonies
            .iter()
            .filter(|c| c.owner == empire_id)
            .map(|c| c.system_id)
            .collect();
        if empire_id == self.empire.id {
            own_colony_systems.extend(self.outposts.iter().copied());
        }
        if own_colony_systems.is_empty() {
            return true;
        }
        own_colony_systems.into_iter().any(|sys_id| {
            self.galaxy.system(sys_id).is_some_and(|home| {
                (target.x - home.x).hypot(target.y - home.y) <= max_range + 0.01
            })
        })
    }

    /// Berechnet das gesamte Pro-Runde-Einkommen und den Frachter-Bedarf des Spieler-Imperiums.
    #[must_use]
    pub fn empire_income(&self, db: &GameDatabase) -> EmpireIncome {
        let mut income = EmpireIncome {
            freighters_total: self.empire.freighters,
            ..EmpireIncome::default()
        };
        let mut food_surplus = 0_i32;
        let mut food_deficit = 0_i32;

        for colony in &self.colonies {
            if colony.owner != self.empire.id {
                continue;
            }
            income.total_population += colony.population;
            if let Some(planet) = self.galaxy.planet(colony.planet_id) {
                let y = colony.yields_with_economy(
                    planet,
                    db,
                    &self.empire.effective_modifiers(),
                    self.empire.tax_rate,
                );
                income.credits_per_turn += y.credits;
                income.research_per_turn += y.research;
                if y.food_net > 0 {
                    food_surplus += y.food_net;
                } else if y.food_net < 0 {
                    food_deficit += -y.food_net;
                }
            }
        }

        let shipped_food = food_surplus.min(food_deficit).max(0) as u32;
        let needed_freighters = shipped_food.div_ceil(2);
        income.freighters_used = needed_freighters.min(self.empire.freighters);

        for rel in &self.relations {
            if rel.stance.has_trade_bonus() {
                income.credits_per_turn += TRADE_AGREEMENT_CREDITS_BONUS;
            }
        }
        // Unterhalt für Anführer & Spione sowie Kolonie-Verwalter-Boni berücksichtigen
        for leader in &self.hired_leaders {
            income.credits_per_turn -= leader.upkeep;
            if let LeaderAssignment::Colony(cid) = leader.assignment {
                if self
                    .colonies
                    .iter()
                    .any(|c| c.id == cid && c.owner == self.empire.id)
                {
                    income.credits_per_turn += leader.effective_credits();
                    income.research_per_turn += leader.effective_research();
                }
            }
            let (c_cr, c_rp, _) = leader.council_bonuses();
            income.credits_per_turn += c_cr;
            income.research_per_turn += c_rp;
        }
        income.credits_per_turn -= (self.espionage.total_spies() as i32) * SPY_UPKEEP;
        for inst in self.megastructures.values() {
            if inst.owner == self.empire.id {
                let (cr, rp) = inst.current_yields(db);
                income.credits_per_turn += cr;
                income.research_per_turn += rp;
            }
        }
        income.credits_per_turn += self.market.trade_route_credits_per_turn();
        income.credits_per_turn -= self.empire.edict_upkeep();
        income
    }

    /// Erfasst die aktuellen Kennzahlen aller Reiche für die Imperiums-Chronik (M59).
    pub fn record_history_snapshot(&mut self, db: &GameDatabase) {
        let mut empire_ids = Vec::with_capacity(1 + self.ai_empires.len());
        empire_ids.push(self.empire.id);
        for ai in &self.ai_empires {
            empire_ids.push(ai.id);
        }

        let player_income = self.empire_income(db);
        let mut entries = Vec::with_capacity(empire_ids.len());
        for emp_id in empire_ids {
            let mut colonies = 0_u32;
            let mut population = 0_u32;
            let mut credits_per_turn = 0_i32;
            let mut research_per_turn = 0_i32;

            if emp_id == self.empire.id {
                for c in &self.colonies {
                    if c.owner == emp_id {
                        colonies += 1;
                        population += c.population;
                    }
                }
                credits_per_turn = player_income.credits_per_turn;
                research_per_turn = player_income.research_per_turn;
            } else if let Some(ai) = self.ai_empires.iter().find(|e| e.id == emp_id) {
                for c in &self.colonies {
                    if c.owner == emp_id {
                        colonies += 1;
                        population += c.population;
                        if let Some(planet) = self.galaxy.planet(c.planet_id) {
                            let y = c.yields_with_economy(planet, db, &ai.modifiers, ai.tax_rate);
                            credits_per_turn += y.credits;
                            research_per_turn += y.research;
                        }
                    }
                }
            }

            let fleet_power: u32 = self
                .fleets
                .iter()
                .filter(|f| f.owner == emp_id)
                .map(|f| f.total_attack() + f.total_hp() / 4)
                .sum();

            entries.push(EmpireTurnMetrics {
                empire_id: emp_id,
                colonies,
                population,
                credits_per_turn,
                research_per_turn,
                fleet_power,
            });
        }

        let snap = TurnSnapshot {
            turn: self.turn,
            empires: entries,
        };
        if let Some(last) = self.history.last_mut() {
            if last.turn == self.turn {
                *last = snap;
            } else {
                self.history.push(snap);
            }
        } else {
            self.history.push(snap);
        }

        // M93: Gebiets-Snapshot für den interaktiven Galaxie-Zeitraffer speichern.
        let mut owned: Vec<(SystemId, EmpireId)> = Vec::new();
        for col in &self.colonies {
            if !owned.iter().any(|(sid, _)| *sid == col.system_id) {
                owned.push((col.system_id, col.owner));
            }
        }
        if let Some(last_t) = self.territory_history.last_mut() {
            if last_t.0 == self.turn {
                last_t.1 = owned;
            } else {
                self.territory_history.push((self.turn, owned));
            }
        } else {
            self.territory_history.push((self.turn, owned));
        }
    }

    /// Fügt einen Meilenstein-Eintrag zur Kampagnen-Chronik hinzu (M93).
    pub fn record_chronicle(&mut self, headline: impl Into<String>, system_id: Option<SystemId>) {
        self.chronicle.push(ChronicleEntry {
            turn: self.turn,
            headline: headline.into(),
            system_id,
        });
    }

    /// Berechnet den Gesamtpunktestand eines Imperiums für den Punktesieg (M102).
    #[must_use]
    pub fn empire_score(&self, empire_id: EmpireId) -> u32 {
        let cols: u32 = self
            .colonies
            .iter()
            .filter(|c| c.owner == empire_id)
            .count() as u32;
        let pop: u32 = self
            .colonies
            .iter()
            .filter(|c| c.owner == empire_id)
            .map(|c| c.population)
            .sum();
        let fleet_atk: u32 = self
            .fleets
            .iter()
            .filter(|f| f.owner == empire_id)
            .map(Fleet::total_attack)
            .sum();
        let (techs, credits) = self
            .empire_by_id(empire_id)
            .map_or((0_u32, 0_u32), |e| {
                (
                    e.research.unlocked_techs.len() as u32,
                    e.credits.max(0) as u32,
                )
            });
        cols * 100 + pop * 15 + techs * 30 + fleet_atk * 2 + credits / 20
    }

    /// Prüft, ob zwei Systeme über fertige eigene Sprungtore direkt in 1 Runde verbunden sind (M109).
    #[must_use]
    pub fn are_jump_gates_linked(&self, a: SystemId, b: SystemId) -> bool {
        let has_gate = |sid: SystemId| {
            self.megastructures.get(&sid).is_some_and(|m| {
                m.structure_id.as_str() == crate::megastructures::JUMP_GATE_ID
                    && m.completed_stage >= 1
            })
        };
        a != b && has_gate(a) && has_gate(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GameCommand, GameEngine, GameEvent};

    #[test]
    fn initial_exploration_state_reveals_home_and_direct_neighbors_only() {
        let state = GameState::new(42);
        let home_id = SystemId(0);

        assert_eq!(state.exploration_state(home_id), ExplorationState::Explored);

        let neighbors = state.neighbor_systems(home_id);
        assert!(neighbors.len() >= MIN_DETECTED_NEIGHBORS);
        for &n in &neighbors {
            assert_eq!(state.exploration_state(n), ExplorationState::Detected);
        }

        let unknown_count = state
            .galaxy
            .systems
            .iter()
            .filter(|s| state.exploration_state(s.id) == ExplorationState::Unknown)
            .count();
        assert!(
            unknown_count > 0,
            "Distant systems should start as Unknown in a 24-system galaxy"
        );
    }

    #[test]
    fn fleet_arrival_explores_system_and_detects_next_ring() {
        let mut engine = GameEngine::new(42).expect("engine");
        let home_id = SystemId(0);

        // Pick a detected neighbor that is in fuel range and has at least one Unknown neighbor.
        let target = engine
            .state()
            .detected_systems
            .iter()
            .copied()
            .find(|&sys_id| {
                engine.is_system_in_player_fuel_range(sys_id)
                    && engine
                        .state()
                        .neighbor_systems(sys_id)
                        .iter()
                        .any(|&n| engine.state().exploration_state(n) == ExplorationState::Unknown)
            })
            .expect("should find a detected neighbor bordering Unknown space");

        assert_eq!(
            engine.state().exploration_state(target),
            ExplorationState::Detected
        );

        let scout_id = engine
            .state()
            .fleets
            .iter()
            .find(|f| f.owner == engine.state().empire.id && f.orbiting_system() == Some(home_id))
            .expect("player scout in home system")
            .id;

        engine
            .execute(GameCommand::MoveFleet {
                fleet_id: scout_id,
                target_system: target,
            })
            .expect("move scout to detected neighbor");

        let mut saw_explored_event = false;
        for _ in 0..10 {
            let events = engine.execute(GameCommand::EndTurn).expect("end turn");
            if events.iter().any(|ev| {
                matches!(ev, GameEvent::SystemExplored { system_id } if *system_id == target)
            }) {
                saw_explored_event = true;
                break;
            }
        }

        assert!(saw_explored_event, "SystemExplored event should fire on arrival");
        assert_eq!(
            engine.state().exploration_state(target),
            ExplorationState::Explored
        );
        assert!(
            !engine.state().detected_systems.contains(&target),
            "Explored system should no longer be in detected_systems"
        );
        for neighbor in engine.state().neighbor_systems(target) {
            assert_ne!(
                engine.state().exploration_state(neighbor),
                ExplorationState::Unknown,
                "All direct neighbors of newly explored system must be Detected or Explored"
            );
        }
    }

    #[test]
    fn players_do_not_see_each_others_exploration_or_distant_fleets() {
        let state = GameState::new(77);
        let player_id = state.empire.id;
        let ai_empire = state.ai_empires.first().expect("at least one AI empire");
        let ai_id = ai_empire.id;
        let ai_home = *state
            .ai_explored_systems
            .get(&ai_id)
            .and_then(|s| s.iter().next())
            .expect("AI has home system");

        // AI sees its own home as Explored, player does not.
        assert_eq!(
            state.empire_exploration_state(ai_id, ai_home),
            ExplorationState::Explored
        );
        assert_ne!(
            state.empire_exploration_state(player_id, ai_home),
            ExplorationState::Explored
        );
        // Player sees SystemId(0) as Explored, AI does not.
        assert_eq!(
            state.empire_exploration_state(player_id, SystemId(0)),
            ExplorationState::Explored
        );
        assert_ne!(
            state.empire_exploration_state(ai_id, SystemId(0)),
            ExplorationState::Explored
        );

        // AI fleet at distant AI homeworld is NOT visible to player sensors.
        let ai_fleet = state
            .fleets
            .iter()
            .find(|f| f.owner == ai_id)
            .expect("AI has starting fleet");
        assert!(
            !state.is_fleet_visible(ai_fleet),
            "Distant AI fleet outside sensor range must stay hidden"
        );
        assert!(
            state.is_fleet_visible_to(ai_id, ai_fleet),
            "AI sees its own fleet"
        );

        // Own fleet is always visible.
        let player_fleet = state
            .fleets
            .iter()
            .find(|f| f.owner == player_id)
            .expect("player has starting fleet");
        assert!(state.is_fleet_visible(player_fleet));
    }

    #[test]
    fn exploration_state_survives_save_load_roundtrip() {
        let mut state = GameState::new(99);
        let target = *state
            .detected_systems
            .iter()
            .next()
            .expect("at least one detected system");
        let player_id = state.empire.id;
        assert!(state.mark_system_explored(player_id, target));

        let serialized = state.to_json().expect("serialize save");
        let loaded = GameState::from_json(&serialized).expect("deserialize save");

        assert_eq!(loaded.explored_systems, state.explored_systems);
        assert_eq!(loaded.detected_systems, state.detected_systems);
        assert_eq!(loaded.ai_explored_systems, state.ai_explored_systems);
        assert_eq!(loaded.ai_detected_systems, state.ai_detected_systems);
        assert_eq!(loaded.exploration_state(target), ExplorationState::Explored);
    }

    #[test]
    fn auto_explore_dispatches_scout_and_explores_multiple_systems_automatically() {
        let mut engine = GameEngine::new(42).expect("engine");
        let scout_id = engine
            .state()
            .fleets
            .iter()
            .find(|f| f.owner == engine.state().empire.id && !f.can_colonize())
            .expect("starting scout")
            .id;

        let events = engine
            .execute(GameCommand::ToggleAutoExplore { fleet_id: scout_id })
            .expect("enable auto explore");
        assert!(engine.state().is_auto_exploring(scout_id));
        assert!(
            events
                .iter()
                .any(|e| matches!(e, GameEvent::FleetDeparted { fleet_id, .. } if *fleet_id == scout_id)),
            "Auto-explore should immediately dispatch orbiting scout"
        );

        let initial_explored = engine.state().explored_systems.len();
        for _ in 0..12 {
            // Resolve any blocking events so turns can advance cleanly.
            while let Some(ev) = engine.state().pending_events.first().cloned() {
                engine
                    .execute(GameCommand::ResolveEvent {
                        active_id: ev.id,
                        choice_index: 0,
                    })
                    .expect("resolve event");
            }
            engine.execute(GameCommand::EndTurn).expect("end turn");
        }
        assert!(
            engine.state().explored_systems.len() > initial_explored,
            "Auto-exploring scout should explore at least one new system"
        );
    }

    #[test]
    fn auto_explore_avoids_known_hostile_and_disables_when_no_safe_targets() {
        let mut engine = GameEngine::new(17).expect("engine");
        let scout_id = engine
            .state()
            .fleets
            .iter()
            .find(|f| f.owner == engine.state().empire.id && !f.can_colonize())
            .expect("starting scout")
            .id;

        // Explore all 4 systems manually via state clone + LoadGame so zero Detected systems remain.
        let mut st = engine.state().clone();
        let player_id = st.empire.id;
        let all_ids: Vec<SystemId> = st.galaxy.systems.iter().map(|s| s.id).collect();
        for id in all_ids {
            st.mark_system_explored(player_id, id);
        }
        assert!(st.detected_systems.is_empty());
        let json = st.to_json().expect("json");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: json,
            })
            .expect("load fully explored state");

        let events = engine
            .execute(GameCommand::ToggleAutoExplore { fleet_id: scout_id })
            .expect("toggle auto explore");
        assert!(
            !engine.state().is_auto_exploring(scout_id),
            "Auto-explore must disable itself when no Detected targets remain"
        );
        assert!(events.iter().any(|e| matches!(
            e,
            GameEvent::AutoExploreToggled {
                fleet_id,
                enabled: false
            } if *fleet_id == scout_id
        )));
    }

    #[test]
    fn auto_explore_state_survives_save_load_roundtrip() {
        let mut engine = GameEngine::new(55).expect("engine");
        let scout_id = engine
            .state()
            .fleets
            .iter()
            .find(|f| f.owner == engine.state().empire.id && !f.can_colonize())
            .expect("starting scout")
            .id;
        engine
            .execute(GameCommand::ToggleAutoExplore { fleet_id: scout_id })
            .expect("enable auto explore");
        assert!(engine.state().is_auto_exploring(scout_id));

        let json = engine.state().to_json().expect("serialize");
        let loaded = GameState::from_json(&json).expect("deserialize");
        assert!(loaded.is_auto_exploring(scout_id));
    }

    #[test]
    fn history_records_turn_snapshots_and_survives_save_load() {
        let mut engine = GameEngine::new(42).expect("engine");
        assert_eq!(engine.state().history.len(), 1);
        assert_eq!(engine.state().history[0].turn, 1);

        for _ in 0..3 {
            while let Some(ev) = engine.state().pending_events.first().cloned() {
                engine
                    .execute(GameCommand::ResolveEvent {
                        active_id: ev.id,
                        choice_index: 0,
                    })
                    .expect("resolve event");
            }
            engine.execute(GameCommand::EndTurn).expect("end turn");
        }

        assert_eq!(engine.state().history.len(), 4);
        assert_eq!(engine.state().history.last().expect("last").turn, 4);
        let player_id = engine.state().empire.id;
        let last_player = engine
            .state()
            .history
            .last()
            .expect("last")
            .empires
            .iter()
            .find(|e| e.empire_id == player_id)
            .expect("player metrics");
        assert!(last_player.colonies >= 1);
        assert!(last_player.population >= 1);

        let json = engine.state().to_json().expect("serialize");
        let loaded = GameState::from_json(&json).expect("deserialize");
        assert_eq!(loaded.history, engine.state().history);
    }

    #[test]
    fn hyperlane_galaxy_is_fully_connected_and_multi_hop_routing_works() {
        let cfg = crate::GameConfig {
            seed: Some(42),
            ai_count: 0,
            hyperlane_mode: true,
            ..crate::GameConfig::default()
        };
        let mut engine = GameEngine::from_config(&cfg).expect("hyperlane engine");
        assert!(engine.state().galaxy.hyperlane_mode);
        assert!(
            engine.state().galaxy.hyperlanes.len() >= engine.state().galaxy.systems.len() - 1
        );

        // Jeder Stern muss über Hyperraum-Korridore von SystemId(0) aus erreichbar sein.
        for sys in &engine.state().galaxy.systems {
            let path = engine
                .state()
                .galaxy
                .find_hyperlane_path(SystemId(0), sys.id)
                .expect("every system reachable in hyperlane mode");
            assert_eq!(path.first().copied(), Some(SystemId(0)));
            assert_eq!(path.last().copied(), Some(sys.id));
        }

        // Ein 2-Hop-Ziel in Treibstoffreichweite suchen und per Mehr-Sprung anfliegen.
        let target_2hop = engine
            .state()
            .galaxy
            .systems
            .iter()
            .find_map(|s| {
                let path = engine
                    .state()
                    .galaxy
                    .find_hyperlane_path(SystemId(0), s.id)?;
                if path.len() == 3 && engine.is_system_in_player_fuel_range(s.id) {
                    Some((path[1], s.id))
                } else {
                    None
                }
            })
            .expect("should find a 2-hop target in fuel range");

        let scout_id = engine
            .state()
            .fleets
            .iter()
            .find(|f| f.owner == engine.state().empire.id && !f.can_colonize())
            .expect("scout")
            .id;

        engine
            .execute(GameCommand::MoveFleet {
                fleet_id: scout_id,
                target_system: target_2hop.1,
            })
            .expect("move scout along 2-hop hyperlane route");

        assert!(
            engine.state().fleet_routes.contains_key(&scout_id),
            "Remaining hop must be queued in fleet_routes"
        );

        for _ in 0..16 {
            while let Some(ev) = engine.state().pending_events.first().cloned() {
                engine
                    .execute(GameCommand::ResolveEvent {
                        active_id: ev.id,
                        choice_index: 0,
                    })
                    .expect("resolve event");
            }
            engine.execute(GameCommand::EndTurn).expect("end turn");
            if engine
                .state()
                .fleet(scout_id)
                .and_then(|f| f.orbiting_system())
                == Some(target_2hop.1)
            {
                break;
            }
        }

        // Zwischenstopp und Ziel wurden beide aufgedeckt.
        assert!(engine.state().is_explored(target_2hop.0));
        assert!(engine.state().is_explored(target_2hop.1));
    }

    #[test]
    fn chronicle_and_territory_timelapse_record_across_turns() {
        let mut engine = GameEngine::new(42).expect("engine");
        assert!(!engine.state().chronicle.is_empty());
        assert!(!engine.state().territory_history.is_empty());

        for _ in 0..3 {
            while let Some(ev) = engine.state().pending_events.first().cloned() {
                engine
                    .execute(GameCommand::ResolveEvent {
                        active_id: ev.id,
                        choice_index: 0,
                    })
                    .expect("resolve");
            }
            engine.execute(GameCommand::EndTurn).expect("turn");
        }
        assert!(engine.state().territory_history.len() >= 4);
        assert_eq!(
            engine.state().territory_history.last().expect("last").0,
            engine.state().turn
        );
    }
}
