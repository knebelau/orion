mod generator;

use rand::{rngs::StdRng, Rng, SeedableRng};
use serde::{Deserialize, Serialize};

/// Minimale erlaubte Anzahl an Sternensystemen pro Galaxie.
pub const MIN_SYSTEM_COUNT: usize = 1;
/// Maximale erlaubte Anzahl an Sternensystemen pro Galaxie (M77: bis 1.000).
pub const MAX_SYSTEM_COUNT: usize = 1000;
/// Standard-Anzahl an Sternensystemen beim Spielstart.
pub const DEFAULT_SYSTEM_COUNT: usize = 24;
/// Garantierter Mindestabstand zwischen zwei Sternensystemen in Galaxie-Koordinaten.
pub const MIN_STAR_DISTANCE: f32 = 85.0;

const STAR_NAMES: &[&str] = &[
    "Sol",
    "Vega",
    "Altair",
    "Sirius",
    "Rigel",
    "Antares",
    "Polaris",
    "Deneb",
    "Arcturus",
    "Capella",
    "Aldebaran",
    "Procyon",
    "Spica",
    "Regulus",
    "Betelgeuse",
    "Canopus",
    "Fomalhaut",
    "Centauri",
    "Draconis",
    "Lyra",
    "Cygnus",
    "Cassiopeia",
    "Andromeda",
    "Perseus",
    "Taurus",
    "Aquila",
    "Scorpii",
    "Carina",
    "Vela",
    "Hydra",
    "Cetus",
    "Pegasus",
    "Aries",
    "Gemini",
    "Libra",
    "Virgo",
    "Phoenix",
    "Volans",
    "Norma",
    "Indus",
    "Pavo",
    "Tucana",
    "Caelum",
    "Fornax",
    "Mensa",
    "Reticulum",
    "Pictor",
    "Dorado",
    "Mizar",
    "Alcor",
    "Thuban",
    "Mintaka",
    "Alnilam",
    "Alnitak",
    "Bellatrix",
    "Saiph",
    "Elnath",
    "Mirfak",
    "Algol",
];

const ROMAN_ORBITS: &[&str] = &["I", "II", "III", "IV", "V", "VI"];

/// Eindeutige ID eines Sternensystems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SystemId(pub u32);

/// Eindeutige ID eines Planeten.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PlanetId(pub u32);

/// Spektralklasse eines Sterns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StarType {
    Blue,
    White,
    Yellow,
    Orange,
    Red,
}

impl StarType {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Blue => "Blauer Riese",
            Self::White => "Weißer Stern",
            Self::Yellow => "Gelber Stern",
            Self::Orange => "Oranger Zwerg",
            Self::Red => "Roter Zwerg",
        }
    }
}

/// Größenklasse eines Planeten.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlanetSize {
    Tiny,
    Small,
    Medium,
    Large,
    Huge,
}

impl PlanetSize {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Tiny => "Winzig",
            Self::Small => "Klein",
            Self::Medium => "Mittel",
            Self::Large => "Groß",
            Self::Huge => "Riesig",
        }
    }
}

/// Klimazone / Biom eines Planeten.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Biome {
    Barren,
    Toxic,
    Radiated,
    Tundra,
    Desert,
    Arid,
    Swamp,
    Ocean,
    Terran,
    Gaia,
}

impl Biome {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Barren => "Ödland",
            Self::Toxic => "Toxisch",
            Self::Radiated => "Verstrahlt",
            Self::Tundra => "Tundra",
            Self::Desert => "Wüste",
            Self::Arid => "Trocken",
            Self::Swamp => "Sumpf",
            Self::Ocean => "Ozean",
            Self::Terran => "Terranisch",
            Self::Gaia => "Gaia",
        }
    }
}

/// Mineralienvorkommen eines Planeten.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MineralRichness {
    UltraPoor,
    Poor,
    Abundant,
    Rich,
    UltraRich,
}

impl MineralRichness {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::UltraPoor => "Extrem arm",
            Self::Poor => "Arm",
            Self::Abundant => "Normal",
            Self::Rich => "Reich",
            Self::UltraRich => "Extrem reich",
        }
    }
}

