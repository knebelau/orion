use crate::*;

impl GameEngine {
    pub(super) fn end_turn(&mut self) -> Result<Vec<GameEvent>, GameError> {
        if self.state.game_result.is_some() {
            return Err(GameError::InvalidCommand(
                "Das Spiel ist bereits beendet.".to_string(),
            ));
        }
        if self.state.active_tactical_combat.is_some() {
            return Err(GameError::InvalidCommand(
                "Aktive 2D-Taktikschlacht muss zuerst abgeschlossen werden.".to_string(),
            ));
        }
        if self.state.active_council.is_some() {
            return Err(GameError::InvalidCommand(
                "Die Abstimmung im Galaktischen Rat muss zuerst abgeschlossen werden.".to_string(),
            ));
        }
        if self.state.has_blocking_events() {
            return Err(GameError::InvalidCommand(
                "Offenes Pflicht-Event muss zuerst entschieden werden.".to_string(),
            ));
        }

        // M138: Vor Rundenwechsel Snapshot im Ringpuffer sichern (falls allow_turn_undo aktiv).
        self.push_turn_snapshot();
        self.state.bombarded_fleets_this_turn.clear();

        // 0. KI-Fraktionen generieren und führen ihre Runden-Kommandos aus.
        let ai_ids: Vec<EmpireId> = self.state.ai_empires.iter().map(|e| e.id).collect();
        for ai_id in ai_ids {
            let ai_cmds = ai::generate_ai_commands(&self.state, &self.db, ai_id);
            for cmd in ai_cmds {
                let _ = self.execute_ai_command(ai_id, cmd);
            }
        }

        let mut events = Vec::new();
        let mut credits_delta: i32 = 0;
        let mut research_delta: i32 = 0;
        let mut ai_deltas: Vec<(EmpireId, i32, i32)> = Vec::new();
        let mut newly_explored_systems = Vec::new();
        let mut built_ships: Vec<(ColonyId, SystemId, EmpireId, ShipDesignId)> = Vec::new();
        let mut built_freighters: Vec<(ColonyId, EmpireId)> = Vec::new();

        // 1a. Kolonie-Erträge vorab berechnen & Frachter-Nahrungsausgleich pro Imperium durchführen.
        let colony_count = self.state.colonies.len();
        let mut computed_yields: Vec<Option<(ColonyYields, RaceModifiers)>> =
            vec![None; colony_count];
        for (idx, colony) in self.state.colonies.iter().enumerate() {
            let Some(planet) = self.state.galaxy.planet(colony.planet_id) else {
                continue;
            };
            let (owner_modifiers, owner_tax) = self
                .state
                .empire_by_id(colony.owner)
                .map(|e| (e.effective_modifiers(), e.tax_rate))
                .unwrap_or_default();
            let yields =
                colony.yields_with_economy(planet, &self.db, &owner_modifiers, owner_tax);
            computed_yields[idx] = Some((yields, owner_modifiers));
        }

        // Frachter-Nahrungsausgleich: Überschuss-Kolonien speisen Mangel-Kolonien desselben Imperiums.
        let mut adjusted_food_net: Vec<i32> = computed_yields
            .iter()
            .map(|opt| opt.map_or(0, |(y, _)| y.food_net))
            .collect();
        let mut empire_ids: Vec<EmpireId> = vec![self.state.empire.id];
        empire_ids.extend(self.state.ai_empires.iter().map(|e| e.id));
        for eid in empire_ids {
            let freighter_capacity = self
                .state
                .empire_by_id(eid)
                .map_or(0, |e| (e.freighters * 2) as i32);
            if freighter_capacity <= 0 {
                continue;
            }
            let mut surplus_pool = 0_i32;
            for (idx, colony) in self.state.colonies.iter().enumerate() {
                if colony.owner == eid && adjusted_food_net[idx] > 0 {
                    surplus_pool += adjusted_food_net[idx];
                }
            }
            let mut remaining_ship = surplus_pool.min(freighter_capacity);
            if remaining_ship <= 0 {
                continue;
            }
            for (idx, colony) in self.state.colonies.iter().enumerate() {
                if colony.owner == eid && adjusted_food_net[idx] < 0 && remaining_ship > 0 {
                    let needed = -adjusted_food_net[idx];
                    let delivered = needed.min(remaining_ship);
                    adjusted_food_net[idx] += delivered;
                    remaining_ship -= delivered;
                }
            }
        }

        // 1b. Kolonien verarbeiten (Erträge, Bauqueue, Housing & Wachstum).
        let mut terraformed_colonies = Vec::new();
        for (idx, colony) in self.state.colonies.iter_mut().enumerate() {
            let Some((yields, owner_modifiers)) = computed_yields[idx] else {
                continue;
            };

            if colony.owner == self.state.empire.id {
                credits_delta += yields.credits;
                research_delta += yields.research;
            } else if let Some((_, cr, rp)) = ai_deltas.iter_mut().find(|(id, _, _)| *id == colony.owner)
            {
                *cr += yields.credits;
                *rp += yields.research;
            } else {
                ai_deltas.push((colony.owner, yields.credits, yields.research));
            }

            let completed =
                colony.advance_build_queue(yields.production, &self.db, &self.state.ship_designs);
            for target in completed {
                match target {
                    BuildTarget::Building(building_id) => {
                        events.push(GameEvent::BuildingCompleted {
                            colony_id: colony.id,
                            building_id,
                        });
                    }
                    BuildTarget::Ship(design_id) => {
                        built_ships.push((colony.id, colony.system_id, colony.owner, design_id));
                    }
                    BuildTarget::Freighter => {
                        built_freighters.push((colony.id, colony.owner));
                    }
                    BuildTarget::Terraform => {
                        terraformed_colonies.push(colony.id);
                    }
                    BuildTarget::Endless(_) => {}
                }
            }

            if yields.housing_growth_bonus > 0 && colony.population < colony.max_population {
                colony.growth_progress += yields.housing_growth_bonus;
            }

            if let Some(new_population) = colony
                .advance_population_with_modifiers(adjusted_food_net[idx], &owner_modifiers)
            {
                events.push(GameEvent::ColonyPopulationChanged {
                    colony_id: colony.id,
                    new_population,
                });
            }

            // M41: Kolonie-Auto-Verwalter füllt leere Bauschleife automatisch.
            if colony.owner == self.state.empire.id
                && colony.auto_build != ColonyAutoBuild::Manual
                && colony.build_queue.is_empty()
            {
                if let Some(next_bld) = colony
                    .pick_auto_build_building(&self.state.empire.research.unlocked_techs, &self.db)
                {
                    colony.build_queue.push(BuildQueueItem {
                        target: BuildTarget::Building(next_bld.clone()),
                        progress: 0,
                    });
                    events.push(GameEvent::BuildingQueued {
                        colony_id: colony.id,
                        building_id: next_bld,
                    });
                }
            }
        }

        for (colony_id, owner) in built_freighters {
            if let Some(emp) = self.state.empire_by_id_mut(owner) {
                emp.freighters += FREIGHTERS_PER_BUILD;
            }
            events.push(GameEvent::FreightersBuilt {
                colony_id,
                count: FREIGHTERS_PER_BUILD,
            });
        }

        for colony_id in terraformed_colonies {
            if let Some(ev) = self.apply_terraform(colony_id) {
                events.push(ev);
            }
        }

        // Fertiggestellte Schiffe als neue Flotten im Orbit der jeweiligen Kolonie spawnen
        // und bei gesetztem Sammelpunkt (M41) automatisch dorthin entsenden.
        for (colony_id, system_id, owner, design_id) in built_ships {
            if let Some(design) = self.state.ship_design(design_id).cloned() {
                let fleet_id = FleetId(self.state.next_fleet_id);
                self.state.next_fleet_id += 1;
                let ship_id = ShipId(self.state.next_ship_id);
                self.state.next_ship_id += 1;
                let ship = Ship::from_design(ship_id, &design);
                let ship_speed = ship.speed;

                let rally_dst = self
                    .state
                    .colonies
                    .iter()
                    .find(|c| c.id == colony_id)
                    .and_then(|c| c.rally_point);

                let mut status = FleetStatus::Orbiting(system_id);
                if owner == self.state.empire.id {
                    if let Some(dst) = rally_dst {
                        if dst != system_id && self.is_system_in_player_fuel_range(dst) {
                            if let (Some(a), Some(b)) = (
                                self.state.galaxy.system(system_id),
                                self.state.galaxy.system(dst),
                            ) {
                                let dist = (a.x - b.x).hypot(a.y - b.y);
                                let speed = (ship_speed * 20.0).max(1.0);
                                let turns = (dist / speed).ceil().max(1.0) as u32;
                                status = FleetStatus::InTransit {
                                    origin: system_id,
                                    destination: dst,
                                    turns_remaining: turns,
                                    total_turns: turns,
                                };
                                self.state.rally_fleets.insert(fleet_id);
                            }
                        }
                    }
                }

                self.state.fleets.push(Fleet {
                    id: fleet_id,
                    owner,
                    name: format!("{} #{}", design.name, fleet_id.0),
                    ships: vec![ship],
                    status,
                });

                events.push(GameEvent::ShipBuilt {
                    colony_id,
                    fleet_id,
                    ship_id,
                    design_id,
                });
            }
        }

        // 2. Flotten bewegen & neu erreichte Systeme aufdecken (M54: 3-stufiger Fog of War).
        let mut arrived_for_exploration: Vec<(EmpireId, SystemId)> = Vec::new();
        for fleet in &mut self.state.fleets {
            if let FleetStatus::InTransit {
                origin,
                destination,
                turns_remaining,
                total_turns,
            } = fleet.status
            {
                let next_remaining = turns_remaining.saturating_sub(1);
                if next_remaining == 0 {
                    fleet.status = FleetStatus::Orbiting(destination);
                    events.push(GameEvent::FleetArrived {
                        fleet_id: fleet.id,
                        system_id: destination,
                    });
                    arrived_for_exploration.push((fleet.owner, destination));
                } else {
                    fleet.status = FleetStatus::InTransit {
                        origin,
                        destination,
                        turns_remaining: next_remaining,
                        total_turns,
                    };
                }
            }
        }
        let player_id = self.state.empire.id;
        for (owner, destination) in arrived_for_exploration {
            let newly = self.state.mark_system_explored(owner, destination);
            if owner == player_id && newly {
                newly_explored_systems.push(destination);
                events.push(GameEvent::SystemExplored {
                    system_id: destination,
                });
            }
        }

        // M41: Eingetroffene Sammelpunkt-Flotten automatisch mit bestehenden eigenen Flotten im Orbit vereinen.
        let arrived_rally: Vec<(FleetId, SystemId)> = self
            .state
            .fleets
            .iter()
            .filter_map(|f| {
                if f.owner == self.state.empire.id && self.state.rally_fleets.contains(&f.id) {
                    f.orbiting_system().map(|sys| (f.id, sys))
                } else {
                    None
                }
            })
            .collect();
        for (src_id, sys_id) in arrived_rally {
            self.state.rally_fleets.remove(&src_id);
            let target_id = self
                .state
                .fleets
                .iter()
                .find(|f| {
                    f.owner == self.state.empire.id
                        && f.id != src_id
                        && f.orbiting_system() == Some(sys_id)
                })
                .map(|f| f.id);
            if let Some(dst_id) = target_id {
                if let Some(src_pos) = self.state.fleets.iter().position(|f| f.id == src_id) {
                    let mut ships = self.state.fleets.remove(src_pos).ships;
                    if let Some(dst) = self.state.fleets.iter_mut().find(|f| f.id == dst_id) {
                        dst.ships.append(&mut ships);
                    }
                }
            }
        }

        // 2b. Raumkämpfe in Systemen mit feindlichen Flotten/Sternenbasen auswerten.
        if self.state.tactical_combat_enabled {
            if let Some(ev) = tactical::start_next_tactical_battle(&mut self.state) {
                events.push(ev);
            }
        } else {
            events.extend(combat::resolve_system_combats(&mut self.state));
        }

        // 2b+. Mehr-Sprung-Hyperraum-Routen fortsetzen (M60) & Auto-Explore-Flotten steuern (M55).
        self.advance_fleet_routes(&mut events);
        self.process_auto_explore_fleets(&mut events);

        // 2c. Diplomatie & Handelsabkommen + Endgame-Krise (M42) fortschreiben.
        let (trade_bonus, ai_trade_bonuses) = diplomacy::advance_diplomacy_turn(&mut self.state);
        let crisis_events = diplomacy::advance_crisis_turn(&mut self.state);
        events.extend(crisis_events);
        let midgame_events = diplomacy::advance_midgame_and_precursor_turn(&mut self.state);
        events.extend(midgame_events);
        credits_delta += trade_bonus;
        for (ai_id, bonus) in ai_trade_bonuses {
            if let Some((_, cr, _)) = ai_deltas.iter_mut().find(|(id, _, _)| *id == ai_id) {
                *cr += bonus;
            } else {
                ai_deltas.push((ai_id, bonus, 0));
            }
        }

        // 2d. Anführer-Unterhalt, Kolonie-Verwalter-Boni, XP & Spionage fortschreiben.
        let mut gov_credits = 0_i32;
        let mut gov_research = 0_i32;
        for leader in &self.state.hired_leaders {
            if let LeaderAssignment::Colony(cid) = leader.assignment {
                if self
                    .state
                    .colonies
                    .iter()
                    .any(|c| c.id == cid && c.owner == self.state.empire.id)
                {
                    gov_credits += leader.effective_credits();
                    gov_research += leader.effective_research();
                }
            }
            let (c_cr, c_rp, _) = leader.council_bonuses();
            gov_credits += c_cr;
            gov_research += c_rp;
        }
        let (leader_upkeep, leader_events) = leaders::advance_leaders_turn(&mut self.state);
        let (spy_upkeep, spy_events) = espionage::advance_espionage_turn(&mut self.state, &self.db);
        let (route_cr, market_events) = market::advance_market_turn(&mut self.state, &self.db);
        let (mega_cr, mega_rp, mega_events) =
            megastructures::advance_megastructures_turn(&mut self.state, &self.db);
        let arch_events = archaeology::advance_archaeology_turn(&mut self.state);
        events.extend(arch_events);
        let edict_upkeep = self.state.empire.edict_upkeep();
        credits_delta +=
            gov_credits + mega_cr + route_cr - leader_upkeep - spy_upkeep - edict_upkeep;
        research_delta += gov_research + mega_rp;
        // M68/M72: Einfluss pro Runde inkl. innenpolitischer Fraktionen gutschreiben
        let player_colonies = self
            .state
            .colonies
            .iter()
            .filter(|c| c.owner == self.state.empire.id)
            .count();
        let inf_gain = (politics::influence_per_turn_for_colonies(player_colonies)
            + politics::total_faction_influence_delta(&self.state))
        .max(0);
        self.state.empire.influence += inf_gain;
        self.state.federation_fleet_cooldown =
            self.state.federation_fleet_cooldown.saturating_sub(1);
        events.extend(leader_events);
        events.extend(spy_events);
        events.extend(market_events);
        events.extend(mega_events);

        self.state.empire.credits += credits_delta;
        self.state.empire.research_points += research_delta;

        // KI-Ressourcen & KI-Forschung fortschreiben.
        for (ai_id, ai_cr, ai_rp) in ai_deltas {
            if let Some(ai_emp) = self.state.empire_by_id_mut(ai_id) {
                ai_emp.credits += ai_cr;
                ai_emp.research_points += ai_rp;
                let ai_creative = ai_emp.modifiers.creative;
                ai_emp.research.advance(ai_rp, &self.db, ai_creative);
            }
        }

        // 3. Forschungspunkte in alle aktiven Disziplin-Slots investieren (M80).
        let mut tech_completed = false;
        let player_creative = self.state.empire.modifiers.creative;
        let completed_techs =
            self.state
                .empire
                .research
                .advance_all(research_delta, &self.db, player_creative);
        for tech_id in completed_techs {
            tech_completed = true;
            events.push(GameEvent::TechResearched { tech_id });
        }

        self.state.turn += 1;
        self.state.record_history_snapshot(&self.db);

        // 4. Events für Erkundungen, Tech-Abschluss und Rundenstart auswerten.
        for system_id in newly_explored_systems {
            events.extend(events::trigger_events(
                EventTrigger::OnSystemExplored,
                EventContext {
                    system_id: Some(system_id),
                    ..EventContext::default()
                },
                &mut self.state,
                &self.db,
            ));
        }

        if tech_completed {
            events.extend(events::trigger_events(
                EventTrigger::OnTechResearched,
                EventContext::default(),
                &mut self.state,
                &self.db,
            ));
        }

        events.extend(events::trigger_events(
            EventTrigger::OnTurnStart,
            EventContext::default(),
            &mut self.state,
            &self.db,
        ));

        // 5. Sieg-/Niederlage-Bedingungen & Galaktischen Rat prüfen.
        if let Some(result) = self.evaluate_victory_conditions() {
            self.state.game_result = Some(result.clone());
            events.push(GameEvent::GameEnded { result });
        } else if let Some(council_ev) = espionage::maybe_convene_council(&mut self.state) {
            events.push(council_ev);
        }

        events.push(GameEvent::TurnEnded {
            new_turn: self.state.turn,
            credits_delta,
            research_delta,
        });

        Ok(events)
    }

