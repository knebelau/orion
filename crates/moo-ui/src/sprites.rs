use std::collections::BTreeMap;

use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use moo_core::{Biome, BuildingId, EventId, HullId};

// Planeten-Sprites (64x64 Pixelart PNGs, per include_bytes! WASM-sicher eingebettet, M56)
const PLANET_GAIA: &[u8] = include_bytes!("../../../assets/sprites/planets/gaia.png");
const PLANET_TERRAN: &[u8] = include_bytes!("../../../assets/sprites/planets/terran.png");
const PLANET_OCEAN: &[u8] = include_bytes!("../../../assets/sprites/planets/ocean.png");
const PLANET_SWAMP: &[u8] = include_bytes!("../../../assets/sprites/planets/swamp.png");
const PLANET_ARID: &[u8] = include_bytes!("../../../assets/sprites/planets/arid.png");
const PLANET_DESERT: &[u8] = include_bytes!("../../../assets/sprites/planets/desert.png");
const PLANET_TUNDRA: &[u8] = include_bytes!("../../../assets/sprites/planets/tundra.png");
const PLANET_BARREN: &[u8] = include_bytes!("../../../assets/sprites/planets/barren.png");
const PLANET_TOXIC: &[u8] = include_bytes!("../../../assets/sprites/planets/toxic.png");
const PLANET_RADIATED: &[u8] = include_bytes!("../../../assets/sprites/planets/radiated.png");

// Planeten-Panoramen (320x120 Pixelart PNGs, M33)
const BIOME_PANO_GAIA: &[u8] = include_bytes!("../../../assets/sprites/biomes/gaia.png");
const BIOME_PANO_TERRAN: &[u8] = include_bytes!("../../../assets/sprites/biomes/terran.png");
const BIOME_PANO_OCEAN: &[u8] = include_bytes!("../../../assets/sprites/biomes/ocean.png");
const BIOME_PANO_SWAMP: &[u8] = include_bytes!("../../../assets/sprites/biomes/swamp.png");
const BIOME_PANO_ARID: &[u8] = include_bytes!("../../../assets/sprites/biomes/arid.png");
const BIOME_PANO_DESERT: &[u8] = include_bytes!("../../../assets/sprites/biomes/desert.png");
const BIOME_PANO_TUNDRA: &[u8] = include_bytes!("../../../assets/sprites/biomes/tundra.png");
const BIOME_PANO_BARREN: &[u8] = include_bytes!("../../../assets/sprites/biomes/barren.png");
const BIOME_PANO_TOXIC: &[u8] = include_bytes!("../../../assets/sprites/biomes/toxic.png");
const BIOME_PANO_RADIATED: &[u8] = include_bytes!("../../../assets/sprites/biomes/radiated.png");

// Schiffs-Sprites (128x128 Pixelart PNGs, inkl. Großkampfschiffe & Wissenschaftsschiff M89)
const SHIP_SCOUT: &[u8] = include_bytes!("../../../assets/sprites/ships/scout.png");
const SHIP_COLONY: &[u8] = include_bytes!("../../../assets/sprites/ships/colony.png");
const SHIP_FRIGATE: &[u8] = include_bytes!("../../../assets/sprites/ships/frigate.png");
const SHIP_CRUISER: &[u8] = include_bytes!("../../../assets/sprites/ships/cruiser.png");
const SHIP_PIRATE: &[u8] = include_bytes!("../../../assets/sprites/ships/pirate.png");
const SHIP_DESTROYER: &[u8] = include_bytes!("../../../assets/sprites/ships/destroyer.png");
const SHIP_BATTLESHIP: &[u8] = include_bytes!("../../../assets/sprites/ships/battleship.png");
const SHIP_TITAN: &[u8] = include_bytes!("../../../assets/sprites/ships/titan.png");
const SHIP_DOOM_STAR: &[u8] = include_bytes!("../../../assets/sprites/ships/doom_star.png");
const SHIP_TRANSPORT: &[u8] = include_bytes!("../../../assets/sprites/ships/transport.png");
const SHIP_SCIENCE_VESSEL: &[u8] =
    include_bytes!("../../../assets/sprites/ships/science_vessel.png");
const SHIP_CORVETTE: &[u8] = include_bytes!("../../../assets/sprites/ships/corvette.png");

