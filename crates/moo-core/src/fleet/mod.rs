use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::{
    colony::EmpireId,
    command::GameError,
    data::{GameDatabase, HullId, ShipSystemId, TechId, WeaponId},
    galaxy::{StarSystem, SystemId},
    tech::ResearchState,
};

/// Standard-Geschwindigkeit eines Aufklärers (Galaxie-Einheiten pro Runde).
pub const SCOUT_SPEED: f32 = 150.0;
/// Standard-Geschwindigkeit eines Kolonieschiffs (Galaxie-Einheiten pro Runde).
pub const COLONY_SHIP_SPEED: f32 = 110.0;
/// Basis-Treibstoffreichweite ab eigenen Kolonien & Außenposten (Galaxie-Einheiten).
pub const BASE_FUEL_RANGE: f32 = 380.0;
/// Reichweiten-Bonus durch Technologie `nuclear_drive`.
pub const NUCLEAR_DRIVE_RANGE_BONUS: f32 = 300.0;
/// Reichweiten-Bonus durch Technologie `fusion_power`.
pub const FUSION_POWER_RANGE_BONUS: f32 = 450.0;

/// Eindeutige ID einer Flotte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct FleetId(pub u32);

/// Eindeutige ID eines einzelnen Schiffs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ShipId(pub u32);

/// Eindeutige ID eines gespeicherten Schiffsdesigns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ShipDesignId(pub u32);

/// Waffen-Modifikation für Schiffsdesigns (M81/M116: MoO2-inspiriert).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WeaponMod {
    #[default]
    Standard,
    /// Schwerer Lauf (+40 % Schaden, +30 % Kosten).
    Heavy,
    /// Autofeuer / Schnellfeuer (+25 % Schaden, +10 Trefferchance, +20 % Kosten).
    RapidFire,
    /// Schilddurchdringend (+15 % Schaden, +15 Trefferchance, +25 % Kosten).
    ShieldPiercing,
    /// Punktverteidigung (-20 % Schaden, +25 Trefferchance, +10 Ausweichen, -15 % Kosten, M116).
    PointDefense,
    /// Kontinuierlicher Strahl (+30 % Schaden, +15 Trefferchance, +35 % Kosten, M116).
    ContinuousBeam,
}

impl WeaponMod {
    #[must_use]
    pub const fn all() -> [Self; 6] {
        [
            Self::Standard,
            Self::Heavy,
            Self::RapidFire,
            Self::ShieldPiercing,
            Self::PointDefense,
            Self::ContinuousBeam,
        ]
    }
}

/// Maximale Anzahl an Titanen pro Imperium (1 Titan je 3 Kolonien, mind. 1, M116).
#[must_use]
pub const fn max_titans_for_empire(colony_count: usize) -> usize {
    let scaled = colony_count / 3;
    if scaled < 1 {
        1
    } else {
        scaled
    }
}

/// Liefert den Flotten-Angriffs-Aurabonus in % (+15 %), falls ein Schiff der Flotte
/// einen `fleet_command_core` trägt (M116).
#[must_use]
pub fn fleet_command_aura_bonus_pct(fleet: &Fleet, designs: &[ShipDesign]) -> u32 {
    let has_core = fleet.ships.iter().any(|ship| {
        ship.design_id.is_some_and(|did| {
            designs
                .iter()
                .find(|d| d.id == did)
                .is_some_and(|d| d.systems.iter().any(|s| s.as_str() == "fleet_command_core"))
        })
    });
    if has_core {
        15
    } else {
        0
    }
}

/// Berechnet den Jäger-/Bomber-Staffel-Zusatzschaden (+20 %) für Schiffe mit `carrier_hangar` (M116).
#[must_use]
pub fn carrier_hangar_strike_bonus(design: &ShipDesign) -> u32 {
    if design.systems.iter().any(|s| s.as_str() == "carrier_hangar") {
        (design.attack * 20) / 100
    } else {
        0
    }
}

