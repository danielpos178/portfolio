#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self { x, y, width, height }
    }

    pub fn contains(&self, px: f64, py: f64) -> bool {
        px >= self.x && px <= self.x + self.width && py >= self.y && py <= self.y + self.height
    }
}

pub struct LayoutConfig {
    pub container_x: f64,
    pub container_width: f64,
    pub columns: usize,
    pub card_width: f64,
    pub card_height: f64,
    pub gap: f64,
    pub is_mobile: bool,

    // Navigation & Section 1: Hero & About Me
    pub nav_rect: Rect,
    pub nav_github_rect: Rect,
    pub nav_codeberg_rect: Rect,
    pub nav_email_rect: Rect,

    pub hero_rect: Rect,
    pub hero_left_rect: Rect,
    pub hero_right_rect: Rect,
    pub scroll_indicator_rect: Rect,

    // Section 2: Projects Showcase
    pub projects_section_y: f64,
    pub filter_tabs_rect: Rect,
}

impl LayoutConfig {
    pub fn calculate(viewport_width: f64, _viewport_height: f64) -> Self {
        let max_width = 1100.0;
        let padding = 24.0;
        let container_width = (viewport_width - padding * 2.0).min(max_width).max(300.0);
        let container_x = (viewport_width - container_width) / 2.0;

        let is_mobile = container_width < 960.0;

        let columns = if container_width < 640.0 {
            1
        } else if container_width < 960.0 {
            2
        } else {
            3
        };

        let gap = 20.0;
        let available_width = container_width - (columns as f64 - 1.0) * gap;
        let card_width = available_width / columns as f64;
        let card_height = 180.0;

        // Top Navigation Bar (Aligned with Top Left Logo & Right Links)
        let nav_rect = Rect::new(container_x, 20.0, container_width, 36.0);
        let nav_email_rect = Rect::new(container_x + container_width - 60.0, 20.0, 60.0, 24.0);
        let nav_codeberg_rect = Rect::new(nav_email_rect.x - 90.0, 20.0, 80.0, 24.0);
        let nav_github_rect = Rect::new(nav_codeberg_rect.x - 70.0, 20.0, 60.0, 24.0);

        // Section 1: Hero & About Me Container Box (Equal Heights & Top Alignment)
        let hero_y = nav_rect.y + nav_rect.height + 32.0; // 32px vertical rhythm gap
        let hero_height = if is_mobile { 680.0 } else { 400.0 };
        let hero_rect = Rect::new(container_x, hero_y, container_width, hero_height);

        let (hero_left_rect, hero_right_rect) = if is_mobile {
            (
                Rect::new(container_x, hero_y, container_width, 340.0),
                Rect::new(container_x, hero_y + 360.0, container_width, 280.0),
            )
        } else {
            let col_w = (container_width - 32.0) / 2.0;
            (
                Rect::new(container_x, hero_y, col_w, 360.0),
                Rect::new(container_x + col_w + 32.0, hero_y, col_w, 360.0),
            )
        };

        let scroll_indicator_rect = Rect::new(
            container_x + (container_width - 140.0) / 2.0,
            hero_y + hero_height - 24.0,
            140.0,
            24.0,
        );

        // Section 2: Projects Showcase
        let projects_section_y = hero_y + hero_height + 48.0;
        let filter_tabs_rect = Rect::new(container_x, projects_section_y + 40.0, container_width, 40.0);

        Self {
            container_x,
            container_width,
            columns,
            card_width,
            card_height,
            gap,
            is_mobile,
            nav_rect,
            nav_github_rect,
            nav_codeberg_rect,
            nav_email_rect,
            hero_rect,
            hero_left_rect,
            hero_right_rect,
            scroll_indicator_rect,
            projects_section_y,
            filter_tabs_rect,
        }
    }

    pub fn get_card_rect(&self, index: usize, scroll_y: f64) -> Rect {
        let row = index / self.columns;
        let col = index % self.columns;

        let start_y = self.filter_tabs_rect.y + self.filter_tabs_rect.height + 24.0;
        let x = self.container_x + col as f64 * (self.card_width + self.gap);
        let y = start_y + row as f64 * (self.card_height + self.gap) - scroll_y;

        Rect::new(x, y, self.card_width, self.card_height)
    }

    pub fn calculate_total_height(&self, item_count: usize) -> f64 {
        let rows = if item_count == 0 { 1 } else { (item_count + self.columns - 1) / self.columns };
        let start_y = self.filter_tabs_rect.y + self.filter_tabs_rect.height + 24.0;
        start_y + rows as f64 * (self.card_height + self.gap) + 80.0
    }
}
