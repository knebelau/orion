use crate::{BuildingId, ColonyId, GameCommand, GameEngine};

#[test]
fn colony_overview_returns_planet_details_and_updates_after_building() {
    let mut engine = GameEngine::new(42).expect("Engine startet");
    let player_colonies = engine.player_colony_ids();
    assert_eq!(player_colonies.len(), 1);
    let home_id = player_colonies[0];

    let overview_before = engine
        .colony_overview(home_id)
        .expect("Heimatkolonie-Übersicht vorhanden");
    assert_eq!(overview_before.colony_id, home_id);
    assert_eq!(overview_before.yields.maintenance, 0);
    assert!(engine.colony_overview(ColonyId(9999)).is_none());

    // Automatisierte Fabrik bauen und fertigstellen -> Produktion +3, Unterhalt +1.
    engine
        .execute(GameCommand::QueueBuilding {
            colony_id: home_id,
            building_id: BuildingId("automated_factory".to_string()),
        })
        .expect("Fabrik einreihen");

    for _ in 0..15 {
        while let Some(ev) = engine.state().pending_events.first().cloned() {
            engine
                .execute(GameCommand::ResolveEvent {
                    active_id: ev.id,
                    choice_index: 0,
                })
                .expect("Event lösen");
        }
        engine.execute(GameCommand::EndTurn).expect("Runde");
        if engine
            .state()
            .colonies
            .iter()
            .find(|c| c.id == home_id)
            .is_some_and(|c| c.buildings.contains(&BuildingId("automated_factory".to_string())))
        {
            break;
        }
    }

    let overview_after = engine
        .colony_overview(home_id)
        .expect("Übersicht nach Bau vorhanden");
    assert!(
        overview_after.yields.maintenance >= 1,
        "Unterhalt der fertigen Fabrik muss reflektiert sein"
    );
    assert!(
        overview_after.yields.production >= overview_before.yields.production + 3,
        "Produktionsbonus der Fabrik muss in ColonyOverview enthalten sein"
    );
}

#[test]
fn tax_rate_increases_credits_and_lowers_morale() {
    let mut engine = GameEngine::new(42).expect("Engine");
    let home_id = engine.player_colony_ids()[0];
    let base_yields = engine.colony_yields(home_id).expect("Yields");
    assert_eq!(base_yields.morale_pct, 100);

    assert!(engine.execute(GameCommand::SetTaxRate { rate: 60 }).is_err());
    engine
        .execute(GameCommand::SetTaxRate { rate: 30 })
        .expect("30% Steuer gültig");

    let taxed_yields = engine.colony_yields(home_id).expect("Yields");
    assert_eq!(taxed_yields.morale_pct, 70);
    assert!(taxed_yields.credits > base_yields.credits);
    assert!(taxed_yields.research < base_yields.research);
}

#[test]
fn high_industrial_output_creates_pollution_and_buyout_completes_building() {
    let mut engine = GameEngine::new(42).expect("Engine");
    let home_id = engine.player_colony_ids()[0];

    // Alle 6 Bürger auf Arbeiter -> hohe Rohproduktion -> Umweltverschmutzung.
    engine
        .execute(GameCommand::SetColonyFocus {
            colony_id: home_id,
            farmers: 0,
            workers: 6,
            scientists: 0,
        })
        .expect("Fokus");
    let yields = engine.colony_yields(home_id).expect("Yields");
    assert!(
        yields.pollution > 0,
        "Hohe Industrieproduktion muss Umweltverschmutzung erzeugen"
    );

    // Hydroponik-Farm (25 P -> 75 Cr Buyout) sofort kaufen (Start-Credits = 100).
    engine
        .execute(GameCommand::QueueBuilding {
            colony_id: home_id,
            building_id: BuildingId("hydroponic_farm".to_string()),
        })
        .expect("Queue");
    let cost = engine
        .buyout_cost_for_colony(home_id)
        .expect("Buyout-Kosten");
    assert_eq!(cost, 75);

    engine
        .execute(GameCommand::BuyoutBuildItem { colony_id: home_id })
        .expect("Buyout erfolgreich");
    assert_eq!(engine.state().empire.credits, 25);
    let home = engine
        .state()
        .colonies
        .iter()
        .find(|c| c.id == home_id)
        .expect("Heimatkolonie");
    assert!(home
        .buildings
        .contains(&BuildingId("hydroponic_farm".to_string())));
}

