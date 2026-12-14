use crate::*;

impl GameEngine {
    pub(super) fn set_colony_focus(
        &mut self,
        colony_id: ColonyId,
        farmers: u32,
        workers: u32,
        scientists: u32,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(colony) = self.state.colonies.iter_mut().find(|c| c.id == colony_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };

        let assigned = farmers
            .checked_add(workers)
            .and_then(|sum| sum.checked_add(scientists));

        if assigned != Some(colony.population) {
            return Err(GameError::InvalidCommand(format!(
                "Zugewiesene Bevölkerung ({farmers}+{workers}+{scientists}) muss exakt der Kolonie-Bevölkerung ({}) entsprechen.",
                colony.population
            )));
        }

        colony.farmers = farmers;
        colony.workers = workers;
        colony.scientists = scientists;

        Ok(vec![GameEvent::ColonyFocusUpdated { colony_id }])
    }

    pub(super) fn queue_building_for(
        &mut self,
        empire_id: EmpireId,
        colony_id: ColonyId,
        building_id: BuildingId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(def) = self.db.building(&building_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Unbekanntes Gebäude '{}'.",
                building_id.as_str()
            )));
        };

        if let Some(req_tech) = &def.required_tech {
            let unlocked = self
                .state
                .empire_by_id(empire_id)
                .is_some_and(|e| e.research.is_unlocked(req_tech));
            if !unlocked {
                return Err(GameError::InvalidCommand(format!(
                    "Gebäude '{}' benötigt Technologie '{}'.",
                    def.name, req_tech.0
                )));
            }
        }

        if def.unique_per_empire && self.empire_has_or_queues_building(empire_id, &building_id) {
            return Err(GameError::InvalidCommand(format!(
                "Reichs-Wunder '{}' darf pro Imperium nur einmal gebaut werden.",
                def.name
            )));
        }

        if def.unique_per_galaxy && self.galaxy_has_or_queues_building(&building_id) {
            return Err(GameError::InvalidCommand(format!(
                "Galaktisches Wunder '{}' darf in der gesamten Galaxie nur einmal gebaut werden.",
                def.name
            )));
        }

        let Some(colony) = self
            .state
            .colonies
            .iter_mut()
            .find(|c| c.id == colony_id && c.owner == empire_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };

        if colony.buildings.contains(&building_id) {
            return Err(GameError::InvalidCommand(format!(
                "Gebäude '{}' steht bereits auf dieser Kolonie.",
                def.name
            )));
        }

        if colony
            .build_queue
            .iter()
            .any(|item| matches!(&item.target, BuildTarget::Building(id) if id == &building_id))
        {
            return Err(GameError::InvalidCommand(format!(
                "Gebäude '{}' ist bereits in der Bauqueue.",
                def.name
            )));
        }

        colony.build_queue.push(BuildQueueItem {
            target: BuildTarget::Building(building_id.clone()),
            progress: 0,
        });

        Ok(vec![GameEvent::BuildingQueued {
            colony_id,
            building_id,
        }])
    }

    pub(super) fn queue_ship_for(
        &mut self,
        empire_id: EmpireId,
        colony_id: ColonyId,
        design_id: ShipDesignId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(design_hull) = self
            .state
            .ship_design(design_id)
            .map(|d| d.hull_id.clone())
        else {
            return Err(GameError::InvalidCommand(format!(
                "Schiffsdesign {:?} existiert nicht.",
                design_id
            )));
        };

        // M116: Titan-Limit pro Imperium (1 Titan je 3 Kolonien, mind. 1)
        if design_hull.as_str() == "titan_hull" {
            let colony_count = self
                .state
                .colonies
                .iter()
                .filter(|c| c.owner == empire_id)
                .count();
            let limit = fleet::max_titans_for_empire(colony_count);
            let existing_titans = self
                .state
                .fleets
                .iter()
                .filter(|f| f.owner == empire_id)
                .flat_map(|f| f.ships.iter())
                .filter(|s| {
                    s.design_id.is_some_and(|did| {
                        self.state
                            .ship_design(did)
                            .is_some_and(|d| d.hull_id.as_str() == "titan_hull")
                    })
                })
                .count();
            let queued_titans = self
                .state
                .colonies
                .iter()
                .filter(|c| c.owner == empire_id)
                .flat_map(|c| c.build_queue.iter())
                .filter(|q| {
                    matches!(&q.target, BuildTarget::Ship(did) if self
                        .state
                        .ship_design(*did)
                        .is_some_and(|d| d.hull_id.as_str() == "titan_hull"))
                })
                .count();
            if existing_titans + queued_titans >= limit {
                return Err(GameError::InvalidCommand(format!(
                    "Titan-Limit erreicht ({}/{}). Gründe mehr Kolonien für weitere Titanen.",
                    existing_titans + queued_titans,
                    limit
                )));
            }
        }

        let Some(colony) = self
            .state
            .colonies
            .iter_mut()
            .find(|c| c.id == colony_id && c.owner == empire_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };

        colony.build_queue.push(BuildQueueItem {
            target: BuildTarget::Ship(design_id),
            progress: 0,
        });

        Ok(vec![GameEvent::ShipQueued {
            colony_id,
            design_id,
        }])
    }

    pub(super) fn save_ship_design(
        &mut self,
        name: String,
        hull_id: HullId,
        weapons: Vec<WeaponId>,
        systems: Vec<ShipSystemId>,
    ) -> Result<Vec<GameEvent>, GameError> {
        let trimmed = name.trim().to_string();
        let preview = fleet::validate_ship_design(
            &trimmed,
            &hull_id,
            &weapons,
            &systems,
            &self.state.empire.research,
            &self.db,
        )?;

        let design_id = ShipDesignId(self.state.next_design_id);
        self.state.next_design_id += 1;

        self.state.ship_designs.push(ShipDesign {
            id: design_id,
            name: trimmed.clone(),
            hull_id,
            weapons,
            systems,
            cost: preview.cost,
            max_hp: preview.max_hp,
            attack: preview.attack,
            shields: preview.shields,
            armor: preview.armor,
            hit_chance_bonus: preview.hit_chance_bonus,
            evasion: preview.evasion,
            initiative: preview.initiative,
            fuel_range_bonus: preview.fuel_range_bonus,
            space_used: preview.space_used,
            power_used: preview.power_used,
            speed: preview.speed,
            can_colonize: preview.can_colonize,
            troop_capacity: preview.troop_capacity,
            weapon_mod: WeaponMod::Standard,
        });

        Ok(vec![GameEvent::ShipDesignSaved {
            design_id,
            name: trimmed,
        }])
    }

    pub(super) fn refit_ship(
        &mut self,
        fleet_id: FleetId,
        ship_id: ShipId,
        new_design_id: ShipDesignId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(fleet_idx) = self.state.fleets.iter().position(|f| f.id == fleet_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Flotte {:?} existiert nicht.",
                fleet_id
            )));
        };
        if self.state.fleets[fleet_idx].owner != player_id {
            return Err(GameError::InvalidCommand(
                "Nur eigene Schiffe können umgerüstet werden.".to_string(),
            ));
        }
        let Some(orbit_sys) = self.state.fleets[fleet_idx].orbiting_system() else {
            return Err(GameError::InvalidCommand(
                "Refit ist nur im Orbit einer eigenen Kolonie möglich.".to_string(),
            ));
        };
        let has_own_colony = self
            .state
            .colonies
            .iter()
            .any(|c| c.owner == player_id && c.system_id == orbit_sys);
        if !has_own_colony {
            return Err(GameError::InvalidCommand(
                "Für ein Refit muss die Flotte im Orbit einer eigenen Kolonie stehen.".to_string(),
            ));
        }

        let Some(new_design) = self.state.ship_design(new_design_id).cloned() else {
            return Err(GameError::InvalidCommand(format!(
                "Unbekanntes Schiffsdesign {:?}.",
                new_design_id
            )));
        };

        let Some(ship_idx) = self.state.fleets[fleet_idx]
            .ships
            .iter()
            .position(|s| s.id == ship_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Schiff {:?} nicht in Flotte {:?} gefunden.",
                ship_id, fleet_id
            )));
        };

        if self.state.fleets[fleet_idx].ships[ship_idx].hull_id != new_design.hull_id {
            return Err(GameError::InvalidCommand(
                "Refit ist nur auf ein Design mit demselben Schiffsrumpf möglich.".to_string(),
            ));
        }

        let cost = self
            .refit_cost_for_ship(fleet_id, ship_id, new_design_id)
            .unwrap_or(15);
        if self.state.empire.credits < cost {
            return Err(GameError::InvalidCommand(format!(
                "Nicht genügend Credits für Refit ({} benötigt, {} vorhanden).",
                cost, self.state.empire.credits
            )));
        }

        self.state.empire.credits -= cost;
        self.state.fleets[fleet_idx].ships[ship_idx].apply_refit(&new_design);

        Ok(vec![GameEvent::ShipRefitted {
            fleet_id,
            ship_id,
            new_design_id,
            cost,
        }])
    }

    pub(super) fn demolish_building(
        &mut self,
        colony_id: ColonyId,
        building_id: BuildingId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(col_idx) = self
            .state
            .colonies
            .iter()
            .position(|c| c.id == colony_id && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Eigene Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };
        let Some(pos) = self.state.colonies[col_idx]
            .buildings
            .iter()
            .position(|b| b == &building_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Gebäude '{}' existiert auf dieser Kolonie nicht.",
                building_id.as_str()
            )));
        };

        self.state.colonies[col_idx].buildings.remove(pos);
        let refund = self
            .db
            .building(&building_id)
            .map_or(10, |b| (b.cost / 2).max(5));
        self.state.empire.credits += refund;

        Ok(vec![GameEvent::BuildingDemolished {
            colony_id,
            building_id,
            credits_refunded: refund,
        }])
    }

    pub(super) fn cancel_build_item(
        &mut self,
        colony_id: ColonyId,
        queue_index: usize,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(colony) = self.state.colonies.iter_mut().find(|c| c.id == colony_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };

        if queue_index >= colony.build_queue.len() {
            return Err(GameError::InvalidCommand(format!(
                "Ungültiger Bauqueue-Index {queue_index}."
            )));
        }

        let removed = colony.build_queue.remove(queue_index);
        match removed.target {
            BuildTarget::Building(building_id) => Ok(vec![GameEvent::BuildItemCancelled {
                colony_id,
                building_id,
            }]),
            BuildTarget::Ship(design_id) => Ok(vec![GameEvent::ShipBuildCancelled {
                colony_id,
                design_id,
            }]),
            BuildTarget::Freighter | BuildTarget::Terraform | BuildTarget::Endless(_) => {
                Ok(vec![GameEvent::OtherBuildCancelled { colony_id }])
            }
        }
    }

    pub(super) fn set_tax_rate(&mut self, rate: u8) -> Result<Vec<GameEvent>, GameError> {
        if rate > MAX_TAX_RATE {
            return Err(GameError::InvalidCommand(format!(
                "Steuersatz muss zwischen 0 und {MAX_TAX_RATE}% liegen (erhalten: {rate}%)."
            )));
        }
        self.state.empire.tax_rate = rate;
        Ok(vec![GameEvent::TaxRateUpdated { rate }])
    }

    pub(super) fn queue_freighter(&mut self, colony_id: ColonyId) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(colony) = self
            .state
            .colonies
            .iter_mut()
            .find(|c| c.id == colony_id && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };
        colony.build_queue.push(BuildQueueItem {
            target: BuildTarget::Freighter,
            progress: 0,
        });
        Ok(vec![GameEvent::NoOpExecuted])
    }

    pub(super) fn queue_endless_project(
        &mut self,
        colony_id: ColonyId,
        project: EndlessProject,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(colony) = self
            .state
            .colonies
            .iter_mut()
            .find(|c| c.id == colony_id && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };
        // Bestehende Endlos-Projekte aus der Queue entfernen und neues Projekt an die Spitze setzen.
        colony
            .build_queue
            .retain(|item| !matches!(item.target, BuildTarget::Endless(_)));
        colony.build_queue.insert(
            0,
            BuildQueueItem {
                target: BuildTarget::Endless(project),
                progress: 0,
            },
        );
        Ok(vec![GameEvent::EndlessProjectQueued { colony_id, project }])
    }

    pub(super) fn set_colony_auto_build(
        &mut self,
        colony_id: ColonyId,
        mode: ColonyAutoBuild,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let unlocked = self.state.empire.research.unlocked_techs.clone();
        let Some(colony) = self
            .state
            .colonies
            .iter_mut()
            .find(|c| c.id == colony_id && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };
        colony.auto_build = mode;
        let mut events = vec![GameEvent::ColonyAutoBuildUpdated { colony_id, mode }];
        if mode != ColonyAutoBuild::Manual && colony.build_queue.is_empty() {
            if let Some(next_bld) = colony.pick_auto_build_building(&unlocked, &self.db) {
                colony.build_queue.push(BuildQueueItem {
                    target: BuildTarget::Building(next_bld.clone()),
                    progress: 0,
                });
                events.push(GameEvent::BuildingQueued {
                    colony_id,
                    building_id: next_bld,
                });
            }
        }
        Ok(events)
    }

    pub(super) fn set_colony_governor_focus(
        &mut self,
        colony_ids: Vec<ColonyId>,
        mode: ColonyAutoBuild,
    ) -> Result<Vec<GameEvent>, GameError> {
        if colony_ids.is_empty() {
            return Err(GameError::InvalidCommand(
                "Keine Kolonien für Gouverneur-Fokus angegeben.".to_string(),
            ));
        }
        let player_id = self.state.empire.id;
        for &cid in &colony_ids {
            if !self
                .state
                .colonies
                .iter()
                .any(|c| c.id == cid && c.owner == player_id)
            {
                return Err(GameError::InvalidCommand(format!(
                    "Kolonie {:?} existiert nicht.",
                    cid
                )));
            }
        }
        let mut all_events = Vec::new();
        for cid in colony_ids {
            all_events.extend(self.set_colony_auto_build(cid, mode)?);
        }
        Ok(all_events)
    }

    pub(super) fn set_rally_point(
        &mut self,
        colony_id: ColonyId,
        target_system: Option<SystemId>,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        if let Some(sys_id) = target_system {
            if self.state.galaxy.system(sys_id).is_none() {
                return Err(GameError::InvalidCommand(format!(
                    "Zielsystem {:?} existiert nicht.",
                    sys_id
                )));
            }
        }
        let Some(colony) = self
            .state
            .colonies
            .iter_mut()
            .find(|c| c.id == colony_id && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };
        colony.rally_point = target_system;
        Ok(vec![GameEvent::RallyPointUpdated {
            colony_id,
            target_system,
        }])
    }

    pub(super) fn queue_terraform(&mut self, colony_id: ColonyId) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let tech_id = TechId(TERRAFORM_TECH_ID.to_string());
        if !self.state.empire.research.is_unlocked(&tech_id) {
            return Err(GameError::InvalidCommand(
                "Planetares Terraforming wurde noch nicht erforscht.".to_string(),
            ));
        }
        let Some(colony_idx) = self
            .state
            .colonies
            .iter()
            .position(|c| c.id == colony_id && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };
        let planet_id = self.state.colonies[colony_idx].planet_id;
        let Some(biome) = self.state.galaxy.planet(planet_id).map(|p| p.biome) else {
            return Err(GameError::InvalidCommand(
                "Planet existiert nicht.".to_string(),
            ));
        };
        if next_terraform_biome(biome).is_none() {
            return Err(GameError::InvalidCommand(
                "Planet hat bereits das maximale Gaia-Biom erreicht.".to_string(),
            ));
        }
        if self.state.colonies[colony_idx]
            .build_queue
            .iter()
            .any(|q| matches!(q.target, BuildTarget::Terraform))
        {
            return Err(GameError::InvalidCommand(
                "Terraforming befindet sich bereits in der Bauqueue.".to_string(),
            ));
        }
        self.state.colonies[colony_idx]
            .build_queue
            .push(BuildQueueItem {
                target: BuildTarget::Terraform,
                progress: 0,
            });
        Ok(vec![GameEvent::TerraformQueued { colony_id }])
    }

    pub(super) fn apply_terraform(&mut self, colony_id: ColonyId) -> Option<GameEvent> {
        let idx = self.state.colonies.iter().position(|c| c.id == colony_id)?;
        let planet_id = self.state.colonies[idx].planet_id;
        let mut upgraded = None;
        for sys in &mut self.state.galaxy.systems {
            if let Some(planet) = sys.planets.iter_mut().find(|p| p.id == planet_id) {
                if let Some(next) = next_terraform_biome(planet.biome) {
                    planet.biome = next;
                    upgraded = Some(next);
                }
                break;
            }
        }
        let new_biome = upgraded?;
        self.state.colonies[idx].max_population += 2;
        Some(GameEvent::PlanetTerraformed {
            colony_id,
            planet_id,
            new_biome,
        })
    }

    pub(super) fn buyout_build_item(&mut self, colony_id: ColonyId) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(cost) = self.buyout_cost_for_colony(colony_id) else {
            return Err(GameError::InvalidCommand(
                "Kein kaufbares Bauprojekt in der Bauqueue.".to_string(),
            ));
        };
        if self.state.empire.credits < cost {
            return Err(GameError::InvalidCommand(format!(
                "Nicht genügend Credits für Buyout (benötigt: {cost} Cr)."
            )));
        }

        let Some(colony_idx) = self
            .state
            .colonies
            .iter()
            .position(|c| c.id == colony_id && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Kolonie {:?} existiert nicht.",
                colony_id
            )));
        };

        self.state.empire.credits -= cost;
        let system_id = self.state.colonies[colony_idx].system_id;
        let done = self.state.colonies[colony_idx].build_queue.remove(0);

        let mut events = vec![GameEvent::BuildItemBoughtOut { colony_id, cost }];
        match done.target {
            BuildTarget::Building(building_id) => {
                self.state.colonies[colony_idx]
                    .buildings
                    .push(building_id.clone());
                events.push(GameEvent::BuildingCompleted {
                    colony_id,
                    building_id,
                });
            }
            BuildTarget::Ship(design_id) => {
                if let Some(design) = self.state.ship_design(design_id).cloned() {
                    let ship_id = ShipId(self.state.next_ship_id);
                    self.state.next_ship_id += 1;
                    let fleet_id = FleetId(self.state.next_fleet_id);
                    self.state.next_fleet_id += 1;
                    let ship = Ship::from_design(ship_id, &design);
                    self.state.fleets.push(Fleet {
                        id: fleet_id,
                        owner: player_id,
                        name: format!("{} {}", design.name, fleet_id.0),
                        ships: vec![ship],
                        status: FleetStatus::Orbiting(system_id),
                    });
                    events.push(GameEvent::ShipBuilt {
                        colony_id,
                        fleet_id,
                        ship_id,
                        design_id,
                    });
                }
            }
            BuildTarget::Freighter => {
                self.state.empire.freighters += FREIGHTERS_PER_BUILD;
                events.push(GameEvent::FreightersBuilt {
                    colony_id,
                    count: FREIGHTERS_PER_BUILD,
                });
            }
            BuildTarget::Terraform => {
                if let Some(ev) = self.apply_terraform(colony_id) {
                    events.push(ev);
                }
            }
            BuildTarget::Endless(_) => {}
        }

        Ok(events)
    }

    pub(super) fn transfer_colonist(
        &mut self,
        from_colony: ColonyId,
        to_colony: ColonyId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        if from_colony == to_colony {
            return Err(GameError::InvalidCommand(
                "Quell- und Zielkolonie müssen unterschiedlich sein.".to_string(),
            ));
        }
        if self.state.empire.freighters == 0 {
            return Err(GameError::InvalidCommand(
                "Mindestens 1 Frachter für Kolonisten-Transfer benötigt.".to_string(),
            ));
        }

        let Some(from_idx) = self
            .state
            .colonies
            .iter()
            .position(|c| c.id == from_colony && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Quellkolonie {:?} nicht gefunden.",
                from_colony
            )));
        };
        let Some(to_idx) = self
            .state
            .colonies
            .iter()
            .position(|c| c.id == to_colony && c.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Zielkolonie {:?} nicht gefunden.",
                to_colony
            )));
        };

        if self.state.colonies[from_idx].population <= 1 {
            return Err(GameError::InvalidCommand(
                "Quellkolonie benötigt mindestens 2 Bevölkerungseinheiten für Transfer.".to_string(),
            ));
        }
        if self.state.colonies[to_idx].population >= self.state.colonies[to_idx].max_population {
            return Err(GameError::InvalidCommand(
                "Zielkolonie hat bereits die maximale Bevölkerung erreicht.".to_string(),
            ));
        }

        {
            let src = &mut self.state.colonies[from_idx];
            src.population -= 1;
            if src.workers > 0 {
                src.workers -= 1;
            } else if src.scientists > 0 {
                src.scientists -= 1;
            } else if src.farmers > 0 {
                src.farmers -= 1;
            }
        }
        {
            let dst = &mut self.state.colonies[to_idx];
            dst.population += 1;
            dst.workers += 1;
        }

        Ok(vec![GameEvent::ColonistTransferred {
            from_colony,
            to_colony,
        }])
    }

}
