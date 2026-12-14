use serde::{Deserialize, Serialize};

use crate::{
    colony::{
        food_per_farmer_for_biome, pollution_limit_for_size, production_per_worker_for_minerals,
        BuildTarget, CitizenTier, Colony, ColonyId, EndlessProject, BASE_COLONY_ENERGY,
        MAX_TAX_RATE, POLLUTION_TOLERANCE,
    },
    data::GameDatabase,
    galaxy::{Planet, PlanetSpecial, SystemHazard},
    leaders::LeaderAssignment,
    politics::ColonyEdict,
    race::RaceModifiers,
    state::GameState,
    SPY_UPKEEP, TRADE_AGREEMENT_CREDITS_BONUS,
};

/// Typisierter Schlüssel für einzelne Posten einer Ressourcen-Aufschlüsselung (M136).
/// Das UI übersetzt diese Varianten über `assets/i18n/*.json`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BreakdownLabel {
    Base,
    Buildings,
    SpeciesTraits,
    Taxes,
    TradeGoods,
    PlanetSpecial,
    CitizenTier,
    Edicts,
    Morale,
    Pollution,
    SystemWonder,
    BlackHole,
    Governor,
    Council,
    Megastructures,
    TradeAgreements,
    TradeRoutes,
    Consumption,
    BuildingMaintenance,
    LeaderUpkeep,
    SpyUpkeep,
    EmpireEdicts,
    Colonies,
}

/// Einzelner Posten innerhalb einer Ressourcen-Bilanz.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BreakdownEntry {
    pub label: BreakdownLabel,
    pub amount: i32,
}

/// Aufgeschlüsselte Bilanz einer einzelnen Ressource (M136).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ResourceBreakdown {
    pub entries: Vec<BreakdownEntry>,
    pub net: i32,
}

impl ResourceBreakdown {
    /// Fügt einen Posten hinzu, sofern `amount != 0`.
    pub fn push(&mut self, label: BreakdownLabel, amount: i32) {
        if amount != 0 {
            if let Some(existing) = self.entries.iter_mut().find(|e| e.label == label) {
                existing.amount += amount;
                if existing.amount == 0 {
                    self.entries.retain(|e| e.amount != 0);
                }
            } else {
                self.entries.push(BreakdownEntry { label, amount });
            }
        }
    }

    /// Summe aller Einzelposten (muss exakt `self.net` entsprechen).
    #[must_use]
    pub fn sum(&self) -> i32 {
        self.entries.iter().map(|e| e.amount).sum()
    }
}

/// Vollständige Ressourcen-Aufschlüsselung einer einzelnen Kolonie (M136).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ColonyBreakdown {
    pub food: ResourceBreakdown,
    pub production: ResourceBreakdown,
    pub research: ResourceBreakdown,
    pub credits: ResourceBreakdown,
}

/// Vollständige Ressourcen-Aufschlüsselung des Spieler-Imperiums (M136).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct EmpireBreakdown {
    pub credits: ResourceBreakdown,
    pub research: ResourceBreakdown,
    pub food: ResourceBreakdown,
    pub production: ResourceBreakdown,
}

