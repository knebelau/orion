use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Alle Zustandsänderungen in `moo-core` laufen ausschließlich über `GameCommand`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameCommand {
    /// Platzhalter-Kommando ohne Zustandsänderung (für M1-Skelett & Tests).
    NoOp,
}

/// Ereignisse, die nach erfolgreicher Ausführung eines Kommandos an das UI gemeldet werden.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameEvent {
    /// Bestätigung für `GameCommand::NoOp`.
    NoOpExecuted,
}

/// Typisierte Fehler bei ungültigen oder fehlgeschlagenen Kommandos.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum GameError {
    #[error("Ungültiges Kommando: {0}")]
    InvalidCommand(String),
}
