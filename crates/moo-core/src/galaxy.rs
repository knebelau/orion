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

impl Galaxy {
    /// Generiert deterministisch eine neue Galaxie aus `seed` und `system_count` (freier Raumflug).
    #[must_use]
    pub fn generate(seed: u64, system_count: usize) -> Self {
        Self::generate_with_hyperlanes(seed, system_count, false)
    }

    /// Generiert deterministisch eine neue Galaxie mit optionalem Hyperraum-Korridor-Netz (M60).
    #[must_use]
    pub fn generate_with_hyperlanes(seed: u64, system_count: usize, hyperlane_mode: bool) -> Self {
        Self::generate_with_options(seed, system_count, hyperlane_mode, GalaxyShape::Elliptical)
    }

    /// Generiert deterministisch eine neue Galaxie mit Hyperraum-Modus und wählbarer Topologie (M91).
    #[must_use]
    pub fn generate_with_options(
        seed: u64,
        system_count: usize,
        hyperlane_mode: bool,
        shape: GalaxyShape,
    ) -> Self {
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
            let (x, y) = if shape == GalaxyShape::Elliptical {
                find_valid_position(&mut rng, &systems, width, height, margin)
            } else {
                find_shaped_position(&mut rng, &systems, width, height, margin, shape, idx, count)
            };

            let name = if idx < name_indices.len() {
                STAR_NAMES[name_indices[idx]].to_string()
            } else {
                const SUFFIXES: &[&str] = &[
                    "Alpha", "Beta", "Gamma", "Delta", "Prime", "Epsilon", "Zeta", "Eta", "Theta",
                    "Iota", "Kappa", "Lambda", "Sigma", "Omega", "Major", "Minor", "Secundus",
                    "Tertius",
                ];
                let base = STAR_NAMES[name_indices[idx % name_indices.len()]];
                let tier_idx = (idx / name_indices.len()).saturating_sub(1);
                let suffix = SUFFIXES[tier_idx % SUFFIXES.len()];
                format!("{base} {suffix}")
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
                is_orion: false,
                in_nebula: false,
                hazard: None,
                wonder: None,
            });
        }

        // M21: Besonderes Orion-System nahe der Galaxiemitte (falls >= 6 Systeme).
        if systems.len() >= 6 {
            let cx = width * 0.5;
            let cy = height * 0.5;
            if let Some(orion_idx) = systems
                .iter()
                .enumerate()
                .filter(|(i, _)| *i >= 2)
                .min_by(|(_, a), (_, b)| {
                    let da = (a.x - cx).hypot(a.y - cy);
                    let db = (b.x - cx).hypot(b.y - cy);
                    da.total_cmp(&db)
                })
                .map(|(i, _)| i)
            {
                let orion = &mut systems[orion_idx];
                orion.is_orion = true;
                orion.name = "Orion".to_string();
                orion.star_type = StarType::White;
                let orion_planet_id = orion
                    .planets
                    .first()
                    .map_or(PlanetId(next_planet_id), |p| p.id);
                if orion.planets.is_empty() {
                    orion.planets.push(Planet {
                        id: orion_planet_id,
                        name: "Orion Prime".to_string(),
                        orbit_index: 1,
                        size: PlanetSize::Huge,
                        biome: Biome::Gaia,
                        minerals: MineralRichness::UltraRich,
                        special: Some(PlanetSpecial::AncientArtifacts),
                        deposit: Some(ResourceDeposit::CrystalVeins),
                        cracked: false,
                    });
                } else {
                    let p = &mut orion.planets[0];
                    p.name = "Orion Prime".to_string();
                    p.size = PlanetSize::Huge;
                    p.biome = Biome::Gaia;
                    p.minerals = MineralRichness::UltraRich;
                    p.special = Some(PlanetSpecial::AncientArtifacts);
                    p.deposit = Some(ResourceDeposit::CrystalVeins);
                }
            }
        }

        // M21/M46: Nebel generieren (skaliert mit Galaxiegröße) und betroffene Systeme markieren.
        let nebula_count = (count / 10).clamp(2, 10);
        let mut nebulae = Vec::with_capacity(nebula_count);
        for i in 0..nebula_count {
            let nx = rng.gen_range(margin..(width - margin).max(margin + 1.0));
            let ny = rng.gen_range(margin..(height - margin).max(margin + 1.0));
            let radius = rng.gen_range(105.0_f32..165.0_f32);
            nebulae.push(Nebula {
                x: nx,
                y: ny,
                radius,
                color_index: (i % 3) as u8,
            });
        }
        for (idx, sys) in systems.iter_mut().enumerate() {
            sys.in_nebula = nebulae
                .iter()
                .any(|n| (sys.x - n.x).hypot(sys.y - n.y) <= n.radius);
            // M92: Deterministische Zuweisung besonderer Sternentypen/Gefahren (~16 % der Nicht-Heimat-Systeme, ohne RNG-Drift)
            if idx > 0 && !sys.is_orion {
                let h = seed
                    .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    .wrapping_add(u64::from(sys.id.0).wrapping_mul(0xBF58_476D_1CE4_E5B9));
                let roll = (h >> 24) % 25;
                sys.hazard = match roll {
                    0 => Some(SystemHazard::Pulsar),
                    1 => Some(SystemHazard::BlackHole),
                    2 => Some(SystemHazard::NeutronStar),
                    3 => Some(SystemHazard::IonStorm),
                    _ => None,
                };
            }
        }

        // M21: 1–2 Wurmlöcher zwischen weit entfernten Nicht-Heimat-Systemen anlegen.
        let mut wormholes = Vec::new();
        if systems.len() >= 8 {
            let desired = if systems.len() >= 20 { 2 } else { 1 };
            let mut used_ids = Vec::new();
            for _ in 0..desired {
                let candidates: Vec<usize> = (1..systems.len())
                    .filter(|&i| !systems[i].is_orion && !used_ids.contains(&i))
                    .collect();
                if candidates.len() < 2 {
                    break;
                }
                let a = candidates[rng.gen_range(0..candidates.len())];
                let b = candidates
                    .iter()
                    .copied()
                    .filter(|&i| i != a)
                    .max_by(|&i1, &i2| {
                        let d1 = (systems[i1].x - systems[a].x).hypot(systems[i1].y - systems[a].y);
                        let d2 = (systems[i2].x - systems[a].x).hypot(systems[i2].y - systems[a].y);
                        d1.total_cmp(&d2)
                    });
                if let Some(b_idx) = b {
                    used_ids.push(a);
                    used_ids.push(b_idx);
                    wormholes.push(Wormhole {
                        from: systems[a].id,
                        to: systems[b_idx].id,
                    });
                }
            }
        }

        // M118: 1-2 einzigartige Galaktische Naturwunder deterministisch auf Nicht-Heimat-Systemen platzieren
        // (eigener geseedeter RNG, um bestehende Stern-Koordinaten nicht zu verändern).
        let mut wonder_rng = StdRng::seed_from_u64(seed ^ 0x574F_4E44_4552_u64);
        let wonder_target_count = if systems.len() >= 24 { 2 } else { 1 };
        let mut wonder_candidates: Vec<usize> = systems
            .iter()
            .enumerate()
            .filter(|(i, s)| *i >= 2 && !s.is_orion && !s.planets.is_empty())
            .map(|(i, _)| i)
            .collect();
        let mut pool: Vec<GalacticWonder> = GalacticWonder::ALL.to_vec();
        for _ in 0..wonder_target_count {
            if wonder_candidates.is_empty() || pool.is_empty() {
                break;
            }
            let c_idx = wonder_rng.gen_range(0..wonder_candidates.len());
            let sys_idx = wonder_candidates.swap_remove(c_idx);
            let w_idx = wonder_rng.gen_range(0..pool.len());
            let wonder = pool.swap_remove(w_idx);
            systems[sys_idx].wonder = Some(wonder);
        }

        let hyperlanes = if hyperlane_mode {
            generate_hyperlanes(&systems)
        } else {
            Vec::new()
        };

        Self {
            width,
            height,
            systems,
            nebulae,
            wormholes,
            hyperlane_mode,
            hyperlanes,
        }
    }

    /// Liefert alle direkt per Hyperraum-Korridor verbundenen Nachbarsysteme (M60).
    #[must_use]
    pub fn hyperlane_neighbors(&self, id: SystemId) -> Vec<SystemId> {
        let mut out = Vec::new();
        for &(a, b) in &self.hyperlanes {
            if a == id {
                out.push(b);
            } else if b == id {
                out.push(a);
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// Berechnet per Dijkstra den kürzesten Hyperraum-Pfad (inkl. Wurmlöcher) zwischen `from` und `to` (M60).
    /// Gibt `[from, hop1, ..., to]` zurück oder `None`, falls kein Pfad existiert.
    #[must_use]
    pub fn find_hyperlane_path(&self, from: SystemId, to: SystemId) -> Option<Vec<SystemId>> {
        if from == to {
            return Some(vec![from]);
        }
        if !self.hyperlane_mode {
            return Some(vec![from, to]);
        }
        let n = self.systems.len();
        let idx_of = |sid: SystemId| self.systems.iter().position(|s| s.id == sid);
        let start = idx_of(from)?;
        let goal = idx_of(to)?;

        let mut dist = vec![f32::INFINITY; n];
        let mut prev: Vec<Option<usize>> = vec![None; n];
        let mut visited = vec![false; n];
        dist[start] = 0.0;

        for _ in 0..n {
            let mut u_opt = None;
            let mut best = f32::INFINITY;
            for i in 0..n {
                if !visited[i] && dist[i] < best {
                    best = dist[i];
                    u_opt = Some(i);
                }
            }
            let Some(u) = u_opt else {
                break;
            };
            if u == goal {
                break;
            }
            visited[u] = true;
            let u_sys = &self.systems[u];

            for neighbor_id in self.hyperlane_neighbors(u_sys.id) {
                if let Some(v) = idx_of(neighbor_id) {
                    if !visited[v] {
                        let v_sys = &self.systems[v];
                        let edge = (v_sys.x - u_sys.x).hypot(v_sys.y - u_sys.y).max(1.0);
                        let alt = dist[u] + edge;
                        if alt < dist[v] {
                            dist[v] = alt;
                            prev[v] = Some(u);
                        }
                    }
                }
            }
            // Wurmlöcher als schnelle Abkürzungen berücksichtigen
            for wh in &self.wormholes {
                let partner = if wh.from == u_sys.id {
                    Some(wh.to)
                } else if wh.to == u_sys.id {
                    Some(wh.from)
                } else {
                    None
                };
                if let Some(pid) = partner {
                    if let Some(v) = idx_of(pid) {
                        if !visited[v] {
                            let alt = dist[u] + 10.0;
                            if alt < dist[v] {
                                dist[v] = alt;
                                prev[v] = Some(u);
                            }
                        }
                    }
                }
            }
        }

        if !dist[goal].is_finite() {
            return None;
        }
        let mut path = Vec::new();
        let mut cur = Some(goal);
        while let Some(ci) = cur {
            path.push(self.systems[ci].id);
            cur = prev[ci];
        }
        path.reverse();
        Some(path)
    }

    /// Prüft, ob zwei Systeme direkt über ein Wurmloch verbunden sind.
    #[must_use]
    pub fn are_wormhole_connected(&self, a: SystemId, b: SystemId) -> bool {
        self.wormholes
            .iter()
            .any(|w| (w.from == a && w.to == b) || (w.from == b && w.to == a))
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

    /// Sucht einen Planeten veränderbar anhand seiner `PlanetId`.
    pub fn planet_mut(&mut self, id: PlanetId) -> Option<&mut Planet> {
        self.systems
            .iter_mut()
            .flat_map(|s| s.planets.iter_mut())
            .find(|p| p.id == id)
    }
}

fn generate_hyperlanes(systems: &[StarSystem]) -> Vec<(SystemId, SystemId)> {
    let n = systems.len();
    if n < 2 {
        return Vec::new();
    }
    let mut in_tree = vec![false; n];
    in_tree[0] = true;
    let mut edges: Vec<(usize, usize)> = Vec::with_capacity(n + n / 3);
    let mut degree = vec![0_usize; n];
    let mut mst_total_dist = 0.0_f32;

    // 1. Prim's Minimum Spanning Tree für garantierte 100-%-Erreichbarkeit
    for _ in 1..n {
        let mut best: Option<(usize, usize, f32)> = None;
        for u in 0..n {
            if !in_tree[u] {
                continue;
            }
            for v in 0..n {
                if in_tree[v] {
                    continue;
                }
                let d = (systems[u].x - systems[v].x).hypot(systems[u].y - systems[v].y);
                let better = best.is_none_or(|(_, _, bd)| d < bd);
                if better {
                    best = Some((u, v, d));
                }
            }
        }
        if let Some((u, v, d)) = best {
            in_tree[v] = true;
            let (a, b) = if u < v { (u, v) } else { (v, u) };
            edges.push((a, b));
            degree[a] += 1;
            degree[b] += 1;
            mst_total_dist += d;
        }
    }

    // 2. Kontrollierte Querverbindungen (~28 % extra Kanten) für interessante Schleifen & Engpässe
    let avg_edge = (mst_total_dist / (n.saturating_sub(1) as f32).max(1.0)).max(MIN_STAR_DISTANCE);
    let max_extra_dist = avg_edge * 1.42;
    let max_extra = (n / 3).max(1);
    let mut candidates: Vec<(f32, usize, usize)> = Vec::new();
    for u in 0..n {
        for v in (u + 1)..n {
            if edges.contains(&(u, v)) {
                continue;
            }
            let d = (systems[u].x - systems[v].x).hypot(systems[u].y - systems[v].y);
            if d <= max_extra_dist {
                candidates.push((d, u, v));
            }
        }
    }
    candidates.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)).then_with(|| a.2.cmp(&b.2)));

    let mut added = 0;
    for (_, u, v) in candidates {
        if added >= max_extra {
            break;
        }
        if degree[u] < 4 && degree[v] < 4 {
            edges.push((u, v));
            degree[u] += 1;
            degree[v] += 1;
            added += 1;
        }
    }

    edges
        .into_iter()
        .map(|(u, v)| (systems[u].id, systems[v].id))
        .collect()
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

#[allow(clippy::too_many_arguments)]
fn find_shaped_position(
    rng: &mut StdRng,
    existing: &[StarSystem],
    width: f32,
    height: f32,
    margin: f32,
    shape: GalaxyShape,
    idx: usize,
    total: usize,
) -> (f32, f32) {
    let min_dist_sq = MIN_STAR_DISTANCE * MIN_STAR_DISTANCE;
    let cx = width * 0.5;
    let cy = height * 0.5;
    let rx = (width * 0.5 - margin).max(30.0);
    let ry = (height * 0.5 - margin).max(30.0);
    let max_x = (width - margin).max(margin + 1.0);
    let max_y = (height - margin).max(margin + 1.0);
    let tau = std::f32::consts::TAU;

    for _ in 0..400 {
        let (x, y) = match shape {
            GalaxyShape::Elliptical => (rng.gen_range(margin..max_x), rng.gen_range(margin..max_y)),
            GalaxyShape::Spiral2 | GalaxyShape::Spiral4 => {
                let arms = if shape == GalaxyShape::Spiral2 { 2 } else { 4 };
                let arm = (idx % arms) as f32;
                let t = rng.gen_range(0.12_f32..0.98_f32);
                let base_angle = (arm / arms as f32) * tau + t * 2.6;
                let jitter = rng.gen_range(-0.32_f32..0.32_f32);
                let angle = base_angle + jitter;
                let px = cx + angle.cos() * rx * t;
                let py = cy + angle.sin() * ry * t;
                (px.clamp(margin, max_x), py.clamp(margin, max_y))
            }
            GalaxyShape::Ring => {
                let angle = rng.gen_range(0.0_f32..tau);
                let rad = rng.gen_range(0.62_f32..0.96_f32);
                let px = cx + angle.cos() * rx * rad;
                let py = cy + angle.sin() * ry * rad;
                (px.clamp(margin, max_x), py.clamp(margin, max_y))
            }
            GalaxyShape::Cluster => {
                let clusters = if total >= 80 { 6 } else { 4 };
                let c_idx = idx % clusters;
                let c_angle = (c_idx as f32 / clusters as f32) * tau + 0.35;
                let ccx = cx + c_angle.cos() * rx * 0.62;
                let ccy = cy + c_angle.sin() * ry * 0.62;
                let a = rng.gen_range(0.0_f32..tau);
                let r = rng.gen_range(0.0_f32..0.34_f32);
                let px = ccx + a.cos() * rx * r;
                let py = ccy + a.sin() * ry * r;
                (px.clamp(margin, max_x), py.clamp(margin, max_y))
            }
        };
        if is_far_enough(existing, x, y, min_dist_sq) {
            return (x, y);
        }
    }

    find_valid_position(rng, existing, width, height, margin)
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

        let special = if is_home_system && orbit == 1 {
            None
        } else {
            roll_planet_special(rng, biome)
        };

        let deposit = if is_home_system && orbit == 1 {
            None
        } else {
            roll_resource_deposit(id, biome)
        };

        planets.push(Planet {
            id,
            orbit_index: (orbit + 1) as u8,
            name,
            size,
            biome,
            minerals,
            special,
            deposit,
            cracked: false,
        });
    }

    planets
}

