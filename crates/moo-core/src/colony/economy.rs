use super::*;

impl Colony {
    /// Erzeugt die Start-Heimatkolonie auf dem angegebenen Planeten.
    #[must_use]
    pub fn new_home(
        id: ColonyId,
        system_id: SystemId,
        planet: &Planet,
        owner: EmpireId,
    ) -> Self {
        let max_population = max_population_for_size(planet.size).max(HOME_START_POPULATION);
        let population = HOME_START_POPULATION.min(max_population);

        // Bei Terran (2 Nahrung/Bauer) liefern 4 Bauern 8 Nahrung -> +2 Überschuss für direktes Wachstum.
        let farmers = (population * 2 / 3).max(1);
        let remaining = population.saturating_sub(farmers);
        let workers = remaining.div_ceil(2);
        let scientists = remaining.saturating_sub(workers);

        Self {
            id,
            system_id,
            planet_id: planet.id,
            owner,
            population,
            max_population,
            growth_progress: 0,
            farmers,
            workers,
            scientists,
            buildings: Vec::new(),
            build_queue: Vec::new(),
            auto_build: ColonyAutoBuild::Manual,
            rally_point: None,
            citizen_tier: CitizenTier::Pioneers,
            goods_supplied: false,
            is_ecopolis: false,
            active_edicts: BTreeSet::new(),
            edict_cooldown_until: 0,
        }
    }

    /// Erzeugt eine neu gegründete Kolonie (Außenposten mit Startbevölkerung 2).
    #[must_use]
    pub fn new_outpost(
        id: ColonyId,
        system_id: SystemId,
        planet: &Planet,
        owner: EmpireId,
    ) -> Self {
        let max_population = max_population_for_size(planet.size).max(2);
        let population = 2_u32.min(max_population);
        let farmers = 1_u32.min(population);
        let workers = population.saturating_sub(farmers);

        Self {
            id,
            system_id,
            planet_id: planet.id,
            owner,
            population,
            max_population,
            growth_progress: 0,
            farmers,
            workers,
            scientists: 0,
            buildings: Vec::new(),
            build_queue: Vec::new(),
            auto_build: ColonyAutoBuild::Manual,
            rally_point: None,
            citizen_tier: CitizenTier::Pioneers,
            goods_supplied: false,
            is_ecopolis: false,
            active_edicts: BTreeSet::new(),
            edict_cooldown_until: 0,
        }
    }

    /// Wendet einen Spezies-Bonus auf die maximale Bevölkerung an (mindestens 1).
    pub fn apply_max_pop_bonus(&mut self, bonus: i32) {
        let adjusted = (self.max_population as i32 + bonus).max(1) as u32;
        self.max_population = adjusted;
    }

    /// Berechnet die Pro-Runde-Erträge dieser Kolonie anhand von Planet und gebauten Strukturen.
    #[must_use]
    pub fn yields(&self, planet: &Planet, db: &GameDatabase) -> ColonyYields {
        self.yields_with_modifiers(planet, db, &RaceModifiers::default())
    }

    /// Berechnet die Pro-Runde-Erträge dieser Kolonie inkl. Spezies-Modifikatoren.
    #[must_use]
    pub fn yields_with_modifiers(
        &self,
        planet: &Planet,
        db: &GameDatabase,
        modifiers: &RaceModifiers,
    ) -> ColonyYields {
        self.yields_with_economy(planet, db, modifiers, 0)
    }

