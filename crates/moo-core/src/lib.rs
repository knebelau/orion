pub mod achievements;
pub mod ai;
pub mod archaeology;
pub mod colony;
pub mod combat;
pub mod command;
pub mod config;
pub mod data;
pub mod diplomacy;
pub mod espionage;
pub mod events;
pub mod fleet;
pub mod galaxy;
pub mod leaders;
pub mod market;
pub mod megastructures;
pub mod politics;
pub mod race;
pub mod reminders;
pub mod save;
pub mod state;
pub mod tactical;
pub mod tech;

pub use ai::generate_ai_commands;
pub use achievements::{evaluate_achievements, AchievementId};
pub use ai::{
    analyze_enemy_counter_doctrine, counter_ship_bonuses, AiPersonality, CounterDoctrine,
};
pub use archaeology::{
    player_has_science_vessel_in_system, DebrisField, ExcavationSite, OwnedRelic, RelicId,
    DEBRIS_FIELD_DURATION_TURNS, MAX_EXCAVATION_CHAPTERS, RELIC_ACTIVATION_COST,
    RELIC_COOLDOWN_TURNS, SCIENCE_VESSEL_HULL_ID,
};
pub use colony::{
    next_terraform_biome, pollution_limit_for_size, BuildQueueItem, BuildTarget, CitizenTier,
    Colony, ColonyAutoBuild, ColonyId, ColonyOverview, ColonyYields, EmblemIcon, Empire,
    EmpireEmblem, EmpireId, EmpireIncome, EmpireLedgerRow, EmpireLedgerSnapshot,
    EmpireLedgerTotals, EndlessProject, BASE_COLONY_ENERGY, BUYOUT_COST_PER_PROD,
    FREIGHTERS_PER_BUILD, FREIGHTER_BUILD_COST, GROWTH_THRESHOLD, HOME_START_POPULATION,
    MAX_TAX_RATE, POLLUTION_TOLERANCE, STARTING_CREDITS, STARTING_FREIGHTERS, STARVATION_THRESHOLD,
    TERRAFORM_BUILD_COST, TERRAFORM_TECH_ID,
};
pub use combat::{
    CombatOutcome, CombatReport, CombatReportId, CombatRoundLog, GUARDIAN_EMPIRE_ID,
    MAX_COMBAT_ROUNDS, ORION_REWARD_CREDITS, PIRATE_EMPIRE_ID,
};
pub use command::{GameCommand, GameError, GameEvent};
pub use config::{
    CrisisStrength, Difficulty, GalaxySize, GameConfig, DEFAULT_AI_COUNT, DEFAULT_GAME_SEED,
    MAX_AI_COUNT, MIN_AI_COUNT,
};
pub use data::{
    BuildingCategory, BuildingDef, BuildingId, DataError, GameDatabase, HullBlueprintSlot, HullDef,
    HullId, HullSlotKind, ShipSystemDef, ShipSystemId, ShipSystemSlot, TechDef, TechId, TechRarity,
    WeaponDef, WeaponId,
};
pub use diplomacy::{
    CrisisState, DiplomaticRelation, DiplomaticStance, MidGameCrisisKind, MidGameCrisisState,
    PrecursorState, CRISIS_EMPIRE_ID, CRISIS_REWARD_CREDITS, CRISIS_START_TURN,
    MIDGAME_CRISIS_EMPIRE_ID, MIDGAME_CRISIS_REWARD_CREDITS, MIDGAME_CRISIS_START_TURN,
    PEACE_TREATY_COST, PRECURSOR_AWAKEN_TURN, PRECURSOR_EMPIRE_ID, PRECURSOR_REWARD_RESEARCH,
    TRADE_AGREEMENT_CREDITS_BONUS,
};
pub use espionage::{
    CouncilSession, EspionageState, SpyMission, COUNCIL_INTERVAL_TURNS, SPY_RECRUIT_COST,
    SPY_UPKEEP,
};
pub use events::{
    ActiveEvent, ActiveEventId, EventChoice, EventCondition, EventContext, EventDef, EventEffect,
    EventId, EventTrigger,
};
pub use fleet::{
    apply_weapon_mod_to_preview, calculate_refit_cost, calculate_travel_turns, can_board_target,
    carrier_hangar_strike_bonus, fleet_command_aura_bonus_pct, max_titans_for_empire,
    miniaturization_discount_pct, Fleet, FleetId, FleetStatus, Ship, ShipDesign, ShipDesignId,
    ShipDesignPreview, ShipId, ShipRank, WeaponMod, BASE_FUEL_RANGE, COLONY_SHIP_SPEED,
    FUSION_POWER_RANGE_BONUS, NUCLEAR_DRIVE_RANGE_BONUS, SCOUT_SPEED,
};
pub use galaxy::{
    Biome, GalacticWonder, Galaxy, GalaxyShape, MineralRichness, Nebula, Planet, PlanetId,
    PlanetSize, PlanetSpecial, ResourceDeposit, StarSystem, StarType, SystemHazard, SystemId,
    Wormhole, DEFAULT_SYSTEM_COUNT, MAX_SYSTEM_COUNT, MIN_STAR_DISTANCE, MIN_SYSTEM_COUNT,
};
pub use leaders::{
    CouncilPost, HiredLeader, LeaderAssignment, LeaderDef, LeaderId, LeaderRole,
    LeaderSpecialization, LeaderTrait, DEFAULT_LEADER_MAX_AGE, LEADER_XP_PER_TURN,
    MAX_LEADER_LEVEL,
};
pub use market::{
    fleet_has_combat_ship, AutoTradeRule, DeliveryContract, DeliveryContractId, GoodDef, GoodId,
    MarketState, TradeRoute, TradeRouteId, WanderingTrader, BASE_PIRATE_RAID_CHANCE_PCT,
    MAX_ACTIVE_DELIVERY_CONTRACTS, MAX_GOOD_STORAGE, TRADE_ROUTE_CREDITS_PER_FREIGHTER,
    WAR_RAID_CHANCE_PCT,
};
pub use megastructures::{
    strategic_resource_requirement, MegastructureDef, MegastructureId, MegastructureInstance,
    MegastructureStageDef, JUMP_GATE_ID, JUMP_GATE_RANGE_BONUS, MATTER_DECOMPRESSOR_ID,
    ORBITAL_HABITAT_ID, RINGWORLD_ID,
};
pub use politics::{
    can_call_federation_fleet, evaluate_domestic_factions, influence_per_turn_for_colonies,
    total_faction_influence_delta, AscensionPath, AscensionPerk, ColonyEdict, EmpireEdict,
    EmpireEthic, EmpirePolicy, FactionStatus, GalacticResolution, PoliticalFaction, TraditionTree,
    EDICT_COOLDOWN_TURNS, FEDERATION_FLEET_COOLDOWN, FEDERATION_FLEET_COST, MAX_TRADITION_LEVEL,
    RESOLUTION_PROPOSAL_COST,
};
pub use race::{
    validate_trait_selection, RaceDef, RaceId, RaceModifiers, RaceSelection, TraitDef, TraitId,
    CUSTOM_RACE_POINT_BUDGET,
};
pub use reminders::{
    classify_turn_events, collect_turn_reminders, TurnLogCategory, TurnLogEvent, TurnLogTarget,
    TurnReminder, TurnReminderKind,
};
pub use save::{
    migrate_save_json, migrate_save_json_with_meta, MigratedSave, SaveError, SaveFile,
    CURRENT_SAVE_SCHEMA_VERSION, CURRENT_SAVE_VERSION,
};
pub use state::{
    ChronicleEntry, EmpireTurnMetrics, ExplorationState, GameResult, GameState, TurnSnapshot,
    VictoryKind, AI_EMPIRE_ID, BASE_DETECTION_RADIUS, BASE_SENSOR_RANGE, MIN_DETECTED_NEIGHBORS,
};
pub use tactical::{
    degrade_biome_on_bombardment, determine_hit_arc, estimate_invasion_chance, ShieldArc,
    ShieldQuadrants, TacticalAbility, TacticalBattle, TacticalFacing, TacticalProjectile,
    TacticalShot, TacticalUnit, MISSILE_BASE_BUILDING_ID, STAR_BASE_BUILDING_ID, TACTICAL_GRID_H,
    TACTICAL_GRID_W,
};
pub use tech::{
    compute_tech_path, RepeatableTech, ResearchBreakthrough, ResearchDiscipline, ResearchState,
    TechStatus,
};

/// Zentrale, headless Spiel-Engine. Mutationen erfolgen ausschließlich über `execute`.
#[derive(Debug, Clone)]
pub struct GameEngine {
    state: GameState,
    db: GameDatabase,
}

impl GameEngine {
    /// Erstellt eine neue `GameEngine` mit einem deterministischen Seed und eingebetteten Spieldaten.
    pub fn new(seed: u64) -> Result<Self, DataError> {
        let db = GameDatabase::load_embedded()?;
        Ok(Self::with_database(seed, db))
    }

    /// Erstellt eine neue `GameEngine` anhand einer `GameConfig`.
    pub fn from_config(config: &GameConfig) -> Result<Self, DataError> {
        let db = GameDatabase::load_embedded()?;
        let mut state = GameState::from_config_with_db(config, &db);
        state.record_history_snapshot(&db);
        Ok(Self { state, db })
    }

    /// Erstellt eine `GameEngine` mit einer bereits geladenen `GameDatabase` (z. B. für Tests).
    #[must_use]
    pub fn with_database(seed: u64, db: GameDatabase) -> Self {
        let mut state = GameState::new(seed);
        state.record_history_snapshot(&db);
        Self { state, db }
    }

    /// Liefert eine unveränderliche Referenz auf den aktuellen Spielzustand.
    #[must_use]
    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Liefert eine unveränderliche Referenz auf die statische Spieldatenbank.
    #[must_use]
    pub fn db(&self) -> &GameDatabase {
        &self.db
    }

    /// Berechnet die Pro-Runde-Erträge einer Kolonie.
    #[must_use]
    pub fn colony_yields(&self, colony_id: ColonyId) -> Option<ColonyYields> {
        self.state.colony_yields(colony_id, &self.db)
    }

    /// Liefert alle Kolonie-IDs des Spieler-Imperiums in stabiler Reihenfolge.
    #[must_use]
    pub fn player_colony_ids(&self) -> Vec<ColonyId> {
        let player_id = self.state.empire.id;
        self.state
            .colonies
            .iter()
            .filter(|c| c.owner == player_id)
            .map(|c| c.id)
            .collect()
    }

    /// Liefert eine vollständige Lese-Übersicht für den dedizierten Planeten-Screen.
    #[must_use]
    pub fn colony_overview(&self, colony_id: ColonyId) -> Option<ColonyOverview> {
        let colony = self.state.colonies.iter().find(|c| c.id == colony_id)?;
        let system = self.state.galaxy.system(colony.system_id)?;
        let planet = system.planets.iter().find(|p| p.id == colony.planet_id)?;
        let yields = self.state.colony_yields(colony_id, &self.db)?;
        Some(ColonyOverview {
            colony_id: colony.id,
            system_id: system.id,
            system_name: system.name.clone(),
            planet_id: planet.id,
            planet_name: planet.name.clone(),
            orbit_index: planet.orbit_index,
            biome: planet.biome,
            size: planet.size,
            minerals: planet.minerals,
            special: planet.special,
            deposit: planet.deposit,
            citizen_tier: colony.citizen_tier,
            goods_supplied: colony.goods_supplied,
            yields,
        })
    }

    /// Berechnet das aggregierte Einkommen des Spieler-Imperiums.
    #[must_use]
    pub fn empire_income(&self) -> EmpireIncome {
        self.state.empire_income(&self.db)
    }

    /// Liefert alle offenen Pflicht- und Hinweis-Aktionen für den Spieler (M129).
    #[must_use]
    pub fn turn_reminders(&self) -> Vec<TurnReminder> {
        collect_turn_reminders(&self.state, &self.db, self.state.empire.id)
    }

    /// Erzeugt einen Read-Only-Snapshot aller eigenen Kolonien samt Gesamtsummen für das Empire Ledger (M128).
    #[must_use]
    pub fn empire_ledger(&self) -> EmpireLedgerSnapshot {
        let player_id = self.state.empire.id;
        let mut rows = Vec::new();
        let mut totals = EmpireLedgerTotals::default();
        let mut morale_sum: i64 = 0;

        for colony in &self.state.colonies {
            if colony.owner != player_id {
                continue;
            }
            let Some(system) = self.state.galaxy.system(colony.system_id) else {
                continue;
            };
            let Some(planet) = system.planets.iter().find(|p| p.id == colony.planet_id) else {
                continue;
            };
            let Some(yields) = self.state.colony_yields(colony.id, &self.db) else {
                continue;
            };

            let current_build = colony.build_queue.first().map(|item| item.target.clone());
            let current_build_turns_left = colony.build_queue.first().and_then(|item| {
                let cost = match &item.target {
                    BuildTarget::Building(id) => self.db.building(id).map(|b| b.cost),
                    BuildTarget::Ship(id) => self
                        .state
                        .ship_designs
                        .iter()
                        .find(|d| d.id == *id)
                        .map(|d| d.cost),
                    BuildTarget::Freighter => Some(FREIGHTER_BUILD_COST),
                    BuildTarget::Terraform => Some(TERRAFORM_BUILD_COST),
                    BuildTarget::Endless(_) => None,
                }?;
                let eff_prod = if matches!(item.target, BuildTarget::Ship(_))
                    && yields.ship_build_bonus_pct > 0
                {
                    (yields.production * (100 + yields.ship_build_bonus_pct)) / 100
                } else {
                    yields.production
                };
                if eff_prod <= 0 {
                    return None;
                }
                let remaining = (cost - item.progress).max(0);
                Some(((remaining + eff_prod - 1) / eff_prod).max(1) as u32)
            });

            let row = EmpireLedgerRow {
                colony_id: colony.id,
                system_id: system.id,
                system_name: system.name.clone(),
                planet_id: planet.id,
                planet_name: planet.name.clone(),
                biome: planet.biome,
                population: colony.population,
                max_population: colony.max_population,
                food_net: yields.food_net,
                production: yields.production,
                research: yields.research,
                credits: yields.credits,
                energy_net: yields.energy_net,
                energy_deficit: yields.energy_deficit,
                pollution: yields.pollution,
                pollution_limit: yields.pollution_limit,
                pollution_excess: yields.pollution_excess,
                morale_pct: yields.morale_pct,
                current_build,
                current_build_turns_left,
                build_queue_len: colony.build_queue.len(),
                governor_focus: colony.auto_build,
            };

            totals.colony_count += 1;
            totals.total_population += row.population;
            totals.total_max_population += row.max_population;
            totals.total_food_net += row.food_net;
            totals.total_production += row.production;
            totals.total_research += row.research;
            totals.total_credits += row.credits;
            totals.total_energy_net += row.energy_net;
            totals.total_pollution += row.pollution;
            morale_sum += i64::from(row.morale_pct);
            if row.is_build_idle() {
                totals.idle_colonies += 1;
            }
            if row.warning_count() > 0 {
                totals.warning_colonies += 1;
            }
            rows.push(row);
        }

        if totals.colony_count > 0 {
            totals.avg_morale_pct = (morale_sum / totals.colony_count as i64) as i32;
        }

        EmpireLedgerSnapshot { rows, totals }
    }

    /// Liefert alle für eine Kolonie aktuell baubaren Gebäude (noch nicht gebaut,
    /// nicht in der Bauqueue, ohne unerreichte Tech-Voraussetzung und unter Einhaltung
    /// von `unique_per_empire` / `unique_per_galaxy`).
    #[must_use]
    pub fn available_buildings_for_colony(&self, colony_id: ColonyId) -> Vec<&BuildingDef> {
        let Some(colony) = self.state.colonies.iter().find(|c| c.id == colony_id) else {
            return Vec::new();
        };
        let owner = colony.owner;

        self.db
            .buildings
            .iter()
            .filter(|def| {
                if !def
                    .required_tech
                    .as_ref()
                    .is_none_or(|req| self.state.empire.research.is_unlocked(req))
                {
                    return false;
                }
                if colony.buildings.contains(&def.id)
                    || colony
                        .build_queue
                        .iter()
                        .any(|q| matches!(&q.target, BuildTarget::Building(id) if id == &def.id))
                {
                    return false;
                }
                if def.unique_per_empire && self.empire_has_or_queues_building(owner, &def.id) {
                    return false;
                }
                if def.unique_per_galaxy && self.galaxy_has_or_queues_building(&def.id) {
                    return false;
                }
                true
            })
            .collect()
    }

    fn empire_has_or_queues_building(&self, empire_id: EmpireId, building_id: &BuildingId) -> bool {
        self.state.colonies.iter().any(|c| {
            c.owner == empire_id
                && (c.buildings.contains(building_id)
                    || c.build_queue
                        .iter()
                        .any(|q| matches!(&q.target, BuildTarget::Building(id) if id == building_id)))
        })
    }

