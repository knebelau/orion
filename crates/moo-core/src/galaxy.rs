use rand::{rngs::StdRng, Rng, SeedableRng};
use serde::{Deserialize, Serialize};

/// Minimale erlaubte Anzahl an Sternensystemen pro Galaxie.
pub const MIN_SYSTEM_COUNT: usize = 1;
/// Maximale erlaubte Anzahl an Sternensystemen pro Galaxie (für M2-MVP).
pub const MAX_SYSTEM_COUNT: usize = 200;
/// Standard-Anzahl an Sternensystemen beim Spielstart.
pub const DEFAULT_SYSTEM_COUNT: usize = 24;
/// Garantierter Mindestabstand zwischen zwei Sternensystemen in Galaxie-Koordinaten.
pub const MIN_STAR_DISTANCE: f32 = 85.0;

const STAR_NAMES: &[&str] = &[
    "Sol",
    "Orion",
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

/// Ein einzelner Planet im Orbit eines Sternensystems.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Planet {
    pub id: PlanetId,
    pub orbit_index: u8,
    pub name: String,
    pub size: PlanetSize,
    pub biome: Biome,
    pub minerals: MineralRichness,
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
}

/// Generierte 2D-Galaxie.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Galaxy {
    pub width: f32,
    pub height: f32,
    pub systems: Vec<StarSystem>,
}

impl Galaxy {
    /// Generiert deterministisch eine neue Galaxie aus `seed` und `system_count`.
    #[must_use]
    pub fn generate(seed: u64, system_count: usize) -> Self {
        let mut rng = StdRng::seed_from_u64(seed);
        let count = system_count.clamp(MIN_SYSTEM_COUNT, MAX_SYSTEM_COUNT);

        // Dynamische Kartengröße: genug Fläche, damit MIN_STAR_DISTANCE zuverlässig eingehalten wird.
        let side = ((count as f32).sqrt() * 210.0).max(600.0);
        let width = side;
        let height = side * 0.75;
        let margin = 55.0_f32;

        // Deterministische Namensliste mischen (Fisher-Yates).
        let mut name_indices: Vec<usize> = (0..STAR_NAMES.len()).collect();
        for i in (1..name_indices.len()).rev() {
            let j = rng.gen_range(0..=i);
            name_indices.swap(i, j);
        }

        let mut systems: Vec<StarSystem> = Vec::with_capacity(count);
        let mut next_planet_id: u32 = 1;

        for idx in 0..count {
            let (x, y) = find_valid_position(&mut rng, &systems, width, height, margin);

            let name = if idx < name_indices.len() {
                STAR_NAMES[name_indices[idx]].to_string()
            } else {
                format!("Sector-{:03}", idx + 1)
            };

            let is_home_system = idx == 0;
            let star_type = if is_home_system {
                StarType::Yellow
            } else {
                roll_star_type(&mut rng)
            };

            let planets = generate_planets(
                &mut rng,
                &name,
                star_type,
                is_home_system,
                &mut next_planet_id,
            );

            systems.push(StarSystem {
                id: SystemId(idx as u32),
                name,
                x,
                y,
                star_type,
                planets,
            });
        }

        Self {
            width,
            height,
            systems,
        }
    }

    /// Sucht ein Sternensystem anhand seiner `SystemId`.
    #[must_use]
    pub fn system(&self, id: SystemId) -> Option<&StarSystem> {
        self.systems.iter().find(|s| s.id == id)
    }

    /// Sucht einen Planeten anhand seiner `PlanetId`.
    #[must_use]
    pub fn planet(&self, id: PlanetId) -> Option<&Planet> {
        self.systems
            .iter()
            .flat_map(|s| s.planets.iter())
            .find(|p| p.id == id)
    }
}

fn find_valid_position(
    rng: &mut StdRng,
    existing: &[StarSystem],
    width: f32,
    height: f32,
    margin: f32,
) -> (f32, f32) {
    let min_dist_sq = MIN_STAR_DISTANCE * MIN_STAR_DISTANCE;
    let max_x = (width - margin).max(margin + 1.0);
    let max_y = (height - margin).max(margin + 1.0);

    // Primär: Rejection Sampling für organische Verteilung.
    for _ in 0..500 {
        let x = rng.gen_range(margin..max_x);
        let y = rng.gen_range(margin..max_y);
        if is_far_enough(existing, x, y, min_dist_sq) {
            return (x, y);
        }
    }

    // Deterministischer Raster-Fallback, falls sehr dicht gepackt.
    let step = MIN_STAR_DISTANCE * 0.5;
    let mut y = margin;
    while y < max_y {
        let mut x = margin;
        while x < max_x {
            if is_far_enough(existing, x, y, min_dist_sq) {
                return (x, y);
            }
            x += step;
        }
        y += step;
    }

    // Absoluter Sicherheits-Fallback (sollte bei gewählter Kartengröße nie eintreten).
    (
        rng.gen_range(margin..max_x),
        rng.gen_range(margin..max_y),
    )
}

