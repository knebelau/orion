use super::*;

impl GameState {
    /// Prüft, ob mindestens ein offenes Pflicht-Event vorliegt, das `EndTurn` blockiert.
    #[must_use]
    pub fn has_blocking_events(&self) -> bool {
        self.pending_events.iter().any(|e| e.mandatory)
    }

    /// Prüft, ob ein Sternensystem bereits vom Spieler erkundet wurde.
    #[must_use]
    pub fn is_explored(&self, system_id: SystemId) -> bool {
        self.explored_systems.contains(&system_id)
    }

    /// Liefert den 3-stufigen Sichtbarkeits-Status eines Systems für den menschlichen Spieler (M54).
    #[must_use]
    pub fn exploration_state(&self, system_id: SystemId) -> ExplorationState {
        self.empire_exploration_state(self.empire.id, system_id)
    }

    /// Liefert den 3-stufigen Sichtbarkeits-Status eines Systems für ein beliebiges Reich (M54).
    #[must_use]
    pub fn empire_exploration_state(
        &self,
        empire_id: EmpireId,
        system_id: SystemId,
    ) -> ExplorationState {
        if empire_id == self.empire.id {
            if self.explored_systems.contains(&system_id) {
                ExplorationState::Explored
            } else if self.detected_systems.contains(&system_id) {
                ExplorationState::Detected
            } else {
                ExplorationState::Unknown
            }
        } else if self
            .ai_explored_systems
            .get(&empire_id)
            .is_some_and(|set| set.contains(&system_id))
        {
            ExplorationState::Explored
        } else if self
            .ai_detected_systems
            .get(&empire_id)
            .is_some_and(|set| set.contains(&system_id))
        {
            ExplorationState::Detected
        } else {
            ExplorationState::Unknown
        }
    }

    /// Prüft, ob ein Sternensystem für den Spieler zumindest entdeckt (`Detected` oder `Explored`) ist.
    #[must_use]
    pub fn is_detected_or_explored(&self, system_id: SystemId) -> bool {
        self.exploration_state(system_id) != ExplorationState::Unknown
    }

    /// Liefert die direkt angrenzenden Nachbarsysteme eines Sterns (im Hyperraum-Modus exakt die
    /// Hyperraum-Nachbarn + Wurmloch-Partner; im freien Modus innerhalb `BASE_DETECTION_RADIUS` bzw. Top-3).
    #[must_use]
    pub fn neighbor_systems(&self, origin_id: SystemId) -> Vec<SystemId> {
        let Some(origin) = self.galaxy.system(origin_id) else {
            return Vec::new();
        };

        let mut neighbors = BTreeSet::new();
        if self.galaxy.hyperlane_mode {
            for sys_id in self.galaxy.hyperlane_neighbors(origin_id) {
                neighbors.insert(sys_id);
            }
        } else {
            let mut distances: Vec<(SystemId, f32)> = self
                .galaxy
                .systems
                .iter()
                .filter(|s| s.id != origin_id)
                .map(|s| (s.id, (s.x - origin.x).hypot(s.y - origin.y)))
                .collect();
            distances.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));

