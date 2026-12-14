use super::*;

impl GameDatabase {
    /// Lädt und validiert die per `include_str!` eingebetteten Spieldaten.
    pub fn load_embedded() -> Result<Self, DataError> {
        let mut db = Self::from_all_ron_sources_with_systems(
            EMBEDDED_BUILDINGS_RON,
            EMBEDDED_TECHS_RON,
            EMBEDDED_HULLS_RON,
            EMBEDDED_WEAPONS_RON,
            EMBEDDED_SYSTEMS_RON,
            EMBEDDED_EVENTS_RON,
            EMBEDDED_TRAITS_RON,
            EMBEDDED_RACES_RON,
        )?;
        db.leaders = ron::from_str(EMBEDDED_LEADERS_RON).map_err(|e| DataError::ParseError {
            file: "leaders.ron",
            message: e.to_string(),
        })?;
        db.validate_leaders()?;
        db.goods = serde_json::from_str(EMBEDDED_GOODS_JSON).map_err(|e| DataError::ParseError {
            file: "goods.json",
            message: e.to_string(),
        })?;
        db.megastructures = serde_json::from_str(EMBEDDED_MEGASTRUCTURES_JSON).map_err(|e| {
            DataError::ParseError {
                file: "megastructures.json",
                message: e.to_string(),
            }
        })?;
        Ok(db)
    }

    /// Parst und validiert Spieldaten aus RON-Strings (ohne Events, kompatibel mit Basis-Tests).
    pub fn from_ron_sources(
        buildings_ron: &str,
        techs_ron: &str,
        hulls_ron: &str,
        weapons_ron: &str,
    ) -> Result<Self, DataError> {
        Self::from_all_ron_sources_with_systems(
            buildings_ron,
            techs_ron,
            hulls_ron,
            weapons_ron,
            "[]",
            "[]",
            "[]",
            "[]",
        )
    }

    /// Parst und validiert alle Spieldaten inkl. `events.ron` aus RON-Strings.
    pub fn from_ron_sources_with_events(
        buildings_ron: &str,
        techs_ron: &str,
        hulls_ron: &str,
        weapons_ron: &str,
        events_ron: &str,
    ) -> Result<Self, DataError> {
        Self::from_all_ron_sources_with_systems(
            buildings_ron,
            techs_ron,
            hulls_ron,
            weapons_ron,
            "[]",
            events_ron,
            "[]",
            "[]",
        )
    }

    /// Parst und validiert alle Spieldaten inkl. Events, Traits und Völker.
    pub fn from_all_ron_sources(
        buildings_ron: &str,
        techs_ron: &str,
        hulls_ron: &str,
        weapons_ron: &str,
        events_ron: &str,
        traits_ron: &str,
        races_ron: &str,
    ) -> Result<Self, DataError> {
        Self::from_all_ron_sources_with_systems(
            buildings_ron,
            techs_ron,
            hulls_ron,
            weapons_ron,
            "[]",
            events_ron,
            traits_ron,
            races_ron,
        )
    }

    /// Parst und validiert alle Spieldaten inkl. Schiffs-Subsystemen, Events, Traits und Völker.
    #[allow(clippy::too_many_arguments)]
    pub fn from_all_ron_sources_with_systems(
        buildings_ron: &str,
        techs_ron: &str,
        hulls_ron: &str,
        weapons_ron: &str,
        systems_ron: &str,
        events_ron: &str,
        traits_ron: &str,
        races_ron: &str,
    ) -> Result<Self, DataError> {
        let buildings: Vec<BuildingDef> =
            ron::from_str(buildings_ron).map_err(|e| DataError::ParseError {
                file: "buildings.ron",
                message: e.to_string(),
            })?;
        let techs: Vec<TechDef> = ron::from_str(techs_ron).map_err(|e| DataError::ParseError {
            file: "techs.ron",
            message: e.to_string(),
        })?;
        let hulls: Vec<HullDef> = ron::from_str(hulls_ron).map_err(|e| DataError::ParseError {
            file: "hulls.ron",
            message: e.to_string(),
        })?;
        let weapons: Vec<WeaponDef> =
            ron::from_str(weapons_ron).map_err(|e| DataError::ParseError {
                file: "weapons.ron",
                message: e.to_string(),
            })?;
        let systems: Vec<ShipSystemDef> =
            ron::from_str(systems_ron).map_err(|e| DataError::ParseError {
                file: "systems.ron",
                message: e.to_string(),
            })?;
        let events: Vec<EventDef> =
            ron::from_str(events_ron).map_err(|e| DataError::ParseError {
                file: "events.ron",
                message: e.to_string(),
            })?;
        let traits: Vec<TraitDef> =
            ron::from_str(traits_ron).map_err(|e| DataError::ParseError {
                file: "traits.ron",
                message: e.to_string(),
            })?;
        let races: Vec<RaceDef> = ron::from_str(races_ron).map_err(|e| DataError::ParseError {
            file: "races.ron",
            message: e.to_string(),
        })?;

        let db = Self {
            buildings,
            techs,
            hulls,
            weapons,
            systems,
            events,
            traits,
            races,
            leaders: Vec::new(),
            goods: Vec::new(),
            megastructures: Vec::new(),
        };
        db.validate()?;
        Ok(db)
    }

