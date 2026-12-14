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

    let mut used_slots = HashSet::new();
    for sys_id in systems {
        let Some(sys) = db.ship_system(sys_id) else {
            return Err(GameError::InvalidCommand(format!(
                "Unbekanntes Subsystem '{}'.",
                sys_id.as_str()
            )));
        };
        if !used_slots.insert(sys.slot) {
            return Err(GameError::InvalidCommand(format!(
                "Subsystem-Slot {:?} darf nur einmal belegt werden.",
                sys.slot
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
mod tests {
    use crate::{GalaxySize, GameCommand, GameConfig, GameEngine, TechId};

    #[test]
    fn merge_split_and_scrap_fleets_in_orbit() {
        let mut engine = GameEngine::new(42).expect("Engine");
        let player_id = engine.state().empire.id;
        let player_fleets: Vec<_> = engine
            .state()
            .fleets
            .iter()
            .filter(|f| f.owner == player_id)
            .map(|f| f.id)
            .collect();
        assert_eq!(player_fleets.len(), 2);
        let f1 = player_fleets[0];
        let f2 = player_fleets[1];

        // 1-Schiff-Flotte darf nicht geteilt werden.
        let ship_in_f1 = engine.state().fleet(f1).expect("f1").ships[0].id;
        assert!(engine
            .execute(GameCommand::SplitFleet {
                fleet_id: f1,
                ship_id: ship_in_f1,
            })
            .is_err());

        // Beide Startflotten im Heimatsystem zusammenlegen.
        engine
            .execute(GameCommand::MergeFleets {
                source_fleet: f2,
                target_fleet: f1,
            })
            .expect("Merge im selben Orbit");
        assert!(engine.state().fleet(f2).is_none());
        assert_eq!(engine.state().fleet(f1).expect("f1").ships.len(), 2);

        // Ein Schiff wieder abspalten.
        let second_ship = engine.state().fleet(f1).expect("f1").ships[1].id;
        engine
            .execute(GameCommand::SplitFleet {
                fleet_id: f1,
                ship_id: second_ship,
            })
            .expect("Split");
        assert_eq!(engine.state().fleet(f1).expect("f1").ships.len(), 1);

        // Schiff verschrotten liefert Credits und entfernt die leere Flotte.
        let credits_before = engine.state().empire.credits;
        engine
            .execute(GameCommand::ScrapShip {
                fleet_id: f1,
                ship_id: ship_in_f1,
            })
            .expect("Scrap");
        assert!(engine.state().fleet(f1).is_none());
        assert!(engine.state().empire.credits > credits_before);
    }

    #[test]
    fn fuel_range_blocks_distant_systems_until_nuclear_drive_is_researched() {
        let cfg = GameConfig {
            galaxy_size: GalaxySize::Huge,
            ai_count: 1,
            seed: Some(42),
            ..GameConfig::default()
        };
        let mut engine = GameEngine::from_config(&cfg).expect("Engine");
        let player_id = engine.state().empire.id;
        let scout_id = engine
            .state()
            .fleets
            .iter()
            .find(|f| f.owner == player_id)
            .expect("Scout")
            .id;

        let out_of_range_sys = engine
            .state()
            .galaxy
            .systems
            .iter()
            .find(|s| !engine.is_system_in_player_fuel_range(s.id))
            .map(|s| s.id)
            .expect("Riesige Galaxie muss Systeme außerhalb Basis-Reichweite haben");

        assert!(
            engine
                .execute(GameCommand::MoveFleet {
                    fleet_id: scout_id,
                    target_system: out_of_range_sys,
                })
                .is_err(),
            "Flug außerhalb der Treibstoff-Reichweite muss abgelehnt werden"
        );

        let base_range = engine.player_fuel_range();
        // Nuclear Drive erforschen -> Reichweite steigt deutlich.
        engine
            .execute(GameCommand::SelectResearch {
                tech_id: TechId("nuclear_drive".to_string()),
            })
            .expect("Research");
        for _ in 0..35 {
            while let Some(ev) = engine.state().pending_events.first().cloned() {
                engine
                    .execute(GameCommand::ResolveEvent {
                        active_id: ev.id,
                        choice_index: 0,
                    })
                    .expect("Event");
            }
            engine.execute(GameCommand::EndTurn).expect("Turn");
            if engine.player_fuel_range() > base_range {
                break;
            }
        }
        assert!(engine.player_fuel_range() > base_range);
    }

    #[test]
    fn miniaturization_shrinks_older_modules_and_weapon_mods_scale_stats() {
        use super::{apply_weapon_mod_to_preview, miniaturization_discount_pct, preview_ship_design, WeaponMod};
        use crate::{GameDatabase, HullId, ResearchState, TechId, WeaponId};

        let db = GameDatabase::load_embedded().expect("db");
        let mut research = ResearchState::default();
        let hull = HullId("scout_hull".to_string());
        let weapons = vec![
            WeaponId("laser_cannon".to_string()),
            WeaponId("laser_cannon".to_string()),
        ];

        let base_prev =
            preview_ship_design("Test", &hull, &weapons, &[], &research, &db).expect("base");
        assert_eq!(miniaturization_discount_pct(&research, &db, None), 0);

        // Tier-4-Waffentech freischalten -> Basis-Waffen schrumpfen deutlich (-60 % gedeckelt)
        research.unlock_external(TechId("tachyon_beams".to_string()));
        let mini_disc = miniaturization_discount_pct(&research, &db, None);
        assert_eq!(mini_disc, 60);
        let mini_prev =
            preview_ship_design("Test", &hull, &weapons, &[], &research, &db).expect("mini");
        assert!(
            mini_prev.space_used < base_prev.space_used
                && mini_prev.power_used < base_prev.power_used,
            "Higher tech tiers must miniaturize older weapon space & power"
        );

        let mut heavy = mini_prev.clone();
        apply_weapon_mod_to_preview(&mut heavy, WeaponMod::Heavy);
        assert!(heavy.attack > mini_prev.attack);
        assert!(heavy.cost > mini_prev.cost);
    }

    #[test]
    fn exotic_special_modules_and_orbital_disruptor_equip_on_capital_ships() {
        use super::{preview_ship_design, validate_ship_design};
        use crate::{GameDatabase, HullId, ResearchState, ShipSystemId, TechId, WeaponId};

        let db = GameDatabase::load_embedded().expect("db");
        let mut research = ResearchState::default();
        let doom_hull = HullId("doom_star_hull".to_string());
        let weapons = vec![WeaponId("orbital_disruptor".to_string())];

        // Ohne Technologien muss das Design abgelehnt werden.
        assert!(validate_ship_design(
            "Omega-Todesstern",
            &doom_hull,
            &weapons,
            &[ShipSystemId("phase_cloak".to_string())],
            &research,
            &db,
        )
        .is_err());

        for tid in [
            "zero_point_cells",
            "omega_weapons",
            "stealth_fields",
            "quantum_drives",
            "temporal_shields",
            "megastructure_engineering",
        ] {
            research.unlock_external(TechId(tid.to_string()));
        }

        // Jedes exotische Spezialmodul + Orbital-Disruptor muss sich sauber ausrüsten lassen.
        for (mod_id, min_evasion, min_init, min_hit, min_shields) in [
            ("phase_cloak", 35, 30, 15, 0),
            ("subspace_teleporter", 20, 25, 0, 0),
            ("time_dilation_field", 18, 35, 0, 24),
            ("tractor_beam", 0, 10, 30, 0),
        ] {
            let systems = vec![ShipSystemId(mod_id.to_string())];
            validate_ship_design(
                "Omega-Todesstern",
                &doom_hull,
                &weapons,
                &systems,
                &research,
                &db,
            )
            .expect("Exotic Doom Star design must validate");
            let design = preview_ship_design(
                "Omega-Todesstern",
                &doom_hull,
                &weapons,
                &systems,
                &research,
                &db,
            )
            .expect("Exotic Doom Star preview");
            assert!(design.attack >= 85);
            assert!(design.evasion >= min_evasion);
            assert!(design.initiative >= min_init);
            assert!(design.hit_chance_bonus >= min_hit);
            assert!(design.shields >= min_shields);
        }
    }

    #[test]
    fn ship_veteran_xp_ranks_and_admiral_tactical_ability_work() {
        use super::{Ship, ShipId, ShipRank};
        let mut s = Ship::new_scout(ShipId(1));
        assert_eq!(s.rank(), ShipRank::Recruit);
        let base_hit = s.hit_chance_bonus;
        let base_init = s.initiative;

        s.award_combat_xp(60);
        assert_eq!(s.rank(), ShipRank::Veteran);
        assert_eq!(s.hit_chance_bonus, base_hit + 10);
        assert_eq!(s.initiative, base_init + 8);

        s.award_combat_xp(100);
        assert_eq!(s.rank(), ShipRank::Elite);
        assert_eq!(s.hit_chance_bonus, base_hit + 20);
        assert_eq!(s.initiative, base_init + 16);

        // M101: Neutrale Weltraum-Wächter
        let crystal = Ship::new_crystal_entity(ShipId(2));
        let leviathan = Ship::new_void_leviathan(ShipId(3));
        assert!(crystal.shields >= 30);
        assert!(leviathan.max_hp >= 160 && leviathan.attack >= 28);
    }

    #[test]
    fn build_outpost_extends_player_fuel_range() {
        let mut engine = GameEngine::new(42).expect("engine");
        let mut st = engine.state().clone();
        // Finde ein fernes System außerhalb der Start-Treibstoffreichweite
        let far_sys = st
            .galaxy
            .systems
            .iter()
            .find(|s| {
                !st.is_system_in_fuel_range(st.empire.id, s.id)
                    && !st.colonies.iter().any(|c| c.system_id == s.id)
            })
            .expect("far uncolonized system")
            .id;
        let fleet_id = st.fleets[0].id;
        st.fleets[0].status = crate::FleetStatus::Orbiting(far_sys);
        st.empire.credits = 200;
        let ron = ron::to_string(&st).expect("ser");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: ron,
            })
            .expect("load");

        assert!(!engine.is_system_in_player_fuel_range(far_sys));
        engine
            .execute(GameCommand::BuildOutpost {
                fleet_id,
                system_id: far_sys,
            })
            .expect("build outpost");
        assert!(engine.state().outposts.contains(&far_sys));
        assert!(engine.is_system_in_player_fuel_range(far_sys));
    }

    #[test]
    fn m116_weapon_mods_boarding_hangar_aura_and_titan_limit_work() {
        use super::{
            apply_weapon_mod_to_preview, can_board_target, carrier_hangar_strike_bonus,
            fleet_command_aura_bonus_pct, max_titans_for_empire, preview_ship_design, Fleet,
            FleetId, FleetStatus, Ship, ShipDesign, ShipDesignId, ShipId, WeaponMod,
        };
        use crate::{EmpireId, GameDatabase, HullId, ShipSystemId, SystemId, WeaponId};

        let db = GameDatabase::load_embedded().expect("embedded db");
        assert!(db.weapons.len() >= 16, "M116: erwartete mind. 16 Waffen");
        assert!(db.hull(&HullId("corvette_hull".to_string())).is_some());

        // 1. Modifikator-Mathematik für PointDefense & ContinuousBeam
        let mut research = crate::tech::ResearchState::default();
        for t in &db.techs {
            research.unlocked_techs.insert(t.id.clone());
        }
        let base = preview_ship_design(
            "Test-Fregatte",
            &HullId("frigate_hull".to_string()),
            &[WeaponId("kinetic_railgun".to_string())],
            &[],
            &research,
            &db,
        )
        .expect("preview");
        let mut pd = base.clone();
        apply_weapon_mod_to_preview(&mut pd, WeaponMod::PointDefense);
        assert!(pd.hit_chance_bonus > base.hit_chance_bonus);
        assert!(pd.evasion > base.evasion);
        assert!(pd.cost < base.cost);

        let mut cont = base.clone();
        apply_weapon_mod_to_preview(&mut cont, WeaponMod::ContinuousBeam);
        assert!(cont.attack > base.attack);
        assert!(cont.cost > base.cost);

        // 2. Kaper-Bedingung (Enter-Kapseln + Ziel <= 25 % HP)
        let mut boarder = ShipDesign {
            id: ShipDesignId(100),
            name: "Enter-Kreuzer".to_string(),
            hull_id: HullId("cruiser_hull".to_string()),
            weapons: vec![WeaponId("boarding_pods".to_string())],
            systems: vec![
                ShipSystemId("carrier_hangar".to_string()),
                ShipSystemId("fleet_command_core".to_string()),
            ],
            cost: 150,
            max_hp: 60,
            attack: 30,
            shields: 10,
            armor: 4,
            hit_chance_bonus: 10,
            evasion: 10,
            initiative: 10,
            fuel_range_bonus: 0.0,
            speed: 115.0,
            can_colonize: false,
            troop_capacity: 0,
            space_used: 40,
            power_used: 24,
            weapon_mod: WeaponMod::Standard,
        };
        assert!(can_board_target(&boarder, 20, 100));
        assert!(!can_board_target(&boarder, 50, 100));
        assert!(!can_board_target(&boarder, 0, 100));

        // 3. Hangar-Staffeln & Flotten-Kommandokern Aura
        assert_eq!(carrier_hangar_strike_bonus(&boarder), 6);
        let fleet = Fleet {
            id: FleetId(1),
            name: "Flaggschiff".to_string(),
            owner: EmpireId(0),
            ships: vec![Ship::from_design(ShipId(1), &boarder)],
            status: FleetStatus::Orbiting(SystemId(0)),
        };
        assert_eq!(fleet_command_aura_bonus_pct(&fleet, &[boarder.clone()]), 15);
        boarder.systems.clear();
        assert_eq!(carrier_hangar_strike_bonus(&boarder), 0);
        assert_eq!(fleet_command_aura_bonus_pct(&fleet, &[boarder]), 0);

        // 4. Titan-Limit (1 pro 3 Kolonien, mind. 1)
        assert_eq!(max_titans_for_empire(1), 1);
        assert_eq!(max_titans_for_empire(5), 1);
        assert_eq!(max_titans_for_empire(6), 2);
        assert_eq!(max_titans_for_empire(9), 3);
    }

    #[test]
    fn m119_scrap_ships_batch_and_split_merge_same_system_validation() {
        let mut engine = GameEngine::new(119).expect("engine");
        let player_id = engine.state().empire.id;
        let player_fleets: Vec<_> = engine
            .state()
            .fleets
            .iter()
            .filter(|f| f.owner == player_id)
            .map(|f| (f.id, f.ships[0].id))
            .collect();
        assert!(player_fleets.len() >= 2, "Startspiel hat mind. 2 Flotten im Heimatsystem");

        // 1. Merge im selben System klappt, anschließend Split wieder möglich
        let (f0, _s0) = player_fleets[0];
        let (f1, s1) = player_fleets[1];
        engine
            .execute(GameCommand::MergeFleets {
                source_fleet: f1,
                target_fleet: f0,
            })
            .expect("Merge im selben System");
        assert_eq!(engine.state().fleet(f0).expect("f0").ships.len(), 2);

        engine
            .execute(GameCommand::SplitFleet {
                fleet_id: f0,
                ship_id: s1,
            })
            .expect("Split nach Merge");
        assert_eq!(engine.state().fleet(f0).expect("f0").ships.len(), 1);

        // 2. Mehrfach-Verschrottung (ScrapShips) über zwei Flotten + serde-Roundtrip
        let to_scrap: Vec<_> = engine
            .state()
            .fleets
            .iter()
            .filter(|f| f.owner == player_id)
            .map(|f| (f.id, f.ships[0].id))
            .take(2)
            .collect();
        let credits_before = engine.state().empire.credits;
        let evs = engine
            .execute(GameCommand::ScrapShips { ships: to_scrap })
            .expect("Batch-Verschrottung");
        assert_eq!(evs.len(), 2);
        assert!(engine.state().empire.credits > credits_before);

        // Leere Liste wird abgelehnt
        assert!(engine
            .execute(GameCommand::ScrapShips { ships: Vec::new() })
            .is_err());

        // Serde-Konsistenz nach Flotten-Manipulation
        let json = engine.state().to_json().expect("json");
        engine
            .execute(GameCommand::LoadGame {
                serialized_state: json,
            })
            .expect("reload");
    }
}