    /// Berechnet die Pro-Runde-Erträge inkl. Spezies-Modifikatoren, Steuersatz, Moral und Verschmutzung.
    #[must_use]
    pub fn yields_with_economy(
        &self,
        planet: &Planet,
        db: &GameDatabase,
        modifiers: &RaceModifiers,
        tax_rate: u8,
    ) -> ColonyYields {
        let food_per_farmer = food_per_farmer_for_biome(planet.biome);
        let prod_per_worker =
            (production_per_worker_for_minerals(planet.minerals) + modifiers.production_per_worker_bonus)
                .max(1);
        let research_per_scientist = (3 + modifiers.research_per_scientist_bonus).max(1);
        let credits_per_pop = (2 + modifiers.credits_per_pop_bonus).max(1);

        // M114: Energie-Bilanz zuerst ermitteln, da High-Tech-Gebäude bei Defizit mit 50 % arbeiten.
        let mut energy_produced = BASE_COLONY_ENERGY;
        let mut energy_consumed = 0;
        for building_id in &self.buildings {
            if let Some(def) = db.building(building_id) {
                energy_produced += def.energy_output;
                energy_consumed += def.energy_upkeep;
            }
        }
        let energy_net = energy_produced - energy_consumed;
        let energy_deficit = energy_net < 0;

        let mut food_bonus = 0;
        let mut production_bonus = 0;
        let mut research_bonus = 0;
        let mut credits_bonus = 0;
        let mut maintenance = 0;
        let mut building_pollution_delta = 0;
        let mut building_morale_bonus = 0;
        let mut ship_build_bonus_pct = 0;
        let mut defense_bonus = 0;

        for building_id in &self.buildings {
            if let Some(def) = db.building(building_id) {
                let scale = |val: i32| -> i32 {
                    if energy_deficit && def.energy_upkeep > 0 {
                        val / 2
                    } else {
                        val
                    }
                };
                food_bonus += scale(def.food_bonus);
                production_bonus += scale(def.production_bonus);
                research_bonus += scale(def.research_bonus);
                credits_bonus += scale(def.credits_bonus);
                building_morale_bonus += scale(def.morale_bonus);
                ship_build_bonus_pct += scale(def.ship_build_bonus_pct);
                defense_bonus += scale(def.defense_bonus);
                // Verschmutzungs-Reduktion (negativ) leidet bei Energiedefizit, Schmutz-Ausstoß bleibt voll.
                building_pollution_delta += if def.pollution_delta < 0 {
                    scale(def.pollution_delta)
                } else {
                    def.pollution_delta
                };
                maintenance += def.maintenance;
            }
        }

        // M57: Einzigartige Planeten-Besonderheiten auf Erträge anrechnen.
        if let Some(special) = planet.special {
            match special {
                PlanetSpecial::AncientArtifacts => research_bonus += 2,
                PlanetSpecial::PreciousCore => credits_bonus += 3,
                PlanetSpecial::LushBiosphere => food_bonus += 2,
                PlanetSpecial::GravityAnomaly => production_bonus += 2,
                PlanetSpecial::OrbitalDebris => {
                    production_bonus += 1;
                    research_bonus += 1;
                }
            }
        }

        // M62: Boni durch versorgte Bevölkerungsstufen (Spezialisten / Elite).
        let mut tier_morale_bonus = 0_i32;
        if self.goods_supplied {
            match self.citizen_tier {
                CitizenTier::Pioneers => {}
                CitizenTier::Specialists => {
                    tier_morale_bonus = 10;
                    credits_bonus += 2;
                    research_bonus += 2;
                }
                CitizenTier::Elite => {
                    tier_morale_bonus = 20;
                    credits_bonus += 5;
                    research_bonus += 4;
                    production_bonus += 2;
                }
            }
        }

        // M117: Lokale Kolonie-Edikte (klare Vor- und Nachteile)
        let mut edict_morale = 0_i32;
        let mut edict_prod_pct = 100_i32;
        let mut edict_res_pct = 100_i32;
        let mut edict_cred_pct = 100_i32;
        let mut edict_maint_pct = 100_i32;
        let mut edict_poll_halved = false;
        let mut edict_poll_add = 0_i32;
        for &edict in &self.active_edicts {
            match edict {
                ColonyEdict::WarEconomy => {
                    ship_build_bonus_pct += 25;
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
                    defense_bonus += 20;
                    edict_res_pct -= 15;
                    edict_morale -= 10;
                }
                ColonyEdict::OvertimeShifts => {
                    edict_prod_pct += 20;
                    edict_morale -= 10;
                    edict_poll_add += 2;
                }
                ColonyEdict::AgriculturalSubsidies => {
                    food_bonus += 3;
                    credits_bonus -= 3;
                }
                ColonyEdict::CulturalFestival => {
                    edict_morale += 15;
                    credits_bonus -= 4;
                }
            }
        }
        maintenance = (maintenance * edict_maint_pct) / 100;

        let clamped_tax = i32::from(tax_rate.min(MAX_TAX_RATE));
        let base_morale_pct =
            (100 - clamped_tax + tier_morale_bonus + building_morale_bonus + edict_morale)
                .clamp(40, 135);

        let raw_production =
            ((((self.workers as i32) * prod_per_worker + production_bonus) * base_morale_pct) / 100
                * edict_prod_pct)
                / 100;
        let industrial_pollution = if raw_production > POLLUTION_TOLERANCE {
            (raw_production - POLLUTION_TOLERANCE) / 2
        } else {
            0
        };
        let mut pollution = (industrial_pollution + building_pollution_delta + edict_poll_add).max(0);
        if edict_poll_halved {
            pollution /= 2;
        }
        let pollution_limit = pollution_limit_for_size(planet.size);
        let pollution_excess = (pollution - pollution_limit).max(0);
        let pollution_morale_penalty = (pollution_excess * 2).min(30);
        let pollution_food_penalty = (pollution_excess + 2) / 3;
        let morale_pct = (base_morale_pct - pollution_morale_penalty).clamp(40, 135);

        let food_produced =
            ((self.farmers as i32) * food_per_farmer + food_bonus - pollution_food_penalty).max(0);
        let food_consumed = self.population as i32;
        let food_net = food_produced - food_consumed;
        let production = (raw_production - pollution).max(0);

        let mut research =
            ((((self.scientists as i32) * research_per_scientist + research_bonus) * morale_pct)
                / 100
                * edict_res_pct)
                / 100;
        if modifiers.creative && research > 0 {
            research += (research * 15 + 99) / 100;
        }

        let front_endless = self.build_queue.first().and_then(|item| match item.target {
            BuildTarget::Endless(project) => Some(project),
            _ => None,
        });

        let trade_goods = match front_endless {
            Some(EndlessProject::TradeGoods) => production,
            Some(EndlessProject::Housing) => 0,
            None if self.build_queue.is_empty() => production / 2,
            None => 0,
        };
        let housing_growth_bonus = if front_endless == Some(EndlessProject::Housing) {
            (production / 2).max(0)
        } else {
            0
        };
        let tax_credits = ((self.population as i32) * clamped_tax) / 10;
        let gross_credits = (self.population as i32) * credits_per_pop
            + tax_credits
            + trade_goods
            + credits_bonus;
        let credits = (gross_credits * edict_cred_pct) / 100 - maintenance;

        ColonyYields {
            food_produced,
            food_consumed,
            food_net,
            production,
            pollution,
            pollution_limit,
            pollution_excess,
            energy_produced,
            energy_consumed,
            energy_net,
            energy_deficit,
            research,
            maintenance,
            credits,
            morale_pct,
            housing_growth_bonus,
            ship_build_bonus_pct,
            defense_bonus,
        }
    }

