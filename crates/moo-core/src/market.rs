use std::collections::BTreeMap;

use rand::{rngs::StdRng, Rng, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::{
    colony::{ColonyId, EmpireId},
    command::{GameError, GameEvent},
    data::{BuildingId, GameDatabase},
    diplomacy::DiplomaticStance,
    fleet::FleetId,
    galaxy::{Biome, MineralRichness, SystemId},
    state::GameState,
};

/// Maximales Lagerlimit pro Gut im Reichslager.
pub const MAX_GOOD_STORAGE: u32 = 200;
/// Credits-Ertrag pro Runde und zugewiesenem Frachter auf einer Handelsroute (M63).
pub const TRADE_ROUTE_CREDITS_PER_FREIGHTER: i32 = 3;

const fn default_next_route_id() -> u32 {
    1
}

const fn default_next_contract_id() -> u32 {
    1
}

/// Basis-Überfallchance (%) pro Runde für ungeschützte Handelsrouten (M65).
pub const BASE_PIRATE_RAID_CHANCE_PCT: u32 = 15;
/// Erhöhte Überfallchance (%) pro Runde während eines Krieges (M65).
pub const WAR_RAID_CHANCE_PCT: u32 = 30;
/// Maximale Anzahl gleichzeitig aktiver KI-Lieferverträge (M65).
pub const MAX_ACTIVE_DELIVERY_CONTRACTS: usize = 2;

/// Eindeutige ID einer interstellaren Handelsroute (M63).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TradeRouteId(pub u32);

/// Eindeutige ID eines KI-Liefervertrags (M65).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DeliveryContractId(pub u32);

/// Feste interstellare Warenroute zwischen zwei eigenen Kolonien (M63/M65).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradeRoute {
    pub id: TradeRouteId,
    pub from_colony: ColonyId,
    pub to_colony: ColonyId,
    pub good_id: GoodId,
    pub freighters_assigned: u32,
    /// Optionale eigene Kriegsflotte als Konvoi-Eskorte (schützt vor Überfällen, M65).
    #[serde(default)]
    pub escort_fleet: Option<FleetId>,
}

/// Zeitlich begrenzter Liefervertrag eines KI-Reichs gegen Credits & Vertrauen (M65).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliveryContract {
    pub id: DeliveryContractId,
    pub issuer_empire: EmpireId,
    pub issuer_name: String,
    pub good_id: GoodId,
    pub quantity: u32,
    pub reward_credits: i32,
    pub reward_trust: i32,
    pub turns_remaining: u32,
}

/// Typisierte Güter-ID aus `assets/data/goods.json`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GoodId(pub String);

impl GoodId {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Statische Definition eines Rohstoffs oder verarbeiteten Gutes (Anno-Kette).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoodDef {
    pub id: GoodId,
    pub name: String,
    pub base_price: i32,
    pub is_raw: bool,
    #[serde(default)]
    pub inputs: Vec<(GoodId, u32)>,
    #[serde(default)]
    pub producer_building: Option<BuildingId>,
}

/// Ein zufälliger Wanderhändler, der temporär Rabatte auf ein Gut anbietet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WanderingTrader {
    pub name: String,
    pub system_id: SystemId,
    pub featured_good: GoodId,
    pub discount_pct: i32,
    pub turns_remaining: u32,
}

/// Automatische Kauf-/Verkaufs-Schwellenwerte pro Gut im Waren-Kontor (M66).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AutoTradeRule {
    /// Kauft automatisch nach, wenn der Bestand unter diesem Wert liegt (`None` = aus).
    pub buy_below: Option<u32>,
    /// Verkauft automatisch Überschuss über diesem Wert (`None` = aus).
    pub sell_above: Option<u32>,
}

/// Lager- und Markt-Zustand des Spieler-Imperiums.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketState {
    pub stockpile: BTreeMap<GoodId, u32>,
    /// Prozentualer Preis-Modifikator (100 = Basispreis, Bereich 50..=200).
    pub price_pct: BTreeMap<GoodId, i32>,
    pub wandering_trader: Option<WanderingTrader>,
    /// Aktive interstellare Handelsrouten zwischen eigenen Kolonien (M63).
    #[serde(default)]
    pub trade_routes: Vec<TradeRoute>,
    #[serde(default = "default_next_route_id")]
    pub next_route_id: u32,
    /// Zeitlich begrenzte Lieferverträge von KI-Reichen (M65).
    #[serde(default)]
    pub contracts: Vec<DeliveryContract>,
    #[serde(default = "default_next_contract_id")]
    pub next_contract_id: u32,
    /// Automatische Kauf-/Verkaufs-Schwellenwerte pro Gut (M66).
    #[serde(default)]
    pub auto_trade_rules: BTreeMap<GoodId, AutoTradeRule>,
}

impl Default for MarketState {
    fn default() -> Self {
        Self {
            stockpile: BTreeMap::new(),
            price_pct: BTreeMap::new(),
            wandering_trader: None,
            trade_routes: Vec::new(),
            next_route_id: 1,
            contracts: Vec::new(),
            next_contract_id: 1,
            auto_trade_rules: BTreeMap::new(),
        }
    }
}

impl MarketState {
    /// Anzahl der aktuell auf Handelsrouten gebundenen Frachter (M63).
    #[must_use]
    pub fn assigned_route_freighters(&self) -> u32 {
        self.trade_routes.iter().map(|r| r.freighters_assigned).sum()
    }

    /// Pro-Runde-Credits-Ertrag aller aktiven Handelsrouten (M63).
    #[must_use]
    pub fn trade_route_credits_per_turn(&self) -> i32 {
        (self.assigned_route_freighters() as i32) * TRADE_ROUTE_CREDITS_PER_FREIGHTER
    }
    /// Aktueller Lagerbestand eines Gutes.
    #[must_use]
    pub fn stock(&self, id: &GoodId) -> u32 {
        self.stockpile.get(id).copied().unwrap_or(0)
    }

