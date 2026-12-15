use std::collections::BTreeMap;

use moo_core::{
    Biome, BuildingDef, CombatOutcome, Difficulty, DiplomaticStance, EventDef, GalaxySize, HullDef,
    LeaderDef, MineralRichness, PlanetSize, PlanetSpecial, RaceDef, ResourceDeposit, ShipSystemDef,
    StarType, TechDef, TraitDef, VictoryKind, WeaponDef,
};

const DE_JSON: &str = include_str!("../../../assets/i18n/de.json");
const EN_JSON: &str = include_str!("../../../assets/i18n/en.json");
const ES_JSON: &str = include_str!("../../../assets/i18n/es.json");
const PT_JSON: &str = include_str!("../../../assets/i18n/pt.json");
const IT_JSON: &str = include_str!("../../../assets/i18n/it.json");
const FR_JSON: &str = include_str!("../../../assets/i18n/fr.json");

/// Storage-Key für die persistierte Spracheinstellung (`eframe::Storage` & Browser `localStorage`).
pub const LANGUAGE_STORAGE_KEY: &str = "orion_4x_language";

/// Unterstützte UI-Sprachen (M125: DE, EN, ES, PT, IT, FR).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    De,
    En,
    Es,
    Pt,
    It,
    Fr,
}

impl Language {
    pub const ALL: [Self; 6] = [Self::De, Self::En, Self::Es, Self::Pt, Self::It, Self::Fr];

    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::De => "de",
            Self::En => "en",
            Self::Es => "es",
            Self::Pt => "pt",
            Self::It => "it",
            Self::Fr => "fr",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::De => "DE",
            Self::En => "EN",
            Self::Es => "ES",
            Self::Pt => "PT",
            Self::It => "IT",
            Self::Fr => "FR",
        }
    }

    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim().to_ascii_lowercase().as_str() {
            "de" => Some(Self::De),
            "en" => Some(Self::En),
            "es" => Some(Self::Es),
            "pt" => Some(Self::Pt),
            "it" => Some(Self::It),
            "fr" => Some(Self::Fr),
            _ => None,
        }
    }
}

/// Laufzeit-Übersetzungsmodul für `moo-ui` mit Fallback auf Englisch.
#[derive(Debug, Clone)]
pub struct I18n {
    language: Language,
    de: BTreeMap<String, String>,
    en: BTreeMap<String, String>,
    es: BTreeMap<String, String>,
    pt: BTreeMap<String, String>,
    it: BTreeMap<String, String>,
    fr: BTreeMap<String, String>,
}

impl I18n {
    /// Lädt alle eingebetteten Übersetzungsdateien (`assets/i18n/{de,en,es,pt,it,fr}.json`).
    pub fn load_embedded(language: Language) -> Self {
        let de = parse_flat_json_object(DE_JSON).unwrap_or_default();
        let en = parse_flat_json_object(EN_JSON).unwrap_or_default();
        let es = parse_flat_json_object(ES_JSON).unwrap_or_default();
        let pt = parse_flat_json_object(PT_JSON).unwrap_or_default();
        let it = parse_flat_json_object(IT_JSON).unwrap_or_default();
        let fr = parse_flat_json_object(FR_JSON).unwrap_or_default();
        Self {
            language,
            de,
            en,
            es,
            pt,
            it,
            fr,
        }
    }

    #[must_use]
    pub const fn language(&self) -> Language {
        self.language
    }

    pub fn set_language(&mut self, language: Language) {
        self.language = language;
    }

    fn active_map(&self) -> &BTreeMap<String, String> {
        match self.language {
            Language::De => &self.de,
            Language::En => &self.en,
            Language::Es => &self.es,
            Language::Pt => &self.pt,
            Language::It => &self.it,
            Language::Fr => &self.fr,
        }
    }

    /// Sucht einen Übersetzungsschlüssel in der aktiven Sprache, mit Fallback auf Englisch
    /// und schließlich auf den Schlüssel selbst.
    #[must_use]
    pub fn t<'a>(&'a self, key: &'a str) -> &'a str {
        if let Some(val) = self.active_map().get(key) {
            return val.as_str();
        }
        if let Some(val) = self.en.get(key) {
            return val.as_str();
        }
        key
    }