// 1:1 Koloniegebäude-Sprites (64x64 isometrische Pixelart PNGs mit transparentem Hintergrund, M51)
const BUILDING_SPRITES_EMBEDDED: &[(&str, &[u8])] = &[
    (
        "hydroponic_farm",
        include_bytes!("../../../assets/sprites/buildings/hydroponic_farm.png"),
    ),
    (
        "automated_factory",
        include_bytes!("../../../assets/sprites/buildings/automated_factory.png"),
    ),
    (
        "research_lab",
        include_bytes!("../../../assets/sprites/buildings/research_lab.png"),
    ),
    (
        "trade_hub",
        include_bytes!("../../../assets/sprites/buildings/trade_hub.png"),
    ),
    (
        "orbital_shipyard",
        include_bytes!("../../../assets/sprites/buildings/orbital_shipyard.png"),
    ),
    (
        "soil_enrichment",
        include_bytes!("../../../assets/sprites/buildings/soil_enrichment.png"),
    ),
    (
        "fusion_plant",
        include_bytes!("../../../assets/sprites/buildings/fusion_plant.png"),
    ),
    (
        "quantum_institute",
        include_bytes!("../../../assets/sprites/buildings/quantum_institute.png"),
    ),
    (
        "missile_base",
        include_bytes!("../../../assets/sprites/buildings/missile_base.png"),
    ),
    (
        "star_base",
        include_bytes!("../../../assets/sprites/buildings/star_base.png"),
    ),
    (
        "robo_miner_plant",
        include_bytes!("../../../assets/sprites/buildings/robo_miner_plant.png"),
    ),
    (
        "cloning_center",
        include_bytes!("../../../assets/sprites/buildings/cloning_center.png"),
    ),
    (
        "galactic_currency_exchange",
        include_bytes!("../../../assets/sprites/buildings/galactic_currency_exchange.png"),
    ),
    (
        "planetary_shield_gen",
        include_bytes!("../../../assets/sprites/buildings/planetary_shield_gen.png"),
    ),
    (
        "star_fortress",
        include_bytes!("../../../assets/sprites/buildings/star_fortress.png"),
    ),
    (
        "artemis_system_net",
        include_bytes!("../../../assets/sprites/buildings/artemis_system_net.png"),
    ),
    // M114: 43 neue Gebäude- & Wunder-Sprites (64x64 Pixelart PNGs)
    (
        "hydroponic_tower",
        include_bytes!("../../../assets/sprites/buildings/hydroponic_tower.png"),
    ),
    (
        "algae_bioreactor",
        include_bytes!("../../../assets/sprites/buildings/algae_bioreactor.png"),
    ),
    (
        "weather_control_net",
        include_bytes!("../../../assets/sprites/buildings/weather_control_net.png"),
    ),
    (
        "cloning_clinic",
        include_bytes!("../../../assets/sprites/buildings/cloning_clinic.png"),
    ),
    (
        "gene_gardens",
        include_bytes!("../../../assets/sprites/buildings/gene_gardens.png"),
    ),
    (
        "biosphere_dome",
        include_bytes!("../../../assets/sprites/buildings/biosphere_dome.png"),
    ),
    (
        "aquaculture_complex",
        include_bytes!("../../../assets/sprites/buildings/aquaculture_complex.png"),
    ),
    (
        "solar_array",
        include_bytes!("../../../assets/sprites/buildings/solar_array.png"),
    ),
    (
        "geothermal_plant",
        include_bytes!("../../../assets/sprites/buildings/geothermal_plant.png"),
    ),
    (
        "fusion_reactor",
        include_bytes!("../../../assets/sprites/buildings/fusion_reactor.png"),
    ),
    (
        "antimatter_plant",
        include_bytes!("../../../assets/sprites/buildings/antimatter_plant.png"),
    ),
    (
        "singularity_power_core",
        include_bytes!("../../../assets/sprites/buildings/singularity_power_core.png"),
    ),
    (
        "automated_foundry",
        include_bytes!("../../../assets/sprites/buildings/automated_foundry.png"),
    ),
    (
        "nano_assembly_hall",
        include_bytes!("../../../assets/sprites/buildings/nano_assembly_hall.png"),
    ),
    (
        "robotic_manufacturing",
        include_bytes!("../../../assets/sprites/buildings/robotic_manufacturing.png"),
    ),
    (
        "gravity_forge",
        include_bytes!("../../../assets/sprites/buildings/gravity_forge.png"),
    ),
    (
        "orbital_space_elevator",
        include_bytes!("../../../assets/sprites/buildings/orbital_space_elevator.png"),
    ),
    (
        "eco_filter",
        include_bytes!("../../../assets/sprites/buildings/eco_filter.png"),
    ),
    (
        "nuclear_waste_disposal",
        include_bytes!("../../../assets/sprites/buildings/nuclear_waste_disposal.png"),
    ),
    (
        "atmosphere_purifier",
        include_bytes!("../../../assets/sprites/buildings/atmosphere_purifier.png"),
    ),
    (
        "recycling_complex",
        include_bytes!("../../../assets/sprites/buildings/recycling_complex.png"),
    ),
    (
        "deep_space_observatory",
        include_bytes!("../../../assets/sprites/buildings/deep_space_observatory.png"),
    ),
    (
        "quantum_datacenter",
        include_bytes!("../../../assets/sprites/buildings/quantum_datacenter.png"),
    ),
    (
        "holo_university",
        include_bytes!("../../../assets/sprites/buildings/holo_university.png"),
    ),
    (
        "xeno_archive",
        include_bytes!("../../../assets/sprites/buildings/xeno_archive.png"),
    ),
    (
        "positronic_think_tank",
        include_bytes!("../../../assets/sprites/buildings/positronic_think_tank.png"),
    ),
    (
        "pleasure_dome",
        include_bytes!("../../../assets/sprites/buildings/pleasure_dome.png"),
    ),
    (
        "media_center",
        include_bytes!("../../../assets/sprites/buildings/media_center.png"),
    ),
    (
        "admin_citadel",
        include_bytes!("../../../assets/sprites/buildings/admin_citadel.png"),
    ),
    (
        "free_trade_port",
        include_bytes!("../../../assets/sprites/buildings/free_trade_port.png"),
    ),
    (
        "deep_space_sensor_array",
        include_bytes!("../../../assets/sprites/buildings/deep_space_sensor_array.png"),
    ),
    (
        "subspace_jammer",
        include_bytes!("../../../assets/sprites/buildings/subspace_jammer.png"),
    ),
    (
        "planetary_flak_battery",
        include_bytes!("../../../assets/sprites/buildings/planetary_flak_battery.png"),
    ),
    (
        "bunker_network",
        include_bytes!("../../../assets/sprites/buildings/bunker_network.png"),
    ),
    (
        "grand_shipyard",
        include_bytes!("../../../assets/sprites/buildings/grand_shipyard.png"),
    ),
    (
        "galactic_central_bank",
        include_bytes!("../../../assets/sprites/buildings/galactic_central_bank.png"),
    ),
    (
        "grand_academy",
        include_bytes!("../../../assets/sprites/buildings/grand_academy.png"),
    ),
    (
        "quantum_archive",
        include_bytes!("../../../assets/sprites/buildings/quantum_archive.png"),
    ),
    (
        "shield_citadel",
        include_bytes!("../../../assets/sprites/buildings/shield_citadel.png"),
    ),
    (
        "eternal_shipyard",
        include_bytes!("../../../assets/sprites/buildings/eternal_shipyard.png"),
    ),
    (
        "world_garden",
        include_bytes!("../../../assets/sprites/buildings/world_garden.png"),
    ),
    (
        "singular_reactor",
        include_bytes!("../../../assets/sprites/buildings/singular_reactor.png"),
    ),
    (
        "galactic_monolith",
        include_bytes!("../../../assets/sprites/buildings/galactic_monolith.png"),
    ),
];

