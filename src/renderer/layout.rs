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
    pub nav_theme_rect: Rect,
    pub nav_audio_rect: Rect,
    pub nav_github_rect: Rect,
    pub nav_codeberg_rect: Rect,
    pub nav_email_rect: Rect,

    pub hero_rect: Rect,
    pub hero_left_rect: Rect,
    pub hero_right_rect: Rect,
    pub monitor_rect: Rect,
    pub scroll_indicator_rect: Rect,

    // Section 2: Technical Skills Matrix
    pub skills_section_rect: Rect,
    pub skill_item_rects: Vec<Rect>,

    // Section 3: Projects Showcase
    pub projects_section_y: f64,
    pub filter_tabs_rect: Rect,
    pub search_bar_rect: Rect,
    pub sort_dropdown_rect: Rect,
    pub language_tags_rect: Rect,
}

impl LayoutConfig {
    pub fn calculate(viewport_width: f64, _viewport_height: f64) -> Self {
        let max_width = 1100.0;
        let padding = if viewport_width < 480.0 {
            12.0
        } else if viewport_width < 768.0 {
            18.0
        } else {
            32.0
        };
        let container_width = (viewport_width - padding * 2.0).min(max_width).max(280.0);
        let container_x = (viewport_width - container_width) / 2.0;

        let is_mobile = container_width < 960.0;
        let is_small_mobile = container_width < 600.0;

        let columns = if container_width < 640.0 {
            1
        } else if container_width < 960.0 {
            2
        } else {
            3
        };

        let gap = 24.0;
        let available_width = container_width - (columns as f64 - 1.0) * gap;
        let card_width = available_width / columns as f64;
        let card_height = if is_small_mobile { 195.0 } else { 185.0 };

        // Top Navigation Bar
        let nav_rect = Rect::new(container_x, 24.0, container_width, 36.0);
        let (nav_theme_rect, nav_audio_rect, nav_github_rect, nav_codeberg_rect, nav_email_rect) = if is_small_mobile {
            let theme_r = Rect::new(container_x, 24.0, 130.0, 24.0);
            let email_r = Rect::new(container_x + container_width - 42.0, 24.0, 42.0, 24.0);
            let codeberg_r = Rect::new(email_r.x - 42.0, 24.0, 36.0, 24.0);
            let github_r = Rect::new(codeberg_r.x - 38.0, 24.0, 32.0, 24.0);
            let audio_r = Rect::new(github_r.x - 52.0, 24.0, 48.0, 24.0);
            (theme_r, audio_r, github_r, codeberg_r, email_r)
        } else {
            let email_r = Rect::new(container_x + container_width - 60.0, 24.0, 60.0, 24.0);
            let codeberg_r = Rect::new(email_r.x - 90.0, 24.0, 80.0, 24.0);
            let github_r = Rect::new(codeberg_r.x - 70.0, 24.0, 60.0, 24.0);
            let audio_r = Rect::new(github_r.x - 80.0, 24.0, 70.0, 24.0);
            let theme_r = Rect::new(audio_r.x - 170.0, 24.0, 160.0, 24.0);
            (theme_r, audio_r, github_r, codeberg_r, email_r)
        };

        // Section 1: Hero & About Me Container
        let hero_y = nav_rect.y + nav_rect.height + 30.0;
        let hero_height = if is_small_mobile { 490.0 } else if is_mobile { 620.0 } else { 340.0 };
        let hero_rect = Rect::new(container_x, hero_y, container_width, hero_height);

        let (hero_left_rect, hero_right_rect) = if is_small_mobile {
            (
                Rect::new(container_x, hero_y, container_width, 215.0),
                Rect::new(container_x, hero_y + 225.0, container_width, 230.0),
            )
        } else if is_mobile {
            (
                Rect::new(container_x, hero_y, container_width, 310.0),
                Rect::new(container_x, hero_y + 320.0, container_width, 270.0),
            )
        } else {
            let col_w = (container_width - 40.0) / 2.0;
            (
                Rect::new(container_x, hero_y, col_w, 320.0),
                Rect::new(container_x + col_w + 40.0, hero_y, col_w, 320.0),
            )
        };

        let img_w = 400.0;
        let img_h = 320.0;
        let scale = (hero_right_rect.width / img_w)
            .min(hero_right_rect.height / img_h)
            .min(1.15);
        let draw_w = img_w * scale;
        let draw_h = img_h * scale;
        let draw_x = hero_right_rect.x + (hero_right_rect.width - draw_w) / 2.0;
        let draw_y = hero_right_rect.y + (hero_right_rect.height - draw_h) / 2.0;

        let monitor_rect = Rect::new(
            draw_x + 64.0 * scale,
            draw_y + 24.0 * scale,
            272.0 * scale,
            228.0 * scale,
        );

        let scroll_indicator_rect = Rect::new(
            container_x + (container_width - 140.0) / 2.0,
            hero_y + hero_height - 10.0,
            140.0,
            24.0,
        );

        // Section 2: Technical Skills Matrix Layout
        let skills_y = hero_y + hero_height + 40.0;
        let skill_cols = if container_width < 640.0 {
            1
        } else if container_width < 960.0 {
            2
        } else {
            3
        };
        let skill_gap = 12.0;
        let skill_w = (container_width - (skill_cols as f64 - 1.0) * skill_gap) / skill_cols as f64;
        let skill_h = 38.0;

        let mut skill_item_rects = Vec::with_capacity(6);
        for idx in 0..6 {
            let row = idx / skill_cols;
            let col = idx % skill_cols;
            let sx = container_x + col as f64 * (skill_w + skill_gap);
            let sy = skills_y + 40.0 + row as f64 * (skill_h + skill_gap);
            skill_item_rects.push(Rect::new(sx, sy, skill_w, skill_h));
        }

        let skills_rows = (6 + skill_cols - 1) / skill_cols;
        let skills_height = 40.0 + skills_rows as f64 * (skill_h + skill_gap);
        let skills_section_rect = Rect::new(container_x, skills_y, container_width, skills_height);

        // Section 3: Projects Showcase (Positioned cleanly below Skills Matrix)
        let projects_section_y = skills_y + skills_height + 50.0;
        let filter_tabs_rect = Rect::new(container_x, projects_section_y + 44.0, container_width, 40.0);

        let search_y = filter_tabs_rect.y + filter_tabs_rect.height + 16.0;
        let (search_w, sort_w) = if is_mobile {
            (container_width, container_width)
        } else {
            (container_width - 160.0, 140.0)
        };
        let search_bar_rect = Rect::new(container_x, search_y, search_w, 36.0);
        let sort_dropdown_rect = if is_mobile {
            Rect::new(container_x, search_y + 44.0, sort_w, 32.0)
        } else {
            Rect::new(container_x + search_w + 20.0, search_y, sort_w, 36.0)
        };

        let lang_y = if is_mobile { search_y + 84.0 } else { search_y + 48.0 };
        let language_tags_rect = Rect::new(container_x, lang_y, container_width, 32.0);

        Self {
            container_x,
            container_width,
            columns,
            card_width,
            card_height,
            gap,
            is_mobile,
            nav_rect,
            nav_theme_rect,
            nav_audio_rect,
            nav_github_rect,
            nav_codeberg_rect,
            nav_email_rect,
            hero_rect,
            hero_left_rect,
            hero_right_rect,
            monitor_rect,
            scroll_indicator_rect,
            skills_section_rect,
            skill_item_rects,
            projects_section_y,
            filter_tabs_rect,
            search_bar_rect,
            sort_dropdown_rect,
            language_tags_rect,
        }
    }

    pub fn get_card_rect(&self, index: usize, scroll_y: f64) -> Rect {
        let row = index / self.columns;
        let col = index % self.columns;

        let start_y = self.language_tags_rect.y + self.language_tags_rect.height + 24.0;
        let x = self.container_x + col as f64 * (self.card_width + self.gap);
        let y = start_y + row as f64 * (self.card_height + self.gap) - scroll_y;

        Rect::new(x, y, self.card_width, self.card_height)
    }

    pub fn calculate_total_height(&self, item_count: usize) -> f64 {
        let rows = if item_count == 0 { 1 } else { (item_count + self.columns - 1) / self.columns };
        let start_y = self.language_tags_rect.y + self.language_tags_rect.height + 24.0;
        start_y + rows as f64 * (self.card_height + self.gap) + 100.0
    }
}