/// Berechnet die exakte Ressourcen-Aufschlüsselung einer Kolonie analog zu `Colony::yields_with_economy`.
#[must_use]
pub fn compute_colony_economy_breakdown(
    colony: &Colony,
    planet: &Planet,
    db: &GameDatabase,
    modifiers: &RaceModifiers,
    tax_rate: u8,
) -> ColonyBreakdown {
    let food_per_farmer = food_per_farmer_for_biome(planet.biome);
    let base_prod_per_worker = production_per_worker_for_minerals(planet.minerals);
    let prod_per_worker = (base_prod_per_worker + modifiers.production_per_worker_bonus).max(1);
    let research_per_scientist = (3 + modifiers.research_per_scientist_bonus).max(1);
    let credits_per_pop = (2 + modifiers.credits_per_pop_bonus).max(1);

    let mut energy_produced = BASE_COLONY_ENERGY;
    let mut energy_consumed = 0;
    for building_id in &colony.buildings {
        if let Some(def) = db.building(building_id) {
            energy_produced += def.energy_output;
            energy_consumed += def.energy_upkeep;
        }
    }
    let energy_deficit = (energy_produced - energy_consumed) < 0;

    let mut b_food = 0_i32;
    let mut b_prod = 0_i32;
    let mut b_res = 0_i32;
    let mut b_cred = 0_i32;
    let mut b_maint = 0_i32;
    let mut b_poll_delta = 0_i32;
    let mut b_morale = 0_i32;

    for building_id in &colony.buildings {
        if let Some(def) = db.building(building_id) {
            let scale = |val: i32| -> i32 {
                if energy_deficit && def.energy_upkeep > 0 {
                    val / 2
                } else {
                    val
                }
            };
            b_food += scale(def.food_bonus);
            b_prod += scale(def.production_bonus);
            b_res += scale(def.research_bonus);
            b_cred += scale(def.credits_bonus);
            b_morale += scale(def.morale_bonus);
            b_poll_delta += if def.pollution_delta < 0 {
                scale(def.pollution_delta)
            } else {
                def.pollution_delta
            };
            b_maint += def.maintenance;
        }
    }

    let (mut sp_food, mut sp_prod, mut sp_res, mut sp_cred) = (0_i32, 0_i32, 0_i32, 0_i32);
    if let Some(special) = planet.special {
        match special {
            PlanetSpecial::AncientArtifacts => sp_res += 2,
            PlanetSpecial::PreciousCore => sp_cred += 3,
            PlanetSpecial::LushBiosphere => sp_food += 2,
            PlanetSpecial::GravityAnomaly => sp_prod += 2,
            PlanetSpecial::OrbitalDebris => {
                sp_prod += 1;
                sp_res += 1;
            }
        }
    }

    let (mut tier_morale, mut tier_prod, mut tier_res, mut tier_cred) =
        (0_i32, 0_i32, 0_i32, 0_i32);
    if colony.goods_supplied {
        match colony.citizen_tier {
            CitizenTier::Pioneers => {}
            CitizenTier::Specialists => {
                tier_morale = 10;
                tier_cred = 2;
                tier_res = 2;
            }
            CitizenTier::Elite => {
                tier_morale = 20;
                tier_cred = 5;
                tier_res = 4;
                tier_prod = 2;
            }
        }
    }

    let mut edict_morale = 0_i32;
    let mut edict_prod_pct = 100_i32;
    let mut edict_res_pct = 100_i32;
    let mut edict_cred_pct = 100_i32;
    let mut edict_maint_pct = 100_i32;
    let mut edict_poll_halved = false;
    let mut edict_poll_add = 0_i32;
    let mut edict_food_flat = 0_i32;
    let mut edict_cred_flat = 0_i32;

    for &edict in &colony.active_edicts {
        match edict {
            ColonyEdict::WarEconomy => {
                edict_morale -= 15;
            }
            ColonyEdict::ResearchDrive => {
                edict_res_pct += 20;
                edict_maint_pct += 20;
            }
            ColonyEdict::FreeTradeZone => {
                edict_cred_pct += 25;
                edict_prod_pct -= 10;
            }
            ColonyEdict::EcoProtectionPact => {
                edict_poll_halved = true;
                edict_prod_pct -= 10;
            }
            ColonyEdict::MartialLaw => {
                edict_res_pct -= 15;
                edict_morale -= 10;
            }
            ColonyEdict::OvertimeShifts => {
                edict_prod_pct += 20;
                edict_morale -= 10;
                edict_poll_add += 2;
            }
            ColonyEdict::AgriculturalSubsidies => {
                edict_food_flat += 3;
                edict_cred_flat -= 3;
            }
            ColonyEdict::CulturalFestival => {
                edict_morale += 15;
                edict_cred_flat -= 4;
            }
        }
    }

    let maintenance = (b_maint * edict_maint_pct) / 100;
    let edict_maint_delta = maintenance - b_maint;

    let clamped_tax = i32::from(tax_rate.min(MAX_TAX_RATE));
    let base_morale_pct =
        (100 - clamped_tax + tier_morale + b_morale + edict_morale).clamp(40, 135);

    // --- Produktion ---
    let workers = colony.workers as i32;
    let prod_base = workers * base_prod_per_worker;
    let prod_trait = workers * (prod_per_worker - base_prod_per_worker);
    let prod_pre_morale = prod_base + prod_trait + b_prod + sp_prod + tier_prod;
    let prod_after_morale = (prod_pre_morale * base_morale_pct) / 100;
    let raw_production = (prod_after_morale * edict_prod_pct) / 100;

    let industrial_pollution = if raw_production > POLLUTION_TOLERANCE {
        (raw_production - POLLUTION_TOLERANCE) / 2
    } else {
        0
    };
    let mut pollution = (industrial_pollution + b_poll_delta + edict_poll_add).max(0);
    if edict_poll_halved {
        pollution /= 2;
    }
    let pollution_limit = pollution_limit_for_size(planet.size);
    let pollution_excess = (pollution - pollution_limit).max(0);
    let pollution_morale_penalty = (pollution_excess * 2).min(30);
    let pollution_food_penalty = (pollution_excess + 2) / 3;
    let morale_pct = (base_morale_pct - pollution_morale_penalty).clamp(40, 135);

    let production = (raw_production - pollution).max(0);
    let mut prod_bd = ResourceBreakdown::default();
    prod_bd.push(BreakdownLabel::Base, prod_base);
    prod_bd.push(BreakdownLabel::SpeciesTraits, prod_trait);
    prod_bd.push(BreakdownLabel::Buildings, b_prod);
    prod_bd.push(BreakdownLabel::PlanetSpecial, sp_prod);
    prod_bd.push(BreakdownLabel::CitizenTier, tier_prod);
    prod_bd.push(BreakdownLabel::Morale, prod_after_morale - prod_pre_morale);
    prod_bd.push(BreakdownLabel::Edicts, raw_production - prod_after_morale);
    prod_bd.push(BreakdownLabel::Pollution, production - raw_production);
    prod_bd.net = production;

    // --- Nahrung ---
    let food_base = (colony.farmers as i32) * food_per_farmer;
    let food_unclamped = food_base + b_food + sp_food + edict_food_flat - pollution_food_penalty;
    let food_produced = food_unclamped.max(0);
    let food_consumed = colony.population as i32;
    let food_net = food_produced - food_consumed;
    let effective_poll_food = food_produced - (food_base + b_food + sp_food + edict_food_flat);

    let mut food_bd = ResourceBreakdown::default();
    food_bd.push(BreakdownLabel::Base, food_base);
    food_bd.push(BreakdownLabel::Buildings, b_food);
    food_bd.push(BreakdownLabel::PlanetSpecial, sp_food);
    food_bd.push(BreakdownLabel::Edicts, edict_food_flat);
    food_bd.push(BreakdownLabel::Pollution, effective_poll_food);
    food_bd.push(BreakdownLabel::Consumption, -food_consumed);
    food_bd.net = food_net;

    // --- Forschung ---
    let scientists = colony.scientists as i32;
    let res_base = scientists * 3;
    let res_trait_per_sci = scientists * (research_per_scientist - 3);
    let res_pre_morale = res_base + res_trait_per_sci + b_res + sp_res + tier_res;
    let res_after_morale = (res_pre_morale * morale_pct) / 100;
    let res_after_edict = (res_after_morale * edict_res_pct) / 100;
    let creative_bonus = if modifiers.creative && res_after_edict > 0 {
        (res_after_edict * 15 + 99) / 100
    } else {
        0
    };
    let research = res_after_edict + creative_bonus;

    let mut res_bd = ResourceBreakdown::default();
    res_bd.push(BreakdownLabel::Base, res_base);
    res_bd.push(BreakdownLabel::SpeciesTraits, res_trait_per_sci);
    res_bd.push(BreakdownLabel::Buildings, b_res);
    res_bd.push(BreakdownLabel::PlanetSpecial, sp_res);
    res_bd.push(BreakdownLabel::CitizenTier, tier_res);
    res_bd.push(BreakdownLabel::Morale, res_after_morale - res_pre_morale);
    res_bd.push(BreakdownLabel::Edicts, res_after_edict - res_after_morale);
    res_bd.push(BreakdownLabel::SpeciesTraits, creative_bonus);
    res_bd.net = research;

    // --- Credits ---
    let front_endless = colony.build_queue.first().and_then(|item| match item.target {
        BuildTarget::Endless(project) => Some(project),
        _ => None,
    });
    let trade_goods = match front_endless {
        Some(EndlessProject::TradeGoods) => production,
        Some(EndlessProject::Housing) => 0,
        None if colony.build_queue.is_empty() => production / 2,
        None => 0,
    };
    let pop = colony.population as i32;
    let cred_base = pop * 2;
    let cred_trait = pop * (credits_per_pop - 2);
    let tax_credits = (pop * clamped_tax) / 10;
    let gross_credits =
        cred_base + cred_trait + tax_credits + trade_goods + b_cred + sp_cred + tier_cred + edict_cred_flat;
    let cred_after_edict_pct = (gross_credits * edict_cred_pct) / 100;
    let credits = cred_after_edict_pct - maintenance;

    let mut cred_bd = ResourceBreakdown::default();
    cred_bd.push(BreakdownLabel::Base, cred_base);
    cred_bd.push(BreakdownLabel::SpeciesTraits, cred_trait);
    cred_bd.push(BreakdownLabel::Taxes, tax_credits);
    cred_bd.push(BreakdownLabel::TradeGoods, trade_goods);
    cred_bd.push(BreakdownLabel::Buildings, b_cred);
    cred_bd.push(BreakdownLabel::PlanetSpecial, sp_cred);
    cred_bd.push(BreakdownLabel::CitizenTier, tier_cred);
    cred_bd.push(
        BreakdownLabel::Edicts,
        edict_cred_flat + (cred_after_edict_pct - gross_credits) - edict_maint_delta,
    );
    cred_bd.push(BreakdownLabel::BuildingMaintenance, -b_maint);
    cred_bd.net = credits;

    ColonyBreakdown {
        food: food_bd,
        production: prod_bd,
        research: res_bd,
        credits: cred_bd,
    }
}

