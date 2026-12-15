use crate::{GalaxySize, GameCommand, GameConfig, GameEngine, TechId};

#[test]
fn merge_split_and_scrap_fleets_in_orbit() {
    let mut engine = GameEngine::new(42).expect("Engine");
    let player_id = engine.state().empire.id;
    let player_fleets: Vec<_> = engine
        .state()
        .fleets
        .iter()
        .filter(|f| f.owner == player_id)
        .map(|f| f.id)
        .collect();
    assert_eq!(player_fleets.len(), 2);
    let f1 = player_fleets[0];
    let f2 = player_fleets[1];

    // 1-Schiff-Flotte darf nicht geteilt werden.
    let ship_in_f1 = engine.state().fleet(f1).expect("f1").ships[0].id;
    assert!(engine
        .execute(GameCommand::SplitFleet {
            fleet_id: f1,
            ship_id: ship_in_f1,
        })
        .is_err());

    // Beide Startflotten im Heimatsystem zusammenlegen.
    engine
        .execute(GameCommand::MergeFleets {
            source_fleet: f2,
            target_fleet: f1,
        })
        .expect("Merge im selben Orbit");
    assert!(engine.state().fleet(f2).is_none());
    assert_eq!(engine.state().fleet(f1).expect("f1").ships.len(), 2);

    // Ein Schiff wieder abspalten.
    let second_ship = engine.state().fleet(f1).expect("f1").ships[1].id;
    engine
        .execute(GameCommand::SplitFleet {
            fleet_id: f1,
            ship_id: second_ship,
        })
        .expect("Split");
    assert_eq!(engine.state().fleet(f1).expect("f1").ships.len(), 1);

    // Schiff verschrotten liefert Credits und entfernt die leere Flotte.
    let credits_before = engine.state().empire.credits;
    engine
        .execute(GameCommand::ScrapShip {
            fleet_id: f1,
            ship_id: ship_in_f1,
        })
        .expect("Scrap");
    assert!(engine.state().fleet(f1).is_none());
    assert!(engine.state().empire.credits > credits_before);
}

#[test]
fn fuel_range_blocks_distant_systems_until_nuclear_drive_is_researched() {
    let cfg = GameConfig {
        galaxy_size: GalaxySize::Huge,
        ai_count: 1,
        seed: Some(42),
        ..GameConfig::default()
    };
    let mut engine = GameEngine::from_config(&cfg).expect("Engine");
    let player_id = engine.state().empire.id;
    let scout_id = engine
        .state()
        .fleets
        .iter()
        .find(|f| f.owner == player_id)
        .expect("Scout")
        .id;

    let out_of_range_sys = engine
        .state()
        .galaxy
        .systems
        .iter()
        .find(|s| !engine.is_system_in_player_fuel_range(s.id))
        .map(|s| s.id)
        .expect("Riesige Galaxie muss Systeme außerhalb Basis-Reichweite haben");

    assert!(
        engine
            .execute(GameCommand::MoveFleet {
                fleet_id: scout_id,
                target_system: out_of_range_sys,
            })
            .is_err(),
        "Flug außerhalb der Treibstoff-Reichweite muss abgelehnt werden"
    );

    let base_range = engine.player_fuel_range();
    // Nuclear Drive erforschen -> Reichweite steigt deutlich.
    engine
        .execute(GameCommand::SelectResearch {
            tech_id: TechId("nuclear_drive".to_string()),
        })
        .expect("Research");
    for _ in 0..35 {
        while let Some(ev) = engine.state().pending_events.first().cloned() {
            engine
                .execute(GameCommand::ResolveEvent {
                    active_id: ev.id,
                    choice_index: 0,
                })
                .expect("Event");
        }
        engine.execute(GameCommand::EndTurn).expect("Turn");
        if engine.player_fuel_range() > base_range {
            break;
        }
    }
    assert!(engine.player_fuel_range() > base_range);
}

