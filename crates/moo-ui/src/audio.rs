use moo_core::{DiplomaticStance, FleetStatus, GameState};

/// Synthetisierte WebAudio-Soundeffekte & adaptiver Weltraum-Ambient-Synth (M21/M44/M76).
/// Auf nativen Builds (Tests/CLI) ein sauberer No-Op ohne OS-Audio-Abhängigkeiten.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEffect {
    Click,
    EndTurn,
    Laser,
    Torpedo,
    Alert,
    EventChime,
    Discovery,
}

/// Stimmungsabhängige prozedurale Klangwelt für den WebAudio-Ambient-Soundtrack (M76).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AmbientMood {
    #[default]
    Peace,
    Exploration,
    War,
}

#[derive(Debug)]
pub struct AudioManager {
    pub muted: bool,
    pub ambient_enabled: bool,
    /// Master-Lautstärke (0.0..=1.0, persistiert im Browser-Storage, M103).
    pub master_volume: f32,
    pub current_mood: AmbientMood,
    #[cfg(target_arch = "wasm32")]
    ambient_ctx: Option<web_sys::AudioContext>,
}

impl Default for AudioManager {
    fn default() -> Self {
        let mut mgr = Self {
            muted: false,
            ambient_enabled: false,
            master_volume: 0.7,
            current_mood: AmbientMood::Peace,
            #[cfg(target_arch = "wasm32")]
            ambient_ctx: None,
        };
        mgr.load_persisted_settings();
        mgr
    }
}

impl AudioManager {
    /// Ermittelt die passende Soundtrack-Stimmung live aus dem Spielzustand (M76).
    #[must_use]
    pub fn mood_for_state(state: &GameState) -> AmbientMood {
        let in_war = state.active_tactical_combat.is_some()
            || state
                .relations
                .iter()
                .any(|r| r.stance == DiplomaticStance::War)
            || (state.crisis.spawned && !state.crisis.defeated)
            || (state.midgame_crisis.kind.is_some() && !state.midgame_crisis.defeated)
            || (state.precursor.awakened && !state.precursor.defeated);
        if in_war {
            return AmbientMood::War;
        }

        let total_sys = state.galaxy.systems.len().max(1);
        let exploring_galaxy = state.explored_systems.len() * 2 < total_sys;
        let fleets_moving = state.fleets.iter().any(|f| {
            f.owner == state.empire.id && matches!(f.status, FleetStatus::InTransit { .. })
        });
        let excavating = state
            .excavation_sites
            .iter()
            .any(|s| s.excavating && !s.completed);
        if exploring_galaxy || fleets_moving || excavating {
            AmbientMood::Exploration
        } else {
            AmbientMood::Peace
        }
    }

    pub fn play(&self, effect: SoundEffect) {
        if self.muted {
            return;
        }
        play_platform_sfx(effect);
    }

    /// Aktualisiert die Soundtrack-Stimmung und wechselt bei laufendem Ambient-Synth weich um (M76).
    pub fn set_mood(&mut self, mood: AmbientMood) {
        if self.current_mood == mood {
            return;
        }
        self.current_mood = mood;
        if self.ambient_enabled && !self.muted {
            self.stop_ambient_audio();
            self.start_ambient_audio();
        }
    }

    pub fn toggle_muted(&mut self) {
        self.muted = !self.muted;
        if self.muted {
            self.stop_ambient_audio();
        } else if self.ambient_enabled {
            self.start_ambient_audio();
        }
        self.persist_settings();
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.master_volume = volume.clamp(0.0, 1.0);
        self.persist_settings();
    }