    fn galaxy_has_or_queues_building(&self, building_id: &BuildingId) -> bool {
        self.state.colonies.iter().any(|c| {
            c.buildings.contains(building_id)
                || c.build_queue
                    .iter()
                    .any(|q| matches!(&q.target, BuildTarget::Building(id) if id == building_id))
        })
    }

    /// Liefert alle für das Imperium freigeschalteten Schiffsrümpfe.
    #[must_use]
    pub fn unlocked_hulls(&self) -> Vec<&HullDef> {
        self.db
            .hulls
            .iter()
            .filter(|h| {
                h.required_tech
                    .as_ref()
                    .is_none_or(|req| self.state.empire.research.is_unlocked(req))
            })
            .collect()
    }

    /// Liefert alle für das Imperium freigeschalteten Schiffswaffen.
    #[must_use]
    pub fn unlocked_weapons(&self) -> Vec<&WeaponDef> {
        self.db
            .weapons
            .iter()
            .filter(|w| {
                w.required_tech
                    .as_ref()
                    .is_none_or(|req| self.state.empire.research.is_unlocked(req))
            })
            .collect()
    }

    /// Liefert alle für das Imperium freigeschalteten Schiffs-Subsysteme.
    #[must_use]
    pub fn unlocked_systems(&self) -> Vec<&ShipSystemDef> {
        self.db
            .systems
            .iter()
            .filter(|s| {
                s.required_tech
                    .as_ref()
                    .is_none_or(|req| self.state.empire.research.is_unlocked(req))
            })
            .collect()
    }

    /// Berechnet eine Live-Vorschau für den Schiffsdesigner im UI.
    #[must_use]
    pub fn preview_ship_design(
        &self,
        name: &str,
        hull_id: &HullId,
        weapons: &[WeaponId],
        systems: &[ShipSystemId],
    ) -> Option<ShipDesignPreview> {
        fleet::preview_ship_design(
            name,
            hull_id,
            weapons,
            systems,
            &self.state.empire.research,
            &self.db,
        )
    }

    /// Berechnet die Refit-Kosten in Credits für ein Schiff und ein Ziel-Design (gleicher Rumpf).
    #[must_use]
    pub fn refit_cost_for_ship(
        &self,
        fleet_id: FleetId,
        ship_id: ShipId,
        new_design_id: ShipDesignId,
    ) -> Option<i32> {
        let fleet = self.state.fleet(fleet_id)?;
        let ship = fleet.ships.iter().find(|s| s.id == ship_id)?;
        let new_design = self.state.ship_design(new_design_id)?;
        if ship.hull_id != new_design.hull_id {
            return None;
        }
        let old_cost = ship
            .design_id
            .and_then(|id| self.state.ship_design(id))
            .map(|d| d.cost)
            .or_else(|| self.db.hull(&ship.hull_id).map(|h| h.cost))
            .unwrap_or(0);
        Some(calculate_refit_cost(old_cost, new_design.cost))
    }

    /// Liefert den aktuellen Forschungsstatus einer Technologie.
    #[must_use]
    pub fn tech_status(&self, tech_id: &TechId) -> Option<TechStatus> {
        let def = self.db.tech(tech_id)?;
        Some(self.state.empire.research.status(def, &self.db))
    }

    /// Schätzt die verbleibenden Runden bis zum Abschluss einer Technologie.
    /// Gibt `None` zurück, wenn die Technologie bereits erforscht ist oder keine Forschung erzeugt wird.
    #[must_use]
    pub fn estimated_turns_for_tech(&self, tech_id: &TechId) -> Option<u32> {
        let def = self.db.tech(tech_id)?;
        if self.state.empire.research.is_unlocked(tech_id) {
            return None;
        }
        let research_per_turn = self.empire_income().research_per_turn;
        if research_per_turn <= 0 {
            return None;
        }
        let invested = if self.state.empire.research.active_tech.as_ref() == Some(tech_id) {
            self.state.empire.research.progress
        } else {
            0
        };
        let remaining = (def.cost - invested).max(1) as u32;
        Some(remaining.div_ceil(research_per_turn as u32))
    }

    /// Prüft, ob offene Pflicht-Events `EndTurn` blockieren.
    #[must_use]
    pub fn has_blocking_events(&self) -> bool {
        self.state.has_blocking_events()
    }

    /// Prüft für das UI, ob eine Auswahloption eines offenen Events aktuell wählbar ist.
    #[must_use]
    pub fn is_event_choice_available(&self, active_id: ActiveEventId, choice_index: usize) -> bool {
        let Some(active) = self
            .state
            .pending_events
            .iter()
            .find(|e| e.id == active_id)
        else {
            return false;
        };
        let Some(def) = self.db.event(&active.event_id) else {
            return false;
        };
        let Some(choice) = def.choices.get(choice_index) else {
            return false;
        };
        events::check_deterministic_conditions(&choice.conditions, &self.state, &active.context())
    }

    /// Berechnet die Credits-Kosten für einen sofortigen Buyout des vordersten Bauauftrags.
    /// Gibt `None` zurück, wenn die Bauqueue leer ist oder ein Endlos-Projekt aktiv ist.
    #[must_use]
    pub fn buyout_cost_for_colony(&self, colony_id: ColonyId) -> Option<i32> {
        let colony = self.state.colonies.iter().find(|c| c.id == colony_id)?;
        let front = colony.build_queue.first()?;
        let total_cost = match &front.target {
            BuildTarget::Building(id) => self.db.building(id)?.cost,
            BuildTarget::Ship(id) => self.state.ship_design(*id)?.cost,
            BuildTarget::Freighter => FREIGHTER_BUILD_COST,
            BuildTarget::Terraform => TERRAFORM_BUILD_COST,
            BuildTarget::Endless(_) => return None,
        };
        let remaining = (total_cost - front.progress).max(1);
        Some(remaining * BUYOUT_COST_PER_PROD)
    }

    /// Schätzt die verbleibenden Runden für einen Bauauftrag auf einer Kolonie.
    /// Gibt `None` zurück, wenn die Kolonie aktuell keine Produktion erzeugt.
    #[must_use]
    pub fn estimated_turns_to_build(&self, colony_id: ColonyId, remaining_cost: i32) -> Option<u32> {
        let yields = self.colony_yields(colony_id)?;
        if yields.production <= 0 {
            return None;
        }
        let needed = remaining_cost.max(1) as u32;
        let prod = yields.production as u32;
        Some(needed.div_ceil(prod))
    }

    /// Liefert die aktuelle Treibstoff-Reichweite des Spieler-Imperiums.
    #[must_use]
    pub fn player_fuel_range(&self) -> f32 {
        self.state.empire_fuel_range(self.state.empire.id)
    }

    /// Prüft, ob ein System innerhalb der Treibstoff-Reichweite des Spielers liegt.
    #[must_use]
    pub fn is_system_in_player_fuel_range(&self, system_id: SystemId) -> bool {
        self.state
            .is_system_in_fuel_range(self.state.empire.id, system_id)
    }

    /// Berechnet die geschätzte Reisezeit in Runden für eine im Orbit befindliche Flotte
    /// zu einem Zielsystem (für UI-Vorschau ohne UI-Spiellogik).
    #[must_use]
    pub fn estimate_fleet_travel_turns(
        &self,
        fleet_id: FleetId,
        target_system: SystemId,
    ) -> Option<u32> {
        let fleet = self.state.fleet(fleet_id)?;
        let origin_id = fleet.orbiting_system()?;
        let speed = fleet.speed();
        if self.state.galaxy.hyperlane_mode {
            let path = self.state.galaxy.find_hyperlane_path(origin_id, target_system)?;
            let mut total = 0_u32;
            for leg in path.windows(2) {
                if self.state.galaxy.are_wormhole_connected(leg[0], leg[1]) {
                    total += 1;
                } else {
                    let a = self.state.galaxy.system(leg[0])?;
                    let b = self.state.galaxy.system(leg[1])?;
                    total += calculate_travel_turns(a, b, speed);
                }
            }
            return Some(total.max(1));
        }
        let origin = self.state.galaxy.system(origin_id)?;
        let dest = self.state.galaxy.system(target_system)?;
        if self.state.are_jump_gates_linked(origin_id, target_system) {
            return Some(1);
        }
        Some(calculate_travel_turns(origin, dest, speed))
    }

    /// Serialisiert den kompletten `GameState` als lesbaren RON-String (Save/Load).
    pub fn save_to_ron(&self) -> Result<String, GameError> {
        ron::ser::to_string_pretty(&self.state, ron::ser::PrettyConfig::default()).map_err(|e| {
            GameError::InvalidCommand(format!("Spielstand konnte nicht serialisiert werden: {e}"))
        })
    }

    /// Serialisiert den Spielzustand als versioniertes JSON (`SaveFile`, M23).
    pub fn save_to_json(&self) -> Result<String, GameError> {
        self.state.to_json()
    }