/// Einzigartige Besonderheit eines Planeten (M57: Planetary Specials).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlanetSpecial {
    /// Antike Artefakte: +2 Forschung/Runde.
    AncientArtifacts,
    /// Edelmetall-Kern: +3 Credits/Runde.
    PreciousCore,
    /// Üppige Biosphäre: +2 Nahrung/Runde.
    LushBiosphere,
    /// Schwerkraft-Anomalie: +2 Produktion/Runde.
    GravityAnomaly,
    /// Orbitales Trümmerfeld: +1 Produktion & +1 Forschung/Runde.
    OrbitalDebris,
}

impl PlanetSpecial {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::AncientArtifacts => "Antike Artefakte",
            Self::PreciousCore => "Edelmetall-Kern",
            Self::LushBiosphere => "Üppige Biosphäre",
            Self::GravityAnomaly => "Schwerkraft-Anomalie",
            Self::OrbitalDebris => "Orbitales Trümmerfeld",
        }
    }
}

/// Seltenes planetarisches Rohstoffvorkommen für spezialisierte Kolonien (M64).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ResourceDeposit {
    /// Reiche Erz-Flöze: +3 Erz/Runde.
    RichOreVeins,
    /// Kristalladern: +3 Kristalle/Runde.
    CrystalVeins,
    /// Helium-3-Taschen: +3 Helium-3/Runde.
    Helium3Pockets,
    /// Exotische Sporen: +3 Bio-Masse/Runde.
    ExoticSpores,
}

/// Ein einzelner Planet im Orbit eines Sternensystems.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Planet {
    pub id: PlanetId,
    pub orbit_index: u8,
    pub name: String,
    pub size: PlanetSize,
    pub biome: Biome,
    pub minerals: MineralRichness,
    #[serde(default)]
    pub special: Option<PlanetSpecial>,
    #[serde(default)]
    pub deposit: Option<ResourceDeposit>,
    /// Wurde dieser Planet durch einen Planeten-Cracker dauerhaft zerlegt (M108)?
    #[serde(default)]
    pub cracked: bool,
}

/// Ein interstellarer Nebel auf der Sternenkarte (deaktiviert Schilde im Kampf).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Nebula {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub color_index: u8,
}

/// Eine Wurmloch-Verbindung zwischen zwei Sternensystemen (Reisezeit immer 1 Runde).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wormhole {
    pub from: SystemId,
    pub to: SystemId,
}

/// Besondere Sternentypen & Gefahren-Systeme mit spürbaren Gefechts- und Wirtschaftsregeln (M92).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SystemHazard {
    /// Pulsar: deaktiviert Energieschilde im Raumkampf.
    Pulsar,
    /// Schwarzes Loch: +4 Forschung für Kolonien im System, erschwerte Gefechtsbedingungen.
    BlackHole,
    /// Neutronenstern: +2 Waffenreichweite im 2D-Taktikkampf.
    NeutronStar,
    /// Ionen-Sturm: verlangsamt Flotten (+1 Reise-Runde beim Ein-/Ausflug).
    IonStorm,
}

impl SystemHazard {
    /// i18n-Schlüssel-Suffix für Name/Beschreibung.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Pulsar => "pulsar",
            Self::BlackHole => "black_hole",
            Self::NeutronStar => "neutron_star",
            Self::IonStorm => "ion_storm",
        }
    }
}

/// Einzigartiges Galaktisches Naturwunder in einem Schlüssel-System (M118).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GalacticWonder {
    /// Ewiger Nebel (+4 Forschung, +2 Credits pro Kolonie im System).
    EternalNebula,
    /// Zerschmetterte Titanen-Welt (+5 Produktion, +2 Credits pro Kolonie im System).
    ShatteredTitanWorld,
    /// Kristall-Stern (+5 Credits, +2 Forschung pro Kolonie im System).
    CrystalStar,
    /// Singulärer Nexus (+6 Energie, +3 Forschung pro Kolonie im System).
    SingularNexus,
    /// Himmelsgarten (+4 Nahrung, +15 % Moral pro Kolonie im System).
    CelestialGarden,
    /// Quantenriss (+4 Forschung, +3 Produktion pro Kolonie im System).
    QuantumRift,
}