// Megastruktur-Sprites (32x32 Badge + 128x128 Baustufen-Pixelart für alle 6 Megastrukturen, M110)
const MEGA_DYSON_SPHERE: &[u8] =
    include_bytes!("../../../assets/sprites/megastructures/dyson_sphere.png");
const MEGASTRUCTURE_STAGED_SPRITES: &[(&str, u8, &[u8])] = &[
    ("dyson_sphere", 1, include_bytes!("../../../assets/sprites/megastructures/dyson_sphere_stage_1.png")),
    ("dyson_sphere", 2, include_bytes!("../../../assets/sprites/megastructures/dyson_sphere_stage_2.png")),
    ("dyson_sphere", 3, include_bytes!("../../../assets/sprites/megastructures/dyson_sphere_stage_3.png")),
    ("dyson_sphere", 4, include_bytes!("../../../assets/sprites/megastructures/dyson_sphere_stage_4.png")),
    ("ringworld_sector", 1, include_bytes!("../../../assets/sprites/megastructures/ringworld_sector_stage_1.png")),
    ("ringworld_sector", 2, include_bytes!("../../../assets/sprites/megastructures/ringworld_sector_stage_2.png")),
    ("ringworld_sector", 3, include_bytes!("../../../assets/sprites/megastructures/ringworld_sector_stage_3.png")),
    ("science_nexus", 1, include_bytes!("../../../assets/sprites/megastructures/science_nexus_stage_1.png")),
    ("science_nexus", 2, include_bytes!("../../../assets/sprites/megastructures/science_nexus_stage_2.png")),
    ("science_nexus", 3, include_bytes!("../../../assets/sprites/megastructures/science_nexus_stage_3.png")),
    ("jump_gate_network", 1, include_bytes!("../../../assets/sprites/megastructures/jump_gate_network_stage_1.png")),
    ("jump_gate_network", 2, include_bytes!("../../../assets/sprites/megastructures/jump_gate_network_stage_2.png")),
    ("orbital_habitat", 1, include_bytes!("../../../assets/sprites/megastructures/orbital_habitat_stage_1.png")),
    ("orbital_habitat", 2, include_bytes!("../../../assets/sprites/megastructures/orbital_habitat_stage_2.png")),
    ("matter_decompressor", 1, include_bytes!("../../../assets/sprites/megastructures/matter_decompressor_stage_1.png")),
    ("matter_decompressor", 2, include_bytes!("../../../assets/sprites/megastructures/matter_decompressor_stage_2.png")),
    ("matter_decompressor", 3, include_bytes!("../../../assets/sprites/megastructures/matter_decompressor_stage_3.png")),
];

// Event-Banner-Sprites (48x32 Pixelart PNGs)
const EVENT_ANOMALY: &[u8] = include_bytes!("../../../assets/sprites/events/anomaly.png");
const EVENT_RUINS: &[u8] = include_bytes!("../../../assets/sprites/events/ruins.png");
const EVENT_DISCOVERY: &[u8] = include_bytes!("../../../assets/sprites/events/discovery.png");
const EVENT_TRADE: &[u8] = include_bytes!("../../../assets/sprites/events/trade.png");

// Startscreen-Pixelart (M52: 640x360 Spiralgalaxie & 128x128 Hero-Planet)
const MENU_GALAXY_BG: &[u8] = include_bytes!("../../../assets/sprites/menu/galaxy_bg.png");
const MENU_HERO_PLANET: &[u8] = include_bytes!("../../../assets/sprites/menu/hero_planet.png");