    /// Sucht eine Trait-Definition anhand ihrer ID.
    #[must_use]
    pub fn trait_def(&self, id: &TraitId) -> Option<&TraitDef> {
        self.traits.iter().find(|t| &t.id == id)
    }

    /// Sucht eine Völker-Definition anhand ihrer ID.
    #[must_use]
    pub fn race(&self, id: &RaceId) -> Option<&RaceDef> {
        self.races.iter().find(|r| &r.id == id)
    }

    /// Sucht eine Anführer-Definition anhand ihrer ID.
    #[must_use]
    pub fn leader(&self, id: &LeaderId) -> Option<&LeaderDef> {
        self.leaders.iter().find(|l| &l.id == id)
    }

    /// Sucht eine Güter-Definition anhand ihrer ID.
    #[must_use]
    pub fn good(&self, id: &GoodId) -> Option<&GoodDef> {
        self.goods.iter().find(|g| &g.id == id)
    }

    /// Sucht eine Megastruktur-Definition anhand ihrer ID.
    #[must_use]
    pub fn megastructure(&self, id: &MegastructureId) -> Option<&MegastructureDef> {
        self.megastructures.iter().find(|m| &m.id == id)
    }

    fn validate_leaders(&self) -> Result<(), DataError> {
        let mut leader_ids = HashSet::new();
        for leader in &self.leaders {
            if leader.hire_cost <= 0 {
                return Err(DataError::InvalidCost {
                    table: "leaders.ron",
                    id: leader.id.0.clone(),
                    cost: leader.hire_cost,
                });
            }
            if !leader_ids.insert(&leader.id) {
                return Err(DataError::DuplicateId {
                    table: "leaders.ron",
                    id: leader.id.0.clone(),
                });
            }
        }
        Ok(())
    }

    /// Sucht eine Gebäude-Definition anhand ihrer ID.
    #[must_use]
    pub fn building(&self, id: &BuildingId) -> Option<&BuildingDef> {
        self.buildings.iter().find(|b| &b.id == id)
    }

    /// Sucht eine Technologie-Definition anhand ihrer ID.
    #[must_use]
    pub fn tech(&self, id: &TechId) -> Option<&TechDef> {
        self.techs.iter().find(|t| &t.id == id)
    }

    /// Sucht eine Event-Definition anhand ihrer ID.
    #[must_use]
    pub fn event(&self, id: &EventId) -> Option<&EventDef> {
        self.events.iter().find(|e| &e.id == id)
    }

    /// Sucht eine Rumpf-Definition anhand ihrer ID.
    #[must_use]
    pub fn hull(&self, id: &HullId) -> Option<&HullDef> {
        self.hulls.iter().find(|h| &h.id == id)
    }

    /// Sucht eine Waffen-Definition anhand ihrer ID.
    #[must_use]
    pub fn weapon(&self, id: &WeaponId) -> Option<&WeaponDef> {
        self.weapons.iter().find(|w| &w.id == id)
    }

    /// Sucht eine Subsystem-Definition anhand ihrer ID.
    #[must_use]
    pub fn ship_system(&self, id: &ShipSystemId) -> Option<&ShipSystemDef> {
        self.systems.iter().find(|s| &s.id == id)
    }

    /// Liefert alle Gebäude, die durch diese Technologie freigeschaltet werden.
    #[must_use]
    pub fn buildings_unlocked_by(&self, tech_id: &TechId) -> Vec<&BuildingDef> {
        self.buildings
            .iter()
            .filter(|b| b.required_tech.as_ref() == Some(tech_id))
            .collect()
    }

