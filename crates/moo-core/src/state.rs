use serde::{Deserialize, Serialize};

use crate::galaxy::{Galaxy, DEFAULT_SYSTEM_COUNT};

/// Vollständiger, serialisierbarer Spielzustand von `moo-core`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    pub turn: u32,
    pub seed: u64,
    pub galaxy: Galaxy,
}

impl GameState {
    /// Erzeugt den initialen Spielzustand für den angegebenen deterministischen Seed.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self::with_system_count(seed, DEFAULT_SYSTEM_COUNT)
    }

    /// Erzeugt einen neuen Spielzustand mit einer definierten Anzahl an Sternensystemen.
    #[must_use]
    pub fn with_system_count(seed: u64, system_count: usize) -> Self {
        Self {
            turn: 1,
            seed,
            galaxy: Galaxy::generate(seed, system_count),
        }
    }
}