/// Prüft, ob ein Angreifer mit `boarding_pods` ein geschwächtes Zielschiff (<= 25 % HP) kapern kann (M116).
#[must_use]
pub fn can_board_target(attacker_design: &ShipDesign, target_hp: u32, target_max_hp: u32) -> bool {
    target_hp > 0
        && target_max_hp > 0
        && target_hp.saturating_mul(4) <= target_max_hp
        && attacker_design
            .weapons
            .iter()
            .any(|w| w.as_str() == "boarding_pods")
}

/// Berechnet den Miniaturisierungs-Rabatt (in %, 0..=60) für eine Waffe oder ein Subsystem (M81).
/// Pro Tech-Tier-Vorsprung in der jeweiligen Disziplin sinkt Platz- und Energiebedarf um 15 %.
#[must_use]
pub fn miniaturization_discount_pct(
    research: &ResearchState,
    db: &GameDatabase,
    required_tech: Option<&TechId>,
) -> u32 {
    let (base_tier, category) = match required_tech.and_then(|id| db.tech(id)) {
        Some(t) => (t.tier, Some(t.category.as_str())),
        None => (0_u8, None),
    };
    let highest_tier = research
        .unlocked_techs
        .iter()
        .filter_map(|id| db.tech(id))
        .filter(|t| category.is_none_or(|cat| t.category == cat))
        .map(|t| t.tier)
        .max()
        .unwrap_or(0);
    let lead = highest_tier.saturating_sub(base_tier);
    (u32::from(lead) * 15).min(60)
}

fn scale_miniaturized(value: u32, discount_pct: u32) -> u32 {
    if value == 0 {
        return 0;
    }
    ((value * (100 - discount_pct.min(60))) / 100).max(1)
}

/// Wendet eine Waffen-Modifikation auf die Werte einer Design-Vorschau an (M81/M116).
pub fn apply_weapon_mod_to_preview(preview: &mut ShipDesignPreview, weapon_mod: WeaponMod) {
    match weapon_mod {
        WeaponMod::Standard => {}
        WeaponMod::Heavy => {
            preview.attack = (preview.attack * 140) / 100;
            preview.cost = (preview.cost * 130) / 100;
        }
        WeaponMod::RapidFire => {
            preview.attack = (preview.attack * 125) / 100;
            preview.hit_chance_bonus += 10;
            preview.cost = (preview.cost * 120) / 100;
        }
        WeaponMod::ShieldPiercing => {
            preview.attack = (preview.attack * 115) / 100;
            preview.hit_chance_bonus += 15;
            preview.cost = (preview.cost * 125) / 100;
        }
        WeaponMod::PointDefense => {
            preview.attack = ((preview.attack * 80) / 100).max(1);
            preview.hit_chance_bonus += 25;
            preview.evasion += 10;
            preview.cost = ((preview.cost * 85) / 100).max(1);
        }
        WeaponMod::ContinuousBeam => {
            preview.attack = (preview.attack * 130) / 100;
            preview.hit_chance_bonus += 15;
            preview.cost = (preview.cost * 135) / 100;
        }
    }
}

/// Gespeicherter Schiffsentwurf des Spielers (Rumpf + Waffen + Subsysteme + berechnete Werte).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShipDesign {
    pub id: ShipDesignId,
    pub name: String,
    pub hull_id: HullId,
    pub weapons: Vec<WeaponId>,
    #[serde(default)]
    pub systems: Vec<ShipSystemId>,
    pub cost: i32,
    pub max_hp: u32,
    pub attack: u32,
    #[serde(default)]
    pub shields: u32,
    #[serde(default)]
    pub armor: u32,
    #[serde(default)]
    pub hit_chance_bonus: i32,
    #[serde(default)]
    pub evasion: i32,
    #[serde(default)]
    pub initiative: i32,
    #[serde(default)]
    pub fuel_range_bonus: f32,
    pub space_used: u32,
    pub power_used: u32,
    pub speed: f32,
    pub can_colonize: bool,
    #[serde(default)]
    pub troop_capacity: u32,
    /// Aktive Waffen-Modifikation dieses Schiffsdesigns (M81).
    #[serde(default)]
    pub weapon_mod: WeaponMod,
}

