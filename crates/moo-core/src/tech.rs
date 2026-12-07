use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::{
    command::GameError,
    data::{GameDatabase, TechDef, TechId},
};

/// Aktueller Forschungsstatus einer Technologie aus Sicht eines Imperiums.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TechStatus {
    /// Bereits vollständig erforscht.
    Researched,
    /// Wird aktuell erforscht.
    InProgress,
    /// Alle Voraussetzungen erfüllt und zur Forschung wählbar.
    Available,
    /// Durch Wahl einer alternativen Tech derselben Tier-Gruppe gesperrt (noch über Tausch/Spionage erlangbar).
    Skipped,
    /// Mindestens eine Voraussetzung fehlt noch.
    Locked,
}

/// Forschungszustand eines Imperiums (freigeschaltete Technologien & aktives Projekt).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResearchState {
    pub unlocked_techs: BTreeSet<TechId>,
    /// Technologien, die durch MoO2-Wahlprinzip (1 aus N pro Stufe) für reguläre Forschung gesperrt wurden.
    #[serde(default)]
    pub skipped_techs: BTreeSet<TechId>,
    pub active_tech: Option<TechId>,
    pub progress: i32,
}

impl ResearchState {
    /// Prüft, ob eine Technologie bereits erforscht wurde.
    #[must_use]
    pub fn is_unlocked(&self, tech_id: &TechId) -> bool {
        self.unlocked_techs.contains(tech_id)
    }

    /// Prüft, ob eine Technologie durch Tier-Wahl übersprungen wurde.
    #[must_use]
    pub fn is_skipped(&self, tech_id: &TechId) -> bool {
        self.skipped_techs.contains(tech_id)
    }

    /// Schaltet eine Technologie extern frei (z. B. durch Tech-Tausch oder Spionage),
    /// auch wenn sie zuvor durch Tier-Wahl übersprungen wurde.
    pub fn unlock_external(&mut self, tech_id: TechId) {
        self.skipped_techs.remove(&tech_id);
        if self.active_tech.as_ref() == Some(&tech_id) {
            self.active_tech = None;
            self.progress = 0;
        }
        self.unlocked_techs.insert(tech_id);
    }

    /// Prüft, ob alle Voraussetzungen für eine Technologie erfüllt sind.
    #[must_use]
    pub fn prerequisites_met(&self, tech: &TechDef, db: &GameDatabase) -> bool {
        let direct_ok = tech
            .prerequisites
            .iter()
            .all(|prereq| self.unlocked_techs.contains(prereq));
        if !direct_ok {
            return false;
        }
        if let Some(req_group) = &tech.required_tier_group {
            let group_techs = db.techs_in_tier_group(req_group);
            if !group_techs.is_empty()
                && !group_techs
                    .iter()
                    .any(|t| self.unlocked_techs.contains(&t.id))
            {
                return false;
            }
        }
        true
    }

    /// Prüft, ob eine Technologie aktuell zur Forschung ausgewählt werden kann.
    #[must_use]
    pub fn can_research(&self, tech: &TechDef, db: &GameDatabase) -> bool {
        !self.is_unlocked(&tech.id)
            && !self.is_skipped(&tech.id)
            && self.prerequisites_met(tech, db)
    }

    /// Bestimmt den aktuellen Status einer Technologie.
    #[must_use]
    pub fn status(&self, tech: &TechDef, db: &GameDatabase) -> TechStatus {
        if self.is_unlocked(&tech.id) {
            TechStatus::Researched
        } else if self.is_skipped(&tech.id) {
            TechStatus::Skipped
        } else if self.active_tech.as_ref() == Some(&tech.id) {
            TechStatus::InProgress
        } else if self.prerequisites_met(tech, db) {
            TechStatus::Available
        } else {
            TechStatus::Locked
        }
    }

    /// Prüft, ob das Imperium den gesamten Tech-Tree (alle erreichbaren Stufen) abgeschlossen hat.
    #[must_use]
    pub fn has_completed_tech_tree(&self, db: &GameDatabase) -> bool {
        if db.techs.is_empty() {
            return false;
        }
        if self.unlocked_techs.len() >= db.techs.len() {
            return true;
        }
        db.techs
            .iter()
            .all(|t| self.unlocked_techs.contains(&t.id) || self.skipped_techs.contains(&t.id))
    }

