pub const COLOR_BG: &str = "#0A0E17";
pub const COLOR_PANEL: &str = "#121826";
pub const COLOR_BORDER: &str = "#1E2D4A";
pub const COLOR_PRIMARY: &str = "#00F3FF";
pub const COLOR_GITHUB: &str = "#FF2A85";
pub const COLOR_CODEBERG: &str = "#FFB000";
pub const COLOR_ACCENT: &str = "#00FF99";
pub const COLOR_TEXT_MAIN: &str = "#E0F7FA";
pub const COLOR_TEXT_MUTED: &str = "#64748B";

pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn to_rgba_string(&self, alpha: f64) -> String {
        format!("rgba({}, {}, {}, {:.3})", self.r, self.g, self.b, alpha)
    }
}

pub const RGB_PRIMARY: Rgb = Rgb::new(0, 243, 255);
pub const RGB_BORDER: Rgb = Rgb::new(30, 45, 74);
pub const RGB_GITHUB: Rgb = Rgb::new(255, 42, 133);
pub const RGB_CODEBERG: Rgb = Rgb::new(255, 176, 0);