/// Berechnete Vorschau-Werte für den Schiffsdesigner im UI (inkl. Validierungsstatus).
#[derive(Debug, Clone, PartialEq)]
pub struct ShipDesignPreview {
    pub cost: i32,
    pub max_hp: u32,
    pub attack: u32,
    pub shields: u32,
    pub armor: u32,
    pub hit_chance_bonus: i32,
    pub evasion: i32,
    pub initiative: i32,
    pub fuel_range_bonus: f32,
    pub space_used: u32,
    pub space_max: u32,
    pub power_used: u32,
    pub power_max: u32,
    pub speed: f32,
    pub can_colonize: bool,
    pub troop_capacity: u32,
    pub validation_error: Option<String>,
}

/// Berechnet die Credits-Kosten für das Refit eines bestehenden Schiffs auf ein neues Design.
#[must_use]
pub fn calculate_refit_cost(old_design_cost: i32, new_design_cost: i32) -> i32 {
    let diff = (new_design_cost - old_design_cost).max(0);
    diff * 2 + 15
}

/// Validiert ein Schiffsdesign (Rumpf, Waffen, Subsysteme, Tech-Freischaltung, Platz & Energie)
/// und liefert die berechneten Werte zurück.
pub fn validate_ship_design(
    name: &str,
    hull_id: &HullId,
    weapons: &[WeaponId],
    systems: &[ShipSystemId],
    research: &ResearchState,
    db: &GameDatabase,
) -> Result<ShipDesignPreview, GameError> {
    if name.trim().is_empty() {
        return Err(GameError::InvalidCommand(
            "Der Name des Schiffsdesigns darf nicht leer sein.".to_string(),
        ));
    }

    let Some(hull) = db.hull(hull_id) else {
        return Err(GameError::InvalidCommand(format!(
            "Unbekannter Schiffsrumpf '{}'.",
            hull_id.as_str()
        )));
    };

    if let Some(req_tech) = &hull.required_tech {
        if !research.is_unlocked(req_tech) {
            return Err(GameError::InvalidCommand(format!(
                "Rumpf '{}' benötigt Technologie '{}'.",
                hull.name,
                req_tech.as_str()
            )));
        }
    }

    let mut space_used = 0_u32;
    let mut power_used = 0_u32;
    let mut attack = 0_u32;
    let mut shields = 0_u32;
    let mut armor = 0_u32;
    let mut hit_chance_bonus = 0_i32;
    let mut evasion = 0_i32;
    let mut initiative = 0_i32;
    let mut speed = hull.speed;
    let mut fuel_range_bonus = 0.0_f32;
    let mut cost = hull.cost;

    for weapon_id in weapons {
        let Some(weapon) = db.weapon(weapon_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Unbekannte Waffe '{}'.",
                weapon_id.as_str()
            )));
        };
        if let Some(req_tech) = &weapon.required_tech {
            if !research.is_unlocked(req_tech) {
                return Err(GameError::InvalidCommand(format!(
                    "Waffe '{}' benötigt Technologie '{}'.",
                    weapon.name,
                    req_tech.as_str()
                )));
            }
        }
        let disc = miniaturization_discount_pct(research, db, weapon.required_tech.as_ref());
        space_used = space_used.saturating_add(scale_miniaturized(weapon.space, disc));
        power_used = power_used.saturating_add(scale_miniaturized(weapon.power, disc));
        attack = attack.saturating_add(weapon.damage);
        cost = cost.saturating_add(weapon.cost);
    }

    let blueprint_slots = hull.blueprint_slots();
    let max_slots_for = |slot: crate::data::ShipSystemSlot| -> usize {
        use crate::data::{HullSlotKind, ShipSystemSlot};
        let target_kind = match slot {
            ShipSystemSlot::Shield => HullSlotKind::Shield,
            ShipSystemSlot::Armor => HullSlotKind::Armor,
            ShipSystemSlot::Computer => HullSlotKind::Computer,
            ShipSystemSlot::Drive => HullSlotKind::Drive,
            ShipSystemSlot::FuelCell => HullSlotKind::FuelCell,
            ShipSystemSlot::Special => HullSlotKind::Special,
        };
        blueprint_slots
            .iter()
            .filter(|s| s.kind == target_kind)
            .count()
            .max(1)
    };
    let mut slot_counts: std::collections::HashMap<crate::data::ShipSystemSlot, usize> =
        std::collections::HashMap::new();
    let mut used_system_ids: HashSet<&ShipSystemId> = HashSet::new();
    for sys_id in systems {
        let Some(sys) = db.ship_system(sys_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Unbekanntes Subsystem '{}'.",
                sys_id.as_str()
            )));
        };
        if !used_system_ids.insert(sys_id) {
            return Err(GameError::InvalidCommand(format!(
                "Subsystem '{}' darf nicht doppelt eingebaut werden.",
                sys.name
            )));
        }
        let count = slot_counts.entry(sys.slot).or_insert(0);
        *count += 1;
        let max_allowed = max_slots_for(sys.slot);
        if *count > max_allowed {
            return Err(GameError::InvalidCommand(format!(
                "Subsystem-Slot {:?} darf auf '{}' maximal {}x belegt werden.",
                sys.slot, hull.name, max_allowed
            )));
        }
        if let Some(req_tech) = &sys.required_tech {
            if !research.is_unlocked(req_tech) {
                return Err(GameError::InvalidCommand(format!(
                    "Subsystem '{}' benötigt Technologie '{}'.",
                    sys.name,
                    req_tech.as_str()
                )));
            }
        }
        let disc = miniaturization_discount_pct(research, db, sys.required_tech.as_ref());
        space_used = space_used.saturating_add(scale_miniaturized(sys.space, disc));
        power_used = power_used.saturating_add(scale_miniaturized(sys.power, disc));
        cost = cost.saturating_add(sys.cost);
        shields = shields.saturating_add(sys.shield_bonus);
        armor = armor.saturating_add(sys.armor_bonus);
        hit_chance_bonus += sys.hit_chance_bonus;
        evasion += sys.evasion_bonus;
        initiative += sys.initiative_bonus;
        speed += sys.speed_bonus;
        fuel_range_bonus += sys.fuel_range_bonus;
    }

    if space_used > hull.space {
        return Err(GameError::InvalidCommand(format!(
            "Nicht genügend Platz im Rumpf '{}' ({space_used}/{}).",
            hull.name, hull.space
        )));
    }

    if power_used > hull.power {
        return Err(GameError::InvalidCommand(format!(
            "Nicht genügend Energie im Rumpf '{}' ({power_used}/{}).",
            hull.name, hull.power
        )));
    }

    Ok(ShipDesignPreview {
        cost,
        max_hp: hull.hit_points,
        attack,
        shields,
        armor,
        hit_chance_bonus,
        evasion,
        initiative,
        fuel_range_bonus,
        space_used,
        space_max: hull.space,
        power_used,
        power_max: hull.power,
        speed,
        can_colonize: hull.can_colonize,
        troop_capacity: hull.troop_capacity,
        validation_error: None,
    })
}