// Wappen-Icons (64x64 Pixelart PNGs, 1:1 zu EmblemIcon, M94/modernisiert)
const EMBLEM_ICONS_EMBEDDED: &[(&str, &[u8])] = &[
    ("star", include_bytes!("../../../assets/sprites/emblems/star.png")),
    ("shield", include_bytes!("../../../assets/sprites/emblems/shield.png")),
    ("nova", include_bytes!("../../../assets/sprites/emblems/nova.png")),
    ("crown", include_bytes!("../../../assets/sprites/emblems/crown.png")),
    ("wings", include_bytes!("../../../assets/sprites/emblems/wings.png")),
    ("gear", include_bytes!("../../../assets/sprites/emblems/gear.png")),
];

// Galaxie-Form-Icons (48x48 Pixelart PNGs, 1:1 zu GalaxyShape)
const GALAXY_SHAPES_EMBEDDED: &[(&str, &[u8])] = &[
    (
        "elliptical",
        include_bytes!("../../../assets/sprites/shapes/elliptical.png"),
    ),
    (
        "spiral2",
        include_bytes!("../../../assets/sprites/shapes/spiral2.png"),
    ),
    (
        "spiral4",
        include_bytes!("../../../assets/sprites/shapes/spiral4.png"),
    ),
    (
        "ring",
        include_bytes!("../../../assets/sprites/shapes/ring.png"),
    ),
    (
        "cluster",
        include_bytes!("../../../assets/sprites/shapes/cluster.png"),
    ),
];

// Sonnen-Sprites (128x128 Pixelart PNGs, 1:1 zu StarType, M95)
const SUN_SPRITES_EMBEDDED: &[(&str, &[u8])] = &[
    ("blue", include_bytes!("../../../assets/sprites/suns/blue.png")),
    ("white", include_bytes!("../../../assets/sprites/suns/white.png")),
    ("yellow", include_bytes!("../../../assets/sprites/suns/yellow.png")),
    ("orange", include_bytes!("../../../assets/sprites/suns/orange.png")),
    ("red", include_bytes!("../../../assets/sprites/suns/red.png")),
];

// Fraktions-Porträts (96x96 Pixelart PNGs, 1:1 zu assets/data/races.ron, M48)
const RACE_PORTRAITS_EMBEDDED: &[(&str, &[u8])] = &[
    ("terrans", include_bytes!("../../../assets/sprites/races/terrans.png")),
    ("aetherians", include_bytes!("../../../assets/sprites/races/aetherians.png")),
    ("torvaks", include_bytes!("../../../assets/sprites/races/torvaks.png")),
    ("virex", include_bytes!("../../../assets/sprites/races/virex.png")),
    ("xylar", include_bytes!("../../../assets/sprites/races/xylar.png")),
    ("umbrans", include_bytes!("../../../assets/sprites/races/umbrans.png")),
    ("nyxari", include_bytes!("../../../assets/sprites/races/nyxari.png")),
    ("altair", include_bytes!("../../../assets/sprites/races/altair.png")),
];

/// Hält alle dekodierten Pixelart-Texturen mit `TextureOptions::NEAREST` (scharfe Pixel-Skalierung).
pub struct SpriteAtlas {
    planet_gaia: Option<TextureHandle>,
    planet_terran: Option<TextureHandle>,
    planet_ocean: Option<TextureHandle>,
    planet_swamp: Option<TextureHandle>,
    planet_arid: Option<TextureHandle>,
    planet_desert: Option<TextureHandle>,
    planet_tundra: Option<TextureHandle>,
    planet_barren: Option<TextureHandle>,
    planet_toxic: Option<TextureHandle>,
    planet_radiated: Option<TextureHandle>,
    pano_gaia: Option<TextureHandle>,
    pano_terran: Option<TextureHandle>,
    pano_ocean: Option<TextureHandle>,
    pano_swamp: Option<TextureHandle>,
    pano_arid: Option<TextureHandle>,
    pano_desert: Option<TextureHandle>,
    pano_tundra: Option<TextureHandle>,
    pano_barren: Option<TextureHandle>,
    pano_toxic: Option<TextureHandle>,
    pano_radiated: Option<TextureHandle>,
    ship_scout: Option<TextureHandle>,
    ship_colony: Option<TextureHandle>,
    ship_frigate: Option<TextureHandle>,
    ship_cruiser: Option<TextureHandle>,
    ship_pirate: Option<TextureHandle>,
    ship_destroyer: Option<TextureHandle>,
    ship_battleship: Option<TextureHandle>,
    ship_titan: Option<TextureHandle>,
    ship_doom_star: Option<TextureHandle>,
    ship_transport: Option<TextureHandle>,
    ship_science_vessel: Option<TextureHandle>,
    ship_corvette: Option<TextureHandle>,
    buildings: BTreeMap<String, TextureHandle>,
    race_portraits: BTreeMap<String, TextureHandle>,
    emblems: BTreeMap<String, TextureHandle>,
    galaxy_shapes: BTreeMap<String, TextureHandle>,
    suns: BTreeMap<String, TextureHandle>,
    nebulae: Vec<TextureHandle>,
    star_glow: TextureHandle,
    mega_dyson_sphere: Option<TextureHandle>,
    megastructures_staged: BTreeMap<(String, u8), TextureHandle>,
    event_anomaly: Option<TextureHandle>,
    event_ruins: Option<TextureHandle>,
    event_discovery: Option<TextureHandle>,
    event_trade: Option<TextureHandle>,
    menu_galaxy_bg: Option<TextureHandle>,
    menu_hero_planet: Option<TextureHandle>,
}