#[test]
fn miniaturization_shrinks_older_modules_and_weapon_mods_scale_stats() {
    use super::{apply_weapon_mod_to_preview, miniaturization_discount_pct, preview_ship_design, WeaponMod};
    use crate::{GameDatabase, HullId, ResearchState, TechId, WeaponId};

    let db = GameDatabase::load_embedded().expect("db");
    let mut research = ResearchState::default();
    let hull = HullId("scout_hull".to_string());
    let weapons = vec![
        WeaponId("laser_cannon".to_string()),
        WeaponId("laser_cannon".to_string()),
    ];

    let base_prev =
        preview_ship_design("Test", &hull, &weapons, &[], &research, &db).expect("base");
    assert_eq!(miniaturization_discount_pct(&research, &db, None), 0);

    // Tier-4-Waffentech freischalten -> Basis-Waffen schrumpfen deutlich (-60 % gedeckelt)
    research.unlock_external(TechId("tachyon_beams".to_string()));
    let mini_disc = miniaturization_discount_pct(&research, &db, None);
    assert_eq!(mini_disc, 60);
    let mini_prev =
        preview_ship_design("Test", &hull, &weapons, &[], &research, &db).expect("mini");
    assert!(
        mini_prev.space_used < base_prev.space_used
            && mini_prev.power_used < base_prev.power_used,
        "Higher tech tiers must miniaturize older weapon space & power"
    );

    let mut heavy = mini_prev.clone();
    apply_weapon_mod_to_preview(&mut heavy, WeaponMod::Heavy);
    assert!(heavy.attack > mini_prev.attack);
    assert!(heavy.cost > mini_prev.cost);
}

#[test]
fn exotic_special_modules_and_orbital_disruptor_equip_on_capital_ships() {
    use super::{preview_ship_design, validate_ship_design};
    use crate::{GameDatabase, HullId, ResearchState, ShipSystemId, TechId, WeaponId};

    let db = GameDatabase::load_embedded().expect("db");
    let mut research = ResearchState::default();
    let doom_hull = HullId("doom_star_hull".to_string());
    let weapons = vec![WeaponId("orbital_disruptor".to_string())];

    // Ohne Technologien muss das Design abgelehnt werden.
    assert!(validate_ship_design(
        "Omega-Todesstern",
        &doom_hull,
        &weapons,
        &[ShipSystemId("phase_cloak".to_string())],
        &research,
        &db,
    )
    .is_err());

    for tid in [
        "zero_point_cells",
        "omega_weapons",
        "stealth_fields",
        "quantum_drives",
        "temporal_shields",
        "megastructure_engineering",
    ] {
        research.unlock_external(TechId(tid.to_string()));
    }

    // Jedes exotische Spezialmodul + Orbital-Disruptor muss sich sauber ausrüsten lassen.
    for (mod_id, min_evasion, min_init, min_hit, min_shields) in [
        ("phase_cloak", 35, 30, 15, 0),
        ("subspace_teleporter", 20, 25, 0, 0),
        ("time_dilation_field", 18, 35, 0, 24),
        ("tractor_beam", 0, 10, 30, 0),
    ] {
        let systems = vec![ShipSystemId(mod_id.to_string())];
        validate_ship_design(
            "Omega-Todesstern",
            &doom_hull,
            &weapons,
            &systems,
            &research,
            &db,
        )
        .expect("Exotic Doom Star design must validate");
        let design = preview_ship_design(
            "Omega-Todesstern",
            &doom_hull,
            &weapons,
            &systems,
            &research,
            &db,
        )
        .expect("Exotic Doom Star preview");
        assert!(design.attack >= 85);
        assert!(design.evasion >= min_evasion);
        assert!(design.initiative >= min_init);
        assert!(design.hit_chance_bonus >= min_hit);
        assert!(design.shields >= min_shields);
    }

    // Großkampfschiffe mit mehreren Spezial-Slots dürfen mehrere verschiedene Spezialmodule tragen
    let multi_specials = vec![
        ShipSystemId("phase_cloak".to_string()),
        ShipSystemId("subspace_teleporter".to_string()),
        ShipSystemId("time_dilation_field".to_string()),
    ];
    validate_ship_design(
        "Multi-Spezial-Todesstern",
        &doom_hull,
        &weapons,
        &multi_specials,
        &research,
        &db,
    )
    .expect("Doom Star with multiple distinct Special slots must validate");

    // Dasselbe Spezialmodul doppelt bleibt unzulässig
    let dup_specials = vec![
        ShipSystemId("phase_cloak".to_string()),
        ShipSystemId("phase_cloak".to_string()),
    ];
    assert!(validate_ship_design(
        "Doppel-Tarnung",
        &doom_hull,
        &weapons,
        &dup_specials,
        &research,
        &db,
    )
    .is_err());
}

