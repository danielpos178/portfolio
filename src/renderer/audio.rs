use web_sys::{AudioContext, OscillatorType};

/// Web Audio API procedural sound synthesizer engine.
pub struct SoundEngine {
    ctx: Option<AudioContext>,
    muted: bool,
    is_hovering: bool,
}

impl SoundEngine {
    pub fn new() -> Self {
        Self {
            ctx: None,
            muted: false,
            is_hovering: false,
        }
    }

    pub fn is_muted(&self) -> bool {
        self.muted
    }

    pub fn set_muted(&mut self, muted: bool) {
        self.muted = muted;
    }

    pub fn toggle_mute(&mut self) -> bool {
        self.muted = !self.muted;
        self.muted
    }

    pub fn is_hovering(&self) -> bool {
        self.is_hovering
    }

    pub fn set_hovering(&mut self, hovering: bool) {
        self.is_hovering = hovering;
    }

    /// Lazily initializes AudioContext upon first user interaction to comply with browser audio autostart policies.
    fn get_or_init_ctx(&mut self) -> Option<&AudioContext> {
        if self.ctx.is_none() {
            if let Ok(ctx) = AudioContext::new() {
                self.ctx = Some(ctx);
            }
        }
        self.ctx.as_ref()
    }

    /// Helper routine to synthesize a frequency tone with an exponential decay volume envelope.
    fn play_tone(&mut self, freq: f32, duration_secs: f64, wave_type: OscillatorType, volume: f32) {
        if self.muted || !self.is_hovering {
            return;
        }

        let ctx = match self.get_or_init_ctx() {
            Some(c) => c,
            None => return,
        };

        if ctx.state() == web_sys::AudioContextState::Suspended {
            let _ = ctx.resume();
        }

        let now = ctx.current_time();
        if let (Ok(osc), Ok(gain)) = (ctx.create_oscillator(), ctx.create_gain()) {
            osc.set_type(wave_type);
            osc.frequency().set_value(freq);
            gain.gain().set_value(volume);

            if osc.connect_with_audio_node(&gain).is_ok() && gain.connect_with_audio_node(&ctx.destination()).is_ok() {
                let end_time = now + duration_secs;
                let _ = gain.gain().exponential_ramp_to_value_at_time(0.0001, end_time);
                let _ = osc.start_with_when(now);
                let _ = osc.stop_with_when(end_time + 0.02);
            }
        }
    }

    /// Plays a subtle high-frequency sine blip when hovering over a project card.
    pub fn play_card_hover(&mut self) {
        self.play_tone(680.0, 0.045, OscillatorType::Sine, 0.08);
    }

    /// Plays a bright retro click confirmation chime.
    pub fn play_click_sound(&mut self) {
        self.play_tone(523.25, 0.04, OscillatorType::Triangle, 0.12);
        self.play_tone(659.25, 0.06, OscillatorType::Triangle, 0.10);
    }

    /// Plays a synth sweep effect when opening the README modal overlay.
    pub fn play_modal_open_sound(&mut self) {
        self.play_tone(180.0, 0.08, OscillatorType::Sawtooth, 0.08);
        self.play_tone(360.0, 0.10, OscillatorType::Sine, 0.10);
    }

    /// Plays a descending retro synth pop when closing the modal.
    pub fn play_modal_close_sound(&mut self) {
        self.play_tone(320.0, 0.05, OscillatorType::Triangle, 0.10);
        self.play_tone(160.0, 0.07, OscillatorType::Square, 0.06);
    }

    /// Plays a crisp high-frequency chime when switching filter tabs.
    pub fn play_tab_switch(&mut self) {
        self.play_tone(880.0, 0.035, OscillatorType::Triangle, 0.09);
    }

    /// Plays a soft periodic synthwave ambient arpeggio note (E minor pentatonic).
    pub fn tick_ambient_arpeggio(&mut self, frame_count: u64) {
        if self.muted || !self.is_hovering {
            return;
        }

        // Trigger note every 180 frame ticks (~3 seconds at 60 FPS)
        if frame_count % 180 == 0 {
            let notes = [329.63, 392.00, 440.00, 493.88, 587.33, 659.25];
            let index = ((frame_count / 180) as usize) % notes.len();
            let note_freq = notes[index];
            self.play_tone(note_freq, 0.25, OscillatorType::Sine, 0.035);
        }
    }
}

impl Default for SoundEngine {
    fn default() -> Self {
        Self::new()
    }
}