impl SpriteAtlas {
    /// Lädt alle eingebetteten PNG-Sprites einmalig mit `TextureOptions::NEAREST` in den `egui::Context`.
    #[must_use]
    pub fn load(ctx: &Context) -> Self {
        let mut buildings = BTreeMap::new();
        for &(id, bytes) in BUILDING_SPRITES_EMBEDDED {
            if let Some(tex) = load_png_texture(ctx, &format!("bld_{id}"), bytes) {
                buildings.insert(id.to_string(), tex);
            }
        }
        let mut race_portraits = BTreeMap::new();
        for &(id, bytes) in RACE_PORTRAITS_EMBEDDED {
            if let Some(tex) = load_png_texture(ctx, &format!("race_{id}"), bytes) {
                race_portraits.insert(id.to_string(), tex);
            }
        }
        let mut emblems = BTreeMap::new();
        for &(id, bytes) in EMBLEM_ICONS_EMBEDDED {
            if let Some(tex) = load_png_texture(ctx, &format!("emblem_{id}"), bytes) {
                emblems.insert(id.to_string(), tex);
            }
        }
        let mut galaxy_shapes = BTreeMap::new();
        for &(id, bytes) in GALAXY_SHAPES_EMBEDDED {
            if let Some(tex) = load_png_texture(ctx, &format!("shape_{id}"), bytes) {
                galaxy_shapes.insert(id.to_string(), tex);
            }
        }
        let mut suns = BTreeMap::new();
        for &(id, bytes) in SUN_SPRITES_EMBEDDED {
            if let Some(tex) = load_png_texture(ctx, &format!("sun_{id}"), bytes) {
                suns.insert(id.to_string(), tex);
            }
        }

        let mut megastructures_staged = BTreeMap::new();
        for &(id, stage, bytes) in MEGASTRUCTURE_STAGED_SPRITES {
            if let Some(tex) = load_png_texture(ctx, &format!("mega_{id}_s{stage}"), bytes) {
                megastructures_staged.insert((id.to_string(), stage), tex);
            }
        }

        let nebulae = crate::nebula::load_nebula_textures(ctx);
        let star_glow = crate::nebula::load_star_glow_texture(ctx);

        Self {
            planet_gaia: load_png_texture(ctx, "planet_gaia", PLANET_GAIA),
            planet_terran: load_png_texture(ctx, "planet_terran", PLANET_TERRAN),
            planet_ocean: load_png_texture(ctx, "planet_ocean", PLANET_OCEAN),
            planet_swamp: load_png_texture(ctx, "planet_swamp", PLANET_SWAMP),
            planet_arid: load_png_texture(ctx, "planet_arid", PLANET_ARID),
            planet_desert: load_png_texture(ctx, "planet_desert", PLANET_DESERT),
            planet_tundra: load_png_texture(ctx, "planet_tundra", PLANET_TUNDRA),
            planet_barren: load_png_texture(ctx, "planet_barren", PLANET_BARREN),
            planet_toxic: load_png_texture(ctx, "planet_toxic", PLANET_TOXIC),
            planet_radiated: load_png_texture(ctx, "planet_radiated", PLANET_RADIATED),
            pano_gaia: load_png_texture(ctx, "pano_gaia", BIOME_PANO_GAIA),
            pano_terran: load_png_texture(ctx, "pano_terran", BIOME_PANO_TERRAN),
            pano_ocean: load_png_texture(ctx, "pano_ocean", BIOME_PANO_OCEAN),
            pano_swamp: load_png_texture(ctx, "pano_swamp", BIOME_PANO_SWAMP),
            pano_arid: load_png_texture(ctx, "pano_arid", BIOME_PANO_ARID),
            pano_desert: load_png_texture(ctx, "pano_desert", BIOME_PANO_DESERT),
            pano_tundra: load_png_texture(ctx, "pano_tundra", BIOME_PANO_TUNDRA),
            pano_barren: load_png_texture(ctx, "pano_barren", BIOME_PANO_BARREN),
            pano_toxic: load_png_texture(ctx, "pano_toxic", BIOME_PANO_TOXIC),
            pano_radiated: load_png_texture(ctx, "pano_radiated", BIOME_PANO_RADIATED),
            ship_scout: load_png_texture(ctx, "ship_scout", SHIP_SCOUT),
            ship_colony: load_png_texture(ctx, "ship_colony", SHIP_COLONY),
            ship_frigate: load_png_texture(ctx, "ship_frigate", SHIP_FRIGATE),
            ship_cruiser: load_png_texture(ctx, "ship_cruiser", SHIP_CRUISER),
            ship_pirate: load_png_texture(ctx, "ship_pirate", SHIP_PIRATE),
            ship_destroyer: load_png_texture(ctx, "ship_destroyer", SHIP_DESTROYER),
            ship_battleship: load_png_texture(ctx, "ship_battleship", SHIP_BATTLESHIP),
            ship_titan: load_png_texture(ctx, "ship_titan", SHIP_TITAN),
            ship_doom_star: load_png_texture(ctx, "ship_doom_star", SHIP_DOOM_STAR),
            ship_transport: load_png_texture(ctx, "ship_transport", SHIP_TRANSPORT),
            ship_science_vessel: load_png_texture(ctx, "ship_science_vessel", SHIP_SCIENCE_VESSEL),
            ship_corvette: load_png_texture(ctx, "ship_corvette", SHIP_CORVETTE),
            buildings,
            race_portraits,
            emblems,
            galaxy_shapes,
            suns,
            nebulae,
            star_glow,
            mega_dyson_sphere: load_png_texture(ctx, "mega_dyson_sphere", MEGA_DYSON_SPHERE),
            megastructures_staged,
            event_anomaly: load_png_texture(ctx, "event_anomaly", EVENT_ANOMALY),
            event_ruins: load_png_texture(ctx, "event_ruins", EVENT_RUINS),
            event_discovery: load_png_texture(ctx, "event_discovery", EVENT_DISCOVERY),
            event_trade: load_png_texture(ctx, "event_trade", EVENT_TRADE),
            menu_galaxy_bg: load_png_texture(ctx, "menu_galaxy_bg", MENU_GALAXY_BG),
            menu_hero_planet: load_png_texture(ctx, "menu_hero_planet", MENU_HERO_PLANET),
        }
    }