    /// Verarbeitet die Bauqueue mit der verfügbaren Produktion einer Runde und liefert
    /// alle in dieser Runde fertiggestellten Bauaufträge (Gebäude & Schiffe) zurück.
    pub fn advance_build_queue(
        &mut self,
        production: i32,
        db: &GameDatabase,
        ship_designs: &[ShipDesign],
    ) -> Vec<BuildTarget> {
        let mut completed = Vec::new();
        if production <= 0 || self.build_queue.is_empty() {
            return completed;
        }

        let ship_build_bonus_pct: i32 = self
            .buildings
            .iter()
            .filter_map(|id| db.building(id))
            .map(|b| b.ship_build_bonus_pct)
            .sum();

        let mut remaining_production = production;
        while remaining_production > 0 {
            let Some(front) = self.build_queue.first_mut() else {
                break;
            };
            let is_ship = matches!(&front.target, BuildTarget::Ship(_));
            let cost = match &front.target {
                BuildTarget::Building(id) => db.building(id).map(|b| b.cost),
                BuildTarget::Ship(id) => ship_designs.iter().find(|d| d.id == *id).map(|d| d.cost),
                BuildTarget::Freighter => Some(FREIGHTER_BUILD_COST),
                BuildTarget::Terraform => Some(TERRAFORM_BUILD_COST),
                BuildTarget::Endless(_) => break,
            };
            let Some(item_cost) = cost else {
                self.build_queue.remove(0);
                continue;
            };

            let effective_prod = if is_ship && ship_build_bonus_pct > 0 {
                (remaining_production * (100 + ship_build_bonus_pct)) / 100
            } else {
                remaining_production
            };

            let needed = (item_cost - front.progress).max(0);
            if effective_prod >= needed {
                let consumed_base = if is_ship && ship_build_bonus_pct > 0 {
                    (needed * 100 + 99 + ship_build_bonus_pct) / (100 + ship_build_bonus_pct)
                } else {
                    needed
                };
                remaining_production = (remaining_production - consumed_base).max(0);
                let done = self.build_queue.remove(0);
                if let BuildTarget::Building(ref building_id) = done.target {
                    self.buildings.push(building_id.clone());
                }
                completed.push(done.target);
            } else {
                front.progress += effective_prod;
                remaining_production = 0;
            }
        }

        completed
    }

    /// Wendet das Bevölkerungswachstum für eine Runde an und gibt `Some(new_pop)` zurück,
    /// falls sich die Bevölkerung verändert hat.
    pub fn advance_population(&mut self, food_net: i32) -> Option<u32> {
        self.advance_population_with_modifiers(food_net, &RaceModifiers::default())
    }

