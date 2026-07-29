use crate::data::models::{PortfolioData, Repository};
use crate::renderer::audio::SoundEngine;

pub struct AppState {
    pub frame_count: u64,
    pub mouse_x: f64,
    pub mouse_y: f64,
    pub viewport_width: f64,
    pub viewport_height: f64,
    pub scroll_y: f64,
    pub target_scroll_y: f64,
    pub max_scroll_y: f64,
    pub hovered_card_index: Option<usize>,
    pub data: Option<PortfolioData>,
    pub active_filter: FilterTab,

    // Live Search, Language Filter & Sort Mode State
    pub search_query: String,
    pub is_search_focused: bool,
    pub selected_language: Option<String>,
    pub sort_mode: SortMode,
    pub is_sort_menu_open: bool,

    // Skill Matrix State
    pub hovered_skill: Option<String>,
    pub selected_skill: Option<String>,

    // Interactive Pixel Workstation State
    pub ambient_light_mode: AmbientLightingMode,
    pub monitor_screen_mode: MonitorScreenMode,
    pub vinyl_audio_track: VinylAudioTrack,
    pub is_desk_lamp_on: bool,
    pub is_neon_sign_on: bool,
    pub cat_purr_ticks: u32,
    pub cat_ear_wiggle_ticks: u32,
    pub sakura_petals: Vec<SakuraPetal>,
    pub steam_particles: Vec<SteamParticle>,
    pub hovered_pixel_prop: Option<&'static str>,
    pub prop_tooltip_pos: (f64, f64),

    // Web Audio Engine State
    pub sound_engine: SoundEngine,