    fn load_persisted_settings(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(win) = web_sys::window() {
                if let Ok(Some(ls)) = win.local_storage() {
                    if let Ok(Some(raw)) = ls.get_item("orion_4x_audio_v1") {
                        let parts: Vec<&str> = raw.split(',').collect();
                        if parts.len() == 3 {
                            self.muted = parts[0] == "1";
                            self.ambient_enabled = parts[1] == "1";
                            if let Ok(v) = parts[2].parse::<f32>() {
                                self.master_volume = v.clamp(0.0, 1.0);
                            }
                        }
                    }
                }
            }
        }
    }

    fn persist_settings(&self) {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(win) = web_sys::window() {
                if let Ok(Some(ls)) = win.local_storage() {
                    let data = format!(
                        "{},{},{:.2}",
                        u8::from(self.muted),
                        u8::from(self.ambient_enabled),
                        self.master_volume
                    );
                    let _ = ls.set_item("orion_4x_audio_v1", &data);
                }
            }
        }
    }

    pub fn toggle_ambient(&mut self) {
        self.ambient_enabled = !self.ambient_enabled;
        if self.ambient_enabled && !self.muted {
            self.start_ambient_audio();
        } else {
            self.stop_ambient_audio();
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn start_ambient_audio(&mut self) {
        use web_sys::{AudioContext, OscillatorType};

        if self.ambient_ctx.is_some() {
            return;
        }
        let Ok(ctx) = AudioContext::new() else {
            return;
        };
        let Ok(master_gain) = ctx.create_gain() else {
            return;
        };
        let now = ctx.current_time();
        let volume = match self.current_mood {
            AmbientMood::Peace => 0.020_f32,
            AmbientMood::Exploration => 0.022_f32,
            AmbientMood::War => 0.025_f32,
        };
        let _ = master_gain.gain().set_value_at_time(volume, now);
        let _ = master_gain.connect_with_audio_node(&ctx.destination());

        // Stimmungsabhängige prozedurale Sci-Fi-Akkorde (M76)
        let voices: [(f32, OscillatorType); 4] = match self.current_mood {
            AmbientMood::Peace => [
                (55.0_f32, OscillatorType::Sine),
                (82.41_f32, OscillatorType::Triangle),
                (110.0_f32, OscillatorType::Sine),
                (138.59_f32, OscillatorType::Sine),
            ],
            AmbientMood::Exploration => [
                (65.41_f32, OscillatorType::Sine),
                (98.0_f32, OscillatorType::Triangle),
                (146.83_f32, OscillatorType::Sine),
                (196.0_f32, OscillatorType::Sine),
            ],
            AmbientMood::War => [
                (49.0_f32, OscillatorType::Sawtooth),
                (73.42_f32, OscillatorType::Triangle),
                (87.31_f32, OscillatorType::Sine),
                (103.83_f32, OscillatorType::Sine),
            ],
        };

        for (freq, wave) in voices {
            if let Ok(osc) = ctx.create_oscillator() {
                osc.set_type(wave);
                let _ = osc.frequency().set_value_at_time(freq, now);
                let _ = osc.connect_with_audio_node(&master_gain);
                let _ = osc.start_with_when(now);
            }
        }
        self.ambient_ctx = Some(ctx);
    }

    #[cfg(target_arch = "wasm32")]
    fn stop_ambient_audio(&mut self) {
        if let Some(ctx) = self.ambient_ctx.take() {
            let _ = ctx.close();
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn start_ambient_audio(&mut self) {}

    #[cfg(not(target_arch = "wasm32"))]
    fn stop_ambient_audio(&mut self) {}
}

#[cfg(target_arch = "wasm32")]
fn play_platform_sfx(effect: SoundEffect) {
    use web_sys::{AudioContext, OscillatorType};

    let Ok(ctx) = AudioContext::new() else {
        return;
    };
    let Ok(osc) = ctx.create_oscillator() else {
        return;
    };
    let Ok(gain) = ctx.create_gain() else {
        return;
    };

    let now = ctx.current_time();
    let (wave, start_freq, end_freq, duration, volume) = match effect {
        SoundEffect::Click => (OscillatorType::Sine, 660.0_f32, 880.0_f32, 0.06_f64, 0.08_f32),
        SoundEffect::EndTurn => (
            OscillatorType::Triangle,
            440.0_f32,
            660.0_f32,
            0.14_f64,
            0.10_f32,
        ),
        SoundEffect::Laser => (
            OscillatorType::Sawtooth,
            920.0_f32,
            240.0_f32,
            0.16_f64,
            0.09_f32,
        ),
        SoundEffect::Torpedo => (
            OscillatorType::Sawtooth,
            220.0_f32,
            48.0_f32,
            0.28_f64,
            0.12_f32,
        ),
        SoundEffect::Alert => (
            OscillatorType::Square,
            520.0_f32,
            780.0_f32,
            0.18_f64,
            0.07_f32,
        ),
        SoundEffect::EventChime => (
            OscillatorType::Sine,
            523.25_f32,
            783.99_f32,
            0.22_f64,
            0.08_f32,
        ),
        SoundEffect::Discovery => (
            OscillatorType::Triangle,
            587.33_f32,
            1174.66_f32,
            0.20_f64,
            0.08_f32,
        ),
    };

    osc.set_type(wave);
    let _ = osc.frequency().set_value_at_time(start_freq, now);
    let _ = osc
        .frequency()
        .exponential_ramp_to_value_at_time(end_freq.max(20.0), now + duration);

    let _ = gain.gain().set_value_at_time(volume, now);
    let _ = gain
        .gain()
        .exponential_ramp_to_value_at_time(0.001, now + duration);

    let _ = osc.connect_with_audio_node(&gain);
    let _ = gain.connect_with_audio_node(&ctx.destination());
    let _ = osc.start_with_when(now);
    let _ = osc.stop_with_when(now + duration);
}

#[cfg(not(target_arch = "wasm32"))]
fn play_platform_sfx(_effect: SoundEffect) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_manager_toggles_mute_and_ambient_safely() {
        let mut audio = AudioManager::default();
        assert!(!audio.muted);
        assert!(!audio.ambient_enabled);
        assert_eq!(audio.current_mood, AmbientMood::Peace);

        audio.toggle_ambient();
        assert!(audio.ambient_enabled);
        audio.set_mood(AmbientMood::Exploration);
        assert_eq!(audio.current_mood, AmbientMood::Exploration);
        audio.set_mood(AmbientMood::War);
        assert_eq!(audio.current_mood, AmbientMood::War);

        audio.play(SoundEffect::Laser);
        audio.play(SoundEffect::Torpedo);
        audio.play(SoundEffect::EventChime);
        audio.play(SoundEffect::Discovery);

        let mut st = GameState::new(42);
        assert_eq!(AudioManager::mood_for_state(&st), AmbientMood::Exploration);
        st.crisis.spawned = true;
        assert_eq!(AudioManager::mood_for_state(&st), AmbientMood::War);

        audio.toggle_muted();
        assert!(audio.muted);
        audio.play(SoundEffect::Laser);
    }
}
