use crate::*;

impl GameEngine {
    /// Führt ein `GameCommand` aus und gibt resultierende `GameEvent`s zurück.
    pub fn execute(&mut self, cmd: GameCommand) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        match cmd {
            GameCommand::NoOp => Ok(vec![GameEvent::NoOpExecuted]),
            GameCommand::NewGame { seed, system_count } => {
                if !(MIN_SYSTEM_COUNT..=MAX_SYSTEM_COUNT).contains(&system_count) {
                    return Err(GameError::InvalidCommand(format!(
                        "Systemanzahl muss zwischen {MIN_SYSTEM_COUNT} und {MAX_SYSTEM_COUNT} liegen (erhalten: {system_count})."
                    )));
                }

                self.state = GameState::with_system_count(seed, system_count);
                self.state.record_history_snapshot(&self.db);
                self.turn_snapshots.clear();
                Ok(vec![GameEvent::GalaxyGenerated { seed, system_count }])
            }
            GameCommand::NewGameWithConfig { config } => {
                config
                    .validate_with_db(&self.db)
                    .map_err(GameError::InvalidCommand)?;
                let seed = config.resolved_seed();
                let system_count = config.effective_system_count();
                self.state = GameState::from_config_with_db(&config, &self.db);
                self.state.record_history_snapshot(&self.db);
                self.turn_snapshots.clear();
                Ok(vec![GameEvent::GalaxyGenerated { seed, system_count }])
            }
            GameCommand::UndoLastTurn => self.undo_last_turn(),
            GameCommand::LoadGame { serialized_state } => self.load_from_ron(&serialized_state),
            GameCommand::SetColonyFocus {
                colony_id,
                farmers,
                workers,
                scientists,
            } => self.set_colony_focus(colony_id, farmers, workers, scientists),
            GameCommand::QueueBuilding {
                colony_id,
                building_id,
            } => self.queue_building_for(player_id, colony_id, building_id),
            GameCommand::DemolishBuilding {
                colony_id,
                building_id,
            } => self.demolish_building(colony_id, building_id),
            GameCommand::QueueShip {
                colony_id,
                design_id,
            } => self.queue_ship_for(player_id, colony_id, design_id),
            GameCommand::CancelBuildItem {
                colony_id,
                queue_index,
            } => self.cancel_build_item(colony_id, queue_index),
            GameCommand::ReorderBuildQueue {
                colony_id,
                from,
                to,
            } => {
                let Some(colony) = self
                    .state
                    .colonies
                    .iter_mut()
                    .find(|c| c.id == colony_id && c.owner == player_id)
                else {
                    return Err(GameError::InvalidCommand(format!(
                        "Kolonie {:?} nicht gefunden.",
                        colony_id
                    )));
                };
                if from >= colony.build_queue.len() || to >= colony.build_queue.len() {
                    return Err(GameError::InvalidCommand(
                        "Ungültiger Bauschleifen-Index zum Verschieben.".to_string(),
                    ));
                }
                if from != to {
                    let item = colony.build_queue.remove(from);
                    colony.build_queue.insert(to, item);
                }
                Ok(Vec::new())
            }
            GameCommand::QueueShipBatch {
                colony_id,
                design_id,
                count,
            } => {
                let n = count.clamp(1, 10);
                let mut evs = Vec::new();
                for _ in 0..n {
                    evs.extend(self.queue_ship_for(player_id, colony_id, design_id)?);
                }
                Ok(evs)
            }
            GameCommand::BuyoutBuildItem { colony_id } => self.buyout_build_item(colony_id),
            GameCommand::QueueFreighter { colony_id } => self.queue_freighter(colony_id),
            GameCommand::QueueEndlessProject { colony_id, project } => {
                self.queue_endless_project(colony_id, project)
            }
            GameCommand::SetTaxRate { rate } => self.set_tax_rate(rate),
            GameCommand::TransferColonist {
                from_colony,
                to_colony,
            } => self.transfer_colonist(from_colony, to_colony),
            GameCommand::SaveShipDesign {
                name,
                hull_id,
                weapons,
                systems,
            } => self.save_ship_design(name, hull_id, weapons, systems),
            GameCommand::RefitShip {
                fleet_id,
                ship_id,
                new_design_id,
            } => self.refit_ship(fleet_id, ship_id, new_design_id),
            GameCommand::MoveFleet {
                fleet_id,
                target_system,
            } => self.move_fleet_for(player_id, fleet_id, target_system),
            GameCommand::SplitFleet { fleet_id, ship_id } => self.split_fleet(fleet_id, ship_id),
            GameCommand::MergeFleets {
                source_fleet,
                target_fleet,
            } => self.merge_fleets(source_fleet, target_fleet),
            GameCommand::ScrapShip { fleet_id, ship_id } => self.scrap_ship(fleet_id, ship_id),
            GameCommand::ScrapShips { ships } => self.scrap_ships(ships),
            GameCommand::ColonizePlanet {
                fleet_id,
                planet_id,
            } => self.colonize_planet_for(player_id, fleet_id, planet_id),
            GameCommand::SelectResearch { tech_id } => self.select_research_for(player_id, tech_id),
            GameCommand::ResolveEvent {
                active_id,
                choice_index,
            } => events::resolve_event(active_id, choice_index, &mut self.state, &self.db),
            GameCommand::ProposeTreaty {
                target_empire,
                stance,
            } => diplomacy::propose_treaty(&mut self.state, target_empire, stance),
            GameCommand::SendGift {
                target_empire,
                credits,
            } => diplomacy::send_gift(&mut self.state, target_empire, credits),
            GameCommand::TradeTech {
                target_empire,
                offer_tech,
                request_tech,
            } => diplomacy::trade_tech(
                &mut self.state,
                &self.db,
                target_empire,
                offer_tech,
                request_tech,
            ),
            GameCommand::SetTacticalCombatMode { enabled } => {
                self.state.tactical_combat_enabled = enabled;
                Ok(vec![GameEvent::NoOpExecuted])
            }
            GameCommand::TacticalMove {
                unit_id,
                target_x,
                target_y,
            } => tactical::tactical_move(&mut self.state, unit_id, target_x, target_y),
            GameCommand::TacticalRotate { unit_id, facing } => {
                tactical::tactical_rotate(&mut self.state, unit_id, facing)
            }
            GameCommand::TacticalUseAbility {
                unit_id,
                ability,
                target_unit_id,
                target_pos,
            } => tactical::tactical_use_ability(
                &mut self.state,
                unit_id,
                ability,
                target_unit_id,
                target_pos,
            ),
            GameCommand::TacticalFire {
                attacker_unit_id,
                target_unit_id,
            } => tactical::tactical_fire(&mut self.state, attacker_unit_id, target_unit_id),
            GameCommand::TacticalRetreat { unit_id } => {
                tactical::tactical_retreat(&mut self.state, unit_id)
            }
            GameCommand::TacticalRetreatAll => tactical::tactical_retreat_all(&mut self.state),
            GameCommand::TacticalEndRound => tactical::tactical_end_round(&mut self.state),
            GameCommand::TacticalAutoResolve => tactical::tactical_auto_resolve(&mut self.state),
            GameCommand::BombardColony {
                fleet_id,
                colony_id,
            } => tactical::bombard_colony(&mut self.state, fleet_id, colony_id),
            GameCommand::BlockadeColony {
                fleet_id,
                colony_id,
            } => tactical::blockade_colony(&mut self.state, fleet_id, colony_id),
            GameCommand::InvadeColony {
                fleet_id,
                colony_id,
            } => tactical::invade_colony(&mut self.state, fleet_id, colony_id),
            GameCommand::HireLeader { leader_id } => {
                leaders::hire_leader(&mut self.state, &self.db, leader_id)
            }
            GameCommand::DismissLeader { leader_id } => {
                leaders::dismiss_leader(&mut self.state, leader_id)
            }
            GameCommand::AssignLeader {
                leader_id,
                assignment,
            } => leaders::assign_leader(&mut self.state, leader_id, assignment),
            GameCommand::ChooseLeaderSpecialization {
                leader_id,
                specialization,
            } => leaders::choose_leader_specialization(&mut self.state, leader_id, specialization),
            GameCommand::RecruitSpy => espionage::recruit_spy(&mut self.state),
            GameCommand::AssignSpy {
                target_empire,
                mission,
            } => espionage::assign_spy(&mut self.state, target_empire, mission),
            GameCommand::RecallSpy { target_empire } => {
                espionage::recall_spy(&mut self.state, target_empire)
            }
            GameCommand::VoteCouncil { candidate } => {
                espionage::vote_council(&mut self.state, candidate)
            }
            GameCommand::TradeGood {
                good_id,
                amount,
                is_buy,
            } => market::trade_good(&mut self.state, &self.db, good_id, amount, is_buy),
            GameCommand::CreateTradeRoute {
                from_colony,
                to_colony,
                good_id,
                freighters,
            } => market::create_trade_route(
                &mut self.state,
                &self.db,
                from_colony,
                to_colony,
                good_id,
                freighters,
            ),
            GameCommand::CancelTradeRoute { route_id } => {
                market::cancel_trade_route(&mut self.state, route_id)
            }
            GameCommand::AssignTradeEscort { route_id, fleet_id } => {
                market::assign_trade_escort(&mut self.state, route_id, fleet_id)
            }
            GameCommand::FulfillDeliveryContract { contract_id } => {
                market::fulfill_delivery_contract(&mut self.state, contract_id)
            }
            GameCommand::SetAutoTradeRule {
                good_id,
                buy_below,
                sell_above,
            } => market::set_auto_trade_rule(
                &mut self.state,
                &self.db,
                good_id,
                buy_below,
                sell_above,
            ),
            GameCommand::ToggleEmpireEdict { edict } => {
                politics::toggle_empire_edict(&mut self.state, edict)
            }
            GameCommand::ToggleColonyEdict { colony_id, edict } => {
                let turn = self.state.turn;
                let Some(colony) = self
                    .state
                    .colonies
                    .iter_mut()
                    .find(|c| c.id == colony_id && c.owner == player_id)
                else {
                    return Err(GameError::InvalidCommand(format!(
                        "Kolonie {:?} nicht gefunden.",
                        colony_id
                    )));
                };
                if turn < colony.edict_cooldown_until {
                    return Err(GameError::InvalidCommand(format!(
                        "Kolonie-Edikte befinden sich noch {} Runden im Cooldown.",
                        colony.edict_cooldown_until - turn
                    )));
                }
                let enabled = if colony.active_edicts.contains(&edict) {
                    colony.active_edicts.remove(&edict);
                    false
                } else {
                    colony.active_edicts.insert(edict);
                    true
                };
                colony.edict_cooldown_until = turn + politics::EDICT_COOLDOWN_TURNS;
                Ok(vec![GameEvent::ColonyEdictToggled {
                    colony_id,
                    edict,
                    enabled,
                }])
            }
            GameCommand::SetEmpirePolicy { policy } => {
                let turn = self.state.turn;
                if self.state.empire.active_policy == policy {
                    return Ok(Vec::new());
                }
                if turn < self.state.empire.policy_cooldown_until {
                    return Err(GameError::InvalidCommand(format!(
                        "Reichs-Politik befindet sich noch {} Runden im Cooldown.",
                        self.state.empire.policy_cooldown_until - turn
                    )));
                }
                self.state.empire.active_policy = policy;
                self.state.empire.policy_cooldown_until = turn + politics::EDICT_COOLDOWN_TURNS;
                Ok(vec![GameEvent::EmpirePolicyChanged { policy }])
            }
            GameCommand::AdoptTradition { tree } => politics::adopt_tradition(&mut self.state, tree),
            GameCommand::UnlockAscensionPerk { perk } => {
                politics::unlock_ascension_perk(&mut self.state, perk)
            }
            GameCommand::StartExcavation { system_id } => {
                archaeology::start_excavation(&mut self.state, system_id)
            }
            GameCommand::ActivateRelic { relic } => {
                archaeology::activate_relic(&mut self.state, relic)
            }
            GameCommand::SalvageDebris { system_id } => {
                archaeology::salvage_debris(&mut self.state, system_id)
            }
            GameCommand::ProposeResolution { resolution } => {
                politics::propose_resolution(&mut self.state, resolution)
            }
            GameCommand::CallFederationFleet => politics::call_federation_fleet(&mut self.state),
            GameCommand::SetResearchWeights {
                physics,
                engineering,
                society,
            } => {
                self.state
                    .empire
                    .research
                    .set_discipline_weights(physics, engineering, society)?;
                Ok(vec![GameEvent::ResearchWeightsUpdated {
                    physics,
                    engineering,
                    society,
                }])
            }
            GameCommand::ApplyWeaponMod {
                design_id,
                weapon_mod,
            } => {
                let Some(design) = self
                    .state
                    .ship_designs
                    .iter_mut()
                    .find(|d| d.id == design_id)
                else {
                    return Err(GameError::InvalidCommand(format!(
                        "Schiffsdesign {:?} nicht gefunden.",
                        design_id
                    )));
                };
                let mut prev = fleet::validate_ship_design(
                    &design.name,
                    &design.hull_id,
                    &design.weapons,
                    &design.systems,
                    &self.state.empire.research,
                    &self.db,
                )?;
                fleet::apply_weapon_mod_to_preview(&mut prev, weapon_mod);
                design.weapon_mod = weapon_mod;
                design.attack = prev.attack;
                design.hit_chance_bonus = prev.hit_chance_bonus;
                design.cost = prev.cost;
                design.space_used = prev.space_used;
                design.power_used = prev.power_used;
                Ok(vec![GameEvent::WeaponModApplied {
                    design_id,
                    weapon_mod,
                }])
            }
            GameCommand::CreateStarlane {
                from_system,
                to_system,
            } => {
                if !self
                    .state
                    .empire
                    .research
                    .is_unlocked(&TechId("starlane_stabilizer".to_string()))
                {
                    return Err(GameError::InvalidCommand(
                        "Benötigt Technologie 'Sternenpfad-Stabilisator'.".to_string(),
                    ));
                }
                if from_system == to_system {
                    return Err(GameError::InvalidCommand(
                        "Start- und Zielsystem müssen verschieden sein.".to_string(),
                    ));
                }
                if self.state.empire.credits < 120 || self.state.empire.influence < 10 {
                    return Err(GameError::InvalidCommand(
                        "Benötigt 120 Credits und 10 Einfluss.".to_string(),
                    ));
                }
                let edge = if from_system.0 < to_system.0 {
                    (from_system, to_system)
                } else {
                    (to_system, from_system)
                };
                if self.state.galaxy.hyperlanes.contains(&edge) {
                    return Err(GameError::InvalidCommand(
                        "Zwischen diesen Systemen existiert bereits ein Korridor.".to_string(),
                    ));
                }
                self.state.empire.credits -= 120;
                self.state.empire.influence -= 10;
                self.state.galaxy.hyperlanes.push(edge);
                Ok(vec![GameEvent::StarlaneCreated {
                    from_system,
                    to_system,
                }])
            }
            GameCommand::ToggleSubspaceSnare { system_id } => {
                if !self
                    .state
                    .empire
                    .research
                    .is_unlocked(&TechId("subspace_snare".to_string()))
                {
                    return Err(GameError::InvalidCommand(
                        "Benötigt Technologie 'Subraum-Blockierer'.".to_string(),
                    ));
                }
                if !self.state.system_has_colony(system_id) {
                    return Err(GameError::InvalidCommand(
                        "Subraum-Blockierer erfordert eine eigene Kolonie im System.".to_string(),
                    ));
                }
                let active = if self.state.snared_systems.contains(&system_id) {
                    self.state.snared_systems.remove(&system_id);
                    false
                } else {
                    if self.state.empire.credits < 80 {
                        return Err(GameError::InvalidCommand(
                            "Benötigt 80 Credits für den Subraum-Blockierer.".to_string(),
                        ));
                    }
                    self.state.empire.credits -= 80;
                    self.state.snared_systems.insert(system_id);
                    true
                };
                Ok(vec![GameEvent::SubspaceSnareToggled { system_id, active }])
            }
            GameCommand::UpgradeToEcopolis { colony_id } => {
                if !self
                    .state
                    .empire
                    .research
                    .is_unlocked(&TechId("ecopolis_project".to_string()))
                {
                    return Err(GameError::InvalidCommand(
                        "Benötigt Technologie 'Ökopolis-Ausbau'.".to_string(),
                    ));
                }
                if self.state.empire.credits < crate::ECOPOLIS_UPGRADE_COST {
                    return Err(GameError::InvalidCommand(format!(
                        "Ökopolis-Ausbau kostet {} Credits.",
                        crate::ECOPOLIS_UPGRADE_COST
                    )));
                }
                let player_id = self.state.empire.id;
                let Some(col) = self
                    .state
                    .colonies
                    .iter_mut()
                    .find(|c| c.id == colony_id && c.owner == player_id)
                else {
                    return Err(GameError::InvalidCommand(
                        "Eigene Kolonie nicht gefunden.".to_string(),
                    ));
                };
                if col.is_ecopolis {
                    return Err(GameError::InvalidCommand(
                        "Diese Kolonie ist bereits eine Ökopolis.".to_string(),
                    ));
                }
                col.is_ecopolis = true;
                col.max_population = col.max_population.saturating_add(8);
                self.state.empire.credits -= crate::ECOPOLIS_UPGRADE_COST;
                Ok(vec![GameEvent::ColonyUpgradedToEcopolis { colony_id }])
            }
            GameCommand::SynthesizeGaia { colony_id } => {
                if !self
                    .state
                    .empire
                    .research
                    .is_unlocked(&TechId("gaia_synthesis".to_string()))
                {
                    return Err(GameError::InvalidCommand(
                        "Benötigt Technologie 'Gaia-Synthese'.".to_string(),
                    ));
                }
                if self.state.empire.credits < crate::GAIA_SYNTHESIS_COST {
                    return Err(GameError::InvalidCommand(format!(
                        "Gaia-Synthese kostet {} Credits.",
                        crate::GAIA_SYNTHESIS_COST
                    )));
                }
                let player_id = self.state.empire.id;
                let Some(planet_id) = self
                    .state
                    .colonies
                    .iter()
                    .find(|c| c.id == colony_id && c.owner == player_id)
                    .map(|c| c.planet_id)
                else {
                    return Err(GameError::InvalidCommand(
                        "Eigene Kolonie nicht gefunden.".to_string(),
                    ));
                };
                if let Some(planet) = self.state.galaxy.planet_mut(planet_id) {
                    if planet.biome == Biome::Gaia {
                        return Err(GameError::InvalidCommand(
                            "Dieser Planet ist bereits eine Gaia-Welt.".to_string(),
                        ));
                    }
                    planet.biome = Biome::Gaia;
                }
                if let Some(col) = self.state.colonies.iter_mut().find(|c| c.id == colony_id) {
                    col.max_population = col.max_population.saturating_add(4);
                }
                self.state.empire.credits -= crate::GAIA_SYNTHESIS_COST;
                Ok(vec![GameEvent::PlanetTerraformed {
                    colony_id,
                    planet_id,
                    new_biome: Biome::Gaia,
                }])
            }
            GameCommand::ResearchRepeatable { tech } => {
                if !self.state.empire.research.has_unlocked_repeatables(&self.db) {
                    return Err(GameError::InvalidCommand(
                        "Wiederholbare Endgame-Technologien erfordern mindestens eine Tier-5- oder Tier-6-Technologie."
                            .to_string(),
                    ));
                }
                let current = self.state.empire.research.repeatable_level(tech);
                let cost = RepeatableTech::cost_for_level(current);
                if self.state.empire.research_points < cost {
                    return Err(GameError::InvalidCommand(format!(
                        "Nicht genug Forschungspunkte ({cost} RP benötigt)."
                    )));
                }
                self.state.empire.research_points -= cost;
                let new_level = current.saturating_add(1);
                self.state
                    .empire
                    .research
                    .repeatable_levels
                    .insert(tech, new_level);
                Ok(vec![GameEvent::RepeatableTechCompleted {
                    tech,
                    new_level,
                }])
            }
            GameCommand::RenameSystem {
                system_id,
                new_name,
            } => {
                let clean = new_name.trim().to_string();
                if clean.is_empty() || clean.chars().count() > 32 {
                    return Err(GameError::InvalidCommand(
                        "Name muss zwischen 1 und 32 Zeichen lang sein.".to_string(),
                    ));
                }
                if !self.state.is_explored(system_id) {
                    return Err(GameError::InvalidCommand(
                        "Unbekannte Systeme können nicht umbenannt werden.".to_string(),
                    ));
                }
                let Some(sys) = self
                    .state
                    .galaxy
                    .systems
                    .iter_mut()
                    .find(|s| s.id == system_id)
                else {
                    return Err(GameError::InvalidCommand(
                        "System nicht gefunden.".to_string(),
                    ));
                };
                sys.name.clone_from(&clean);
                Ok(vec![GameEvent::EntityRenamed { new_name: clean }])
            }
            GameCommand::RenamePlanet {
                planet_id,
                new_name,
            } => {
                let clean = new_name.trim().to_string();
                if clean.is_empty() || clean.chars().count() > 32 {
                    return Err(GameError::InvalidCommand(
                        "Name muss zwischen 1 und 32 Zeichen lang sein.".to_string(),
                    ));
                }
                let Some(planet) = self.state.galaxy.planet_mut(planet_id) else {
                    return Err(GameError::InvalidCommand(
                        "Planet nicht gefunden.".to_string(),
                    ));
                };
                planet.name.clone_from(&clean);
                Ok(vec![GameEvent::EntityRenamed { new_name: clean }])
            }
            GameCommand::RenameFleet { fleet_id, new_name } => {
                let clean = new_name.trim().to_string();
                if clean.is_empty() || clean.chars().count() > 32 {
                    return Err(GameError::InvalidCommand(
                        "Name muss zwischen 1 und 32 Zeichen lang sein.".to_string(),
                    ));
                }
                let player_id = self.state.empire.id;
                let Some(fleet) = self
                    .state
                    .fleets
                    .iter_mut()
                    .find(|f| f.id == fleet_id && f.owner == player_id)
                else {
                    return Err(GameError::InvalidCommand(
                        "Eigene Flotte nicht gefunden.".to_string(),
                    ));
                };
                fleet.name.clone_from(&clean);
                Ok(vec![GameEvent::EntityRenamed { new_name: clean }])
            }
            GameCommand::RenameShip {
                fleet_id,
                ship_id,
                new_name,
            } => {
                let clean = new_name.trim().to_string();
                if clean.is_empty() || clean.chars().count() > 32 {
                    return Err(GameError::InvalidCommand(
                        "Name muss zwischen 1 und 32 Zeichen lang sein.".to_string(),
                    ));
                }
                let player_id = self.state.empire.id;
                let Some(ship) = self
                    .state
                    .fleets
                    .iter_mut()
                    .find(|f| f.id == fleet_id && f.owner == player_id)
                    .and_then(|f| f.ships.iter_mut().find(|s| s.id == ship_id))
                else {
                    return Err(GameError::InvalidCommand(
                        "Eigenes Schiff nicht gefunden.".to_string(),
                    ));
                };
                ship.name.clone_from(&clean);
                Ok(vec![GameEvent::EntityRenamed { new_name: clean }])
            }
            GameCommand::SetEmpireEmblem { emblem } => {
                self.state.empire.emblem = emblem;
                Ok(vec![GameEvent::NoOpExecuted])
            }
            GameCommand::ContinueAfterVictory => {
                self.state.game_result = None;
                self.state.endless_mode = true;
                Ok(vec![GameEvent::NoOpExecuted])
            }
            GameCommand::BuildOutpost {
                fleet_id,
                system_id,
            } => {
                let player_id = self.state.empire.id;
                let has_fleet = self.state.fleets.iter().any(|f| {
                    f.id == fleet_id
                        && f.owner == player_id
                        && f.orbiting_system() == Some(system_id)
                });
                if !has_fleet {
                    return Err(GameError::InvalidCommand(
                        "Eigene Flotte muss im Orbit des Zielsystems sein.".to_string(),
                    ));
                }
                if self.state.outposts.contains(&system_id)
                    || self.state.colonies.iter().any(|c| c.system_id == system_id)
                {
                    return Err(GameError::InvalidCommand(
                        "System besitzt bereits eine Kolonie oder einen Außenposten.".to_string(),
                    ));
                }
                if self.state.empire.credits < 100 {
                    return Err(GameError::InvalidCommand(
                        "Außenposten-Bau kostet 100 Credits.".to_string(),
                    ));
                }
                self.state.empire.credits -= 100;
                self.state.outposts.insert(system_id);
                Ok(vec![GameEvent::OutpostBuilt { system_id }])
            }
            GameCommand::CrackPlanet {
                system_id,
                planet_id,
            } => {
                let has_tech = self
                    .state
                    .empire
                    .research
                    .is_unlocked(&TechId("megastructure_engineering".to_string()))
                    || self
                        .state
                        .empire
                        .research
                        .is_unlocked(&TechId("omega_weapons".to_string()));
                if !has_tech {
                    return Err(GameError::InvalidCommand(
                        "Planeten-Cracker benötigt 'Megastruktur-Ingenieurskunst' oder 'Omega-Waffen'."
                            .to_string(),
                    ));
                }
                let player_id = self.state.empire.id;
                if !self.state.fleets.iter().any(|f| {
                    f.owner == player_id && f.orbiting_system() == Some(system_id)
                }) {
                    return Err(GameError::InvalidCommand(
                        "Eigene Flotte im Orbit wird für den Planeten-Cracker benötigt."
                            .to_string(),
                    ));
                }
                if self.state.colonies.iter().any(|c| c.planet_id == planet_id) {
                    return Err(GameError::InvalidCommand(
                        "Besiedelte Planeten können nicht gecrackt werden.".to_string(),
                    ));
                }
                if self.state.empire.credits < 150 {
                    return Err(GameError::InvalidCommand(
                        "Planeten-Cracker kostet 150 Credits.".to_string(),
                    ));
                }
                let Some(planet) = self.state.galaxy.planet_mut(planet_id) else {
                    return Err(GameError::InvalidCommand(
                        "Planet nicht gefunden.".to_string(),
                    ));
                };
                if planet.cracked {
                    return Err(GameError::InvalidCommand(
                        "Dieser Planet wurde bereits zerlegt.".to_string(),
                    ));
                }
                planet.cracked = true;
                planet.minerals = MineralRichness::UltraRich;
                planet.deposit = Some(ResourceDeposit::RichOreVeins);
                self.state.empire.credits = self.state.empire.credits - 150 + 120;
                let alloys = GoodId("alloys".to_string());
                let entry = self.state.market.stockpile.entry(alloys).or_insert(0);
                *entry = entry.saturating_add(35).min(MAX_GOOD_STORAGE);
                Ok(vec![GameEvent::PlanetCracked {
                    system_id,
                    planet_id,
                }])
            }
            GameCommand::AdvanceAscensionPath { path } => {
                let current_tier = match self.state.empire.ascension_path {
                    None => 0,
                    Some((existing, tier)) if existing == path => tier,
                    Some((existing, _)) => {
                        return Err(GameError::InvalidCommand(format!(
                            "Aufstiegspfad ist bereits exklusiv auf {:?} festgelegt.",
                            existing
                        )));
                    }
                };
                if current_tier >= AscensionPath::MAX_TIER {
                    return Err(GameError::InvalidCommand(
                        "Aufstiegspfad ist bereits auf maximaler Stufe 3.".to_string(),
                    ));
                }
                let cost = AscensionPath::cost_for_next_tier(current_tier);
                if self.state.empire.influence < cost {
                    return Err(GameError::InvalidCommand(format!(
                        "Nicht genug Einfluss ({cost} benötigt)."
                    )));
                }
                self.state.empire.influence -= cost;
                self.state.empire.ascension_path = Some((path, current_tier + 1));
                Ok(vec![GameEvent::NoOpExecuted])
            }
            GameCommand::StartMegastructure {
                system_id,
                structure_id,
            } => megastructures::start_megastructure(
                &mut self.state,
                &self.db,
                system_id,
                structure_id,
            ),
            GameCommand::UpgradeMegastructure { system_id } => {
                megastructures::upgrade_megastructure(&mut self.state, &self.db, system_id)
            }
            GameCommand::SetColonyAutoBuild { colony_id, mode } => {
                self.set_colony_auto_build(colony_id, mode)
            }
            GameCommand::SetColonyGovernorFocus { colony_ids, mode } => {
                self.set_colony_governor_focus(colony_ids, mode)
            }
            GameCommand::SetRallyPoint {
                colony_id,
                target_system,
            } => self.set_rally_point(colony_id, target_system),
            GameCommand::QueueTerraform { colony_id } => self.queue_terraform(colony_id),
            GameCommand::ToggleAutoExplore { fleet_id } => self.toggle_auto_explore(fleet_id),
            GameCommand::ToggleFleetStandby { fleet_id } => self.toggle_fleet_standby(fleet_id),
            GameCommand::EndTurn => self.end_turn(),
        }
    }

    pub(super) fn execute_ai_command(
        &mut self,
        empire_id: EmpireId,
        cmd: GameCommand,
    ) -> Result<Vec<GameEvent>, GameError> {
        match cmd {
            GameCommand::QueueBuilding {
                colony_id,
                building_id,
            } => self.queue_building_for(empire_id, colony_id, building_id),
            GameCommand::QueueShip {
                colony_id,
                design_id,
            } => self.queue_ship_for(empire_id, colony_id, design_id),
            GameCommand::MoveFleet {
                fleet_id,
                target_system,
            } => self.move_fleet_for(empire_id, fleet_id, target_system),
            GameCommand::ColonizePlanet {
                fleet_id,
                planet_id,
            } => self.colonize_planet_for(empire_id, fleet_id, planet_id),
            GameCommand::SelectResearch { tech_id } => self.select_research_for(empire_id, tech_id),
            GameCommand::SetColonyFocus {
                colony_id,
                farmers,
                workers,
                scientists,
            } => {
                if self
                    .state
                    .colonies
                    .iter()
                    .any(|c| c.id == colony_id && c.owner == empire_id)
                {
                    self.set_colony_focus(colony_id, farmers, workers, scientists)
                } else {
                    Ok(Vec::new())
                }
            }
            GameCommand::BombardColony {
                fleet_id,
                colony_id,
            } => tactical::bombard_colony_for(&mut self.state, empire_id, fleet_id, colony_id),
            GameCommand::InvadeColony {
                fleet_id,
                colony_id,
            } => tactical::invade_colony_for(&mut self.state, empire_id, fleet_id, colony_id),
            _ => Ok(Vec::new()),
        }
    }

}