/// Erzeugt eine nicht-fehlbare Vorschau für den Schiffsdesigner im UI.
#[must_use]
pub fn preview_ship_design(
    name: &str,
    hull_id: &HullId,
    weapons: &[WeaponId],
    systems: &[ShipSystemId],
    research: &ResearchState,
    db: &GameDatabase,
) -> Option<ShipDesignPreview> {
    let hull = db.hull(hull_id)?;
    let mut space_used = 0_u32;
    let mut power_used = 0_u32;
    let mut attack = 0_u32;
    let mut shields = 0_u32;
    let mut armor = 0_u32;
    let mut hit_chance_bonus = 0_i32;
    let mut evasion = 0_i32;
    let mut initiative = 0_i32;
    let mut speed = hull.speed;
    let mut fuel_range_bonus = 0.0_f32;
    let mut cost = hull.cost;

    for weapon_id in weapons {
        if let Some(weapon) = db.weapon(weapon_id) {
            let disc = miniaturization_discount_pct(research, db, weapon.required_tech.as_ref());
            space_used = space_used.saturating_add(scale_miniaturized(weapon.space, disc));
            power_used = power_used.saturating_add(scale_miniaturized(weapon.power, disc));
            attack = attack.saturating_add(weapon.damage);
            cost = cost.saturating_add(weapon.cost);
        }
    }

    for sys_id in systems {
        if let Some(sys) = db.ship_system(sys_id) {
            let disc = miniaturization_discount_pct(research, db, sys.required_tech.as_ref());
            space_used = space_used.saturating_add(scale_miniaturized(sys.space, disc));
            power_used = power_used.saturating_add(scale_miniaturized(sys.power, disc));
            cost = cost.saturating_add(sys.cost);
            shields = shields.saturating_add(sys.shield_bonus);
            armor = armor.saturating_add(sys.armor_bonus);
            hit_chance_bonus += sys.hit_chance_bonus;
            evasion += sys.evasion_bonus;
            initiative += sys.initiative_bonus;
            speed += sys.speed_bonus;
            fuel_range_bonus += sys.fuel_range_bonus;
        }
    }

    let validation_error = validate_ship_design(name, hull_id, weapons, systems, research, db)
        .err()
        .map(|e| e.to_string());

    Some(ShipDesignPreview {
        cost,
        max_hp: hull.hit_points,
        attack,
        shields,
        armor,
        hit_chance_bonus,
        evasion,
        initiative,
        fuel_range_bonus,
        space_used,
        space_max: hull.space,
        power_used,
        power_max: hull.power,
        speed,
        can_colonize: hull.can_colonize,
        troop_capacity: hull.troop_capacity,
        validation_error,
    })
}