    /// Übersetzt einen Schlüssel und ersetzt Platzhalter der Form `{name}`.
    #[must_use]
    pub fn tf(&self, key: &str, args: &[(&str, &str)]) -> String {
        let mut out = self.t(key).to_string();
        for (name, value) in args {
            let placeholder = format!("{{{name}}}");
            out = out.replace(&placeholder, value);
        }
        out
    }

    #[must_use]
    pub fn star_type(&self, star_type: StarType) -> &str {
        let key = match star_type {
            StarType::Blue => "star.blue",
            StarType::White => "star.white",
            StarType::Yellow => "star.yellow",
            StarType::Orange => "star.orange",
            StarType::Red => "star.red",
        };
        self.t(key)
    }

    #[must_use]
    pub fn planet_size(&self, size: PlanetSize) -> &str {
        let key = match size {
            PlanetSize::Tiny => "size.tiny",
            PlanetSize::Small => "size.small",
            PlanetSize::Medium => "size.medium",
            PlanetSize::Large => "size.large",
            PlanetSize::Huge => "size.huge",
        };
        self.t(key)
    }

    #[must_use]
    pub fn biome(&self, biome: Biome) -> &str {
        let key = match biome {
            Biome::Barren => "biome.barren",
            Biome::Toxic => "biome.toxic",
            Biome::Radiated => "biome.radiated",
            Biome::Tundra => "biome.tundra",
            Biome::Desert => "biome.desert",
            Biome::Arid => "biome.arid",
            Biome::Swamp => "biome.swamp",
            Biome::Ocean => "biome.ocean",
            Biome::Terran => "biome.terran",
            Biome::Gaia => "biome.gaia",
        };
        self.t(key)
    }

    #[must_use]
    pub fn minerals(&self, minerals: MineralRichness) -> &str {
        let key = match minerals {
            MineralRichness::UltraPoor => "minerals.ultra_poor",
            MineralRichness::Poor => "minerals.poor",
            MineralRichness::Abundant => "minerals.abundant",
            MineralRichness::Rich => "minerals.rich",
            MineralRichness::UltraRich => "minerals.ultra_rich",
        };
        self.t(key)
    }

    #[must_use]
    pub fn planet_special_name(&self, special: PlanetSpecial) -> &str {
        let key = match special {
            PlanetSpecial::AncientArtifacts => "special.ancient_artifacts.name",
            PlanetSpecial::PreciousCore => "special.precious_core.name",
            PlanetSpecial::LushBiosphere => "special.lush_biosphere.name",
            PlanetSpecial::GravityAnomaly => "special.gravity_anomaly.name",
            PlanetSpecial::OrbitalDebris => "special.orbital_debris.name",
        };
        self.t(key)
    }

    #[must_use]
    pub fn planet_special_desc(&self, special: PlanetSpecial) -> &str {
        let key = match special {
            PlanetSpecial::AncientArtifacts => "special.ancient_artifacts.desc",
            PlanetSpecial::PreciousCore => "special.precious_core.desc",
            PlanetSpecial::LushBiosphere => "special.lush_biosphere.desc",
            PlanetSpecial::GravityAnomaly => "special.gravity_anomaly.desc",
            PlanetSpecial::OrbitalDebris => "special.orbital_debris.desc",
        };
        self.t(key)
    }

    #[must_use]
    pub fn resource_deposit_name(&self, deposit: ResourceDeposit) -> &str {
        let key = match deposit {
            ResourceDeposit::RichOreVeins => "deposit.rich_ore_veins.name",
            ResourceDeposit::CrystalVeins => "deposit.crystal_veins.name",
            ResourceDeposit::Helium3Pockets => "deposit.helium3_pockets.name",
            ResourceDeposit::ExoticSpores => "deposit.exotic_spores.name",
        };
        self.t(key)
    }

    #[must_use]
    pub fn resource_deposit_desc(&self, deposit: ResourceDeposit) -> &str {
        let key = match deposit {
            ResourceDeposit::RichOreVeins => "deposit.rich_ore_veins.desc",
            ResourceDeposit::CrystalVeins => "deposit.crystal_veins.desc",
            ResourceDeposit::Helium3Pockets => "deposit.helium3_pockets.desc",
            ResourceDeposit::ExoticSpores => "deposit.exotic_spores.desc",
        };
        self.t(key)
    }