#[test]
fn endless_projects_and_freighter_transfer_work() {
    use crate::EndlessProject;

    let mut engine = GameEngine::new(42).expect("Engine");
    let home_id = engine.player_colony_ids()[0];

    let idle_yields = engine.colony_yields(home_id).expect("Idle");
    engine
        .execute(GameCommand::QueueEndlessProject {
            colony_id: home_id,
            project: EndlessProject::TradeGoods,
        })
        .expect("Trade Goods");
    let trade_yields = engine.colony_yields(home_id).expect("Trade");
    assert!(trade_yields.credits > idle_yields.credits);
    assert!(engine.buyout_cost_for_colony(home_id).is_none());

    engine
        .execute(GameCommand::QueueEndlessProject {
            colony_id: home_id,
            project: EndlessProject::Housing,
        })
        .expect("Housing");
    let housing_yields = engine.colony_yields(home_id).expect("Housing");
    assert!(housing_yields.housing_growth_bonus > 0);

    // Frachter-Bau + Buyout erhöht Frachter-Pool um +5.
    engine
        .execute(GameCommand::CancelBuildItem {
            colony_id: home_id,
            queue_index: 0,
        })
        .expect("Cancel Housing");
    let before_freighters = engine.state().empire.freighters;
    engine
        .execute(GameCommand::QueueFreighter { colony_id: home_id })
        .expect("Queue Freighter");
    engine
        .execute(GameCommand::BuyoutBuildItem { colony_id: home_id })
        .expect("Buyout Freighter");
    assert_eq!(engine.state().empire.freighters, before_freighters + 5);
}

#[test]
fn demolish_building_removes_structure_and_refunds_credits() {
    use crate::GameEvent;

    let mut engine = GameEngine::new(42).expect("Engine");
    let colony_id = engine.player_colony_ids()[0];
    let farm_id = BuildingId("hydroponic_farm".to_string());

    assert!(engine
        .execute(GameCommand::DemolishBuilding {
            colony_id,
            building_id: farm_id.clone(),
        })
        .is_err());

    engine
        .execute(GameCommand::QueueBuilding {
            colony_id,
            building_id: farm_id.clone(),
        })
        .expect("Queue");
    engine
        .execute(GameCommand::BuyoutBuildItem { colony_id })
        .expect("Buyout");
    assert!(engine.state().colonies[0].buildings.contains(&farm_id));

    let credits_before = engine.state().empire.credits;
    let evs = engine
        .execute(GameCommand::DemolishBuilding {
            colony_id,
            building_id: farm_id.clone(),
        })
        .expect("Demolish");
    assert!(!engine.state().colonies[0].buildings.contains(&farm_id));
    assert!(engine.state().empire.credits > credits_before);
    assert!(evs.iter().any(|e| matches!(
        e,
        GameEvent::BuildingDemolished {
            credits_refunded,
            ..
        } if *credits_refunded > 0
    )));
}

#[test]
fn auto_build_governor_queues_priority_buildings_automatically() {
    use super::{BuildTarget, ColonyAutoBuild};
    let mut engine = GameEngine::new(42).expect("Engine");
    let colony_id = engine.state().colonies[0].id;
    assert!(engine.state().colonies[0].build_queue.is_empty());

    engine
        .execute(GameCommand::SetColonyAutoBuild {
            colony_id,
            mode: ColonyAutoBuild::Research,
        })
        .expect("Set auto build");

    assert_eq!(
        engine.state().colonies[0].auto_build,
        ColonyAutoBuild::Research
    );
    assert_eq!(
        engine.state().colonies[0].build_queue[0].target,
        BuildTarget::Building(BuildingId("research_lab".to_string()))
    );
}

