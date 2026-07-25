use web_sys::AudioContext;

/// Web Audio API procedural sound synthesizer engine.
pub struct SoundEngine {
    ctx: Option<AudioContext>,
    muted: bool,
}

impl SoundEngine {
    pub fn new() -> Self {
        Self {
            ctx: None,
            muted: false,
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

    /// Lazily initializes AudioContext upon first user interaction to comply with browser audio autostart policies.
    fn get_or_init_ctx(&mut self) -> Option<&AudioContext> {
        if self.ctx.is_none() {
            if let Ok(ctx) = AudioContext::new() {
                self.ctx = Some(ctx);
            }
        }
        self.ctx.as_ref()
    }
}

impl Default for SoundEngine {
    fn default() -> Self {
        Self::new()
    }
}
