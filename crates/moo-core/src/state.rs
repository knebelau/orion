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
}

/// Ergebnis einer abgeschlossenen Spielpartie.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameResult {
    pub winner: EmpireId,
    pub winner_name: String,
    pub kind: VictoryKind,
    pub turn: u32,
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
    pub ai_explored_systems: BTreeMap<EmpireId, BTreeSet<SystemId>>,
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
    pub crisis: CrisisState,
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
        let galaxy = Galaxy::generate(seed, system_count);
        let mut empire = Empire::new_player();
        empire.credits = config.difficulty.player_starting_credits();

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
                fleets.push(Fleet {
                    id: FleetId(next_fleet_id),
                    owner: PIRATE_EMPIRE_ID,
                    name: format!("Piraten-Wächter {}", guardian_count),
                    ships: vec![Ship::new_pirate_raider(ShipId(next_ship_id))],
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

        Self {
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
            ai_explored_systems,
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
            crisis: CrisisState::default(),
            relations,
            game_result: None,
            next_colony_id,
            next_fleet_id,
            next_ship_id,
            next_design_id,
            next_active_event_id: 1,
            next_combat_report_id: 1,
        }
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
            .map(|e| (e.modifiers, e.tax_rate))
            .unwrap_or_default();
        let mut yields = colony.yields_with_economy(planet, db, &modifiers, tax_rate);
        if colony.owner == self.empire.id {
            if let Some(gov) = self
                .hired_leaders
                .iter()
                .find(|l| l.assignment == LeaderAssignment::Colony(colony_id))
            {
                yields.production += gov.effective_production();
                yields.research += gov.effective_research();
                yields.credits += gov.effective_credits();
                yields.morale_pct = (yields.morale_pct + gov.morale_bonus).clamp(50, 130);
            }
        }
        Some(yields)
    }

    /// Liefert den zusätzlichen Flotten-Angriffsbonus (in %) durch einen zugewiesenen Flotten-Kommandanten.
    #[must_use]
    pub fn fleet_leader_attack_bonus_pct(&self, fleet_id: FleetId) -> i32 {
        self.hired_leaders
            .iter()
            .find(|l| l.assignment == LeaderAssignment::Fleet(fleet_id))
            .map_or(0, HiredLeader::effective_fleet_attack_pct)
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
        }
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
        let own_colony_systems: Vec<SystemId> = self
            .colonies
            .iter()
            .filter(|c| c.owner == empire_id)
            .map(|c| c.system_id)
            .collect();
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
                    &self.empire.modifiers,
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
        }
        income.credits_per_turn -= (self.espionage.total_spies() as i32) * SPY_UPKEEP;
        for inst in self.megastructures.values() {
            if inst.owner == self.empire.id {
                let (cr, rp) = inst.current_yields(db);
                income.credits_per_turn += cr;
                income.research_per_turn += rp;
            }
        }
        income
    }
}
