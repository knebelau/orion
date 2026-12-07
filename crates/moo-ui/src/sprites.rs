use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use moo_core::{Biome, BuildingId, EventId, HullId};

// Planeten-Sprites (32x32 Pixelart PNGs, per include_bytes! WASM-sicher eingebettet)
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

// Schiffs-Sprites (32x32 Pixelart PNGs, inkl. Großkampfschiffe M27/M30)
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

// Koloniegebäude-Sprites (24x24 Pixelart PNGs, M30)
const BLD_FARM: &[u8] = include_bytes!("../../../assets/sprites/buildings/farm.png");
const BLD_FACTORY: &[u8] = include_bytes!("../../../assets/sprites/buildings/factory.png");
const BLD_LAB: &[u8] = include_bytes!("../../../assets/sprites/buildings/lab.png");
const BLD_TRADE: &[u8] = include_bytes!("../../../assets/sprites/buildings/trade.png");
const BLD_SHIPYARD: &[u8] = include_bytes!("../../../assets/sprites/buildings/shipyard.png");
const BLD_DEFENSE: &[u8] = include_bytes!("../../../assets/sprites/buildings/defense.png");

// Megastruktur-Sprite (32x32 Pixelart PNG, M30)
const MEGA_DYSON_SPHERE: &[u8] =
    include_bytes!("../../../assets/sprites/megastructures/dyson_sphere.png");

// Event-Banner-Sprites (48x32 Pixelart PNGs)
const EVENT_ANOMALY: &[u8] = include_bytes!("../../../assets/sprites/events/anomaly.png");
const EVENT_RUINS: &[u8] = include_bytes!("../../../assets/sprites/events/ruins.png");
const EVENT_DISCOVERY: &[u8] = include_bytes!("../../../assets/sprites/events/discovery.png");
const EVENT_TRADE: &[u8] = include_bytes!("../../../assets/sprites/events/trade.png");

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
    bld_farm: Option<TextureHandle>,
    bld_factory: Option<TextureHandle>,
    bld_lab: Option<TextureHandle>,
    bld_trade: Option<TextureHandle>,
    bld_shipyard: Option<TextureHandle>,
    bld_defense: Option<TextureHandle>,
    mega_dyson_sphere: Option<TextureHandle>,
    event_anomaly: Option<TextureHandle>,
    event_ruins: Option<TextureHandle>,
    event_discovery: Option<TextureHandle>,
    event_trade: Option<TextureHandle>,
}

impl SpriteAtlas {
    /// Lädt alle eingebetteten PNG-Sprites einmalig mit `TextureOptions::NEAREST` in den `egui::Context`.
    #[must_use]
    pub fn load(ctx: &Context) -> Self {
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
            bld_farm: load_png_texture(ctx, "bld_farm", BLD_FARM),
            bld_factory: load_png_texture(ctx, "bld_factory", BLD_FACTORY),
            bld_lab: load_png_texture(ctx, "bld_lab", BLD_LAB),
            bld_trade: load_png_texture(ctx, "bld_trade", BLD_TRADE),
            bld_shipyard: load_png_texture(ctx, "bld_shipyard", BLD_SHIPYARD),
            bld_defense: load_png_texture(ctx, "bld_defense", BLD_DEFENSE),
            mega_dyson_sphere: load_png_texture(ctx, "mega_dyson_sphere", MEGA_DYSON_SPHERE),
            event_anomaly: load_png_texture(ctx, "event_anomaly", EVENT_ANOMALY),
            event_ruins: load_png_texture(ctx, "event_ruins", EVENT_RUINS),
            event_discovery: load_png_texture(ctx, "event_discovery", EVENT_DISCOVERY),
            event_trade: load_png_texture(ctx, "event_trade", EVENT_TRADE),
        }
    }

    /// Liefert das Pixelart-Sprite für ein Planeten-Biom.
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

    /// Liefert das Pixelart-Sprite für einen Schiffsrumpf (bzw. Piraten-/Feind-Sprite).
    #[must_use]
    pub fn ship(&self, hull_id: &HullId, is_hostile: bool) -> Option<&TextureHandle> {
        if is_hostile {
            return self.ship_pirate.as_ref();
        }
        match hull_id.as_str() {
            "colony_hull" => self.ship_colony.as_ref(),
            "frigate_hull" => self.ship_frigate.as_ref(),
            "cruiser_hull" => self.ship_cruiser.as_ref(),
            "destroyer_hull" => self.ship_destroyer.as_ref(),
            "battleship_hull" => self.ship_battleship.as_ref(),
            "titan_hull" => self.ship_titan.as_ref(),
            "doom_star_hull" => self.ship_doom_star.as_ref(),
            "troop_transport_hull" => self.ship_transport.as_ref(),
            _ => self.ship_scout.as_ref(),
        }
    }

    /// Liefert das Pixelart-Sprite für ein Koloniegebäude.
    #[must_use]
    pub fn building(&self, building_id: &BuildingId) -> Option<&TextureHandle> {
        match building_id.as_str() {
            "hydroponic_farm" | "soil_enrichment" | "cloning_center" => self.bld_farm.as_ref(),
            "automated_factory" | "fusion_plant" | "robo_miner_plant" => self.bld_factory.as_ref(),
            "research_lab" | "quantum_institute" => self.bld_lab.as_ref(),
            "trade_hub" | "galactic_currency_exchange" => self.bld_trade.as_ref(),
            "orbital_shipyard" | "star_base" | "star_fortress" => self.bld_shipyard.as_ref(),
            "missile_base" | "planetary_shield_gen" | "artemis_system_net" => {
                self.bld_defense.as_ref()
            }
            _ => self.bld_factory.as_ref(),
        }
    }

    /// Liefert das Pixelart-Sprite für die Dyson-Sphäre.
    #[must_use]
    pub fn dyson_sphere(&self) -> Option<&TextureHandle> {
        self.mega_dyson_sphere.as_ref()
    }

    /// Liefert das Pixelart-Banner für ein Event.
    #[must_use]
    pub fn event(&self, event_id: &EventId) -> Option<&TextureHandle> {
        match event_id.as_str() {
            "ancient_ruins" | "ruins_vault" => self.event_ruins.as_ref(),
            "mineral_vein" | "orbital_breakthrough" => self.event_discovery.as_ref(),
            "galactic_trade_boom" => self.event_trade.as_ref(),
            _ => self.event_anomaly.as_ref(),
        }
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
            assert_eq!((img.width(), img.height()), (32, 32));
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
        ];
        for bytes in ships {
            let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
                .expect("Schiffs-PNG muss dekodierbar sein");
            assert_eq!((img.width(), img.height()), (32, 32));
        }

        let buildings = [
            BLD_FARM,
            BLD_FACTORY,
            BLD_LAB,
            BLD_TRADE,
            BLD_SHIPYARD,
            BLD_DEFENSE,
        ];
        for bytes in buildings {
            let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
                .expect("Gebäude-PNG muss dekodierbar sein");
            assert_eq!((img.width(), img.height()), (24, 24));
        }

        let dyson = image::load_from_memory_with_format(MEGA_DYSON_SPHERE, image::ImageFormat::Png)
            .expect("Dyson-PNG muss dekodierbar sein");
        assert_eq!((dyson.width(), dyson.height()), (32, 32));

        let events = [EVENT_ANOMALY, EVENT_RUINS, EVENT_DISCOVERY, EVENT_TRADE];
        for bytes in events {
            let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png)
                .expect("Event-Banner-PNG muss dekodierbar sein");
            assert_eq!((img.width(), img.height()), (48, 32));
        }
    }
}
