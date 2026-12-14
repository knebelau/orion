use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::{
    command::GameError,
    data::{GameDatabase, TechDef, TechId},
};

/// Die 3 parallelen Forschungs-Disziplinen eines Imperiums (M80).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ResearchDiscipline {
    /// Physik (Energie, Computer, Kraftfelder, Waffen).
    Physics,
    /// Ingenieurwesen (Konstruktion, Antrieb).
    Engineering,
    /// Gesellschaft & Biologie (Biologie, Soziologie).
    Society,
}

impl ResearchDiscipline {
    /// Alle 3 Forschungs-Disziplinen.
    #[must_use]
    pub const fn all() -> [Self; 3] {
        [Self::Physics, Self::Engineering, Self::Society]
    }

    /// Ordnet eine Tech-Kategorie aus `assets/data/techs.ron` einer Disziplin zu.
    #[must_use]
    pub fn for_category(category: &str) -> Self {
        match category {
            "Konstruktion" | "Antrieb" => Self::Engineering,
            "Biologie" | "Soziologie" => Self::Society,
            _ => Self::Physics,
        }
    }
}

fn default_discipline_weights() -> BTreeMap<ResearchDiscipline, u8> {
    let mut map = BTreeMap::new();
    map.insert(ResearchDiscipline::Physics, 34);
    map.insert(ResearchDiscipline::Engineering, 33);
    map.insert(ResearchDiscipline::Society, 33);
    map
}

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

/// Wiederholbare Endgame-Technologien nach Tier 5+ (M86/M115).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum RepeatableTech {
    /// Verstärkte Panzerung (+5 % Flotten-Angriff pro Stufe).
    ReinforcedArmor,
    /// Hochenergie-Optik (+1 Forschung/Wiss. pro Stufe).
    HighEnergyOptics,
    /// Effiziente Verwaltung (+1 Credits/Pop pro Stufe).
    EfficientAdmin,
    /// Langlebigkeits-Therapie (+10 % Wachstum & +1 Max-Pop pro Stufe).
    LongevityTherapy,
    /// Industrielle Optimierung (+1 Prod./Arbeiter pro Stufe, M115).
    IndustrialOutput,
    /// Schild-Überladung (+5 % Flotten-Angriff & +1 Credits/Pop pro Stufe, M115).
    ShieldOvercharge,
}

impl RepeatableTech {
    /// Alle 6 wiederholbaren Endgame-Technologien in fester Reihenfolge.
    pub const ALL: [Self; 6] = [
        Self::ReinforcedArmor,
        Self::HighEnergyOptics,
        Self::EfficientAdmin,
        Self::LongevityTherapy,
        Self::IndustrialOutput,
        Self::ShieldOvercharge,
    ];

    /// Forschungspunkte-Kosten für die nächste Stufe (skaliert unbegrenzt mit `current_level`).
    #[must_use]
    pub const fn cost_for_level(current_level: u32) -> i32 {
        300 + (current_level as i32) * 150
    }

    /// i18n-Schlüssel-Präfix für Name/Beschreibung.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::ReinforcedArmor => "reinforced_armor",
            Self::HighEnergyOptics => "high_energy_optics",
            Self::EfficientAdmin => "efficient_admin",
            Self::LongevityTherapy => "longevity_therapy",
            Self::IndustrialOutput => "industrial_output",
            Self::ShieldOvercharge => "shield_overcharge",
        }
    }
}

/// Kombinierte Forschungs-Durchbrüche beim Meistern verknüpfter Zweige (M87).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ResearchBreakthrough {
    /// Quanten-Logistik (`quantum_drives` + `stellar_logistics`): +2 Credits/Pop, +1 Prod./Arbeiter.
    QuantumLogistics,
    /// Bio-Kybernetik (`biosphere_mastery` + `galactic_ai_core`): +2 Forschung/Wiss., +15 % Wachstum.
    BioCybernetics,
    /// Sternenfestung (`megastructure_engineering` + `temporal_shields`): +20 % Flotten-Angriff, +2 Max-Pop.
    StellarFortress,
}

