use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{command::GameError, state::GameState};

/// Aktuelle Schema-Version des JSON-Spielstand-Formats (M131).
pub const CURRENT_SAVE_SCHEMA_VERSION: u32 = 2;

/// Kompatibilitäts-Alias für bestehende Aufrufer (M23 -> M131).
pub const CURRENT_SAVE_VERSION: u32 = CURRENT_SAVE_SCHEMA_VERSION;

/// Typsichere Fehler beim Laden oder Migrieren von Spielständen (M131).
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SaveError {
    #[error("Ungültiges JSON-Spielstandformat: {0}")]
    InvalidJson(String),
    #[error("Spielstand-Wurzelobjekt fehlt oder ist kein JSON-Objekt.")]
    MissingRootObject,
    #[error("Spielstand enthält kein 'state'-Feld.")]
    MissingStateField,
    #[error(
        "Spielstand-Schema-Version {found} ist neuer als die unterstützte Version {max_supported}."
    )]
    UnsupportedFutureVersion { found: u32, max_supported: u32 },
    #[error("Nicht unterstützte veraltete Schema-Version {found}.")]
    UnsupportedLegacyVersion { found: u32 },
    #[error("Spielstand konnte nach Migration nicht deserialisiert werden: {0}")]
    DeserializationFailed(String),
}

/// Kompakte Metadaten eines gespeicherten Spielstands für die Slot-Vorschau im UI (M138).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveMetadata {
    pub faction_name: String,
    pub turn: u32,
    pub system_count: usize,
}

/// Liest Fraktionsname, Rundennummer und Galaxiegröße aus einem JSON-Save aus,
/// ohne den kompletten Spielzustand laden zu müssen (M138).
#[must_use]
pub fn peek_save_metadata(raw: &str) -> Option<SaveMetadata> {
    let val: serde_json::Value = serde_json::from_str(raw.trim()).ok()?;
    let state = val.get("state")?;
    let turn = state.get("turn")?.as_u64().and_then(|v| u32::try_from(v).ok())?;
    let faction_name = state
        .get("empire")
        .and_then(|e| e.get("name"))
        .and_then(|n| n.as_str())
        .unwrap_or("Orion")
        .to_string();
    let system_count = state
        .get("galaxy")
        .and_then(|g| g.get("systems"))
        .and_then(|s| s.as_array())
        .map_or(0, Vec::len);
    Some(SaveMetadata {
        faction_name,
        turn,
        system_count,
    })
}

/// Ergebnis einer erfolgreichen Spielstand-Ladung inkl. Migrations-Metadaten (M131).
#[derive(Debug, Clone, PartialEq)]
pub struct MigratedSave {
    pub state: GameState,
    pub original_version: u32,
    pub migrated_to_version: u32,
}

impl MigratedSave {
    #[must_use]
    pub const fn was_migrated(&self) -> bool {
        self.original_version < self.migrated_to_version
    }
}

/// Versionierter Root-Save-Wrapper für persistierte & exportierte Spielstände (M131).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SaveFile {
    #[serde(alias = "save_version")]
    pub schema_version: u32,
    pub state: GameState,
}

impl SaveFile {
    #[must_use]
    pub fn new(state: GameState) -> Self {
        Self {
            schema_version: CURRENT_SAVE_SCHEMA_VERSION,
            state,
        }
    }
}

/// Zentrale Migrations-Pipeline: hebt ältere JSON-Spielstände schrittweise (`v1 -> v2 -> ... -> current`)
/// auf das aktuelle Schema und liefert typsichere Fehler bei inkompatiblen/beschädigten Dateien (M131).
pub fn migrate_save_json(raw: serde_json::Value) -> Result<GameState, SaveError> {
    migrate_save_json_with_meta(raw).map(|m| m.state)
}

/// Wie `migrate_save_json`, liefert jedoch zusätzlich Ursprungs- und Zielversion für UI-Hinweise (M131).
pub fn migrate_save_json_with_meta(mut raw: serde_json::Value) -> Result<MigratedSave, SaveError> {
    let Some(root) = raw.as_object_mut() else {
        return Err(SaveError::MissingRootObject);
    };

    let original_version = root
        .get("schema_version")
        .or_else(|| root.get("save_version"))
        .and_then(|v| v.as_u64())
        .and_then(|v| u32::try_from(v).ok())
        .ok_or(SaveError::UnsupportedLegacyVersion { found: 0 })?;

    if original_version == 0 {
        return Err(SaveError::UnsupportedLegacyVersion { found: 0 });
    }
    if original_version > CURRENT_SAVE_SCHEMA_VERSION {
        return Err(SaveError::UnsupportedFutureVersion {
            found: original_version,
            max_supported: CURRENT_SAVE_SCHEMA_VERSION,
        });
    }
    if !root.contains_key("state") {
        return Err(SaveError::MissingStateField);
    }

    let mut version = original_version;
    while version < CURRENT_SAVE_SCHEMA_VERSION {
        match version {
            1 => {
                migrate_v1_to_v2(root)?;
                version = 2;
            }
            other => return Err(SaveError::UnsupportedLegacyVersion { found: other }),
        }
    }

    let state_value = root.remove("state").ok_or(SaveError::MissingStateField)?;
    let state: GameState = serde_json::from_value(state_value)
        .map_err(|e| SaveError::DeserializationFailed(e.to_string()))?;

    Ok(MigratedSave {
        state,
        original_version,
        migrated_to_version: CURRENT_SAVE_SCHEMA_VERSION,
    })
}