    #[must_use]
    pub fn stance(&self, stance: DiplomaticStance) -> &str {
        let key = match stance {
            DiplomaticStance::Neutral => "stance.neutral",
            DiplomaticStance::NonAggressionPact => "stance.non_aggression_pact",
            DiplomaticStance::TradeAgreement => "stance.trade_agreement",
            DiplomaticStance::DefensePact => "stance.defense_pact",
            DiplomaticStance::Alliance => "stance.alliance",
            DiplomaticStance::War => "stance.war",
        };
        self.t(key)
    }

    #[must_use]
    pub fn victory_kind(&self, kind: VictoryKind) -> &str {
        let key = match kind {
            VictoryKind::Conquest => "victory.conquest",
            VictoryKind::Technology => "victory.technology",
            VictoryKind::Diplomatic => "victory.diplomatic",
            VictoryKind::Score => "victory.score",
        };
        self.t(key)
    }

    #[must_use]
    pub fn combat_outcome_short(&self, outcome: CombatOutcome) -> &str {
        let key = match outcome {
            CombatOutcome::AttackerVictory => "combat.outcome.victory_short",
            CombatOutcome::DefenderVictory => "combat.outcome.defeat_short",
            CombatOutcome::Draw => "combat.outcome.draw_short",
        };
        self.t(key)
    }

    #[must_use]
    pub fn galaxy_size(&self, size: GalaxySize) -> &str {
        let key = match size {
            GalaxySize::Small => "size.small",
            GalaxySize::Medium => "size.medium",
            GalaxySize::Large => "size.large",
            GalaxySize::Huge => "size.huge",
            GalaxySize::Massive => "size.massive",
            GalaxySize::Colossal => "size.colossal",
            GalaxySize::Galactic => "size.galactic",
            GalaxySize::Supercluster => "size.supercluster",
            GalaxySize::Quadrant => "size.quadrant",
            GalaxySize::Universe => "size.universe",
        };
        self.t(key)
    }

    #[must_use]
    pub fn difficulty(&self, difficulty: Difficulty) -> &str {
        let key = match difficulty {
            Difficulty::Easy => "difficulty.easy",
            Difficulty::Normal => "difficulty.normal",
            Difficulty::Hard => "difficulty.hard",
            Difficulty::Impossible => "difficulty.impossible",
        };
        self.t(key)
    }

    #[must_use]
    pub fn building_name<'a>(&'a self, def: &'a BuildingDef) -> &'a str {
        let key = format!("building.{}.name", def.id.as_str());
        self.lookup_optional(&key).unwrap_or(def.name.as_str())
    }

    #[must_use]
    pub fn building_desc<'a>(&'a self, def: &'a BuildingDef) -> &'a str {
        let key = format!("building.{}.desc", def.id.as_str());
        self.lookup_optional(&key)
            .unwrap_or(def.description.as_str())
    }

    #[must_use]
    pub fn race_name<'a>(&'a self, def: &'a RaceDef) -> &'a str {
        let key = format!("race.{}.name", def.id.as_str());
        self.lookup_optional(&key).unwrap_or(def.name.as_str())
    }

    #[must_use]
    pub fn race_desc<'a>(&'a self, def: &'a RaceDef) -> &'a str {
        let key = format!("race.{}.desc", def.id.as_str());
        self.lookup_optional(&key)
            .unwrap_or(def.description.as_str())
    }

    #[must_use]
    pub fn trait_name<'a>(&'a self, def: &'a TraitDef) -> &'a str {
        let key = format!("trait.{}.name", def.id.as_str());
        self.lookup_optional(&key).unwrap_or(def.name.as_str())
    }

    #[must_use]
    pub fn trait_desc<'a>(&'a self, def: &'a TraitDef) -> &'a str {
        let key = format!("trait.{}.desc", def.id.as_str());
        self.lookup_optional(&key)
            .unwrap_or(def.description.as_str())
    }

    #[must_use]
    pub fn tech_name<'a>(&'a self, def: &'a TechDef) -> &'a str {
        let key = format!("tech.{}.name", def.id.as_str());
        self.lookup_optional(&key).unwrap_or(def.name.as_str())
    }

    #[must_use]
    pub fn tech_desc<'a>(&'a self, def: &'a TechDef) -> &'a str {
        let key = format!("tech.{}.desc", def.id.as_str());
        self.lookup_optional(&key)
            .unwrap_or(def.description.as_str())
    }