#[test]
fn rally_point_dispatches_new_ship_and_merges_with_orbiting_fleet() {
    let mut engine = GameEngine::new(42).expect("Engine");
    let colony_id = engine.state().colonies[0].id;
    let home_sys = engine.state().colonies[0].system_id;
    let rally_sys = engine
        .state()
        .galaxy
        .systems
        .iter()
        .find(|s| s.id != home_sys && engine.is_system_in_player_fuel_range(s.id))
        .expect("Zielsystem in Reichweite")
        .id;

    // Bestehende eigene Flotte ins Sammelpunkt-System bewegen.
    let scout_fleet_id = engine.state().fleets[0].id;
    engine
        .execute(GameCommand::MoveFleet {
            fleet_id: scout_fleet_id,
            target_system: rally_sys,
        })
        .expect("Scout losgeschickt");

    // Sammelpunkt auf der Heimatkolonie setzen & ein Schiff in die Bauqueue legen.
    engine
        .execute(GameCommand::SetRallyPoint {
            colony_id,
            target_system: Some(rally_sys),
        })
        .expect("Rally point gesetzt");
    assert_eq!(engine.state().colonies[0].rally_point, Some(rally_sys));

    let design_id = engine.state().ship_designs[0].id;
    engine
        .execute(GameCommand::QueueShip {
            colony_id,
            design_id,
        })
        .expect("Schiff gequeued");

    // Genug Runden simulieren, bis das Schiff gebaut, angekommen und mit der Scout-Flotte vereint ist.
    for _ in 0..35 {
        if let Some(ev) = engine.state().pending_events.first().cloned() {
            let _ = engine.execute(GameCommand::ResolveEvent {
                active_id: ev.id,
                choice_index: 0,
            });
        }
        if engine.state().active_council.is_some() {
            let _ = engine.execute(GameCommand::VoteCouncil { candidate: None });
        }
        let _ = engine.execute(GameCommand::EndTurn);
        if let Some(f) = engine.state().fleet(scout_fleet_id) {
            if f.orbiting_system() == Some(rally_sys) && f.ships.len() >= 2 {
                break;
            }
        }
    }

    let merged = engine
        .state()
        .fleet(scout_fleet_id)
        .expect("Ziel-Flotte muss existieren");
    assert_eq!(merged.orbiting_system(), Some(rally_sys));
    assert!(
        merged.ships.len() >= 2,
        "Neu gebautes Schiff hätte sich am Sammelpunkt mit der Flotte vereinen müssen (aktuell: {})",
        merged.ships.len()
    );
}

#[test]
fn terraforming_upgrades_planet_biome_and_increases_max_population() {
    use super::{next_terraform_biome, TERRAFORM_TECH_ID};
    use crate::{Biome, GameEvent, TechId};

    let mut engine = GameEngine::new(42).expect("Engine");
    let colony_id = engine.state().colonies[0].id;

    // Ohne Tech abgelehnt
    assert!(engine
        .execute(GameCommand::QueueTerraform { colony_id })
        .is_err());

    // Schneller direkter Unit-Check der Biom-Kette
    assert_eq!(next_terraform_biome(Biome::Barren), Some(Biome::Desert));
    assert_eq!(next_terraform_biome(Biome::Terran), Some(Biome::Gaia));
    assert_eq!(next_terraform_biome(Biome::Gaia), None);

    // Terraforming-Tech via Save/Load-State freischalten und Buyout testen
    let mut state = engine.state().clone();
    state
        .empire
        .research
        .unlocked_techs
        .insert(TechId(TERRAFORM_TECH_ID.to_string()));
    state.empire.credits = 1500;
    let serialized = ron::to_string(&state).expect("Serialize");
    engine
        .execute(GameCommand::LoadGame {
            serialized_state: serialized,
        })
        .expect("Load");

    let planet_id = engine.state().colonies[0].planet_id;
    let old_biome = engine
        .state()
        .galaxy
        .planet(planet_id)
        .expect("Planet")
        .biome;
    let expected_biome = next_terraform_biome(old_biome).expect("Nicht Gaia");
    let old_max_pop = engine.state().colonies[0].max_population;

    engine
        .execute(GameCommand::QueueTerraform { colony_id })
        .expect("Queue Terraform");
    let evs = engine
        .execute(GameCommand::BuyoutBuildItem { colony_id })
        .expect("Buyout Terraform");

    let new_biome = engine
        .state()
        .galaxy
        .planet(planet_id)
        .expect("Planet")
        .biome;
    assert_eq!(new_biome, expected_biome);
    assert_eq!(engine.state().colonies[0].max_population, old_max_pop + 2);
    assert!(evs.iter().any(|e| matches!(
        e,
        GameEvent::PlanetTerraformed { new_biome, .. } if *new_biome == expected_biome
    )));
}