    /// Führt ein `GameCommand` aus und gibt resultierende `GameEvent`s zurück.
    pub fn execute(&mut self, cmd: GameCommand) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        match cmd {
            GameCommand::NoOp => Ok(vec![GameEvent::NoOpExecuted]),
            GameCommand::NewGame { seed, system_count } => {
                if !(MIN_SYSTEM_COUNT..=MAX_SYSTEM_COUNT).contains(&system_count) {
                    return Err(GameError::InvalidCommand(format!(
                        "Systemanzahl muss zwischen {MIN_SYSTEM_COUNT} und {MAX_SYSTEM_COUNT} liegen (erhalten: {system_count})."
                    )));
                }

                self.state = GameState::with_system_count(seed, system_count);
                self.state.record_history_snapshot(&self.db);
                Ok(vec![GameEvent::GalaxyGenerated { seed, system_count }])
            }
            GameCommand::NewGameWithConfig { config } => {
                config
                    .validate_with_db(&self.db)
                    .map_err(GameError::InvalidCommand)?;
                let seed = config.resolved_seed();
                let system_count = config.effective_system_count();
                self.state = GameState::from_config_with_db(&config, &self.db);
                self.state.record_history_snapshot(&self.db);
                Ok(vec![GameEvent::GalaxyGenerated { seed, system_count }])
            }
            GameCommand::LoadGame { serialized_state } => self.load_from_ron(&serialized_state),
            GameCommand::SetColonyFocus {
                colony_id,
                farmers,
                workers,
                scientists,
            } => self.set_colony_focus(colony_id, farmers, workers, scientists),
            GameCommand::QueueBuilding {
                colony_id,
                building_id,
            } => self.queue_building_for(player_id, colony_id, building_id),
            GameCommand::DemolishBuilding {
                colony_id,
                building_id,
            } => self.demolish_building(colony_id, building_id),
            GameCommand::QueueShip {
                colony_id,
                design_id,
            } => self.queue_ship_for(player_id, colony_id, design_id),
            GameCommand::CancelBuildItem {
                colony_id,
                queue_index,
            } => self.cancel_build_item(colony_id, queue_index),
            GameCommand::ReorderBuildQueue {
                colony_id,
                from,
                to,
            } => {
                let Some(colony) = self
                    .state
                    .colonies
                    .iter_mut()
                    .find(|c| c.id == colony_id && c.owner == player_id)
                else {
                    return Err(GameError::InvalidCommand(format!(
                        "Kolonie {:?} nicht gefunden.",
                        colony_id
                    )));
                };
                if from >= colony.build_queue.len() || to >= colony.build_queue.len() {
                    return Err(GameError::InvalidCommand(
                        "Ungültiger Bauschleifen-Index zum Verschieben.".to_string(),
                    ));
                }
                if from != to {
                    let item = colony.build_queue.remove(from);
                    colony.build_queue.insert(to, item);
                }
                Ok(Vec::new())
            }
            GameCommand::QueueShipBatch {
                colony_id,
                design_id,
                count,
            } => {
                let n = count.clamp(1, 10);
                let mut evs = Vec::new();
                for _ in 0..n {
                    evs.extend(self.queue_ship_for(player_id, colony_id, design_id)?);
                }
                Ok(evs)
            }
            GameCommand::BuyoutBuildItem { colony_id } => self.buyout_build_item(colony_id),
            GameCommand::QueueFreighter { colony_id } => self.queue_freighter(colony_id),
            GameCommand::QueueEndlessProject { colony_id, project } => {
                self.queue_endless_project(colony_id, project)
            }
            GameCommand::SetTaxRate { rate } => self.set_tax_rate(rate),
            GameCommand::TransferColonist {
                from_colony,
                to_colony,
            } => self.transfer_colonist(from_colony, to_colony),
            GameCommand::SaveShipDesign {
                name,
                hull_id,
                weapons,
                systems,
            } => self.save_ship_design(name, hull_id, weapons, systems),
            GameCommand::RefitShip {
                fleet_id,
                ship_id,
                new_design_id,
            } => self.refit_ship(fleet_id, ship_id, new_design_id),
            GameCommand::MoveFleet {
                fleet_id,
                target_system,
            } => self.move_fleet_for(player_id, fleet_id, target_system),
            GameCommand::SplitFleet { fleet_id, ship_id } => self.split_fleet(fleet_id, ship_id),
            GameCommand::MergeFleets {
                source_fleet,
                target_fleet,
            } => self.merge_fleets(source_fleet, target_fleet),
            GameCommand::ScrapShip { fleet_id, ship_id } => self.scrap_ship(fleet_id, ship_id),
            GameCommand::ScrapShips { ships } => self.scrap_ships(ships),
            GameCommand::ColonizePlanet {
                fleet_id,
                planet_id,
            } => self.colonize_planet_for(player_id, fleet_id, planet_id),
            GameCommand::SelectResearch { tech_id } => self.select_research_for(player_id, tech_id),
            GameCommand::ResolveEvent {
                active_id,
                choice_index,
            } => events::resolve_event(active_id, choice_index, &mut self.state, &self.db),
            GameCommand::ProposeTreaty {
                target_empire,
                stance,
            } => diplomacy::propose_treaty(&mut self.state, target_empire, stance),
            GameCommand::SendGift {
                target_empire,
                credits,
            } => diplomacy::send_gift(&mut self.state, target_empire, credits),
            GameCommand::TradeTech {
                target_empire,
                offer_tech,
                request_tech,
            } => diplomacy::trade_tech(
                &mut self.state,
                &self.db,
                target_empire,
                offer_tech,
                request_tech,
            ),
            GameCommand::SetTacticalCombatMode { enabled } => {
                self.state.tactical_combat_enabled = enabled;
                Ok(vec![GameEvent::NoOpExecuted])
            }
            GameCommand::TacticalMove {
                unit_id,
                target_x,
                target_y,
            } => tactical::tactical_move(&mut self.state, unit_id, target_x, target_y),
            GameCommand::TacticalRotate { unit_id, facing } => {
                tactical::tactical_rotate(&mut self.state, unit_id, facing)
            }
            GameCommand::TacticalUseAbility {
                unit_id,
                ability,
                target_unit_id,
                target_pos,
            } => tactical::tactical_use_ability(
                &mut self.state,
                unit_id,
                ability,
                target_unit_id,
                target_pos,
            ),
            GameCommand::TacticalFire {
                attacker_unit_id,
                target_unit_id,
            } => tactical::tactical_fire(&mut self.state, attacker_unit_id, target_unit_id),
            GameCommand::TacticalRetreat { unit_id } => {
                tactical::tactical_retreat(&mut self.state, unit_id)
            }
            GameCommand::TacticalEndRound => tactical::tactical_end_round(&mut self.state),
            GameCommand::TacticalAutoResolve => tactical::tactical_auto_resolve(&mut self.state),
            GameCommand::BombardColony {
                fleet_id,
                colony_id,
            } => tactical::bombard_colony(&mut self.state, fleet_id, colony_id),
            GameCommand::BlockadeColony {
                fleet_id,
                colony_id,
            } => tactical::blockade_colony(&mut self.state, fleet_id, colony_id),
            GameCommand::InvadeColony {
                fleet_id,
                colony_id,
            } => tactical::invade_colony(&mut self.state, fleet_id, colony_id),
            GameCommand::HireLeader { leader_id } => {
                leaders::hire_leader(&mut self.state, &self.db, leader_id)
            }
            GameCommand::DismissLeader { leader_id } => {
                leaders::dismiss_leader(&mut self.state, leader_id)
            }
            GameCommand::AssignLeader {
                leader_id,
                assignment,
            } => leaders::assign_leader(&mut self.state, leader_id, assignment),
            GameCommand::ChooseLeaderSpecialization {
                leader_id,
                specialization,
            } => leaders::choose_leader_specialization(&mut self.state, leader_id, specialization),
            GameCommand::RecruitSpy => espionage::recruit_spy(&mut self.state),
            GameCommand::AssignSpy {
                target_empire,
                mission,
            } => espionage::assign_spy(&mut self.state, target_empire, mission),
            GameCommand::RecallSpy { target_empire } => {
                espionage::recall_spy(&mut self.state, target_empire)
            }
            GameCommand::VoteCouncil { candidate } => {
                espionage::vote_council(&mut self.state, candidate)
            }
            GameCommand::TradeGood {
                good_id,
                amount,
                is_buy,
            } => market::trade_good(&mut self.state, &self.db, good_id, amount, is_buy),
            GameCommand::CreateTradeRoute {
                from_colony,
                to_colony,
                good_id,
                freighters,
            } => market::create_trade_route(
                &mut self.state,
                &self.db,
                from_colony,
                to_colony,
                good_id,
                freighters,
            ),
            GameCommand::CancelTradeRoute { route_id } => {
                market::cancel_trade_route(&mut self.state, route_id)
            }
            GameCommand::AssignTradeEscort { route_id, fleet_id } => {
                market::assign_trade_escort(&mut self.state, route_id, fleet_id)
            }
            GameCommand::FulfillDeliveryContract { contract_id } => {
                market::fulfill_delivery_contract(&mut self.state, contract_id)
            }
            GameCommand::SetAutoTradeRule {
                good_id,
                buy_below,
                sell_above,
            } => market::set_auto_trade_rule(
                &mut self.state,
                &self.db,
                good_id,
                buy_below,
                sell_above,
            ),
            GameCommand::ToggleEmpireEdict { edict } => {
                politics::toggle_empire_edict(&mut self.state, edict)
            }
            GameCommand::ToggleColonyEdict { colony_id, edict } => {
                let turn = self.state.turn;
                let Some(colony) = self
                    .state
                    .colonies
                    .iter_mut()
                    .find(|c| c.id == colony_id && c.owner == player_id)
                else {
                    return Err(GameError::InvalidCommand(format!(
                        "Kolonie {:?} nicht gefunden.",
                        colony_id
                    )));
                };
                if turn < colony.edict_cooldown_until {
                    return Err(GameError::InvalidCommand(format!(
                        "Kolonie-Edikte befinden sich noch {} Runden im Cooldown.",
                        colony.edict_cooldown_until - turn
                    )));
                }
                let enabled = if colony.active_edicts.contains(&edict) {
                    colony.active_edicts.remove(&edict);
                    false
                } else {
                    colony.active_edicts.insert(edict);
                    true
                };
                colony.edict_cooldown_until = turn + politics::EDICT_COOLDOWN_TURNS;
                Ok(vec![GameEvent::ColonyEdictToggled {
                    colony_id,
                    edict,
                    enabled,
                }])
            }
            GameCommand::SetEmpirePolicy { policy } => {
                let turn = self.state.turn;
                if self.state.empire.active_policy == policy {
                    return Ok(Vec::new());
                }
                if turn < self.state.empire.policy_cooldown_until {
                    return Err(GameError::InvalidCommand(format!(
                        "Reichs-Politik befindet sich noch {} Runden im Cooldown.",
                        self.state.empire.policy_cooldown_until - turn
                    )));
                }
                self.state.empire.active_policy = policy;
                self.state.empire.policy_cooldown_until = turn + politics::EDICT_COOLDOWN_TURNS;
                Ok(vec![GameEvent::EmpirePolicyChanged { policy }])
            }
            GameCommand::AdoptTradition { tree } => politics::adopt_tradition(&mut self.state, tree),
            GameCommand::UnlockAscensionPerk { perk } => {
                politics::unlock_ascension_perk(&mut self.state, perk)
            }
            GameCommand::StartExcavation { system_id } => {
                archaeology::start_excavation(&mut self.state, system_id)
            }
            GameCommand::ActivateRelic { relic } => {
                archaeology::activate_relic(&mut self.state, relic)
            }
            GameCommand::SalvageDebris { system_id } => {
                archaeology::salvage_debris(&mut self.state, system_id)
            }
            GameCommand::ProposeResolution { resolution } => {
                politics::propose_resolution(&mut self.state, resolution)
            }
            GameCommand::CallFederationFleet => politics::call_federation_fleet(&mut self.state),
            GameCommand::SetResearchWeights {
                physics,
                engineering,
                society,
            } => {
                self.state
                    .empire
                    .research
                    .set_discipline_weights(physics, engineering, society)?;
                Ok(vec![GameEvent::ResearchWeightsUpdated {
                    physics,
                    engineering,
                    society,
                }])
            }
            GameCommand::ApplyWeaponMod {
                design_id,
                weapon_mod,
            } => {
                let Some(design) = self
                    .state
                    .ship_designs
                    .iter_mut()
                    .find(|d| d.id == design_id)
                else {
                    return Err(GameError::InvalidCommand(format!(
                        "Schiffsdesign {:?} nicht gefunden.",
                        design_id
                    )));
                };
                let mut prev = fleet::validate_ship_design(
                    &design.name,
                    &design.hull_id,
                    &design.weapons,
                    &design.systems,
                    &self.state.empire.research,
                    &self.db,
                )?;
                fleet::apply_weapon_mod_to_preview(&mut prev, weapon_mod);
                design.weapon_mod = weapon_mod;
                design.attack = prev.attack;
                design.hit_chance_bonus = prev.hit_chance_bonus;
                design.cost = prev.cost;
                design.space_used = prev.space_used;
                design.power_used = prev.power_used;
                Ok(vec![GameEvent::WeaponModApplied {
                    design_id,
                    weapon_mod,
                }])
            }
            GameCommand::CreateStarlane {
                from_system,
                to_system,
            } => {
                if !self
                    .state
                    .empire
                    .research
                    .is_unlocked(&TechId("starlane_stabilizer".to_string()))
                {
                    return Err(GameError::InvalidCommand(
                        "Benötigt Technologie 'Sternenpfad-Stabilisator'.".to_string(),
                    ));
                }
                if from_system == to_system {
                    return Err(GameError::InvalidCommand(
                        "Start- und Zielsystem müssen verschieden sein.".to_string(),
                    ));
                }
                if self.state.empire.credits < 120 || self.state.empire.influence < 10 {
                    return Err(GameError::InvalidCommand(
                        "Benötigt 120 Credits und 10 Einfluss.".to_string(),
                    ));
                }
                let edge = if from_system.0 < to_system.0 {
                    (from_system, to_system)
                } else {
                    (to_system, from_system)
                };
                if self.state.galaxy.hyperlanes.contains(&edge) {
                    return Err(GameError::InvalidCommand(
                        "Zwischen diesen Systemen existiert bereits ein Korridor.".to_string(),
                    ));
                }
                self.state.empire.credits -= 120;
                self.state.empire.influence -= 10;
                self.state.galaxy.hyperlanes.push(edge);
                Ok(vec![GameEvent::StarlaneCreated {
                    from_system,
                    to_system,
                }])
            }
            GameCommand::ToggleSubspaceSnare { system_id } => {
                if !self
                    .state
                    .empire
                    .research
                    .is_unlocked(&TechId("subspace_snare".to_string()))
                {
                    return Err(GameError::InvalidCommand(
                        "Benötigt Technologie 'Subraum-Blockierer'.".to_string(),
                    ));
                }
                if !self.state.system_has_colony(system_id) {
                    return Err(GameError::InvalidCommand(
                        "Subraum-Blockierer erfordert eine eigene Kolonie im System.".to_string(),
                    ));
                }
                let active = if self.state.snared_systems.contains(&system_id) {
                    self.state.snared_systems.remove(&system_id);
                    false
                } else {
                    if self.state.empire.credits < 80 {
                        return Err(GameError::InvalidCommand(
                            "Benötigt 80 Credits für den Subraum-Blockierer.".to_string(),
                        ));
                    }
                    self.state.empire.credits -= 80;
                    self.state.snared_systems.insert(system_id);
                    true
                };
                Ok(vec![GameEvent::SubspaceSnareToggled { system_id, active }])
            }
            GameCommand::UpgradeToEcopolis { colony_id } => {
                if !self
                    .state
                    .empire
                    .research
                    .is_unlocked(&TechId("ecopolis_project".to_string()))
                {
                    return Err(GameError::InvalidCommand(
                        "Benötigt Technologie 'Ökopolis-Ausbau'.".to_string(),
                    ));
                }
                if self.state.empire.credits < 250 {
                    return Err(GameError::InvalidCommand(
                        "Ökopolis-Ausbau kostet 250 Credits.".to_string(),
                    ));
                }
                let player_id = self.state.empire.id;
                let Some(col) = self
                    .state
                    .colonies
                    .iter_mut()
                    .find(|c| c.id == colony_id && c.owner == player_id)
                else {
                    return Err(GameError::InvalidCommand(
                        "Eigene Kolonie nicht gefunden.".to_string(),
                    ));
                };
                if col.is_ecopolis {
                    return Err(GameError::InvalidCommand(
                        "Diese Kolonie ist bereits eine Ökopolis.".to_string(),
                    ));
                }
                col.is_ecopolis = true;
                col.max_population = col.max_population.saturating_add(8);
                self.state.empire.credits -= 250;
                Ok(vec![GameEvent::ColonyUpgradedToEcopolis { colony_id }])
            }
            GameCommand::SynthesizeGaia { colony_id } => {
                if !self
                    .state
                    .empire
                    .research
                    .is_unlocked(&TechId("gaia_synthesis".to_string()))
                {
                    return Err(GameError::InvalidCommand(
                        "Benötigt Technologie 'Gaia-Synthese'.".to_string(),
                    ));
                }
                if self.state.empire.credits < 200 {
                    return Err(GameError::InvalidCommand(
                        "Gaia-Synthese kostet 200 Credits.".to_string(),
                    ));
                }
                let player_id = self.state.empire.id;
                let Some(planet_id) = self
                    .state
                    .colonies
                    .iter()
                    .find(|c| c.id == colony_id && c.owner == player_id)
                    .map(|c| c.planet_id)
                else {
                    return Err(GameError::InvalidCommand(
                        "Eigene Kolonie nicht gefunden.".to_string(),
                    ));
                };
                if let Some(planet) = self.state.galaxy.planet_mut(planet_id) {
                    if planet.biome == Biome::Gaia {
                        return Err(GameError::InvalidCommand(
                            "Dieser Planet ist bereits eine Gaia-Welt.".to_string(),
                        ));
                    }
                    planet.biome = Biome::Gaia;
                }
                if let Some(col) = self.state.colonies.iter_mut().find(|c| c.id == colony_id) {
                    col.max_population = col.max_population.saturating_add(4);
                }
                self.state.empire.credits -= 200;
                Ok(vec![GameEvent::PlanetTerraformed {
                    colony_id,
                    planet_id,
                    new_biome: Biome::Gaia,
                }])
            }
            GameCommand::ResearchRepeatable { tech } => {
                if !self.state.empire.research.has_unlocked_repeatables(&self.db) {
                    return Err(GameError::InvalidCommand(
                        "Wiederholbare Endgame-Technologien erfordern mindestens eine Tier-5- oder Tier-6-Technologie."
                            .to_string(),
                    ));
                }
                let current = self.state.empire.research.repeatable_level(tech);
                let cost = RepeatableTech::cost_for_level(current);
                if self.state.empire.research_points < cost {
                    return Err(GameError::InvalidCommand(format!(
                        "Nicht genug Forschungspunkte ({cost} RP benötigt)."
                    )));
                }
                self.state.empire.research_points -= cost;
                let new_level = current.saturating_add(1);
                self.state
                    .empire
                    .research
                    .repeatable_levels
                    .insert(tech, new_level);
                Ok(vec![GameEvent::RepeatableTechCompleted {
                    tech,
                    new_level,
                }])
            }
            GameCommand::RenameSystem {
                system_id,
                new_name,
            } => {
                let clean = new_name.trim().to_string();
                if clean.is_empty() || clean.chars().count() > 32 {
                    return Err(GameError::InvalidCommand(
                        "Name muss zwischen 1 und 32 Zeichen lang sein.".to_string(),
                    ));
                }
                if !self.state.is_explored(system_id) {
                    return Err(GameError::InvalidCommand(
                        "Unbekannte Systeme können nicht umbenannt werden.".to_string(),
                    ));
                }
                let Some(sys) = self
                    .state
                    .galaxy
                    .systems
                    .iter_mut()
                    .find(|s| s.id == system_id)
                else {
                    return Err(GameError::InvalidCommand(
                        "System nicht gefunden.".to_string(),
                    ));
                };
                sys.name.clone_from(&clean);
                Ok(vec![GameEvent::EntityRenamed { new_name: clean }])
            }
            GameCommand::RenamePlanet {
                planet_id,
                new_name,
            } => {
                let clean = new_name.trim().to_string();
                if clean.is_empty() || clean.chars().count() > 32 {
                    return Err(GameError::InvalidCommand(
                        "Name muss zwischen 1 und 32 Zeichen lang sein.".to_string(),
                    ));
                }
                let Some(planet) = self.state.galaxy.planet_mut(planet_id) else {
                    return Err(GameError::InvalidCommand(
                        "Planet nicht gefunden.".to_string(),
                    ));
                };
                planet.name.clone_from(&clean);
                Ok(vec![GameEvent::EntityRenamed { new_name: clean }])
            }
            GameCommand::RenameFleet { fleet_id, new_name } => {
                let clean = new_name.trim().to_string();
                if clean.is_empty() || clean.chars().count() > 32 {
                    return Err(GameError::InvalidCommand(
                        "Name muss zwischen 1 und 32 Zeichen lang sein.".to_string(),
                    ));
                }
                let player_id = self.state.empire.id;
                let Some(fleet) = self
                    .state
                    .fleets
                    .iter_mut()
                    .find(|f| f.id == fleet_id && f.owner == player_id)
                else {
                    return Err(GameError::InvalidCommand(
                        "Eigene Flotte nicht gefunden.".to_string(),
                    ));
                };
                fleet.name.clone_from(&clean);
                Ok(vec![GameEvent::EntityRenamed { new_name: clean }])
            }
            GameCommand::RenameShip {
                fleet_id,
                ship_id,
                new_name,
            } => {
                let clean = new_name.trim().to_string();
                if clean.is_empty() || clean.chars().count() > 32 {
                    return Err(GameError::InvalidCommand(
                        "Name muss zwischen 1 und 32 Zeichen lang sein.".to_string(),
                    ));
                }
                let player_id = self.state.empire.id;
                let Some(ship) = self
                    .state
                    .fleets
                    .iter_mut()
                    .find(|f| f.id == fleet_id && f.owner == player_id)
                    .and_then(|f| f.ships.iter_mut().find(|s| s.id == ship_id))
                else {
                    return Err(GameError::InvalidCommand(
                        "Eigenes Schiff nicht gefunden.".to_string(),
                    ));
                };
                ship.name.clone_from(&clean);
                Ok(vec![GameEvent::EntityRenamed { new_name: clean }])
            }
            GameCommand::SetEmpireEmblem { emblem } => {
                self.state.empire.emblem = emblem;
                Ok(vec![GameEvent::NoOpExecuted])
            }
            GameCommand::ContinueAfterVictory => {
                self.state.game_result = None;
                self.state.endless_mode = true;
                Ok(vec![GameEvent::NoOpExecuted])
            }
            GameCommand::BuildOutpost {
                fleet_id,
                system_id,
            } => {
                let player_id = self.state.empire.id;
                let has_fleet = self.state.fleets.iter().any(|f| {
                    f.id == fleet_id
                        && f.owner == player_id
                        && f.orbiting_system() == Some(system_id)
                });
                if !has_fleet {
                    return Err(GameError::InvalidCommand(
                        "Eigene Flotte muss im Orbit des Zielsystems sein.".to_string(),
                    ));
                }
                if self.state.outposts.contains(&system_id)
                    || self.state.colonies.iter().any(|c| c.system_id == system_id)
                {
                    return Err(GameError::InvalidCommand(
                        "System besitzt bereits eine Kolonie oder einen Außenposten.".to_string(),
                    ));
                }
                if self.state.empire.credits < 100 {
                    return Err(GameError::InvalidCommand(
                        "Außenposten-Bau kostet 100 Credits.".to_string(),
                    ));
                }
                self.state.empire.credits -= 100;
                self.state.outposts.insert(system_id);
                Ok(vec![GameEvent::OutpostBuilt { system_id }])
            }
            GameCommand::CrackPlanet {
                system_id,
                planet_id,
            } => {
                let has_tech = self
                    .state
                    .empire
                    .research
                    .is_unlocked(&TechId("megastructure_engineering".to_string()))
                    || self
                        .state
                        .empire
                        .research
                        .is_unlocked(&TechId("omega_weapons".to_string()));
                if !has_tech {
                    return Err(GameError::InvalidCommand(
                        "Planeten-Cracker benötigt 'Megastruktur-Ingenieurskunst' oder 'Omega-Waffen'."
                            .to_string(),
                    ));
                }
                let player_id = self.state.empire.id;
                if !self.state.fleets.iter().any(|f| {
                    f.owner == player_id && f.orbiting_system() == Some(system_id)
                }) {
                    return Err(GameError::InvalidCommand(
                        "Eigene Flotte im Orbit wird für den Planeten-Cracker benötigt."
                            .to_string(),
                    ));
                }
                if self.state.colonies.iter().any(|c| c.planet_id == planet_id) {
                    return Err(GameError::InvalidCommand(
                        "Besiedelte Planeten können nicht gecrackt werden.".to_string(),
                    ));
                }
                if self.state.empire.credits < 150 {
                    return Err(GameError::InvalidCommand(
                        "Planeten-Cracker kostet 150 Credits.".to_string(),
                    ));
                }
                let Some(planet) = self.state.galaxy.planet_mut(planet_id) else {
                    return Err(GameError::InvalidCommand(
                        "Planet nicht gefunden.".to_string(),
                    ));
                };
                if planet.cracked {
                    return Err(GameError::InvalidCommand(
                        "Dieser Planet wurde bereits zerlegt.".to_string(),
                    ));
                }
                planet.cracked = true;
                planet.minerals = MineralRichness::UltraRich;
                planet.deposit = Some(ResourceDeposit::RichOreVeins);
                self.state.empire.credits = self.state.empire.credits - 150 + 120;
                let alloys = GoodId("alloys".to_string());
                let entry = self.state.market.stockpile.entry(alloys).or_insert(0);
                *entry = entry.saturating_add(35).min(MAX_GOOD_STORAGE);
                Ok(vec![GameEvent::PlanetCracked {
                    system_id,
                    planet_id,
                }])
            }
            GameCommand::AdvanceAscensionPath { path } => {
                let current_tier = match self.state.empire.ascension_path {
                    None => 0,
                    Some((existing, tier)) if existing == path => tier,
                    Some((existing, _)) => {
                        return Err(GameError::InvalidCommand(format!(
                            "Aufstiegspfad ist bereits exklusiv auf {:?} festgelegt.",
                            existing
                        )));
                    }
                };
                if current_tier >= AscensionPath::MAX_TIER {
                    return Err(GameError::InvalidCommand(
                        "Aufstiegspfad ist bereits auf maximaler Stufe 3.".to_string(),
                    ));
                }
                let cost = AscensionPath::cost_for_next_tier(current_tier);
                if self.state.empire.influence < cost {
                    return Err(GameError::InvalidCommand(format!(
                        "Nicht genug Einfluss ({cost} benötigt)."
                    )));
                }
                self.state.empire.influence -= cost;
                self.state.empire.ascension_path = Some((path, current_tier + 1));
                Ok(vec![GameEvent::NoOpExecuted])
            }
            GameCommand::StartMegastructure {
                system_id,
                structure_id,
            } => megastructures::start_megastructure(
                &mut self.state,
                &self.db,
                system_id,
                structure_id,
            ),
            GameCommand::UpgradeMegastructure { system_id } => {
                megastructures::upgrade_megastructure(&mut self.state, &self.db, system_id)
            }
            GameCommand::SetColonyAutoBuild { colony_id, mode } => {
                self.set_colony_auto_build(colony_id, mode)
            }
            GameCommand::SetColonyGovernorFocus { colony_ids, mode } => {
                self.set_colony_governor_focus(colony_ids, mode)
            }
            GameCommand::SetRallyPoint {
                colony_id,
                target_system,
            } => self.set_rally_point(colony_id, target_system),
            GameCommand::QueueTerraform { colony_id } => self.queue_terraform(colony_id),
            GameCommand::ToggleAutoExplore { fleet_id } => self.toggle_auto_explore(fleet_id),
            GameCommand::EndTurn => self.end_turn(),
        }
    }

    fn execute_ai_command(
        &mut self,
        empire_id: EmpireId,
        cmd: GameCommand,
    ) -> Result<Vec<GameEvent>, GameError> {
        match cmd {
            GameCommand::QueueBuilding {
                colony_id,
                building_id,
            } => self.queue_building_for(empire_id, colony_id, building_id),
            GameCommand::QueueShip {
                colony_id,
                design_id,
            } => self.queue_ship_for(empire_id, colony_id, design_id),
            GameCommand::MoveFleet {
                fleet_id,
                target_system,
            } => self.move_fleet_for(empire_id, fleet_id, target_system),
            GameCommand::ColonizePlanet {
                fleet_id,
                planet_id,
            } => self.colonize_planet_for(empire_id, fleet_id, planet_id),
            GameCommand::SelectResearch { tech_id } => self.select_research_for(empire_id, tech_id),
            GameCommand::SetColonyFocus {
                colony_id,
                farmers,
                workers,
                scientists,
            } => {
                if self
                    .state
                    .colonies
                    .iter()
                    .any(|c| c.id == colony_id && c.owner == empire_id)
                {
                    self.set_colony_focus(colony_id, farmers, workers, scientists)
                } else {
                    Ok(Vec::new())
                }
            }
            GameCommand::BombardColony {
                fleet_id,
                colony_id,
            } => tactical::bombard_colony_for(&mut self.state, empire_id, fleet_id, colony_id),
            GameCommand::InvadeColony {
                fleet_id,
                colony_id,
            } => tactical::invade_colony_for(&mut self.state, empire_id, fleet_id, colony_id),
            _ => Ok(Vec::new()),
        }
    }

    fn load_from_ron(&mut self, serialized_state: &str) -> Result<Vec<GameEvent>, GameError> {
        let trimmed = serialized_state.trim();
        let loaded: GameState = if trimmed.starts_with('{') {
            GameState::from_json(trimmed)?
        } else {
            ron::from_str(trimmed).map_err(|e| {
                GameError::InvalidCommand(format!("Ungültiger Spielstand (RON-Fehler): {e}"))
            })?
        };

        if loaded.galaxy.systems.is_empty() || loaded.turn == 0 {
            return Err(GameError::InvalidCommand(
                "Geladener Spielstand ist unvollständig.".to_string(),
            ));
        }

        let turn = loaded.turn;
        let seed = loaded.seed;
        self.state = loaded;
        Ok(vec![GameEvent::GameLoaded { turn, seed }])
    }

    fn set_colony_focus(
        &mut self,
        colony_id: ColonyId,
        farmers: u32,
        workers: u32,
        scientists: u32,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(colony) = self.state.colonies.iter_mut().find(|c| c.id == colony_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };

        let assigned = farmers
            .checked_add(workers)
            .and_then(|sum| sum.checked_add(scientists));

        if assigned != Some(colony.population) {
            return Err(GameError::InvalidCommand(format!(
                "Zugewiesene Bevölkerung ({farmers}+{workers}+{scientists}) muss exakt der Kolonie-Bevölkerung ({}) entsprechen.",
                colony.population
            )));
        }

        colony.farmers = farmers;
        colony.workers = workers;
        colony.scientists = scientists;

        Ok(vec![GameEvent::ColonyFocusUpdated { colony_id }])
    }

    fn queue_building_for(
        &mut self,
        empire_id: EmpireId,
        colony_id: ColonyId,
        building_id: BuildingId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(def) = self.db.building(&building_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Unbekanntes Gebäude '{}'.",
                building_id.as_str()
            )));
        };

        if let Some(req_tech) = &def.required_tech {
            let unlocked = self
                .state
                .empire_by_id(empire_id)
                .is_some_and(|e| e.research.is_unlocked(req_tech));
            if !unlocked {
                return Err(GameError::InvalidCommand(format!(
                    "Gebäude '{}' benötigt Technologie '{}'.",
                    def.name, req_tech.0
                )));
            }
        }

        if def.unique_per_empire && self.empire_has_or_queues_building(empire_id, &building_id) {
            return Err(GameError::InvalidCommand(format!(
                "Reichs-Wunder '{}' darf pro Imperium nur einmal gebaut werden.",
                def.name
            )));
        }

        if def.unique_per_galaxy && self.galaxy_has_or_queues_building(&building_id) {
            return Err(GameError::InvalidCommand(format!(
                "Galaktisches Wunder '{}' darf in der gesamten Galaxie nur einmal gebaut werden.",
                def.name
            )));
        }

        let Some(colony) = self
            .state
            .colonies
            .iter_mut()
            .find(|c| c.id == colony_id && c.owner == empire_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };

        if colony.buildings.contains(&building_id) {
            return Err(GameError::InvalidCommand(format!(
                "Gebäude '{}' steht bereits auf dieser Kolonie.",
                def.name
            )));
        }

        if colony
            .build_queue
            .iter()
            .any(|item| matches!(&item.target, BuildTarget::Building(id) if id == &building_id))
        {
            return Err(GameError::InvalidCommand(format!(
                "Gebäude '{}' ist bereits in der Bauqueue.",
                def.name
            )));
        }

        colony.build_queue.push(BuildQueueItem {
            target: BuildTarget::Building(building_id.clone()),
            progress: 0,
        });

        Ok(vec![GameEvent::BuildingQueued {
            colony_id,
            building_id,
        }])
    }

    fn queue_ship_for(
        &mut self,
        empire_id: EmpireId,
        colony_id: ColonyId,
        design_id: ShipDesignId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(design_hull) = self
            .state
            .ship_design(design_id)
            .map(|d| d.hull_id.clone())
        else {
            return Err(GameError::InvalidCommand(format!(
                "Schiffsdesign {:?} existiert nicht.",
                design_id
            )));
        };

        // M116: Titan-Limit pro Imperium (1 Titan je 3 Kolonien, mind. 1)
        if design_hull.as_str() == "titan_hull" {
            let colony_count = self
                .state
                .colonies
                .iter()
                .filter(|c| c.owner == empire_id)
                .count();
            let limit = fleet::max_titans_for_empire(colony_count);
            let existing_titans = self
                .state
                .fleets
                .iter()
                .filter(|f| f.owner == empire_id)
                .flat_map(|f| f.ships.iter())
                .filter(|s| {
                    s.design_id.is_some_and(|did| {
                        self.state
                            .ship_design(did)
                            .is_some_and(|d| d.hull_id.as_str() == "titan_hull")
                    })
                })
                .count();
            let queued_titans = self
                .state
                .colonies
                .iter()
                .filter(|c| c.owner == empire_id)
                .flat_map(|c| c.build_queue.iter())
                .filter(|q| {
                    matches!(&q.target, BuildTarget::Ship(did) if self
                        .state
                        .ship_design(*did)
                        .is_some_and(|d| d.hull_id.as_str() == "titan_hull"))
                })
                .count();
            if existing_titans + queued_titans >= limit {
                return Err(GameError::InvalidCommand(format!(
                    "Titan-Limit erreicht ({}/{}). Gründe mehr Kolonien für weitere Titanen.",
                    existing_titans + queued_titans,
                    limit
                )));
            }
        }

        let Some(colony) = self
            .state
            .colonies
            .iter_mut()
            .find(|c| c.id == colony_id && c.owner == empire_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };

        colony.build_queue.push(BuildQueueItem {
            target: BuildTarget::Ship(design_id),
            progress: 0,
        });

        Ok(vec![GameEvent::ShipQueued {
            colony_id,
            design_id,
        }])
    }

    fn save_ship_design(
        &mut self,
        name: String,
        hull_id: HullId,
        weapons: Vec<WeaponId>,
        systems: Vec<ShipSystemId>,
    ) -> Result<Vec<GameEvent>, GameError> {
        let trimmed = name.trim().to_string();
        let preview = fleet::validate_ship_design(
            &trimmed,
            &hull_id,
            &weapons,
            &systems,
            &self.state.empire.research,
            &self.db,
        )?;

        let design_id = ShipDesignId(self.state.next_design_id);
        self.state.next_design_id += 1;

        self.state.ship_designs.push(ShipDesign {
            id: design_id,
            name: trimmed.clone(),
            hull_id,
            weapons,
            systems,
            cost: preview.cost,
            max_hp: preview.max_hp,
            attack: preview.attack,
            shields: preview.shields,
            armor: preview.armor,
            hit_chance_bonus: preview.hit_chance_bonus,
            evasion: preview.evasion,
            initiative: preview.initiative,
            fuel_range_bonus: preview.fuel_range_bonus,
            space_used: preview.space_used,
            power_used: preview.power_used,
            speed: preview.speed,
            can_colonize: preview.can_colonize,
            troop_capacity: preview.troop_capacity,
            weapon_mod: WeaponMod::Standard,
        });

        Ok(vec![GameEvent::ShipDesignSaved {
            design_id,
            name: trimmed,
        }])
    }

    fn refit_ship(
        &mut self,
        fleet_id: FleetId,
        ship_id: ShipId,
        new_design_id: ShipDesignId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(fleet_idx) = self.state.fleets.iter().position(|f| f.id == fleet_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Flotte {:?} existiert nicht.",
                fleet_id
            )));
        };
        if self.state.fleets[fleet_idx].owner != player_id {
            return Err(GameError::InvalidCommand(
                "Nur eigene Schiffe können umgerüstet werden.".to_string(),
            ));
        }
        let Some(orbit_sys) = self.state.fleets[fleet_idx].orbiting_system() else {
            return Err(GameError::InvalidCommand(
                "Refit ist nur im Orbit einer eigenen Kolonie möglich.".to_string(),
            ));
        };
        let has_own_colony = self
            .state
            .colonies
            .iter()
            .any(|c| c.owner == player_id && c.system_id == orbit_sys);
        if !has_own_colony {
            return Err(GameError::InvalidCommand(
                "Für ein Refit muss die Flotte im Orbit einer eigenen Kolonie stehen.".to_string(),
            ));
        }

        let Some(new_design) = self.state.ship_design(new_design_id).cloned() else {
            return Err(GameError::InvalidCommand(format!(
                "Unbekanntes Schiffsdesign {:?}.",
                new_design_id
            )));
        };

        let Some(ship_idx) = self.state.fleets[fleet_idx]
            .ships
            .iter()
            .position(|s| s.id == ship_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Schiff {:?} nicht in Flotte {:?} gefunden.",
                ship_id, fleet_id
            )));
        };

        if self.state.fleets[fleet_idx].ships[ship_idx].hull_id != new_design.hull_id {
            return Err(GameError::InvalidCommand(
                "Refit ist nur auf ein Design mit demselben Schiffsrumpf möglich.".to_string(),
            ));
        }

        let cost = self
            .refit_cost_for_ship(fleet_id, ship_id, new_design_id)
            .unwrap_or(15);
        if self.state.empire.credits < cost {
            return Err(GameError::InvalidCommand(format!(
                "Nicht genügend Credits für Refit ({} benötigt, {} vorhanden).",
                cost, self.state.empire.credits
            )));
        }

        self.state.empire.credits -= cost;
        self.state.fleets[fleet_idx].ships[ship_idx].apply_refit(&new_design);

        Ok(vec![GameEvent::ShipRefitted {
            fleet_id,
            ship_id,
            new_design_id,
            cost,
        }])
    }

    fn demolish_building(
        &mut self,
        colony_id: ColonyId,
        building_id: BuildingId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(col_idx) = self
            .state
            .colonies
            .iter()
            .position(|c| c.id == colony_id && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Eigene Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };
        let Some(pos) = self.state.colonies[col_idx]
            .buildings
            .iter()
            .position(|b| b == &building_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Gebäude '{}' existiert auf dieser Kolonie nicht.",
                building_id.as_str()
            )));
        };

        self.state.colonies[col_idx].buildings.remove(pos);
        let refund = self
            .db
            .building(&building_id)
            .map_or(10, |b| (b.cost / 2).max(5));
        self.state.empire.credits += refund;

        Ok(vec![GameEvent::BuildingDemolished {
            colony_id,
            building_id,
            credits_refunded: refund,
        }])
    }

    fn cancel_build_item(
        &mut self,
        colony_id: ColonyId,
        queue_index: usize,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(colony) = self.state.colonies.iter_mut().find(|c| c.id == colony_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };

        if queue_index >= colony.build_queue.len() {
            return Err(GameError::InvalidCommand(format!(
                "Ungültiger Bauqueue-Index {queue_index}."
            )));
        }

        let removed = colony.build_queue.remove(queue_index);
        match removed.target {
            BuildTarget::Building(building_id) => Ok(vec![GameEvent::BuildItemCancelled {
                colony_id,
                building_id,
            }]),
            BuildTarget::Ship(design_id) => Ok(vec![GameEvent::ShipBuildCancelled {
                colony_id,
                design_id,
            }]),
            BuildTarget::Freighter | BuildTarget::Terraform | BuildTarget::Endless(_) => {
                Ok(vec![GameEvent::OtherBuildCancelled { colony_id }])
            }
        }
    }

    fn set_tax_rate(&mut self, rate: u8) -> Result<Vec<GameEvent>, GameError> {
        if rate > MAX_TAX_RATE {
            return Err(GameError::InvalidCommand(format!(
                "Steuersatz muss zwischen 0 und {MAX_TAX_RATE}% liegen (erhalten: {rate}%)."
            )));
        }
        self.state.empire.tax_rate = rate;
        Ok(vec![GameEvent::TaxRateUpdated { rate }])
    }

    fn queue_freighter(&mut self, colony_id: ColonyId) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(colony) = self
            .state
            .colonies
            .iter_mut()
            .find(|c| c.id == colony_id && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };
        colony.build_queue.push(BuildQueueItem {
            target: BuildTarget::Freighter,
            progress: 0,
        });
        Ok(vec![GameEvent::NoOpExecuted])
    }

    fn queue_endless_project(
        &mut self,
        colony_id: ColonyId,
        project: EndlessProject,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(colony) = self
            .state
            .colonies
            .iter_mut()
            .find(|c| c.id == colony_id && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };
        // Bestehende Endlos-Projekte aus der Queue entfernen und neues Projekt an die Spitze setzen.
        colony
            .build_queue
            .retain(|item| !matches!(item.target, BuildTarget::Endless(_)));
        colony.build_queue.insert(
            0,
            BuildQueueItem {
                target: BuildTarget::Endless(project),
                progress: 0,
            },
        );
        Ok(vec![GameEvent::EndlessProjectQueued { colony_id, project }])
    }

    fn set_colony_auto_build(
        &mut self,
        colony_id: ColonyId,
        mode: ColonyAutoBuild,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let unlocked = self.state.empire.research.unlocked_techs.clone();
        let Some(colony) = self
            .state
            .colonies
            .iter_mut()
            .find(|c| c.id == colony_id && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };
        colony.auto_build = mode;
        let mut events = vec![GameEvent::ColonyAutoBuildUpdated { colony_id, mode }];
        if mode != ColonyAutoBuild::Manual && colony.build_queue.is_empty() {
            if let Some(next_bld) = colony.pick_auto_build_building(&unlocked, &self.db) {
                colony.build_queue.push(BuildQueueItem {
                    target: BuildTarget::Building(next_bld.clone()),
                    progress: 0,
                });
                events.push(GameEvent::BuildingQueued {
                    colony_id,
                    building_id: next_bld,
                });
            }
        }
        Ok(events)
    }

    fn set_colony_governor_focus(
        &mut self,
        colony_ids: Vec<ColonyId>,
        mode: ColonyAutoBuild,
    ) -> Result<Vec<GameEvent>, GameError> {
        if colony_ids.is_empty() {
            return Err(GameError::InvalidCommand(
                "Keine Kolonien für Gouverneur-Fokus angegeben.".to_string(),
            ));
        }
        let player_id = self.state.empire.id;
        for &cid in &colony_ids {
            if !self
                .state
                .colonies
                .iter()
                .any(|c| c.id == cid && c.owner == player_id)
            {
                return Err(GameError::InvalidCommand(format!(
                    "Kolonie {:?} existiert nicht.",
                    cid
                )));
            }
        }
        let mut all_events = Vec::new();
        for cid in colony_ids {
            all_events.extend(self.set_colony_auto_build(cid, mode)?);
        }
        Ok(all_events)
    }

    fn set_rally_point(
        &mut self,
        colony_id: ColonyId,
        target_system: Option<SystemId>,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        if let Some(sys_id) = target_system {
            if self.state.galaxy.system(sys_id).is_none() {
                return Err(GameError::InvalidCommand(format!(
                    "Zielsystem {:?} existiert nicht.",
                    sys_id
                )));
            }
        }
        let Some(colony) = self
            .state
            .colonies
            .iter_mut()
            .find(|c| c.id == colony_id && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };
        colony.rally_point = target_system;
        Ok(vec![GameEvent::RallyPointUpdated {
            colony_id,
            target_system,
        }])
    }

    fn queue_terraform(&mut self, colony_id: ColonyId) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let tech_id = TechId(TERRAFORM_TECH_ID.to_string());
        if !self.state.empire.research.is_unlocked(&tech_id) {
            return Err(GameError::InvalidCommand(
                "Planetares Terraforming wurde noch nicht erforscht.".to_string(),
            ));
        }
        let Some(colony_idx) = self
            .state
            .colonies
            .iter()
            .position(|c| c.id == colony_id && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };
        let planet_id = self.state.colonies[colony_idx].planet_id;
        let Some(biome) = self.state.galaxy.planet(planet_id).map(|p| p.biome) else {
            return Err(GameError::InvalidCommand(
                "Planet existiert nicht.".to_string(),
            ));
        };
        if next_terraform_biome(biome).is_none() {
            return Err(GameError::InvalidCommand(
                "Planet hat bereits das maximale Gaia-Biom erreicht.".to_string(),
            ));
        }
        if self.state.colonies[colony_idx]
            .build_queue
            .iter()
            .any(|q| matches!(q.target, BuildTarget::Terraform))
        {
            return Err(GameError::InvalidCommand(
                "Terraforming befindet sich bereits in der Bauqueue.".to_string(),
            ));
        }
        self.state.colonies[colony_idx]
            .build_queue
            .push(BuildQueueItem {
                target: BuildTarget::Terraform,
                progress: 0,
            });
        Ok(vec![GameEvent::TerraformQueued { colony_id }])
    }

    fn apply_terraform(&mut self, colony_id: ColonyId) -> Option<GameEvent> {
        let idx = self.state.colonies.iter().position(|c| c.id == colony_id)?;
        let planet_id = self.state.colonies[idx].planet_id;
        let mut upgraded = None;
        for sys in &mut self.state.galaxy.systems {
            if let Some(planet) = sys.planets.iter_mut().find(|p| p.id == planet_id) {
                if let Some(next) = next_terraform_biome(planet.biome) {
                    planet.biome = next;
                    upgraded = Some(next);
                }
                break;
            }
        }
        let new_biome = upgraded?;
        self.state.colonies[idx].max_population += 2;
        Some(GameEvent::PlanetTerraformed {
            colony_id,
            planet_id,
            new_biome,
        })
    }

    fn buyout_build_item(&mut self, colony_id: ColonyId) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(cost) = self.buyout_cost_for_colony(colony_id) else {
            return Err(GameError::InvalidCommand(
                "Kein kaufbares Bauprojekt in der Bauqueue.".to_string(),
            ));
        };
        if self.state.empire.credits < cost {
            return Err(GameError::InvalidCommand(format!(
                "Nicht genügend Credits für Buyout (benötigt: {cost} Cr)."
            )));
        }

        let Some(colony_idx) = self
            .state
            .colonies
            .iter()
            .position(|c| c.id == colony_id && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };

        self.state.empire.credits -= cost;
        let system_id = self.state.colonies[colony_idx].system_id;
        let done = self.state.colonies[colony_idx].build_queue.remove(0);

        let mut events = vec![GameEvent::BuildItemBoughtOut { colony_id, cost }];
        match done.target {
            BuildTarget::Building(building_id) => {
                self.state.colonies[colony_idx]
                    .buildings
                    .push(building_id.clone());
                events.push(GameEvent::BuildingCompleted {
                    colony_id,
                    building_id,
                });
            }
            BuildTarget::Ship(design_id) => {
                if let Some(design) = self.state.ship_design(design_id).cloned() {
                    let ship_id = ShipId(self.state.next_ship_id);
                    self.state.next_ship_id += 1;
                    let fleet_id = FleetId(self.state.next_fleet_id);
                    self.state.next_fleet_id += 1;
                    let ship = Ship::from_design(ship_id, &design);
                    self.state.fleets.push(Fleet {
                        id: fleet_id,
                        owner: player_id,
                        name: format!("{} {}", design.name, fleet_id.0),
                        ships: vec![ship],
                        status: FleetStatus::Orbiting(system_id),
                    });
                    events.push(GameEvent::ShipBuilt {
                        colony_id,
                        fleet_id,
                        ship_id,
                        design_id,
                    });
                }
            }
            BuildTarget::Freighter => {
                self.state.empire.freighters += FREIGHTERS_PER_BUILD;
                events.push(GameEvent::FreightersBuilt {
                    colony_id,
                    count: FREIGHTERS_PER_BUILD,
                });
            }
            BuildTarget::Terraform => {
                if let Some(ev) = self.apply_terraform(colony_id) {
                    events.push(ev);
                }
            }
            BuildTarget::Endless(_) => {}
        }

        Ok(events)
    }

    fn transfer_colonist(
        &mut self,
        from_colony: ColonyId,
        to_colony: ColonyId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        if from_colony == to_colony {
            return Err(GameError::InvalidCommand(
                "Quell- und Zielkolonie müssen unterschiedlich sein.".to_string(),
            ));
        }
        if self.state.empire.freighters == 0 {
            return Err(GameError::InvalidCommand(
                "Mindestens 1 Frachter für Kolonisten-Transfer benötigt.".to_string(),
            ));
        }

        let Some(from_idx) = self
            .state
            .colonies
            .iter()
            .position(|c| c.id == from_colony && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Quellkolonie {:?} nicht gefunden.",
                from_colony
            )));
        };
        let Some(to_idx) = self
            .state
            .colonies
            .iter()
            .position(|c| c.id == to_colony && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Zielkolonie {:?} nicht gefunden.",
                to_colony
            )));
        };

        if self.state.colonies[from_idx].population <= 1 {
            return Err(GameError::InvalidCommand(
                "Quellkolonie benötigt mindestens 2 Bevölkerungseinheiten für Transfer.".to_string(),
            ));
        }
        if self.state.colonies[to_idx].population >= self.state.colonies[to_idx].max_population {
            return Err(GameError::InvalidCommand(
                "Zielkolonie hat bereits die maximale Bevölkerung erreicht.".to_string(),
            ));
        }

        {
            let src = &mut self.state.colonies[from_idx];
            src.population -= 1;
            if src.workers > 0 {
                src.workers -= 1;
            } else if src.scientists > 0 {
                src.scientists -= 1;
            } else if src.farmers > 0 {
                src.farmers -= 1;
            }
        }
        {
            let dst = &mut self.state.colonies[to_idx];
            dst.population += 1;
            dst.workers += 1;
        }

        Ok(vec![GameEvent::ColonistTransferred {
            from_colony,
            to_colony,
        }])
    }

    fn move_fleet_for(
        &mut self,
        empire_id: EmpireId,
        fleet_id: FleetId,
        target_system: SystemId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(dest) = self.state.galaxy.system(target_system).cloned() else {
            return Err(GameError::InvalidCommand(format!(
                "Zielsystem {:?} existiert nicht.",
                target_system
            )));
        };

        let Some(fleet_idx) = self.state.fleets.iter().position(|f| f.id == fleet_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Flotte {:?} existiert nicht.",
                fleet_id
            )));
        };

        if self.state.fleets[fleet_idx].owner != empire_id {
            return Err(GameError::InvalidCommand(
                "Fremde Flotten können nicht gesteuert werden.".to_string(),
            ));
        }

        let origin_id = match self.state.fleets[fleet_idx].status {
            FleetStatus::Orbiting(sys) => sys,
            FleetStatus::InTransit { .. } => {
                return Err(GameError::InvalidCommand(
                    "Flotte befindet sich bereits im Transit.".to_string(),
                ));
            }
        };

        if origin_id == target_system {
            return Err(GameError::InvalidCommand(
                "Flotte befindet sich bereits in diesem System.".to_string(),
            ));
        }

        // M60: Im Hyperraum-Modus kürzesten Pfad über Hyperraum-Korridore bestimmen & Mehr-Sprung-Route merken.
        let (first_hop, remaining_hops) = if self.state.galaxy.hyperlane_mode {
            let Some(path) = self
                .state
                .galaxy
                .find_hyperlane_path(origin_id, target_system)
            else {
                return Err(GameError::InvalidCommand(format!(
                    "Kein Hyperraum-Pfad zu '{}' gefunden.",
                    dest.name
                )));
            };
            if path.len() < 2 {
                return Err(GameError::InvalidCommand(
                    "Flotte befindet sich bereits im Zielsystem.".to_string(),
                ));
            }
            (path[1], path[2..].to_vec())
        } else {
            (target_system, Vec::new())
        };

        let Some(first_dest) = self.state.galaxy.system(first_hop).cloned() else {
            return Err(GameError::InvalidCommand(format!(
                "Zielsystem {:?} nicht gefunden.",
                first_hop
            )));
        };

        let via_wormhole = self
            .state
            .galaxy
            .are_wormhole_connected(origin_id, first_hop)
            || self.state.are_jump_gates_linked(origin_id, first_hop);
        if !via_wormhole
            && !self
                .state
                .is_system_in_fleet_fuel_range(fleet_id, target_system)
        {
            return Err(GameError::InvalidCommand(format!(
                "Zielsystem '{}' liegt außerhalb der Treibstoff-Reichweite ({:.0}).",
                dest.name,
                self.state.fleet_fuel_range(fleet_id)
            )));
        }

        let Some(origin) = self.state.galaxy.system(origin_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Startsystem {:?} nicht gefunden.",
                origin_id
            )));
        };

        let speed = self.state.fleets[fleet_idx].speed();
        let turns = if via_wormhole {
            1
        } else {
            calculate_travel_turns(origin, &first_dest, speed)
        };

        self.state.fleets[fleet_idx].status = FleetStatus::InTransit {
            origin: origin_id,
            destination: first_hop,
            turns_remaining: turns,
            total_turns: turns,
        };
        if remaining_hops.is_empty() {
            self.state.fleet_routes.remove(&fleet_id);
        } else {
            self.state.fleet_routes.insert(fleet_id, remaining_hops);
        }
        if empire_id == self.state.empire.id {
            self.state.auto_explore_fleets.remove(&fleet_id);
        }

        Ok(vec![GameEvent::FleetDeparted {
            fleet_id,
            origin: origin_id,
            destination: first_hop,
            turns,
        }])
    }

    /// Schaltet den Auto-Erkunden-Modus einer Spieler-Flotte um (M55).
    /// Wenn die Flotte im Orbit ist und Auto-Erkunden aktiviert wird, startet sie sofort zum nächsten Ziel.
    fn toggle_auto_explore(&mut self, fleet_id: FleetId) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(fleet) = self
            .state
            .fleets
            .iter()
            .find(|f| f.id == fleet_id && f.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Eigene Flotte {:?} nicht gefunden.",
                fleet_id
            )));
        };

        if self.state.auto_explore_fleets.remove(&fleet_id) {
            return Ok(vec![GameEvent::AutoExploreToggled {
                fleet_id,
                enabled: false,
            }]);
        }

        let is_orbiting = fleet.orbiting_system().is_some();
        self.state.auto_explore_fleets.insert(fleet_id);
        let mut events = vec![GameEvent::AutoExploreToggled {
            fleet_id,
            enabled: true,
        }];

        if is_orbiting {
            self.dispatch_auto_explore_fleet(fleet_id, &mut events);
        }
        Ok(events)
    }

    /// Wählt für eine orbitierende Auto-Explore-Flotte deterministisch das nächste sichere `Detected`-Ziel
    /// in Treibstoffreichweite oder schaltet Auto-Erkunden ab, wenn keine Ziele mehr erreichbar sind.
    fn dispatch_auto_explore_fleet(&mut self, fleet_id: FleetId, events: &mut Vec<GameEvent>) {
        let player_id = self.state.empire.id;
        let Some(fleet_idx) = self
            .state
            .fleets
            .iter()
            .position(|f| f.id == fleet_id && f.owner == player_id)
        else {
            self.state.auto_explore_fleets.remove(&fleet_id);
            return;
        };
        let Some(origin_id) = self.state.fleets[fleet_idx].orbiting_system() else {
            return;
        };
        let Some(origin) = self.state.galaxy.system(origin_id).cloned() else {
            return;
        };

        // Bereits von eigenen Flotten im Transit angeflogene Ziele bevorzugen wir zu vermeiden.
        let claimed: std::collections::BTreeSet<SystemId> = self
            .state
            .fleets
            .iter()
            .filter_map(|f| {
                if f.owner == player_id {
                    match f.status {
                        FleetStatus::InTransit { destination, .. } => Some(destination),
                        FleetStatus::Orbiting(_) => None,
                    }
                } else {
                    None
                }
            })
            .collect();

        // Sichere Detected-Systeme in Reichweite sammeln (ohne bekannte feindliche Wächter/Flotten).
        let mut candidates: Vec<(bool, f32, SystemId)> = self
            .state
            .detected_systems
            .iter()
            .copied()
            .filter_map(|sys_id| {
                if sys_id == origin_id {
                    return None;
                }
                let via_wormhole = self
                    .state
                    .galaxy
                    .are_wormhole_connected(origin_id, sys_id);
                if !via_wormhole && !self.state.is_system_in_fleet_fuel_range(fleet_id, sys_id) {
                    return None;
                }
                let has_known_hostile = self.state.fleets_orbiting(sys_id).into_iter().any(|f| {
                    f.owner != player_id
                        && self.state.is_fleet_visible(f)
                        && !self.state.relations.iter().any(|r| {
                            r.empire_id == f.owner
                                && r.stance == crate::DiplomaticStance::Alliance
                        })
                });
                if has_known_hostile {
                    return None;
                }
                let dest = self.state.galaxy.system(sys_id)?;
                let dist = (dest.x - origin.x).hypot(dest.y - origin.y);
                let is_claimed = claimed.contains(&sys_id);
                Some((is_claimed, dist, sys_id))
            })
            .collect();

        candidates.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.total_cmp(&b.1))
                .then_with(|| a.2.cmp(&b.2))
        });

        let Some((_, _, target_system)) = candidates.first().copied() else {
            self.state.auto_explore_fleets.remove(&fleet_id);
            events.push(GameEvent::AutoExploreToggled {
                fleet_id,
                enabled: false,
            });
            return;
        };

        if let Some(dest) = self.state.galaxy.system(target_system).cloned() {
            let via_wormhole = self
                .state
                .galaxy
                .are_wormhole_connected(origin_id, target_system);
            let speed = self.state.fleets[fleet_idx].speed();
            let turns = if via_wormhole {
                1
            } else {
                calculate_travel_turns(&origin, &dest, speed)
            };
            self.state.fleets[fleet_idx].status = FleetStatus::InTransit {
                origin: origin_id,
                destination: target_system,
                turns_remaining: turns,
                total_turns: turns,
            };
            events.push(GameEvent::FleetDeparted {
                fleet_id,
                origin: origin_id,
                destination: target_system,
                turns,
            });
        }
    }

    /// Setzt geplante Mehr-Sprung-Hyperraum-Routen für eingetroffene, überlebende Flotten fort (M60).
    fn advance_fleet_routes(&mut self, events: &mut Vec<GameEvent>) {
        // Zerstörte Flotten aus der Routen-Tabelle entfernen.
        self.state
            .fleet_routes
            .retain(|fid, hops| !hops.is_empty() && self.state.fleets.iter().any(|f| f.id == *fid));

        let routed_ids: Vec<FleetId> = self.state.fleet_routes.keys().copied().collect();
        for fleet_id in routed_ids {
            let Some(fleet_idx) = self.state.fleets.iter().position(|f| f.id == fleet_id) else {
                self.state.fleet_routes.remove(&fleet_id);
                continue;
            };
            let Some(origin_id) = self.state.fleets[fleet_idx].orbiting_system() else {
                continue;
            };
            let next_hop = self
                .state
                .fleet_routes
                .get_mut(&fleet_id)
                .and_then(|hops| if hops.is_empty() { None } else { Some(hops.remove(0)) });
            if self
                .state
                .fleet_routes
                .get(&fleet_id)
                .is_some_and(Vec::is_empty)
            {
                self.state.fleet_routes.remove(&fleet_id);
            }
            let Some(hop_id) = next_hop else {
                continue;
            };
            if hop_id == origin_id {
                continue;
            }
            let (Some(orig), Some(dest)) = (
                self.state.galaxy.system(origin_id).cloned(),
                self.state.galaxy.system(hop_id).cloned(),
            ) else {
                continue;
            };
            let via_wormhole = self.state.galaxy.are_wormhole_connected(origin_id, hop_id);
            let speed = self.state.fleets[fleet_idx].speed();
            let turns = if via_wormhole {
                1
            } else {
                calculate_travel_turns(&orig, &dest, speed)
            };
            self.state.fleets[fleet_idx].status = FleetStatus::InTransit {
                origin: origin_id,
                destination: hop_id,
                turns_remaining: turns,
                total_turns: turns,
            };
            events.push(GameEvent::FleetDeparted {
                fleet_id,
                origin: origin_id,
                destination: hop_id,
                turns,
            });
        }
    }

    /// Verarbeitet alle aktiven Auto-Explore-Flotten des Spielers beim Rundenende (M55).
    fn process_auto_explore_fleets(&mut self, events: &mut Vec<GameEvent>) {
        let player_id = self.state.empire.id;
        // Zerstörte oder nicht mehr eigene Flotten bereinigen.
        self.state.auto_explore_fleets.retain(|fid| {
            self.state
                .fleets
                .iter()
                .any(|f| f.id == *fid && f.owner == player_id)
        });
        let active_ids: Vec<FleetId> = self.state.auto_explore_fleets.iter().copied().collect();
        for fleet_id in active_ids {
            self.dispatch_auto_explore_fleet(fleet_id, events);
        }
    }

    fn split_fleet(
        &mut self,
        fleet_id: FleetId,
        ship_id: ShipId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(fleet_idx) = self
            .state
            .fleets
            .iter()
            .position(|f| f.id == fleet_id && f.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Flotte {:?} nicht gefunden.",
                fleet_id
            )));
        };

        let system_id = match self.state.fleets[fleet_idx].status {
            FleetStatus::Orbiting(sys) => sys,
            FleetStatus::InTransit { .. } => {
                return Err(GameError::InvalidCommand(
                    "Flotten im Transit können nicht aufgeteilt werden.".to_string(),
                ));
            }
        };

        if self.state.fleets[fleet_idx].ships.len() < 2 {
            return Err(GameError::InvalidCommand(
                "Eine Flotte benötigt mindestens 2 Schiffe zum Aufteilen.".to_string(),
            ));
        }

        let Some(ship_pos) = self.state.fleets[fleet_idx]
            .ships
            .iter()
            .position(|s| s.id == ship_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Schiff {:?} nicht in Flotte {:?}.",
                ship_id, fleet_id
            )));
        };

        let ship = self.state.fleets[fleet_idx].ships.remove(ship_pos);
        let new_fleet_id = FleetId(self.state.next_fleet_id);
        self.state.next_fleet_id += 1;
        let new_name = format!("{} #{}", ship.name, new_fleet_id.0);
        self.state.fleets.push(Fleet {
            id: new_fleet_id,
            owner: player_id,
            name: new_name,
            ships: vec![ship],
            status: FleetStatus::Orbiting(system_id),
        });

        Ok(vec![GameEvent::FleetSplit {
            source_fleet: fleet_id,
            new_fleet: new_fleet_id,
            ship_id,
        }])
    }

    fn merge_fleets(
        &mut self,
        source_fleet: FleetId,
        target_fleet: FleetId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        if source_fleet == target_fleet {
            return Err(GameError::InvalidCommand(
                "Quell- und Zielflotte müssen unterschiedlich sein.".to_string(),
            ));
        }

        let Some(src_idx) = self
            .state
            .fleets
            .iter()
            .position(|f| f.id == source_fleet && f.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Quellflotte {:?} nicht gefunden.",
                source_fleet
            )));
        };
        let Some(dst_idx) = self
            .state
            .fleets
            .iter()
            .position(|f| f.id == target_fleet && f.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Zielflotte {:?} nicht gefunden.",
                target_fleet
            )));
        };

        let (Some(src_sys), Some(dst_sys)) = (
            self.state.fleets[src_idx].orbiting_system(),
            self.state.fleets[dst_idx].orbiting_system(),
        ) else {
            return Err(GameError::InvalidCommand(
                "Nur Flotten im Orbit können zusammengelegt werden.".to_string(),
            ));
        };

        if src_sys != dst_sys {
            return Err(GameError::InvalidCommand(
                "Beide Flotten müssen im selben Sternensystem sein.".to_string(),
            ));
        }

        let moved_ships = std::mem::take(&mut self.state.fleets[src_idx].ships);
        self.state.fleets[dst_idx].ships.extend(moved_ships);
        self.state.fleets.remove(src_idx);

        Ok(vec![GameEvent::FleetsMerged {
            source_fleet,
            target_fleet,
        }])
    }

    fn scrap_ship(
        &mut self,
        fleet_id: FleetId,
        ship_id: ShipId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(fleet_idx) = self
            .state
            .fleets
            .iter()
            .position(|f| f.id == fleet_id && f.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Flotte {:?} nicht gefunden.",
                fleet_id
            )));
        };

        if self.state.fleets[fleet_idx].orbiting_system().is_none() {
            return Err(GameError::InvalidCommand(
                "Schiffe im Transit können nicht verschrottet werden.".to_string(),
            ));
        }

        let Some(ship_pos) = self.state.fleets[fleet_idx]
            .ships
            .iter()
            .position(|s| s.id == ship_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Schiff {:?} nicht in Flotte {:?}.",
                ship_id, fleet_id
            )));
        };

        let ship = self.state.fleets[fleet_idx].ships.remove(ship_pos);
        let credits_gained = (ship.max_hp / 2).max(5) as i32;
        self.state.empire.credits += credits_gained;

        if self.state.fleets[fleet_idx].ships.is_empty() {
            self.state.fleets.remove(fleet_idx);
        }

        Ok(vec![GameEvent::ShipScrapped {
            fleet_id,
            ship_id,
            credits_gained,
        }])
    }

    fn scrap_ships(&mut self, ships: Vec<(FleetId, ShipId)>) -> Result<Vec<GameEvent>, GameError> {
        if ships.is_empty() {
            return Err(GameError::InvalidCommand(
                "Keine Schiffe zum Verschrotten ausgewählt.".to_string(),
            ));
        }
        let player_id = self.state.empire.id;
        // Vorab atomar validieren, damit bei ungültigem Eintrag kein Teilzustand entsteht.
        for &(fleet_id, ship_id) in &ships {
            let Some(fleet) = self
                .state
                .fleets
                .iter()
                .find(|f| f.id == fleet_id && f.owner == player_id)
            else {
                return Err(GameError::InvalidCommand(format!(
                    "Flotte {:?} nicht gefunden.",
                    fleet_id
                )));
            };
            if fleet.orbiting_system().is_none() {
                return Err(GameError::InvalidCommand(
                    "Schiffe im Transit können nicht verschrottet werden.".to_string(),
                ));
            }
            if !fleet.ships.iter().any(|s| s.id == ship_id) {
                return Err(GameError::InvalidCommand(format!(
                    "Schiff {:?} nicht in Flotte {:?}.",
                    ship_id, fleet_id
                )));
            }
        }
        let mut all_events = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for (fleet_id, ship_id) in ships {
            if seen.insert((fleet_id.0, ship_id.0)) {
                all_events.extend(self.scrap_ship(fleet_id, ship_id)?);
            }
        }
        Ok(all_events)
    }

    fn colonize_planet_for(
        &mut self,
        empire_id: EmpireId,
        fleet_id: FleetId,
        planet_id: PlanetId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(fleet_idx) = self.state.fleets.iter().position(|f| f.id == fleet_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Flotte {:?} existiert nicht.",
                fleet_id
            )));
        };

        if self.state.fleets[fleet_idx].owner != empire_id {
            return Err(GameError::InvalidCommand(
                "Fremde Flotten können nicht kolonisieren.".to_string(),
            ));
        }

        let Some(system_id) = self.state.fleets[fleet_idx].orbiting_system() else {
            return Err(GameError::InvalidCommand(
                "Flotte muss im Orbit eines Systems sein, um zu kolonisieren.".to_string(),
            ));
        };

        let Some(colony_ship_idx) = self.state.fleets[fleet_idx]
            .ships
            .iter()
            .position(|s| s.can_colonize)
        else {
            return Err(GameError::InvalidCommand(
                "Diese Flotte enthält kein Kolonieschiff.".to_string(),
            ));
        };

        let Some(system) = self.state.galaxy.system(system_id) else {
            return Err(GameError::InvalidCommand(format!(
                "System {:?} existiert nicht.",
                system_id
            )));
        };

        let Some(planet) = system.planets.iter().find(|p| p.id == planet_id).cloned() else {
            return Err(GameError::InvalidCommand(
                "Der gewählte Planet befindet sich nicht im aktuellen System der Flotte."
                    .to_string(),
            ));
        };

        if self.state.colony_on_planet(planet_id).is_some() {
            return Err(GameError::InvalidCommand(
                "Dieser Planet ist bereits kolonisiert.".to_string(),
            ));
        }

        // Kolonieschiff verbrauchen; leere Flotte entfernen.
        self.state.fleets[fleet_idx].ships.remove(colony_ship_idx);
        if self.state.fleets[fleet_idx].ships.is_empty() {
            self.state.fleets.remove(fleet_idx);
        }

        let colony_id = ColonyId(self.state.next_colony_id);
        self.state.next_colony_id += 1;

        let max_pop_bonus = self
            .state
            .empire_by_id(empire_id)
            .map_or(0, |e| e.modifiers.max_pop_bonus);
        let mut new_colony = Colony::new_outpost(colony_id, system_id, &planet, empire_id);
        new_colony.apply_max_pop_bonus(max_pop_bonus);
        self.state.colonies.push(new_colony);
        self.state.mark_system_explored(empire_id, system_id);

        let mut emitted = vec![GameEvent::PlanetColonized {
            colony_id,
            system_id,
            planet_id,
        }];
        if empire_id == self.state.empire.id {
            emitted.extend(events::trigger_events(
                EventTrigger::OnColonyFounded,
                EventContext {
                    system_id: Some(system_id),
                    planet_id: Some(planet_id),
                    colony_id: Some(colony_id),
                },
                &mut self.state,
                &self.db,
            ));
        }

        Ok(emitted)
    }

    fn select_research_for(
        &mut self,
        empire_id: EmpireId,
        tech_id: TechId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(empire) = self.state.empire_by_id_mut(empire_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Imperium {:?} existiert nicht.",
                empire_id
            )));
        };
        empire
            .research
            .select_research(tech_id.clone(), &self.db)?;
        Ok(vec![GameEvent::ResearchSelected { tech_id }])
    }

    fn end_turn(&mut self) -> Result<Vec<GameEvent>, GameError> {
        if self.state.game_result.is_some() {
            return Err(GameError::InvalidCommand(
                "Das Spiel ist bereits beendet.".to_string(),
            ));
        }
        if self.state.active_tactical_combat.is_some() {
            return Err(GameError::InvalidCommand(
                "Aktive 2D-Taktikschlacht muss zuerst abgeschlossen werden.".to_string(),
            ));
        }
        if self.state.active_council.is_some() {
            return Err(GameError::InvalidCommand(
                "Die Abstimmung im Galaktischen Rat muss zuerst abgeschlossen werden.".to_string(),
            ));
        }
        self.state.bombarded_fleets_this_turn.clear();
        if self.state.has_blocking_events() {
            return Err(GameError::InvalidCommand(
                "Offenes Pflicht-Event muss zuerst entschieden werden.".to_string(),
            ));
        }

        // 0. KI-Fraktionen generieren und führen ihre Runden-Kommandos aus.
        let ai_ids: Vec<EmpireId> = self.state.ai_empires.iter().map(|e| e.id).collect();
        for ai_id in ai_ids {
            let ai_cmds = ai::generate_ai_commands(&self.state, &self.db, ai_id);
            for cmd in ai_cmds {
                let _ = self.execute_ai_command(ai_id, cmd);
            }
        }

        let mut events = Vec::new();
        let mut credits_delta: i32 = 0;
        let mut research_delta: i32 = 0;
        let mut ai_deltas: Vec<(EmpireId, i32, i32)> = Vec::new();
        let mut newly_explored_systems = Vec::new();
        let mut built_ships: Vec<(ColonyId, SystemId, EmpireId, ShipDesignId)> = Vec::new();
        let mut built_freighters: Vec<(ColonyId, EmpireId)> = Vec::new();

        // 1a. Kolonie-Erträge vorab berechnen & Frachter-Nahrungsausgleich pro Imperium durchführen.
        let colony_count = self.state.colonies.len();
        let mut computed_yields: Vec<Option<(ColonyYields, RaceModifiers)>> =
            vec![None; colony_count];
        for (idx, colony) in self.state.colonies.iter().enumerate() {
            let Some(planet) = self.state.galaxy.planet(colony.planet_id) else {
                continue;
            };
            let (owner_modifiers, owner_tax) = self
                .state
                .empire_by_id(colony.owner)
                .map(|e| (e.effective_modifiers(), e.tax_rate))
                .unwrap_or_default();
            let yields =
                colony.yields_with_economy(planet, &self.db, &owner_modifiers, owner_tax);
            computed_yields[idx] = Some((yields, owner_modifiers));
        }

        // Frachter-Nahrungsausgleich: Überschuss-Kolonien speisen Mangel-Kolonien desselben Imperiums.
        let mut adjusted_food_net: Vec<i32> = computed_yields
            .iter()
            .map(|opt| opt.map_or(0, |(y, _)| y.food_net))
            .collect();
        let mut empire_ids: Vec<EmpireId> = vec![self.state.empire.id];
        empire_ids.extend(self.state.ai_empires.iter().map(|e| e.id));
        for eid in empire_ids {
            let freighter_capacity = self
                .state
                .empire_by_id(eid)
                .map_or(0, |e| (e.freighters * 2) as i32);
            if freighter_capacity <= 0 {
                continue;
            }
            let mut surplus_pool = 0_i32;
            for (idx, colony) in self.state.colonies.iter().enumerate() {
                if colony.owner == eid && adjusted_food_net[idx] > 0 {
                    surplus_pool += adjusted_food_net[idx];
                }
            }
            let mut remaining_ship = surplus_pool.min(freighter_capacity);
            if remaining_ship <= 0 {
                continue;
            }
            for (idx, colony) in self.state.colonies.iter().enumerate() {
                if colony.owner == eid && adjusted_food_net[idx] < 0 && remaining_ship > 0 {
                    let needed = -adjusted_food_net[idx];
                    let delivered = needed.min(remaining_ship);
                    adjusted_food_net[idx] += delivered;
                    remaining_ship -= delivered;
                }
            }
        }

        // 1b. Kolonien verarbeiten (Erträge, Bauqueue, Housing & Wachstum).
        let mut terraformed_colonies = Vec::new();
        for (idx, colony) in self.state.colonies.iter_mut().enumerate() {
            let Some((yields, owner_modifiers)) = computed_yields[idx] else {
                continue;
            };

            if colony.owner == self.state.empire.id {
                credits_delta += yields.credits;
                research_delta += yields.research;
            } else if let Some((_, cr, rp)) = ai_deltas.iter_mut().find(|(id, _, _)| *id == colony.owner)
            {
                *cr += yields.credits;
                *rp += yields.research;
            } else {
                ai_deltas.push((colony.owner, yields.credits, yields.research));
            }

            let completed =
                colony.advance_build_queue(yields.production, &self.db, &self.state.ship_designs);
            for target in completed {
                match target {
                    BuildTarget::Building(building_id) => {
                        events.push(GameEvent::BuildingCompleted {
                            colony_id: colony.id,
                            building_id,
                        });
                    }
                    BuildTarget::Ship(design_id) => {
                        built_ships.push((colony.id, colony.system_id, colony.owner, design_id));
                    }
                    BuildTarget::Freighter => {
                        built_freighters.push((colony.id, colony.owner));
                    }
                    BuildTarget::Terraform => {
                        terraformed_colonies.push(colony.id);
                    }
                    BuildTarget::Endless(_) => {}
                }
            }

            if yields.housing_growth_bonus > 0 && colony.population < colony.max_population {
                colony.growth_progress += yields.housing_growth_bonus;
            }

            if let Some(new_population) = colony
                .advance_population_with_modifiers(adjusted_food_net[idx], &owner_modifiers)
            {
                events.push(GameEvent::ColonyPopulationChanged {
                    colony_id: colony.id,
                    new_population,
                });
            }

            // M41: Kolonie-Auto-Verwalter füllt leere Bauschleife automatisch.
            if colony.owner == self.state.empire.id
                && colony.auto_build != ColonyAutoBuild::Manual
                && colony.build_queue.is_empty()
            {
                if let Some(next_bld) = colony
                    .pick_auto_build_building(&self.state.empire.research.unlocked_techs, &self.db)
                {
                    colony.build_queue.push(BuildQueueItem {
                        target: BuildTarget::Building(next_bld.clone()),
                        progress: 0,
                    });
                    events.push(GameEvent::BuildingQueued {
                        colony_id: colony.id,
                        building_id: next_bld,
                    });
                }
            }
        }

        for (colony_id, owner) in built_freighters {
            if let Some(emp) = self.state.empire_by_id_mut(owner) {
                emp.freighters += FREIGHTERS_PER_BUILD;
            }
            events.push(GameEvent::FreightersBuilt {
                colony_id,
                count: FREIGHTERS_PER_BUILD,
            });
        }

        for colony_id in terraformed_colonies {
            if let Some(ev) = self.apply_terraform(colony_id) {
                events.push(ev);
            }
        }

        // Fertiggestellte Schiffe als neue Flotten im Orbit der jeweiligen Kolonie spawnen
        // und bei gesetztem Sammelpunkt (M41) automatisch dorthin entsenden.
        for (colony_id, system_id, owner, design_id) in built_ships {
            if let Some(design) = self.state.ship_design(design_id).cloned() {
                let fleet_id = FleetId(self.state.next_fleet_id);
                self.state.next_fleet_id += 1;
                let ship_id = ShipId(self.state.next_ship_id);
                self.state.next_ship_id += 1;
                let ship = Ship::from_design(ship_id, &design);
                let ship_speed = ship.speed;

                let rally_dst = self
                    .state
                    .colonies
                    .iter()
                    .find(|c| c.id == colony_id)
                    .and_then(|c| c.rally_point);

                let mut status = FleetStatus::Orbiting(system_id);
                if owner == self.state.empire.id {
                    if let Some(dst) = rally_dst {
                        if dst != system_id && self.is_system_in_player_fuel_range(dst) {
                            if let (Some(a), Some(b)) = (
                                self.state.galaxy.system(system_id),
                                self.state.galaxy.system(dst),
                            ) {
                                let dist = (a.x - b.x).hypot(a.y - b.y);
                                let speed = (ship_speed * 20.0).max(1.0);
                                let turns = (dist / speed).ceil().max(1.0) as u32;
                                status = FleetStatus::InTransit {
                                    origin: system_id,
                                    destination: dst,
                                    turns_remaining: turns,
                                    total_turns: turns,
                                };
                                self.state.rally_fleets.insert(fleet_id);
                            }
                        }
                    }
                }

                self.state.fleets.push(Fleet {
                    id: fleet_id,
                    owner,
                    name: format!("{} #{}", design.name, fleet_id.0),
                    ships: vec![ship],
                    status,
                });

                events.push(GameEvent::ShipBuilt {
                    colony_id,
                    fleet_id,
                    ship_id,
                    design_id,
                });
            }
        }

        // 2. Flotten bewegen & neu erreichte Systeme aufdecken (M54: 3-stufiger Fog of War).
        let mut arrived_for_exploration: Vec<(EmpireId, SystemId)> = Vec::new();
        for fleet in &mut self.state.fleets {
            if let FleetStatus::InTransit {
                origin,
                destination,
                turns_remaining,
                total_turns,
            } = fleet.status
            {
                let next_remaining = turns_remaining.saturating_sub(1);
                if next_remaining == 0 {
                    fleet.status = FleetStatus::Orbiting(destination);
                    events.push(GameEvent::FleetArrived {
                        fleet_id: fleet.id,
                        system_id: destination,
                    });
                    arrived_for_exploration.push((fleet.owner, destination));
                } else {
                    fleet.status = FleetStatus::InTransit {
                        origin,
                        destination,
                        turns_remaining: next_remaining,
                        total_turns,
                    };
                }
            }
        }
        let player_id = self.state.empire.id;
        for (owner, destination) in arrived_for_exploration {
            let newly = self.state.mark_system_explored(owner, destination);
            if owner == player_id && newly {
                newly_explored_systems.push(destination);
                events.push(GameEvent::SystemExplored {
                    system_id: destination,
                });
            }
        }

        // M41: Eingetroffene Sammelpunkt-Flotten automatisch mit bestehenden eigenen Flotten im Orbit vereinen.
        let arrived_rally: Vec<(FleetId, SystemId)> = self
            .state
            .fleets
            .iter()
            .filter_map(|f| {
                if f.owner == self.state.empire.id && self.state.rally_fleets.contains(&f.id) {
                    f.orbiting_system().map(|sys| (f.id, sys))
                } else {
                    None
                }
            })
            .collect();
        for (src_id, sys_id) in arrived_rally {
            self.state.rally_fleets.remove(&src_id);
            let target_id = self
                .state
                .fleets
                .iter()
                .find(|f| {
                    f.owner == self.state.empire.id
                        && f.id != src_id
                        && f.orbiting_system() == Some(sys_id)
                })
                .map(|f| f.id);
            if let Some(dst_id) = target_id {
                if let Some(src_pos) = self.state.fleets.iter().position(|f| f.id == src_id) {
                    let mut ships = self.state.fleets.remove(src_pos).ships;
                    if let Some(dst) = self.state.fleets.iter_mut().find(|f| f.id == dst_id) {
                        dst.ships.append(&mut ships);
                    }
                }
            }
        }

        // 2b. Raumkämpfe in Systemen mit feindlichen Flotten/Sternenbasen auswerten.
        if self.state.tactical_combat_enabled {
            if let Some(ev) = tactical::start_next_tactical_battle(&mut self.state) {
                events.push(ev);
            }
        } else {
            events.extend(combat::resolve_system_combats(&mut self.state));
        }

        // 2b+. Mehr-Sprung-Hyperraum-Routen fortsetzen (M60) & Auto-Explore-Flotten steuern (M55).
        self.advance_fleet_routes(&mut events);
        self.process_auto_explore_fleets(&mut events);

        // 2c. Diplomatie & Handelsabkommen + Endgame-Krise (M42) fortschreiben.
        let (trade_bonus, ai_trade_bonuses) = diplomacy::advance_diplomacy_turn(&mut self.state);
        let crisis_events = diplomacy::advance_crisis_turn(&mut self.state);
        events.extend(crisis_events);
        let midgame_events = diplomacy::advance_midgame_and_precursor_turn(&mut self.state);
        events.extend(midgame_events);
        credits_delta += trade_bonus;
        for (ai_id, bonus) in ai_trade_bonuses {
            if let Some((_, cr, _)) = ai_deltas.iter_mut().find(|(id, _, _)| *id == ai_id) {
                *cr += bonus;
            } else {
                ai_deltas.push((ai_id, bonus, 0));
            }
        }

        // 2d. Anführer-Unterhalt, Kolonie-Verwalter-Boni, XP & Spionage fortschreiben.
        let mut gov_credits = 0_i32;
        let mut gov_research = 0_i32;
        for leader in &self.state.hired_leaders {
            if let LeaderAssignment::Colony(cid) = leader.assignment {
                if self
                    .state
                    .colonies
                    .iter()
                    .any(|c| c.id == cid && c.owner == self.state.empire.id)
                {
                    gov_credits += leader.effective_credits();
                    gov_research += leader.effective_research();
                }
            }
            let (c_cr, c_rp, _) = leader.council_bonuses();
            gov_credits += c_cr;
            gov_research += c_rp;
        }
        let (leader_upkeep, leader_events) = leaders::advance_leaders_turn(&mut self.state);
        let (spy_upkeep, spy_events) = espionage::advance_espionage_turn(&mut self.state, &self.db);
        let (route_cr, market_events) = market::advance_market_turn(&mut self.state, &self.db);
        let (mega_cr, mega_rp, mega_events) =
            megastructures::advance_megastructures_turn(&mut self.state, &self.db);
        let arch_events = archaeology::advance_archaeology_turn(&mut self.state);
        events.extend(arch_events);
        let edict_upkeep = self.state.empire.edict_upkeep();
        credits_delta +=
            gov_credits + mega_cr + route_cr - leader_upkeep - spy_upkeep - edict_upkeep;
        research_delta += gov_research + mega_rp;
        // M68/M72: Einfluss pro Runde inkl. innenpolitischer Fraktionen gutschreiben
        let player_colonies = self
            .state
            .colonies
            .iter()
            .filter(|c| c.owner == self.state.empire.id)
            .count();
        let inf_gain = (politics::influence_per_turn_for_colonies(player_colonies)
            + politics::total_faction_influence_delta(&self.state))
        .max(0);
        self.state.empire.influence += inf_gain;
        self.state.federation_fleet_cooldown =
            self.state.federation_fleet_cooldown.saturating_sub(1);
        events.extend(leader_events);
        events.extend(spy_events);
        events.extend(market_events);
        events.extend(mega_events);

        self.state.empire.credits += credits_delta;
        self.state.empire.research_points += research_delta;

        // KI-Ressourcen & KI-Forschung fortschreiben.
        for (ai_id, ai_cr, ai_rp) in ai_deltas {
            if let Some(ai_emp) = self.state.empire_by_id_mut(ai_id) {
                ai_emp.credits += ai_cr;
                ai_emp.research_points += ai_rp;
                let ai_creative = ai_emp.modifiers.creative;
                ai_emp.research.advance(ai_rp, &self.db, ai_creative);
            }
        }

        // 3. Forschungspunkte in alle aktiven Disziplin-Slots investieren (M80).
        let mut tech_completed = false;
        let player_creative = self.state.empire.modifiers.creative;
        let completed_techs =
            self.state
                .empire
                .research
                .advance_all(research_delta, &self.db, player_creative);
        for tech_id in completed_techs {
            tech_completed = true;
            events.push(GameEvent::TechResearched { tech_id });
        }

        self.state.turn += 1;
        self.state.record_history_snapshot(&self.db);

        // 4. Events für Erkundungen, Tech-Abschluss und Rundenstart auswerten.
        for system_id in newly_explored_systems {
            events.extend(events::trigger_events(
                EventTrigger::OnSystemExplored,
                EventContext {
                    system_id: Some(system_id),
                    ..EventContext::default()
                },
                &mut self.state,
                &self.db,
            ));
        }

        if tech_completed {
            events.extend(events::trigger_events(
                EventTrigger::OnTechResearched,
                EventContext::default(),
                &mut self.state,
                &self.db,
            ));
        }

        events.extend(events::trigger_events(
            EventTrigger::OnTurnStart,
            EventContext::default(),
            &mut self.state,
            &self.db,
        ));

        // 5. Sieg-/Niederlage-Bedingungen & Galaktischen Rat prüfen.
        if let Some(result) = self.evaluate_victory_conditions() {
            self.state.game_result = Some(result.clone());
            events.push(GameEvent::GameEnded { result });
        } else if let Some(council_ev) = espionage::maybe_convene_council(&mut self.state) {
            events.push(council_ev);
        }

        events.push(GameEvent::TurnEnded {
            new_turn: self.state.turn,
            credits_delta,
            research_delta,
        });

        Ok(events)
    }

    fn evaluate_victory_conditions(&self) -> Option<GameResult> {
        let player_id = self.state.empire.id;
        let player_colonies = self
            .state
            .colonies
            .iter()
            .filter(|c| c.owner == player_id)
            .count();

        if player_colonies == 0 {
            let winner = self
                .state
                .ai_empires
                .iter()
                .filter(|ai| self.state.colonies.iter().any(|c| c.owner == ai.id))
                .max_by_key(|ai| self.state.empire_score(ai.id))
                .or_else(|| self.state.ai_empires.first())
                .map_or((PIRATE_EMPIRE_ID, "Gegner".to_string()), |ai| {
                    (ai.id, ai.name.clone())
                });
            return Some(GameResult {
                winner: winner.0,
                winner_name: winner.1,
                kind: VictoryKind::Conquest,
                turn: self.state.turn,
            });
        }

        if !self.state.ai_empires.is_empty() {
            let surviving_ai_colonies = self
                .state
                .colonies
                .iter()
                .filter(|c| self.state.ai_empires.iter().any(|ai| ai.id == c.owner))
                .count();
            if surviving_ai_colonies == 0 {
                return Some(GameResult {
                    winner: player_id,
                    winner_name: self.state.empire.name.clone(),
                    kind: VictoryKind::Conquest,
                    turn: self.state.turn,
                });
            }
        }

        if !self.db.techs.is_empty() {
            if self.state.empire.research.has_completed_tech_tree(&self.db) {
                return Some(GameResult {
                    winner: player_id,
                    winner_name: self.state.empire.name.clone(),
                    kind: VictoryKind::Technology,
                    turn: self.state.turn,
                });
            }
            for ai in &self.state.ai_empires {
                if ai.research.has_completed_tech_tree(&self.db) {
                    return Some(GameResult {
                        winner: ai.id,
                        winner_name: ai.name.clone(),
                        kind: VictoryKind::Technology,
                        turn: self.state.turn,
                    });
                }
            }
        }

        // M102: Optionaler Punktesieg bei Erreichen des Rundenlimits (falls nicht im Endlos-Modus)
        if !self.state.endless_mode {
            if let Some(limit) = self.state.turn_limit {
                if self.state.turn >= limit {
                    let mut best = (
                        self.state.empire.id,
                        self.state.empire.name.clone(),
                        self.state.empire_score(self.state.empire.id),
                    );
                    for ai in &self.state.ai_empires {
                        let sc = self.state.empire_score(ai.id);
                        if sc > best.2 {
                            best = (ai.id, ai.name.clone(), sc);
                        }
                    }
                    return Some(GameResult {
                        winner: best.0,
                        winner_name: best.1,
                        kind: VictoryKind::Score,
                        turn: self.state.turn,
                    });
                }
            }
        }

        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_engine(seed: u64) -> GameEngine {
        GameEngine::new(seed).expect("Eingebettete Spieldaten müssen valide sein")
    }

    #[test]
    fn embedded_game_database_loads_and_validates() {
        let db =
            GameDatabase::load_embedded().expect("Eingebettete .ron-Dateien müssen valide sein");
        assert!(!db.buildings.is_empty());
        assert!(!db.techs.is_empty());
        assert!(!db.hulls.is_empty());
        assert!(!db.weapons.is_empty());
        assert!(db.building(&BuildingId("hydroponic_farm".to_string())).is_some());
    }

    #[test]
    fn database_rejects_broken_tech_reference_and_duplicate_ids() {
        let bad_buildings = r#"[(
            id: "bad_b",
            name: "Kaputt",
            description: "Fehlende Tech",
            cost: 10,
            maintenance: 0,
            food_bonus: 0,
            production_bonus: 0,
            research_bonus: 0,
            credits_bonus: 0,
            required_tech: Some("nonexistent_tech"),
        )]"#;

        let err = GameDatabase::from_ron_sources(bad_buildings, "[]", "[]", "[]");
        assert!(matches!(err, Err(DataError::UnknownTechReference { .. })));

        let dup_techs = r#"[
            (id: "t1", name: "A", category: "X", cost: 10, prerequisites: []),
            (id: "t1", name: "B", category: "X", cost: 20, prerequisites: []),
        ]"#;
        let err_dup = GameDatabase::from_ron_sources("[]", dup_techs, "[]", "[]");
        assert!(matches!(err_dup, Err(DataError::DuplicateId { .. })));
    }

    #[test]
    fn initial_state_starts_with_home_colony_starter_fleets_and_fog_of_war() {
        let engine = test_engine(42);
        assert_eq!(engine.state().turn, 1);
        assert_eq!(engine.state().seed, 42);
        assert_eq!(engine.state().galaxy.systems.len(), DEFAULT_SYSTEM_COUNT);
        let player_colonies = engine
            .state()
            .colonies
            .iter()
            .filter(|c| c.owner == engine.state().empire.id)
            .count();
        assert_eq!(player_colonies, 1);
        assert_eq!(engine.state().ai_empires.len(), 1);
        let player_fleets = engine
            .state()
            .fleets
            .iter()
            .filter(|f| f.owner == engine.state().empire.id)
            .count();
        assert_eq!(player_fleets, 2);

        // Nur Heimatsystem ist initial erkundet.
        assert!(engine.state().is_explored(SystemId(0)));
        assert!(!engine.state().is_explored(SystemId(1)));

        let home = &engine.state().colonies[0];
        assert_eq!(home.system_id, SystemId(0));
        assert_eq!(home.population, HOME_START_POPULATION);
        assert_eq!(home.farmers + home.workers + home.scientists, home.population);
        assert!(engine.state().system_has_colony(SystemId(0)));
    }

    #[test]
    fn noop_command_keeps_state_and_emits_event() {
        let mut engine = test_engine(1337);
        let before = engine.state().clone();

        let events = engine
            .execute(GameCommand::NoOp)
            .expect("NoOp darf nicht fehlschlagen");

        assert_eq!(events, vec![GameEvent::NoOpExecuted]);
        assert_eq!(engine.state(), &before);
    }

    #[test]
    fn new_game_is_deterministic_for_identical_seed() {
        let mut engine_a = test_engine(1);
        let mut engine_b = test_engine(999);

        let events_a = engine_a
            .execute(GameCommand::NewGame {
                seed: 2026,
                system_count: 32,
            })
            .expect("NewGame muss erfolgreich sein");
        let events_b = engine_b
            .execute(GameCommand::NewGame {
                seed: 2026,
                system_count: 32,
            })
            .expect("NewGame muss erfolgreich sein");

        assert_eq!(
            events_a,
            vec![GameEvent::GalaxyGenerated {
                seed: 2026,
                system_count: 32
            }]
        );
        assert_eq!(events_a, events_b);
        assert_eq!(engine_a.state(), engine_b.state());
    }

    #[test]
    fn different_seeds_produce_different_galaxies() {
        let galaxy_a = Galaxy::generate(10, 24);
        let galaxy_b = Galaxy::generate(11, 24);
        assert_ne!(galaxy_a, galaxy_b);
    }

    #[test]
    fn generated_stars_respect_minimum_distance_and_home_guarantee() {
        let galaxy = Galaxy::generate(777, 40);
        assert_eq!(galaxy.systems.len(), 40);

        for (i, a) in galaxy.systems.iter().enumerate() {
            for b in &galaxy.systems[(i + 1)..] {
                let dist = ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt();
                assert!(
                    dist >= MIN_STAR_DISTANCE - 0.01,
                    "Sterne {} und {} sind zu nah beieinander ({dist:.2} < {MIN_STAR_DISTANCE})",
                    a.name,
                    b.name
                );
            }
        }

        let home = &galaxy.systems[0];
        assert_eq!(home.star_type, StarType::Yellow);
        assert!(
            home.planets.iter().any(|p| p.biome == Biome::Terran
                && p.size == PlanetSize::Medium
                && p.minerals == MineralRichness::Abundant),
            "Heimatsystem muss einen terranischen Startplaneten enthalten"
        );
    }

    #[test]
    fn invalid_system_count_returns_error_without_mutating_state() {
        let mut engine = test_engine(5);
        let before = engine.state().clone();

        let err_zero = engine.execute(GameCommand::NewGame {
            seed: 99,
            system_count: 0,
        });
        assert!(matches!(err_zero, Err(GameError::InvalidCommand(_))));
        assert_eq!(engine.state(), &before);

        let err_too_many = engine.execute(GameCommand::NewGame {
            seed: 99,
            system_count: MAX_SYSTEM_COUNT + 1,
        });
        assert!(matches!(err_too_many, Err(GameError::InvalidCommand(_))));
        assert_eq!(engine.state(), &before);
    }

    #[test]
    fn end_turn_advances_turn_and_accumulates_resources() {
        let mut engine = test_engine(42);
        let expected_income = engine.empire_income();
        let initial_credits = engine.state().empire.credits;
        let initial_research = engine.state().empire.research_points;

        let events = engine
            .execute(GameCommand::EndTurn)
            .expect("EndTurn darf nicht fehlschlagen");

        assert_eq!(engine.state().turn, 2);
        assert_eq!(
            engine.state().empire.credits,
            initial_credits + expected_income.credits_per_turn
        );
        assert_eq!(
            engine.state().empire.research_points,
            initial_research + expected_income.research_per_turn
        );
        assert!(events.contains(&GameEvent::TurnEnded {
            new_turn: 2,
            credits_delta: expected_income.credits_per_turn,
            research_delta: expected_income.research_per_turn,
        }));
    }

    #[test]
    fn colony_grows_with_food_surplus_and_respects_max_population() {
        let mut engine = test_engine(42);
        let colony_id = engine.state().colonies[0].id;
        let start_pop = engine.state().colonies[0].population;
        let max_pop = engine.state().colonies[0].max_population;

        engine
            .execute(GameCommand::SetColonyFocus {
                colony_id,
                farmers: 5,
                workers: 1,
                scientists: 0,
            })
            .expect("Fokus setzen muss klappen");

        let events = engine.execute(GameCommand::EndTurn).expect("EndTurn");
        assert_eq!(engine.state().colonies[0].population, start_pop + 1);
        assert!(events.contains(&GameEvent::ColonyPopulationChanged {
            colony_id,
            new_population: start_pop + 1,
        }));

        for _ in 0..30 {
            let pop = engine.state().colonies[0].population;
            engine
                .execute(GameCommand::SetColonyFocus {
                    colony_id,
                    farmers: pop,
                    workers: 0,
                    scientists: 0,
                })
                .expect("Alle als Bauern");
            engine.execute(GameCommand::EndTurn).expect("EndTurn");
        }
        assert_eq!(engine.state().colonies[0].population, max_pop);
    }

    #[test]
    fn colony_shrinks_on_starvation_but_never_below_one() {
        let mut engine = test_engine(42);
        let colony_id = engine.state().colonies[0].id;
        let start_pop = engine.state().colonies[0].population;

        engine
            .execute(GameCommand::SetColonyFocus {
                colony_id,
                farmers: 0,
                workers: start_pop,
                scientists: 0,
            })
            .expect("Fokus setzen");

        engine.execute(GameCommand::EndTurn).expect("EndTurn");
        assert_eq!(engine.state().colonies[0].population, start_pop - 1);

        for _ in 0..20 {
            let pop = engine.state().colonies[0].population;
            engine
                .execute(GameCommand::SetColonyFocus {
                    colony_id,
                    farmers: 0,
                    workers: pop,
                    scientists: 0,
                })
                .expect("0 Bauern");
            engine.execute(GameCommand::EndTurn).expect("EndTurn");
        }
        assert_eq!(engine.state().colonies[0].population, 1);
    }

    #[test]
    fn invalid_colony_focus_returns_error_without_mutating_state() {
        let mut engine = test_engine(42);
        let before = engine.state().clone();
        let colony_id = engine.state().colonies[0].id;

        let err_sum = engine.execute(GameCommand::SetColonyFocus {
            colony_id,
            farmers: 1,
            workers: 1,
            scientists: 1,
        });
        assert!(matches!(err_sum, Err(GameError::InvalidCommand(_))));
        assert_eq!(engine.state(), &before);

        let err_id = engine.execute(GameCommand::SetColonyFocus {
            colony_id: ColonyId(999),
            farmers: 2,
            workers: 2,
            scientists: 2,
        });
        assert!(matches!(err_id, Err(GameError::InvalidCommand(_))));
        assert_eq!(engine.state(), &before);
    }

    #[test]
    fn queueing_and_completing_building_applies_bonuses_and_maintenance() {
        let mut engine = test_engine(42);
        let colony_id = engine.state().colonies[0].id;

        engine
            .execute(GameCommand::SetColonyFocus {
                colony_id,
                farmers: 3,
                workers: 3,
                scientists: 0,
            })
            .expect("Fokus setzen");

        let yields_before = engine.colony_yields(colony_id).expect("Yields");
        let factory_id = BuildingId("automated_factory".to_string());

        let q_events = engine
            .execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: factory_id.clone(),
            })
            .expect("QueueBuilding muss klappen");
        assert_eq!(
            q_events,
            vec![GameEvent::BuildingQueued {
                colony_id,
                building_id: factory_id.clone(),
            }]
        );
        assert_eq!(engine.estimated_turns_to_build(colony_id, 35), Some(4));

        for _ in 0..3 {
            let ev = engine.execute(GameCommand::EndTurn).expect("EndTurn");
            assert!(!ev
                .iter()
                .any(|e| matches!(e, GameEvent::BuildingCompleted { .. })));
        }
        assert_eq!(engine.state().colonies[0].build_queue.len(), 1);
        assert_eq!(engine.state().colonies[0].build_queue[0].progress, 27);

        let ev4 = engine.execute(GameCommand::EndTurn).expect("EndTurn");
        assert!(ev4.contains(&GameEvent::BuildingCompleted {
            colony_id,
            building_id: factory_id.clone(),
        }));
        assert!(engine.state().colonies[0].build_queue.is_empty());
        assert!(engine.state().colonies[0].buildings.contains(&factory_id));

        let yields_after = engine.colony_yields(colony_id).expect("Yields");
        assert_eq!(yields_after.production, yields_before.production + 3);
        assert_eq!(yields_after.maintenance, 1);
    }

    #[test]
    fn queue_and_cancel_validation_rejects_invalid_requests() {
        let mut engine = test_engine(42);
        let colony_id = engine.state().colonies[0].id;
        let farm_id = BuildingId("hydroponic_farm".to_string());
        let locked_id = BuildingId("orbital_shipyard".to_string());

        assert!(matches!(
            engine.execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: BuildingId("does_not_exist".to_string()),
            }),
            Err(GameError::InvalidCommand(_))
        ));

        assert!(matches!(
            engine.execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: locked_id,
            }),
            Err(GameError::InvalidCommand(_))
        ));

        engine
            .execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: farm_id.clone(),
            })
            .expect("QueueBuilding");
        assert!(matches!(
            engine.execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: farm_id.clone(),
            }),
            Err(GameError::InvalidCommand(_))
        ));

        assert!(matches!(
            engine.execute(GameCommand::CancelBuildItem {
                colony_id,
                queue_index: 5,
            }),
            Err(GameError::InvalidCommand(_))
        ));

        let cancel_ev = engine
            .execute(GameCommand::CancelBuildItem {
                colony_id,
                queue_index: 0,
            })
            .expect("CancelBuildItem");
        assert_eq!(
            cancel_ev,
            vec![GameEvent::BuildItemCancelled {
                colony_id,
                building_id: farm_id,
            }]
        );
        assert!(engine.state().colonies[0].build_queue.is_empty());
    }

    #[test]
    fn fleet_moves_over_multiple_turns_and_explores_target_system() {
        let mut engine = test_engine(42);
        let scout_id = FleetId(1);
        let home = engine.state().galaxy.system(SystemId(0)).expect("Home");
        let target = engine
            .state()
            .galaxy
            .systems
            .iter()
            .filter(|s| {
                s.id != SystemId(0)
                    && engine.state().fleets_orbiting(s.id).is_empty()
            })
            .min_by(|a, b| {
                let da = (a.x - home.x).hypot(a.y - home.y);
                let db = (b.x - home.x).hypot(b.y - home.y);
                da.total_cmp(&db)
            })
            .expect("Nachbarsystem muss existieren")
            .id;

        assert!(!engine.state().is_explored(target));
        let expected_turns = engine
            .estimate_fleet_travel_turns(scout_id, target)
            .expect("Reisezeit muss berechenbar sein");
        assert!(expected_turns >= 1);

        let dep_events = engine
            .execute(GameCommand::MoveFleet {
                fleet_id: scout_id,
                target_system: target,
            })
            .expect("MoveFleet muss klappen");
        assert_eq!(
            dep_events,
            vec![GameEvent::FleetDeparted {
                fleet_id: scout_id,
                origin: SystemId(0),
                destination: target,
                turns: expected_turns,
            }]
        );

        // Während des Transits darf kein weiterer MoveFleet akzeptiert werden.
        assert!(matches!(
            engine.execute(GameCommand::MoveFleet {
                fleet_id: scout_id,
                target_system: SystemId(2),
            }),
            Err(GameError::InvalidCommand(_))
        ));

        let mut arrived = false;
        let mut explored = false;
        for _ in 0..expected_turns {
            let ev = engine.execute(GameCommand::EndTurn).expect("EndTurn");
            if ev.contains(&GameEvent::FleetArrived {
                fleet_id: scout_id,
                system_id: target,
            }) {
                arrived = true;
            }
            if ev.contains(&GameEvent::SystemExplored { system_id: target }) {
                explored = true;
            }
        }

        assert!(arrived);
        assert!(explored);
        assert!(engine.state().is_explored(target));
        assert_eq!(
            engine.state().fleet(scout_id).and_then(|f| f.orbiting_system()),
            Some(target)
        );
    }

    #[test]
    fn colonize_planet_creates_colony_and_consumes_colony_ship() {
        let mut engine = test_engine(42);
        let scout_id = FleetId(1);
        let colony_fleet_id = FleetId(2);

        // Einen unbewohnten Planeten im Heimatsystem finden.
        let home_system = engine.state().galaxy.system(SystemId(0)).expect("System 0");
        let uninhabited = home_system
            .planets
            .iter()
            .find(|p| engine.state().colony_on_planet(p.id).is_none())
            .expect("Heimatsystem hat unbewohnte Planeten")
            .id;

        // Scout ohne Kolonieschiff darf nicht kolonisieren.
        assert!(matches!(
            engine.execute(GameCommand::ColonizePlanet {
                fleet_id: scout_id,
                planet_id: uninhabited,
            }),
            Err(GameError::InvalidCommand(_))
        ));

        // Bereits besiedelter Planet darf nicht erneut kolonisiert werden.
        let occupied = engine.state().colonies[0].planet_id;
        assert!(matches!(
            engine.execute(GameCommand::ColonizePlanet {
                fleet_id: colony_fleet_id,
                planet_id: occupied,
            }),
            Err(GameError::InvalidCommand(_))
        ));

        // Kolonieschiff kolonisiert erfolgreich und wird verbraucht (leere Flotte entfernt).
        let ev = engine
            .execute(GameCommand::ColonizePlanet {
                fleet_id: colony_fleet_id,
                planet_id: uninhabited,
            })
            .expect("Kolonisierung muss klappen");

        assert!(ev.iter().any(|e| matches!(
            e,
            GameEvent::PlanetColonized {
                system_id: SystemId(0),
                planet_id,
                ..
            } if *planet_id == uninhabited
        )));
        let player_colonies = engine
            .state()
            .colonies
            .iter()
            .filter(|c| c.owner == engine.state().empire.id)
            .count();
        assert_eq!(player_colonies, 2);
        assert!(engine.state().colony_on_planet(uninhabited).is_some());
        assert!(engine.state().fleet(colony_fleet_id).is_none());
    }
}
