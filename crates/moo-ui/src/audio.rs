/// Synthetisierte WebAudio-Soundeffekte & prozeduraler Weltraum-Ambient-Synth (M21/M44).
/// Auf nativen Builds (Tests/CLI) ein sauberer No-Op ohne OS-Audio-Abhängigkeiten.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEffect {
    Click,
    EndTurn,
    Laser,
    Alert,
}

#[derive(Debug, Default)]
pub struct AudioManager {
    pub muted: bool,
    pub ambient_enabled: bool,
    #[cfg(target_arch = "wasm32")]
    ambient_ctx: Option<web_sys::AudioContext>,
}

impl AudioManager {
    pub fn play(&self, effect: SoundEffect) {
        if self.muted {
            return;
        }
        play_platform_sfx(effect);
    }

    pub fn toggle_muted(&mut self) {
        self.muted = !self.muted;
        if self.muted {
            self.stop_ambient_audio();
        } else if self.ambient_enabled {
            self.start_ambient_audio();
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
        let _ = master_gain.gain().set_value_at_time(0.022_f32, now);
        let _ = master_gain.connect_with_audio_node(&ctx.destination());

        // Sanfter prozeduraler Sci-Fi-Weltraum-Akkord (A1 + E2 + A2)
        for (freq, wave) in [
            (55.0_f32, OscillatorType::Sine),
            (82.41_f32, OscillatorType::Triangle),
            (110.2_f32, OscillatorType::Sine),
        ] {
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
        SoundEffect::Alert => (
            OscillatorType::Square,
            520.0_f32,
            780.0_f32,
            0.18_f64,
            0.07_f32,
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
        audio.toggle_ambient();
        assert!(audio.ambient_enabled);
        audio.toggle_muted();
        assert!(audio.muted);
        audio.play(SoundEffect::Laser);
    }
}