    /// Übersetzt die 8 Technologie-Kategorien aus `techs.ron` in die aktive Sprache (M88).
    #[must_use]
    pub fn tech_category<'a>(&'a self, raw_category: &'a str) -> &'a str {
        let key = match raw_category {
            "Energie" => "tech.category.energy",
            "Computer" => "tech.category.computers",
            "Kraftfelder" => "tech.category.force_fields",
            "Waffen" => "tech.category.weapons",
            "Konstruktion" => "tech.category.construction",
            "Antrieb" => "tech.category.propulsion",
            "Biologie" => "tech.category.biology",
            "Soziologie" => "tech.category.sociology",
            _ => return raw_category,
        };
        self.t(key)
    }

    /// Übersetzt voreingestellte deutsche Schiffs- und Design-Namen sauber in die aktive Sprache (M88).
    /// Benutzerdefinierte Eigennamen bleiben unverändert.
    #[must_use]
    pub fn display_ship_name(&self, raw: &str) -> String {
        if self.language == Language::De {
            return raw.to_string();
        }
        const MAP: &[(&str, &str)] = &[
            ("Aufklärer", "hull.scout_hull.name"),
            ("Kolonieschiff", "hull.colony_hull.name"),
            ("Wissenschaftsschiff", "hull.science_vessel_hull.name"),
            ("Truppentransporter", "hull.troop_transport_hull.name"),
            ("Fregatte", "hull.frigate_hull.name"),
            ("Zerstörer", "hull.destroyer_hull.name"),
            ("Kreuzer", "hull.cruiser_hull.name"),
            ("Schlachtschiff", "hull.battleship_hull.name"),
            ("Titan", "hull.titan_hull.name"),
            ("Todesstern", "hull.doom_star_hull.name"),
            ("Sternenbasis", "building.star_base.name"),
            ("Orion-Wächter", "fleet.default.orion_guardian"),
        ];
        for (de_prefix, key) in MAP {
            if raw == *de_prefix {
                return self.t(key).to_string();
            }
            if let Some(rest) = raw.strip_prefix(de_prefix) {
                if rest.starts_with(' ') {
                    return format!("{}{rest}", self.t(key));
                }
            }
        }
        raw.replace("Piraten-Korvette", "Pirate Corvette")
            .replace("Leeren-Nomaden-Kreuzer", "Void Nomad Cruiser")
            .replace("Ältesten-Schlachtschiff", "Elder Battleship")
            .replace("Föderations-Kreuzer", "Federation Cruiser")
            .replace("Korsaren-Kreuzer", "Corsair Cruiser")
            .replace("Kristall-Entität", "Crystal Entity")
            .replace("Leeren-Leviathan", "Void Leviathan")
    }

    /// Übersetzt voreingestellte deutsche Flottennamen sauber in die aktive Sprache (M88).
    /// Benutzerdefinierte Eigennamen bleiben unverändert.
    #[must_use]
    pub fn display_fleet_name(&self, raw: &str) -> String {
        if self.language == Language::De {
            return raw.to_string();
        }
        if raw == "Orion-Wächter" {
            return self.t("fleet.default.orion_guardian").to_string();
        }
        if raw == "Rückzugsflotte" {
            return self.t("fleet.default.retreat_fleet").to_string();
        }
        if raw == "Invasionsflotte" {
            return self.t("fleet.default.invasion_fleet").to_string();
        }
        if raw == "Leeren-Nomaden Vanguard" {
            return self.t("fleet.default.void_nomads").to_string();
        }
        if raw == "Ältesten-Konklave Armada" {
            return self.t("fleet.default.elder_armada").to_string();
        }
        if let Some(rest) = raw.strip_prefix("Kolonieflotte") {
            return format!("{}{rest}", self.t("fleet.default.colony_fleet"));
        }
        if let Some(rest) = raw.strip_prefix("Föderations-Flotte") {
            return format!("{}{rest}", self.t("fleet.default.federation_fleet"));
        }
        if let Some(rest) = raw.strip_prefix("Piraten-Wächter") {
            return format!("{}{rest}", self.t("fleet.default.pirate_guardian"));
        }
        if let Some(prefix) = raw.strip_suffix("-Späher I") {
            return format!("{prefix} {} I", self.t("hull.scout_hull.name"));
        }
        if let Some(prefix) = raw.strip_suffix("-Kolonieschiff I") {
            return format!("{prefix} {} I", self.t("hull.colony_hull.name"));
        }
        self.display_ship_name(raw)
    }

