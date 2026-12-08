use serde::{Deserialize, Serialize};

use crate::{
    colony::EmpireId,
    command::{GameError, GameEvent},
    data::{GameDatabase, HullId, TechId},
    fleet::{Fleet, FleetId, FleetStatus, Ship, ShipId},
    galaxy::SystemId,
    state::GameState,
};

/// Credits-Bonus pro Runde für beide Seiten eines aktiven Handelsabkommens.
pub const TRADE_AGREEMENT_CREDITS_BONUS: i32 = 8;
/// Kosten in Credits, um aus einem Krieg heraus einen Friedensvertrag auszuhandeln.
pub const PEACE_TREATY_COST: i32 = 30;
/// Imperiums-ID der außer-galaktischen Endgame-Krise (*Leeren-Nomaden* / *Void Harvesters*).
pub const CRISIS_EMPIRE_ID: EmpireId = EmpireId(97);
/// Runde, ab der die galaktische Endgame-Krise ausbricht (M42).
pub const CRISIS_START_TURN: u32 = 260;
/// Credits-Belohnung beim vollständigen Sieg über die galaktische Krise.
pub const CRISIS_REWARD_CREDITS: i32 = 500;
/// Runde, ab der eine dynamische Mid-Game-Krise ausbricht (M74).
pub const MIDGAME_CRISIS_START_TURN: u32 = 120;
/// Runde, ab der das uralte Vorläufer-Reich erwacht (M74).
pub const PRECURSOR_AWAKEN_TURN: u32 = 180;
/// Imperiums-ID für feindliche Mid-Game-Krisen-Flotten (M74).
pub const MIDGAME_CRISIS_EMPIRE_ID: EmpireId = EmpireId(96);
/// Imperiums-ID für das erwachende Vorläufer-Reich (M74).
pub const PRECURSOR_EMPIRE_ID: EmpireId = EmpireId(95);
/// Credits-Prämie für das Überwinden einer Mid-Game-Krise (M74).
pub const MIDGAME_CRISIS_REWARD_CREDITS: i32 = 250;
/// Forschungs-Prämie für das Besiegen des erwachten Vorläufer-Reichs (M74).
pub const PRECURSOR_REWARD_RESEARCH: i32 = 120;

/// Typ der dynamischen Mid-Game-Herausforderung (M74).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MidGameCrisisKind {
    /// Korsaren-Khanat (Plünderer-Armada).
    CorsairKhanate,
    /// Subraum-Sturm (galaxisweite Anomalie über 8 Runden).
    SubspaceStorm,
    /// KI-Rebellion (abtrünnige Maschinen-Flotte).
    AiRebellion,
}

/// Zustand der dynamischen Mid-Game-Krise (M74).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MidGameCrisisState {
    pub kind: Option<MidGameCrisisKind>,
    pub origin_system: Option<SystemId>,
    pub turns_remaining: u32,
    pub defeated: bool,
}

/// Zustand des uralten, erwachenden Vorläufer-Reichs (M74).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PrecursorState {
    pub home_system: Option<SystemId>,
    pub awakened: bool,
    pub defeated: bool,
}

/// Zustand der galaktischen Endgame-Krise (*Leeren-Nomaden*, M42).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct CrisisState {
    pub spawned: bool,
    pub defeated: bool,
    pub origin_system: Option<SystemId>,
    pub waves_spawned: u32,
}

/// Diplomatischer Vertragsstatus zwischen Spieler und einer KI-Fraktion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiplomaticStance {
    Neutral,
    NonAggressionPact,
    TradeAgreement,
    DefensePact,
    Alliance,
    War,
}

