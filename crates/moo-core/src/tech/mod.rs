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
mod tests;