#[test]
fn ship_veteran_xp_ranks_and_admiral_tactical_ability_work() {
    use super::{Ship, ShipId, ShipRank};
    let mut s = Ship::new_scout(ShipId(1));
    assert_eq!(s.rank(), ShipRank::Recruit);
    let base_hit = s.hit_chance_bonus;
    let base_init = s.initiative;

    s.award_combat_xp(60);
    assert_eq!(s.rank(), ShipRank::Veteran);
    assert_eq!(s.hit_chance_bonus, base_hit + 10);
    assert_eq!(s.initiative, base_init + 8);

    s.award_combat_xp(100);
    assert_eq!(s.rank(), ShipRank::Elite);
    assert_eq!(s.hit_chance_bonus, base_hit + 20);
    assert_eq!(s.initiative, base_init + 16);

    // M101: Neutrale Weltraum-Wächter
    let crystal = Ship::new_crystal_entity(ShipId(2));
    let leviathan = Ship::new_void_leviathan(ShipId(3));
    assert!(crystal.shields >= 30);
    assert!(leviathan.max_hp >= 160 && leviathan.attack >= 28);
}

#[test]
fn build_outpost_extends_player_fuel_range() {
    let mut engine = GameEngine::new(42).expect("engine");
    let mut st = engine.state().clone();
    // Finde ein fernes System außerhalb der Start-Treibstoffreichweite
    let far_sys = st
        .galaxy
        .systems
        .iter()
        .find(|s| {
            !st.is_system_in_fuel_range(st.empire.id, s.id)
                && !st.colonies.iter().any(|c| c.system_id == s.id)
        })
        .expect("far uncolonized system")
        .id;
    let fleet_id = st.fleets[0].id;
    st.fleets[0].status = crate::FleetStatus::Orbiting(far_sys);
    st.empire.credits = 200;
    let ron = ron::to_string(&st).expect("ser");
    engine
        .execute(GameCommand::LoadGame {
            serialized_state: ron,
        })
        .expect("load");

    assert!(!engine.is_system_in_player_fuel_range(far_sys));
    engine
        .execute(GameCommand::BuildOutpost {
            fleet_id,
            system_id: far_sys,
        })
        .expect("build outpost");
    assert!(engine.state().outposts.contains(&far_sys));
    assert!(engine.is_system_in_player_fuel_range(far_sys));
}