#[test]
fn planetary_specials_boost_colony_yields_and_generate_deterministically() {
    use super::*;
    let db = GameDatabase::load_embedded().expect("db");
    let base_planet = Planet {
        id: PlanetId(900),
        orbit_index: 2,
        name: "Test II".to_string(),
        size: PlanetSize::Medium,
        biome: Biome::Terran,
        minerals: MineralRichness::Abundant,
        special: None,
        deposit: None,
        cracked: false,
    };
    let colony = Colony::new_home(ColonyId(99), SystemId(0), &base_planet, EmpireId(0));
    let base_y = colony.yields(&base_planet, &db);

    let mut p_art = base_planet.clone();
    p_art.special = Some(PlanetSpecial::AncientArtifacts);
    assert_eq!(colony.yields(&p_art, &db).research, base_y.research + 2);

    let mut p_core = base_planet.clone();
    p_core.special = Some(PlanetSpecial::PreciousCore);
    assert_eq!(colony.yields(&p_core, &db).credits, base_y.credits + 3);

    let mut p_bio = base_planet.clone();
    p_bio.special = Some(PlanetSpecial::LushBiosphere);
    assert_eq!(colony.yields(&p_bio, &db).food_produced, base_y.food_produced + 2);

    let mut p_grav = base_planet.clone();
    p_grav.special = Some(PlanetSpecial::GravityAnomaly);
    assert_eq!(colony.yields(&p_grav, &db).production, base_y.production + 2);

    let mut p_deb = base_planet.clone();
    p_deb.special = Some(PlanetSpecial::OrbitalDebris);
    let deb_y = colony.yields(&p_deb, &db);
    assert_eq!(deb_y.production, base_y.production + 1);
    assert_eq!(deb_y.research, base_y.research + 1);

    // Deterministische Verteilung in der Galaxie & Orion Prime Garantie
    let g1 = crate::Galaxy::generate(42, 24);
    let g2 = crate::Galaxy::generate(42, 24);
    assert_eq!(g1, g2);
    let specials_count = g1
        .systems
        .iter()
        .flat_map(|s| &s.planets)
        .filter(|p| p.special.is_some())
        .count();
    assert!(specials_count >= 2, "Galaxy should contain planetary specials");

    let orion_sys = g1.systems.iter().find(|s| s.is_orion).expect("Orion system");
    assert_eq!(
        orion_sys.planets[0].special,
        Some(PlanetSpecial::AncientArtifacts)
    );
}

#[test]
fn custom_renaming_and_emblem_update_persist_and_validate() {
    use super::{EmblemIcon, EmpireEmblem};

    let mut engine = GameEngine::new(42).expect("engine");
    let sys_id = engine.state().colonies[0].system_id;
    let planet_id = engine.state().colonies[0].planet_id;
    let fleet_id = engine.state().fleets[0].id;
    let ship_id = engine.state().fleets[0].ships[0].id;

    // Leerer Name wird abgelehnt
    assert!(engine
        .execute(GameCommand::RenameSystem {
            system_id: sys_id,
            new_name: "   ".to_string(),
        })
        .is_err());

    engine
        .execute(GameCommand::RenameSystem {
            system_id: sys_id,
            new_name: "Nova Sol".to_string(),
        })
        .expect("rename system");
    engine
        .execute(GameCommand::RenamePlanet {
            planet_id,
            new_name: "Terra Prime".to_string(),
        })
        .expect("rename planet");
    engine
        .execute(GameCommand::RenameFleet {
            fleet_id,
            new_name: "1st Vanguard".to_string(),
        })
        .expect("rename fleet");
    engine
        .execute(GameCommand::RenameShip {
            fleet_id,
            ship_id,
            new_name: "ISS Horizon".to_string(),
        })
        .expect("rename ship");
    let emblem = EmpireEmblem {
        icon: EmblemIcon::Crown,
        primary_rgb: [240, 90, 90],
        secondary_rgb: [255, 220, 95],
    };
    engine
        .execute(GameCommand::SetEmpireEmblem { emblem })
        .expect("set emblem");

    assert_eq!(engine.state().galaxy.system(sys_id).expect("sys").name, "Nova Sol");
    assert_eq!(engine.state().galaxy.planet(planet_id).expect("p").name, "Terra Prime");
    assert_eq!(engine.state().fleet(fleet_id).expect("f").name, "1st Vanguard");
    assert_eq!(engine.state().fleet(fleet_id).expect("f").ships[0].name, "ISS Horizon");
    assert_eq!(engine.state().empire.emblem, emblem);
}