    /// Liefert das Pixelart-Sprite für ein Planeten-Biom (32x32).
    #[must_use]
    pub fn planet(&self, biome: Biome) -> Option<&TextureHandle> {
        match biome {
            Biome::Gaia => self.planet_gaia.as_ref(),
            Biome::Terran => self.planet_terran.as_ref(),
            Biome::Ocean => self.planet_ocean.as_ref(),
            Biome::Swamp => self.planet_swamp.as_ref(),
            Biome::Arid => self.planet_arid.as_ref(),
            Biome::Desert => self.planet_desert.as_ref(),
            Biome::Tundra => self.planet_tundra.as_ref(),
            Biome::Barren => self.planet_barren.as_ref(),
            Biome::Toxic => self.planet_toxic.as_ref(),
            Biome::Radiated => self.planet_radiated.as_ref(),
        }
    }

    /// Liefert das 320x120-Pixelart-Panorama für eine Planetenoberfläche (M33).
    #[must_use]
    pub fn biome_panorama(&self, biome: Biome) -> Option<&TextureHandle> {
        match biome {
            Biome::Gaia => self.pano_gaia.as_ref(),
            Biome::Terran => self.pano_terran.as_ref(),
            Biome::Ocean => self.pano_ocean.as_ref(),
            Biome::Swamp => self.pano_swamp.as_ref(),
            Biome::Arid => self.pano_arid.as_ref(),
            Biome::Desert => self.pano_desert.as_ref(),
            Biome::Tundra => self.pano_tundra.as_ref(),
            Biome::Barren => self.pano_barren.as_ref(),
            Biome::Toxic => self.pano_toxic.as_ref(),
            Biome::Radiated => self.pano_radiated.as_ref(),
        }
    }

    /// Liefert das Pixelart-Sprite für einen Schiffsrumpf (bzw. Piraten-/Feind-Sprite).
    #[must_use]
    pub fn ship(&self, hull_id: &HullId, is_hostile: bool) -> Option<&TextureHandle> {
        if is_hostile {
            return self.ship_pirate.as_ref();
        }
        match hull_id.as_str() {
            "corvette_hull" => self.ship_corvette.as_ref(),
            "colony_hull" => self.ship_colony.as_ref(),
            "frigate_hull" => self.ship_frigate.as_ref(),
            "cruiser_hull" => self.ship_cruiser.as_ref(),
            "destroyer_hull" => self.ship_destroyer.as_ref(),
            "battleship_hull" => self.ship_battleship.as_ref(),
            "titan_hull" => self.ship_titan.as_ref(),
            "doom_star_hull" => self.ship_doom_star.as_ref(),
            "troop_transport_hull" => self.ship_transport.as_ref(),
            "science_vessel_hull" => self.ship_science_vessel.as_ref(),
            _ => self.ship_scout.as_ref(),
        }
    }

    /// Liefert das 1:1-Pixelart-Sprite (32x32) für ein Koloniegebäude (M33).
    #[must_use]
    pub fn building(&self, building_id: &BuildingId) -> Option<&TextureHandle> {
        self.buildings.get(building_id.as_str())
    }

    /// Liefert das 96x96-Pixelart-Porträt für eine Fraktion (M48).
    #[must_use]
    pub fn race_portrait(&self, race_id: &str) -> Option<&TextureHandle> {
        self.race_portraits
            .get(race_id)
            .or_else(|| self.race_portraits.get("terrans"))
    }

    /// Liefert das 128x128-Pixelart-Sonnen-Sprite für einen Sternentyp (M95).
    #[must_use]
    pub fn sun(&self, star_type: moo_core::StarType) -> Option<&TextureHandle> {
        let key = match star_type {
            moo_core::StarType::Blue => "blue",
            moo_core::StarType::White => "white",
            moo_core::StarType::Yellow => "yellow",
            moo_core::StarType::Orange => "orange",
            moo_core::StarType::Red => "red",
        };
        self.suns.get(key)
    }