    pub(super) fn evaluate_victory_conditions(&self) -> Option<GameResult> {
        let player_id = self.state.empire.id;
        let player_colonies = self
            .state
            .colonies
            .iter()
            .filter(|c| c.owner == player_id)
            .count();

        if player_colonies == 0 {
            let winner = self
                .state
                .ai_empires
                .iter()
                .filter(|ai| self.state.colonies.iter().any(|c| c.owner == ai.id))
                .max_by_key(|ai| self.state.empire_score(ai.id))
                .or_else(|| self.state.ai_empires.first())
                .map_or((PIRATE_EMPIRE_ID, "Gegner".to_string()), |ai| {
                    (ai.id, ai.name.clone())
                });
            return Some(GameResult {
                winner: winner.0,
                winner_name: winner.1,
                kind: VictoryKind::Conquest,
                turn: self.state.turn,
            });
        }

        if !self.state.ai_empires.is_empty() {
            let surviving_ai_colonies = self
                .state
                .colonies
                .iter()
                .filter(|c| self.state.ai_empires.iter().any(|ai| ai.id == c.owner))
                .count();
            if surviving_ai_colonies == 0 {
                return Some(GameResult {
                    winner: player_id,
                    winner_name: self.state.empire.name.clone(),
                    kind: VictoryKind::Conquest,
                    turn: self.state.turn,
                });
            }
        }

        if !self.db.techs.is_empty() {
            if self.state.empire.research.has_completed_tech_tree(&self.db) {
                return Some(GameResult {
                    winner: player_id,
                    winner_name: self.state.empire.name.clone(),
                    kind: VictoryKind::Technology,
                    turn: self.state.turn,
                });
            }
            for ai in &self.state.ai_empires {
                if ai.research.has_completed_tech_tree(&self.db) {
                    return Some(GameResult {
                        winner: ai.id,
                        winner_name: ai.name.clone(),
                        kind: VictoryKind::Technology,
                        turn: self.state.turn,
                    });
                }
            }
        }

        // M102: Optionaler Punktesieg bei Erreichen des Rundenlimits (falls nicht im Endlos-Modus)
        if !self.state.endless_mode {
            if let Some(limit) = self.state.turn_limit {
                if self.state.turn >= limit {
                    let mut best = (
                        self.state.empire.id,
                        self.state.empire.name.clone(),
                        self.state.empire_score(self.state.empire.id),
                    );
                    for ai in &self.state.ai_empires {
                        let sc = self.state.empire_score(ai.id);
                        if sc > best.2 {
                            best = (ai.id, ai.name.clone(), sc);
                        }
                    }
                    return Some(GameResult {
                        winner: best.0,
                        winner_name: best.1,
                        kind: VictoryKind::Score,
                        turn: self.state.turn,
                    });
                }
            }
        }

        None
    }
}