            for (idx, &(sys_id, dist)) in distances.iter().enumerate() {
                if dist <= BASE_DETECTION_RADIUS || idx < MIN_DETECTED_NEIGHBORS {
                    neighbors.insert(sys_id);
                }
            }
        }
        for wh in &self.galaxy.wormholes {
            if wh.from == origin_id {
                neighbors.insert(wh.to);
            } else if wh.to == origin_id {
                neighbors.insert(wh.from);
            }
        }

        neighbors.into_iter().collect()
    }

    /// Markiert alle direkten Nachbarn von `origin_id` für `empire_id` als `Detected` (sofern noch `Unknown`).
    pub fn detect_neighbors(&mut self, empire_id: EmpireId, origin_id: SystemId) {
        let neighbors = self.neighbor_systems(origin_id);
        if empire_id == self.empire.id {
            for sys_id in neighbors {
                if !self.explored_systems.contains(&sys_id) {
                    self.detected_systems.insert(sys_id);
                }
            }
        } else {
            let explored = self.ai_explored_systems.get(&empire_id).cloned();
            let detected = self.ai_detected_systems.entry(empire_id).or_default();
            for sys_id in neighbors {
                let already_explored = explored
                    .as_ref()
                    .is_some_and(|set| set.contains(&sys_id));
                if !already_explored {
                    detected.insert(sys_id);
                }
            }
        }
    }

    /// Markiert `system_id` für `empire_id` als `Explored` und deckt alle direkten Nachbarsysteme
    /// als `Detected` auf. Gibt `true` zurück, falls das System erstmals erkundet wurde.
    pub fn mark_system_explored(&mut self, empire_id: EmpireId, system_id: SystemId) -> bool {
        let newly_explored = if empire_id == self.empire.id {
            self.detected_systems.remove(&system_id);
            self.explored_systems.insert(system_id)
        } else {
            if let Some(detected) = self.ai_detected_systems.get_mut(&empire_id) {
                detected.remove(&system_id);
            }
            self.ai_explored_systems
                .entry(empire_id)
                .or_default()
                .insert(system_id)
        };
        self.detect_neighbors(empire_id, system_id);
        newly_explored
    }

    /// Berechnet die aktuelle Weltposition einer Flotte (Orbit-System oder interpolierte Transit-Position).
    #[must_use]
    pub fn fleet_world_position(&self, fleet: &Fleet) -> Option<(f32, f32)> {
        match fleet.status {
            FleetStatus::Orbiting(sys_id) => self.galaxy.system(sys_id).map(|s| (s.x, s.y)),
            FleetStatus::InTransit {
                origin,
                destination,
                turns_remaining,
                total_turns,
            } => {
                let orig = self.galaxy.system(origin)?;
                let dest = self.galaxy.system(destination)?;
                let progress = if total_turns > 0 {
                    1.0 - (turns_remaining as f32 / total_turns as f32)
                } else {
                    0.5
                }
                .clamp(0.0, 1.0);
                Some((
                    orig.x + (dest.x - orig.x) * progress,
                    orig.y + (dest.y - orig.y) * progress,
                ))
            }
        }
    }

    /// Prüft, ob eine Flotte für das angegebene Reich sichtbar ist (eigene Flotte, Verbündeter
    /// oder innerhalb der aktiven Sensorreichweite `BASE_SENSOR_RANGE` einer eigenen/verbündeten Kolonie oder Flotte).
    #[must_use]
    pub fn is_fleet_visible_to(&self, viewer: EmpireId, fleet: &Fleet) -> bool {
        if fleet.owner == viewer {
            return true;
        }
        let is_allied_empire = |emp_id: EmpireId| -> bool {
            if emp_id == viewer {
                return true;
            }
            if viewer == self.empire.id {
                self.relations
                    .iter()
                    .any(|r| r.empire_id == emp_id && r.stance == crate::DiplomaticStance::Alliance)
            } else {
                false
            }
        };
        if is_allied_empire(fleet.owner) {
            return true;
        }

        // Fremde Flotten / Wächter / Monster im Orbit eines unerkundeten Systems bleiben strikt verborgen.
        if let Some(sys_id) = fleet.orbiting_system() {
            if self.empire_exploration_state(viewer, sys_id) != ExplorationState::Explored {
                return false;
            }
            // Stationäre Wächter & Monster (Orion-Wächter, Piraten-Wächter) in bereits erkundeten
            // Systemen bleiben dauerhaft sichtbar, auch wenn kein eigenes Schiff mehr in Sensorreichweite ist.
            if matches!(
                fleet.owner,
                crate::GUARDIAN_EMPIRE_ID | crate::PIRATE_EMPIRE_ID
            ) {
                return true;
            }
        }

        let Some((fx, fy)) = self.fleet_world_position(fleet) else {
            return false;
        };

        // Sensor-Check gegen eigene/alliierten Kolonien.
        for colony in &self.colonies {
            if is_allied_empire(colony.owner) {
                if let Some(sys) = self.galaxy.system(colony.system_id) {
                    if (fx - sys.x).hypot(fy - sys.y) <= BASE_SENSOR_RANGE {
                        return true;
                    }
                }
            }
        }

        // Sensor-Check gegen eigene/alliierten Flotten.
        for own_fleet in &self.fleets {
            if is_allied_empire(own_fleet.owner) {
                if let Some((sx, sy)) = self.fleet_world_position(own_fleet) {
                    if (fx - sx).hypot(fy - sy) <= BASE_SENSOR_RANGE {
                        return true;
                    }
                }
            }
        }

        false
    }

    /// Prüft, ob eine Flotte für den menschlichen Spieler sichtbar ist (M54).
    #[must_use]
    pub fn is_fleet_visible(&self, fleet: &Fleet) -> bool {
        self.is_fleet_visible_to(self.empire.id, fleet)
    }

    /// Prüft, ob eine Flotte aktuell im Auto-Erkunden-Modus aktiv ist (M55).
    #[must_use]
    pub fn is_auto_exploring(&self, fleet_id: FleetId) -> bool {
        self.auto_explore_fleets.contains(&fleet_id)
    }

    /// Prüft, ob eine Flotte im Wartestatus (Standby) ist und bei Rundenhinweisen übersprungen wird.
    #[must_use]
    pub fn is_fleet_standby(&self, fleet_id: FleetId) -> bool {
        self.standby_fleets.contains(&fleet_id)
    }

    /// Liefert eine Flotte anhand ihrer `FleetId`.
    #[must_use]
    pub fn fleet(&self, fleet_id: FleetId) -> Option<&Fleet> {
        self.fleets.iter().find(|f| f.id == fleet_id)
    }

    /// Liefert alle Flotten, die sich aktuell im Orbit eines Systems befinden.
    #[must_use]
    pub fn fleets_orbiting(&self, system_id: SystemId) -> Vec<&Fleet> {
        self.fleets
            .iter()
            .filter(|f| f.orbiting_system() == Some(system_id))
            .collect()
    }

    /// Liefert die erste Spieler-Flotte mit Kolonieschiff im Orbit des angegebenen Systems.
    #[must_use]
    pub fn colonizer_fleet_in_system(&self, system_id: SystemId) -> Option<FleetId> {
        self.fleets
            .iter()
            .find(|f| {
                f.owner == self.empire.id
                    && f.orbiting_system() == Some(system_id)
                    && f.can_colonize()
            })
            .map(|f| f.id)
    }

    /// Liefert die Kolonie auf einem bestimmten Planeten (falls vorhanden).
    #[must_use]
    pub fn colony_on_planet(&self, planet_id: PlanetId) -> Option<&Colony> {
        self.colonies.iter().find(|c| c.planet_id == planet_id)
    }

    /// Prüft, ob in einem Sternensystem mindestens eine Kolonie des Spielers existiert.
    #[must_use]
    pub fn system_has_colony(&self, system_id: SystemId) -> bool {
        self.colonies
            .iter()
            .any(|c| c.system_id == system_id && c.owner == self.empire.id)
    }

    /// Berechnet die aktuellen Pro-Runde-Erträge einer Kolonie inkl. Spezies-Modifikatoren, Steuersatz & Kolonie-Verwalter.
    #[must_use]
    pub fn colony_yields(&self, colony_id: ColonyId, db: &GameDatabase) -> Option<ColonyYields> {
        let colony = self.colonies.iter().find(|c| c.id == colony_id)?;
        let planet = self.galaxy.planet(colony.planet_id)?;
        let (modifiers, tax_rate) = self
            .empire_by_id(colony.owner)
            .map(|e| (e.effective_modifiers(), e.tax_rate))
            .unwrap_or_default();
        let mut yields = colony.yields_with_economy(planet, db, &modifiers, tax_rate);
        if let Some(sys) = self.galaxy.system(colony.system_id) {
            if sys.hazard == Some(crate::galaxy::SystemHazard::BlackHole) {
                yields.research += 4;
            }
            // M118: Galaktische Naturwunder gewähren dem Besitzer massive System-Boni
            if let Some(wonder) = sys.wonder {
                let (w_food, w_prod, w_res, w_cred, w_energy, w_morale) = wonder.colony_bonuses();
                yields.food_produced += w_food;
                yields.food_net += w_food;
                yields.production += w_prod;
                yields.research += w_res;
                yields.credits += w_cred;
                yields.energy_produced += w_energy;
                yields.energy_net += w_energy;
                yields.energy_deficit = yields.energy_net < 0;
                yields.morale_pct = (yields.morale_pct + w_morale).clamp(40, 140);
            }
        }
        if colony.owner == self.empire.id {
            if let Some(gov) = self
                .hired_leaders
                .iter()
                .find(|l| l.assignment == LeaderAssignment::Colony(colony_id))
            {
                yields.production += gov.effective_production();
                yields.research += gov.effective_research();
                yields.credits += gov.effective_credits();
                yields.morale_pct = (yields.morale_pct + gov.effective_morale()).clamp(50, 130);
            }
        }
        Some(yields)
    }

    /// Liefert den zusätzlichen Flotten-Angriffsbonus (in %) durch Kommandanten & Flottenadmiral im Rat.
    #[must_use]
    pub fn fleet_leader_attack_bonus_pct(&self, fleet_id: FleetId) -> i32 {
        let direct = self
            .hired_leaders
            .iter()
            .find(|l| l.assignment == LeaderAssignment::Fleet(fleet_id))
            .map_or(0, HiredLeader::effective_fleet_attack_pct);
        let admiral: i32 = self
            .hired_leaders
            .iter()
            .map(|l| l.council_bonuses().2)
            .sum();
        direct + admiral
    }

    /// Liefert die diplomatische Beziehung zu einer KI-Fraktion.
    #[must_use]
    pub fn relation(&self, empire_id: EmpireId) -> Option<&DiplomaticRelation> {
        self.relations.iter().find(|r| r.empire_id == empire_id)
    }

    /// Liefert eine veränderliche Referenz auf die diplomatische Beziehung zu einer KI-Fraktion.
    pub fn relation_mut(&mut self, empire_id: EmpireId) -> Option<&mut DiplomaticRelation> {
        self.relations.iter_mut().find(|r| r.empire_id == empire_id)
    }

    /// Prüft, ob zwischen Spieler und einem anderen Imperium ein Kampfverbot (NAP/Handel) besteht.
    #[must_use]
    pub fn is_peaceful_with(&self, other: EmpireId) -> bool {
        self.relation(other)
            .is_some_and(|r| r.stance.prevents_combat())
    }

    /// Berechnet die maximale Treibstoff-Reichweite eines Imperiums ab eigenen Kolonien.
    #[must_use]
    pub fn empire_fuel_range(&self, empire_id: EmpireId) -> f32 {
        let mut range = BASE_FUEL_RANGE;
        if let Some(empire) = self.empire_by_id(empire_id) {
            if empire
                .research
                .is_unlocked(&TechId("nuclear_drive".to_string()))
            {
                range += NUCLEAR_DRIVE_RANGE_BONUS;
            }
            if empire
                .research
                .is_unlocked(&TechId("fusion_power".to_string()))
            {
                range += FUSION_POWER_RANGE_BONUS;
            }
            if empire
                .research
                .is_unlocked(&TechId("spacetime_folding".to_string()))
            {
                range += 150.0;
            }
        }
        // M75: Fertiggestellte Sprungtor-Netzwerke erweitern die Reichweite um +250 je Tor
        let jump_gates = self
            .megastructures
            .values()
            .filter(|m| {
                m.owner == empire_id
                    && m.completed_stage >= 1
                    && m.structure_id.as_str() == crate::megastructures::JUMP_GATE_ID
            })
            .count();
        range += (jump_gates as f32) * crate::megastructures::JUMP_GATE_RANGE_BONUS;
        range
    }

    /// Prüft, ob ein Zielsystem innerhalb der Treibstoff-Reichweite eines Imperiums liegt.
    #[must_use]
    pub fn is_system_in_fuel_range(&self, empire_id: EmpireId, target_system: SystemId) -> bool {
        let max_range = self.empire_fuel_range(empire_id);
        self.is_system_within_range_of_empire(empire_id, target_system, max_range)
    }

    /// Berechnet die effektive Treibstoff-Reichweite einer konkreten Flotte (Imperiums-Basis + Treibstoffzellen).
    #[must_use]
    pub fn fleet_fuel_range(&self, fleet_id: FleetId) -> f32 {
        let Some(fleet) = self.fleet(fleet_id) else {
            return BASE_FUEL_RANGE;
        };
        self.empire_fuel_range(fleet.owner) + fleet.fuel_range_bonus()
    }

    /// Prüft, ob ein Zielsystem innerhalb der Reichweite einer konkreten Flotte liegt.
    #[must_use]
    pub fn is_system_in_fleet_fuel_range(
        &self,
        fleet_id: FleetId,
        target_system: SystemId,
    ) -> bool {
        let Some(fleet) = self.fleet(fleet_id) else {
            return false;
        };
        let max_range = self.empire_fuel_range(fleet.owner) + fleet.fuel_range_bonus();
        self.is_system_within_range_of_empire(fleet.owner, target_system, max_range)
    }

    fn is_system_within_range_of_empire(
        &self,
        empire_id: EmpireId,
        target_system: SystemId,
        max_range: f32,
    ) -> bool {
        let Some(target) = self.galaxy.system(target_system) else {
            return false;
        };
        let mut own_colony_systems: Vec<SystemId> = self
            .colonies
            .iter()
            .filter(|c| c.owner == empire_id)
            .map(|c| c.system_id)
            .collect();
        if empire_id == self.empire.id {
            own_colony_systems.extend(self.outposts.iter().copied());
        }
        if own_colony_systems.is_empty() {
            return true;
        }
        own_colony_systems.into_iter().any(|sys_id| {
            self.galaxy.system(sys_id).is_some_and(|home| {
                (target.x - home.x).hypot(target.y - home.y) <= max_range + 0.01
            })
        })
    }

    /// Berechnet das gesamte Pro-Runde-Einkommen und den Frachter-Bedarf des Spieler-Imperiums.
    #[must_use]
    pub fn empire_income(&self, db: &GameDatabase) -> EmpireIncome {
        let mut income = EmpireIncome {
            freighters_total: self.empire.freighters,
            ..EmpireIncome::default()
        };
        let mut food_surplus = 0_i32;
        let mut food_deficit = 0_i32;

        for colony in &self.colonies {
            if colony.owner != self.empire.id {
                continue;
            }
            income.total_population += colony.population;
            if let Some(planet) = self.galaxy.planet(colony.planet_id) {
                let y = colony.yields_with_economy(
                    planet,
                    db,
                    &self.empire.effective_modifiers(),
                    self.empire.tax_rate,
                );
                income.credits_per_turn += y.credits;
                income.research_per_turn += y.research;
                if y.food_net > 0 {
                    food_surplus += y.food_net;
                } else if y.food_net < 0 {
                    food_deficit += -y.food_net;
                }
            }
        }

        let shipped_food = food_surplus.min(food_deficit).max(0) as u32;
        let needed_freighters = shipped_food.div_ceil(2);
        income.freighters_used = needed_freighters.min(self.empire.freighters);

        for rel in &self.relations {
            if rel.stance.has_trade_bonus() {
                income.credits_per_turn += TRADE_AGREEMENT_CREDITS_BONUS;
            }
        }
        // Unterhalt für Anführer & Spione sowie Kolonie-Verwalter-Boni berücksichtigen
        for leader in &self.hired_leaders {
            income.credits_per_turn -= leader.upkeep;
            if let LeaderAssignment::Colony(cid) = leader.assignment {
                if self
                    .colonies
                    .iter()
                    .any(|c| c.id == cid && c.owner == self.empire.id)
                {
                    income.credits_per_turn += leader.effective_credits();
                    income.research_per_turn += leader.effective_research();
                }
            }
            let (c_cr, c_rp, _) = leader.council_bonuses();
            income.credits_per_turn += c_cr;
            income.research_per_turn += c_rp;
        }
        income.credits_per_turn -= (self.espionage.total_spies() as i32) * SPY_UPKEEP;
        for inst in self.megastructures.values() {
            if inst.owner == self.empire.id {
                let (cr, rp) = inst.current_yields(db);
                income.credits_per_turn += cr;
                income.research_per_turn += rp;
            }
        }
        income.credits_per_turn += self.market.trade_route_credits_per_turn();
        income.credits_per_turn -= self.empire.edict_upkeep();
        income
    }

    /// Erfasst die aktuellen Kennzahlen aller Reiche für die Imperiums-Chronik (M59).
    pub fn record_history_snapshot(&mut self, db: &GameDatabase) {
        let mut empire_ids = Vec::with_capacity(1 + self.ai_empires.len());
        empire_ids.push(self.empire.id);
        for ai in &self.ai_empires {
            empire_ids.push(ai.id);
        }

        let player_income = self.empire_income(db);
        let mut entries = Vec::with_capacity(empire_ids.len());
        for emp_id in empire_ids {
            let mut colonies = 0_u32;
            let mut population = 0_u32;
            let mut credits_per_turn = 0_i32;
            let mut research_per_turn = 0_i32;

            if emp_id == self.empire.id {
                for c in &self.colonies {
                    if c.owner == emp_id {
                        colonies += 1;
                        population += c.population;
                    }
                }
                credits_per_turn = player_income.credits_per_turn;
                research_per_turn = player_income.research_per_turn;
            } else if let Some(ai) = self.ai_empires.iter().find(|e| e.id == emp_id) {
                for c in &self.colonies {
                    if c.owner == emp_id {
                        colonies += 1;
                        population += c.population;
                        if let Some(planet) = self.galaxy.planet(c.planet_id) {
                            let y = c.yields_with_economy(planet, db, &ai.modifiers, ai.tax_rate);
                            credits_per_turn += y.credits;
                            research_per_turn += y.research;
                        }
                    }
                }
            }

            let fleet_power: u32 = self
                .fleets
                .iter()
                .filter(|f| f.owner == emp_id)
                .map(|f| f.total_attack() + f.total_hp() / 4)
                .sum();

            entries.push(EmpireTurnMetrics {
                empire_id: emp_id,
                colonies,
                population,
                credits_per_turn,
                research_per_turn,
                fleet_power,
            });
        }

        let snap = TurnSnapshot {
            turn: self.turn,
            empires: entries,
        };
        if let Some(last) = self.history.last_mut() {
            if last.turn == self.turn {
                *last = snap;
            } else {
                self.history.push(snap);
            }
        } else {
            self.history.push(snap);
        }

        // M93: Gebiets-Snapshot für den interaktiven Galaxie-Zeitraffer speichern.
        let mut owned: Vec<(SystemId, EmpireId)> = Vec::new();
        for col in &self.colonies {
            if !owned.iter().any(|(sid, _)| *sid == col.system_id) {
                owned.push((col.system_id, col.owner));
            }
        }
        if let Some(last_t) = self.territory_history.last_mut() {
            if last_t.0 == self.turn {
                last_t.1 = owned;
            } else {
                self.territory_history.push((self.turn, owned));
            }
        } else {
            self.territory_history.push((self.turn, owned));
        }
    }

    /// Fügt einen Meilenstein-Eintrag zur Kampagnen-Chronik hinzu (M93).
    pub fn record_chronicle(&mut self, headline: impl Into<String>, system_id: Option<SystemId>) {
        self.chronicle.push(ChronicleEntry {
            turn: self.turn,
            headline: headline.into(),
            system_id,
        });
    }

    /// Berechnet den Gesamtpunktestand eines Imperiums für den Punktesieg (M102).
    #[must_use]
    pub fn empire_score(&self, empire_id: EmpireId) -> u32 {
        let cols: u32 = self
            .colonies
            .iter()
            .filter(|c| c.owner == empire_id)
            .count() as u32;
        let pop: u32 = self
            .colonies
            .iter()
            .filter(|c| c.owner == empire_id)
            .map(|c| c.population)
            .sum();
        let fleet_atk: u32 = self
            .fleets
            .iter()
            .filter(|f| f.owner == empire_id)
            .map(Fleet::total_attack)
            .sum();
        let (techs, credits) = self
            .empire_by_id(empire_id)
            .map_or((0_u32, 0_u32), |e| {
                (
                    e.research.unlocked_techs.len() as u32,
                    e.credits.max(0) as u32,
                )
            });
        cols * 100 + pop * 15 + techs * 30 + fleet_atk * 2 + credits / 20
    }

    /// Prüft, ob zwei Systeme über fertige eigene Sprungtore direkt in 1 Runde verbunden sind (M109).
    #[must_use]
    pub fn are_jump_gates_linked(&self, a: SystemId, b: SystemId) -> bool {
        let has_gate = |sid: SystemId| {
            self.megastructures.get(&sid).is_some_and(|m| {
                m.structure_id.as_str() == crate::megastructures::JUMP_GATE_ID
                    && m.completed_stage >= 1
            })
        };
        a != b && has_gate(a) && has_gate(b)
    }
}
