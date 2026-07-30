pub const COLOR_BG: &str = "#000000";
pub const COLOR_PANEL: &str = "#0B0E14";
pub const COLOR_BORDER: &str = "#262930";
pub const COLOR_PRIMARY: &str = "#FF6600"; // Safety Orange
pub const COLOR_GITHUB: &str = "#FF6600";  // Safety Orange
pub const COLOR_CODEBERG: &str = "#3A90FF"; // Codeberg Blue
pub const COLOR_ACCENT: &str = "#FF6600";
pub const COLOR_CHERRY: &str = "#FFA7C4";
pub const COLOR_TEXT_MAIN: &str = "#D1D5DB"; // Light Gray Monospace
pub const COLOR_TEXT_MUTED: &str = "#6B7280"; // Muted Steel

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemePreset {
    SynthwaveSunset,
    TokyoNight,
    DraculaDusk,
    AmberTerminal,
    MatrixStream,
}

impl ThemePreset {
    pub fn label(&self) -> &'static str {
        match self {
            ThemePreset::SynthwaveSunset => "SYNTHWAVE SUNSET",
            ThemePreset::TokyoNight => "TOKYO NIGHT",
            ThemePreset::DraculaDusk => "DRACULA DUSK",
            ThemePreset::AmberTerminal => "AMBER CRT",
            ThemePreset::MatrixStream => "MATRIX STREAM",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            ThemePreset::SynthwaveSunset => ThemePreset::TokyoNight,
            ThemePreset::TokyoNight => ThemePreset::DraculaDusk,
            ThemePreset::DraculaDusk => ThemePreset::AmberTerminal,
            ThemePreset::AmberTerminal => ThemePreset::MatrixStream,
            ThemePreset::MatrixStream => ThemePreset::SynthwaveSunset,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ThemePalette {
    pub name: &'static str,
    pub primary: &'static str,
    pub secondary: &'static str,
    pub accent: &'static str,
    pub background: &'static str,
    pub panel_bg: &'static str,
    pub border: &'static str,
    pub text_main: &'static str,
    pub text_muted: &'static str,
    pub scanline: &'static str,
    pub grid_line: &'static str,
    pub primary_rgb: Rgb,
    pub border_rgb: Rgb,
}

#[derive(Debug, Clone, Copy)]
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

impl ThemePalette {
    pub fn get(preset: ThemePreset) -> Self {
        match preset {
            ThemePreset::SynthwaveSunset => Self::synthwave_sunset(),
            ThemePreset::TokyoNight => Self::tokyo_night(),
            ThemePreset::DraculaDusk => Self::dracula_dusk(),
            ThemePreset::AmberTerminal => Self::amber_terminal(),
            ThemePreset::MatrixStream => Self::matrix_stream(),
        }
    }

    pub fn synthwave_sunset() -> Self {
        Self {
            name: "SYNTHWAVE SUNSET",
            primary: "#FF6600",
            secondary: "#FF007F",
            accent: "#00F0FF",
            background: "#06070C",
            panel_bg: "#0E1018",
            border: "#25293A",
            text_main: "#F8FAFC",
            text_muted: "#94A3B8",
            scanline: "rgba(255, 102, 0, 0.03)",
            grid_line: "rgba(255, 0, 127, 0.06)",
            primary_rgb: Rgb::new(255, 102, 0),
            border_rgb: Rgb::new(37, 41, 58),
        }
    }

    pub fn tokyo_night() -> Self {
        Self {
            name: "TOKYO NIGHT",
            primary: "#7AA2F7",
            secondary: "#BB9AF7",
            accent: "#7DCFFF",
            background: "#1A1B26",
            panel_bg: "#24283B",
            border: "#3B4261",
            text_main: "#C0CAF5",
            text_muted: "#9AA5CE",
            scanline: "rgba(122, 162, 247, 0.03)",
            grid_line: "rgba(187, 154, 247, 0.06)",
            primary_rgb: Rgb::new(122, 162, 247),
            border_rgb: Rgb::new(59, 66, 97),
        }
    }

    pub fn dracula_dusk() -> Self {
        Self {
            name: "DRACULA DUSK",
            primary: "#BD93F9",
            secondary: "#FF79C6",
            accent: "#8BE9FD",
            background: "#1E1F29",
            panel_bg: "#282A36",
            border: "#44475A",
            text_main: "#F8F8F2",
            text_muted: "#A0B0E0",
            scanline: "rgba(189, 147, 249, 0.03)",
            grid_line: "rgba(255, 121, 198, 0.06)",
            primary_rgb: Rgb::new(189, 147, 249),
            border_rgb: Rgb::new(68, 71, 90),
        }
    }

    pub fn amber_terminal() -> Self {
        Self {
            name: "AMBER CRT",
            primary: "#FFB000",
            secondary: "#FFCC00",
            accent: "#FFA000",
            background: "#080705",
            panel_bg: "#14120E",
            border: "#3B2B0A",
            text_main: "#FFD000",
            text_muted: "#C49200",
            scanline: "rgba(255, 176, 0, 0.04)",
            grid_line: "rgba(255, 176, 0, 0.07)",
            primary_rgb: Rgb::new(255, 176, 0),
            border_rgb: Rgb::new(59, 43, 10),
        }
    }

    pub fn matrix_stream() -> Self {
        Self {
            name: "MATRIX STREAM",
            primary: "#00FF66",
            secondary: "#00FFAD",
            accent: "#00CC44",
            background: "#05100A",
            panel_bg: "#0A1C12",
            border: "#143D28",
            text_main: "#66FF99",
            text_muted: "#2B9E5E",
            scanline: "rgba(0, 255, 102, 0.03)",
            grid_line: "rgba(0, 255, 173, 0.06)",
            primary_rgb: Rgb::new(0, 255, 102),
            border_rgb: Rgb::new(20, 61, 40),
        }
    }
}