impl ResearchBreakthrough {
    /// Alle 3 Forschungs-Durchbrüche.
    pub const ALL: [Self; 3] = [
        Self::QuantumLogistics,
        Self::BioCybernetics,
        Self::StellarFortress,
    ];

    /// Die beiden erforderlichen Tech-IDs für diesen Durchbruch.
    #[must_use]
    pub const fn required_techs(self) -> (&'static str, &'static str) {
        match self {
            Self::QuantumLogistics => ("quantum_drives", "stellar_logistics"),
            Self::BioCybernetics => ("biosphere_mastery", "galactic_ai_core"),
            Self::StellarFortress => ("megastructure_engineering", "temporal_shields"),
        }
    }

    /// i18n-Schlüssel-Suffix für Name/Badge.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::QuantumLogistics => "quantum_logistics",
            Self::BioCybernetics => "bio_cybernetics",
            Self::StellarFortress => "stellar_fortress",
        }
    }
}

/// Berechnet die kürzeste noch unerforschte Voraussetzungs-Kette bis zu `target` (M87).
#[must_use]
pub fn compute_tech_path(
    target: &TechId,
    research: &ResearchState,
    db: &GameDatabase,
) -> BTreeSet<TechId> {
    let mut path = BTreeSet::new();
    let mut stack = vec![target.clone()];
    while let Some(curr) = stack.pop() {
        if !path.insert(curr.clone()) {
            continue;
        }
        let Some(def) = db.tech(&curr) else {
            continue;
        };
        for pre in &def.prerequisites {
            if !research.is_unlocked(pre) {
                stack.push(pre.clone());
            }
        }
        if let Some(grp) = &def.required_tier_group {
            let group_techs = db.techs_in_tier_group(grp);
            let group_satisfied = group_techs.iter().any(|t| research.is_unlocked(&t.id));
            if !group_satisfied {
                if let Some(cheapest) = group_techs.into_iter().min_by_key(|t| t.cost) {
                    stack.push(cheapest.id.clone());
                }
            }
        }
    }
    path
}

/// Forschungszustand eines Imperiums (freigeschaltete Technologien & 3 parallele Disziplin-Slots, M80).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResearchState {
    pub unlocked_techs: BTreeSet<TechId>,
    /// Technologien, die durch MoO2-Wahlprinzip (1 aus N pro Stufe) für reguläre Forschung gesperrt wurden.
    #[serde(default)]
    pub skipped_techs: BTreeSet<TechId>,
    pub active_tech: Option<TechId>,
    pub progress: i32,
    /// Bis zu 3 gleichzeitig laufende Forschungsprojekte (je 1 pro Disziplin, M80).
    #[serde(default)]
    pub active_slots: BTreeMap<ResearchDiscipline, (TechId, i32)>,
    /// Prozentuale Gewichtung der Forschungspunkte auf die 3 Disziplinen (Summe = 100, M80).
    #[serde(default = "default_discipline_weights")]
    pub discipline_weights: BTreeMap<ResearchDiscipline, u8>,
    /// Stufen der wiederholbaren Endgame-Technologien (M86).
    #[serde(default)]
    pub repeatable_levels: BTreeMap<RepeatableTech, u32>,
}

impl Default for ResearchState {
    fn default() -> Self {
        Self {
            unlocked_techs: BTreeSet::new(),
            skipped_techs: BTreeSet::new(),
            active_tech: None,
            progress: 0,
            active_slots: BTreeMap::new(),
            discipline_weights: default_discipline_weights(),
            repeatable_levels: BTreeMap::new(),
        }
    }
}

impl ResearchState {
    /// Aktuelle Stufe einer wiederholbaren Endgame-Technologie (M86).
    #[must_use]
    pub fn repeatable_level(&self, tech: RepeatableTech) -> u32 {
        self.repeatable_levels.get(&tech).copied().unwrap_or(0)
    }

