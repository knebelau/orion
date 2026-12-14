use crate::{EmpireEdict, EmpireEthic, GameCommand, GameConfig, GameEngine};

#[test]
fn ethic_and_edicts_apply_effective_modifiers_and_upkeep() {
    let cfg = GameConfig {
        ethic: EmpireEthic::ResearchFocus,
        ..GameConfig::default()
    };
    let mut engine = GameEngine::from_config(&cfg).expect("engine");
    assert_eq!(engine.state().empire.ethic, EmpireEthic::ResearchFocus);
    assert!(engine.state().empire.effective_modifiers().research_per_scientist_bonus >= 2);

    let income_before = engine.state().empire_income(engine.db());
    engine
        .execute(GameCommand::ToggleEmpireEdict {
            edict: EmpireEdict::ResearchGrants,
        })
        .expect("enable edict");
    assert!(engine
        .state()
        .empire
        .active_edicts
        .contains(&EmpireEdict::ResearchGrants));

    let income_after = engine.state().empire_income(engine.db());
    assert_eq!(
        income_after.credits_per_turn,
        income_before.credits_per_turn - EmpireEdict::ResearchGrants.upkeep(),
        "Enabling ResearchGrants must deduct its per-turn upkeep from empire income"
    );
    assert!(
        income_after.research_per_turn > income_before.research_per_turn,
        "ResearchGrants must boost per-turn research"
    );

    // Toggle off -> zurück auf Ausgangswert
    engine
        .execute(GameCommand::ToggleEmpireEdict {
            edict: EmpireEdict::ResearchGrants,
        })
        .expect("disable edict");
    assert!(!engine
        .state()
        .empire
        .active_edicts
        .contains(&EmpireEdict::ResearchGrants));
    assert_eq!(
        engine.state().empire_income(engine.db()).credits_per_turn,
        income_before.credits_per_turn
    );
}

#[test]
fn traditions_and_ascension_perks_consume_influence_and_grant_bonuses() {
    use crate::{AscensionPerk, TraditionTree};
    let mut engine = GameEngine::new(42).expect("engine");
    assert_eq!(engine.state().empire.influence, 0);

    // Nach EndTurn erhält der Spieler Einfluss (+5 bei 1 Kolonie)
    engine.execute(GameCommand::EndTurn).expect("turn 1");
    assert!(engine.state().empire.influence >= 5);

    // Aufstiegspfad vor Abschluss eines Baumes muss fehlschlagen
    assert!(engine
        .execute(GameCommand::UnlockAscensionPerk {
            perk: AscensionPerk::CyberneticEvolution,
        })
        .is_err());

    // Genügend Einfluss für alle 3 Stufen von Discovery laden (25 + 40 + 55 = 120)
    let mut st = engine.state().clone();
    st.empire.influence = 150;
    let ron = ron::to_string(&st).expect("ser");
    engine
        .execute(GameCommand::LoadGame {
            serialized_state: ron,
        })
        .expect("load");

    let rp_mod_before = engine
        .state()
        .empire
        .effective_modifiers()
        .research_per_scientist_bonus;
    for expected_lvl in 1..=3 {
        engine
            .execute(GameCommand::AdoptTradition {
                tree: TraditionTree::Discovery,
            })
            .expect("adopt discovery");
        assert_eq!(
            engine.state().empire.tradition_level(TraditionTree::Discovery),
            expected_lvl
        );
    }
    assert_eq!(engine.state().empire.influence, 30);
    assert_eq!(engine.state().empire.available_ascension_slots(), 1);
    assert_eq!(
        engine
            .state()
            .empire
            .effective_modifiers()
            .research_per_scientist_bonus,
        rp_mod_before + 3
    );

    // Jetzt Aufstiegspfad freischalten -> Slot verbraucht, +2 Prod & +2 Forschung
    engine
        .execute(GameCommand::UnlockAscensionPerk {
            perk: AscensionPerk::CyberneticEvolution,
        })
        .expect("unlock ascension");
    assert_eq!(engine.state().empire.available_ascension_slots(), 0);
    assert!(engine
        .state()
        .empire
        .ascension_perks
        .contains(&AscensionPerk::CyberneticEvolution));
    assert_eq!(
        engine
            .state()
            .empire
            .effective_modifiers()
            .research_per_scientist_bonus,
        rp_mod_before + 5
    );
}