    // README Modal Pop-Up State
    pub active_modal_repo: Option<Repository>,
    pub modal_scroll_y: f64,
    pub modal_max_scroll_y: f64,
    pub modal_is_loading: bool,
    pub modal_readme_content: Option<Result<String, String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterTab {
    All,
    GitHub,
    Codeberg,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortMode {
    StarsDesc,
    UpdatedDesc,
    NameAsc,
    ForksDesc,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AmbientLightingMode {
    Day,
    Dusk,
    Night,
    Synthwave,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonitorScreenMode {
    MatrixCode,
    TerminalBuild,
    RetroWaveform,
    GlitchArt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VinylAudioTrack {
    Off,
    LofiBeats,
    SynthWaveCycle,
    ChiptuneRetro,
}

#[derive(Debug, Clone)]
pub struct SakuraPetal {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    pub size: f64,
    pub rotation: f64,
    pub rot_speed: f64,
    pub opacity: f64,
}

#[derive(Debug, Clone)]
pub struct SteamParticle {
    pub x: f64,
    pub y: f64,
    pub vy: f64,
    pub size: f64,
    pub opacity: f64,
    pub life: f64,
}

#[derive(Debug, Clone)]
pub struct SkillItem {
    pub name: &'static str,
    pub category: &'static str,
    pub level_pct: u32,
    pub icon_tag: &'static str,
    pub keywords: &'static [&'static str],
}

impl AppState {
    pub fn new(width: f64, height: f64) -> Self {
        Self {
            frame_count: 0,
            mouse_x: width / 2.0,
            mouse_y: height / 2.0,
            viewport_width: width,
            viewport_height: height,
            scroll_y: 0.0,
            target_scroll_y: 0.0,
            max_scroll_y: 1000.0,
            hovered_card_index: None,
            data: None,
            active_filter: FilterTab::All,
            search_query: String::new(),
            is_search_focused: false,
            selected_language: None,
            sort_mode: SortMode::StarsDesc,
            is_sort_menu_open: false,
            hovered_skill: None,
            selected_skill: None,
            ambient_light_mode: AmbientLightingMode::Synthwave,
            monitor_screen_mode: MonitorScreenMode::MatrixCode,
            vinyl_audio_track: VinylAudioTrack::Off,
            is_desk_lamp_on: true,
            is_neon_sign_on: true,
            cat_purr_ticks: 0,
            cat_ear_wiggle_ticks: 0,
            sakura_petals: Vec::new(),
            steam_particles: Vec::new(),
            hovered_pixel_prop: None,
            prop_tooltip_pos: (0.0, 0.0),
            sound_engine: SoundEngine::new(),
            active_modal_repo: None,
            modal_scroll_y: 0.0,
            modal_max_scroll_y: 0.0,
            modal_is_loading: false,
            modal_readme_content: None,
        }
    }

    pub fn update(&mut self) {
        self.frame_count = self.frame_count.wrapping_add(1);

        let delta = self.target_scroll_y - self.scroll_y;
        if delta.abs() > 0.1 {
            self.scroll_y += delta * 0.15;
        } else {
            self.scroll_y = self.target_scroll_y;
        }

        if self.cat_purr_ticks > 0 {
            self.cat_purr_ticks -= 1;
        }
        if self.cat_ear_wiggle_ticks > 0 {
            self.cat_ear_wiggle_ticks -= 1;
        }
    }

    pub fn scroll_by(&mut self, delta_y: f64) {
        if self.active_modal_repo.is_some() {
            self.modal_scroll_y = (self.modal_scroll_y + delta_y).clamp(0.0, self.modal_max_scroll_y);
        } else {
            self.target_scroll_y = (self.target_scroll_y + delta_y).clamp(0.0, self.max_scroll_y);
        }
    }

    pub fn open_modal(&mut self, repo: Repository) {
        self.active_modal_repo = Some(repo);
        self.modal_scroll_y = 0.0;
        self.modal_max_scroll_y = 0.0;
        self.modal_is_loading = true;
        self.modal_readme_content = None;
    }

    pub fn close_modal(&mut self) {
        self.active_modal_repo = None;
        self.modal_scroll_y = 0.0;
        self.modal_max_scroll_y = 0.0;
        self.modal_is_loading = false;
        self.modal_readme_content = None;
    }

    pub fn toggle_audio(&mut self) -> bool {
        self.sound_engine.toggle_mute()
    }

    pub fn is_audio_muted(&self) -> bool {
        self.sound_engine.is_muted()
    }

    pub fn push_search_char(&mut self, ch: char) {
        if self.search_query.len() < 50 {
            self.search_query.push(ch);
        }
    }

    pub fn pop_search_char(&mut self) {
        self.search_query.pop();
    }

    pub fn clear_search_query(&mut self) {
        self.search_query.clear();
    }

    pub fn set_search_focused(&mut self, focused: bool) {
        self.is_search_focused = focused;
    }

    pub fn select_language(&mut self, lang: Option<String>) {
        self.selected_language = lang;
    }

    pub fn toggle_language(&mut self, lang: &str) {
        if self.selected_language.as_deref() == Some(lang) {
            self.selected_language = None;
        } else {
            self.selected_language = Some(lang.to_string());
        }
    }

    pub fn cycle_sort_mode(&mut self) {
        self.sort_mode = match self.sort_mode {
            SortMode::StarsDesc => SortMode::UpdatedDesc,
            SortMode::UpdatedDesc => SortMode::NameAsc,
            SortMode::NameAsc => SortMode::ForksDesc,
            SortMode::ForksDesc => SortMode::StarsDesc,
        };
    }

    pub fn sort_mode_label(&self) -> &'static str {
        match self.sort_mode {
            SortMode::StarsDesc => "STARS",
            SortMode::UpdatedDesc => "UPDATED",
            SortMode::NameAsc => "NAME",
            SortMode::ForksDesc => "FORKS",
        }
    }

    pub fn toggle_skill(&mut self, skill_name: &str) {
        if self.selected_skill.as_deref() == Some(skill_name) {
            self.selected_skill = None;
        } else {
            self.selected_skill = Some(skill_name.to_string());
        }
    }

    pub fn clear_skill_filter(&mut self) {
        self.selected_skill = None;
    }

    pub fn cycle_ambient_light_mode(&mut self) {
        self.ambient_light_mode = match self.ambient_light_mode {
            AmbientLightingMode::Day => AmbientLightingMode::Dusk,
            AmbientLightingMode::Dusk => AmbientLightingMode::Night,
            AmbientLightingMode::Night => AmbientLightingMode::Synthwave,
            AmbientLightingMode::Synthwave => AmbientLightingMode::Day,
        };
    }

    pub fn cycle_monitor_screen_mode(&mut self) {
        self.monitor_screen_mode = match self.monitor_screen_mode {
            MonitorScreenMode::MatrixCode => MonitorScreenMode::TerminalBuild,
            MonitorScreenMode::TerminalBuild => MonitorScreenMode::RetroWaveform,
            MonitorScreenMode::RetroWaveform => MonitorScreenMode::GlitchArt,
            MonitorScreenMode::GlitchArt => MonitorScreenMode::MatrixCode,
        };
    }

    pub fn cycle_vinyl_track(&mut self) {
        self.vinyl_audio_track = match self.vinyl_audio_track {
            VinylAudioTrack::Off => VinylAudioTrack::LofiBeats,
            VinylAudioTrack::LofiBeats => VinylAudioTrack::SynthWaveCycle,
            VinylAudioTrack::SynthWaveCycle => VinylAudioTrack::ChiptuneRetro,
            VinylAudioTrack::ChiptuneRetro => VinylAudioTrack::Off,
        };
    }

    pub fn toggle_desk_lamp(&mut self) {
        self.is_desk_lamp_on = !self.is_desk_lamp_on;
    }

    pub fn toggle_neon_sign(&mut self) {
        self.is_neon_sign_on = !self.is_neon_sign_on;
    }

    pub fn pet_cat(&mut self) {
        self.cat_purr_ticks = 90;
        self.cat_ear_wiggle_ticks = 45;
    }

    /// Checks if a repository matches a skill based on language, name, or description keywords.
    pub fn repo_matches_skill(&self, repo: &Repository, skill_name: &str) -> bool {
        let skills = Self::get_skills();
        let Some(skill) = skills.iter().find(|s| s.name == skill_name) else {
            return false;
        };

        let lang = repo.language.as_deref().unwrap_or("").to_lowercase();
        let name = repo.name.to_lowercase();
        let desc = repo.description.as_deref().unwrap_or("").to_lowercase();

        for &kw in skill.keywords {
            let kw_lower = kw.to_lowercase();
            if lang.contains(&kw_lower) || name.contains(&kw_lower) || desc.contains(&kw_lower) {
                return true;
            }
        }
        false
    }

    /// Evaluates platform, language, and search query filters, then applies current sort ordering.
    pub fn get_filtered_and_sorted_repos(&self) -> Vec<&Repository> {
        let Some(ref data) = self.data else {
            return Vec::new();
        };

        let query = self.search_query.trim().to_lowercase();

        let mut repos: Vec<_> = data
            .repos
            .iter()
            .filter(|r| match self.active_filter {
                FilterTab::All => true,
                FilterTab::GitHub => r.platform == crate::data::models::Platform::GitHub,
                FilterTab::Codeberg => r.platform == crate::data::models::Platform::Codeberg,
            })
            .filter(|r| match self.selected_language.as_deref() {
                Some(lang) => r.language.as_deref() == Some(lang),
                None => true,
            })
            .filter(|r| match self.selected_skill.as_deref() {
                Some(skill_name) => self.repo_matches_skill(r, skill_name),
                None => true,
            })
            .filter(|r| {
                if query.is_empty() {
                    return true;
                }
                let name_match = r.name.to_lowercase().contains(&query);
                let desc_match = r
                    .description
                    .as_deref()
                    .unwrap_or("")
                    .to_lowercase()
                    .contains(&query);
                name_match || desc_match
            })
            .collect();

        match self.sort_mode {
            SortMode::StarsDesc => repos.sort_by(|a, b| b.stars.cmp(&a.stars)),
            SortMode::UpdatedDesc => repos.sort_by(|a, b| {
                b.updated_at
                    .as_deref()
                    .unwrap_or("")
                    .cmp(a.updated_at.as_deref().unwrap_or(""))
            }),
            SortMode::NameAsc => repos.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
            SortMode::ForksDesc => repos.sort_by(|a, b| b.forks.cmp(&a.forks)),
        }

        repos
    }

    /// Collects unique programming languages present in the current dataset with project counts.
    pub fn get_available_languages(&self) -> Vec<(String, usize)> {
        let Some(ref data) = self.data else {
            return Vec::new();
        };

        use std::collections::BTreeMap;
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();

        for repo in &data.repos {
            match self.active_filter {
                FilterTab::All => {}
                FilterTab::GitHub if repo.platform != crate::data::models::Platform::GitHub => continue,
                FilterTab::Codeberg if repo.platform != crate::data::models::Platform::Codeberg => continue,
                _ => {}
            }
            if let Some(ref lang) = repo.language {
                if !lang.trim().is_empty() {
                    *counts.entry(lang.trim().to_string()).or_insert(0) += 1;
                }
            }
        }

        let mut list: Vec<(String, usize)> = counts.into_iter().collect();
        list.sort_by(|a, b| b.1.cmp(&a.1));
        list
    }

    /// Provides core technical skills matrix dataset with categories, proficiency levels, and matching keywords.
    pub fn get_skills() -> Vec<SkillItem> {
        vec![
            SkillItem {
                name: "Rust",
                category: "SYSTEMS",
                level_pct: 95,
                icon_tag: "RS",
                keywords: &["rust", "rs", "cargo"],
            },
            SkillItem {
                name: "WebAssembly",
                category: "WASM & WEB",
                level_pct: 92,
                icon_tag: "WA",
                keywords: &["wasm", "webassembly", "bindgen", "wasm-pack"],
            },
            SkillItem {
                name: "C / C++",
                category: "SYSTEMS",
                level_pct: 88,
                icon_tag: "C++",
                keywords: &["c++", "cpp", "c", "cmake"],
            },
            SkillItem {
                name: "TypeScript",
                category: "WASM & WEB",
                level_pct: 90,
                icon_tag: "TS",
                keywords: &["typescript", "ts", "javascript", "js", "node"],
            },
            SkillItem {
                name: "Linux & Tooling",
                category: "TOOLING",
                level_pct: 86,
                icon_tag: "LX",
                keywords: &["shell", "bash", "linux", "git", "ci/cd"],
            },
            SkillItem {
                name: "Python",
                category: "TOOLING",
                level_pct: 84,
                icon_tag: "PY",
                keywords: &["python", "py", "pytest", "script"],
            },
        ]
    }
}