    #[must_use]
    pub fn hull_name<'a>(&'a self, def: &'a HullDef) -> &'a str {
        let key = format!("hull.{}.name", def.id.as_str());
        self.lookup_optional(&key).unwrap_or(def.name.as_str())
    }

    #[must_use]
    pub fn weapon_name<'a>(&'a self, def: &'a WeaponDef) -> &'a str {
        let key = format!("weapon.{}.name", def.id.as_str());
        self.lookup_optional(&key).unwrap_or(def.name.as_str())
    }

    #[must_use]
    pub fn system_name<'a>(&'a self, def: &'a ShipSystemDef) -> &'a str {
        let key = format!("system.{}.name", def.id.as_str());
        self.lookup_optional(&key).unwrap_or(def.name.as_str())
    }

    #[must_use]
    pub fn system_desc<'a>(&'a self, def: &'a ShipSystemDef) -> &'a str {
        let key = format!("system.{}.desc", def.id.as_str());
        self.lookup_optional(&key)
            .unwrap_or(def.description.as_str())
    }

    #[must_use]
    pub fn event_title<'a>(&'a self, def: &'a EventDef) -> &'a str {
        let key = format!("event.{}.title", def.id.as_str());
        self.lookup_optional(&key).unwrap_or(def.title.as_str())
    }

    #[must_use]
    pub fn event_desc<'a>(&'a self, def: &'a EventDef) -> &'a str {
        let key = format!("event.{}.desc", def.id.as_str());
        self.lookup_optional(&key)
            .unwrap_or(def.description.as_str())
    }

    #[must_use]
    pub fn leader_name<'a>(&'a self, def: &'a LeaderDef) -> &'a str {
        let key = format!("leader.{}.name", def.id.as_str());
        self.lookup_optional(&key).unwrap_or(def.name.as_str())
    }

    #[must_use]
    pub fn leader_desc<'a>(&'a self, def: &'a LeaderDef) -> &'a str {
        let key = format!("leader.{}.desc", def.id.as_str());
        self.lookup_optional(&key)
            .unwrap_or(def.description.as_str())
    }

    fn lookup_optional(&self, key: &str) -> Option<&str> {
        self.active_map()
            .get(key)
            .or_else(|| self.en.get(key))
            .map(String::as_str)
    }
}

/// Lädt die gespeicherte Sprache aus `eframe::Storage` oder (unter WASM) aus `localStorage`.
#[must_use]
pub fn load_persisted_language(storage: Option<&dyn eframe::Storage>) -> Language {
    if let Some(code) = storage.and_then(|s| s.get_string(LANGUAGE_STORAGE_KEY)) {
        if let Some(lang) = Language::from_code(&code) {
            return lang;
        }
    }

    #[cfg(target_arch = "wasm32")]
    {
        if let Some(code) = load_language_from_browser_storage() {
            if let Some(lang) = Language::from_code(&code) {
                return lang;
            }
        }
    }

    Language::default()
}

/// Speichert die gewählte Sprache im Browser-`localStorage` (WASM).
#[cfg(target_arch = "wasm32")]
pub fn save_language_to_browser_storage(language: Language) {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.set_item(LANGUAGE_STORAGE_KEY, language.code());
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_language_to_browser_storage(_language: Language) {}

#[cfg(target_arch = "wasm32")]
fn load_language_from_browser_storage() -> Option<String> {
    let window = web_sys::window()?;
    let storage = window.local_storage().ok()??;
    storage.get_item(LANGUAGE_STORAGE_KEY).ok()?
}

/// Minimaler, strikter Parser für flache JSON-Objekte (`{ "key": "value", ... }`).
/// Vermeidet zusätzliche Crate-Abhängigkeiten und arbeitet ohne `unwrap`/`expect`.
fn parse_flat_json_object(input: &str) -> Result<BTreeMap<String, String>, String> {
    let mut chars = input.chars().peekable();
    let mut map = BTreeMap::new();

    skip_ws(&mut chars);
    if chars.next() != Some('{') {
        return Err("Erwartet '{' am Anfang des JSON-Objekts".to_string());
    }

    loop {
        skip_ws(&mut chars);
        if chars.peek() == Some(&'}') {
            chars.next();
            break;
        }

        let key = parse_json_string(&mut chars)?;
        skip_ws(&mut chars);
        if chars.next() != Some(':') {
            return Err(format!("Erwartet ':' nach Schlüssel '{key}'"));
        }
        skip_ws(&mut chars);
        let value = parse_json_string(&mut chars)?;
        map.insert(key, value);

        skip_ws(&mut chars);
        match chars.next() {
            Some(',') => continue,
            Some('}') => break,
            other => {
                return Err(format!(
                    "Erwartet ',' oder '}}' im JSON-Objekt, gefunden: {other:?}"
                ));
            }
        }
    }

    skip_ws(&mut chars);
    if let Some(extra) = chars.next() {
        return Err(format!("Unerwartetes Zeichen nach JSON-Objekt: '{extra}'"));
    }

    Ok(map)
}

fn skip_ws(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) {
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else {
            break;
        }
    }
}

