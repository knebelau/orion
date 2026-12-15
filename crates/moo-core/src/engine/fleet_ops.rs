use crate::*;

impl GameEngine {
    pub(super) fn move_fleet_for(
        &mut self,
        empire_id: EmpireId,
        fleet_id: FleetId,
        target_system: SystemId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(dest) = self.state.galaxy.system(target_system).cloned() else {
            return Err(GameError::InvalidCommand(format!(
                "Zielsystem {:?} existiert nicht.",
                target_system
            )));
        };

        let Some(fleet_idx) = self.state.fleets.iter().position(|f| f.id == fleet_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Flotte {:?} existiert nicht.",
                fleet_id
            )));
        };

        if self.state.fleets[fleet_idx].owner != empire_id {
            return Err(GameError::InvalidCommand(
                "Fremde Flotten können nicht gesteuert werden.".to_string(),
            ));
        }

        let origin_id = match self.state.fleets[fleet_idx].status {
            FleetStatus::Orbiting(sys) => sys,
            FleetStatus::InTransit { .. } => {
                return Err(GameError::InvalidCommand(
                    "Flotte befindet sich bereits im Transit.".to_string(),
                ));
            }
        };

        if origin_id == target_system {
            return Err(GameError::InvalidCommand(
                "Flotte befindet sich bereits in diesem System.".to_string(),
            ));
        }

        // M60: Im Hyperraum-Modus kürzesten Pfad über Hyperraum-Korridore bestimmen & Mehr-Sprung-Route merken.
        let (first_hop, remaining_hops) = if self.state.galaxy.hyperlane_mode {
            let Some(path) = self
                .state
                .galaxy
                .find_hyperlane_path(origin_id, target_system)
            else {
                return Err(GameError::InvalidCommand(format!(
                    "Kein Hyperraum-Pfad zu '{}' gefunden.",
                    dest.name
                )));
            };
            if path.len() < 2 {
                return Err(GameError::InvalidCommand(
                    "Flotte befindet sich bereits im Zielsystem.".to_string(),
                ));
            }
            (path[1], path[2..].to_vec())
        } else {
            (target_system, Vec::new())
        };

        let Some(first_dest) = self.state.galaxy.system(first_hop).cloned() else {
            return Err(GameError::InvalidCommand(format!(
                "Zielsystem {:?} nicht gefunden.",
                first_hop
            )));
        };

        let via_wormhole = self
            .state
            .galaxy
            .are_wormhole_connected(origin_id, first_hop)
            || self.state.are_jump_gates_linked(origin_id, first_hop);
        if !via_wormhole
            && !self
                .state
                .is_system_in_fleet_fuel_range(fleet_id, target_system)
        {
            return Err(GameError::InvalidCommand(format!(
                "Zielsystem '{}' liegt außerhalb der Treibstoff-Reichweite ({:.0}).",
                dest.name,
                self.state.fleet_fuel_range(fleet_id)
            )));
        }

        let Some(origin) = self.state.galaxy.system(origin_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Startsystem {:?} nicht gefunden.",
                origin_id
            )));
        };

        let speed = self.state.fleets[fleet_idx].speed();
        let turns = if via_wormhole {
            1
        } else {
            calculate_travel_turns(origin, &first_dest, speed)
        };

        self.state.fleets[fleet_idx].status = FleetStatus::InTransit {
            origin: origin_id,
            destination: first_hop,
            turns_remaining: turns,
            total_turns: turns,
        };
        if remaining_hops.is_empty() {
            self.state.fleet_routes.remove(&fleet_id);
        } else {
            self.state.fleet_routes.insert(fleet_id, remaining_hops);
        }
        if empire_id == self.state.empire.id {
            self.state.auto_explore_fleets.remove(&fleet_id);
            self.state.standby_fleets.remove(&fleet_id);
        }

        Ok(vec![GameEvent::FleetDeparted {
            fleet_id,
            origin: origin_id,
            destination: first_hop,
            turns,
        }])
    }

    /// Schaltet den Auto-Erkunden-Modus einer Spieler-Flotte um (M55).
    /// Wenn die Flotte im Orbit ist und Auto-Erkunden aktiviert wird, startet sie sofort zum nächsten Ziel.
    pub(super) fn toggle_auto_explore(&mut self, fleet_id: FleetId) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(fleet) = self
            .state
            .fleets
            .iter()
            .find(|f| f.id == fleet_id && f.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Eigene Flotte {:?} nicht gefunden.",
                fleet_id
            )));
        };

        if self.state.auto_explore_fleets.remove(&fleet_id) {
            return Ok(vec![GameEvent::AutoExploreToggled {
                fleet_id,
                enabled: false,
            }]);
        }

        let is_orbiting = fleet.orbiting_system().is_some();
        self.state.standby_fleets.remove(&fleet_id);
        self.state.auto_explore_fleets.insert(fleet_id);
        let mut events = vec![GameEvent::AutoExploreToggled {
            fleet_id,
            enabled: true,
        }];

        if is_orbiting {
            self.dispatch_auto_explore_fleet(fleet_id, &mut events);
        }
        Ok(events)
    }

    /// Schaltet den Wartestatus (Standby) einer eigenen Flotte um.
    /// Im Wartestatus wird die Flotte nicht mehr als untätige/bereite Flotte gemeldet.
    pub(super) fn toggle_fleet_standby(
        &mut self,
        fleet_id: FleetId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let exists = self
            .state
            .fleets
            .iter()
            .any(|f| f.id == fleet_id && f.owner == player_id);
        if !exists {
            return Err(GameError::InvalidCommand(format!(
                "Eigene Flotte {:?} nicht gefunden.",
                fleet_id
            )));
        }

        if self.state.standby_fleets.remove(&fleet_id) {
            return Ok(vec![GameEvent::FleetStandbyToggled {
                fleet_id,
                enabled: false,
            }]);
        }

        self.state.auto_explore_fleets.remove(&fleet_id);
        self.state.standby_fleets.insert(fleet_id);
        Ok(vec![GameEvent::FleetStandbyToggled {
            fleet_id,
            enabled: true,
        }])
    }

    /// Wählt für eine orbitierende Auto-Explore-Flotte deterministisch das nächste sichere `Detected`-Ziel
    /// in Treibstoffreichweite oder schaltet Auto-Erkunden ab, wenn keine Ziele mehr erreichbar sind.
    pub(super) fn dispatch_auto_explore_fleet(&mut self, fleet_id: FleetId, events: &mut Vec<GameEvent>) {
        let player_id = self.state.empire.id;
        let Some(fleet_idx) = self
            .state
            .fleets
            .iter()
            .position(|f| f.id == fleet_id && f.owner == player_id)
        else {
            self.state.auto_explore_fleets.remove(&fleet_id);
            return;
        };
        let Some(origin_id) = self.state.fleets[fleet_idx].orbiting_system() else {
            return;
        };
        let Some(origin) = self.state.galaxy.system(origin_id).cloned() else {
            return;
        };

        // Bereits von eigenen Flotten im Transit angeflogene Ziele bevorzugen wir zu vermeiden.
        let claimed: std::collections::BTreeSet<SystemId> = self
            .state
            .fleets
            .iter()
            .filter_map(|f| {
                if f.owner == player_id {
                    match f.status {
                        FleetStatus::InTransit { destination, .. } => Some(destination),
                        FleetStatus::Orbiting(_) => None,
                    }
                } else {
                    None
                }
            })
            .collect();

        // Sichere Detected-Systeme in Reichweite sammeln (ohne bekannte feindliche Wächter/Flotten).
        let mut candidates: Vec<(bool, f32, SystemId)> = self
            .state
            .detected_systems
            .iter()
            .copied()
            .filter_map(|sys_id| {
                if sys_id == origin_id {
                    return None;
                }
                let via_wormhole = self
                    .state
                    .galaxy
                    .are_wormhole_connected(origin_id, sys_id);
                if !via_wormhole && !self.state.is_system_in_fleet_fuel_range(fleet_id, sys_id) {
                    return None;
                }
                let has_known_hostile = self.state.fleets_orbiting(sys_id).into_iter().any(|f| {
                    f.owner != player_id
                        && self.state.is_fleet_visible(f)
                        && !self.state.relations.iter().any(|r| {
                            r.empire_id == f.owner
                                && r.stance == crate::DiplomaticStance::Alliance
                        })
                });
                if has_known_hostile {
                    return None;
                }
                let dest = self.state.galaxy.system(sys_id)?;
                let dist = (dest.x - origin.x).hypot(dest.y - origin.y);
                let is_claimed = claimed.contains(&sys_id);
                Some((is_claimed, dist, sys_id))
            })
            .collect();

        candidates.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then_with(|| a.1.total_cmp(&b.1))
                .then_with(|| a.2.cmp(&b.2))
        });

        let Some((_, _, target_system)) = candidates.first().copied() else {
            self.state.auto_explore_fleets.remove(&fleet_id);
            events.push(GameEvent::AutoExploreToggled {
                fleet_id,
                enabled: false,
            });
            return;
        };

        if let Some(dest) = self.state.galaxy.system(target_system).cloned() {
            let via_wormhole = self
                .state
                .galaxy
                .are_wormhole_connected(origin_id, target_system);
            let speed = self.state.fleets[fleet_idx].speed();
            let turns = if via_wormhole {
                1
            } else {
                calculate_travel_turns(&origin, &dest, speed)
            };
            self.state.fleets[fleet_idx].status = FleetStatus::InTransit {
                origin: origin_id,
                destination: target_system,
                turns_remaining: turns,
                total_turns: turns,
            };
            events.push(GameEvent::FleetDeparted {
                fleet_id,
                origin: origin_id,
                destination: target_system,
                turns,
            });
        }
    }

    /// Setzt geplante Mehr-Sprung-Hyperraum-Routen für eingetroffene, überlebende Flotten fort (M60).
    pub(super) fn advance_fleet_routes(&mut self, events: &mut Vec<GameEvent>) {
        // Zerstörte Flotten aus der Routen-Tabelle entfernen.
        self.state
            .fleet_routes
            .retain(|fid, hops| !hops.is_empty() && self.state.fleets.iter().any(|f| f.id == *fid));

        let active_battle_sys = self
            .state
            .active_tactical_combat
            .as_ref()
            .map(|b| b.system_id);
        let routed_ids: Vec<FleetId> = self.state.fleet_routes.keys().copied().collect();
        for fleet_id in routed_ids {
            let Some(fleet_idx) = self.state.fleets.iter().position(|f| f.id == fleet_id) else {
                self.state.fleet_routes.remove(&fleet_id);
                continue;
            };
            let Some(origin_id) = self.state.fleets[fleet_idx].orbiting_system() else {
                continue;
            };
            if active_battle_sys == Some(origin_id) {
                continue;
            }
            let next_hop = self
                .state
                .fleet_routes
                .get_mut(&fleet_id)
                .and_then(|hops| if hops.is_empty() { None } else { Some(hops.remove(0)) });
            if self
                .state
                .fleet_routes
                .get(&fleet_id)
                .is_some_and(Vec::is_empty)
            {
                self.state.fleet_routes.remove(&fleet_id);
            }
            let Some(hop_id) = next_hop else {
                continue;
            };
            if hop_id == origin_id {
                continue;
            }
            let (Some(orig), Some(dest)) = (
                self.state.galaxy.system(origin_id).cloned(),
                self.state.galaxy.system(hop_id).cloned(),
            ) else {
                continue;
            };
            let via_wormhole = self.state.galaxy.are_wormhole_connected(origin_id, hop_id);
            let speed = self.state.fleets[fleet_idx].speed();
            let turns = if via_wormhole {
                1
            } else {
                calculate_travel_turns(&orig, &dest, speed)
            };
            self.state.fleets[fleet_idx].status = FleetStatus::InTransit {
                origin: origin_id,
                destination: hop_id,
                turns_remaining: turns,
                total_turns: turns,
            };
            events.push(GameEvent::FleetDeparted {
                fleet_id,
                origin: origin_id,
                destination: hop_id,
                turns,
            });
        }
    }

    /// Verarbeitet alle aktiven Auto-Explore-Flotten des Spielers beim Rundenende (M55).
    pub(super) fn process_auto_explore_fleets(&mut self, events: &mut Vec<GameEvent>) {
        let player_id = self.state.empire.id;
        // Zerstörte oder nicht mehr eigene Flotten bereinigen.
        self.state.auto_explore_fleets.retain(|fid| {
            self.state
                .fleets
                .iter()
                .any(|f| f.id == *fid && f.owner == player_id)
        });
        self.state.standby_fleets.retain(|fid| {
            self.state
                .fleets
                .iter()
                .any(|f| f.id == *fid && f.owner == player_id)
        });
        let active_battle_sys = self
            .state
            .active_tactical_combat
            .as_ref()
            .map(|b| b.system_id);
        let active_ids: Vec<FleetId> = self.state.auto_explore_fleets.iter().copied().collect();
        for fleet_id in active_ids {
            if let Some(sys_id) = active_battle_sys {
                if self
                    .state
                    .fleet(fleet_id)
                    .is_some_and(|f| f.orbiting_system() == Some(sys_id))
                {
                    continue;
                }
            }
            self.dispatch_auto_explore_fleet(fleet_id, events);
        }
    }

    pub(super) fn split_fleet(
        &mut self,
        fleet_id: FleetId,
        ship_id: ShipId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(fleet_idx) = self
            .state
            .fleets
            .iter()
            .position(|f| f.id == fleet_id && f.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Flotte {:?} nicht gefunden.",
                fleet_id
            )));
        };

        let system_id = match self.state.fleets[fleet_idx].status {
            FleetStatus::Orbiting(sys) => sys,
            FleetStatus::InTransit { .. } => {
                return Err(GameError::InvalidCommand(
                    "Flotten im Transit können nicht aufgeteilt werden.".to_string(),
                ));
            }
        };

        if self.state.fleets[fleet_idx].ships.len() < 2 {
            return Err(GameError::InvalidCommand(
                "Eine Flotte benötigt mindestens 2 Schiffe zum Aufteilen.".to_string(),
            ));
        }

        let Some(ship_pos) = self.state.fleets[fleet_idx]
            .ships
            .iter()
            .position(|s| s.id == ship_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Schiff {:?} nicht in Flotte {:?}.",
                ship_id, fleet_id
            )));
        };

        let ship = self.state.fleets[fleet_idx].ships.remove(ship_pos);
        let new_fleet_id = FleetId(self.state.next_fleet_id);
        self.state.next_fleet_id += 1;
        let new_name = format!("{} #{}", ship.name, new_fleet_id.0);
        self.state.fleets.push(Fleet {
            id: new_fleet_id,
            owner: player_id,
            name: new_name,
            ships: vec![ship],
            status: FleetStatus::Orbiting(system_id),
        });

        Ok(vec![GameEvent::FleetSplit {
            source_fleet: fleet_id,
            new_fleet: new_fleet_id,
            ship_id,
        }])
    }

    pub(super) fn merge_fleets(
        &mut self,
        source_fleet: FleetId,
        target_fleet: FleetId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        if source_fleet == target_fleet {
            return Err(GameError::InvalidCommand(
                "Quell- und Zielflotte müssen unterschiedlich sein.".to_string(),
            ));
        }

        let Some(src_idx) = self
            .state
            .fleets
            .iter()
            .position(|f| f.id == source_fleet && f.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Quellflotte {:?} nicht gefunden.",
                source_fleet
            )));
        };
        let Some(dst_idx) = self
            .state
            .fleets
            .iter()
            .position(|f| f.id == target_fleet && f.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Zielflotte {:?} nicht gefunden.",
                target_fleet
            )));
        };

        let (Some(src_sys), Some(dst_sys)) = (
            self.state.fleets[src_idx].orbiting_system(),
            self.state.fleets[dst_idx].orbiting_system(),
        ) else {
            return Err(GameError::InvalidCommand(
                "Nur Flotten im Orbit können zusammengelegt werden.".to_string(),
            ));
        };

        if src_sys != dst_sys {
            return Err(GameError::InvalidCommand(
                "Beide Flotten müssen im selben Sternensystem sein.".to_string(),
            ));
        }

        let moved_ships = std::mem::take(&mut self.state.fleets[src_idx].ships);
        self.state.fleets[dst_idx].ships.extend(moved_ships);
        self.state.fleets.remove(src_idx);

        Ok(vec![GameEvent::FleetsMerged {
            source_fleet,
            target_fleet,
        }])
    }

    pub(super) fn scrap_ship(
        &mut self,
        fleet_id: FleetId,
        ship_id: ShipId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let player_id = self.state.empire.id;
        let Some(fleet_idx) = self
            .state
            .fleets
            .iter()
            .position(|f| f.id == fleet_id && f.owner == player_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Flotte {:?} nicht gefunden.",
                fleet_id
            )));
        };

        if self.state.fleets[fleet_idx].orbiting_system().is_none() {
            return Err(GameError::InvalidCommand(
                "Schiffe im Transit können nicht verschrottet werden.".to_string(),
            ));
        }

        let Some(ship_pos) = self.state.fleets[fleet_idx]
            .ships
            .iter()
            .position(|s| s.id == ship_id)
        else {
            return Err(GameError::InvalidCommand(format!(
                "Schiff {:?} nicht in Flotte {:?}.",
                ship_id, fleet_id
            )));
        };

        let ship = self.state.fleets[fleet_idx].ships.remove(ship_pos);
        let credits_gained = (ship.max_hp / 2).max(5) as i32;
        self.state.empire.credits += credits_gained;

        if self.state.fleets[fleet_idx].ships.is_empty() {
            self.state.fleets.remove(fleet_idx);
        }

        Ok(vec![GameEvent::ShipScrapped {
            fleet_id,
            ship_id,
            credits_gained,
        }])
    }

    pub(super) fn scrap_ships(&mut self, ships: Vec<(FleetId, ShipId)>) -> Result<Vec<GameEvent>, GameError> {
        if ships.is_empty() {
            return Err(GameError::InvalidCommand(
                "Keine Schiffe zum Verschrotten ausgewählt.".to_string(),
            ));
        }
        let player_id = self.state.empire.id;
        // Vorab atomar validieren, damit bei ungültigem Eintrag kein Teilzustand entsteht.
        for &(fleet_id, ship_id) in &ships {
            let Some(fleet) = self
                .state
                .fleets
                .iter()
                .find(|f| f.id == fleet_id && f.owner == player_id)
            else {
                return Err(GameError::InvalidCommand(format!(
                    "Flotte {:?} nicht gefunden.",
                    fleet_id
                )));
            };
            if fleet.orbiting_system().is_none() {
                return Err(GameError::InvalidCommand(
                    "Schiffe im Transit können nicht verschrottet werden.".to_string(),
                ));
            }
            if !fleet.ships.iter().any(|s| s.id == ship_id) {
                return Err(GameError::InvalidCommand(format!(
                    "Schiff {:?} nicht in Flotte {:?}.",
                    ship_id, fleet_id
                )));
            }
        }
        let mut all_events = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for (fleet_id, ship_id) in ships {
            if seen.insert((fleet_id.0, ship_id.0)) {
                all_events.extend(self.scrap_ship(fleet_id, ship_id)?);
            }
        }
        Ok(all_events)
    }

    pub(super) fn colonize_planet_for(
        &mut self,
        empire_id: EmpireId,
        fleet_id: FleetId,
        planet_id: PlanetId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(fleet_idx) = self.state.fleets.iter().position(|f| f.id == fleet_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Flotte {:?} existiert nicht.",
                fleet_id
            )));
        };

        if self.state.fleets[fleet_idx].owner != empire_id {
            return Err(GameError::InvalidCommand(
                "Fremde Flotten können nicht kolonisieren.".to_string(),
            ));
        }

        let Some(system_id) = self.state.fleets[fleet_idx].orbiting_system() else {
            return Err(GameError::InvalidCommand(
                "Flotte muss im Orbit eines Systems sein, um zu kolonisieren.".to_string(),
            ));
        };

        let Some(colony_ship_idx) = self.state.fleets[fleet_idx]
            .ships
            .iter()
            .position(|s| s.can_colonize)
        else {
            return Err(GameError::InvalidCommand(
                "Diese Flotte enthält kein Kolonieschiff.".to_string(),
            ));
        };

        let Some(system) = self.state.galaxy.system(system_id) else {
            return Err(GameError::InvalidCommand(format!(
                "System {:?} existiert nicht.",
                system_id
            )));
        };

        let Some(planet) = system.planets.iter().find(|p| p.id == planet_id).cloned() else {
            return Err(GameError::InvalidCommand(
                "Der gewählte Planet befindet sich nicht im aktuellen System der Flotte."
                    .to_string(),
            ));
        };

        if self.state.colony_on_planet(planet_id).is_some() {
            return Err(GameError::InvalidCommand(
                "Dieser Planet ist bereits kolonisiert.".to_string(),
            ));
        }

        // Kolonieschiff verbrauchen; leere Flotte entfernen.
        self.state.fleets[fleet_idx].ships.remove(colony_ship_idx);
        if self.state.fleets[fleet_idx].ships.is_empty() {
            self.state.fleets.remove(fleet_idx);
        }

        let colony_id = ColonyId(self.state.next_colony_id);
        self.state.next_colony_id += 1;

        let max_pop_bonus = self
            .state
            .empire_by_id(empire_id)
            .map_or(0, |e| e.modifiers.max_pop_bonus);
        let mut new_colony = Colony::new_outpost(colony_id, system_id, &planet, empire_id);
        new_colony.apply_max_pop_bonus(max_pop_bonus);
        self.state.colonies.push(new_colony);
        self.state.mark_system_explored(empire_id, system_id);

        let mut emitted = vec![GameEvent::PlanetColonized {
            colony_id,
            system_id,
            planet_id,
        }];
        if empire_id == self.state.empire.id {
            emitted.extend(events::trigger_events(
                EventTrigger::OnColonyFounded,
                EventContext {
                    system_id: Some(system_id),
                    planet_id: Some(planet_id),
                    colony_id: Some(colony_id),
                },
                &mut self.state,
                &self.db,
            ));
        }

        Ok(emitted)
    }

    pub(super) fn select_research_for(
        &mut self,
        empire_id: EmpireId,
        tech_id: TechId,
    ) -> Result<Vec<GameEvent>, GameError> {
        let Some(empire) = self.state.empire_by_id_mut(empire_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Imperium {:?} existiert nicht.",
                empire_id
            )));
        };
        empire
            .research
            .select_research(tech_id.clone(), &self.db)?;
        Ok(vec![GameEvent::ResearchSelected { tech_id }])
    }

}
