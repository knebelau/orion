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