#[test]
fn m114_energy_deficit_halves_hightech_bonuses_until_power_plant_built() {
    use super::*;
    let db = GameDatabase::load_embedded().expect("embedded db");
    let planet = Planet {
        id: PlanetId(1),
        name: "Testia".to_string(),
        orbit_index: 1,
        biome: Biome::Terran,
        size: PlanetSize::Medium,
        minerals: MineralRichness::Abundant,
        special: None,
        deposit: None,
        cracked: false,
    };
    let mut colony = Colony::new_home(ColonyId(1), SystemId(0), &planet, EmpireId(0));
    colony.farmers = 3;
    colony.workers = 2;
    colony.scientists = 1;
    // Zwei High-Tech-Forschungsgebäude mit zusammen 7 Energiebedarf > BASE_COLONY_ENERGY (6)
    colony.buildings.push(BuildingId("quantum_datacenter".to_string())); // +9 Res, 3 Energy
    colony.buildings.push(BuildingId("positronic_think_tank".to_string())); // +12 Res, 4 Energy

    let deficit_yields = colony.yields(&planet, &db);
    assert!(deficit_yields.energy_deficit);
    assert_eq!(deficit_yields.energy_produced, BASE_COLONY_ENERGY);
    assert_eq!(deficit_yields.energy_consumed, 7);
    assert_eq!(deficit_yields.energy_net, -1);

    // Fusionsreaktor (+12 Energie) behebt das Energiedefizit und stellt 100 % Forschungsbonus her
    colony.buildings.push(BuildingId("fusion_reactor".to_string()));
    let powered_yields = colony.yields(&planet, &db);
    assert!(!powered_yields.energy_deficit);
    assert!(powered_yields.energy_net > 0);
    assert!(
        powered_yields.research > deficit_yields.research + 8,
        "Behebung des Energiedefizits muss High-Tech-Forschung deutlich steigern: {} vs {}",
        powered_yields.research,
        deficit_yields.research
    );
}

#[test]
fn m114_pollution_excess_penalizes_food_and_morale_and_cleaners_mitigate() {
    use super::*;
    let db = GameDatabase::load_embedded().expect("embedded db");
    let planet = Planet {
        id: PlanetId(1),
        name: "Smog Prime".to_string(),
        orbit_index: 1,
        biome: Biome::Terran,
        size: PlanetSize::Tiny, // pollution_limit = 8
        minerals: MineralRichness::Rich,
        special: None,
        deposit: None,
        cracked: false,
    };
    let mut colony = Colony::new_home(ColonyId(1), SystemId(0), &planet, EmpireId(0));
    colony.farmers = 2;
    colony.workers = 4;
    colony.scientists = 0;
    // Schwere Industrie + genug Energie, um Umweltlimit (8) klar zu überschreiten
    colony.buildings.push(BuildingId("fusion_reactor".to_string()));
    colony.buildings.push(BuildingId("gravity_forge".to_string())); // +4 Pollution
    colony.buildings.push(BuildingId("automated_foundry".to_string())); // +3 Pollution
    colony.buildings.push(BuildingId("robotic_manufacturing".to_string())); // +3 Pollution

    let polluted = colony.yields(&planet, &db);
    assert_eq!(polluted.pollution_limit, 8);
    assert!(polluted.pollution_excess > 0, "erwarteter Umwelt-Überschuss");
    assert!(polluted.morale_pct < 100, "Umwelt-Überschuss muss Moral senken");

    // Atmosphären-Reiniger (-10 Pollution, +5 % Moral) + Öko-Filter (-4 Pollution)
    colony.buildings.push(BuildingId("atmosphere_purifier".to_string()));
    colony.buildings.push(BuildingId("eco_filter".to_string()));
    let cleaned = colony.yields(&planet, &db);
    assert!(cleaned.pollution < polluted.pollution);
    assert!(cleaned.food_produced >= polluted.food_produced);
    assert!(cleaned.morale_pct > polluted.morale_pct);
}