fn migrate_v1_to_v2(root: &mut serde_json::Map<String, serde_json::Value>) -> Result<(), SaveError> {
    root.remove("save_version");
    root.insert(
        "schema_version".to_string(),
        serde_json::Value::from(2_u32),
    );
    let Some(state_obj) = root.get_mut("state").and_then(|v| v.as_object_mut()) else {
        return Err(SaveError::MissingStateField);
    };

    // Sinnvolle Defaults für optionale Felder, die in älteren v1-Spielständen fehlen konnten.
    state_obj
        .entry("auto_explore_fleets".to_string())
        .or_insert_with(|| serde_json::Value::Array(Vec::new()));
    state_obj
        .entry("outposts".to_string())
        .or_insert_with(|| serde_json::Value::Array(Vec::new()));
    state_obj
        .entry("megastructures".to_string())
        .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));
    if let Some(empire_obj) = state_obj.get_mut("empire").and_then(|v| v.as_object_mut()) {
        empire_obj
            .entry("tax_rate".to_string())
            .or_insert_with(|| serde_json::Value::from(0_u8));
        empire_obj
            .entry("freighters".to_string())
            .or_insert_with(|| serde_json::Value::from(crate::STARTING_FREIGHTERS));
    }
    Ok(())
}

impl GameState {
    /// Serialisiert den Spielzustand als versioniertes JSON (`SaveFile`).
    pub fn to_json(&self) -> Result<String, GameError> {
        let wrapper = SaveFile::new(self.clone());
        serde_json::to_string_pretty(&wrapper).map_err(|e| {
            GameError::InvalidCommand(format!(
                "Spielstand konnte nicht als JSON gespeichert werden: {e}"
            ))
        })
    }

    /// Deserialisiert einen Spielzustand aus versioniertem JSON und migriert ältere Versionen automatisch (M131).
    pub fn from_json(raw: &str) -> Result<Self, GameError> {
        Self::from_json_with_migration(raw)
            .map(|m| m.state)
            .map_err(|e| GameError::InvalidCommand(e.to_string()))
    }

    /// Parst und migriert einen JSON-Spielstand mit typsicherem `SaveError` und Migrations-Info (M131).
    pub fn from_json_with_migration(raw: &str) -> Result<MigratedSave, SaveError> {
        let value: serde_json::Value =
            serde_json::from_str(raw).map_err(|e| SaveError::InvalidJson(e.to_string()))?;
        migrate_save_json_with_meta(value)
    }
}

#[cfg(test)]
mod tests {
    use crate::{GameCommand, GameEngine, GameError, GameState, TechId};

    use super::{
        migrate_save_json, migrate_save_json_with_meta, SaveError, SaveFile,
        CURRENT_SAVE_SCHEMA_VERSION,
    };

    #[test]
    fn json_save_file_roundtrip_preserves_exact_state() {
        let mut engine = GameEngine::new(77).expect("Engine");
        engine
            .execute(GameCommand::SelectResearch {
                tech_id: TechId("nuclear_drive".to_string()),
            })
            .expect("Research");
        engine.execute(GameCommand::EndTurn).expect("Turn 1");
        engine.execute(GameCommand::EndTurn).expect("Turn 2");

        let json = engine.save_to_json().expect("JSON-Save");
        let parsed = GameState::from_json(&json).expect("JSON-Load");
        assert_eq!(&parsed, engine.state());

        let meta = GameState::from_json_with_migration(&json).expect("meta");
        assert!(!meta.was_migrated());
        assert_eq!(meta.original_version, CURRENT_SAVE_SCHEMA_VERSION);

        let mut restored = GameEngine::new(1).expect("Engine 2");
        restored
            .execute(GameCommand::LoadGame {
                serialized_state: json,
            })
            .expect("LoadGame mit JSON");
        assert_eq!(restored.state(), engine.state());
    }