    /// Aktueller Kaufpreis pro Einheit (berücksichtigt Marktdynamik & Wanderhändler-Rabatt).
    #[must_use]
    pub fn buy_price(&self, def: &GoodDef) -> i32 {
        let pct = self.price_pct.get(&def.id).copied().unwrap_or(100);
        let mut price = ((def.base_price * pct + 50) / 100).max(2);
        if let Some(trader) = &self.wandering_trader {
            if trader.featured_good == def.id {
                price = ((price * (100 - trader.discount_pct)) / 100).max(1);
            }
        }
        price
    }

    /// Aktueller Verkaufspreis pro Einheit (75 % des Marktpreises).
    #[must_use]
    pub fn sell_price(&self, def: &GoodDef) -> i32 {
        let pct = self.price_pct.get(&def.id).copied().unwrap_or(100);
        let market = ((def.base_price * pct) / 100).max(2);
        ((market * 75) / 100).max(1)
    }
}

/// Kauft oder verkauft eine Menge eines Gutes am Galaxie-Markt.
pub fn trade_good(
    state: &mut GameState,
    db: &GameDatabase,
    good_id: GoodId,
    amount: u32,
    is_buy: bool,
) -> Result<Vec<GameEvent>, GameError> {
    if amount == 0 {
        return Err(GameError::InvalidCommand(
            "Handelsmenge muss mindestens 1 sein.".to_string(),
        ));
    }
    let Some(def) = db.good(&good_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Unbekanntes Gut '{}'.",
            good_id.as_str()
        )));
    };

    if is_buy {
        let current = state.market.stock(&good_id);
        if current.saturating_add(amount) > MAX_GOOD_STORAGE {
            return Err(GameError::InvalidCommand(format!(
                "Lagerlimit ({MAX_GOOD_STORAGE}) für '{}' würde überschritten.",
                def.name
            )));
        }
        let unit_price = state.market.buy_price(def);
        let total_cost = unit_price * (amount as i32);
        if state.empire.credits < total_cost {
            return Err(GameError::InvalidCommand(format!(
                "Nicht genügend Credits ({total_cost} benötigt, {} vorhanden).",
                state.empire.credits
            )));
        }
        state.empire.credits -= total_cost;
        *state.market.stockpile.entry(good_id.clone()).or_insert(0) += amount;
        let pct = state.market.price_pct.entry(good_id.clone()).or_insert(100);
        *pct = (*pct + (amount as i32) * 3).clamp(50, 200);

        Ok(vec![GameEvent::GoodTraded {
            good_id,
            amount,
            is_buy: true,
            credits_delta: -total_cost,
        }])
    } else {
        let current = state.market.stock(&good_id);
        if current < amount {
            return Err(GameError::InvalidCommand(format!(
                "Nicht genügend '{}' im Lager ({current} vorhanden, {amount} benötigt).",
                def.name
            )));
        }
        let unit_price = state.market.sell_price(def);
        let total_gain = unit_price * (amount as i32);
        state.empire.credits += total_gain;
        if let Some(entry) = state.market.stockpile.get_mut(&good_id) {
            *entry = entry.saturating_sub(amount);
        }
        let pct = state.market.price_pct.entry(good_id.clone()).or_insert(100);
        *pct = (*pct - (amount as i32) * 3).clamp(50, 200);

        Ok(vec![GameEvent::GoodTraded {
            good_id,
            amount,
            is_buy: false,
            credits_delta: total_gain,
        }])
    }
}

/// Legt eine neue interstellare Handelsroute zwischen zwei eigenen Kolonien an (M63).
pub fn create_trade_route(
    state: &mut GameState,
    db: &GameDatabase,
    from_colony: ColonyId,
    to_colony: ColonyId,
    good_id: GoodId,
    freighters: u32,
) -> Result<Vec<GameEvent>, GameError> {
    if from_colony == to_colony {
        return Err(GameError::InvalidCommand(
            "Start- und Zielkolonie einer Handelsroute müssen verschieden sein.".to_string(),
        ));
    }
    if freighters == 0 {
        return Err(GameError::InvalidCommand(
            "Mindestens 1 Frachter muss der Handelsroute zugewiesen werden.".to_string(),
        ));
    }
    if db.good(&good_id).is_none() {
        return Err(GameError::InvalidCommand(format!(
            "Unbekanntes Gut '{}'.",
            good_id.as_str()
        )));
    }
    let player_id = state.empire.id;
    let from_ok = state
        .colonies
        .iter()
        .any(|c| c.id == from_colony && c.owner == player_id);
    let to_ok = state
        .colonies
        .iter()
        .any(|c| c.id == to_colony && c.owner == player_id);
    if !from_ok || !to_ok {
        return Err(GameError::InvalidCommand(
            "Beide Kolonien müssen dem Spieler gehören.".to_string(),
        ));
    }
    let used = state.market.assigned_route_freighters();
    if used.saturating_add(freighters) > state.empire.freighters {
        return Err(GameError::InvalidCommand(format!(
            "Nicht genügend freie Frachter ({} frei, {freighters} benötigt).",
            state.empire.freighters.saturating_sub(used)
        )));
    }

    let route_id = TradeRouteId(state.market.next_route_id.max(1));
    state.market.next_route_id = route_id.0.saturating_add(1);
    state.market.trade_routes.push(TradeRoute {
        id: route_id,
        from_colony,
        to_colony,
        good_id: good_id.clone(),
        freighters_assigned: freighters,
        escort_fleet: None,
    });

    Ok(vec![GameEvent::TradeRouteCreated {
        route_id,
        from_colony,
        to_colony,
        good_id,
    }])
}