impl DiplomaticStance {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Neutral => "Neutral",
            Self::NonAggressionPact => "Nichtangriffspakt",
            Self::TradeAgreement => "Handelsabkommen",
            Self::DefensePact => "Verteidigungspakt",
            Self::Alliance => "Allianz",
            Self::War => "Krieg",
        }
    }

    /// Prüft, ob dieser Status Kämpfe zwischen den Flotten beider Reiche verhindert.
    #[must_use]
    pub const fn prevents_combat(self) -> bool {
        matches!(
            self,
            Self::NonAggressionPact | Self::TradeAgreement | Self::DefensePact | Self::Alliance
        )
    }

    /// Prüft, ob dieser Status einen Handelsbonus pro Runde gewährt.
    #[must_use]
    pub const fn has_trade_bonus(self) -> bool {
        matches!(
            self,
            Self::TradeAgreement | Self::DefensePact | Self::Alliance
        )
    }

    /// Prüft, ob dieser Status die Aufklärungssicht (Fog of War) teilt.
    #[must_use]
    pub const fn shares_vision(self) -> bool {
        matches!(self, Self::Alliance)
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
        DiplomaticStance::DefensePact => {
            if rel.stance == DiplomaticStance::War {
                return Err(GameError::InvalidCommand(
                    "Während eines Krieges ist kein Verteidigungspakt möglich.".to_string(),
                ));
            }
            if rel.trust < 35 {
                return Err(GameError::InvalidCommand(
                    "Vertrauen muss mindestens 35 betragen für einen Verteidigungspakt.".to_string(),
                ));
            }
            rel.stance = DiplomaticStance::DefensePact;
            rel.adjust_trust(15);
        }
        DiplomaticStance::Alliance => {
            if rel.stance == DiplomaticStance::War {
                return Err(GameError::InvalidCommand(
                    "Während eines Krieges ist keine Allianz möglich.".to_string(),
                ));
            }
            if rel.trust < 55 {
                return Err(GameError::InvalidCommand(
                    "Vertrauen muss mindestens 55 betragen für eine Allianz.".to_string(),
                ));
            }
            rel.stance = DiplomaticStance::Alliance;
            rel.adjust_trust(20);
            let player_id = state.empire.id;
            if let Some(ai_seen) = state.ai_explored_systems.get(&target_empire).cloned() {
                for sys_id in ai_seen {
                    state.mark_system_explored(player_id, sys_id);
                }
            }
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

    // Technologien austauschen (schaltet auch durch Tier-Wahl übersprungene Techs frei).
    state.empire.research.unlock_external(request_tech.clone());

    if let Some(ai_mut) = state.empire_by_id_mut(target_empire) {
        ai_mut.research.unlock_external(offer_tech.clone());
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

    let mut alliance_empires = Vec::new();
    for rel in &mut state.relations {
        match rel.stance {
            DiplomaticStance::NonAggressionPact => rel.adjust_trust(1),
            DiplomaticStance::TradeAgreement => {
                rel.adjust_trust(2);
                player_trade_bonus += TRADE_AGREEMENT_CREDITS_BONUS;
                ai_trade_bonuses.push((rel.empire_id, TRADE_AGREEMENT_CREDITS_BONUS));
            }
            DiplomaticStance::DefensePact => {
                rel.adjust_trust(2);
                player_trade_bonus += TRADE_AGREEMENT_CREDITS_BONUS;
                ai_trade_bonuses.push((rel.empire_id, TRADE_AGREEMENT_CREDITS_BONUS));
            }
            DiplomaticStance::Alliance => {
                rel.adjust_trust(3);
                player_trade_bonus += TRADE_AGREEMENT_CREDITS_BONUS;
                ai_trade_bonuses.push((rel.empire_id, TRADE_AGREEMENT_CREDITS_BONUS));
                alliance_empires.push(rel.empire_id);
            }
            DiplomaticStance::War => rel.adjust_trust(-2),
            DiplomaticStance::Neutral => {}
        }
    }

    // M42/M54: Fog-of-War-Teilung mit alliierten Fraktionen
    let player_id = state.empire.id;
    for ally_id in alliance_empires {
        if let Some(ai_seen) = state.ai_explored_systems.get(&ally_id).cloned() {
            for sys_id in ai_seen {
                state.mark_system_explored(player_id, sys_id);
            }
        }
        let player_seen: Vec<_> = state.explored_systems.iter().copied().collect();
        for sys_id in player_seen {
            state.mark_system_explored(ally_id, sys_id);
        }
    }

    (player_trade_bonus, ai_trade_bonuses)
}

/// Verarbeitet die galaktische Endgame-Krise (*Leeren-Nomaden*) pro Runde (M42).
pub fn advance_crisis_turn(state: &mut GameState) -> Vec<GameEvent> {
    let mut events = Vec::new();

    // 1. Ausbruch ab Runde CRISIS_START_TURN (bei gefährlichen Techs 10 Runden früher, M82)
    let has_dangerous_tech = state
        .empire
        .research
        .is_unlocked(&TechId("sentient_ai_matrix".to_string()))
        || state
            .empire
            .research
            .is_unlocked(&TechId("void_rift_harness".to_string()));
    let effective_crisis_turn = if has_dangerous_tech {
        CRISIS_START_TURN.saturating_sub(10)
    } else {
        CRISIS_START_TURN
    };
    if !state.crisis.spawned && state.turn >= effective_crisis_turn {
        if let Some(home) = state.galaxy.systems.first() {
            let hx = home.x;
            let hy = home.y;
            let origin_id = state
                .galaxy
                .systems
                .iter()
                .max_by(|a, b| {
                    let da = (a.x - hx).hypot(a.y - hy);
                    let db = (b.x - hx).hypot(b.y - hy);
                    da.total_cmp(&db)
                })
                .map_or(home.id, |s| s.id);

            let fleet_id = FleetId(state.next_fleet_id);
            state.next_fleet_id += 1;
            let mut ships = Vec::new();
            for i in 0..4_u32 {
                let sid = ShipId(state.next_ship_id);
                state.next_ship_id += 1;
                let heavy = i < 2;
                ships.push(Ship {
                    id: sid,
                    name: if heavy {
                        "Leeren-Dreadnought".to_string()
                    } else {
                        "Leeren-Plünderer".to_string()
                    },
                    hull_id: HullId(if heavy { "battleship_hull" } else { "destroyer_hull" }.to_string()),
                    design_id: None,
                    max_hp: if heavy { 65 } else { 32 },
                    current_hp: if heavy { 65 } else { 32 },
                    attack: if heavy { 26 } else { 14 },
                    shields: if heavy { 14 } else { 6 },
                    armor: if heavy { 10 } else { 4 },
                    hit_chance_bonus: 10,
                    evasion: 5,
                    initiative: 12,
                    fuel_range_bonus: 0.0,
                    speed: 2.5,
                    can_colonize: false,
                    troop_capacity: 0,
                    combat_xp: 0,
                });
            }

            state.fleets.push(Fleet {
                id: fleet_id,
                owner: CRISIS_EMPIRE_ID,
                name: "Leeren-Nomaden Vanguard".to_string(),
                ships,
                status: FleetStatus::Orbiting(origin_id),
            });
            let player_id = state.empire.id;
            state.mark_system_explored(player_id, origin_id);
            state.crisis.spawned = true;
            state.crisis.origin_system = Some(origin_id);
            state.crisis.waves_spawned = 1;
            events.push(GameEvent::CrisisStarted {
                system_id: origin_id,
            });
        }
        return events;
    }

    if !state.crisis.spawned || state.crisis.defeated {
        return events;
    }

    // 2. Prüfen, ob alle Krisen-Flotten vernichtet wurden
    let remaining_crisis = state
        .fleets
        .iter()
        .any(|f| f.owner == CRISIS_EMPIRE_ID && !f.ships.is_empty());
    if !remaining_crisis {
        state.crisis.defeated = true;
        state.empire.credits += CRISIS_REWARD_CREDITS;
        events.push(GameEvent::CrisisDefeated {
            bonus_credits: CRISIS_REWARD_CREDITS,
        });
        return events;
    }

    // 3. Orbitierende Krisen-Flotten rücken Richtung nächster besiedelter Kolonie vor
    let colony_systems: Vec<SystemId> = state.colonies.iter().map(|c| c.system_id).collect();
    if colony_systems.is_empty() {
        return events;
    }
    let galaxy = &state.galaxy;
    for fleet in &mut state.fleets {
        if fleet.owner != CRISIS_EMPIRE_ID {
            continue;
        }
        if let Some(cur_sys) = fleet.orbiting_system() {
            if colony_systems.contains(&cur_sys) {
                continue;
            }
            if let Some(cur) = galaxy.system(cur_sys) {
                if let Some(&dst_id) = colony_systems.iter().min_by(|&&a, &&b| {
                    let da = galaxy
                        .system(a)
                        .map_or(f32::MAX, |s| (s.x - cur.x).hypot(s.y - cur.y));
                    let db = galaxy
                        .system(b)
                        .map_or(f32::MAX, |s| (s.x - cur.x).hypot(s.y - cur.y));
                    da.total_cmp(&db)
                }) {
                    if let Some(dst) = galaxy.system(dst_id) {
                        let dist = (dst.x - cur.x).hypot(dst.y - cur.y);
                        let turns = (dist / 50.0).ceil().max(1.0) as u32;
                        fleet.status = FleetStatus::InTransit {
                            origin: cur_sys,
                            destination: dst_id,
                            turns_remaining: turns,
                            total_turns: turns,
                        };
                    }
                }
            }
        }
    }

    events
}

/// Steuert dynamische Mid-Game-Krisen (ab Runde 30) & das Erwachen eines uralten Vorläufer-Reichs (ab Runde 45, M74).
pub fn advance_midgame_and_precursor_turn(state: &mut GameState) -> Vec<GameEvent> {
    let mut events = Vec::new();

    // 1. Mid-Game-Krise auslösen oder fortschreiben
    if state.midgame_crisis.kind.is_none() && state.turn >= MIDGAME_CRISIS_START_TURN {
        let kind = match state.seed % 3 {
            0 => MidGameCrisisKind::CorsairKhanate,
            1 => MidGameCrisisKind::SubspaceStorm,
            _ => MidGameCrisisKind::AiRebellion,
        };
        let origin_id = state
            .galaxy
            .systems
            .iter()
            .filter(|s| s.id != SystemId(0))
            .max_by_key(|s| s.id.0)
            .map_or(SystemId(0), |s| s.id);
        state.midgame_crisis.kind = Some(kind);
        state.midgame_crisis.origin_system = Some(origin_id);

        match kind {
            MidGameCrisisKind::SubspaceStorm => {
                state.midgame_crisis.turns_remaining = 8;
            }
            MidGameCrisisKind::CorsairKhanate | MidGameCrisisKind::AiRebellion => {
                let fleet_id = FleetId(state.next_fleet_id);
                state.next_fleet_id += 1;
                let mut ships = Vec::new();
                for idx in 1..=3_u32 {
                    let sid = ShipId(state.next_ship_id);
                    state.next_ship_id += 1;
                    let name = if kind == MidGameCrisisKind::CorsairKhanate {
                        format!("Korsaren-Kreuzer {idx}")
                    } else {
                        format!("Autonomer Jäger {idx}")
                    };
                    ships.push(Ship {
                        id: sid,
                        name,
                        hull_id: HullId("cruiser_hull".to_string()),
                        design_id: None,
                        max_hp: 42,
                        current_hp: 42,
                        attack: 16,
                        shields: 8,
                        armor: 6,
                        hit_chance_bonus: 5,
                        evasion: 5,
                        initiative: 10,
                        fuel_range_bonus: 0.0,
                        speed: 2.4,
                        can_colonize: false,
                        troop_capacity: 0,
                        combat_xp: 0,
                    });
                }
                let fleet_name = if kind == MidGameCrisisKind::CorsairKhanate {
                    "Korsaren-Khanat-Armada".to_string()
                } else {
                    "Abtrünnige KI-Flotte".to_string()
                };
                state.fleets.push(Fleet {
                    id: fleet_id,
                    owner: MIDGAME_CRISIS_EMPIRE_ID,
                    name: fleet_name,
                    ships,
                    status: FleetStatus::Orbiting(origin_id),
                });
            }
        }
        events.push(GameEvent::MidGameCrisisStarted {
            kind,
            system_id: origin_id,
        });
    } else if let Some(kind) = state.midgame_crisis.kind {
        if !state.midgame_crisis.defeated {
            match kind {
                MidGameCrisisKind::SubspaceStorm => {
                    if state.midgame_crisis.turns_remaining <= 1 {
                        state.midgame_crisis.turns_remaining = 0;
                        state.midgame_crisis.defeated = true;
                        state.empire.research_points += 80;
                        events.push(GameEvent::MidGameCrisisResolved {
                            kind,
                            reward_credits: 0,
                        });
                    } else {
                        state.midgame_crisis.turns_remaining -= 1;
                    }
                }
                MidGameCrisisKind::CorsairKhanate | MidGameCrisisKind::AiRebellion => {
                    let alive = state
                        .fleets
                        .iter()
                        .any(|f| f.owner == MIDGAME_CRISIS_EMPIRE_ID && !f.ships.is_empty());
                    if !alive {
                        state.midgame_crisis.defeated = true;
                        state.empire.credits += MIDGAME_CRISIS_REWARD_CREDITS;
                        state.empire.influence += 20;
                        if kind == MidGameCrisisKind::AiRebellion {
                            state.empire.research_points += 60;
                        }
                        events.push(GameEvent::MidGameCrisisResolved {
                            kind,
                            reward_credits: MIDGAME_CRISIS_REWARD_CREDITS,
                        });
                    }
                }
            }
        }
    }

    // 2. Uraltes Vorläufer-Reich erwacht ab Runde PRECURSOR_AWAKEN_TURN
    if !state.precursor.awakened && state.turn >= PRECURSOR_AWAKEN_TURN {
        let home_sys = state
            .galaxy
            .systems
            .iter()
            .find(|s| s.id != SystemId(0) && !s.is_orion)
            .map_or(SystemId(0), |s| s.id);
        state.precursor.awakened = true;
        state.precursor.home_system = Some(home_sys);

        let fleet_id = FleetId(state.next_fleet_id);
        state.next_fleet_id += 1;
        let mut ships = Vec::new();
        for idx in 0..2_u32 {
            let sid = ShipId(state.next_ship_id);
            state.next_ship_id += 1;
            let heavy = idx == 0;
            ships.push(Ship {
                id: sid,
                name: if heavy {
                    "Vorläufer-Schlachtschiff".to_string()
                } else {
                    "Vorläufer-Wächter".to_string()
                },
                hull_id: HullId(
                    if heavy { "battleship_hull" } else { "cruiser_hull" }.to_string(),
                ),
                design_id: None,
                max_hp: if heavy { 90 } else { 55 },
                current_hp: if heavy { 90 } else { 55 },
                attack: if heavy { 30 } else { 20 },
                shields: if heavy { 20 } else { 12 },
                armor: if heavy { 14 } else { 8 },
                hit_chance_bonus: 15,
                evasion: 8,
                initiative: 14,
                fuel_range_bonus: 0.0,
                speed: 2.6,
                can_colonize: false,
                troop_capacity: 0,
                combat_xp: 0,
            });
        }
        state.fleets.push(Fleet {
            id: fleet_id,
            owner: PRECURSOR_EMPIRE_ID,
            name: "Ältesten-Konklave Armada".to_string(),
            ships,
            status: FleetStatus::Orbiting(home_sys),
        });
        events.push(GameEvent::PrecursorAwakened {
            system_id: home_sys,
        });
    } else if state.precursor.awakened && !state.precursor.defeated {
        let alive = state
            .fleets
            .iter()
            .any(|f| f.owner == PRECURSOR_EMPIRE_ID && !f.ships.is_empty());
        if !alive {
            state.precursor.defeated = true;
            state.empire.research_points += PRECURSOR_REWARD_RESEARCH;
            state.empire.credits += 300;
            events.push(GameEvent::PrecursorDefeated {
                bonus_research: PRECURSOR_REWARD_RESEARCH,
            });
        }
    }

    events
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
}