impl GalacticWonder {
    /// Alle 6 Galaktischen Naturwunder.
    pub const ALL: [Self; 6] = [
        Self::EternalNebula,
        Self::ShatteredTitanWorld,
        Self::CrystalStar,
        Self::SingularNexus,
        Self::CelestialGarden,
        Self::QuantumRift,
    ];

    /// i18n-Schlüssel-Suffix.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::EternalNebula => "eternal_nebula",
            Self::ShatteredTitanWorld => "shattered_titan_world",
            Self::CrystalStar => "crystal_star",
            Self::SingularNexus => "singular_nexus",
            Self::CelestialGarden => "celestial_garden",
            Self::QuantumRift => "quantum_rift",
        }
    }

    /// System-Ertragsboni `(food, prod, research, credits, energy, morale_pct)` für jede Kolonie im System.
    #[must_use]
    pub const fn colony_bonuses(self) -> (i32, i32, i32, i32, i32, i32) {
        match self {
            Self::EternalNebula => (0, 0, 4, 2, 0, 0),
            Self::ShatteredTitanWorld => (0, 5, 0, 2, 0, 0),
            Self::CrystalStar => (0, 0, 2, 5, 0, 0),
            Self::SingularNexus => (0, 0, 3, 0, 6, 0),
            Self::CelestialGarden => (4, 0, 0, 0, 0, 15),
            Self::QuantumRift => (0, 3, 4, 0, 0, 0),
        }
    }
}

/// Ein Sternensystem mit 2D-Koordinaten und umkreisenden Planeten.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StarSystem {
    pub id: SystemId,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub star_type: StarType,
    pub planets: Vec<Planet>,
    /// Kennzeichnet das legendäre Orion-Endgame-System.
    #[serde(default)]
    pub is_orion: bool,
    /// Liegt das System innerhalb eines Nebels (Schilde im Kampf deaktiviert)?
    #[serde(default)]
    pub in_nebula: bool,
    /// Optionaler besonderer Sternentyp / Gefahren-Effekt (M92).
    #[serde(default)]
    pub hazard: Option<SystemHazard>,
    /// Optionales einzigartiges Galaktisches Naturwunder (M118).
    #[serde(default)]
    pub wonder: Option<GalacticWonder>,
}

/// Wählbare Galaxie-Topologie beim Spielstart (M91).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum GalaxyShape {
    #[default]
    Elliptical,
    Spiral2,
    Spiral4,
    Ring,
    Cluster,
}

impl GalaxyShape {
    /// Alle 5 Galaxie-Formen.
    #[must_use]
    pub const fn all() -> [Self; 5] {
        [
            Self::Elliptical,
            Self::Spiral2,
            Self::Spiral4,
            Self::Ring,
            Self::Cluster,
        ]
    }

    /// i18n-Schlüssel-Suffix für die Galaxie-Form.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Elliptical => "elliptical",
            Self::Spiral2 => "spiral2",
            Self::Spiral4 => "spiral4",
            Self::Ring => "ring",
            Self::Cluster => "cluster",
        }
    }
}

/// Generierte 2D-Galaxie.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Galaxy {
    pub width: f32,
    pub height: f32,
    pub systems: Vec<StarSystem>,
    #[serde(default)]
    pub nebulae: Vec<Nebula>,
    #[serde(default)]
    pub wormholes: Vec<Wormhole>,
    /// Ob dieser Galaxie-Modus Hyperraum-Korridore erzwingt (M60).
    #[serde(default)]
    pub hyperlane_mode: bool,
    /// Deterministische Hyperraum-Verbindungen zwischen Sternensystemen (M60).
    #[serde(default)]
    pub hyperlanes: Vec<(SystemId, SystemId)>,
}

