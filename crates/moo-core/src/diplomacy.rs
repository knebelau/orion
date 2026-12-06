use serde::{Deserialize, Serialize};

use crate::{
    colony::EmpireId,
    command::{GameError, GameEvent},
    data::{GameDatabase, TechId},
    state::GameState,
};

/// Credits-Bonus pro Runde für beide Seiten eines aktiven Handelsabkommens.
pub const TRADE_AGREEMENT_CREDITS_BONUS: i32 = 8;
/// Kosten in Credits, um aus einem Krieg heraus einen Friedensvertrag auszuhandeln.
pub const PEACE_TREATY_COST: i32 = 30;

/// Diplomatischer Vertragsstatus zwischen Spieler und einer KI-Fraktion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiplomaticStance {
    Neutral,
    NonAggressionPact,
    TradeAgreement,
    War,
}

impl DiplomaticStance {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Neutral => "Neutral",
            Self::NonAggressionPact => "Nichtangriffspakt",
            Self::TradeAgreement => "Handelsabkommen",
            Self::War => "Krieg",
        }
    }

    /// Prüft, ob dieser Status Kämpfe zwischen den Flotten beider Reiche verhindert.
    #[must_use]
    pub const fn prevents_combat(self) -> bool {
        matches!(self, Self::NonAggressionPact | Self::TradeAgreement)
    }
}

/// Diplomatische Beziehung zu einer KI-Fraktion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiplomaticRelation {
    pub empire_id: EmpireId,
    pub stance: DiplomaticStance,
    pub trust: i32,
}

impl DiplomaticRelation {
    #[must_use]
    pub const fn new(empire_id: EmpireId) -> Self {
        Self {
            empire_id,
            stance: DiplomaticStance::Neutral,
            trust: 10,
        }
    }

    pub fn adjust_trust(&mut self, delta: i32) {
        self.trust = (self.trust + delta).clamp(-100, 100);
    }
}

/// Führt eine Vertragsänderung zwischen Spieler und Ziel-KI aus.
pub fn propose_treaty(
    state: &mut GameState,
    target_empire: EmpireId,
    desired: DiplomaticStance,
) -> Result<Vec<GameEvent>, GameError> {
    let Some(rel) = state.relation_mut(target_empire) else {
        return Err(GameError::InvalidCommand(format!(
            "Unbekannte Fraktion {:?}.",
            target_empire
        )));
    };

    if rel.stance == desired {
        return Err(GameError::InvalidCommand(format!(
            "Status '{}' besteht bereits.",
            desired.label()
        )));
    }

    match desired {
        DiplomaticStance::War => {
            rel.stance = DiplomaticStance::War;
            rel.adjust_trust(-30);
        }
        DiplomaticStance::Neutral => {
            if rel.stance == DiplomaticStance::War {
                if state.empire.credits < PEACE_TREATY_COST {
                    return Err(GameError::InvalidCommand(format!(
                        "Friedensverhandlungen kosten {PEACE_TREATY_COST} Credits."
                    )));
                }
                state.empire.credits -= PEACE_TREATY_COST;
                if let Some(rel_mut) = state.relation_mut(target_empire) {
                    rel_mut.stance = DiplomaticStance::Neutral;
                    rel_mut.trust = rel_mut.trust.max(0);
                }
            } else {
                rel.stance = DiplomaticStance::Neutral;
                rel.adjust_trust(-10);
            }
        }
        DiplomaticStance::NonAggressionPact => {
            if rel.stance == DiplomaticStance::War {
                return Err(GameError::InvalidCommand(
                    "Während eines Krieges muss zuerst Frieden geschlossen werden.".to_string(),
                ));
            }
            if rel.trust < 0 {
                return Err(GameError::InvalidCommand(
                    "Vertrauen muss mindestens 0 betragen für einen Nichtangriffspakt.".to_string(),
                ));
            }
            rel.stance = DiplomaticStance::NonAggressionPact;
            rel.adjust_trust(10);
        }
        DiplomaticStance::TradeAgreement => {
            if rel.stance == DiplomaticStance::War {
                return Err(GameError::InvalidCommand(
                    "Während eines Krieges ist kein Handelsabkommen möglich.".to_string(),
                ));
            }
            if rel.trust < 15 {
                return Err(GameError::InvalidCommand(
                    "Vertrauen muss mindestens 15 betragen für ein Handelsabkommen.".to_string(),
                ));
            }
            rel.stance = DiplomaticStance::TradeAgreement;
            rel.adjust_trust(15);
        }
    }

    Ok(vec![GameEvent::TreatyChanged {
        target_empire,
        new_stance: desired,
    }])
}

/// Sendet ein diplomatisches Credits-Geschenk an eine KI-Fraktion zur Vertrauensbildung.
pub fn send_gift(
    state: &mut GameState,
    target_empire: EmpireId,
    credits: i32,
) -> Result<Vec<GameEvent>, GameError> {
    if credits <= 0 {
        return Err(GameError::InvalidCommand(
            "Geschenkbetrag muss größer als 0 sein.".to_string(),
        ));
    }
    if state.empire.credits < credits {
        return Err(GameError::InvalidCommand(format!(
            "Nicht genügend Credits für Geschenk ({credits} benötigt)."
        )));
    }
    if state.relation(target_empire).is_none() {
        return Err(GameError::InvalidCommand(format!(
            "Unbekannte Fraktion {:?}.",
            target_empire
        )));
    }

    state.empire.credits -= credits;
    if let Some(ai) = state.empire_by_id_mut(target_empire) {
        ai.credits += credits;
    }

    let trust_gain = (credits / 5).max(1);
    let new_trust = if let Some(rel) = state.relation_mut(target_empire) {
        rel.adjust_trust(trust_gain);
        rel.trust
    } else {
        0
    };

    Ok(vec![GameEvent::GiftSent {
        target_empire,
        credits,
        new_trust,
    }])
}