    /// Liefert das 32x32-Pixelart-Wappen für ein EmblemIcon (M94).
    #[must_use]
    pub fn emblem(&self, icon: moo_core::EmblemIcon) -> Option<&TextureHandle> {
        let key = match icon {
            moo_core::EmblemIcon::Star => "star",
            moo_core::EmblemIcon::Shield => "shield",
            moo_core::EmblemIcon::Nova => "nova",
            moo_core::EmblemIcon::Crown => "crown",
            moo_core::EmblemIcon::Wings => "wings",
            moo_core::EmblemIcon::Gear => "gear",
        };
        self.emblems.get(key)
    }

    /// Liefert das 48x48-Pixelart-Vorschaubild für eine `GalaxyShape`.
    #[must_use]
    pub fn galaxy_shape(&self, shape: moo_core::GalaxyShape) -> Option<&TextureHandle> {
        self.galaxy_shapes.get(shape.key())
    }

    /// Liefert eine gecachte organische Nebel-Wolken-Textur (LINEAR, M50).
    #[must_use]
    pub fn nebula(&self, index: usize) -> Option<&TextureHandle> {
        if self.nebulae.is_empty() {
            None
        } else {
            Some(&self.nebulae[index % self.nebulae.len()])
        }
    }

    /// Liefert die gecachte weiche Stern-Corona- & Lichtstrahlen-Textur (LINEAR).
    #[must_use]
    pub fn star_glow(&self) -> &TextureHandle {
        &self.star_glow
    }

    /// Liefert das Pixelart-Sprite für die Dyson-Sphäre.
    #[must_use]
    pub fn dyson_sphere(&self) -> Option<&TextureHandle> {
        self.mega_dyson_sphere.as_ref()
    }

    /// Liefert das 128x128 Baustufen-Pixelart-Sprite einer Megastruktur (M110).
    #[must_use]
    pub fn megastructure(&self, structure_id: &str, stage: u8) -> Option<&TextureHandle> {
        let clamped = stage.max(1);
        self.megastructures_staged
            .get(&(structure_id.to_string(), clamped))
            .or_else(|| self.megastructures_staged.get(&(structure_id.to_string(), 1)))
    }

    /// Liefert das Pixelart-Banner für ein Event.
    #[must_use]
    pub fn event(&self, event_id: &EventId) -> Option<&TextureHandle> {
        match event_id.as_str() {
            "ancient_ruins"
            | "ruins_vault"
            | "ancient_ai_vault"
            | "vault_ai_bargain"
            | "precursor_garden_world" => self.event_ruins.as_ref(),
            "mineral_vein"
            | "orbital_breakthrough"
            | "singing_crystal_moon"
            | "crystal_choir_vault"
            | "station_core_breakthrough"
            | "wandering_ice_comet" => self.event_discovery.as_ref(),
            "galactic_trade_boom" | "abandoned_freighter_convoy" => self.event_trade.as_ref(),
            _ => self.event_anomaly.as_ref(),
        }
    }

    /// Liefert den Pixelart-Galaxie-Hintergrund für das Hauptmenü (640x360, M52).
    #[must_use]
    pub fn menu_galaxy_bg(&self) -> Option<&TextureHandle> {
        self.menu_galaxy_bg.as_ref()
    }

    /// Liefert den Pixelart-Hero-Planeten für das Hauptmenü (128x128, M52).
    #[must_use]
    pub fn menu_hero_planet(&self) -> Option<&TextureHandle> {
        self.menu_hero_planet.as_ref()
    }
}

