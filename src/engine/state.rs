use crate::data::models::PortfolioData;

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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterTab {
    All,
    GitHub,
    Codeberg,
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
        }
    }

    pub fn update(&mut self) {
        self.frame_count = self.frame_count.wrapping_add(1);

        // Interpolate scroll position towards target for smooth scrolling
        let delta = self.target_scroll_y - self.scroll_y;
        if delta.abs() > 0.1 {
            self.scroll_y += delta * 0.15;
        } else {
            self.scroll_y = self.target_scroll_y;
        }
    }

    pub fn scroll_by(&mut self, delta_y: f64) {
        self.target_scroll_y = (self.target_scroll_y + delta_y).clamp(0.0, self.max_scroll_y);
    }
}