    /// Wählt eine neue aktive Technologie nach Validierung gegen die `GameDatabase`.
    pub fn select_research(
        &mut self,
        tech_id: TechId,
        db: &GameDatabase,
    ) -> Result<(), GameError> {
        let Some(tech) = db.tech(&tech_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Unbekannte Technologie '{}'.",
                tech_id.as_str()
            )));
        };

        if self.is_unlocked(&tech_id) {
            return Err(GameError::InvalidCommand(format!(
                "Technologie '{}' wurde bereits erforscht.",
                tech.name
            )));
        }

        if self.is_skipped(&tech_id) {
            return Err(GameError::InvalidCommand(format!(
                "Technologie '{}' ist durch Stufenwahl gesperrt (nur über Tausch/Spionage erlangbar).",
                tech.name
            )));
        }

        if !self.prerequisites_met(tech, db) {
            return Err(GameError::InvalidCommand(format!(
                "Voraussetzungen für Technologie '{}' sind noch nicht erfüllt.",
                tech.name
            )));
        }

        if self.active_tech.as_ref() != Some(&tech_id) {
            self.active_tech = Some(tech_id);
            self.progress = 0;
        }

        Ok(())
    }

    /// Investiert Forschungspunkte in die aktive Technologie und gibt `Some(TechId)` zurück,
    /// sobald die Forschung abgeschlossen wurde.
    /// Bei `!is_creative` werden Alternativen derselben Tier-Gruppe für reguläre Forschung gesperrt.
    pub fn advance(
        &mut self,
        research_points: i32,
        db: &GameDatabase,
        is_creative: bool,
    ) -> Option<TechId> {
        if research_points <= 0 {
            return None;
        }

        let active_id = self.active_tech.clone()?;
        let Some(tech) = db.tech(&active_id) else {
            self.active_tech = None;
            self.progress = 0;
            return None;
        };

        self.progress += research_points;
        if self.progress >= tech.cost {
            self.unlocked_techs.insert(active_id.clone());
            self.skipped_techs.remove(&active_id);
            if !is_creative {
                if let Some(group) = &tech.tier_group {
                    for sibling in db.techs_in_tier_group(group) {
                        if sibling.id != active_id && !self.unlocked_techs.contains(&sibling.id) {
                            self.skipped_techs.insert(sibling.id.clone());
                        }
                    }
                }
            }
            self.active_tech = None;
            self.progress = 0;
            Some(active_id)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        BuildingId, DataError, GameCommand, GameDatabase, GameEngine, GameError, GameEvent, TechId,
        TechStatus,
    };

    fn test_engine() -> GameEngine {
        GameEngine::new(42).expect("Eingebettete Spieldaten müssen valide sein")
    }

    #[test]
    fn database_rejects_cyclic_tech_dependencies() {
        let cyclic_techs = r#"[
            (id: "a", name: "A", category: "X", cost: 10, prerequisites: ["b"]),
            (id: "b", name: "B", category: "X", cost: 10, prerequisites: ["a"]),
        ]"#;
        let err = GameDatabase::from_ron_sources("[]", cyclic_techs, "[]", "[]");
        assert!(matches!(err, Err(DataError::CyclicTechDependency { .. })));
    }

    #[test]
    fn locked_or_unknown_tech_cannot_be_selected() {
        let mut engine = test_engine();
        let before = engine.state().clone();

        // fusion_power benötigt orbital_construction und ist initial gesperrt.
        let fusion = TechId("fusion_power".to_string());
        assert_eq!(engine.tech_status(&fusion), Some(TechStatus::Locked));

        let err_locked = engine.execute(GameCommand::SelectResearch {
            tech_id: fusion.clone(),
        });
        assert!(matches!(err_locked, Err(GameError::InvalidCommand(_))));
        assert_eq!(engine.state(), &before);

        let err_unknown = engine.execute(GameCommand::SelectResearch {
            tech_id: TechId("nonexistent_tech".to_string()),
        });
        assert!(matches!(err_unknown, Err(GameError::InvalidCommand(_))));
        assert_eq!(engine.state(), &before);
    }

    #[test]
    fn researching_tech_completes_and_unlocks_buildings_and_follow_up_techs() {
        let mut engine = test_engine();
        let colony_id = engine.state().colonies[0].id;
        let orbital_tech = TechId("orbital_construction".to_string());
        let fusion_tech = TechId("fusion_power".to_string());
        let shipyard_id = BuildingId("orbital_shipyard".to_string());

        // Vor der Forschung ist die Orbitalwerft weder verfügbar noch baubar.
        assert!(
            !engine
                .available_buildings_for_colony(colony_id)
                .iter()
                .any(|b| b.id == shipyard_id)
        );
        assert!(matches!(
            engine.execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: shipyard_id.clone(),
            }),
            Err(GameError::InvalidCommand(_))
        ));

        // Alle Bewohner auf Forschung setzen, um schnell abzuschließen.
        let pop = engine.state().colonies[0].population;
        engine
            .execute(GameCommand::SetColonyFocus {
                colony_id,
                farmers: pop / 2,
                workers: 0,
                scientists: pop - (pop / 2),
            })
            .expect("Fokus setzen muss klappen");

        assert_eq!(engine.tech_status(&orbital_tech), Some(TechStatus::Available));
        let select_events = engine
            .execute(GameCommand::SelectResearch {
                tech_id: orbital_tech.clone(),
            })
            .expect("Verfügbare Tech muss wählbar sein");
        assert_eq!(
            select_events,
            vec![GameEvent::ResearchSelected {
                tech_id: orbital_tech.clone()
            }]
        );
        assert_eq!(
            engine.tech_status(&orbital_tech),
            Some(TechStatus::InProgress)
        );

        // Runden laufen lassen, bis Orbitalbau abgeschlossen ist.
        let mut researched_event_seen = false;
        for _ in 0..20 {
            let events = engine.execute(GameCommand::EndTurn).expect("EndTurn");
            if events.contains(&GameEvent::TechResearched {
                tech_id: orbital_tech.clone(),
            }) {
                researched_event_seen = true;
                break;
            }
        }
        assert!(
            researched_event_seen,
            "GameEvent::TechResearched muss bei Abschluss ausgelöst werden"
        );

        // Status prüfen: Orbitalbau erforscht, Fusionsenergie jetzt verfügbar, aktive Forschung leer.
        assert_eq!(
            engine.tech_status(&orbital_tech),
            Some(TechStatus::Researched)
        );
        assert_eq!(engine.tech_status(&fusion_tech), Some(TechStatus::Available));
        assert!(engine.state().empire.research.active_tech.is_none());
        assert_eq!(engine.state().empire.research.progress, 0);

        // Bereits erforschte Tech darf nicht erneut gewählt werden.
        assert!(matches!(
            engine.execute(GameCommand::SelectResearch {
                tech_id: orbital_tech.clone(),
            }),
            Err(GameError::InvalidCommand(_))
        ));

        // Nachfolge-Tech Fusionsenergie ist jetzt wählbar.
        engine
            .execute(GameCommand::SelectResearch {
                tech_id: fusion_tech.clone(),
            })
            .expect("Fusionsenergie muss nach Orbitalbau wählbar sein");
        assert_eq!(
            engine.tech_status(&fusion_tech),
            Some(TechStatus::InProgress)
        );

        // Orbitalwerft ist jetzt verfügbar und in die Bauqueue einreihbar.
        assert!(
            engine
                .available_buildings_for_colony(colony_id)
                .iter()
                .any(|b| b.id == shipyard_id)
        );
        engine
            .execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: shipyard_id.clone(),
            })
            .expect("Freigeschaltetes Gebäude muss baubar sein");
    }

    #[test]
    fn switching_active_research_resets_progress() {
        let mut engine = test_engine();
        let tech_a = TechId("nuclear_drive".to_string());
        let tech_b = TechId("bio_engineering".to_string());

        engine
            .execute(GameCommand::SelectResearch {
                tech_id: tech_a.clone(),
            })
            .expect("Tech A wählen");
        engine.execute(GameCommand::EndTurn).expect("EndTurn");
        assert!(engine.state().empire.research.progress > 0);

        // Erneute Auswahl derselben Tech behält den Fortschritt.
        let prev_progress = engine.state().empire.research.progress;
        engine
            .execute(GameCommand::SelectResearch {
                tech_id: tech_a.clone(),
            })
            .expect("Idempotente Auswahl");
        assert_eq!(engine.state().empire.research.progress, prev_progress);

        // Wechsel auf eine andere Tech setzt Fortschritt auf 0 zurück.
        engine
            .execute(GameCommand::SelectResearch {
                tech_id: tech_b.clone(),
            })
            .expect("Tech B wählen");
        assert_eq!(engine.state().empire.research.active_tech, Some(tech_b));
        assert_eq!(engine.state().empire.research.progress, 0);
    }

    #[test]
    fn tier_group_choice_skips_siblings_for_non_creative_and_unlocks_tier_2() {
        let mut engine = test_engine();
        let orbital = TechId("orbital_construction".to_string());
        let reinforced = TechId("reinforced_hulls".to_string());
        let automated = TechId("automated_assembly".to_string());
        let zortrium = TechId("zortrium_alloys".to_string());

        assert_eq!(engine.tech_status(&reinforced), Some(TechStatus::Available));
        assert_eq!(engine.tech_status(&zortrium), Some(TechStatus::Locked));

        // Forschungsfokus maximieren und orbital_construction erforschen.
        let colony_id = engine.state().colonies[0].id;
        let pop = engine.state().colonies[0].population;
        engine
            .execute(GameCommand::SetColonyFocus {
                colony_id,
                farmers: pop / 2,
                workers: 0,
                scientists: pop - (pop / 2),
            })
            .expect("Fokus");
        engine
            .execute(GameCommand::SelectResearch {
                tech_id: orbital.clone(),
            })
            .expect("Select");

        for _ in 0..25 {
            while let Some(ev) = engine.state().pending_events.first().cloned() {
                engine
                    .execute(GameCommand::ResolveEvent {
                        active_id: ev.id,
                        choice_index: 0,
                    })
                    .expect("Event");
            }
            engine.execute(GameCommand::EndTurn).expect("Turn");
            if engine.tech_status(&orbital) == Some(TechStatus::Researched) {
                break;
            }
        }

        assert_eq!(engine.tech_status(&orbital), Some(TechStatus::Researched));
        assert_eq!(engine.tech_status(&reinforced), Some(TechStatus::Skipped));
        assert_eq!(engine.tech_status(&automated), Some(TechStatus::Skipped));
        assert_eq!(engine.tech_status(&zortrium), Some(TechStatus::Available));

        // Übersprungene Tech darf nicht regulär geforscht werden.
        assert!(matches!(
            engine.execute(GameCommand::SelectResearch {
                tech_id: reinforced,
            }),
            Err(GameError::InvalidCommand(_))
        ));
    }

    #[test]
    fn creative_race_does_not_skip_tier_group_siblings() {
        use crate::{GameConfig, RaceId, RaceSelection};

        let cfg = GameConfig {
            seed: Some(42),
            player_race: RaceSelection::Preset(RaceId("aetherians".to_string())),
            ..GameConfig::default()
        };
        let mut engine = GameEngine::from_config(&cfg).expect("Aetherians-Engine");
        assert!(engine.state().empire.modifiers.creative);

        let orbital = TechId("orbital_construction".to_string());
        let reinforced = TechId("reinforced_hulls".to_string());

        let colony_id = engine.state().colonies[0].id;
        let pop = engine.state().colonies[0].population;
        engine
            .execute(GameCommand::SetColonyFocus {
                colony_id,
                farmers: pop / 2,
                workers: 0,
                scientists: pop - (pop / 2),
            })
            .expect("Fokus");
        engine
            .execute(GameCommand::SelectResearch {
                tech_id: orbital.clone(),
            })
            .expect("Select");

        for _ in 0..25 {
            while let Some(ev) = engine.state().pending_events.first().cloned() {
                engine
                    .execute(GameCommand::ResolveEvent {
                        active_id: ev.id,
                        choice_index: 0,
                    })
                    .expect("Event");
            }
            engine.execute(GameCommand::EndTurn).expect("Turn");
            if engine.tech_status(&orbital) == Some(TechStatus::Researched) {
                break;
            }
        }

        assert_eq!(engine.tech_status(&orbital), Some(TechStatus::Researched));
        assert_eq!(
            engine.tech_status(&reinforced),
            Some(TechStatus::Available),
            "Creative-Völker dürfen Alternativen derselben Stufe weiterhin erforschen"
        );
        engine
            .execute(GameCommand::SelectResearch {
                tech_id: reinforced,
            })
            .expect("Creative kann Geschwister-Tech wählen");
    }

    #[test]
    fn m79_deep_tech_tree_has_tiers_4_to_6_and_cross_branch_prerequisites() {
        let db = GameDatabase::load_embedded().expect("embedded db validates without cycles");
        let max_tier = db.techs.iter().map(|t| t.tier).max().unwrap_or(0);
        assert_eq!(max_tier, 6, "Expanded tech tree must reach Tier 6");

        for tier in 4..=6_u8 {
            assert!(
                db.techs.iter().any(|t| t.tier == tier),
                "Tech tree must contain Tier {tier} technologies"
            );
        }

        let cross_branch_count = db
            .techs
            .iter()
            .filter(|t| {
                t.prerequisites.iter().any(|p| {
                    db.tech(p)
                        .is_some_and(|parent| parent.category != t.category)
                })
            })
            .count();
        assert!(
            cross_branch_count >= 8,
            "Expanded tech tree must feature rich cross-discipline synergies"
        );
    }
}
