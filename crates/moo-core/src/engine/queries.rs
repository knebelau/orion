use crate::*;

impl GameEngine {
    /// Berechnet die Pro-Runde-Erträge einer Kolonie.
    #[must_use]
    pub fn colony_yields(&self, colony_id: ColonyId) -> Option<ColonyYields> {
        self.state.colony_yields(colony_id, &self.db)
    }

    /// Liefert die aufgeschlüsselte Ressourcen-Bilanz einer Kolonie (M136).
    #[must_use]
    pub fn colony_breakdown(&self, colony_id: ColonyId) -> Option<ColonyBreakdown> {
        compute_colony_breakdown(&self.state, colony_id, &self.db)
    }

    /// Liefert die aufgeschlüsselte Ressourcen-Bilanz des Spieler-Imperiums (M136).
    #[must_use]
    pub fn empire_breakdown(&self) -> EmpireBreakdown {
        compute_empire_breakdown(&self.state, &self.db)
    }

    /// Liefert alle Kolonie-IDs des Spieler-Imperiums in stabiler Reihenfolge.
    #[must_use]
    pub fn player_colony_ids(&self) -> Vec<ColonyId> {
        let player_id = self.state.empire.id;
        self.state
            .colonies
            .iter()
            .filter(|c| c.owner == player_id)
            .map(|c| c.id)
            .collect()
    }

    /// Liefert eine vollständige Lese-Übersicht für den dedizierten Planeten-Screen.
    #[must_use]
    pub fn colony_overview(&self, colony_id: ColonyId) -> Option<ColonyOverview> {
        let colony = self.state.colonies.iter().find(|c| c.id == colony_id)?;
        let system = self.state.galaxy.system(colony.system_id)?;
        let planet = system.planets.iter().find(|p| p.id == colony.planet_id)?;
        let yields = self.state.colony_yields(colony_id, &self.db)?;
        Some(ColonyOverview {
            colony_id: colony.id,
            system_id: system.id,
            system_name: system.name.clone(),
            planet_id: planet.id,
            planet_name: planet.name.clone(),
            orbit_index: planet.orbit_index,
            biome: planet.biome,
            size: planet.size,
            minerals: planet.minerals,
            special: planet.special,
            deposit: planet.deposit,
            citizen_tier: colony.citizen_tier,
            goods_supplied: colony.goods_supplied,
            yields,
        })
    }

    /// Berechnet das aggregierte Einkommen des Spieler-Imperiums.
    #[must_use]
    pub fn empire_income(&self) -> EmpireIncome {
        self.state.empire_income(&self.db)
    }

    /// Liefert alle offenen Pflicht- und Hinweis-Aktionen für den Spieler (M129).
    #[must_use]
    pub fn turn_reminders(&self) -> Vec<TurnReminder> {
        collect_turn_reminders(&self.state, &self.db, self.state.empire.id)
    }