/// Beendet eine bestehende interstellare Handelsroute und gibt ihre Frachter frei (M63).
pub fn cancel_trade_route(
    state: &mut GameState,
    route_id: TradeRouteId,
) -> Result<Vec<GameEvent>, GameError> {
    let Some(pos) = state
        .market
        .trade_routes
        .iter()
        .position(|r| r.id == route_id)
    else {
        return Err(GameError::InvalidCommand(format!(
            "Handelsroute {:?} nicht gefunden.",
            route_id
        )));
    };
    state.market.trade_routes.remove(pos);
    Ok(vec![GameEvent::TradeRouteCancelled { route_id }])
}

/// Prüft, ob eine Spieler-Flotte mindestens ein bewaffnetes Kriegsschiff enthält (M65).
#[must_use]
pub fn fleet_has_combat_ship(state: &GameState, fleet_id: FleetId) -> bool {
    state
        .fleets
        .iter()
        .find(|f| f.id == fleet_id && f.owner == state.empire.id)
        .is_some_and(|fleet| fleet.ships.iter().any(|ship| ship.attack > 0))
}

/// Weist einer Handelsroute eine eigene Kriegsflotte als Eskorte zu oder entfernt sie (M65).
pub fn assign_trade_escort(
    state: &mut GameState,
    route_id: TradeRouteId,
    fleet_id: Option<FleetId>,
) -> Result<Vec<GameEvent>, GameError> {
    if !state.market.trade_routes.iter().any(|r| r.id == route_id) {
        return Err(GameError::InvalidCommand(format!(
            "Handelsroute {:?} nicht gefunden.",
            route_id
        )));
    }
    if let Some(fid) = fleet_id {
        if !fleet_has_combat_ship(state, fid) {
            return Err(GameError::InvalidCommand(
                "Eskorte erfordert eine eigene Flotte mit mindestens einem bewaffneten Kriegsschiff."
                    .to_string(),
            ));
        }
        // Falls die Flotte bereits eine andere Route eskortiert, dort abziehen.
        for route in &mut state.market.trade_routes {
            if route.escort_fleet == Some(fid) {
                route.escort_fleet = None;
            }
        }
    }
    if let Some(route) = state
        .market
        .trade_routes
        .iter_mut()
        .find(|r| r.id == route_id)
    {
        route.escort_fleet = fleet_id;
    }
    Ok(vec![GameEvent::TradeEscortAssigned { route_id, fleet_id }])
}

/// Erfüllt einen offenen KI-Liefervertrag gegen Credits und diplomatisches Vertrauen (M65).
pub fn fulfill_delivery_contract(
    state: &mut GameState,
    contract_id: DeliveryContractId,
) -> Result<Vec<GameEvent>, GameError> {
    let Some(pos) = state
        .market
        .contracts
        .iter()
        .position(|c| c.id == contract_id)
    else {
        return Err(GameError::InvalidCommand(format!(
            "Liefervertrag {:?} nicht gefunden.",
            contract_id
        )));
    };
    let contract = state.market.contracts[pos].clone();

    let at_war = state
        .relations
        .iter()
        .any(|r| r.empire_id == contract.issuer_empire && r.stance == DiplomaticStance::War);
    if at_war {
        return Err(GameError::InvalidCommand(
            "Lieferverträge können im Kriegszustand nicht erfüllt werden.".to_string(),
        ));
    }

    let stock = state.market.stock(&contract.good_id);
    if stock < contract.quantity {
        return Err(GameError::InvalidCommand(format!(
            "Nicht genügend Waren im Lager ({stock} vorhanden, {} benötigt).",
            contract.quantity
        )));
    }

    if let Some(entry) = state.market.stockpile.get_mut(&contract.good_id) {
        *entry = entry.saturating_sub(contract.quantity);
    }
    state.empire.credits += contract.reward_credits;
    if let Some(rel) = state
        .relations
        .iter_mut()
        .find(|r| r.empire_id == contract.issuer_empire)
    {
        rel.trust = (rel.trust + contract.reward_trust).clamp(-100, 100);
    }
    state.market.contracts.remove(pos);

    Ok(vec![GameEvent::DeliveryContractFulfilled {
        contract_id: contract.id,
        issuer_empire: contract.issuer_empire,
        good_id: contract.good_id,
        quantity: contract.quantity,
        reward_credits: contract.reward_credits,
        reward_trust: contract.reward_trust,
    }])
}

/// Setzt automatische Kauf-/Verkaufs-Schwellenwerte für ein Gut im Waren-Kontor (M66).
pub fn set_auto_trade_rule(
    state: &mut GameState,
    db: &GameDatabase,
    good_id: GoodId,
    buy_below: Option<u32>,
    sell_above: Option<u32>,
) -> Result<Vec<GameEvent>, GameError> {
    if db.good(&good_id).is_none() {
        return Err(GameError::InvalidCommand(format!(
            "Unbekanntes Gut '{}'.",
            good_id.as_str()
        )));
    }
    if let Some(b) = buy_below {
        if b > MAX_GOOD_STORAGE {
            return Err(GameError::InvalidCommand(format!(
                "Kaufschwelle ({b}) darf das Lagerlimit ({MAX_GOOD_STORAGE}) nicht überschreiten."
            )));
        }
    }
    if let Some(s) = sell_above {
        if s > MAX_GOOD_STORAGE {
            return Err(GameError::InvalidCommand(format!(
                "Verkaufsschwelle ({s}) darf das Lagerlimit ({MAX_GOOD_STORAGE}) nicht überschreiten."
            )));
        }
    }
    if let (Some(b), Some(s)) = (buy_below, sell_above) {
        if b > s {
            return Err(GameError::InvalidCommand(format!(
                "Kaufschwelle ({b}) darf nicht über der Verkaufsschwelle ({s}) liegen."
            )));
        }
    }

    if buy_below.is_none() && sell_above.is_none() {
        state.market.auto_trade_rules.remove(&good_id);
    } else {
        state.market.auto_trade_rules.insert(
            good_id.clone(),
            AutoTradeRule {
                buy_below,
                sell_above,
            },
        );
    }

    Ok(vec![GameEvent::AutoTradeRuleUpdated {
        good_id,
        buy_below,
        sell_above,
    }])
}