fn parse_json_string(
    chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
) -> Result<String, String> {
    if chars.next() != Some('"') {
        return Err("Erwartet '\"' am Anfang eines JSON-Strings".to_string());
    }

    let mut out = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Ok(out),
            '\\' => {
                let Some(esc) = chars.next() else {
                    return Err("Unvollständige Escape-Sequenz im JSON-String".to_string());
                };
                match esc {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    '/' => out.push('/'),
                    'b' => out.push('\u{0008}'),
                    'f' => out.push('\u{000C}'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    'u' => {
                        let mut hex = String::with_capacity(4);
                        for _ in 0..4 {
                            let Some(h) = chars.next() else {
                                return Err("Unvollständige \\u-Escape-Sequenz".to_string());
                            };
                            hex.push(h);
                        }
                        let code = u32::from_str_radix(&hex, 16)
                            .map_err(|_| format!("Ungültiger Unicode-Escape: \\u{hex}"))?;
                        let ch = char::from_u32(code)
                            .ok_or_else(|| format!("Ungültiger Unicode-Codepoint: {code}"))?;
                        out.push(ch);
                    }
                    other => {
                        return Err(format!("Unbekannte JSON-Escape-Sequenz: \\{other}"));
                    }
                }
            }
            other => out.push(other),
        }
    }

    Err("Unbeendeter JSON-String".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_json_files_parse_and_have_matching_keys() {
        let en = parse_flat_json_object(EN_JSON).expect("en.json muss gültiges JSON sein");
        assert!(!en.is_empty());

        for (file_name, raw) in [
            ("de.json", DE_JSON),
            ("es.json", ES_JSON),
            ("pt.json", PT_JSON),
            ("it.json", IT_JSON),
            ("fr.json", FR_JSON),
        ] {
            let parsed = parse_flat_json_object(raw)
                .unwrap_or_else(|e| panic!("{file_name} muss gültiges JSON sein: {e}"));
            assert!(!parsed.is_empty(), "{file_name} darf nicht leer sein");

            let missing_in_lang: Vec<&String> =
                en.keys().filter(|k| !parsed.contains_key(*k)).collect();
            let extra_in_lang: Vec<&String> =
                parsed.keys().filter(|k| !en.contains_key(*k)).collect();

            assert!(
                missing_in_lang.is_empty(),
                "Fehlende Keys in {file_name}: {missing_in_lang:?}"
            );
            assert!(
                extra_in_lang.is_empty(),
                "Unbekannte Keys in {file_name}: {extra_in_lang:?}"
            );
        }
    }

    #[test]
    fn lookup_switches_language_and_falls_back_to_english() {
        let mut i18n = I18n {
            language: Language::De,
            de: BTreeMap::from([("hello".to_string(), "Hallo".to_string())]),
            en: BTreeMap::from([
                ("hello".to_string(), "Hello".to_string()),
                ("only_en".to_string(), "English Fallback".to_string()),
            ]),
            es: BTreeMap::from([("hello".to_string(), "Hola".to_string())]),
            pt: BTreeMap::from([("hello".to_string(), "Olá".to_string())]),
            it: BTreeMap::from([("hello".to_string(), "Ciao".to_string())]),
            fr: BTreeMap::from([("hello".to_string(), "Bonjour".to_string())]),
        };

        assert_eq!(i18n.t("hello"), "Hallo");
        assert_eq!(i18n.t("only_en"), "English Fallback");
        assert_eq!(i18n.t("missing_key"), "missing_key");

        for (lang, expected) in [
            (Language::En, "Hello"),
            (Language::Es, "Hola"),
            (Language::Pt, "Olá"),
            (Language::It, "Ciao"),
            (Language::Fr, "Bonjour"),
        ] {
            i18n.set_language(lang);
            assert_eq!(i18n.t("hello"), expected);
            assert_eq!(i18n.t("only_en"), "English Fallback");
        }
    }

    #[test]
    fn template_formatting_replaces_placeholders() {
        let i18n = I18n::load_embedded(Language::En);
        assert_eq!(i18n.tf("app.turn", &[("turn", "7")]), "Turn: 7");
    }

    #[test]
    fn json_parser_handles_escapes() {
        let parsed = parse_flat_json_object(
            r#"{ "a": "Line1\nLine2", "b": "Quote \"ok\" \\ \u00e4" }"#,
        )
        .expect("Valides JSON mit Escapes");
        assert_eq!(parsed.get("a").map(String::as_str), Some("Line1\nLine2"));
        assert_eq!(parsed.get("b").map(String::as_str), Some("Quote \"ok\" \\ ä"));
    }

    #[test]
    fn all_game_database_content_has_i18n_keys() {
        let db = moo_core::GameDatabase::load_embedded().expect("Embedded DB");
        let i18n = I18n::load_embedded(Language::En);
        for b in &db.buildings {
            let k = format!("building.{}.name", b.id.as_str());
            assert!(i18n.en.contains_key(&k), "Missing EN key {k}");
        }
        for t in &db.techs {
            let k = format!("tech.{}.name", t.id.as_str());
            assert!(i18n.en.contains_key(&k), "Missing EN key {k}");
        }
        for h in &db.hulls {
            let k = format!("hull.{}.name", h.id.as_str());
            assert!(i18n.en.contains_key(&k), "Missing EN key {k}");
        }
        for w in &db.weapons {
            let k = format!("weapon.{}.name", w.id.as_str());
            assert!(i18n.en.contains_key(&k), "Missing EN key {k}");
        }
        for s in &db.systems {
            let k = format!("system.{}.name", s.id.as_str());
            assert!(i18n.en.contains_key(&k), "Missing EN key {k}");
        }
        for e in &db.events {
            let k = format!("event.{}.title", e.id.as_str());
            assert!(i18n.en.contains_key(&k), "Missing EN key {k}");
        }
        for r in &db.races {
            let k = format!("race.{}.name", r.id.as_str());
            assert!(i18n.en.contains_key(&k), "Missing EN key {k}");
        }
        for tr in &db.traits {
            let k = format!("trait.{}.name", tr.id.as_str());
            assert!(i18n.en.contains_key(&k), "Missing EN key {k}");
        }
        for l in &db.leaders {
            let k = format!("leader.{}.name", l.id.as_str());
            assert!(i18n.en.contains_key(&k), "Missing EN key {k}");
        }
    }

    #[test]
    fn embedded_i18n_files_contain_no_protected_ip_terms() {
        const PROTECTED_IP_TERMS: &[&str] = &[
            "psilon",
            "bulrathi",
            "sakkra",
            "klackon",
            "darlok",
            "mrrshan",
            "alkari",
            "meklar",
            "silicoid",
            "trilarian",
            "gnolam",
            "elerian",
            "antaran",
        ];

        for (file_name, content) in [
            ("de.json", DE_JSON),
            ("en.json", EN_JSON),
            ("es.json", ES_JSON),
            ("pt.json", PT_JSON),
            ("it.json", IT_JSON),
            ("fr.json", FR_JSON),
        ] {
            let lower = content.to_lowercase();
            for term in PROTECTED_IP_TERMS {
                assert!(
                    !lower.contains(term),
                    "Geschützter Begriff '{term}' gefunden in assets/i18n/{file_name}"
                );
            }
        }
    }

    #[test]
    fn english_display_names_translate_all_default_ships_fleets_and_categories() {
        let i18n = I18n::load_embedded(Language::En);
        assert_eq!(i18n.display_ship_name("Aufklärer"), "Scout");
        assert_eq!(i18n.display_ship_name("Aufklärer Mk I"), "Scout Mk I");
        assert_eq!(i18n.display_ship_name("Kolonieschiff"), "Colony Ship");
        assert_eq!(
            i18n.display_ship_name("Wissenschaftsschiff Mk I"),
            "Science Vessel Mk I"
        );
        assert_eq!(i18n.display_ship_name("Custom Valkyrie"), "Custom Valkyrie");

        assert_eq!(i18n.display_fleet_name("Aufklärer I"), "Scout I");
        assert_eq!(i18n.display_fleet_name("Kolonieflotte I"), "Colony Fleet I");
        assert_eq!(i18n.display_fleet_name("Orion-Wächter"), "Orion Guardian");
        assert_eq!(
            i18n.display_fleet_name("Föderations-Flotte #7"),
            "Federation Fleet #7"
        );
        assert_eq!(i18n.display_fleet_name("Virex-Späher I"), "Virex Scout I");
        assert_eq!(
            i18n.display_fleet_name("Virex-Kolonieschiff I"),
            "Virex Colony Ship I"
        );

        for (de_cat, en_cat) in [
            ("Energie", "Energy"),
            ("Computer", "Computers"),
            ("Kraftfelder", "Force Fields"),
            ("Waffen", "Weapons"),
            ("Konstruktion", "Construction"),
            ("Antrieb", "Propulsion"),
            ("Biologie", "Biology"),
            ("Soziologie", "Sociology"),
        ] {
            assert_eq!(i18n.tech_category(de_cat), en_cat);
        }
    }

    #[test]
    fn all_i18n_and_ui_glyphs_exist_in_egui_default_fonts() {
        let ctx = egui::Context::default();
        // Trigger font initialization via an empty pass
        let _ = ctx.run(egui::RawInput::default(), |_| {});

        let mut missing: Vec<String> = Vec::new();
        let files: &[(&str, &str)] = &[
            ("de.json", DE_JSON),
            ("en.json", EN_JSON),
            ("es.json", ES_JSON),
            ("pt.json", PT_JSON),
            ("it.json", IT_JSON),
            ("fr.json", FR_JSON),
        ];

        ctx.fonts(|fonts| {
            let font_id = egui::FontId::proportional(14.0);
            let mut checked = std::collections::BTreeSet::new();

            // 1. Alle Werte in allen 6 i18n-Dateien prüfen
            for &(fname, raw) in files {
                let map = parse_flat_json_object(raw).expect("valid i18n json");
                for (k, val) in &map {
                    for ch in val.chars() {
                        if ch.is_control() || ch.is_whitespace() {
                            continue;
                        }
                        if checked.insert(ch) {
                            let galley = fonts.layout_no_wrap(
                                ch.to_string(),
                                font_id.clone(),
                                egui::Color32::WHITE,
                            );
                            let has = galley
                                .rows
                                .first()
                                .and_then(|r| r.glyphs.first())
                                .is_some_and(|g| g.uv_rect.size.x > 0.0);
                            // Also check via glyph replacement: compare with U+FFFD
                            let fffd = fonts.layout_no_wrap(
                                "\u{FFFD}".to_string(),
                                font_id.clone(),
                                egui::Color32::WHITE,
                            );
                            let same_as_fffd = galley
                                .rows
                                .first()
                                .and_then(|r| r.glyphs.first())
                                .zip(fffd.rows.first().and_then(|r| r.glyphs.first()))
                                .is_some_and(|(a, b)| a.uv_rect == b.uv_rect);
                            if !has || same_as_fffd {
                                missing.push(format!(
                                    "U+{:04X} '{}' in {fname} ({k})",
                                    ch as u32, ch
                                ));
                            }
                        }
                    }
                }
            }

            // 2. Alle bekannten UI-Symbole aus dem Rust-Code prüfen
            for ch in [
                '•', '↔', '−', '∞', '⌖', '⏮', '⏭', '▶', '◀', '★', '⚠', '⚡', '×', '·', '–', '—', 'Ø',
            ] {
                if checked.insert(ch) {
                    let galley = fonts.layout_no_wrap(
                        ch.to_string(),
                        font_id.clone(),
                        egui::Color32::WHITE,
                    );
                    let fffd = fonts.layout_no_wrap(
                        "\u{FFFD}".to_string(),
                        font_id.clone(),
                        egui::Color32::WHITE,
                    );
                    let same_as_fffd = galley
                        .rows
                        .first()
                        .and_then(|r| r.glyphs.first())
                        .zip(fffd.rows.first().and_then(|r| r.glyphs.first()))
                        .is_some_and(|(a, b)| a.uv_rect == b.uv_rect);
                    if same_as_fffd {
                        missing.push(format!("U+{:04X} '{}' in UI code", ch as u32, ch));
                    }
                }
            }
        });

        assert!(
            missing.is_empty(),
            "Fehlende Glyphen in egui-Standardfont gefunden:\n{}",
            missing.join("\n")
        );
    }
}