    /// Erzeugt einen Read-Only-Snapshot aller eigenen Kolonien samt Gesamtsummen für das Empire Ledger (M128).
    #[must_use]
    pub fn empire_ledger(&self) -> EmpireLedgerSnapshot {
        let player_id = self.state.empire.id;
        let mut rows = Vec::new();
        let mut totals = EmpireLedgerTotals::default();
        let mut morale_sum: i64 = 0;

        for colony in &self.state.colonies {
            if colony.owner != player_id {
                continue;
            }
            let Some(system) = self.state.galaxy.system(colony.system_id) else {
                continue;
            };
            let Some(planet) = system.planets.iter().find(|p| p.id == colony.planet_id) else {
                continue;
            };
            let Some(yields) = self.state.colony_yields(colony.id, &self.db) else {
                continue;
            };

            let current_build = colony.build_queue.first().map(|item| item.target.clone());
            let current_build_turns_left = colony.build_queue.first().and_then(|item| {
                let cost = match &item.target {
                    BuildTarget::Building(id) => self.db.building(id).map(|b| b.cost),
                    BuildTarget::Ship(id) => self
                        .state
                        .ship_designs
                        .iter()
                        .find(|d| d.id == *id)
                        .map(|d| d.cost),
                    BuildTarget::Freighter => Some(FREIGHTER_BUILD_COST),
                    BuildTarget::Terraform => Some(TERRAFORM_BUILD_COST),
                    BuildTarget::Endless(_) => None,
                }?;
                let eff_prod = if matches!(item.target, BuildTarget::Ship(_))
                    && yields.ship_build_bonus_pct > 0
                {
                    (yields.production * (100 + yields.ship_build_bonus_pct)) / 100
                } else {
                    yields.production
                };
                if eff_prod <= 0 {
                    return None;
                }
                let remaining = (cost - item.progress).max(0);
                Some(((remaining + eff_prod - 1) / eff_prod).max(1) as u32)
            });

            let row = EmpireLedgerRow {
                colony_id: colony.id,
                system_id: system.id,
                system_name: system.name.clone(),
                planet_id: planet.id,
                planet_name: planet.name.clone(),
                biome: planet.biome,
                population: colony.population,
                max_population: colony.max_population,
                food_net: yields.food_net,
                production: yields.production,
                research: yields.research,
                credits: yields.credits,
                energy_net: yields.energy_net,
                energy_deficit: yields.energy_deficit,
                pollution: yields.pollution,
                pollution_limit: yields.pollution_limit,
                pollution_excess: yields.pollution_excess,
                morale_pct: yields.morale_pct,
                current_build,
                current_build_turns_left,
                build_queue_len: colony.build_queue.len(),
                governor_focus: colony.auto_build,
            };

            totals.colony_count += 1;
            totals.total_population += row.population;
            totals.total_max_population += row.max_population;
            totals.total_food_net += row.food_net;
            totals.total_production += row.production;
            totals.total_research += row.research;
            totals.total_credits += row.credits;
            totals.total_energy_net += row.energy_net;
            totals.total_pollution += row.pollution;
            morale_sum += i64::from(row.morale_pct);
            if row.is_build_idle() {
                totals.idle_colonies += 1;
            }
            if row.warning_count() > 0 {
                totals.warning_colonies += 1;
            }
            rows.push(row);
        }

        if totals.colony_count > 0 {
            totals.avg_morale_pct = (morale_sum / totals.colony_count as i64) as i32;
        }

        EmpireLedgerSnapshot { rows, totals }
    }

    /// Liefert alle für eine Kolonie aktuell baubaren Gebäude (noch nicht gebaut,
    /// nicht in der Bauqueue, ohne unerreichte Tech-Voraussetzung und unter Einhaltung
    /// von `unique_per_empire` / `unique_per_galaxy`).
    #[must_use]
    pub fn available_buildings_for_colony(&self, colony_id: ColonyId) -> Vec<&BuildingDef> {
        let Some(colony) = self.state.colonies.iter().find(|c| c.id == colony_id) else {
            return Vec::new();
        };
        let owner = colony.owner;

        self.db
            .buildings
            .iter()
            .filter(|def| {
                if !def
                    .required_tech
                    .as_ref()
                    .is_none_or(|req| self.state.empire.research.is_unlocked(req))
                {
                    return false;
                }
                if colony.buildings.contains(&def.id)
                    || colony
                        .build_queue
                        .iter()
                        .any(|q| matches!(&q.target, BuildTarget::Building(id) if id == &def.id))
                {
                    return false;
                }
                if def.unique_per_empire && self.empire_has_or_queues_building(owner, &def.id) {
                    return false;
                }
                if def.unique_per_galaxy && self.galaxy_has_or_queues_building(&def.id) {
                    return false;
                }
                true
            })
            .collect()
    }

    pub(super) fn empire_has_or_queues_building(&self, empire_id: EmpireId, building_id: &BuildingId) -> bool {
        self.state.colonies.iter().any(|c| {
            c.owner == empire_id
                && (c.buildings.contains(building_id)
                    || c.build_queue
                        .iter()
                        .any(|q| matches!(&q.target, BuildTarget::Building(id) if id == building_id)))
        })
    }

    pub(super) fn galaxy_has_or_queues_building(&self, building_id: &BuildingId) -> bool {
        self.state.colonies.iter().any(|c| {
            c.buildings.contains(building_id)
                || c.build_queue
                    .iter()
                    .any(|q| matches!(&q.target, BuildTarget::Building(id) if id == building_id))
        })
    }