/// Liefert die initialen Standard-Schiffsdesigns zu Spielbeginn.
#[must_use]
pub fn starter_ship_designs() -> Vec<ShipDesign> {
    vec![
        ShipDesign {
            id: ShipDesignId(1),
            name: "Aufklärer Mk I".to_string(),
            hull_id: HullId("scout_hull".to_string()),
            weapons: vec![WeaponId("laser_cannon".to_string())],
            systems: Vec::new(),
            cost: 40,
            max_hp: 10,
            attack: 4,
            shields: 0,
            armor: 0,
            hit_chance_bonus: 0,
            evasion: 0,
            initiative: 0,
            fuel_range_bonus: 0.0,
            space_used: 5,
            power_used: 4,
            speed: SCOUT_SPEED,
            can_colonize: false,
            troop_capacity: 0,
            weapon_mod: WeaponMod::Standard,
        },
        ShipDesign {
            id: ShipDesignId(2),
            name: "Kolonieschiff".to_string(),
            hull_id: HullId("colony_hull".to_string()),
            weapons: Vec::new(),
            systems: Vec::new(),
            cost: 80,
            max_hp: 15,
            attack: 0,
            shields: 0,
            armor: 0,
            hit_chance_bonus: 0,
            evasion: 0,
            initiative: 0,
            fuel_range_bonus: 0.0,
            space_used: 0,
            power_used: 0,
            speed: COLONY_SHIP_SPEED,
            can_colonize: true,
            troop_capacity: 0,
            weapon_mod: WeaponMod::Standard,
        },
        ShipDesign {
            id: ShipDesignId(3),
            name: "Wissenschaftsschiff Mk I".to_string(),
            hull_id: HullId("science_vessel_hull".to_string()),
            weapons: Vec::new(),
            systems: Vec::new(),
            cost: 55,
            max_hp: 18,
            attack: 0,
            shields: 0,
            armor: 0,
            hit_chance_bonus: 0,
            evasion: 5,
            initiative: 2,
            fuel_range_bonus: 40.0,
            space_used: 0,
            power_used: 0,
            speed: 145.0,
            can_colonize: false,
            troop_capacity: 0,
            weapon_mod: WeaponMod::Standard,
        },
        ShipDesign {
            id: ShipDesignId(4),
            name: "Truppentransporter Mk I".to_string(),
            hull_id: HullId("scout_hull".to_string()),
            weapons: vec![WeaponId("laser_cannon".to_string())],
            systems: Vec::new(),
            cost: 65,
            max_hp: 18,
            attack: 4,
            shields: 2,
            armor: 2,
            hit_chance_bonus: 0,
            evasion: 0,
            initiative: 0,
            fuel_range_bonus: 0.0,
            space_used: 5,
            power_used: 4,
            speed: COLONY_SHIP_SPEED,
            can_colonize: false,
            troop_capacity: 4,
            weapon_mod: WeaponMod::Standard,
        },
    ]
}

