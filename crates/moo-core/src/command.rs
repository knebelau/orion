use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{colony::ColonyId, data::BuildingId};

/// Alle Zustandsänderungen in `moo-core` laufen ausschließlich über `GameCommand`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameCommand {
    /// Platzhalter-Kommando ohne Zustandsänderung (für Skelett & Tests).
    NoOp,
    /// Startet ein neues Spiel mit deterministisch generierter Galaxie und Heimatkolonie.
    NewGame { seed: u64, system_count: usize },
    /// Weist die Bevölkerung einer Kolonie auf Bauern, Arbeiter und Wissenschaftler zu.
    SetColonyFocus {
        colony_id: ColonyId,
        farmers: u32,
        workers: u32,
        scientists: u32,
    },
    /// Fügt ein Gebäude der Bauqueue einer Kolonie hinzu.
    QueueBuilding {
        colony_id: ColonyId,
        building_id: BuildingId,
    },
    /// Entfernt einen Eintrag aus der Bauqueue einer Kolonie.
    CancelBuildItem {
        colony_id: ColonyId,
        queue_index: usize,
    },
    /// Beendet die aktuelle Runde und berechnet Wachstum, Baufortschritt sowie Ressourcen-Erträge.
    EndTurn,
}

/// Ereignisse, die nach erfolgreicher Ausführung eines Kommandos an das UI gemeldet werden.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameEvent {
    /// Bestätigung für `GameCommand::NoOp`.
    NoOpExecuted,
    /// Eine neue Galaxie wurde generiert.
    GalaxyGenerated { seed: u64, system_count: usize },
    /// Die Arbeiter-Zuweisung einer Kolonie wurde angepasst.
    ColonyFocusUpdated { colony_id: ColonyId },
    /// Ein Gebäude wurde in die Bauqueue aufgenommen.
    BuildingQueued {
        colony_id: ColonyId,
        building_id: BuildingId,
    },
    /// Ein Bauauftrag wurde abgebrochen.
    BuildItemCancelled {
        colony_id: ColonyId,
        building_id: BuildingId,
    },
    /// Ein Gebäude wurde fertiggestellt.
    BuildingCompleted {
        colony_id: ColonyId,
        building_id: BuildingId,
    },
    /// Die Bevölkerung einer Kolonie ist gewachsen oder geschrumpft.
    ColonyPopulationChanged {
        colony_id: ColonyId,
        new_population: u32,
    },
    /// Eine Runde wurde erfolgreich abgeschlossen.
    TurnEnded {
        new_turn: u32,
        credits_delta: i32,
        research_delta: i32,
    },
}

/// Typisierte Fehler bei ungültigen oder fehlgeschlagenen Kommandos.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum GameError {
    #[error("Ungültiges Kommando: {0}")]
    InvalidCommand(String),
}