    /// Liefert alle für das Imperium freigeschalteten Schiffsrümpfe.
    #[must_use]
    pub fn unlocked_hulls(&self) -> Vec<&HullDef> {
        self.db
            .hulls
            .iter()
            .filter(|h| {
                h.required_tech
                    .as_ref()
                    .is_none_or(|req| self.state.empire.research.is_unlocked(req))
            })
            .collect()
    }

    /// Liefert alle für das Imperium freigeschalteten Schiffswaffen.
    #[must_use]
    pub fn unlocked_weapons(&self) -> Vec<&WeaponDef> {
        self.db
            .weapons
            .iter()
            .filter(|w| {
                w.required_tech
                    .as_ref()
                    .is_none_or(|req| self.state.empire.research.is_unlocked(req))
            })
            .collect()
    }

    /// Liefert alle für das Imperium freigeschalteten Schiffs-Subsysteme.
    #[must_use]
    pub fn unlocked_systems(&self) -> Vec<&ShipSystemDef> {
        self.db
            .systems
            .iter()
            .filter(|s| {
                s.required_tech
                    .as_ref()
                    .is_none_or(|req| self.state.empire.research.is_unlocked(req))
            })
            .collect()
    }

    /// Berechnet eine Live-Vorschau für den Schiffsdesigner im UI.
    #[must_use]
    pub fn preview_ship_design(
        &self,
        name: &str,
        hull_id: &HullId,
        weapons: &[WeaponId],
        systems: &[ShipSystemId],
    ) -> Option<ShipDesignPreview> {
        fleet::preview_ship_design(
            name,
            hull_id,
            weapons,
            systems,
            &self.state.empire.research,
            &self.db,
        )
    }

    /// Berechnet die Refit-Kosten in Credits für ein Schiff und ein Ziel-Design (gleicher Rumpf).
    #[must_use]
    pub fn refit_cost_for_ship(
        &self,
        fleet_id: FleetId,
        ship_id: ShipId,
        new_design_id: ShipDesignId,
    ) -> Option<i32> {
        let fleet = self.state.fleet(fleet_id)?;
        let ship = fleet.ships.iter().find(|s| s.id == ship_id)?;
        let new_design = self.state.ship_design(new_design_id)?;
        if ship.hull_id != new_design.hull_id {
            return None;
        }
        let old_cost = ship
            .design_id
            .and_then(|id| self.state.ship_design(id))
            .map(|d| d.cost)
            .or_else(|| self.db.hull(&ship.hull_id).map(|h| h.cost))
            .unwrap_or(0);
        Some(calculate_refit_cost(old_cost, new_design.cost))
    }

    /// Liefert den aktuellen Forschungsstatus einer Technologie.
    #[must_use]
    pub fn tech_status(&self, tech_id: &TechId) -> Option<TechStatus> {
        let def = self.db.tech(tech_id)?;
        Some(self.state.empire.research.status(def, &self.db))
    }

    /// Schätzt die verbleibenden Runden bis zum Abschluss einer Technologie.
    /// Gibt `None` zurück, wenn die Technologie bereits erforscht ist oder keine Forschung erzeugt wird.
    #[must_use]
    pub fn estimated_turns_for_tech(&self, tech_id: &TechId) -> Option<u32> {
        let def = self.db.tech(tech_id)?;
        if self.state.empire.research.is_unlocked(tech_id) {
            return None;
        }
        let research_per_turn = self.empire_income().research_per_turn;
        if research_per_turn <= 0 {
            return None;
        }
        let invested = if self.state.empire.research.active_tech.as_ref() == Some(tech_id) {
            self.state.empire.research.progress
        } else {
            0
        };
        let remaining = (def.cost - invested).max(1) as u32;
        Some(remaining.div_ceil(research_per_turn as u32))
    }

    /// Prüft, ob offene Pflicht-Events `EndTurn` blockieren.
    #[must_use]
    pub fn has_blocking_events(&self) -> bool {
        self.state.has_blocking_events()
    }

    /// Prüft für das UI, ob eine Auswahloption eines offenen Events aktuell wählbar ist.
    #[must_use]
    pub fn is_event_choice_available(&self, active_id: ActiveEventId, choice_index: usize) -> bool {
        let Some(active) = self
            .state
            .pending_events
            .iter()
            .find(|e| e.id == active_id)
        else {
            return false;
        };
        let Some(def) = self.db.event(&active.event_id) else {
            return false;
        };
        let Some(choice) = def.choices.get(choice_index) else {
            return false;
        };
        events::check_deterministic_conditions(&choice.conditions, &self.state, &active.context())
    }

