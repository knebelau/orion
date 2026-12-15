use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{
    archaeology::RelicId,
    colony::{ColonyAutoBuild, ColonyId, EmpireEmblem, EmpireId, EndlessProject},
    combat::{CombatOutcome, CombatReportId},
    config::GameConfig,
    data::{BuildingId, HullId, ShipSystemId, TechId, WeaponId},
    diplomacy::{DiplomaticStance, MidGameCrisisKind},
    espionage::SpyMission,
    events::{ActiveEventId, EventId},
    fleet::{FleetId, ShipDesignId, ShipId, WeaponMod},
    galaxy::{Biome, PlanetId, SystemId},
    leaders::{LeaderAssignment, LeaderId, LeaderSpecialization},
    market::{DeliveryContractId, GoodId, TradeRouteId},
    megastructures::MegastructureId,
    politics::{
        AscensionPath, AscensionPerk, ColonyEdict, EmpireEdict, EmpirePolicy, GalacticResolution,
        TraditionTree,
    },
    state::GameResult,
    tactical::{TacticalAbility, TacticalFacing},
    tech::RepeatableTech,
};

/// Alle Zustandsänderungen in `moo-core` laufen ausschließlich über `GameCommand`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameCommand {
    /// Platzhalter-Kommando ohne Zustandsänderung (für Skelett & Tests).
    NoOp,
    /// Startet ein neues Spiel mit deterministisch generierter Galaxie, Heimatkolonie & Startflotten.
    NewGame { seed: u64, system_count: usize },
    /// Startet ein neues Spiel anhand einer vollständigen `GameConfig`.
    NewGameWithConfig { config: GameConfig },
    /// Lädt den zuletzt gespeicherten Runden-Snapshot (nur wenn `allow_turn_undo == true`, M138).
    UndoLastTurn,
    /// Weist die Bevölkerung einer Kolonie auf Bauern, Arbeiter und Wissenschaftler zu.
    SetColonyFocus {
        colony_id: ColonyId,
        farmers: u32,
        workers: u32,
        scientists: u32,
    },
    /// Fügt ein Gebäude der Bauqueue einer Kolonie hinzu.
    QueueBuilding {
        colony_id: ColonyId,
        building_id: BuildingId,
    },
    /// Reißt ein bestehendes Gebäude auf einer eigenen Kolonie ab und erstattet 50 % der Kosten (M32).
    DemolishBuilding {
        colony_id: ColonyId,
        building_id: BuildingId,
    },
    /// Fügt ein Schiff (gespeichertes Design) der Bauqueue einer Kolonie hinzu.
    QueueShip {
        colony_id: ColonyId,
        design_id: ShipDesignId,
    },
    /// Entfernt einen Eintrag aus der Bauqueue einer Kolonie.
    CancelBuildItem {
        colony_id: ColonyId,
        queue_index: usize,
    },
    /// Verschiebt einen Bauauftrag in der Kolonie-Bauschleife von `from` nach `to` (M121).
    ReorderBuildQueue {
        colony_id: ColonyId,
        from: usize,
        to: usize,
    },
    /// Reiht mehrere Schiffe desselben Designs (z. B. +1 / +5) in die Bauschleife ein (M121).
    QueueShipBatch {
        colony_id: ColonyId,
        design_id: ShipDesignId,
        count: u8,
    },
    /// Schließt das vorderste Bauprojekt einer Kolonie sofort gegen Credits ab (Buyout).
    BuyoutBuildItem { colony_id: ColonyId },
    /// Reiht eine Frachter-Flottille (+5 Frachter) in die Bauqueue ein.
    QueueFreighter { colony_id: ColonyId },
    /// Setzt ein Endlos-Bauprojekt (Housing / Trade Goods) an die Spitze der Bauqueue.
    QueueEndlessProject {
        colony_id: ColonyId,
        project: EndlessProject,
    },
    /// Ändert den globalen Steuersatz des Spieler-Imperiums (0–50 %).
    SetTaxRate { rate: u8 },
    /// Transferiert 1 Kolonisten über das Frachter-Netzwerk zwischen zwei eigenen Kolonien.
    TransferColonist {
        from_colony: ColonyId,
        to_colony: ColonyId,
    },
    /// Speichert ein validiertes Schiffsdesign im Imperium.
    SaveShipDesign {
        name: String,
        hull_id: HullId,
        weapons: Vec<WeaponId>,
        #[serde(default)]
        systems: Vec<ShipSystemId>,
    },
    /// Rüstet ein bestehendes Schiff im Orbit einer eigenen Kolonie gegen Credits auf ein neues Design um (Refit).
    RefitShip {
        fleet_id: FleetId,
        ship_id: ShipId,
        new_design_id: ShipDesignId,
    },
    /// Schickt eine im Orbit befindliche Flotte zu einem Zielsystem.
    MoveFleet {
        fleet_id: FleetId,
        target_system: SystemId,
    },
    /// Spaltet ein einzelnes Schiff aus einer Flotte in eine neue Flotte im selben Orbit ab.
    SplitFleet { fleet_id: FleetId, ship_id: ShipId },
    /// Legt zwei eigene Flotten im selben Orbit zu einer Flotte zusammen.
    MergeFleets {
        source_fleet: FleetId,
        target_fleet: FleetId,
    },
    /// Verschrotter ein Schiff aus einer eigenen Flotte im Orbit gegen Credits.
    ScrapShip { fleet_id: FleetId, ship_id: ShipId },
    /// Verschrottet mehrere ausgewählte Schiffe atomar gegen Credits (M119).
    ScrapShips { ships: Vec<(FleetId, ShipId)> },
    /// Kolonisiert einen unbewohnten Planeten mithilfe einer Flotte mit Kolonieschiff im selben System.
    ColonizePlanet {
        fleet_id: FleetId,
        planet_id: PlanetId,
    },
    /// Wählt eine Technologie als aktives Forschungsprojekt aus.
    SelectResearch { tech_id: TechId },
    /// Löst ein offenes Event durch Auswahl einer Option auf.
    ResolveEvent {
        active_id: ActiveEventId,
        choice_index: usize,
    },
    /// Schlägt einer KI-Fraktion einen diplomatischen Vertrag (oder Krieg/Frieden) vor.
    ProposeTreaty {
        target_empire: EmpireId,
        stance: DiplomaticStance,
    },
    /// Sendet ein Credits-Geschenk an eine KI-Fraktion zur Vertrauensbildung.
    SendGift {
        target_empire: EmpireId,
        credits: i32,
    },
    /// Tauscht eine erforschte Technologie mit einer KI-Fraktion.
    TradeTech {
        target_empire: EmpireId,
        offer_tech: TechId,
        request_tech: TechId,
    },
    /// Schaltet zwischen interaktivem 2D-Taktikkampf und Auto-Resolver um.
    SetTacticalCombatMode { enabled: bool },
    /// Bewegt eine eigene Einheit in der laufenden 2D-Taktikschlacht.
    TacticalMove {
        unit_id: u32,
        target_x: i32,
        target_y: i32,
    },
    /// Dreht eine eigene Einheit in der laufenden 2D-Taktikschlacht (M97).
    TacticalRotate {
        unit_id: u32,
        facing: TacticalFacing,
    },
    /// Aktiviert eine Spezialfähigkeit oder Raketen-Salve im 2D-Taktikkampf (M98).
    TacticalUseAbility {
        unit_id: u32,
        ability: TacticalAbility,
        target_unit_id: Option<u32>,
        target_pos: Option<(i32, i32)>,
    },
    /// Feuert mit einer eigenen Einheit auf ein feindliches Ziel in der 2D-Taktikschlacht.
    TacticalFire {
        attacker_unit_id: u32,
        target_unit_id: u32,
    },
    /// Zieht eine eigene Einheit aus der 2D-Taktikschlacht zurück.
    TacticalRetreat { unit_id: u32 },
    /// Zieht alle eigenen aktiven Schiffe aus der 2D-Taktikschlacht zurück.
    TacticalRetreatAll,
    /// Beendet die Spieler-Phase der aktuellen 2D-Taktikrunde (Gegner zieht & feuert).
    TacticalEndRound,
    /// Löst den Rest einer laufenden 2D-Taktikschlacht automatisch auf.
    TacticalAutoResolve,
    /// Bombardiert eine feindliche Kolonie aus dem Orbit.
    BombardColony {
        fleet_id: FleetId,
        colony_id: ColonyId,
    },
    /// Verhängt oder hebt eine Blockade über eine feindliche Kolonie (kappt Handel, M99).
    BlockadeColony {
        fleet_id: FleetId,
        colony_id: ColonyId,
    },
    /// Führt eine Bodeninvasion mit Truppentransportern zur Eroberung einer feindlichen Kolonie durch.
    InvadeColony {
        fleet_id: FleetId,
        colony_id: ColonyId,
    },
    /// Heuert einen Anführer aus dem Pool gegen Credits an.
    HireLeader { leader_id: LeaderId },
    /// Entlässt einen angeheuerten Anführer.
    DismissLeader { leader_id: LeaderId },
    /// Weist einen angeheuerten Anführer einer Kolonie, einer Flotte oder dem Pool zu.
    AssignLeader {
        leader_id: LeaderId,
        assignment: LeaderAssignment,
    },
    /// Wählt ab Level 2 eine Spezialisierung für einen angeheuerten Anführer (M69).
    ChooseLeaderSpecialization {
        leader_id: LeaderId,
        specialization: LeaderSpecialization,
    },
    /// Rekrutiert einen neuen Spion für die Spionageabwehr.
    RecruitSpy,
    /// Weist einen Spion einer gegnerischen Fraktion mit einer Mission zu.
    AssignSpy {
        target_empire: EmpireId,
        mission: SpyMission,
    },
    /// Zieht einen Spion von einer gegnerischen Fraktion zurück.
    RecallSpy { target_empire: EmpireId },
    /// Gibt die Spieler-Stimme im Galaktischen Rat ab (`None` = Enthaltung).
    VoteCouncil { candidate: Option<EmpireId> },
    /// Kauft oder verkauft ein Gut am Galaxie-Markt (M28).
    TradeGood {
        good_id: GoodId,
        amount: u32,
        is_buy: bool,
    },
    /// Legt eine feste interstellare Handelsroute zwischen zwei eigenen Kolonien an (M63).
    CreateTradeRoute {
        from_colony: ColonyId,
        to_colony: ColonyId,
        good_id: GoodId,
        freighters: u32,
    },
    /// Beendet eine bestehende interstellare Handelsroute und gibt Frachter frei (M63).
    CancelTradeRoute { route_id: TradeRouteId },
    /// Weist einer Handelsroute eine eigene Kriegsflotte als Eskorte zu oder entfernt sie (M65).
    AssignTradeEscort {
        route_id: TradeRouteId,
        fleet_id: Option<FleetId>,
    },
    /// Erfüllt einen offenen KI-Liefervertrag gegen Credits und Vertrauen (M65).
    FulfillDeliveryContract { contract_id: DeliveryContractId },
    /// Setzt automatische Kauf-/Verkaufs-Schwellenwerte im Waren-Kontor (M66).
    SetAutoTradeRule {
        good_id: GoodId,
        buy_below: Option<u32>,
        sell_above: Option<u32>,
    },
    /// Aktiviert oder deaktiviert ein Imperiums-Edikt (M67).
    ToggleEmpireEdict { edict: EmpireEdict },
    /// Aktiviert oder deaktiviert ein lokales Kolonie-Edikt mit Cooldown (M117).
    ToggleColonyEdict {
        colony_id: ColonyId,
        edict: ColonyEdict,
    },
    /// Wechselt die strategische Reichs-Politik mit Cooldown (M117).
    SetEmpirePolicy { policy: EmpirePolicy },
    /// Schaltet die nächste Stufe eines Traditionsbaums gegen Einfluss frei (M68).
    AdoptTradition { tree: TraditionTree },
    /// Schaltet einen Aufstiegspfad nach Abschluss eines Traditionsbaums frei (M68).
    UnlockAscensionPerk { perk: AscensionPerk },
    /// Startet eine archäologische Ausgrabung in einem erkundeten System (M70).
    StartExcavation { system_id: SystemId },
    /// Aktiviert den aktiven Effekt eines entdeckten Relikts aus dem Relikt-Tresor (M70).
    ActivateRelic { relic: RelicId },
    /// Bergt ein Raumschlacht-Trümmerfeld mit einem Wissenschaftsschiff im Orbit (M71).
    SalvageDebris { system_id: SystemId },
    /// Beantragt eine Abstimmung über eine galaktische Resolution (M73).
    ProposeResolution { resolution: GalacticResolution },
    /// Fordert eine gemeinsame Föderations-Flotte im Heimat-Orbit an (M73).
    CallFederationFleet,
    /// Setzt die prozentuale Gewichtung der 3 parallelen Forschungs-Disziplinen (M80).
    SetResearchWeights {
        physics: u8,
        engineering: u8,
        society: u8,
    },
    /// Wendet eine Waffen-Modifikation (*Schwer*, *Schnellfeuer*, *Schildbrechend*) auf ein Design an (M81).
    ApplyWeaponMod {
        design_id: ShipDesignId,
        weapon_mod: WeaponMod,
    },
    /// Erschafft einen neuen Hyperraum-Korridor zwischen zwei erkundeten Systemen (M83).
    CreateStarlane {
        from_system: SystemId,
        to_system: SystemId,
    },
    /// Aktiviert oder deaktiviert einen Subraum-Blockierer in einem eigenen System (M83).
    ToggleSubspaceSnare { system_id: SystemId },
    /// Baut eine eigene Kolonie zur Hochdichte-Ökopolis aus (+8 max. Pop, M84).
    UpgradeToEcopolis { colony_id: ColonyId },
    /// Führt eine sofortige Gaia-Synthese auf einer eigenen Kolonie durch (M84).
    SynthesizeGaia { colony_id: ColonyId },
    /// Startet den Bau einer Megastruktur (z. B. Dyson-Sphäre) in einem eigenen System (M29).
    StartMegastructure {
        system_id: SystemId,
        structure_id: MegastructureId,
    },
    /// Startet die nächste Ausbaustufe einer bestehenden Megastruktur (M29).
    UpgradeMegastructure { system_id: SystemId },
    /// Setzt den Auto-Bau-Modus einer eigenen Kolonie (M41).
    SetColonyAutoBuild {
        colony_id: ColonyId,
        mode: ColonyAutoBuild,
    },
    /// Setzt den Gouverneur-Fokus (Auto-Bau-Priorität) für eine oder mehrere eigene Kolonien (M128).
    SetColonyGovernorFocus {
        colony_ids: Vec<ColonyId>,
        mode: ColonyAutoBuild,
    },
    /// Setzt oder entfernt den Flotten-Sammelpunkt einer eigenen Kolonie (M41).
    SetRallyPoint {
        colony_id: ColonyId,
        target_system: Option<SystemId>,
    },
    /// Reiht ein Planeten-Terraforming-Projekt in die Bauqueue ein (M43).
    QueueTerraform { colony_id: ColonyId },
    /// Schaltet den Auto-Erkunden-Modus einer eigenen Flotte um (M55).
    ToggleAutoExplore { fleet_id: FleetId },
    /// Schaltet den Wartestatus (Standby) einer eigenen Flotte um (blendet Bereit-Hinweise aus).
    ToggleFleetStandby { fleet_id: FleetId },
    /// Erforscht die nächste Stufe einer wiederholbaren Endgame-Technologie (M86).
    ResearchRepeatable { tech: RepeatableTech },
    /// Benennt ein erforschtes Sternensystem um (M94).
    RenameSystem {
        system_id: SystemId,
        new_name: String,
    },
    /// Benennt einen Planeten / eine Kolonie um (M94).
    RenamePlanet {
        planet_id: PlanetId,
        new_name: String,
    },
    /// Benennt eine eigene Flotte um (M94).
    RenameFleet { fleet_id: FleetId, new_name: String },
    /// Benennt ein eigenes Schiff um (M94).
    RenameShip {
        fleet_id: FleetId,
        ship_id: ShipId,
        new_name: String,
    },
    /// Aktualisiert das Imperiums-Wappen des Spielers (M94).
    SetEmpireEmblem { emblem: EmpireEmblem },
    /// Erlaubt das Weiterspielen im Endlos-Modus nach einem Sieg (M102).
    ContinueAfterVictory,
    /// Errichtet einen Versorgungs-Außenposten an einem unbesiedelten System (100 Cr, erweitert Reichweite, M105).
    BuildOutpost {
        fleet_id: FleetId,
        system_id: SystemId,
    },
    /// Zerlegt einen unbewohnten Planeten per Planeten-Cracker in ein reiches Minenfeld (M108).
    CrackPlanet {
        system_id: SystemId,
        planet_id: PlanetId,
    },
    /// Wählt oder steigert den exklusiven 3-Stufen-Aufstiegspfad (M111).
    AdvanceAscensionPath { path: AscensionPath },
    /// Lädt einen serialisierten Spielzustand (RON-String).
    LoadGame { serialized_state: String },
    /// Beendet die aktuelle Runde und berechnet Wachstum, Baufortschritt, Forschung, Flotten & Ressourcen.
    EndTurn,
}