fn roll_resource_deposit(planet_id: PlanetId, biome: Biome) -> Option<ResourceDeposit> {
    // Deterministischer Hash ohne Eingriff in den Sternen-RNG-Stream (~36 % Vorkommen, M64).
    let mut h = planet_id.0.wrapping_mul(0x9E37_79B9);
    h ^= h >> 16;
    h = h.wrapping_mul(0x85EB_CA6B);
    h ^= h >> 13;
    let roll = h % 100;
    if roll >= 36 {
        return None;
    }
    match roll {
        0..=8 => Some(ResourceDeposit::RichOreVeins),
        9..=17 => Some(ResourceDeposit::CrystalVeins),
        18..=26 => Some(ResourceDeposit::Helium3Pockets),
        _ => {
            if matches!(biome, Biome::Gaia | Biome::Terran | Biome::Swamp | Biome::Ocean) {
                Some(ResourceDeposit::ExoticSpores)
            } else {
                Some(ResourceDeposit::Helium3Pockets)
            }
        }
    }
}

fn roll_planet_special(rng: &mut StdRng, biome: Biome) -> Option<PlanetSpecial> {
    // ~22 % der Nicht-Heimatplaneten erhalten eine einzigartige Besonderheit (M57).
    let roll = rng.gen_range(0..100);
    if roll >= 22 {
        return None;
    }
    match roll {
        0..=4 => Some(PlanetSpecial::AncientArtifacts),
        5..=9 => Some(PlanetSpecial::PreciousCore),
        10..=13 => {
            if matches!(biome, Biome::Gaia | Biome::Terran | Biome::Ocean | Biome::Swamp) {
                Some(PlanetSpecial::LushBiosphere)
            } else {
                Some(PlanetSpecial::GravityAnomaly)
            }
        }
        14..=17 => Some(PlanetSpecial::GravityAnomaly),
        _ => Some(PlanetSpecial::OrbitalDebris),
    }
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