fn is_far_enough(existing: &[StarSystem], x: f32, y: f32, min_dist_sq: f32) -> bool {
    existing.iter().all(|s| {
        let dx = s.x - x;
        let dy = s.y - y;
        dx * dx + dy * dy >= min_dist_sq
    })
}

fn roll_star_type(rng: &mut StdRng) -> StarType {
    match rng.gen_range(0..100) {
        0..=14 => StarType::Blue,
        15..=34 => StarType::White,
        35..=59 => StarType::Yellow,
        60..=81 => StarType::Orange,
        _ => StarType::Red,
    }
}

fn generate_planets(
    rng: &mut StdRng,
    system_name: &str,
    star_type: StarType,
    is_home_system: bool,
    next_planet_id: &mut u32,
) -> Vec<Planet> {
    let planet_count: usize = if is_home_system {
        rng.gen_range(3..=5)
    } else {
        rng.gen_range(0..=5)
    };

    let mut planets = Vec::with_capacity(planet_count);

    for orbit in 0..planet_count {
        let id = PlanetId(*next_planet_id);
        *next_planet_id += 1;

        let orbit_label = ROMAN_ORBITS.get(orbit).copied().unwrap_or("VII");
        let name = format!("{system_name} {orbit_label}");

        // Im Heimatsystem garantieren wir auf Orbit 2 (Index 1) eine gute Heimatwelt.
        let (size, biome, minerals) = if is_home_system && orbit == 1 {
            (
                PlanetSize::Medium,
                Biome::Terran,
                MineralRichness::Abundant,
            )
        } else {
            (
                roll_planet_size(rng),
                roll_biome(rng, star_type),
                roll_minerals(rng, star_type),
            )
        };

        planets.push(Planet {
            id,
            orbit_index: (orbit + 1) as u8,
            name,
            size,
            biome,
            minerals,
        });
    }

    planets
}

fn roll_planet_size(rng: &mut StdRng) -> PlanetSize {
    match rng.gen_range(0..100) {
        0..=14 => PlanetSize::Tiny,
        15..=39 => PlanetSize::Small,
        40..=74 => PlanetSize::Medium,
        75..=91 => PlanetSize::Large,
        _ => PlanetSize::Huge,
    }
}

fn roll_biome(rng: &mut StdRng, star_type: StarType) -> Biome {
    let roll = rng.gen_range(0..100);
    match star_type {
        StarType::Blue => match roll {
            0..=34 => Biome::Radiated,
            35..=64 => Biome::Barren,
            65..=84 => Biome::Toxic,
            85..=94 => Biome::Desert,
            _ => Biome::Tundra,
        },
        StarType::White => match roll {
            0..=19 => Biome::Barren,
            20..=34 => Biome::Radiated,
            35..=49 => Biome::Desert,
            50..=64 => Biome::Arid,
            65..=79 => Biome::Tundra,
            80..=92 => Biome::Ocean,
            _ => Biome::Terran,
        },
        StarType::Yellow => match roll {
            0..=14 => Biome::Barren,
            15..=24 => Biome::Desert,
            25..=39 => Biome::Arid,
            40..=54 => Biome::Swamp,
            55..=69 => Biome::Ocean,
            70..=91 => Biome::Terran,
            _ => Biome::Gaia,
        },
        StarType::Orange => match roll {
            0..=19 => Biome::Barren,
            20..=34 => Biome::Tundra,
            35..=54 => Biome::Arid,
            55..=69 => Biome::Desert,
            70..=84 => Biome::Swamp,
            85..=94 => Biome::Ocean,
            _ => Biome::Terran,
        },
        StarType::Red => match roll {
            0..=29 => Biome::Barren,
            30..=49 => Biome::Tundra,
            50..=69 => Biome::Toxic,
            70..=84 => Biome::Swamp,
            85..=94 => Biome::Arid,
            _ => Biome::Ocean,
        },
    }
}

fn roll_minerals(rng: &mut StdRng, star_type: StarType) -> MineralRichness {
    let roll = rng.gen_range(0..100);
    // Blaue Sterne haben etwas höhere Chance auf reiche Mineralienvorkommen (MoO2-inspiriert).
    match star_type {
        StarType::Blue => match roll {
            0..=9 => MineralRichness::Poor,
            10..=39 => MineralRichness::Abundant,
            40..=79 => MineralRichness::Rich,
            _ => MineralRichness::UltraRich,
        },
        _ => match roll {
            0..=9 => MineralRichness::UltraPoor,
            10..=29 => MineralRichness::Poor,
            30..=69 => MineralRichness::Abundant,
            70..=91 => MineralRichness::Rich,
            _ => MineralRichness::UltraRich,
        },
    }
}