    /// Wendet das Bevölkerungswachstum inkl. Spezies-Wachstumsbonus an.
    pub fn advance_population_with_modifiers(
        &mut self,
        food_net: i32,
        modifiers: &RaceModifiers,
    ) -> Option<u32> {
        if food_net > 0 {
            if self.population >= self.max_population {
                self.growth_progress = 0;
                return None;
            }
            let base_growth = food_net * 5;
            let scaled_growth = ((base_growth * (100 + modifiers.growth_bonus_pct).max(20)) / 100)
                .max(1);
            self.growth_progress += scaled_growth;
            if self.growth_progress >= GROWTH_THRESHOLD {
                self.growth_progress -= GROWTH_THRESHOLD;
                self.population += 1;
                self.workers += 1;
                if self.population >= self.max_population {
                    self.growth_progress = 0;
                }
                return Some(self.population);
            }
        } else if food_net < 0 {
            self.growth_progress += food_net * 5;
            if self.growth_progress <= STARVATION_THRESHOLD && self.population > 1 {
                self.growth_progress = 0;
                self.population -= 1;
                if self.scientists > 0 {
                    self.scientists -= 1;
                } else if self.workers > 0 {
                    self.workers -= 1;
                } else if self.farmers > 0 {
                    self.farmers -= 1;
                }
                return Some(self.population);
            }
        }
        None
    }
    /// Wählt deterministisch das nächste Gebäude für den Auto-Verwalter (M41).
    #[must_use]
    pub fn pick_auto_build_building(
        &self,
        unlocked_techs: &std::collections::BTreeSet<crate::data::TechId>,
        db: &GameDatabase,
    ) -> Option<BuildingId> {
        if self.auto_build == ColonyAutoBuild::Manual {
            return None;
        }
        let mut best: Option<(i32, i32, &BuildingId)> = None;
        for b in &db.buildings {
            if self.buildings.contains(&b.id) {
                continue;
            }
            let already_queued = self
                .build_queue
                .iter()
                .any(|q| matches!(&q.target, BuildTarget::Building(id) if id == &b.id));
            if already_queued {
                continue;
            }
            if let Some(req) = &b.required_tech {
                if !unlocked_techs.contains(req) {
                    continue;
                }
            }
            let score = match self.auto_build {
                ColonyAutoBuild::Manual => continue,
                ColonyAutoBuild::Research => {
                    b.research_bonus * 12 + b.production_bonus * 2 - b.cost / 25
                }
                ColonyAutoBuild::Industry => {
                    b.production_bonus * 12 + b.food_bonus * 2 - b.cost / 25
                }
                ColonyAutoBuild::Growth => b.food_bonus * 12 + b.production_bonus * 2 - b.cost / 25,
                ColonyAutoBuild::Balanced => {
                    (b.food_bonus + b.production_bonus + b.research_bonus + b.credits_bonus) * 6
                        - b.cost / 20
                }
            };
            let is_better = match best {
                None => true,
                Some((best_score, best_cost, best_id)) => {
                    score > best_score
                        || (score == best_score
                            && (b.cost < best_cost
                                || (b.cost == best_cost && b.id.as_str() < best_id.as_str())))
                }
            };
            if is_better {
                best = Some((score, b.cost, &b.id));
            }
        }
        best.map(|(_, _, id)| id.clone())
    }
}

/// Liefert die nächste verbesserte Biom-Stufe für Planeten-Terraforming (M43).
#[must_use]
pub const fn next_terraform_biome(biome: Biome) -> Option<Biome> {
    match biome {
        Biome::Radiated | Biome::Toxic => Some(Biome::Barren),
        Biome::Barren => Some(Biome::Desert),
        Biome::Desert => Some(Biome::Arid),
        Biome::Arid => Some(Biome::Tundra),
        Biome::Tundra => Some(Biome::Swamp),
        Biome::Swamp | Biome::Ocean => Some(Biome::Terran),
        Biome::Terran => Some(Biome::Gaia),
        Biome::Gaia => None,
    }
}

/// Maximale Bevölkerungskapazität abhängig von der Planetengröße.
#[must_use]
pub const fn max_population_for_size(size: PlanetSize) -> u32 {
    match size {
        PlanetSize::Tiny => 4,
        PlanetSize::Small => 8,
        PlanetSize::Medium => 12,
        PlanetSize::Large => 16,
        PlanetSize::Huge => 20,
    }
}

/// Nahrungsertrag pro Bauer abhängig vom Planetenbiom.
#[must_use]
pub const fn food_per_farmer_for_biome(biome: Biome) -> i32 {
    match biome {
        Biome::Gaia => 3,
        Biome::Terran | Biome::Ocean | Biome::Swamp => 2,
        Biome::Arid | Biome::Tundra => 1,
        Biome::Barren | Biome::Desert | Biome::Toxic | Biome::Radiated => 0,
    }
}

/// Produktionsertrag pro Arbeiter abhängig vom Mineralienreichtum.
#[must_use]
pub const fn production_per_worker_for_minerals(minerals: MineralRichness) -> i32 {
    match minerals {
        MineralRichness::UltraPoor => 1,
        MineralRichness::Poor => 2,
        MineralRichness::Abundant => 3,
        MineralRichness::Rich => 4,
        MineralRichness::UltraRich => 5,
    }
}

