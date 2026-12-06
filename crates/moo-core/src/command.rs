use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Alle Zustandsänderungen in `moo-core` laufen ausschließlich über `GameCommand`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameCommand {
    /// Platzhalter-Kommando ohne Zustandsänderung (für Skelett & Tests).
    NoOp,
    /// Startet ein neues Spiel mit deterministisch generierter Galaxie.
    NewGame { seed: u64, system_count: usize },
}

/// Ereignisse, die nach erfolgreicher Ausführung eines Kommandos an das UI gemeldet werden.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameEvent {
    /// Bestätigung für `GameCommand::NoOp`.
    NoOpExecuted,
    /// Eine neue Galaxie wurde generiert.
    GalaxyGenerated { seed: u64, system_count: usize },
}

/// Typisierte Fehler bei ungültigen oder fehlgeschlagenen Kommandos.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum GameError {
    #[error("Ungültiges Kommando: {0}")]
    InvalidCommand(String),
}