    /// Liefert alle Schiffsrümpfe, die durch diese Technologie freigeschaltet werden.
    #[must_use]
    pub fn hulls_unlocked_by(&self, tech_id: &TechId) -> Vec<&HullDef> {
        self.hulls
            .iter()
            .filter(|h| h.required_tech.as_ref() == Some(tech_id))
            .collect()
    }

    /// Liefert alle Waffen, die durch diese Technologie freigeschaltet werden.
    #[must_use]
    pub fn weapons_unlocked_by(&self, tech_id: &TechId) -> Vec<&WeaponDef> {
        self.weapons
            .iter()
            .filter(|w| w.required_tech.as_ref() == Some(tech_id))
            .collect()
    }

    /// Liefert alle Schiffs-Subsysteme, die durch diese Technologie freigeschaltet werden.
    #[must_use]
    pub fn systems_unlocked_by(&self, tech_id: &TechId) -> Vec<&ShipSystemDef> {
        self.systems
            .iter()
            .filter(|s| s.required_tech.as_ref() == Some(tech_id))
            .collect()
    }

    /// Liefert alle Technologien einer bestimmten Tier-Gruppe.
    #[must_use]
    pub fn techs_in_tier_group(&self, group: &str) -> Vec<&TechDef> {
        self.techs
            .iter()
            .filter(|t| t.tier_group.as_deref() == Some(group))
            .collect()
    }