/// Veteranen-Rang eines Schiffs basierend auf Gefechts-XP (M100).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ShipRank {
    #[default]
    Recruit,
    Veteran,
    Elite,
}

impl ShipRank {
    /// Treffer- und Initiative-Bonus `(hit_bonus, init_bonus)` dieses Rangs.
    #[must_use]
    pub const fn combat_bonuses(self) -> (i32, i32) {
        match self {
            Self::Recruit => (0, 0),
            Self::Veteran => (10, 8),
            Self::Elite => (20, 16),
        }
    }

    /// i18n-Schlüssel-Suffix für das Rang-Abzeichen.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Recruit => "recruit",
            Self::Veteran => "veteran",
            Self::Elite => "elite",
        }
    }
}

/// Ein einzelnes Raumschiff innerhalb einer Flotte.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ship {
    pub id: ShipId,
    pub name: String,
    pub hull_id: HullId,
    pub design_id: Option<ShipDesignId>,
    pub max_hp: u32,
    pub current_hp: u32,
    pub attack: u32,
    #[serde(default)]
    pub shields: u32,
    #[serde(default)]
    pub armor: u32,
    #[serde(default)]
    pub hit_chance_bonus: i32,
    #[serde(default)]
    pub evasion: i32,
    #[serde(default)]
    pub initiative: i32,
    #[serde(default)]
    pub fuel_range_bonus: f32,
    pub speed: f32,
    pub can_colonize: bool,
    #[serde(default)]
    pub troop_capacity: u32,
    /// Gesammelte Kampferfahrung (XP) für Veteranen-Ränge (M100).
    #[serde(default)]
    pub combat_xp: u32,
}

impl Ship {
    /// Ermittelt den aktuellen Veteranen-Rang anhand von `combat_xp` (M100).
    #[must_use]
    pub const fn rank(&self) -> ShipRank {
        if self.combat_xp >= 150 {
            ShipRank::Elite
        } else if self.combat_xp >= 50 {
            ShipRank::Veteran
        } else {
            ShipRank::Recruit
        }
    }

    /// Vergibt Gefechts-XP und wendet Rang-Aufstiegs-Boni an (M100).
    pub fn award_combat_xp(&mut self, xp: u32) {
        let old_rank = self.rank();
        self.combat_xp = self.combat_xp.saturating_add(xp);
        let new_rank = self.rank();
        if new_rank != old_rank {
            let (old_h, old_i) = old_rank.combat_bonuses();
            let (new_h, new_i) = new_rank.combat_bonuses();
            self.hit_chance_bonus += new_h - old_h;
            self.initiative += new_i - old_i;
        }
    }
    #[must_use]
    pub fn new_scout(id: ShipId) -> Self {
        Self {
            id,
            name: "Aufklärer".to_string(),
            hull_id: HullId("scout_hull".to_string()),
            design_id: Some(ShipDesignId(1)),
            max_hp: 10,
            current_hp: 10,
            attack: 4,
            shields: 0,
            armor: 0,
            hit_chance_bonus: 0,
            evasion: 0,
            initiative: 0,
            fuel_range_bonus: 0.0,
            speed: SCOUT_SPEED,
            can_colonize: false,
            troop_capacity: 0,
            combat_xp: 0,
        }
    }

    #[must_use]
    pub fn new_colony_ship(id: ShipId) -> Self {
        Self {
            id,
            name: "Kolonieschiff".to_string(),
            hull_id: HullId("colony_hull".to_string()),
            design_id: Some(ShipDesignId(2)),
            max_hp: 15,
            current_hp: 15,
            attack: 0,
            shields: 0,
            armor: 0,
            hit_chance_bonus: 0,
            evasion: 0,
            initiative: 0,
            fuel_range_bonus: 0.0,
            speed: COLONY_SHIP_SPEED,
            can_colonize: true,
            troop_capacity: 0,
            combat_xp: 0,
        }
    }

