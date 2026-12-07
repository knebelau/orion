use std::collections::BTreeMap;

use rand::{rngs::StdRng, Rng, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::{
    command::{GameError, GameEvent},
    data::{BuildingId, GameDatabase},
    galaxy::{Biome, MineralRichness, SystemId},
    state::GameState,
};

/// Maximales Lagerlimit pro Gut im Reichslager.
pub const MAX_GOOD_STORAGE: u32 = 200;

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

/// Lager- und Markt-Zustand des Spieler-Imperiums.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketState {
    pub stockpile: BTreeMap<GoodId, u32>,
    /// Prozentualer Preis-Modifikator (100 = Basispreis, Bereich 50..=200).
    pub price_pct: BTreeMap<GoodId, i32>,
    pub wandering_trader: Option<WanderingTrader>,
}

impl MarketState {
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

/// Führt am Rundenende Rohstoff-Förderung, Produktionsketten (Input → Output) und Wanderhändler-Logik aus.
pub fn advance_market_turn(state: &mut GameState, db: &GameDatabase) -> Vec<GameEvent> {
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

    events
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
}
