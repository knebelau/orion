use crate::{
    DiplomaticStance, GameCommand, GameEngine, GameError, GameEvent, TechId, AI_EMPIRE_ID,
    TRADE_AGREEMENT_CREDITS_BONUS,
};

fn test_engine() -> GameEngine {
    GameEngine::new(42).expect("Eingebettete Spieldaten müssen valide sein")
}

#[test]
fn gift_unlocks_trade_agreement_and_grants_credits_bonus() {
    let mut engine = test_engine();
    let base_income = engine.empire_income().credits_per_turn;

    // Initiales Vertrauen (10) reicht für NAP, aber noch nicht für Handelsabkommen (15).
    assert!(matches!(
        engine.execute(GameCommand::ProposeTreaty {
            target_empire: AI_EMPIRE_ID,
            stance: DiplomaticStance::TradeAgreement,
        }),
        Err(GameError::InvalidCommand(_))
    ));

    // Geschenk (+5 Vertrauen -> 15) schaltet Handelsabkommen frei.
    engine
        .execute(GameCommand::SendGift {
            target_empire: AI_EMPIRE_ID,
            credits: 25,
        })
        .expect("Geschenk muss klappen");

    let events = engine
        .execute(GameCommand::ProposeTreaty {
            target_empire: AI_EMPIRE_ID,
            stance: DiplomaticStance::TradeAgreement,
        })
        .expect("Handelsabkommen muss akzeptiert werden");

    assert_eq!(
        events,
        vec![GameEvent::TreatyChanged {
            target_empire: AI_EMPIRE_ID,
            new_stance: DiplomaticStance::TradeAgreement,
        }]
    );
    assert_eq!(
        engine.empire_income().credits_per_turn,
        base_income + TRADE_AGREEMENT_CREDITS_BONUS
    );
}

#[test]
fn tech_trade_exchanges_technologies_and_blocks_during_war() {
    let mut engine = test_engine();

    // Spieler besitzt nuclear_drive, KI besitzt bio_engineering.
    let mut state = engine.state().clone();
    let offer = TechId("nuclear_drive".to_string());
    let request = TechId("bio_engineering".to_string());
    state.empire.research.unlocked_techs.insert(offer.clone());
    if let Some(ai) = state.empire_by_id_mut(AI_EMPIRE_ID) {
        ai.research.unlocked_techs.insert(request.clone());
    }
    let ron = ron::to_string(&state).expect("Serialisieren");
    engine
        .execute(GameCommand::LoadGame {
            serialized_state: ron,
        })
        .expect("Laden");

    // Krieg verhindert Tech-Tausch.
    engine
        .execute(GameCommand::ProposeTreaty {
            target_empire: AI_EMPIRE_ID,
            stance: DiplomaticStance::War,
        })
        .expect("Krieg erklären");
    assert!(matches!(
        engine.execute(GameCommand::TradeTech {
            target_empire: AI_EMPIRE_ID,
            offer_tech: offer.clone(),
            request_tech: request.clone(),
        }),
        Err(GameError::InvalidCommand(_))
    ));

    // Frieden schließen + Geschenk -> Tech-Tausch klappt.
    engine
        .execute(GameCommand::ProposeTreaty {
            target_empire: AI_EMPIRE_ID,
            stance: DiplomaticStance::Neutral,
        })
        .expect("Frieden");
    engine
        .execute(GameCommand::ProposeTreaty {
            target_empire: AI_EMPIRE_ID,
            stance: DiplomaticStance::NonAggressionPact,
        })
        .expect("NAP");

    let ev = engine
        .execute(GameCommand::TradeTech {
            target_empire: AI_EMPIRE_ID,
            offer_tech: offer.clone(),
            request_tech: request.clone(),
        })
        .expect("Tech-Tausch muss klappen");

    assert_eq!(
        ev,
        vec![GameEvent::TechTraded {
            target_empire: AI_EMPIRE_ID,
            offered: offer.clone(),
            received: request.clone(),
        }]
    );
    assert!(engine.state().empire.research.is_unlocked(&request));
    assert!(engine
        .state()
        .empire_by_id(AI_EMPIRE_ID)
        .expect("KI")
        .research
        .is_unlocked(&offer));
}