#[test]
fn domestic_factions_react_to_taxes_edicts_and_affect_influence() {
    use crate::{evaluate_domestic_factions, total_faction_influence_delta, PoliticalFaction};

    let mut engine = GameEngine::new(42).expect("engine");
    let base_factions = evaluate_domestic_factions(engine.state());
    assert_eq!(base_factions.len(), 4);

    let guild_low_tax = base_factions
        .iter()
        .find(|f| f.faction == PoliticalFaction::TradeGuild)
        .expect("guild")
        .approval;
    let eco_low_tax = base_factions
        .iter()
        .find(|f| f.faction == PoliticalFaction::Ecologists)
        .expect("eco")
        .approval;

    // Hohe Steuern senken Zufriedenheit von Handelsgilde & Ökologen deutlich
    engine
        .execute(GameCommand::SetTaxRate { rate: 40 })
        .expect("high tax");
    let high_tax_factions = evaluate_domestic_factions(engine.state());
    let guild_high_tax = high_tax_factions
        .iter()
        .find(|f| f.faction == PoliticalFaction::TradeGuild)
        .expect("guild")
        .approval;
    let eco_high_tax = high_tax_factions
        .iter()
        .find(|f| f.faction == PoliticalFaction::Ecologists)
        .expect("eco")
        .approval;
    assert!(guild_high_tax < guild_low_tax);
    assert!(eco_high_tax < eco_low_tax);

    // Steuern senken + Freihandels-Charta -> Handelsgilde steigt & liefert positiven Einfluss
    engine
        .execute(GameCommand::SetTaxRate { rate: 5 })
        .expect("low tax");
    engine
        .execute(GameCommand::ToggleEmpireEdict {
            edict: EmpireEdict::FreeTradeCharter,
        })
        .expect("edict");
    let boosted = evaluate_domestic_factions(engine.state());
    let guild_boosted = boosted
        .iter()
        .find(|f| f.faction == PoliticalFaction::TradeGuild)
        .expect("guild");
    assert!(guild_boosted.approval >= 75);
    assert_eq!(guild_boosted.influence_delta, 2);
    assert!(total_faction_influence_delta(engine.state()) > 0);
}

#[test]
fn galactic_resolutions_and_federation_fleet_work_deterministically() {
    use crate::{
        GameEvent, GalacticResolution, FEDERATION_FLEET_COOLDOWN, FEDERATION_FLEET_COST,
        RESOLUTION_PROPOSAL_COST,
    };

    let mut engine = GameEngine::new(42).expect("engine");
    let mut st = engine.state().clone();
    st.empire.influence = RESOLUTION_PROPOSAL_COST * 2 + FEDERATION_FLEET_COST;
    let ron = ron::to_string(&st).expect("ser");
    engine
        .execute(GameCommand::LoadGame {
            serialized_state: ron,
        })
        .expect("load");

    // Föderations-Flotte ohne Allianz oder Krisen-Mobilmachung abgelehnt
    assert!(engine.execute(GameCommand::CallFederationFleet).is_err());

    // Wissenschafts-Charta beantragen -> angenommen & Forschung steigt
    let rp_before = engine
        .state()
        .empire
        .effective_modifiers()
        .research_per_scientist_bonus;
    let evs = engine
        .execute(GameCommand::ProposeResolution {
            resolution: GalacticResolution::ScienceCharter,
        })
        .expect("propose science charter");
    assert!(evs
        .iter()
        .any(|e| matches!(e, GameEvent::ResolutionVoted { passed: true, active: true, .. })));
    assert!(engine
        .state()
        .active_resolutions
        .contains(&GalacticResolution::ScienceCharter));
    assert_eq!(
        engine
            .state()
            .empire
            .effective_modifiers()
            .research_per_scientist_bonus,
        rp_before + 1
    );

    // Krisen-Mobilmachung aktivieren -> Föderations-Flotte anfordern
    engine
        .execute(GameCommand::ProposeResolution {
            resolution: GalacticResolution::CrisisMobilization,
        })
        .expect("propose mobilization");
    let fleets_before = engine.state().fleets.len();
    let fed_evs = engine
        .execute(GameCommand::CallFederationFleet)
        .expect("call federation fleet");
    assert!(fed_evs
        .iter()
        .any(|e| matches!(e, GameEvent::FederationFleetCalled { .. })));
    assert_eq!(engine.state().fleets.len(), fleets_before + 1);
    assert_eq!(
        engine.state().federation_fleet_cooldown,
        FEDERATION_FLEET_COOLDOWN
    );
    // Erneuter Aufruf im Cooldown schlägt fehl
    assert!(engine.execute(GameCommand::CallFederationFleet).is_err());
}