    /// Erzeugt ein neutrales Piraten-/Wächter-Schiff für reiche Sternensysteme.
    #[must_use]
    pub fn new_pirate_raider(id: ShipId) -> Self {
        Self {
            id,
            name: "Piraten-Jäger".to_string(),
            hull_id: HullId("scout_hull".to_string()),
            design_id: None,
            max_hp: 14,
            current_hp: 14,
            attack: 5,
            shields: 2,
            armor: 1,
            hit_chance_bonus: 5,
            evasion: 0,
            initiative: 0,
            fuel_range_bonus: 0.0,
            speed: 120.0,
            can_colonize: false,
            troop_capacity: 0,
            combat_xp: 0,
        }
    }

    /// Erzeugt das legendäre Orion-Wächter-Schiff für das Orion-System (M21).
    #[must_use]
    pub fn new_orion_guardian(id: ShipId) -> Self {
        Self {
            id,
            name: "Orion-Wächter".to_string(),
            hull_id: HullId("cruiser_hull".to_string()),
            design_id: None,
            max_hp: 120,
            current_hp: 120,
            attack: 22,
            shields: 25,
            armor: 6,
            hit_chance_bonus: 20,
            evasion: 10,
            initiative: 15,
            fuel_range_bonus: 0.0,
            speed: 100.0,
            can_colonize: false,
            troop_capacity: 0,
            combat_xp: 0,
        }
    }

    /// Erzeugt eine neutrale Kristall-Entität als System-Wächter (M101).
    #[must_use]
    pub fn new_crystal_entity(id: ShipId) -> Self {
        Self {
            id,
            name: "Kristall-Entität".to_string(),
            hull_id: HullId("battleship_hull".to_string()),
            design_id: None,
            max_hp: 95,
            current_hp: 95,
            attack: 18,
            shields: 30,
            armor: 4,
            hit_chance_bonus: 15,
            evasion: 12,
            initiative: 14,
            fuel_range_bonus: 0.0,
            speed: 110.0,
            can_colonize: false,
            troop_capacity: 0,
            combat_xp: 0,
        }
    }

    /// Erzeugt einen neutralen Leeren-Leviathan als System-Wächter (M101).
    #[must_use]
    pub fn new_void_leviathan(id: ShipId) -> Self {
        Self {
            id,
            name: "Leeren-Leviathan".to_string(),
            hull_id: HullId("titan_hull".to_string()),
            design_id: None,
            max_hp: 160,
            current_hp: 160,
            attack: 28,
            shields: 15,
            armor: 8,
            hit_chance_bonus: 18,
            evasion: 6,
            initiative: 12,
            fuel_range_bonus: 0.0,
            speed: 95.0,
            can_colonize: false,
            troop_capacity: 0,
            combat_xp: 0,
        }
    }

    /// Erzeugt ein neues Schiff aus einem gespeicherten `ShipDesign`.
    #[must_use]
    pub fn from_design(id: ShipId, design: &ShipDesign) -> Self {
        Self {
            id,
            name: design.name.clone(),
            hull_id: design.hull_id.clone(),
            design_id: Some(design.id),
            max_hp: design.max_hp,
            current_hp: design.max_hp,
            attack: design.attack,
            shields: design.shields,
            armor: design.armor,
            hit_chance_bonus: design.hit_chance_bonus,
            evasion: design.evasion,
            initiative: design.initiative,
            fuel_range_bonus: design.fuel_range_bonus,
            speed: design.speed,
            can_colonize: design.can_colonize,
            troop_capacity: design.troop_capacity,
            combat_xp: 0,
        }
    }