    fn validate(&self) -> Result<(), DataError> {
        let mut tech_ids = HashSet::new();
        for tech in &self.techs {
            if tech.cost <= 0 {
                return Err(DataError::InvalidCost {
                    table: "techs.ron",
                    id: tech.id.0.clone(),
                    cost: tech.cost,
                });
            }
            if !tech_ids.insert(&tech.id) {
                return Err(DataError::DuplicateId {
                    table: "techs.ron",
                    id: tech.id.0.clone(),
                });
            }
        }

        for tech in &self.techs {
            for prereq in &tech.prerequisites {
                if !tech_ids.contains(prereq) {
                    return Err(DataError::UnknownTechReference {
                        source_table: "techs.ron",
                        source_id: tech.id.0.clone(),
                        missing_tech: prereq.0.clone(),
                    });
                }
            }
        }

        // Zyklusprüfung im Tech-Abhängigkeitsgraphen (DFS).
        for tech in &self.techs {
            let mut visiting = HashSet::new();
            let mut visited = HashSet::new();
            if self.has_tech_cycle(&tech.id, &mut visiting, &mut visited) {
                return Err(DataError::CyclicTechDependency {
                    tech_id: tech.id.0.clone(),
                });
            }
        }

        let mut building_ids = HashSet::new();
        for building in &self.buildings {
            if building.cost <= 0 {
                return Err(DataError::InvalidCost {
                    table: "buildings.ron",
                    id: building.id.0.clone(),
                    cost: building.cost,
                });
            }
            if !building_ids.insert(&building.id) {
                return Err(DataError::DuplicateId {
                    table: "buildings.ron",
                    id: building.id.0.clone(),
                });
            }
            if let Some(req) = &building.required_tech {
                if !tech_ids.contains(req) {
                    return Err(DataError::UnknownTechReference {
                        source_table: "buildings.ron",
                        source_id: building.id.0.clone(),
                        missing_tech: req.0.clone(),
                    });
                }
            }
        }

        let mut hull_ids = HashSet::new();
        for hull in &self.hulls {
            if hull.cost <= 0 {
                return Err(DataError::InvalidCost {
                    table: "hulls.ron",
                    id: hull.id.0.clone(),
                    cost: hull.cost,
                });
            }
            if !hull_ids.insert(&hull.id) {
                return Err(DataError::DuplicateId {
                    table: "hulls.ron",
                    id: hull.id.0.clone(),
                });
            }
            if let Some(req) = &hull.required_tech {
                if !tech_ids.contains(req) {
                    return Err(DataError::UnknownTechReference {
                        source_table: "hulls.ron",
                        source_id: hull.id.0.clone(),
                        missing_tech: req.0.clone(),
                    });
                }
            }
        }

        let mut weapon_ids = HashSet::new();
        for weapon in &self.weapons {
            if weapon.cost <= 0 {
                return Err(DataError::InvalidCost {
                    table: "weapons.ron",
                    id: weapon.id.0.clone(),
                    cost: weapon.cost,
                });
            }
            if !weapon_ids.insert(&weapon.id) {
                return Err(DataError::DuplicateId {
                    table: "weapons.ron",
                    id: weapon.id.0.clone(),
                });
            }
            if let Some(req) = &weapon.required_tech {
                if !tech_ids.contains(req) {
                    return Err(DataError::UnknownTechReference {
                        source_table: "weapons.ron",
                        source_id: weapon.id.0.clone(),
                        missing_tech: req.0.clone(),
                    });
                }
            }
        }

        let mut system_ids = HashSet::new();
        for sys in &self.systems {
            if sys.cost <= 0 {
                return Err(DataError::InvalidCost {
                    table: "systems.ron",
                    id: sys.id.0.clone(),
                    cost: sys.cost,
                });
            }
            if !system_ids.insert(&sys.id) {
                return Err(DataError::DuplicateId {
                    table: "systems.ron",
                    id: sys.id.0.clone(),
                });
            }
            if let Some(req) = &sys.required_tech {
                if !tech_ids.contains(req) {
                    return Err(DataError::UnknownTechReference {
                        source_table: "systems.ron",
                        source_id: sys.id.0.clone(),
                        missing_tech: req.0.clone(),
                    });
                }
            }
        }

        let mut event_ids = HashSet::new();
        for event in &self.events {
            if !event_ids.insert(&event.id) {
                return Err(DataError::DuplicateId {
                    table: "events.ron",
                    id: event.id.0.clone(),
                });
            }
            if event.choices.is_empty() {
                return Err(DataError::EmptyEventChoices {
                    event_id: event.id.0.clone(),
                });
            }
        }

        for event in &self.events {
            for cond in &event.conditions {
                if let EventCondition::HasTech(req) = cond {
                    if !tech_ids.contains(req) {
                        return Err(DataError::UnknownTechReference {
                            source_table: "events.ron",
                            source_id: event.id.0.clone(),
                            missing_tech: req.0.clone(),
                        });
                    }
                }
            }
            for choice in &event.choices {
                for cond in &choice.conditions {
                    if let EventCondition::HasTech(req) = cond {
                        if !tech_ids.contains(req) {
                            return Err(DataError::UnknownTechReference {
                                source_table: "events.ron",
                                source_id: event.id.0.clone(),
                                missing_tech: req.0.clone(),
                            });
                        }
                    }
                }
                for effect in &choice.effects {
                    if let EventEffect::TriggerFollowUp(target_id) = effect {
                        if !event_ids.contains(target_id) {
                            return Err(DataError::UnknownEventReference {
                                source_id: event.id.0.clone(),
                                missing_event: target_id.0.clone(),
                            });
                        }
                    }
                }
            }
        }

        // Traits & Völker validieren
        let mut trait_ids = HashSet::new();
        for trait_def in &self.traits {
            if !trait_ids.insert(&trait_def.id) {
                return Err(DataError::DuplicateId {
                    table: "traits.ron",
                    id: trait_def.id.0.clone(),
                });
            }
        }

        let mut race_ids = HashSet::new();
        for race in &self.races {
            if !race_ids.insert(&race.id) {
                return Err(DataError::DuplicateId {
                    table: "races.ron",
                    id: race.id.0.clone(),
                });
            }
            if let Err(message) = validate_trait_selection(&race.traits, &self.traits) {
                return Err(DataError::InvalidRaceConfig {
                    race_id: race.id.0.clone(),
                    message,
                });
            }
        }

        Ok(())
    }

    fn has_tech_cycle<'a>(
        &'a self,
        tech_id: &'a TechId,
        visiting: &mut HashSet<&'a TechId>,
        visited: &mut HashSet<&'a TechId>,
    ) -> bool {
        if visited.contains(tech_id) {
            return false;
        }
        if !visiting.insert(tech_id) {
            return true;
        }
        if let Some(tech) = self.tech(tech_id) {
            for prereq in &tech.prerequisites {
                if self.has_tech_cycle(prereq, visiting, visited) {
                    return true;
                }
            }
        }
        visiting.remove(tech_id);
        visited.insert(tech_id);
        false
    }
}