    /// Berechnet die Credits-Kosten für einen sofortigen Buyout des vordersten Bauauftrags.
    /// Gibt `None` zurück, wenn die Bauqueue leer ist oder ein Endlos-Projekt aktiv ist.
    #[must_use]
    pub fn buyout_cost_for_colony(&self, colony_id: ColonyId) -> Option<i32> {
        let colony = self.state.colonies.iter().find(|c| c.id == colony_id)?;
        let front = colony.build_queue.first()?;
        let total_cost = match &front.target {
            BuildTarget::Building(id) => self.db.building(id)?.cost,
            BuildTarget::Ship(id) => self.state.ship_design(*id)?.cost,
            BuildTarget::Freighter => FREIGHTER_BUILD_COST,
            BuildTarget::Terraform => TERRAFORM_BUILD_COST,
            BuildTarget::Endless(_) => return None,
        };
        let remaining = (total_cost - front.progress).max(1);
        Some(remaining * BUYOUT_COST_PER_PROD)
    }

    /// Schätzt die verbleibenden Runden für einen Bauauftrag auf einer Kolonie.
    /// Gibt `None` zurück, wenn die Kolonie aktuell keine Produktion erzeugt.
    #[must_use]
    pub fn estimated_turns_to_build(&self, colony_id: ColonyId, remaining_cost: i32) -> Option<u32> {
        let yields = self.colony_yields(colony_id)?;
        if yields.production <= 0 {
            return None;
        }
        let needed = remaining_cost.max(1) as u32;
        let prod = yields.production as u32;
        Some(needed.div_ceil(prod))
    }

    /// Liefert die aktuelle Treibstoff-Reichweite des Spieler-Imperiums.
    #[must_use]
    pub fn player_fuel_range(&self) -> f32 {
        self.state.empire_fuel_range(self.state.empire.id)
    }

    /// Prüft, ob ein System innerhalb der Treibstoff-Reichweite des Spielers liegt.
    #[must_use]
    pub fn is_system_in_player_fuel_range(&self, system_id: SystemId) -> bool {
        self.state
            .is_system_in_fuel_range(self.state.empire.id, system_id)
    }

    /// Berechnet die geschätzte Reisezeit in Runden für eine im Orbit befindliche Flotte
    /// zu einem Zielsystem (für UI-Vorschau ohne UI-Spiellogik).
    #[must_use]
    pub fn estimate_fleet_travel_turns(
        &self,
        fleet_id: FleetId,
        target_system: SystemId,
    ) -> Option<u32> {
        let fleet = self.state.fleet(fleet_id)?;
        let origin_id = fleet.orbiting_system()?;
        let speed = fleet.speed();
        if self.state.galaxy.hyperlane_mode {
            let path = self.state.galaxy.find_hyperlane_path(origin_id, target_system)?;
            let mut total = 0_u32;
            for leg in path.windows(2) {
                if self.state.galaxy.are_wormhole_connected(leg[0], leg[1]) {
                    total += 1;
                } else {
                    let a = self.state.galaxy.system(leg[0])?;
                    let b = self.state.galaxy.system(leg[1])?;
                    total += calculate_travel_turns(a, b, speed);
                }
            }
            return Some(total.max(1));
        }
        let origin = self.state.galaxy.system(origin_id)?;
        let dest = self.state.galaxy.system(target_system)?;
        if self.state.are_jump_gates_linked(origin_id, target_system) {
            return Some(1);
        }
        Some(calculate_travel_turns(origin, dest, speed))
    }

    /// Serialisiert den kompletten `GameState` als lesbaren RON-String (Save/Load).
    pub fn save_to_ron(&self) -> Result<String, GameError> {
        ron::ser::to_string_pretty(&self.state, ron::ser::PrettyConfig::default()).map_err(|e| {
            GameError::InvalidCommand(format!("Spielstand konnte nicht serialisiert werden: {e}"))
        })
    }

    /// Serialisiert den Spielzustand als versioniertes JSON (`SaveFile`, M23).
    pub fn save_to_json(&self) -> Result<String, GameError> {
        self.state.to_json()
    }

}