/// Vollständige Kolonie-Aufschlüsselung inkl. System-Gefahren, Naturwundern und Gouverneur (M136).
#[must_use]
pub fn compute_colony_breakdown(
    state: &GameState,
    colony_id: ColonyId,
    db: &GameDatabase,
) -> Option<ColonyBreakdown> {
    let colony = state.colonies.iter().find(|c| c.id == colony_id)?;
    let planet = state.galaxy.planet(colony.planet_id)?;
    let (modifiers, tax_rate) = state
        .empire_by_id(colony.owner)
        .map(|e| (e.effective_modifiers(), e.tax_rate))
        .unwrap_or_default();

    let mut bd = compute_colony_economy_breakdown(colony, planet, db, &modifiers, tax_rate);

    if let Some(sys) = state.galaxy.system(colony.system_id) {
        if sys.hazard == Some(SystemHazard::BlackHole) {
            bd.research.push(BreakdownLabel::BlackHole, 4);
            bd.research.net += 4;
        }
        if let Some(wonder) = sys.wonder {
            let (w_food, w_prod, w_res, w_cred, _w_energy, _w_morale) = wonder.colony_bonuses();
            bd.food.push(BreakdownLabel::SystemWonder, w_food);
            bd.food.net += w_food;
            bd.production.push(BreakdownLabel::SystemWonder, w_prod);
            bd.production.net += w_prod;
            bd.research.push(BreakdownLabel::SystemWonder, w_res);
            bd.research.net += w_res;
            bd.credits.push(BreakdownLabel::SystemWonder, w_cred);
            bd.credits.net += w_cred;
        }
    }

    if colony.owner == state.empire.id {
        if let Some(gov) = state
            .hired_leaders
            .iter()
            .find(|l| l.assignment == LeaderAssignment::Colony(colony_id))
        {
            let gp = gov.effective_production();
            let gr = gov.effective_research();
            let gc = gov.effective_credits();
            bd.production.push(BreakdownLabel::Governor, gp);
            bd.production.net += gp;
            bd.research.push(BreakdownLabel::Governor, gr);
            bd.research.net += gr;
            bd.credits.push(BreakdownLabel::Governor, gc);
            bd.credits.net += gc;
        }
    }

    Some(bd)
}

