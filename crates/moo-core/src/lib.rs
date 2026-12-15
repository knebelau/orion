pub mod achievements;
pub mod ai;
pub mod archaeology;
pub mod breakdown;
pub mod colony;
pub mod combat;
pub mod command;
pub mod config;
pub mod data;
pub mod diplomacy;
pub mod engine;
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
pub use breakdown::{
    compute_colony_breakdown, compute_empire_breakdown, BreakdownEntry, BreakdownLabel,
    ColonyBreakdown, EmpireBreakdown, ResourceBreakdown,
};
pub use colony::{
    next_terraform_biome, pollution_limit_for_size, BuildQueueItem, BuildTarget, CitizenTier,
    Colony, ColonyAutoBuild, ColonyId, ColonyOverview, ColonyYields, EmblemIcon, Empire,
    EmpireEmblem, EmpireId, EmpireIncome, EmpireLedgerRow, EmpireLedgerSnapshot,
    EmpireLedgerTotals, EndlessProject, BASE_COLONY_ENERGY, BUYOUT_COST_PER_PROD,
    FREIGHTERS_PER_BUILD, FREIGHTER_BUILD_COST, GROWTH_THRESHOLD, HOME_START_POPULATION,
    MAX_TAX_RATE, POLLUTION_TOLERANCE, STARTING_CREDITS, STARTING_FREIGHTERS, STARVATION_THRESHOLD,
    ECOPOLIS_UPGRADE_COST, GAIA_SYNTHESIS_COST, TERRAFORM_BUILD_COST, TERRAFORM_TECH_ID,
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
    migrate_save_json, migrate_save_json_with_meta, peek_save_metadata, MigratedSave, SaveError,
    SaveFile, SaveMetadata, CURRENT_SAVE_SCHEMA_VERSION, CURRENT_SAVE_VERSION,
};
pub use state::{
    ChronicleEntry, EmpireTurnMetrics, ExplorationState, GameResult, GameState, TurnSnapshot,
    VictoryKind, AI_EMPIRE_ID, BASE_DETECTION_RADIUS, BASE_SENSOR_RANGE, MIN_DETECTED_NEIGHBORS,
};
pub use tactical::{
    degrade_biome_on_bombardment, determine_hit_arc, estimate_invasion_chance, ShieldArc,
    ShieldQuadrants, TacticalAbility, TacticalBattle, TacticalFacing, TacticalProjectile,
    TacticalShot, TacticalUnit, WeaponVfxKind, MISSILE_BASE_BUILDING_ID, STAR_BASE_BUILDING_ID,
    TACTICAL_GRID_H, TACTICAL_GRID_W,
};
pub use tech::{
    compute_tech_path, RepeatableTech, ResearchBreakthrough, ResearchDiscipline, ResearchState,
    TechStatus,
};

pub use engine::{GameEngine, MAX_TURN_UNDO_SNAPSHOTS};