fn deterministic_roll_pct(seed: u64, turn: u32, salt: u64) -> u32 {
    let mut x = seed
        ^ (u64::from(turn).wrapping_mul(0x9E37_79B9_7F4A_7C15))
        ^ (salt.wrapping_mul(0xBF58_476D_1CE4_E5B9));
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x % 100) as u32
}

/// Führt am Rundenende Rohstoff-Förderung, Produktionsketten, Handelsrouten & Wanderhändler aus.
/// Gibt `(trade_route_credits, events)` zurück.
pub fn advance_market_turn(state: &mut GameState, db: &GameDatabase) -> (i32, Vec<GameEvent>) {
    let player_id = state.empire.id;
    let mut events = Vec::new();

    // 1. Rohstoffe aus eigenen Kolonien fördern
    let ore_id = GoodId("ore".to_string());
    let crystals_id = GoodId("crystals".to_string());
    let helium_id = GoodId("helium3".to_string());
    let biomass_id = GoodId("biomass".to_string());

    for colony in state.colonies.iter().filter(|c| c.owner == player_id) {
        if let Some(planet) = state.galaxy.planet(colony.planet_id) {
            let ore_gain = match planet.minerals {
                MineralRichness::UltraRich => 4,
                MineralRichness::Rich => 3,
                MineralRichness::Abundant => 2,
                MineralRichness::Poor => 1,
                MineralRichness::UltraPoor => 1,
            };
            add_capped(&mut state.market.stockpile, &ore_id, ore_gain);

            let bio_gain = match planet.biome {
                Biome::Gaia | Biome::Terran => 2,
                Biome::Ocean | Biome::Swamp => 1,
                _ => 0,
            };
            if bio_gain > 0 {
                add_capped(&mut state.market.stockpile, &biomass_id, bio_gain);
            }
            // M64: Planetare Rohstoffvorkommen (+3 spezialisierter Rohstoff/Runde)
            if let Some(dep) = planet.deposit {
                let dep_good = match dep {
                    crate::ResourceDeposit::RichOreVeins => &ore_id,
                    crate::ResourceDeposit::CrystalVeins => &crystals_id,
                    crate::ResourceDeposit::Helium3Pockets => &helium_id,
                    crate::ResourceDeposit::ExoticSpores => &biomass_id,
                };
                add_capped(&mut state.market.stockpile, dep_good, 3);
            }

            let crystal_gain = match planet.biome {
                Biome::Barren | Biome::Tundra | Biome::Arid => 2,
                _ => 1,
            };
            add_capped(&mut state.market.stockpile, &crystals_id, crystal_gain);
            add_capped(&mut state.market.stockpile, &helium_id, 1);
        }
    }

    // 2. Weiterverarbeitung (Anno-Produktionsketten mit Engpass-Prüfung)
    for good in db.goods.iter().filter(|g| !g.is_raw) {
        let Some(req_building) = &good.producer_building else {
            continue;
        };
        let active_factories = state
            .colonies
            .iter()
            .filter(|c| c.owner == player_id && c.buildings.contains(req_building))
            .count();

        for _ in 0..active_factories {
            let has_inputs = good
                .inputs
                .iter()
                .all(|(in_id, qty)| state.market.stock(in_id) >= *qty);
            if !has_inputs || state.market.stock(&good.id) >= MAX_GOOD_STORAGE {
                break;
            }
            for (in_id, qty) in &good.inputs {
                if let Some(e) = state.market.stockpile.get_mut(in_id) {
                    *e = e.saturating_sub(*qty);
                }
            }
            add_capped(&mut state.market.stockpile, &good.id, 1);
        }
    }

    // 2a. Interstellare Handelsrouten (M63/M65): Eskorten prüfen, Überfälle auswerten, Waren & Credits liefern.
    let owned_colonies: std::collections::BTreeSet<ColonyId> = state
        .colonies
        .iter()
        .filter(|c| c.owner == player_id)
        .map(|c| c.id)
        .collect();
    state
        .market
        .trade_routes
        .retain(|r| owned_colonies.contains(&r.from_colony) && owned_colonies.contains(&r.to_colony));

    // Ungültige/zerstörte Eskorten bereinigen
    let valid_escorts: std::collections::BTreeSet<FleetId> = state
        .fleets
        .iter()
        .filter(|f| f.owner == player_id && fleet_has_combat_ship(state, f.id))
        .map(|f| f.id)
        .collect();
    for route in &mut state.market.trade_routes {
        if let Some(fid) = route.escort_fleet {
            if !valid_escorts.contains(&fid) {
                route.escort_fleet = None;
            }
        }
    }

    let at_war_with_any = state
        .relations
        .iter()
        .any(|r| r.stance == DiplomaticStance::War);
    let raid_chance = if at_war_with_any {
        WAR_RAID_CHANCE_PCT
    } else {
        BASE_PIRATE_RAID_CHANCE_PCT
    };

    let mut route_deliveries: Vec<(GoodId, u32)> = Vec::new();
    let mut trade_route_credits = 0_i32;
    for route in &state.market.trade_routes {
        let raided = route.escort_fleet.is_none()
            && state.turn >= 2
            && deterministic_roll_pct(
                state.seed,
                state.turn,
                u64::from(route.id.0).wrapping_add(0x5A17_0001),
            ) < raid_chance;
        if raided {
            events.push(GameEvent::TradeRouteRaided {
                route_id: route.id,
                good_id: route.good_id.clone(),
                by_war_enemy: at_war_with_any,
            });
        } else {
            route_deliveries.push((route.good_id.clone(), route.freighters_assigned));
            trade_route_credits +=
                (route.freighters_assigned as i32) * TRADE_ROUTE_CREDITS_PER_FREIGHTER;
        }
    }
    for (gid, qty) in route_deliveries {
        add_capped(&mut state.market.stockpile, &gid, qty);
    }

    // 2b. Bevölkerungsstufen & Konsumgüter-Bedürfnisse der Spieler-Kolonien versorgen (M62).
    // Spezialisten (Pop >= 6) verbrauchen Bio-Masse + Luxusgüter; Elite (Pop >= 10) Luxusgüter + Mikrochips.
    let microchips_id = GoodId("microchips".to_string());
    let luxury_id = GoodId("luxury_goods".to_string());

    for colony in state.colonies.iter_mut().filter(|c| c.owner == player_id) {
        if colony.population >= 10
            && state.market.stock(&luxury_id) >= 1
            && state.market.stock(&microchips_id) >= 1
        {
            if let Some(v) = state.market.stockpile.get_mut(&luxury_id) {
                *v = v.saturating_sub(1);
            }
            if let Some(v) = state.market.stockpile.get_mut(&microchips_id) {
                *v = v.saturating_sub(1);
            }
            colony.citizen_tier = crate::CitizenTier::Elite;
            colony.goods_supplied = true;
        } else if colony.population >= 6
            && state.market.stock(&biomass_id) >= 1
            && state.market.stock(&luxury_id) >= 1
        {
            if let Some(v) = state.market.stockpile.get_mut(&biomass_id) {
                *v = v.saturating_sub(1);
            }
            if let Some(v) = state.market.stockpile.get_mut(&luxury_id) {
                *v = v.saturating_sub(1);
            }
            colony.citizen_tier = crate::CitizenTier::Specialists;
            colony.goods_supplied = true;
        } else {
            colony.citizen_tier = crate::CitizenTier::Pioneers;
            colony.goods_supplied = false;
        }
    }

    // 2c. Automatisches Waren-Kontor & Marktschwellen ausführen (M66)
    let rules_snapshot: Vec<(GoodId, AutoTradeRule)> = state
        .market
        .auto_trade_rules
        .iter()
        .map(|(id, r)| (id.clone(), *r))
        .collect();
    for (good_id, rule) in rules_snapshot {
        let Some(def) = db.good(&good_id) else {
            continue;
        };
        if let Some(sell_limit) = rule.sell_above {
            let stock = state.market.stock(&good_id);
            if stock > sell_limit {
                let excess = stock - sell_limit;
                if let Ok(mut evs) = trade_good(state, db, good_id.clone(), excess, false) {
                    events.append(&mut evs);
                }
            }
        }
        if let Some(buy_target) = rule.buy_below {
            let stock = state.market.stock(&good_id);
            if stock < buy_target && state.empire.credits > 0 {
                let unit_price = state.market.buy_price(def).max(1);
                let affordable = (state.empire.credits / unit_price) as u32;
                let amount = (buy_target - stock).min(affordable);
                if amount > 0 {
                    if let Ok(mut evs) = trade_good(state, db, good_id.clone(), amount, true) {
                        events.append(&mut evs);
                    }
                }
            }
        }
    }

    // 3. Marktpreise langsam zurück Richtung 100 % normalisieren
    for pct in state.market.price_pct.values_mut() {
        if *pct > 100 {
            *pct = (*pct - 2).max(100);
        } else if *pct < 100 {
            *pct = (*pct + 2).min(100);
        }
    }

    // 4. Wanderhändler fortschreiben oder deterministisch spawnen
    if let Some(trader) = state.market.wandering_trader.as_mut() {
        if trader.turns_remaining <= 1 {
            state.market.wandering_trader = None;
        } else {
            trader.turns_remaining -= 1;
        }
    } else if !db.goods.is_empty() && state.turn >= 2 {
        state.rng_counter = state.rng_counter.wrapping_add(1);
        let mut rng = StdRng::seed_from_u64(
            state
                .seed
                .wrapping_add(state.rng_counter.wrapping_mul(0x94D0_49BB_1331_11EB)),
        );
        if rng.gen_range(0..100_u32) < 25 {
            let g_idx = rng.gen_range(0..db.goods.len());
            let featured = db.goods[g_idx].id.clone();
            let sys_id = state
                .colonies
                .iter()
                .find(|c| c.owner == player_id)
                .map_or(SystemId(0), |c| c.system_id);
            let trader = WanderingTrader {
                name: "Freihändler-Karawane".to_string(),
                system_id: sys_id,
                featured_good: featured.clone(),
                discount_pct: 30,
                turns_remaining: 4,
            };
            state.market.wandering_trader = Some(trader);
            events.push(GameEvent::WanderingTraderArrived {
                featured_good: featured,
                discount_pct: 30,
            });
        }
    }

    // 5. KI-Lieferverträge aktualisieren & deterministisch neu anbieten (M65)
    let peaceful_ai: Vec<(EmpireId, String)> = state
        .ai_empires
        .iter()
        .filter(|ai| {
            let alive = state.colonies.iter().any(|c| c.owner == ai.id);
            let war = state
                .relations
                .iter()
                .any(|r| r.empire_id == ai.id && r.stance == DiplomaticStance::War);
            alive && !war
        })
        .map(|ai| (ai.id, ai.name.clone()))
        .collect();

    state.market.contracts.retain_mut(|c| {
        let issuer_ok = peaceful_ai.iter().any(|(id, _)| *id == c.issuer_empire);
        if !issuer_ok || c.turns_remaining <= 1 {
            false
        } else {
            c.turns_remaining -= 1;
            true
        }
    });

    if state.turn >= 2
        && !peaceful_ai.is_empty()
        && !db.goods.is_empty()
        && state.market.contracts.len() < MAX_ACTIVE_DELIVERY_CONTRACTS
        && deterministic_roll_pct(state.seed, state.turn, 0xC047_8AC7) < 35
    {
        let ai_idx =
            (deterministic_roll_pct(state.seed, state.turn, 0xC047_8AC8) as usize) % peaceful_ai.len();
        let (issuer_empire, issuer_name) = peaceful_ai[ai_idx].clone();
        let g_idx =
            (deterministic_roll_pct(state.seed, state.turn, 0xC047_8AC9) as usize) % db.goods.len();
        let good_def = &db.goods[g_idx];
        let quantity = 4 + (deterministic_roll_pct(state.seed, state.turn, 0xC047_8ACA) % 5);
        let unit_price = state.market.buy_price(good_def);
        let reward_credits = ((unit_price * (quantity as i32) * 140) / 100).max(20);
        let contract_id = DeliveryContractId(state.market.next_contract_id.max(1));
        state.market.next_contract_id = contract_id.0.saturating_add(1);
        state.market.contracts.push(DeliveryContract {
            id: contract_id,
            issuer_empire,
            issuer_name,
            good_id: good_def.id.clone(),
            quantity,
            reward_credits,
            reward_trust: 10,
            turns_remaining: 6,
        });
        events.push(GameEvent::DeliveryContractOffered {
            contract_id,
            issuer_empire,
            good_id: good_def.id.clone(),
            quantity,
            reward_credits,
        });
    }

    (trade_route_credits, events)
}