#[test]
fn m116_weapon_mods_boarding_hangar_aura_and_titan_limit_work() {
    use super::{
        apply_weapon_mod_to_preview, can_board_target, carrier_hangar_strike_bonus,
        fleet_command_aura_bonus_pct, max_titans_for_empire, preview_ship_design, Fleet,
        FleetId, FleetStatus, Ship, ShipDesign, ShipDesignId, ShipId, WeaponMod,
    };
    use crate::{EmpireId, GameDatabase, HullId, ShipSystemId, SystemId, WeaponId};

    let db = GameDatabase::load_embedded().expect("embedded db");
    assert!(db.weapons.len() >= 16, "M116: erwartete mind. 16 Waffen");
    assert!(db.hull(&HullId("corvette_hull".to_string())).is_some());

    // 1. Modifikator-Mathematik für PointDefense & ContinuousBeam
    let mut research = crate::tech::ResearchState::default();
    for t in &db.techs {
        research.unlocked_techs.insert(t.id.clone());
    }
    let base = preview_ship_design(
        "Test-Fregatte",
        &HullId("frigate_hull".to_string()),
        &[WeaponId("kinetic_railgun".to_string())],
        &[],
        &research,
        &db,
    )
    .expect("preview");
    let mut pd = base.clone();
    apply_weapon_mod_to_preview(&mut pd, WeaponMod::PointDefense);
    assert!(pd.hit_chance_bonus > base.hit_chance_bonus);
    assert!(pd.evasion > base.evasion);
    assert!(pd.cost < base.cost);

    let mut cont = base.clone();
    apply_weapon_mod_to_preview(&mut cont, WeaponMod::ContinuousBeam);
    assert!(cont.attack > base.attack);
    assert!(cont.cost > base.cost);

    // 2. Kaper-Bedingung (Enter-Kapseln + Ziel <= 25 % HP)
    let mut boarder = ShipDesign {
        id: ShipDesignId(100),
        name: "Enter-Kreuzer".to_string(),
        hull_id: HullId("cruiser_hull".to_string()),
        weapons: vec![WeaponId("boarding_pods".to_string())],
        systems: vec![
            ShipSystemId("carrier_hangar".to_string()),
            ShipSystemId("fleet_command_core".to_string()),
        ],
        cost: 150,
        max_hp: 60,
        attack: 30,
        shields: 10,
        armor: 4,
        hit_chance_bonus: 10,
        evasion: 10,
        initiative: 10,
        fuel_range_bonus: 0.0,
        speed: 115.0,
        can_colonize: false,
        troop_capacity: 0,
        space_used: 40,
        power_used: 24,
        weapon_mod: WeaponMod::Standard,
    };
    assert!(can_board_target(&boarder, 20, 100));
    assert!(!can_board_target(&boarder, 50, 100));
    assert!(!can_board_target(&boarder, 0, 100));

    // 3. Hangar-Staffeln & Flotten-Kommandokern Aura
    assert_eq!(carrier_hangar_strike_bonus(&boarder), 6);
    let fleet = Fleet {
        id: FleetId(1),
        name: "Flaggschiff".to_string(),
        owner: EmpireId(0),
        ships: vec![Ship::from_design(ShipId(1), &boarder)],
        status: FleetStatus::Orbiting(SystemId(0)),
    };
    assert_eq!(fleet_command_aura_bonus_pct(&fleet, &[boarder.clone()]), 15);
    boarder.systems.clear();
    assert_eq!(carrier_hangar_strike_bonus(&boarder), 0);
    assert_eq!(fleet_command_aura_bonus_pct(&fleet, &[boarder]), 0);

    // 4. Titan-Limit (1 pro 3 Kolonien, mind. 1)
    assert_eq!(max_titans_for_empire(1), 1);
    assert_eq!(max_titans_for_empire(5), 1);
    assert_eq!(max_titans_for_empire(6), 2);
    assert_eq!(max_titans_for_empire(9), 3);
}

#[test]
fn m119_scrap_ships_batch_and_split_merge_same_system_validation() {
    let mut engine = GameEngine::new(119).expect("engine");
    let player_id = engine.state().empire.id;
    let player_fleets: Vec<_> = engine
        .state()
        .fleets
        .iter()
        .filter(|f| f.owner == player_id)
        .map(|f| (f.id, f.ships[0].id))
        .collect();
    assert!(player_fleets.len() >= 2, "Startspiel hat mind. 2 Flotten im Heimatsystem");

    // 1. Merge im selben System klappt, anschließend Split wieder möglich
    let (f0, _s0) = player_fleets[0];
    let (f1, s1) = player_fleets[1];
    engine
        .execute(GameCommand::MergeFleets {
            source_fleet: f1,
            target_fleet: f0,
        })
        .expect("Merge im selben System");
    assert_eq!(engine.state().fleet(f0).expect("f0").ships.len(), 2);

    engine
        .execute(GameCommand::SplitFleet {
            fleet_id: f0,
            ship_id: s1,
        })
        .expect("Split nach Merge");
    assert_eq!(engine.state().fleet(f0).expect("f0").ships.len(), 1);

    // 2. Mehrfach-Verschrottung (ScrapShips) über zwei Flotten + serde-Roundtrip
    let to_scrap: Vec<_> = engine
        .state()
        .fleets
        .iter()
        .filter(|f| f.owner == player_id)
        .map(|f| (f.id, f.ships[0].id))
        .take(2)
        .collect();
    let credits_before = engine.state().empire.credits;
    let evs = engine
        .execute(GameCommand::ScrapShips { ships: to_scrap })
        .expect("Batch-Verschrottung");
    assert_eq!(evs.len(), 2);
    assert!(engine.state().empire.credits > credits_before);

    // Leere Liste wird abgelehnt
    assert!(engine
        .execute(GameCommand::ScrapShips { ships: Vec::new() })
        .is_err());

    // Serde-Konsistenz nach Flotten-Manipulation
    let json = engine.state().to_json().expect("json");
    engine
        .execute(GameCommand::LoadGame {
            serialized_state: json,
        })
        .expect("reload");
}