#[test]
fn m114_unique_per_empire_and_unique_per_galaxy_wonders_are_enforced() {
    use super::*;
    let mut engine = GameEngine::new(77).expect("new game");
    let all_tech_ids: Vec<_> = engine.db().techs.iter().map(|t| t.id.clone()).collect();
    let mut st = engine.state().clone();
    for tid in &all_tech_ids {
        st.empire.research.unlocked_techs.insert(tid.clone());
        if let Some(ai) = st.ai_empires.first_mut() {
            ai.research.unlocked_techs.insert(tid.clone());
        }
    }

    // Zweite eigene Kolonie erzeugen
    let home_id = st.colonies[0].id;
    let home_sys = st.colonies[0].system_id;
    let second_planet = Planet {
        id: PlanetId(9999),
        name: "Nova".to_string(),
        orbit_index: 2,
        biome: Biome::Terran,
        size: PlanetSize::Medium,
        minerals: MineralRichness::Abundant,
        special: None,
        deposit: None,
        cracked: false,
    };
    let second_col_id = ColonyId(9999);
    st.colonies
        .push(Colony::new_home(second_col_id, home_sys, &second_planet, EmpireId(0)));
    let serialized_state = st.to_json().expect("serialize state");
    engine
        .execute(GameCommand::LoadGame { serialized_state })
        .expect("load state");

    // 1. Reichs-Wunder auf Kolonie 1 einreihen klappt
    let bank_id = BuildingId("galactic_central_bank".to_string());
    engine
        .execute(GameCommand::QueueBuilding {
            colony_id: home_id,
            building_id: bank_id.clone(),
        })
        .expect("Erstes Reichs-Wunder muss baubar sein");

    // 2. Dasselbe Reichs-Wunder auf Kolonie 2 desselben Imperiums wird blockiert
    assert!(
        engine
            .execute(GameCommand::QueueBuilding {
                colony_id: second_col_id,
                building_id: bank_id.clone(),
            })
            .is_err(),
        "Reichs-Wunder darf nicht zweimal im selben Imperium eingereiht werden"
    );
    assert!(
        !engine
            .available_buildings_for_colony(second_col_id)
            .iter()
            .any(|b| b.id == bank_id),
        "Reichs-Wunder darf auf zweiter Kolonie nicht mehr als verfügbar erscheinen"
    );

    // 3. Galaktisches Wunder wird in der gesamten Galaxie nur einmal erlaubt
    let mono_id = BuildingId("galactic_monolith".to_string());
    engine
        .execute(GameCommand::QueueBuilding {
            colony_id: home_id,
            building_id: mono_id.clone(),
        })
        .expect("Galaktisches Wunder muss erstmals baubar sein");
    if let Some(ai_col_id) = engine
        .state()
        .colonies
        .iter()
        .find(|c| c.owner != EmpireId(0))
        .map(|c| c.id)
    {
        assert!(
            !engine
                .available_buildings_for_colony(ai_col_id)
                .iter()
                .any(|b| b.id == mono_id),
            "Galaktisches Wunder darf für kein anderes Imperium mehr verfügbar sein"
        );
    }
}