    #[test]
    fn m131_migrates_v1_fixture_with_legacy_save_version_and_missing_fields() {
        let engine = GameEngine::new(42).expect("engine");
        let mut v1_state = serde_json::to_value(engine.state()).expect("state value");
        // Simuliere älteren v1-Spielstand ohne neuere optionale Felder
        if let Some(obj) = v1_state.as_object_mut() {
            obj.remove("auto_explore_fleets");
            obj.remove("outposts");
            obj.remove("megastructures");
            if let Some(emp) = obj.get_mut("empire").and_then(|v| v.as_object_mut()) {
                emp.remove("tax_rate");
                emp.remove("freighters");
            }
        }
        let v1_fixture = serde_json::json!({
            "save_version": 1,
            "state": v1_state,
        });

        let migrated = migrate_save_json_with_meta(v1_fixture.clone()).expect("v1 migration");
        assert!(migrated.was_migrated());
        assert_eq!(migrated.original_version, 1);
        assert_eq!(migrated.migrated_to_version, CURRENT_SAVE_SCHEMA_VERSION);
        assert_eq!(migrated.state.seed, engine.state().seed);
        assert_eq!(migrated.state.turn, engine.state().turn);

        // Auch über migrate_save_json und GameState::from_json direkt ladbar
        let direct = migrate_save_json(v1_fixture.clone()).expect("direct migrate");
        assert_eq!(direct.seed, engine.state().seed);
        let raw_v1 = serde_json::to_string(&v1_fixture).expect("raw v1");
        let loaded = GameState::from_json(&raw_v1).expect("from_json v1");
        assert_eq!(loaded.seed, engine.state().seed);
    }

    #[test]
    fn json_save_file_rejects_wrong_version_and_corrupt_json() {
        let engine = GameEngine::new(42).expect("Engine");
        let outdated = SaveFile {
            schema_version: CURRENT_SAVE_SCHEMA_VERSION + 99,
            state: engine.state().clone(),
        };
        let raw_outdated = serde_json::to_string(&outdated).expect("Ser");
        let err_ver = GameState::from_json_with_migration(&raw_outdated);
        assert!(matches!(
            err_ver,
            Err(SaveError::UnsupportedFutureVersion { .. })
        ));
        assert!(matches!(
            GameState::from_json(&raw_outdated),
            Err(GameError::InvalidCommand(_))
        ));

        let err_corrupt = GameState::from_json_with_migration("{ kaputtes json !!!");
        assert!(matches!(err_corrupt, Err(SaveError::InvalidJson(_))));

        let err_v0 = migrate_save_json(serde_json::json!({ "schema_version": 0, "state": {} }));
        assert!(matches!(
            err_v0,
            Err(SaveError::UnsupportedLegacyVersion { found: 0 })
        ));

        let err_no_state = migrate_save_json(serde_json::json!({ "schema_version": 2 }));
        assert!(matches!(err_no_state, Err(SaveError::MissingStateField)));
    }

    #[test]
    fn e2e_playtest_scenario_new_game_build_explore_ten_turns_and_reload() {
        use crate::{BuildingId, Difficulty, FleetId, GalaxySize, GameConfig, RaceId, RaceSelection};

        let cfg = GameConfig {
            galaxy_size: GalaxySize::Small,
            ai_count: 1,
            difficulty: Difficulty::Normal,
            seed: Some(2026),
            custom_system_count: None,
            player_race: RaceSelection::Preset(RaceId("terrans".to_string())),
            hyperlane_mode: false,
            ethic: crate::EmpireEthic::default(),
            galaxy_shape: crate::GalaxyShape::Elliptical,
            emblem: crate::EmpireEmblem::default(),
            crisis_strength: crate::CrisisStrength::Normal,
            turn_limit: None,
            allow_turn_undo: true,
        };
        let mut engine = GameEngine::from_config(&cfg).expect("New game");
        let colony_id = engine.player_colony_ids()[0];
        assert!(engine.colony_overview(colony_id).is_some());

        engine
            .execute(GameCommand::QueueBuilding {
                colony_id,
                building_id: BuildingId("automated_factory".to_string()),
            })
            .expect("Queue building");

        let scout_fleet = engine
            .state()
            .fleets
            .iter()
            .find(|f| f.owner == engine.state().empire.id)
            .map(|f| f.id)
            .unwrap_or(FleetId(0));
        let home_sys = engine.state().colonies[0].system_id;
        if let Some(target) = engine
            .state()
            .galaxy
            .systems
            .iter()
            .find(|s| s.id != home_sys && engine.is_system_in_player_fuel_range(s.id))
            .map(|s| s.id)
        {
            let _ = engine.execute(GameCommand::MoveFleet {
                fleet_id: scout_fleet,
                target_system: target,
            });
        }

        for _ in 0..8 {
            while let Some(ev) = engine.state().pending_events.first().cloned() {
                engine
                    .execute(GameCommand::ResolveEvent {
                        active_id: ev.id,
                        choice_index: 0,
                    })
                    .expect("Resolve event");
            }
            if engine.state().game_result.is_some() {
                break;
            }
            engine.execute(GameCommand::EndTurn).expect("EndTurn");
        }

        let json = engine.save_to_json().expect("Save JSON");
        let reloaded = GameState::from_json(&json).expect("Reload JSON");
        assert_eq!(reloaded.turn, engine.state().turn);
        assert_eq!(reloaded.seed, engine.state().seed);
    }
}