#[test]
fn alliance_shares_explored_vision_and_prevents_combat() {
    use super::{propose_treaty, send_gift};
    use crate::GameState;

    let mut state = GameState::new(42);
    let ai_seen_sys = state.galaxy.systems.last().expect("System").id;
    state
        .ai_explored_systems
        .entry(AI_EMPIRE_ID)
        .or_default()
        .insert(ai_seen_sys);
    assert!(!state.is_explored(ai_seen_sys));

    state.empire.credits = 500;
    send_gift(&mut state, AI_EMPIRE_ID, 50).expect("Gift 1");
    send_gift(&mut state, AI_EMPIRE_ID, 50).expect("Gift 2");
    propose_treaty(&mut state, AI_EMPIRE_ID, DiplomaticStance::TradeAgreement).expect("Trade");
    propose_treaty(&mut state, AI_EMPIRE_ID, DiplomaticStance::DefensePact).expect("Defense");
    propose_treaty(&mut state, AI_EMPIRE_ID, DiplomaticStance::Alliance).expect("Allianz");

    assert!(DiplomaticStance::Alliance.prevents_combat());
    assert!(DiplomaticStance::Alliance.shares_vision());
    assert!(state.is_explored(ai_seen_sys));
}

#[test]
fn void_harvesters_crisis_spawns_at_turn_60_and_awards_reward_when_defeated() {
    use super::{advance_crisis_turn, CRISIS_EMPIRE_ID, CRISIS_REWARD_CREDITS, CRISIS_START_TURN};
    use crate::GameState;

    let mut state = GameState::new(42);
    state.turn = CRISIS_START_TURN;
    let evs = advance_crisis_turn(&mut state);
    assert!(state.crisis.spawned);
    assert!(!state.crisis.defeated);
    assert!(evs
        .iter()
        .any(|e| matches!(e, GameEvent::CrisisStarted { .. })));
    assert!(state.fleets.iter().any(|f| f.owner == CRISIS_EMPIRE_ID));

    let credits_before = state.empire.credits;
    state.fleets.retain(|f| f.owner != CRISIS_EMPIRE_ID);
    let evs_done = advance_crisis_turn(&mut state);
    assert!(state.crisis.defeated);
    assert_eq!(state.empire.credits, credits_before + CRISIS_REWARD_CREDITS);
    assert!(evs_done.iter().any(|e| matches!(
        e,
        GameEvent::CrisisDefeated { bonus_credits } if *bonus_credits == CRISIS_REWARD_CREDITS
    )));
}

#[test]
fn midgame_crisis_and_precursor_awakening_trigger_and_reward_deterministically() {
    use super::{
        advance_midgame_and_precursor_turn, MidGameCrisisKind, MIDGAME_CRISIS_EMPIRE_ID,
        MIDGAME_CRISIS_REWARD_CREDITS, MIDGAME_CRISIS_START_TURN, PRECURSOR_AWAKEN_TURN,
        PRECURSOR_EMPIRE_ID, PRECURSOR_REWARD_RESEARCH,
    };
    use crate::GameState;

    // Seed 42 % 3 == 0 -> CorsairKhanate
    let mut state = GameState::new(42);
    state.turn = MIDGAME_CRISIS_START_TURN;
    let evs = advance_midgame_and_precursor_turn(&mut state);
    assert_eq!(state.midgame_crisis.kind, Some(MidGameCrisisKind::CorsairKhanate));
    assert!(evs.iter().any(|e| matches!(
        e,
        GameEvent::MidGameCrisisStarted {
            kind: MidGameCrisisKind::CorsairKhanate,
            ..
        }
    )));
    assert!(state.fleets.iter().any(|f| f.owner == MIDGAME_CRISIS_EMPIRE_ID));

    let cr_before = state.empire.credits;
    state.fleets.retain(|f| f.owner != MIDGAME_CRISIS_EMPIRE_ID);
    let evs_res = advance_midgame_and_precursor_turn(&mut state);
    assert!(state.midgame_crisis.defeated);
    assert_eq!(state.empire.credits, cr_before + MIDGAME_CRISIS_REWARD_CREDITS);
    assert!(evs_res
        .iter()
        .any(|e| matches!(e, GameEvent::MidGameCrisisResolved { .. })));

    // Vorläufer-Reich erwacht ab Runde 45
    state.turn = PRECURSOR_AWAKEN_TURN;
    let evs_pre = advance_midgame_and_precursor_turn(&mut state);
    assert!(state.precursor.awakened);
    assert!(evs_pre
        .iter()
        .any(|e| matches!(e, GameEvent::PrecursorAwakened { .. })));
    assert!(state.fleets.iter().any(|f| f.owner == PRECURSOR_EMPIRE_ID));

    let rp_before = state.empire.research_points;
    state.fleets.retain(|f| f.owner != PRECURSOR_EMPIRE_ID);
    let evs_pre_done = advance_midgame_and_precursor_turn(&mut state);
    assert!(state.precursor.defeated);
    assert_eq!(state.empire.research_points, rp_before + PRECURSOR_REWARD_RESEARCH);
    assert!(evs_pre_done
        .iter()
        .any(|e| matches!(e, GameEvent::PrecursorDefeated { .. })));
}
