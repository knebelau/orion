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
    ambient: Option<AmbientEngine>,
}

/// Akkordfolge, Melodie-Skala und Klangfarbe einer Stimmung (alle Frequenzen in Hz).
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
struct MoodSpec {
    chords: &'static [[f32; 3]],
    scale: &'static [f32],
    /// Dauer eines Akkords in Sekunden.
    chord_len: f64,
    /// Basis-Grenzfrequenz des Tiefpassfilters.
    cutoff: f32,
    /// Anzahl der Glitzer-Töne pro Akkord.
    sparkles: u32,
    /// Dezenter rhythmischer Puls (nur Krieg).
    pulse: bool,
}

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const PEACE_SPEC: MoodSpec = MoodSpec {
    chords: &[
        [220.0, 277.18, 329.63],
        [196.0, 246.94, 293.66],
        [174.61, 220.0, 261.63],
        [164.81, 207.65, 246.94],
    ],
    scale: &[440.0, 493.88, 554.37, 659.25, 739.99, 880.0, 987.77, 1108.73],
    chord_len: 9.0,
    cutoff: 1300.0,
    sparkles: 3,
    pulse: false,
};

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const EXPLORATION_SPEC: MoodSpec = MoodSpec {
    chords: &[
        [146.83, 220.0, 261.63],
        [130.81, 196.0, 246.94],
        [174.61, 220.0, 261.63],
        [196.0, 246.94, 293.66],
    ],
    scale: &[587.33, 659.25, 783.99, 880.0, 1046.5, 1174.66, 1318.51],
    chord_len: 7.5,
    cutoff: 1700.0,
    sparkles: 5,
    pulse: false,
};

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
const WAR_SPEC: MoodSpec = MoodSpec {
    chords: &[
        [164.81, 196.0, 246.94],
        [174.61, 220.0, 261.63],
        [164.81, 196.0, 246.94],
        [146.83, 174.61, 220.0],
    ],
    scale: &[329.63, 349.23, 392.0, 493.88, 523.25, 659.25],
    chord_len: 6.0,
    cutoff: 950.0,
    sparkles: 2,
    pulse: true,
};

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
impl AmbientMood {
    fn spec(self) -> &'static MoodSpec {
        match self {
            Self::Peace => &PEACE_SPEC,
            Self::Exploration => &EXPLORATION_SPEC,
            Self::War => &WAR_SPEC,
        }
    }
}

/// Laufender generativer WebAudio-Graph: Stimmen → Bus → (Echo) → Tiefpass → Master → Ausgang.
#[cfg(target_arch = "wasm32")]
#[derive(Debug)]
struct AmbientEngine {
    ctx: web_sys::AudioContext,
    master: web_sys::GainNode,
    bus: web_sys::GainNode,
    filter: web_sys::BiquadFilterNode,
    next_time: f64,
    step: usize,
    rng: u32,
}

/// Ambient-Lautstärke relativ zur Master-Lautstärke (Soundtrack bleibt unter den Effekten).
#[cfg(target_arch = "wasm32")]
const AMBIENT_LEVEL: f32 = 0.45;
/// Wie weit im Voraus (Sekunden) Akkorde eingeplant werden.
#[cfg(target_arch = "wasm32")]
const AMBIENT_LOOKAHEAD: f64 = 4.0;