/// Vollständige Imperiums-Aufschlüsselung passend zu `GameState::empire_income` (M136).
#[must_use]
pub fn compute_empire_breakdown(state: &GameState, db: &GameDatabase) -> EmpireBreakdown {
    let mut credits = ResourceBreakdown::default();
    let mut research = ResourceBreakdown::default();
    let mut food = ResourceBreakdown::default();
    let mut production = ResourceBreakdown::default();

    let modifiers = state.empire.effective_modifiers();
    let tax_rate = state.empire.tax_rate;

    for colony in &state.colonies {
        if colony.owner != state.empire.id {
            continue;
        }
        if let Some(planet) = state.galaxy.planet(colony.planet_id) {
            let c_bd = compute_colony_economy_breakdown(colony, planet, db, &modifiers, tax_rate);
            for entry in c_bd.credits.entries {
                credits.push(entry.label, entry.amount);
            }
            credits.net += c_bd.credits.net;

            for entry in c_bd.research.entries {
                research.push(entry.label, entry.amount);
            }
            research.net += c_bd.research.net;

            for entry in c_bd.food.entries {
                food.push(entry.label, entry.amount);
            }
            food.net += c_bd.food.net;

            for entry in c_bd.production.entries {
                production.push(entry.label, entry.amount);
            }
            production.net += c_bd.production.net;
        }
    }

    let trade_agreements: i32 = state
        .relations
        .iter()
        .filter(|r| r.stance.has_trade_bonus())
        .map(|_| TRADE_AGREEMENT_CREDITS_BONUS)
        .sum();
    credits.push(BreakdownLabel::TradeAgreements, trade_agreements);
    credits.net += trade_agreements;

    let mut leader_upkeep = 0_i32;
    let mut gov_credits = 0_i32;
    let mut gov_research = 0_i32;
    let mut council_credits = 0_i32;
    let mut council_research = 0_i32;
    for leader in &state.hired_leaders {
        leader_upkeep += leader.upkeep;
        if let LeaderAssignment::Colony(cid) = leader.assignment {
            if state
                .colonies
                .iter()
                .any(|c| c.id == cid && c.owner == state.empire.id)
            {
                gov_credits += leader.effective_credits();
                gov_research += leader.effective_research();
            }
        }
        let (c_cr, c_rp, _) = leader.council_bonuses();
        council_credits += c_cr;
        council_research += c_rp;
    }
    credits.push(BreakdownLabel::Governor, gov_credits);
    credits.push(BreakdownLabel::Council, council_credits);
    credits.push(BreakdownLabel::LeaderUpkeep, -leader_upkeep);
    credits.net += gov_credits + council_credits - leader_upkeep;

    research.push(BreakdownLabel::Governor, gov_research);
    research.push(BreakdownLabel::Council, council_research);
    research.net += gov_research + council_research;

    let spy_upkeep = (state.espionage.total_spies() as i32) * SPY_UPKEEP;
    credits.push(BreakdownLabel::SpyUpkeep, -spy_upkeep);
    credits.net -= spy_upkeep;

    let mut mega_credits = 0_i32;
    let mut mega_research = 0_i32;
    for inst in state.megastructures.values() {
        if inst.owner == state.empire.id {
            let (cr, rp) = inst.current_yields(db);
            mega_credits += cr;
            mega_research += rp;
        }
    }
    credits.push(BreakdownLabel::Megastructures, mega_credits);
    credits.net += mega_credits;
    research.push(BreakdownLabel::Megastructures, mega_research);
    research.net += mega_research;

    let trade_routes = state.market.trade_route_credits_per_turn();
    credits.push(BreakdownLabel::TradeRoutes, trade_routes);
    credits.net += trade_routes;

    let empire_edict_upkeep = state.empire.edict_upkeep();
    credits.push(BreakdownLabel::EmpireEdicts, -empire_edict_upkeep);
    credits.net -= empire_edict_upkeep;

    EmpireBreakdown {
        credits,
        research,
        food,
        production,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GameCommand, GameEngine};

    #[test]
    fn m136_colony_breakdown_matches_colony_yields_exactly() {
        let mut engine = GameEngine::new(42).expect("engine");
        let colony_id = engine.state().colonies[0].id;

        // Ausgangszustand prüfen
        let y0 = engine.colony_yields(colony_id).expect("yields");
        let b0 = engine.colony_breakdown(colony_id).expect("breakdown");
        assert_eq!(b0.food.sum(), b0.food.net);
        assert_eq!(b0.food.net, y0.food_net);
        assert_eq!(b0.production.sum(), b0.production.net);
        assert_eq!(b0.production.net, y0.production);
        assert_eq!(b0.research.sum(), b0.research.net);
        assert_eq!(b0.research.net, y0.research);
        assert_eq!(b0.credits.sum(), b0.credits.net);
        assert_eq!(b0.credits.net, y0.credits);

        // Steuern erhöhen + Gebäude + Edikt aktivieren und erneut exakt abgleichen
        engine
            .execute(GameCommand::SetTaxRate { rate: 30 })
            .expect("tax");
        engine
            .execute(GameCommand::ToggleColonyEdict {
                colony_id,
                edict: ColonyEdict::ResearchDrive,
            })
            .expect("edict");
        for _ in 0..5 {
            engine.execute(GameCommand::EndTurn).expect("turn");
        }
        engine
            .execute(GameCommand::ToggleColonyEdict {
                colony_id,
                edict: ColonyEdict::AgriculturalSubsidies,
            })
            .expect("edict2");

        let y1 = engine.colony_yields(colony_id).expect("yields after");
        let b1 = engine.colony_breakdown(colony_id).expect("breakdown after");
        assert_eq!(b1.food.sum(), y1.food_net);
        assert_eq!(b1.production.sum(), y1.production);
        assert_eq!(b1.research.sum(), y1.research);
        assert_eq!(b1.credits.sum(), y1.credits);
    }

    #[test]
    fn m136_empire_breakdown_matches_empire_income_exactly() {
        let mut engine = GameEngine::new(99).expect("engine");
        engine
            .execute(GameCommand::SetTaxRate { rate: 20 })
            .expect("tax");

        for _ in 0..3 {
            let inc = engine.empire_income();
            let bd = engine.empire_breakdown();
            assert_eq!(bd.credits.sum(), bd.credits.net);
            assert_eq!(bd.credits.net, inc.credits_per_turn);
            assert_eq!(bd.research.sum(), bd.research.net);
            assert_eq!(bd.research.net, inc.research_per_turn);
            assert_eq!(bd.food.sum(), bd.food.net);
            assert_eq!(bd.production.sum(), bd.production.net);
            engine.execute(GameCommand::EndTurn).expect("turn");
        }
    }
}