fn load_png_texture(ctx: &Context, name: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).ok()?;
    let rgba = img.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let color_image = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    Some(ctx.load_texture(name, color_image, TextureOptions::NEAREST))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_embedded_pixelart_pngs_decode_with_expected_dimensions() {
        let planets = [
            PLANET_GAIA,
            PLANET_TERRAN,
            PLANET_OCEAN,
            PLANET_SWAMP,
            PLANET_ARID,
            PLANET_DESERT,
            PLANET_TUNDRA,
            PLANET_BARREN,
            PLANET_TOXIC,
            PLANET_RADIATED,
        ];
        for bytes in planets {
            let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
                .expect("Planeten-PNG muss dekodierbar sein");
            assert_eq!((img.width(), img.height()), (64, 64));
        }

        let panoramas = [
            BIOME_PANO_GAIA,
            BIOME_PANO_TERRAN,
            BIOME_PANO_OCEAN,
            BIOME_PANO_SWAMP,
            BIOME_PANO_ARID,
            BIOME_PANO_DESERT,
            BIOME_PANO_TUNDRA,
            BIOME_PANO_BARREN,
            BIOME_PANO_TOXIC,
            BIOME_PANO_RADIATED,
        ];
        for bytes in panoramas {
            let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
                .expect("Biom-Panorama-PNG muss dekodierbar sein");
            assert_eq!((img.width(), img.height()), (640, 240));
        }

        let ships = [
            SHIP_SCOUT,
            SHIP_COLONY,
            SHIP_FRIGATE,
            SHIP_CRUISER,
            SHIP_PIRATE,
            SHIP_DESTROYER,
            SHIP_BATTLESHIP,
            SHIP_TITAN,
            SHIP_DOOM_STAR,
            SHIP_TRANSPORT,
            SHIP_SCIENCE_VESSEL,
            SHIP_CORVETTE,
        ];
        for bytes in ships {
            let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
                .expect("Schiffs-PNG muss dekodierbar sein");
            assert_eq!((img.width(), img.height()), (128, 128));
        }

        // 100%-Abdeckung: Jedes Gebäude aus buildings.ron hat ein eigenes 64x64 PNG (M51)!
        let db = moo_core::GameDatabase::load_embedded().expect("Embedded DB");
        for b in &db.buildings {
            let found = BUILDING_SPRITES_EMBEDDED
                .iter()
                .find(|(id, _)| *id == b.id.as_str())
                .unwrap_or_else(|| {
                    panic!("Fehlendes 1:1 Gebäude-Sprite für '{}'", b.id.as_str())
                });
            let img = image::load_from_memory_with_format(found.1, image::ImageFormat::Png)
                .expect("Gebäude-PNG muss dekodierbar sein");
            assert_eq!((img.width(), img.height()), (64, 64));
        }

        let dyson = image::load_from_memory_with_format(MEGA_DYSON_SPHERE, image::ImageFormat::Png)
            .expect("Dyson-PNG muss dekodierbar sein");
        assert_eq!((dyson.width(), dyson.height()), (32, 32));

        // 100%-Abdeckung: Jede Megastruktur und jede Baustufe hat ein eigenes 128x128 Pixelart-PNG (M110)!
        for m in &db.megastructures {
            for st in &m.stages {
                let found = MEGASTRUCTURE_STAGED_SPRITES
                    .iter()
                    .find(|&&(id, stage, _)| id == m.id.as_str() && stage == st.stage)
                    .unwrap_or_else(|| {
                        panic!(
                            "Fehlendes 128x128 Megastruktur-Sprite für '{}' Stufe {}",
                            m.id.as_str(),
                            st.stage
                        )
                    });
                let img = image::load_from_memory_with_format(found.2, image::ImageFormat::Png)
                    .expect("Megastruktur-PNG muss dekodierbar sein");
                assert_eq!((img.width(), img.height()), (128, 128));
            }
        }

        // 100%-Abdeckung: Jede Fraktion aus races.ron hat ein eigenes 96x96 Porträt-PNG (M48)!
        for r in &db.races {
            let found = RACE_PORTRAITS_EMBEDDED
                .iter()
                .find(|&&(id, _)| id == r.id.as_str())
                .unwrap_or_else(|| panic!("Fehlendes Fraktions-Porträt für '{}'", r.id.as_str()));
            let img = image::load_from_memory_with_format(found.1, image::ImageFormat::Png)
                .expect("Fraktions-Porträt-PNG muss dekodierbar sein");
            assert_eq!(
                (img.width(), img.height()),
                (96, 96),
                "Porträt '{}' muss 96x96 sein",
                r.id.as_str()
            );
        }

        // 100%-Abdeckung: Alle 5 Sonnen-Sprites sind 128x128 Pixelart-PNGs (M95)!
        for &(id, bytes) in SUN_SPRITES_EMBEDDED {
            let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
                .expect("Sonnen-PNG muss dekodierbar sein");
            assert_eq!((img.width(), img.height()), (128, 128), "Sonne '{id}' muss 128x128 sein");
        }

        // 100%-Abdeckung: Alle 6 Wappen-Icons sind 64x64 Pixelart-PNGs!
        for &(id, bytes) in EMBLEM_ICONS_EMBEDDED {
            let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
                .expect("Wappen-PNG muss dekodierbar sein");
            assert_eq!((img.width(), img.height()), (64, 64), "Wappen '{id}' muss 64x64 sein");
        }

        // 100%-Abdeckung: Alle 5 Galaxie-Formen sind 48x48 Pixelart-PNGs!
        for shape in moo_core::GalaxyShape::all() {
            let found = GALAXY_SHAPES_EMBEDDED
                .iter()
                .find(|&&(id, _)| id == shape.key())
                .unwrap_or_else(|| panic!("Fehlendes Galaxie-Form-PNG für '{}'", shape.key()));
            let img = image::load_from_memory_with_format(found.1, image::ImageFormat::Png)
                .expect("Galaxie-Form-PNG muss dekodierbar sein");
            assert_eq!(
                (img.width(), img.height()),
                (48, 48),
                "Galaxie-Form '{}' muss 48x48 sein",
                shape.key()
            );
        }

        let events = [EVENT_ANOMALY, EVENT_RUINS, EVENT_DISCOVERY, EVENT_TRADE];
        for bytes in events {
            let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
                .expect("Event-Banner-PNG muss dekodierbar sein");
            assert_eq!((img.width(), img.height()), (48, 32));
        }

        let menu_bg = image::load_from_memory_with_format(MENU_GALAXY_BG, image::ImageFormat::Png)
            .expect("Startscreen-Galaxie-PNG muss dekodierbar sein");
        assert_eq!((menu_bg.width(), menu_bg.height()), (640, 360));

        let menu_planet =
            image::load_from_memory_with_format(MENU_HERO_PLANET, image::ImageFormat::Png)
                .expect("Startscreen-Planet-PNG muss dekodierbar sein");
        assert_eq!((menu_planet.width(), menu_planet.height()), (128, 128));
    }
}