fn add_capped(map: &mut BTreeMap<GoodId, u32>, id: &GoodId, amount: u32) {
    let entry = map.entry(id.clone()).or_insert(0);
    *entry = entry.saturating_add(amount).min(MAX_GOOD_STORAGE);
}

#[cfg(test)]
mod tests {
    use crate::{BuildingId, GameCommand, GameEngine, GameEvent};

    use super::{GoodId, MAX_GOOD_STORAGE};

    #[test]
    fn production_chains_convert_raw_goods_and_respect_bottlenecks() {
        let mut engine = GameEngine::new(42).expect("Engine");

        // Automatisierte Fabrik direkt auf der Heimatkolonie platzieren, um Legierungs-Kette zu testen
        let mut state = engine.state().clone();
        state.colonies[0]
            .buildings
            .push(BuildingId("automated_factory".to_string()));
        let ron = ron::to_string(&state).expect("Ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("Load");

        assert_eq!(engine.state().market.stock(&GoodId("alloys".to_string())), 0);
        engine.execute(GameCommand::EndTurn).expect("Turn 1");
        assert!(
            engine.state().market.stock(&GoodId("alloys".to_string())) >= 1,
            "Automatisierte Fabrik muss 2 Erz in 1 Legierung umwandeln"
        );
    }

    #[test]
    fn market_buy_sell_adjusts_dynamic_prices_and_enforces_storage_limit() {
        let mut engine = GameEngine::new(42).expect("Engine");
        let ore_id = GoodId("ore".to_string());
        let ore_def = engine.db().good(&ore_id).expect("Ore").clone();
        let initial_price = engine.state().market.buy_price(&ore_def);

        // 5 Erz kaufen -> Preis steigt, Bestand steigt
        let evs = engine
            .execute(GameCommand::TradeGood {
                good_id: ore_id.clone(),
                amount: 5,
                is_buy: true,
            })
            .expect("Buy ore");
        assert!(evs
            .iter()
            .any(|e| matches!(e, GameEvent::GoodTraded { is_buy: true, amount: 5, .. })));
        assert_eq!(engine.state().market.stock(&ore_id), 5);
        assert!(engine.state().market.buy_price(&ore_def) > initial_price);

        // Über Lagerlimit kaufen wird abgelehnt
        assert!(engine
            .execute(GameCommand::TradeGood {
                good_id: ore_id.clone(),
                amount: MAX_GOOD_STORAGE,
                is_buy: true,
            })
            .is_err());

        // 5 Erz verkaufen -> Bestand 0
        engine
            .execute(GameCommand::TradeGood {
                good_id: ore_id.clone(),
                amount: 5,
                is_buy: false,
            })
            .expect("Sell ore");
        assert_eq!(engine.state().market.stock(&ore_id), 0);
    }

    #[test]
    fn citizen_tiers_ascend_when_consumer_goods_are_supplied_and_boost_yields() {
        use super::*;
        let db = GameDatabase::load_embedded().expect("db");
        let mut state = GameState::new(42);
        let base_planet = state
            .galaxy
            .planet(state.colonies[0].planet_id)
            .expect("home planet")
            .clone();
        let base_yields = state.colonies[0].yields(&base_planet, &db);

        // 1. Mit Pop 6 + Bio-Masse + Luxusgüter -> Spezialisten (+2 Cr, +2 FP, +10% Moral)
        state.colonies[0].population = 6;
        state
            .market
            .stockpile
            .insert(GoodId("biomass".to_string()), 2);
        state
            .market
            .stockpile
            .insert(GoodId("luxury_goods".to_string()), 2);
        advance_market_turn(&mut state, &db);
        assert_eq!(state.colonies[0].citizen_tier, crate::CitizenTier::Specialists);
        assert!(state.colonies[0].goods_supplied);
        let spec_yields = state.colonies[0].yields(&base_planet, &db);
        assert!(spec_yields.credits >= base_yields.credits + 2);
        assert!(spec_yields.research >= base_yields.research + 2);
        assert_eq!(spec_yields.morale_pct, 110);

        // 2. Mit Pop 10 + Luxusgüter + Mikrochips -> Elite (+5 Cr, +4 FP, +2 Prod, +20% Moral)
        state.colonies[0].population = 10;
        state
            .market
            .stockpile
            .insert(GoodId("luxury_goods".to_string()), 2);
        state
            .market
            .stockpile
            .insert(GoodId("microchips".to_string()), 2);
        advance_market_turn(&mut state, &db);
        assert_eq!(state.colonies[0].citizen_tier, crate::CitizenTier::Elite);
        assert!(state.colonies[0].goods_supplied);
        let elite_yields = state.colonies[0].yields(&base_planet, &db);
        assert_eq!(elite_yields.morale_pct, 120);

        // 3. Ohne Waren im Lager -> fällt sauber auf Pioniere zurück
        state.market.stockpile.clear();
        state.colonies[0].population = 5;
        advance_market_turn(&mut state, &db);
        assert_eq!(state.colonies[0].citizen_tier, crate::CitizenTier::Pioneers);
        assert!(!state.colonies[0].goods_supplied);
    }

    #[test]
    fn trade_route_validates_freighters_delivers_goods_and_earns_credits() {
        use super::*;
        let db = GameDatabase::load_embedded().expect("db");
        let mut state = GameState::new(42);
        let player_id = state.empire.id;
        let col_a = state.colonies[0].id;

        // Zweite Spieler-Kolonie auf einem anderen Planeten anlegen
        let second_planet = state
            .galaxy
            .systems
            .iter()
            .skip(1)
            .find_map(|s| s.planets.first().map(|p| (s.id, p.clone())))
            .expect("second planet");
        let col_b = ColonyId(state.next_colony_id);
        state.next_colony_id += 1;
        state.colonies.push(crate::Colony::new_outpost(
            col_b,
            second_planet.0,
            &second_planet.1,
            player_id,
        ));
        state.empire.freighters = 4;

        // Gleiche Kolonie -> Fehler
        assert!(create_trade_route(
            &mut state,
            &db,
            col_a,
            col_a,
            GoodId("alloys".to_string()),
            1
        )
        .is_err());

        // Zu viele Frachter -> Fehler
        assert!(create_trade_route(
            &mut state,
            &db,
            col_a,
            col_b,
            GoodId("alloys".to_string()),
            5
        )
        .is_err());

        // Gültige Route mit 2 Frachtern für Legierungen anlegen
        let evs = create_trade_route(
            &mut state,
            &db,
            col_a,
            col_b,
            GoodId("alloys".to_string()),
            2,
        )
        .expect("create route");
        let route_id = evs
            .iter()
            .find_map(|e| match e {
                GameEvent::TradeRouteCreated { route_id, .. } => Some(*route_id),
                _ => None,
            })
            .expect("TradeRouteCreated event");
        assert_eq!(state.market.assigned_route_freighters(), 2);
        assert_eq!(
            state.market.trade_route_credits_per_turn(),
            2 * TRADE_ROUTE_CREDITS_PER_FREIGHTER
        );

        let (route_cr, _) = advance_market_turn(&mut state, &db);
        assert_eq!(route_cr, 2 * TRADE_ROUTE_CREDITS_PER_FREIGHTER);
        assert!(state.market.stock(&GoodId("alloys".to_string())) >= 2);

        // Route beenden -> Frachter wieder frei
        cancel_trade_route(&mut state, route_id).expect("cancel route");
        assert_eq!(state.market.assigned_route_freighters(), 0);
    }

    #[test]
    fn tier_three_chains_and_planetary_deposits_produce_high_tech_goods() {
        use super::*;
        let db = GameDatabase::load_embedded().expect("db");
        assert!(db.good(&GoodId("holo_matrices".to_string())).is_some());
        assert!(db.good(&GoodId("quantum_cores".to_string())).is_some());
        assert!(db.good(&GoodId("bio_elixirs".to_string())).is_some());

        let mut state = GameState::new(42);
        // Planet mit Kristalladern-Vorkommen + Quanten-Institut ausstatten
        let home_pid = state.colonies[0].planet_id;
        for sys in &mut state.galaxy.systems {
            for p in &mut sys.planets {
                if p.id == home_pid {
                    p.deposit = Some(crate::ResourceDeposit::CrystalVeins);
                }
            }
        }
        state.colonies[0]
            .buildings
            .push(BuildingId("quantum_institute".to_string()));
        state
            .market
            .stockpile
            .insert(GoodId("microchips".to_string()), 2);
        state
            .market
            .stockpile
            .insert(GoodId("luxury_goods".to_string()), 2);

        advance_market_turn(&mut state, &db);

        assert!(
            state.market.stock(&GoodId("crystals".to_string())) >= 3,
            "CrystalVeins deposit must yield at least +3 crystals"
        );
        assert!(
            state.market.stock(&GoodId("holo_matrices".to_string())) >= 1,
            "Quantum Institute must produce Tier-3 holo_matrices from microchips + luxury_goods"
        );
    }

    #[test]
    fn trade_route_escorts_prevent_raids_and_delivery_contracts_reward_credits_and_trust() {
        use super::*;
        let db = GameDatabase::load_embedded().expect("db");
        let mut state = GameState::new(42);
        let player_id = state.empire.id;

        // Zweite Spieler-Kolonie anlegen
        let mut second = state.colonies[0].clone();
        second.id = ColonyId(99);
        second.owner = player_id;
        state.colonies.push(second);
        state.empire.freighters = 4;

        let home_col_id = state.colonies[0].id;
        let evs = create_trade_route(
            &mut state,
            &db,
            home_col_id,
            ColonyId(99),
            GoodId("alloys".to_string()),
            2,
        )
        .expect("create route");
        let route_id = evs
            .iter()
            .find_map(|e| match e {
                GameEvent::TradeRouteCreated { route_id, .. } => Some(*route_id),
                _ => None,
            })
            .expect("route id");

        // Unbewaffnete Flotte (Kolonieschiff) darf keine Eskorte sein
        let unarmed_fleet = state
            .fleets
            .iter()
            .find(|f| f.owner == player_id && !fleet_has_combat_ship(&state, f.id))
            .map(|f| f.id);
        if let Some(uf) = unarmed_fleet {
            assert!(assign_trade_escort(&mut state, route_id, Some(uf)).is_err());
        }

        // Bewaffnete Startflotte (Späher mit Laser) als Eskorte zuweisen -> schützt über 20 Runden
        let combat_fleet = state
            .fleets
            .iter()
            .find(|f| f.owner == player_id && fleet_has_combat_ship(&state, f.id))
            .map(|f| f.id)
            .expect("armed starter fleet");
        assign_trade_escort(&mut state, route_id, Some(combat_fleet)).expect("assign escort");
        for t in 2..=20 {
            state.turn = t;
            let (cr, turn_evs) = advance_market_turn(&mut state, &db);
            assert_eq!(cr, 2 * TRADE_ROUTE_CREDITS_PER_FREIGHTER);
            assert!(
                !turn_evs
                    .iter()
                    .any(|e| matches!(e, GameEvent::TradeRouteRaided { .. })),
                "Escorted route must never be raided"
            );
        }

        // Eskorte entfernen -> ungeschützte Route wird innerhalb von 30 Runden deterministisch überfallen
        assign_trade_escort(&mut state, route_id, None).expect("remove escort");
        let mut saw_raid = false;
        let mut saw_contract = !state.market.contracts.is_empty();
        for t in 21..=60 {
            state.turn = t;
            let (_, turn_evs) = advance_market_turn(&mut state, &db);
            if turn_evs
                .iter()
                .any(|e| matches!(e, GameEvent::TradeRouteRaided { .. }))
            {
                saw_raid = true;
            }
            if !state.market.contracts.is_empty() {
                saw_contract = true;
            }
            if saw_raid && !state.market.contracts.is_empty() {
                break;
            }
        }
        assert!(saw_raid, "Unescorted route should face deterministic pirate raids");
        assert!(saw_contract, "Peaceful AI empire should offer delivery contracts");

        // Einen offenen Liefervertrag erfüllen -> Waren abgezogen, Credits + Vertrauen erhöht
        let contract = state.market.contracts[0].clone();
        state
            .market
            .stockpile
            .insert(contract.good_id.clone(), contract.quantity + 2);
        let credits_before = state.empire.credits;
        let trust_before = state
            .relations
            .iter()
            .find(|r| r.empire_id == contract.issuer_empire)
            .map_or(0, |r| r.trust);

        fulfill_delivery_contract(&mut state, contract.id).expect("fulfill contract");
        assert_eq!(
            state.empire.credits,
            credits_before + contract.reward_credits
        );
        let trust_after = state
            .relations
            .iter()
            .find(|r| r.empire_id == contract.issuer_empire)
            .map_or(0, |r| r.trust);
        assert_eq!(trust_after, (trust_before + contract.reward_trust).clamp(-100, 100));
        assert_eq!(state.market.stock(&contract.good_id), 2);
    }

    #[test]
    fn auto_trade_rules_validate_and_execute_buy_and_sell_thresholds() {
        use super::*;
        let db = GameDatabase::load_embedded().expect("db");
        let mut state = GameState::new(42);
        let ore = GoodId("ore".to_string());
        let lux = GoodId("luxury_goods".to_string());

        // Ungültige Regeln werden abgelehnt (buy_below > sell_above oder > Lagerlimit)
        assert!(set_auto_trade_rule(&mut state, &db, ore.clone(), Some(30), Some(10)).is_err());
        assert!(set_auto_trade_rule(
            &mut state,
            &db,
            ore.clone(),
            None,
            Some(MAX_GOOD_STORAGE + 1)
        )
        .is_err());

        // Auto-Verkauf für Erz über 10, Auto-Kauf für Luxusgüter unter 5
        state.market.stockpile.insert(ore.clone(), 18);
        state.market.stockpile.insert(lux.clone(), 0);
        state.empire.credits = 500;
        set_auto_trade_rule(&mut state, &db, ore.clone(), None, Some(10)).expect("sell rule");
        set_auto_trade_rule(&mut state, &db, lux.clone(), Some(5), None).expect("buy rule");

        let (_, evs) = advance_market_turn(&mut state, &db);
        assert_eq!(
            state.market.stock(&ore),
            10,
            "Auto-sell must trim ore stockpile down to sell_above threshold"
        );
        assert_eq!(
            state.market.stock(&lux),
            5,
            "Auto-buy must replenish luxury_goods up to buy_below threshold"
        );
        assert!(
            evs.iter()
                .any(|e| matches!(e, GameEvent::GoodTraded { good_id, is_buy: false, .. } if *good_id == ore)),
            "Auto-sell must emit GoodTraded event"
        );
        assert!(
            evs.iter()
                .any(|e| matches!(e, GameEvent::GoodTraded { good_id, is_buy: true, .. } if *good_id == lux)),
            "Auto-buy must emit GoodTraded event"
        );

        // Regel wieder entfernen (None, None)
        set_auto_trade_rule(&mut state, &db, ore.clone(), None, None).expect("clear rule");
        assert!(!state.market.auto_trade_rules.contains_key(&ore));
    }
}