#[test]
fn exclusive_three_tier_ascension_paths_work() {
    use super::AscensionPath;
    let mut engine = GameEngine::new(42).expect("engine");
    let mut st = engine.state().clone();
    st.empire.influence = 200;
    let ron = ron::to_string(&st).expect("ser");
    engine
        .execute(GameCommand::LoadGame {
            serialized_state: ron,
        })
        .expect("load");

    engine
        .execute(GameCommand::AdvanceAscensionPath {
            path: AscensionPath::Psionic,
        })
        .expect("psionic tier 1");
    assert_eq!(
        engine.state().empire.ascension_path,
        Some((AscensionPath::Psionic, 1))
    );
    // Exklusivität: anderer Pfad wird abgelehnt
    assert!(engine
        .execute(GameCommand::AdvanceAscensionPath {
            path: AscensionPath::Synthetic,
        })
        .is_err());

    engine
        .execute(GameCommand::AdvanceAscensionPath {
            path: AscensionPath::Psionic,
        })
        .expect("psionic tier 2");
    assert_eq!(
        engine.state().empire.ascension_path,
        Some((AscensionPath::Psionic, 2))
    );
    assert!(engine.state().empire.effective_modifiers().espionage_bonus >= 30);
}

#[test]
fn m117_colony_edicts_empire_policies_cooldowns_and_three_tier_goods_work() {
    use super::{ColonyEdict, EmpirePolicy, EDICT_COOLDOWN_TURNS};
    use crate::{GameCommand, GameEngine, GoodId};

    let mut engine = GameEngine::new(99).expect("engine");
    // 1. 3-Stufen-Güterkette (Rohstoff -> Zwischenprodukt -> High-Tech) existiert in DB
    let db = engine.db();
    assert!(db.goods.len() >= 15, "M117: erwartete mind. 15 Güter");
    let sc = db
        .good(&GoodId("superconductors".to_string()))
        .expect("Supraleiter");
    assert!(sc.inputs.iter().any(|(id, _)| id.as_str() == "silicon_wafers"));
    let qc = db
        .good(&GoodId("quantum_chips".to_string()))
        .expect("Quantenchips");
    assert!(qc.inputs.iter().any(|(id, _)| id.as_str() == "silicon_wafers"));

    // 2. Kolonie-Edikt aktivieren -> Modifikatoren greifen & Cooldown sperrt sofortiges Umschalten
    let home_id = engine.player_colony_ids()[0];
    let before = engine.colony_overview(home_id).expect("overview").yields;
    engine
        .execute(GameCommand::ToggleColonyEdict {
            colony_id: home_id,
            edict: ColonyEdict::WarEconomy,
        })
        .expect("WarEconomy aktivieren");
    let after = engine.colony_overview(home_id).expect("overview").yields;
    assert_eq!(after.ship_build_bonus_pct, before.ship_build_bonus_pct + 25);
    assert!(after.morale_pct < before.morale_pct);

    // Sofortiges Umschalten scheitert am Cooldown
    assert!(engine
        .execute(GameCommand::ToggleColonyEdict {
            colony_id: home_id,
            edict: ColonyEdict::WarEconomy,
        })
        .is_err());

    // 3. Reichs-Politik setzen -> Modifikatoren greifen & Cooldown sperrt
    let base_mods = engine.state().empire.effective_modifiers();
    engine
        .execute(GameCommand::SetEmpirePolicy {
            policy: EmpirePolicy::TotalMobilization,
        })
        .expect("TotalMobilization setzen");
    let mob_mods = engine.state().empire.effective_modifiers();
    assert_eq!(
        mob_mods.combat_attack_bonus_pct,
        base_mods.combat_attack_bonus_pct + 15
    );
    assert!(engine
        .execute(GameCommand::SetEmpirePolicy {
            policy: EmpirePolicy::MercantileBoom,
        })
        .is_err());

    // Nach Ablauf von EDICT_COOLDOWN_TURNS ist Umschalten wieder erlaubt
    for _ in 0..EDICT_COOLDOWN_TURNS {
        while let Some(ev) = engine.state().pending_events.first().cloned() {
            engine
                .execute(GameCommand::ResolveEvent {
                    active_id: ev.id,
                    choice_index: 0,
                })
                .expect("event");
        }
        engine.execute(GameCommand::EndTurn).expect("turn");
    }
    engine
        .execute(GameCommand::SetEmpirePolicy {
            policy: EmpirePolicy::ScientificPriority,
        })
        .expect("Umschalten nach Cooldown");
    assert_eq!(
        engine.state().empire.active_policy,
        EmpirePolicy::ScientificPriority
    );
}