    /// Rüstet das Schiff auf ein neues Design desselben Rumpftyps um (Refit) und repariert die Hülle.
    pub fn apply_refit(&mut self, design: &ShipDesign) {
        self.name = design.name.clone();
        self.design_id = Some(design.id);
        self.max_hp = design.max_hp;
        self.current_hp = design.max_hp;
        self.attack = design.attack;
        self.shields = design.shields;
        self.armor = design.armor;
        self.hit_chance_bonus = design.hit_chance_bonus;
        self.evasion = design.evasion;
        self.initiative = design.initiative;
        self.fuel_range_bonus = design.fuel_range_bonus;
        self.speed = design.speed;
        self.can_colonize = design.can_colonize;
        self.troop_capacity = design.troop_capacity;
    }
}

/// Aktueller Bewegungszustand einer Flotte.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FleetStatus {
    /// Die Flotte befindet sich im Orbit eines Sternensystems.
    Orbiting(SystemId),
    /// Die Flotte befindet sich auf dem Flug zwischen zwei Systemen.
    InTransit {
        origin: SystemId,
        destination: SystemId,
        turns_remaining: u32,
        total_turns: u32,
    },
}

/// Eine Flotte aus einem oder mehreren Raumschiffen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Fleet {
    pub id: FleetId,
    pub owner: EmpireId,
    pub name: String,
    pub ships: Vec<Ship>,
    pub status: FleetStatus,
}

impl Fleet {
    /// Geschwindigkeit der Flotte (bestimmt durch das langsamste Schiff).
    #[must_use]
    pub fn speed(&self) -> f32 {
        self.ships
            .iter()
            .map(|s| s.speed)
            .fold(f32::INFINITY, f32::min)
            .min(1000.0)
    }

    /// Gesamte Angriffskraft aller Schiffe dieser Flotte.
    #[must_use]
    pub fn total_attack(&self) -> u32 {
        self.ships.iter().map(|s| s.attack).sum()
    }

    /// Gesamte aktuelle Hüllenpunkte aller Schiffe dieser Flotte.
    #[must_use]
    pub fn total_hp(&self) -> u32 {
        self.ships.iter().map(|s| s.current_hp).sum()
    }

    /// Prüft, ob mindestens ein Schiff dieser Flotte Planeten kolonisieren kann.
    #[must_use]
    pub fn can_colonize(&self) -> bool {
        self.ships.iter().any(|s| s.can_colonize)
    }

    /// Gesamte Truppenkapazität aller Transporter in dieser Flotte.
    #[must_use]
    pub fn troop_capacity(&self) -> u32 {
        self.ships.iter().map(|s| s.troop_capacity).sum()
    }

    /// Zusätzliche Treibstoff-Reichweite durch installierte Treibstoffzellen (Minimum aller Schiffe der Flotte).
    #[must_use]
    pub fn fuel_range_bonus(&self) -> f32 {
        if self.ships.is_empty() {
            return 0.0;
        }
        self.ships
            .iter()
            .map(|s| s.fuel_range_bonus)
            .fold(f32::INFINITY, f32::min)
            .max(0.0)
    }

    /// Liefert die aktuelle System-ID, falls die Flotte im Orbit ist.
    #[must_use]
    pub const fn orbiting_system(&self) -> Option<SystemId> {
        match self.status {
            FleetStatus::Orbiting(sys) => Some(sys),
            FleetStatus::InTransit { .. } => None,
        }
    }
}

/// Berechnet die Reisezeit in Runden zwischen zwei Sternensystemen.
#[must_use]
pub fn calculate_travel_turns(origin: &StarSystem, destination: &StarSystem, speed: f32) -> u32 {
    if origin.id == destination.id {
        return 0;
    }
    let dx = destination.x - origin.x;
    let dy = destination.y - origin.y;
    let distance = (dx * dx + dy * dy).sqrt();
    let effective_speed = speed.max(1.0);
    let base = (distance / effective_speed).ceil().max(1.0) as u32;
    let ion_penalty = u32::from(
        origin.hazard == Some(crate::galaxy::SystemHazard::IonStorm)
            || destination.hazard == Some(crate::galaxy::SystemHazard::IonStorm),
    );
    base + ion_penalty
}

#[cfg(test)]
mod tests;