/// Ereignisse, die nach erfolgreicher Ausführung eines Kommandos an das UI gemeldet werden.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameEvent {
    /// Bestätigung für `GameCommand::NoOp`.
    NoOpExecuted,
    /// Eine neue Galaxie wurde generiert.
    GalaxyGenerated { seed: u64, system_count: usize },
    /// Die Arbeiter-Zuweisung einer Kolonie wurde angepasst.
    ColonyFocusUpdated { colony_id: ColonyId },
    /// Ein Gebäude wurde in die Bauqueue aufgenommen.
    BuildingQueued {
        colony_id: ColonyId,
        building_id: BuildingId,
    },
    /// Ein Bauauftrag wurde abgebrochen.
    BuildItemCancelled {
        colony_id: ColonyId,
        building_id: BuildingId,
    },
    /// Ein Schiffsbauauftrag wurde in die Bauqueue aufgenommen.
    ShipQueued {
        colony_id: ColonyId,
        design_id: ShipDesignId,
    },
    /// Ein Schiffsbauauftrag wurde abgebrochen.
    ShipBuildCancelled {
        colony_id: ColonyId,
        design_id: ShipDesignId,
    },
    /// Ein Frachter- oder Endlos-Bauauftrag wurde abgebrochen.
    OtherBuildCancelled { colony_id: ColonyId },
    /// Ein Bauauftrag wurde per Credits-Buyout sofort abgeschlossen.
    BuildItemBoughtOut { colony_id: ColonyId, cost: i32 },
    /// Neue Frachter wurden fertiggestellt und dem Frachter-Pool hinzugefügt.
    FreightersBuilt { colony_id: ColonyId, count: u32 },
    /// Ein Endlos-Bauprojekt (Housing / Trade Goods) wurde aktiviert.
    EndlessProjectQueued {
        colony_id: ColonyId,
        project: EndlessProject,
    },
    /// Der globale Steuersatz wurde aktualisiert.
    TaxRateUpdated { rate: u8 },
    /// Ein Kolonist wurde per Frachter zu einer anderen Kolonie transferiert.
    ColonistTransferred {
        from_colony: ColonyId,
        to_colony: ColonyId,
    },
    /// Ein neues Schiff wurde fertiggestellt und im Orbit stationiert.
    ShipBuilt {
        colony_id: ColonyId,
        fleet_id: FleetId,
        ship_id: ShipId,
        design_id: ShipDesignId,
    },
    /// Ein neues Schiffsdesign wurde gespeichert.
    ShipDesignSaved {
        design_id: ShipDesignId,
        name: String,
    },
    /// Ein bestehendes Schiff wurde per Refit auf ein neues Design umgerüstet.
    ShipRefitted {
        fleet_id: FleetId,
        ship_id: ShipId,
        new_design_id: ShipDesignId,
        cost: i32,
    },
    /// Ein Raumgefecht wurde ausgewertet und ein Kampfbericht erstellt.
    CombatResolved {
        report_id: CombatReportId,
        system_id: SystemId,
        outcome: CombatOutcome,
    },
    /// Eine interaktive 2D-Taktikschlacht wurde gestartet.
    TacticalCombatStarted { system_id: SystemId },
    /// Eine Aktion innerhalb der 2D-Taktikschlacht wurde ausgeführt.
    TacticalActionPerformed { system_id: SystemId },
    /// Eine feindliche Kolonie wurde aus dem Orbit bombardiert.
    ColonyBombarded {
        colony_id: ColonyId,
        pop_lost: u32,
        building_destroyed: Option<BuildingId>,
        fleet_damage: u32,
    },
    /// Eine Bodeninvasion auf einer feindlichen Kolonie wurde durchgeführt.
    ColonyInvaded {
        colony_id: ColonyId,
        success: bool,
        attacker_losses: u32,
        defender_losses: u32,
    },
    /// Ein Gebäude wurde fertiggestellt.
    BuildingCompleted {
        colony_id: ColonyId,
        building_id: BuildingId,
    },
    /// Ein bestehendes Gebäude wurde abgerissen.
    BuildingDemolished {
        colony_id: ColonyId,
        building_id: BuildingId,
        credits_refunded: i32,
    },
    /// Eine Flotte ist zu einem Zielsystem aufgebrochen.
    FleetDeparted {
        fleet_id: FleetId,
        origin: SystemId,
        destination: SystemId,
        turns: u32,
    },
    /// Eine Flotte hat ihr Zielsystem erreicht.
    FleetArrived {
        fleet_id: FleetId,
        system_id: SystemId,
    },
    /// Ein Schiff wurde in eine neue Flotte abgespalten.
    FleetSplit {
        source_fleet: FleetId,
        new_fleet: FleetId,
        ship_id: ShipId,
    },
    /// Zwei Flotten wurden im Orbit zusammengelegt.
    FleetsMerged {
        source_fleet: FleetId,
        target_fleet: FleetId,
    },
    /// Ein Schiff wurde verschrottet und lieferte Credits zurück.
    ShipScrapped {
        fleet_id: FleetId,
        ship_id: ShipId,
        credits_gained: i32,
    },
    /// Ein bisher unbekanntes Sternensystem wurde erstmals erkundet.
    SystemExplored { system_id: SystemId },
    /// Ein Planet wurde erfolgreich kolonisiert.
    PlanetColonized {
        colony_id: ColonyId,
        system_id: SystemId,
        planet_id: PlanetId,
    },
    /// Die Bevölkerung einer Kolonie ist gewachsen oder geschrumpft.
    ColonyPopulationChanged {
        colony_id: ColonyId,
        new_population: u32,
    },
    /// Eine Technologie wurde als aktives Forschungsprojekt ausgewählt.
    ResearchSelected { tech_id: TechId },
    /// Eine Technologie wurde vollständig erforscht und freigeschaltet.
    TechResearched { tech_id: TechId },
    /// Ein Event wurde ausgelöst und wartet auf Spielerentscheidung.
    EventTriggered {
        active_id: ActiveEventId,
        event_id: EventId,
    },
    /// Ein offenes Event wurde vom Spieler aufgelöst.
    EventResolved {
        active_id: ActiveEventId,
        event_id: EventId,
        choice_index: usize,
    },
    /// Der diplomatische Status zu einer KI-Fraktion hat sich geändert.
    TreatyChanged {
        target_empire: EmpireId,
        new_stance: DiplomaticStance,
    },
    /// Ein Credits-Geschenk wurde an eine KI-Fraktion gesendet.
    GiftSent {
        target_empire: EmpireId,
        credits: i32,
        new_trust: i32,
    },
    /// Zwei Technologien wurden mit einer KI-Fraktion getauscht.
    TechTraded {
        target_empire: EmpireId,
        offered: TechId,
        received: TechId,
    },
    /// Ein Anführer wurde angeheuert.
    LeaderHired { leader_id: LeaderId, cost: i32 },
    /// Ein Anführer wurde entlassen.
    LeaderDismissed { leader_id: LeaderId },
    /// Ein Anführer wurde einer Kolonie oder Flotte zugewiesen.
    LeaderAssigned {
        leader_id: LeaderId,
        assignment: LeaderAssignment,
    },
    /// Ein Anführer hat ein neues Level erreicht.
    LeaderLeveledUp { leader_id: LeaderId, new_level: u32 },
    /// Ein neuer Spion wurde rekrutiert.
    SpyRecruited { total_spies: u32 },
    /// Ein Spion wurde einer Mission zugewiesen.
    SpyAssigned {
        target_empire: EmpireId,
        mission: SpyMission,
    },
    /// Eine Spionage-Mission wurde ausgewertet.
    SpyMissionResult {
        target_empire: EmpireId,
        mission: SpyMission,
        success: bool,
        detail: String,
    },
    /// Der Galaktische Rat wurde einberufen.
    CouncilConvened { turn: u32 },
    /// Ergebnis der Abstimmung im Galaktischen Rat.
    CouncilResult {
        winner: Option<EmpireId>,
        winner_votes: u32,
        total_votes: u32,
    },
    /// Der legendäre Orion-Wächter wurde besiegt und gewährt eine Spitzen-Tech + Credits!
    OrionGuardianDefeated {
        bonus_tech: Option<TechId>,
        bonus_credits: i32,
    },
    /// Ein Gut wurde am Galaxie-Markt gehandelt.
    GoodTraded {
        good_id: GoodId,
        amount: u32,
        is_buy: bool,
        credits_delta: i32,
    },
    /// Ein zufälliger Wanderhändler ist eingetroffen und bietet Rabatt.
    WanderingTraderArrived {
        featured_good: GoodId,
        discount_pct: i32,
    },
    /// Der Bau einer Megastruktur wurde gestartet.
    MegastructureStarted {
        system_id: SystemId,
        structure_id: MegastructureId,
    },
    /// Der Ausbau einer Megastruktur zur nächsten Stufe wurde gestartet.
    MegastructureUpgradeStarted {
        system_id: SystemId,
        target_stage: u8,
    },
    /// Eine Baustufe einer Megastruktur wurde fertiggestellt.
    MegastructureStageCompleted {
        system_id: SystemId,
        structure_id: MegastructureId,
        stage: u8,
    },
    /// Der Auto-Bau-Modus einer Kolonie wurde geändert (M41).
    ColonyAutoBuildUpdated {
        colony_id: ColonyId,
        mode: ColonyAutoBuild,
    },
    /// Der Flotten-Sammelpunkt einer Kolonie wurde geändert (M41).
    RallyPointUpdated {
        colony_id: ColonyId,
        target_system: Option<SystemId>,
    },
    /// Die galaktische Endgame-Krise (*Leeren-Nomaden*) ist ausgebrochen (M42).
    CrisisStarted { system_id: SystemId },
    /// Die galaktische Endgame-Krise wurde vollständig besiegt (M42).
    CrisisDefeated { bonus_credits: i32 },
    /// Ein Planeten-Terraforming-Projekt wurde eingereiht (M43).
    TerraformQueued { colony_id: ColonyId },
    /// Ein Planet wurde erfolgreich auf ein besseres Biom terraformiert (M43).
    PlanetTerraformed {
        colony_id: ColonyId,
        planet_id: PlanetId,
        new_biome: Biome,
    },
    /// Der Auto-Erkunden-Modus einer Flotte wurde umgeschaltet (M55).
    AutoExploreToggled { fleet_id: FleetId, enabled: bool },
    /// Der Wartestatus (Standby) einer Flotte wurde umgeschaltet.
    FleetStandbyToggled { fleet_id: FleetId, enabled: bool },
    /// Eine neue interstellare Handelsroute wurde eingerichtet (M63).
    TradeRouteCreated {
        route_id: TradeRouteId,
        from_colony: ColonyId,
        to_colony: ColonyId,
        good_id: GoodId,
    },
    /// Eine interstellare Handelsroute wurde beendet (M63).
    TradeRouteCancelled { route_id: TradeRouteId },
    /// Einer Handelsroute wurde eine Eskorte zugewiesen oder entzogen (M65).
    TradeEscortAssigned {
        route_id: TradeRouteId,
        fleet_id: Option<FleetId>,
    },
    /// Eine ungeschützte Handelsroute wurde von Piraten oder Kriegsgegnern überfallen (M65).
    TradeRouteRaided {
        route_id: TradeRouteId,
        good_id: GoodId,
        by_war_enemy: bool,
    },
    /// Ein KI-Reich hat einen zeitlich begrenzten Liefervertrag angeboten (M65).
    DeliveryContractOffered {
        contract_id: DeliveryContractId,
        issuer_empire: EmpireId,
        good_id: GoodId,
        quantity: u32,
        reward_credits: i32,
    },
    /// Ein KI-Liefervertrag wurde erfolgreich erfüllt (M65).
    DeliveryContractFulfilled {
        contract_id: DeliveryContractId,
        issuer_empire: EmpireId,
        good_id: GoodId,
        quantity: u32,
        reward_credits: i32,
        reward_trust: i32,
    },
    /// Die automatischen Handels-Schwellenwerte für ein Gut wurden aktualisiert (M66).
    AutoTradeRuleUpdated {
        good_id: GoodId,
        buy_below: Option<u32>,
        sell_above: Option<u32>,
    },
    /// Ein Imperiums-Edikt wurde aktiviert oder deaktiviert (M67).
    EmpireEdictToggled { edict: EmpireEdict, active: bool },
    /// Eine neue Traditions-Stufe wurde gegen Einfluss freigeschaltet (M68).
    TraditionAdopted {
        tree: TraditionTree,
        new_level: u8,
        cost: i32,
    },
    /// Ein Aufstiegspfad wurde dauerhaft freigeschaltet (M68).
    AscensionPerkUnlocked { perk: AscensionPerk },
    /// Ein Anführer hat eine Spezialisierung gewählt (M69).
    LeaderSpecialized {
        leader_id: LeaderId,
        specialization: LeaderSpecialization,
    },
    /// Ein Anführer ging in den Ruhestand und übergab an einen Nachfolger (M69).
    LeaderRetired {
        leader_id: LeaderId,
        successor_name: String,
    },
    /// Eine archäologische Ausgrabung wurde gestartet (M70).
    ExcavationStarted { system_id: SystemId, relic: RelicId },
    /// Ein Kapitel einer Ausgrabungsstätte wurde abgeschlossen (M70).
    ExcavationChapterCompleted {
        system_id: SystemId,
        relic: RelicId,
        chapter: u8,
    },
    /// Ein antikes Relikt wurde vollständig ausgegraben und im Tresor gesichert (M70).
    RelicDiscovered { system_id: SystemId, relic: RelicId },
    /// Der aktive Effekt eines Relikts wurde ausgelöst (M70).
    RelicActivated { relic: RelicId },
    /// Ein Raumschlacht-Trümmerfeld wurde durch ein Wissenschaftsschiff geborgen (M71).
    DebrisSalvaged {
        system_id: SystemId,
        research_gained: i32,
        alloys_gained: u32,
    },
    /// Über eine Resolution in der Galaktischen Gemeinschaft wurde abgestimmt (M73).
    ResolutionVoted {
        resolution: GalacticResolution,
        passed: bool,
        active: bool,
        yes_votes: u32,
        no_votes: u32,
    },
    /// Eine gemeinsame Föderations-Flotte wurde entsandt (M73).
    FederationFleetCalled {
        system_id: SystemId,
        fleet_id: FleetId,
    },
    /// Eine dynamische Mid-Game-Krise ist ausgebrochen (M74).
    MidGameCrisisStarted {
        kind: MidGameCrisisKind,
        system_id: SystemId,
    },
    /// Eine Mid-Game-Krise wurde erfolgreich überwunden (M74).
    MidGameCrisisResolved {
        kind: MidGameCrisisKind,
        reward_credits: i32,
    },
    /// Ein uraltes Vorläufer-Reich ist erwacht (M74).
    PrecursorAwakened { system_id: SystemId },
    /// Das erwachte Vorläufer-Reich wurde besiegt (M74).
    PrecursorDefeated { bonus_research: i32 },
    /// Die Forschungs-Gewichtung der 3 Disziplinen wurde angepasst (M80).
    ResearchWeightsUpdated {
        physics: u8,
        engineering: u8,
        society: u8,
    },
    /// Eine Waffen-Modifikation wurde auf ein Schiffsdesign angewendet (M81).
    WeaponModApplied {
        design_id: ShipDesignId,
        weapon_mod: WeaponMod,
    },
    /// Ein neuer künstlicher Hyperraum-Korridor wurde erschaffen (M83).
    StarlaneCreated {
        from_system: SystemId,
        to_system: SystemId,
    },
    /// Ein Subraum-Blockierer wurde aktiviert oder deaktiviert (M83).
    SubspaceSnareToggled { system_id: SystemId, active: bool },
    /// Eine Kolonie wurde zur Hochdichte-Ökopolis ausgebaut (M84).
    ColonyUpgradedToEcopolis { colony_id: ColonyId },
    /// Eine wiederholbare Endgame-Technologie hat eine neue Stufe erreicht (M86).
    RepeatableTechCompleted { tech: RepeatableTech, new_level: u32 },
    /// Ein System, Planet, Schiff oder eine Flotte wurde umbenannt (M94).
    EntityRenamed { new_name: String },
    /// Eine Kolonie wurde blockiert oder die Blockade aufgehoben (M99).
    ColonyBlockaded { colony_id: ColonyId, active: bool },
    /// Ein Versorgungs-Außenposten wurde errichtet (M105).
    OutpostBuilt { system_id: SystemId },
    /// Ein unbewohnter Planet wurde per Planeten-Cracker zerlegt (M108).
    PlanetCracked {
        system_id: SystemId,
        planet_id: PlanetId,
    },
    /// Ein lokales Kolonie-Edikt wurde aktiviert oder deaktiviert (M117).
    ColonyEdictToggled {
        colony_id: ColonyId,
        edict: ColonyEdict,
        enabled: bool,
    },
    /// Die strategische Reichs-Politik wurde gewechselt (M117).
    EmpirePolicyChanged { policy: EmpirePolicy },
    /// Ein serialisierter Spielstand wurde erfolgreich geladen.
    GameLoaded { turn: u32, seed: u64 },
    /// Die Partie wurde durch eine Sieg- oder Niederlage-Bedingung beendet.
    GameEnded { result: GameResult },
    /// Eine Runde wurde erfolgreich abgeschlossen.
    TurnEnded {
        new_turn: u32,
        credits_delta: i32,
        research_delta: i32,
    },
}

/// Typisierte Fehler bei ungültigen oder fehlgeschlagenen Kommandos.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum GameError {
    #[error("Ungültiges Kommando: {0}")]
    InvalidCommand(String),
}