impl Default for AudioManager {
    fn default() -> Self {
        let mut mgr = Self {
            muted: false,
            ambient_enabled: false,
            master_volume: 0.7,
            current_mood: AmbientMood::Peace,
            #[cfg(target_arch = "wasm32")]
            ambient: None,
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

    /// Aktualisiert die Soundtrack-Stimmung. Der laufende Synth wechselt ab dem nächsten Akkord
    /// weich in die neue Akkordfolge über (kein harter Neustart).
    pub fn set_mood(&mut self, mood: AmbientMood) {
        self.current_mood = mood;
    }

    /// `true`, solange der Ambient-Soundtrack aktiv läuft (UI muss dann regelmäßig `tick_ambient` aufrufen).
    #[must_use]
    pub fn ambient_active(&self) -> bool {
        self.ambient_enabled && !self.muted
    }

    /// Plant die nächsten Akkorde & Melodietöne vor. Wird einmal pro UI-Frame aufgerufen.
    pub fn tick_ambient(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            let mood = self.current_mood;
            if let Some(engine) = self.ambient.as_mut() {
                engine.schedule_ahead(mood);
            }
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
        #[cfg(target_arch = "wasm32")]
        if let Some(engine) = self.ambient.as_ref() {
            let now = engine.ctx.current_time();
            let _ = engine
                .master
                .gain()
                .set_target_at_time(AMBIENT_LEVEL * self.master_volume, now, 0.1);
        }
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
        if self.ambient.is_some() {
            return;
        }
        if let Some(mut engine) = AmbientEngine::new(self.master_volume) {
            engine.schedule_ahead(self.current_mood);
            self.ambient = Some(engine);
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn stop_ambient_audio(&mut self) {
        if let Some(engine) = self.ambient.take() {
            let _ = engine.ctx.close();
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn start_ambient_audio(&mut self) {}

    #[cfg(not(target_arch = "wasm32"))]
    fn stop_ambient_audio(&mut self) {}
}

#[cfg(target_arch = "wasm32")]
impl AmbientEngine {
    fn new(master_volume: f32) -> Option<Self> {
        use web_sys::{AudioContext, BiquadFilterType, OscillatorType};

        let ctx = AudioContext::new().ok()?;
        let now = ctx.current_time();

        let master = ctx.create_gain().ok()?;
        let _ = master.gain().set_value_at_time(0.0, now);
        let _ = master
            .gain()
            .linear_ramp_to_value_at_time(AMBIENT_LEVEL * master_volume, now + 3.0);
        master.connect_with_audio_node(&ctx.destination()).ok()?;

        // Warmer Tiefpass, dessen Grenzfrequenz langsam per LFO "atmet".
        let filter = ctx.create_biquad_filter().ok()?;
        filter.set_type(BiquadFilterType::Lowpass);
        let _ = filter.frequency().set_value_at_time(1300.0, now);
        let _ = filter.q().set_value_at_time(0.7, now);
        filter.connect_with_audio_node(&master).ok()?;

        if let (Ok(lfo), Ok(lfo_depth)) = (ctx.create_oscillator(), ctx.create_gain()) {
            lfo.set_type(OscillatorType::Sine);
            let _ = lfo.frequency().set_value_at_time(0.045, now);
            let _ = lfo_depth.gain().set_value_at_time(450.0, now);
            let _ = lfo.connect_with_audio_node(&lfo_depth);
            let _ = lfo_depth.connect_with_audio_param(&filter.frequency());
            let _ = lfo.start_with_when(now);
        }

        // Sammel-Bus aller Stimmen: trocken in den Filter + Rückkopplungs-Echo für Weite.
        let bus = ctx.create_gain().ok()?;
        let _ = bus.gain().set_value_at_time(1.0, now);
        bus.connect_with_audio_node(&filter).ok()?;

        if let (Ok(delay), Ok(feedback), Ok(wet)) = (
            ctx.create_delay_with_max_delay_time(2.0),
            ctx.create_gain(),
            ctx.create_gain(),
        ) {
            let _ = delay.delay_time().set_value_at_time(0.62, now);
            let _ = feedback.gain().set_value_at_time(0.42, now);
            let _ = wet.gain().set_value_at_time(0.38, now);
            let _ = bus.connect_with_audio_node(&delay);
            let _ = delay.connect_with_audio_node(&feedback);
            let _ = feedback.connect_with_audio_node(&delay);
            let _ = delay.connect_with_audio_node(&wet);
            let _ = wet.connect_with_audio_node(&filter);
        }

        Some(Self {
            ctx,
            master,
            bus,
            filter,
            next_time: now + 0.2,
            step: 0,
            rng: 0x9E37_79B9,
        })
    }

    fn next_rand(&mut self) -> f32 {
        // xorshift32 – reine Klang-Variation, keine Spiellogik.
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    fn schedule_ahead(&mut self, mood: AmbientMood) {
        let now = self.ctx.current_time();
        // Nach langer Pause (z. B. Hintergrund-Tab) nicht alles nachholen.
        if self.next_time < now {
            self.next_time = now + 0.1;
        }
        while self.next_time < now + AMBIENT_LOOKAHEAD {
            let spec = mood.spec();
            let t = self.next_time;
            let chord = spec.chords[self.step % spec.chords.len()];
            let _ = self
                .filter
                .frequency()
                .set_target_at_time(spec.cutoff, t, 2.0);
            self.schedule_chord(t, spec, chord);
            self.schedule_sparkles(t, spec);
            if spec.pulse {
                self.schedule_pulse(t, spec, chord[0] * 0.5);
            }
            self.next_time += spec.chord_len;
            self.step += 1;
        }
    }

    /// Weicher Pad-Akkord mit langsamem Ein-/Ausblenden und Überlappung zum nächsten Akkord.
    fn schedule_chord(&mut self, t: f64, spec: &MoodSpec, chord: [f32; 3]) {
        use web_sys::OscillatorType;

        let attack = spec.chord_len * 0.4;
        let end = t + spec.chord_len * 1.45;
        self.envelope_voice(chord[0] * 0.5, OscillatorType::Sine, 0.0, t, attack, end, 0.07);
        for (i, &freq) in chord.iter().enumerate() {
            let detune = if i % 2 == 0 { 6.0 } else { -6.0 };
            self.envelope_voice(freq, OscillatorType::Sine, detune, t, attack, end, 0.035);
            self.envelope_voice(freq, OscillatorType::Triangle, -detune, t, attack, end, 0.018);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn envelope_voice(
        &self,
        freq: f32,
        wave: web_sys::OscillatorType,
        detune: f32,
        start: f64,
        attack: f64,
        end: f64,
        peak: f32,
    ) {
        let (Ok(osc), Ok(gain)) = (self.ctx.create_oscillator(), self.ctx.create_gain()) else {
            return;
        };
        osc.set_type(wave);
        let _ = osc.frequency().set_value_at_time(freq, start);
        let _ = osc.detune().set_value_at_time(detune, start);
        let g = gain.gain();
        let _ = g.set_value_at_time(0.0, start);
        let _ = g.linear_ramp_to_value_at_time(peak, start + attack);
        let _ = g.set_value_at_time(peak, end - attack);
        let _ = g.linear_ramp_to_value_at_time(0.0, end);
        let _ = osc.connect_with_audio_node(&gain);
        let _ = gain.connect_with_audio_node(&self.bus);
        let _ = osc.start_with_when(start);
        let _ = osc.stop_with_when(end + 0.05);
    }

    /// Zufällige, glöckchenartige Melodietöne aus der Stimmungs-Skala (mit Echo).
    fn schedule_sparkles(&mut self, t: f64, spec: &MoodSpec) {
        use web_sys::OscillatorType;

        for _ in 0..spec.sparkles {
            let offset = f64::from(self.next_rand()) * spec.chord_len * 0.9;
            let idx = (self.next_rand() * spec.scale.len() as f32) as usize % spec.scale.len();
            let freq = spec.scale[idx];
            let start = t + offset;
            let decay = 2.2 + f64::from(self.next_rand()) * 1.5;
            let (Ok(osc), Ok(gain)) = (self.ctx.create_oscillator(), self.ctx.create_gain())
            else {
                continue;
            };
            osc.set_type(OscillatorType::Sine);
            let _ = osc.frequency().set_value_at_time(freq, start);
            let g = gain.gain();
            let _ = g.set_value_at_time(0.0001, start);
            let _ = g.exponential_ramp_to_value_at_time(0.045, start + 0.015);
            let _ = g.exponential_ramp_to_value_at_time(0.0001, start + decay);
            let _ = osc.connect_with_audio_node(&gain);
            let _ = gain.connect_with_audio_node(&self.bus);
            let _ = osc.start_with_when(start);
            let _ = osc.stop_with_when(start + decay + 0.05);
        }
    }

    /// Leiser, tiefer Herzschlag-Puls für Kriegs-Stimmung.
    fn schedule_pulse(&mut self, t: f64, spec: &MoodSpec, freq: f32) {
        use web_sys::OscillatorType;

        let beats = (spec.chord_len / 0.75) as u32;
        for i in 0..beats {
            let start = t + f64::from(i) * 0.75;
            let (Ok(osc), Ok(gain)) = (self.ctx.create_oscillator(), self.ctx.create_gain())
            else {
                continue;
            };
            osc.set_type(OscillatorType::Sine);
            let _ = osc.frequency().set_value_at_time(freq * 1.6, start);
            let _ = osc
                .frequency()
                .exponential_ramp_to_value_at_time(freq, start + 0.12);
            let g = gain.gain();
            let accent = if i % 4 == 0 { 0.09 } else { 0.05 };
            let _ = g.set_value_at_time(0.0001, start);
            let _ = g.exponential_ramp_to_value_at_time(accent, start + 0.01);
            let _ = g.exponential_ramp_to_value_at_time(0.0001, start + 0.35);
            let _ = osc.connect_with_audio_node(&gain);
            let _ = gain.connect_with_audio_node(&self.bus);
            let _ = osc.start_with_when(start);
            let _ = osc.stop_with_when(start + 0.4);
        }
    }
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

#[cfg(test)]
mod ambient_tests {
    use super::*;

    #[test]
    fn every_mood_has_musical_chords_and_scale_above_drone_range() {
        for mood in [AmbientMood::Peace, AmbientMood::Exploration, AmbientMood::War] {
            let spec = mood.spec();
            assert!(spec.chords.len() >= 4, "Akkordfolge braucht Variation");
            assert!(spec.scale.len() >= 5);
            assert!(spec.chord_len >= 4.0 && spec.cutoff > 500.0);
            assert!(spec.sparkles > 0);
            // Keine reinen Sub-Bass-Brummtöne mehr: Akkordtöne liegen im hörbaren Mitteltonbereich.
            for chord in spec.chords {
                assert!(chord.iter().all(|&f| (120.0..=500.0).contains(&f)));
            }
            assert!(spec.scale.iter().all(|&f| f >= 300.0));
        }
        const { assert!(WAR_SPEC.pulse && !PEACE_SPEC.pulse) };
    }
}