    /// Prüft, ob wiederholbare Endgame-Technologien freigeschaltet sind (mind. eine Tier-5+-Tech erforscht, M86/M115).
    #[must_use]
    pub fn has_unlocked_repeatables(&self, db: &GameDatabase) -> bool {
        self.unlocked_techs
            .iter()
            .filter_map(|id| db.tech(id))
            .any(|t| t.tier >= 5)
    }

    /// Anzahl der erforschten gefährlichen Technologien (`TechRarity::Dangerous`, M115).
    #[must_use]
    pub fn dangerous_tech_count(&self, db: &GameDatabase) -> usize {
        self.unlocked_techs
            .iter()
            .filter_map(|id| db.tech(id))
            .filter(|t| t.rarity == crate::data::TechRarity::Dangerous)
            .count()
    }

    /// Um wie viele Runden die Endgame-Krise durch gefährliche Technologien beschleunigt wird (M115).
    #[must_use]
    pub fn crisis_risk_turn_offset(&self, db: &GameDatabase) -> u32 {
        ((self.dangerous_tech_count(db) as u32) * 10).min(40)
    }

    /// Liefert alle aktuell aktiven Forschungs-Durchbrüche (M87).
    #[must_use]
    pub fn active_breakthroughs(&self) -> Vec<ResearchBreakthrough> {
        ResearchBreakthrough::ALL
            .into_iter()
            .filter(|bt| {
                let (a, b) = bt.required_techs();
                self.is_unlocked(&TechId(a.to_string()))
                    && self.is_unlocked(&TechId(b.to_string()))
            })
            .collect()
    }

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
        self.active_slots.retain(|_, (tid, _)| tid != &tech_id);
        self.sync_primary_active();
        self.unlocked_techs.insert(tech_id);
    }

    fn sync_primary_active(&mut self) {
        if let Some(ref active) = self.active_tech {
            if let Some((_, prog)) = self.active_slots.values().find(|(id, _)| id == active) {
                self.progress = *prog;
                return;
            }
        }
        if let Some((tid, prog)) = self.active_slots.values().next() {
            self.active_tech = Some(tid.clone());
            self.progress = *prog;
        } else if self.active_slots.is_empty() && self.active_tech.is_none() {
            self.progress = 0;
        }
    }

    /// Setzt die prozentuale Forschungs-Gewichtung der 3 Disziplinen (Summe muss 100 ergeben, M80).
    pub fn set_discipline_weights(
        &mut self,
        physics: u8,
        engineering: u8,
        society: u8,
    ) -> Result<(), GameError> {
        let sum = u16::from(physics) + u16::from(engineering) + u16::from(society);
        if sum != 100 {
            return Err(GameError::InvalidCommand(format!(
                "Forschungs-Gewichtung muss in Summe 100 % ergeben (aktuell {sum} %)."
            )));
        }
        self.discipline_weights
            .insert(ResearchDiscipline::Physics, physics);
        self.discipline_weights
            .insert(ResearchDiscipline::Engineering, engineering);
        self.discipline_weights
            .insert(ResearchDiscipline::Society, society);
        Ok(())
    }

    /// Gewicht (in %) einer Disziplin.
    #[must_use]
    pub fn discipline_weight(&self, disc: ResearchDiscipline) -> u8 {
        self.discipline_weights.get(&disc).copied().unwrap_or(33)
    }

    /// Prüft, ob eine Technologie aktuell in irgendeinem der 3 Disziplin-Slots erforscht wird.
    #[must_use]
    pub fn is_in_progress(&self, tech_id: &TechId) -> bool {
        self.active_tech.as_ref() == Some(tech_id)
            || self.active_slots.values().any(|(id, _)| id == tech_id)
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
        } else if self.is_in_progress(&tech.id) {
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

        let disc = ResearchDiscipline::for_category(&tech.category);
        let already_in_slot = self
            .active_slots
            .get(&disc)
            .is_some_and(|(id, _)| id == &tech_id);
        if !already_in_slot {
            self.active_slots.insert(disc, (tech_id.clone(), 0));
            self.active_tech = Some(tech_id);
            self.progress = 0;
        }

        Ok(())
    }

    /// Verteilt Forschungspunkte auf alle aktiven Disziplin-Slots (M80) und liefert alle abgeschlossenen Techs.
    pub fn advance_all(
        &mut self,
        research_points: i32,
        db: &GameDatabase,
        is_creative: bool,
    ) -> Vec<TechId> {
        if research_points <= 0 {
            return Vec::new();
        }
        if self.active_slots.is_empty() {
            return self
                .advance(research_points, db, is_creative)
                .into_iter()
                .collect();
        }

        let active_discs: Vec<ResearchDiscipline> = self.active_slots.keys().copied().collect();
        let total_weight: i32 = active_discs
            .iter()
            .map(|d| i32::from(self.discipline_weight(*d)).max(1))
            .sum::<i32>()
            .max(1);

        let mut completed = Vec::new();
        let mut remaining_rp = research_points;
        for (idx, disc) in active_discs.iter().enumerate() {
            let remaining_slots = (active_discs.len() - idx) as i32;
            let share = if remaining_slots <= 1 {
                remaining_rp
            } else {
                let w = i32::from(self.discipline_weight(*disc)).max(1);
                let raw = (research_points * w + total_weight / 2) / total_weight;
                let max_for_this = (remaining_rp - (remaining_slots - 1)).max(0);
                let s = if remaining_rp >= remaining_slots {
                    raw.clamp(1, max_for_this)
                } else {
                    raw.min(remaining_rp)
                };
                remaining_rp -= s;
                s
            };
            let Some((tid, prog)) = self.active_slots.get_mut(disc) else {
                continue;
            };
            let tid_clone = tid.clone();
            let Some(tech) = db.tech(&tid_clone) else {
                self.active_slots.remove(disc);
                continue;
            };
            *prog += share;
            if *prog >= tech.cost {
                self.unlocked_techs.insert(tid_clone.clone());
                self.skipped_techs.remove(&tid_clone);
                if !is_creative {
                    if let Some(group) = &tech.tier_group {
                        for sibling in db.techs_in_tier_group(group) {
                            if sibling.id != tid_clone && !self.unlocked_techs.contains(&sibling.id)
                            {
                                self.skipped_techs.insert(sibling.id.clone());
                            }
                        }
                    }
                }
                self.active_slots.remove(disc);
                if self.active_tech.as_ref() == Some(&tid_clone) {
                    self.active_tech = None;
                    self.progress = 0;
                }
                completed.push(tid_clone);
            }
        }
        self.sync_primary_active();
        completed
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
        assert!(max_tier >= 6, "Expanded tech tree must reach at least Tier 6, got {max_tier}");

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

    #[test]
    fn parallel_three_discipline_research_advances_and_completes_together() {
        use crate::ResearchDiscipline;
        let mut engine = test_engine();
        let eng_tech = TechId("orbital_construction".to_string());
        let phy_tech = TechId("laser_optics".to_string());
        let soc_tech = TechId("galactic_economics".to_string());

        engine
            .execute(GameCommand::SelectResearch {
                tech_id: eng_tech.clone(),
            })
            .expect("select eng");
        engine
            .execute(GameCommand::SelectResearch {
                tech_id: phy_tech.clone(),
            })
            .expect("select phy");
        engine
            .execute(GameCommand::SelectResearch {
                tech_id: soc_tech.clone(),
            })
            .expect("select soc");

        assert_eq!(engine.state().empire.research.active_slots.len(), 3);
        assert_eq!(engine.tech_status(&eng_tech), Some(TechStatus::InProgress));
        assert_eq!(engine.tech_status(&phy_tech), Some(TechStatus::InProgress));
        assert_eq!(engine.tech_status(&soc_tech), Some(TechStatus::InProgress));

        engine
            .execute(GameCommand::SetResearchWeights {
                physics: 50,
                engineering: 30,
                society: 20,
            })
            .expect("set weights");
        assert_eq!(
            engine
                .state()
                .empire
                .research
                .discipline_weight(ResearchDiscipline::Physics),
            50
        );
        assert!(engine
            .execute(GameCommand::SetResearchWeights {
                physics: 50,
                engineering: 50,
                society: 50,
            })
            .is_err());

        // 1 Runde laufen -> alle 3 Slots machen Fortschritt
        engine.execute(GameCommand::EndTurn).expect("turn 1");
        let slots = &engine.state().empire.research.active_slots;
        assert!(slots.values().all(|(_, prog)| *prog > 0));
    }

    #[test]
    fn rare_and_dangerous_techs_grant_strong_bonuses_and_validate() {
        use crate::TechRarity;
        let mut engine = test_engine();
        let rare_count = engine
            .db()
            .techs
            .iter()
            .filter(|t| t.rarity == TechRarity::Rare)
            .count();
        let danger_count = engine
            .db()
            .techs
            .iter()
            .filter(|t| t.rarity == TechRarity::Dangerous)
            .count();
        assert!(rare_count >= 2 && danger_count >= 2);

        let base_range = engine.player_fuel_range();
        let base_rp_mod = engine
            .state()
            .empire
            .effective_modifiers()
            .research_per_scientist_bonus;

        let mut st = engine.state().clone();
        st.empire
            .research
            .unlock_external(TechId("spacetime_folding".to_string()));
        st.empire
            .research
            .unlock_external(TechId("sentient_ai_matrix".to_string()));
        let ron = ron::to_string(&st).expect("ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("load");

        assert!(engine.player_fuel_range() >= base_range + 150.0);
        assert_eq!(
            engine
                .state()
                .empire
                .effective_modifiers()
                .research_per_scientist_bonus,
            base_rp_mod + 2
        );
    }

    #[test]
    fn starlane_creation_and_subspace_snare_work() {
        use crate::SystemId;
        let mut engine = test_engine();
        let home_sys = engine.state().colonies[0].system_id;
        let other_sys = SystemId(3);

        // Ohne Techs abgelehnt
        assert!(engine
            .execute(GameCommand::CreateStarlane {
                from_system: home_sys,
                to_system: other_sys,
            })
            .is_err());
        assert!(engine
            .execute(GameCommand::ToggleSubspaceSnare {
                system_id: home_sys,
            })
            .is_err());

        let mut st = engine.state().clone();
        st.empire
            .research
            .unlock_external(TechId("starlane_stabilizer".to_string()));
        st.empire
            .research
            .unlock_external(TechId("subspace_snare".to_string()));
        st.empire.credits = 500;
        st.empire.influence = 50;
        let ron = ron::to_string(&st).expect("ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("load");

        engine
            .execute(GameCommand::CreateStarlane {
                from_system: home_sys,
                to_system: other_sys,
            })
            .expect("create starlane");
        assert!(engine
            .state()
            .galaxy
            .hyperlanes
            .contains(&(home_sys, other_sys)));

        engine
            .execute(GameCommand::ToggleSubspaceSnare {
                system_id: home_sys,
            })
            .expect("enable snare");
        assert!(engine.state().snared_systems.contains(&home_sys));
    }

    #[test]
    fn ecopolis_and_gaia_synthesis_upgrade_colony_permanently() {
        use crate::Biome;
        let mut engine = test_engine();
        let col_id = engine.player_colony_ids()[0];

        let mut st = engine.state().clone();
        st.empire
            .research
            .unlock_external(TechId("ecopolis_project".to_string()));
        st.empire
            .research
            .unlock_external(TechId("gaia_synthesis".to_string()));
        st.empire.credits = 600;
        let ron = ron::to_string(&st).expect("ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("load");

        let max_before = engine.state().colonies[0].max_population;
        engine
            .execute(GameCommand::UpgradeToEcopolis { colony_id: col_id })
            .expect("ecopolis");
        assert!(engine.state().colonies[0].is_ecopolis);
        assert_eq!(engine.state().colonies[0].max_population, max_before + 8);

        let pid = engine.state().colonies[0].planet_id;
        engine
            .execute(GameCommand::SynthesizeGaia { colony_id: col_id })
            .expect("gaia");
        assert_eq!(
            engine.state().galaxy.planet(pid).expect("planet").biome,
            Biome::Gaia
        );
        assert_eq!(engine.state().colonies[0].max_population, max_before + 12);
    }

    #[test]
    fn repeatable_endgame_techs_scale_cost_and_apply_modifiers() {
        use super::RepeatableTech;
        let mut engine = test_engine();

        // Vor Tier 5/6 gesperrt
        assert!(engine
            .execute(GameCommand::ResearchRepeatable {
                tech: RepeatableTech::ReinforcedArmor,
            })
            .is_err());

        // Tier-6-Tech freischalten & RP bereitstellen
        let mut st = engine.state().clone();
        st.empire
            .research
            .unlock_external(TechId("omega_weapons".to_string()));
        st.empire.research_points = 1000;
        let ron = ron::to_string(&st).expect("ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("load");

        let mods_before = engine.state().empire.effective_modifiers();
        engine
            .execute(GameCommand::ResearchRepeatable {
                tech: RepeatableTech::ReinforcedArmor,
            })
            .expect("level 1");
        assert_eq!(
            engine
                .state()
                .empire
                .research
                .repeatable_level(RepeatableTech::ReinforcedArmor),
            1
        );
        assert_eq!(engine.state().empire.research_points, 700); // 1000 - 300

        engine
            .execute(GameCommand::ResearchRepeatable {
                tech: RepeatableTech::ReinforcedArmor,
            })
            .expect("level 2");
        assert_eq!(
            engine
                .state()
                .empire
                .research
                .repeatable_level(RepeatableTech::ReinforcedArmor),
            2
        );
        assert_eq!(engine.state().empire.research_points, 250); // 700 - 450

        let mods_after = engine.state().empire.effective_modifiers();
        assert_eq!(
            mods_after.combat_attack_bonus_pct,
            mods_before.combat_attack_bonus_pct + 10
        );
    }

    #[test]
    fn breakthroughs_reverse_engineering_and_tech_path_search_work() {
        use super::{compute_tech_path, ResearchBreakthrough};
        use crate::{DebrisField, Fleet, FleetId, FleetStatus, HullId, Ship, ShipDesignId, ShipId};

        let mut engine = test_engine();
        let db = engine.db().clone();

        // 1. Tech-Pfad-Suche für Tier-6-Zieltech 'omega_weapons'
        let path_before = compute_tech_path(
            &TechId("omega_weapons".to_string()),
            &engine.state().empire.research,
            &db,
        );
        assert!(path_before.contains(&TechId("omega_weapons".to_string())));
        assert!(path_before.len() >= 3);

        // 2. Forschungs-Durchbruch 'QuantumLogistics' & Reverse-Engineering aus Trümmern
        let home_sys = engine.state().colonies[0].system_id;
        let mut st = engine.state().clone();
        st.empire
            .research
            .unlock_external(TechId("quantum_drives".to_string()));
        st.empire
            .research
            .unlock_external(TechId("stellar_logistics".to_string()));
        // KI besitzt eine Tech, die der Spieler noch nicht hat
        let foreign_tech = TechId("tachyon_beams".to_string());
        if let Some(ai) = st.ai_empires.first_mut() {
            ai.research.unlock_external(foreign_tech.clone());
        }
        // Wissenschaftsschiff + Trümmerfeld im Heimatsystem platzieren
        st.fleets.push(Fleet {
            id: FleetId(999),
            owner: st.empire.id,
            name: "Forschungs-Scout".to_string(),
            status: FleetStatus::Orbiting(home_sys),
            ships: vec![Ship {
                id: ShipId(999),
                design_id: Some(ShipDesignId(1)),
                hull_id: HullId(crate::SCIENCE_VESSEL_HULL_ID.to_string()),
                name: "Wissenschaftsschiff".to_string(),
                max_hp: 18,
                current_hp: 18,
                attack: 0,
                speed: 145.0,
                can_colonize: false,
                shields: 0,
                armor: 0,
                hit_chance_bonus: 0,
                evasion: 0,
                initiative: 10,
                fuel_range_bonus: 150.0,
                troop_capacity: 0,
                combat_xp: 0,
            }],
        });
        st.debris_fields.push(DebrisField {
            system_id: home_sys,
            research_value: 30,
            alloys_value: 5,
            turns_remaining: 10,
        });
        let ron = ron::to_string(&st).expect("ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("load");

        assert!(engine
            .state()
            .empire
            .research
            .active_breakthroughs()
            .contains(&ResearchBreakthrough::QuantumLogistics));
        assert!(engine.state().empire.effective_modifiers().credits_per_pop_bonus >= 2);

        let events = engine
            .execute(GameCommand::SalvageDebris {
                system_id: home_sys,
            })
            .expect("salvage with reverse engineering");
        assert!(
            engine.state().empire.research.is_unlocked(&foreign_tech),
            "Reverse-Engineering muss fremde KI-Tech direkt freischalten"
        );
        assert!(events
            .iter()
            .any(|e| matches!(e, crate::GameEvent::TechResearched { tech_id } if tech_id == &foreign_tech)));
    }

    #[test]
    fn m115_deep_tech_tree_has_80_plus_techs_tier10_dangerous_risk_and_repeatables() {
        use super::{RepeatableTech, ResearchState};
        use crate::TechRarity;
        let db = GameDatabase::load_embedded().expect("embedded db");
        assert!(
            db.techs.len() >= 80,
            "M115: erwartete mind. 80 Technologien, gefunden: {}",
            db.techs.len()
        );
        assert!(
            db.techs.iter().any(|t| t.tier == 10),
            "M115: muss Tier-10-Endgame-Technologien enthalten"
        );

        let dangerous_techs: Vec<_> = db
            .techs
            .iter()
            .filter(|t| t.rarity == TechRarity::Dangerous)
            .collect();
        assert!(
            dangerous_techs.len() >= 4,
            "M115: erwartete mind. 4 gefährliche Technologien, gefunden: {}",
            dangerous_techs.len()
        );

        // 1. Gefährliche Techs erhöhen das Krisenrisiko stufenweise
        let mut research = ResearchState::default();
        assert_eq!(research.crisis_risk_turn_offset(&db), 0);
        research.unlocked_techs.insert(dangerous_techs[0].id.clone());
        assert_eq!(research.crisis_risk_turn_offset(&db), 10);
        research.unlocked_techs.insert(dangerous_techs[1].id.clone());
        assert_eq!(research.crisis_risk_turn_offset(&db), 20);

        // 2. Neue Tier-3 "1 aus 3"-Wahl sperrt Geschwister für Nicht-Kreative, nicht für Kreative
        let mut non_creative = ResearchState::default();
        non_creative
            .unlocked_techs
            .insert(TechId("mass_drivers".to_string()));
        non_creative
            .unlocked_techs
            .insert(TechId("ion_pulses".to_string()));
        non_creative
            .select_research(TechId("heavy_railgun_arrays".to_string()), &db)
            .expect("Tier-3 Wahl starten");
        let completed = non_creative.advance_all(1500, &db, false);
        assert!(completed.contains(&TechId("heavy_railgun_arrays".to_string())));
        assert!(non_creative.is_skipped(&TechId("graviton_beams".to_string())));

        let mut creative = ResearchState::default();
        creative
            .unlocked_techs
            .insert(TechId("mass_drivers".to_string()));
        creative
            .unlocked_techs
            .insert(TechId("ion_pulses".to_string()));
        creative
            .select_research(TechId("heavy_railgun_arrays".to_string()), &db)
            .expect("Kreative Tier-3 Wahl starten");
        creative.advance_all(1500, &db, true);
        assert!(!creative.is_skipped(&TechId("graviton_beams".to_string())));

        // 3. Neue wiederholbare Techs (IndustrialOutput & ShieldOvercharge)
        assert_eq!(RepeatableTech::ALL.len(), 6);
        assert!(RepeatableTech::cost_for_level(2) > RepeatableTech::cost_for_level(0));
    }
}