#[test]
fn m121_mixed_build_queue_reorder_batch_ships_and_cancel_work() {
    use super::*;
    let mut engine = GameEngine::new(121).expect("engine");
    let home_id = engine.player_colony_ids()[0];
    let ship_design_id = engine.state().ship_designs[0].id;

    // Gemischte Bauschleife: Gebäude + 3 Schiffe (Batch) + zweites Gebäude
    engine
        .execute(GameCommand::QueueBuilding {
            colony_id: home_id,
            building_id: BuildingId("hydroponic_farm".to_string()),
        })
        .expect("farm");
    engine
        .execute(GameCommand::QueueShipBatch {
            colony_id: home_id,
            design_id: ship_design_id,
            count: 3,
        })
        .expect("ship batch");
    engine
        .execute(GameCommand::QueueBuilding {
            colony_id: home_id,
            building_id: BuildingId("research_lab".to_string()),
        })
        .expect("lab");

    let q_len = engine.state().colonies[0].build_queue.len();
    assert_eq!(q_len, 5);

    // Letzten Eintrag (research_lab) auf Position 0 verschieben
    engine
        .execute(GameCommand::ReorderBuildQueue {
            colony_id: home_id,
            from: 4,
            to: 0,
        })
        .expect("reorder to front");
    assert!(matches!(
        &engine.state().colonies[0].build_queue[0].target,
        BuildTarget::Building(id) if id.as_str() == "research_lab"
    ));

    // Ungültiger Index wird sauber abgelehnt
    assert!(engine
        .execute(GameCommand::ReorderBuildQueue {
            colony_id: home_id,
            from: 0,
            to: 99,
        })
        .is_err());

    // Abbruch ohne Verlust anderer Einträge
    engine
        .execute(GameCommand::CancelBuildItem {
            colony_id: home_id,
            queue_index: 0,
        })
        .expect("cancel");
    assert_eq!(engine.state().colonies[0].build_queue.len(), 4);
}

#[test]
fn m128_empire_ledger_snapshot_aggregates_rows_totals_and_turns_left() {
    let mut engine = GameEngine::new(42).expect("engine");
    let home_id = engine.player_colony_ids()[0];

    // Anfangszustand: 1 Kolonie, Bauschleife leer -> idle_colonies == 1
    let snap_idle = engine.empire_ledger();
    assert_eq!(snap_idle.rows.len(), 1);
    assert_eq!(snap_idle.totals.colony_count, 1);
    assert_eq!(snap_idle.totals.idle_colonies, 1);
    assert!(snap_idle.rows[0].is_build_idle());
    assert_eq!(snap_idle.rows[0].current_build_turns_left, None);
    assert_eq!(snap_idle.totals.total_population, snap_idle.rows[0].population);
    assert_eq!(snap_idle.totals.total_credits, snap_idle.rows[0].credits);
    assert_eq!(snap_idle.totals.total_research, snap_idle.rows[0].research);
    assert_eq!(snap_idle.totals.avg_morale_pct, snap_idle.rows[0].morale_pct);

    // Gebäude einreihen -> nicht mehr idle, Restrunden > 0
    engine
        .execute(GameCommand::QueueBuilding {
            colony_id: home_id,
            building_id: BuildingId("research_lab".to_string()),
        })
        .expect("queue lab");

    let snap_busy = engine.empire_ledger();
    assert_eq!(snap_busy.totals.idle_colonies, 0);
    assert!(!snap_busy.rows[0].is_build_idle());
    assert!(snap_busy.rows[0].current_build_turns_left.unwrap_or(0) >= 1);
    assert_eq!(snap_busy.rows[0].build_queue_len, 1);
}

#[test]
fn m128_set_colony_governor_focus_updates_batch_and_validates_atomically() {
    use super::ColonyAutoBuild;
    let mut engine = GameEngine::new(42).expect("engine");
    let home_id = engine.player_colony_ids()[0];

    // Leere Liste wird abgelehnt
    assert!(engine
        .execute(GameCommand::SetColonyGovernorFocus {
            colony_ids: vec![],
            mode: ColonyAutoBuild::Research,
        })
        .is_err());

    // Ungültige Kolonie-ID bricht atomar ab, ohne gültige Kolonien zu verändern
    assert!(engine
        .execute(GameCommand::SetColonyGovernorFocus {
            colony_ids: vec![home_id, ColonyId(9999)],
            mode: ColonyAutoBuild::Industry,
        })
        .is_err());
    assert_eq!(
        engine.empire_ledger().rows[0].governor_focus,
        ColonyAutoBuild::Manual
    );

    // Gültiger Aufruf setzt Fokus und reiht bei leerer Bauschleife automatisch ein Gebäude ein
    let events = engine
        .execute(GameCommand::SetColonyGovernorFocus {
            colony_ids: vec![home_id],
            mode: ColonyAutoBuild::Research,
        })
        .expect("set governor focus");
    assert!(!events.is_empty());
    let snap = engine.empire_ledger();
    assert_eq!(snap.rows[0].governor_focus, ColonyAutoBuild::Research);
    assert!(!snap.rows[0].is_build_idle());
}