/// Führt einen fairen Technologie-Tausch zwischen Spieler und KI-Fraktion durch.
pub fn trade_tech(
    state: &mut GameState,
    db: &GameDatabase,
    target_empire: EmpireId,
    offer_tech: TechId,
    request_tech: TechId,
) -> Result<Vec<GameEvent>, GameError> {
    let Some(rel) = state.relation(target_empire).cloned() else {
        return Err(GameError::InvalidCommand(format!(
            "Unbekannte Fraktion {:?}.",
            target_empire
        )));
    };

    if rel.stance == DiplomaticStance::War {
        return Err(GameError::InvalidCommand(
            "Im Krieg ist kein Technologie-Tausch möglich.".to_string(),
        ));
    }
    if rel.trust < 10 && !rel.stance.prevents_combat() {
        return Err(GameError::InvalidCommand(
            "Mindestens Vertrauen 10 oder ein Vertrag für Tech-Tausch erforderlich.".to_string(),
        ));
    }

    let Some(offer_def) = db.tech(&offer_tech) else {
        return Err(GameError::InvalidCommand(format!(
            "Unbekannte Technologie '{}'.",
            offer_tech.as_str()
        )));
    };
    let Some(request_def) = db.tech(&request_tech) else {
        return Err(GameError::InvalidCommand(format!(
            "Unbekannte Technologie '{}'.",
            request_tech.as_str()
        )));
    };

    if !state.empire.research.is_unlocked(&offer_tech) {
        return Err(GameError::InvalidCommand(format!(
            "Angebotene Technologie '{}' ist noch nicht erforscht.",
            offer_def.name
        )));
    }
    if state.empire.research.is_unlocked(&request_tech) {
        return Err(GameError::InvalidCommand(format!(
            "Gewünschte Technologie '{}' ist bereits bekannt.",
            request_def.name
        )));
    }

    let Some(ai) = state.empire_by_id(target_empire) else {
        return Err(GameError::InvalidCommand(format!(
            "KI-Fraktion {:?} nicht gefunden.",
            target_empire
        )));
    };
    if !ai.research.is_unlocked(&request_tech) {
        return Err(GameError::InvalidCommand(format!(
            "Die Fraktion besitzt '{}' nicht.",
            request_def.name
        )));
    }
    if ai.research.is_unlocked(&offer_tech) {
        return Err(GameError::InvalidCommand(format!(
            "Die Fraktion besitzt '{}' bereits.",
            offer_def.name
        )));
    }

    // Fairness-Prüfung: Angebotene Tech darf nicht drastisch günstiger sein (außer bei hohem Vertrauen).
    if rel.trust < 40 && offer_def.cost * 3 < request_def.cost * 2 {
        return Err(GameError::InvalidCommand(format!(
            "Die Fraktion lehnt ab: '{}' ({} FP) ist deutlich weniger wert als '{}' ({} FP).",
            offer_def.name, offer_def.cost, request_def.name, request_def.cost
        )));
    }

    // Technologien austauschen.
    state
        .empire
        .research
        .unlocked_techs
        .insert(request_tech.clone());
    if state.empire.research.active_tech.as_ref() == Some(&request_tech) {
        state.empire.research.active_tech = None;
        state.empire.research.progress = 0;
    }

    if let Some(ai_mut) = state.empire_by_id_mut(target_empire) {
        ai_mut.research.unlocked_techs.insert(offer_tech.clone());
        if ai_mut.research.active_tech.as_ref() == Some(&offer_tech) {
            ai_mut.research.active_tech = None;
            ai_mut.research.progress = 0;
        }
    }

    if let Some(rel_mut) = state.relation_mut(target_empire) {
        rel_mut.adjust_trust(10);
    }

    Ok(vec![GameEvent::TechTraded {
        target_empire,
        offered: offer_tech,
        received: request_tech,
    }])
}

/// Schreibt Vertrauen am Rundenende fort und liefert den Handelsbonus-Credits für den Spieler.
pub fn advance_diplomacy_turn(state: &mut GameState) -> (i32, Vec<(EmpireId, i32)>) {
    let mut player_trade_bonus = 0;
    let mut ai_trade_bonuses = Vec::new();

    for rel in &mut state.relations {
        match rel.stance {
            DiplomaticStance::NonAggressionPact => rel.adjust_trust(1),
            DiplomaticStance::TradeAgreement => {
                rel.adjust_trust(2);
                player_trade_bonus += TRADE_AGREEMENT_CREDITS_BONUS;
                ai_trade_bonuses.push((rel.empire_id, TRADE_AGREEMENT_CREDITS_BONUS));
            }
            DiplomaticStance::War => rel.adjust_trust(-2),
            DiplomaticStance::Neutral => {}
        }
    }

    (player_trade_bonus, ai_trade_bonuses)
}

#[cfg(test)]
mod tests {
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
}
