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
    pub header_rect: Rect,
    pub filter_tabs_rect: Rect,
}

impl LayoutConfig {
    pub fn calculate(viewport_width: f64, _viewport_height: f64) -> Self {
        let max_width = 1100.0;
        let padding = 24.0;
        let container_width = (viewport_width - padding * 2.0).min(max_width).max(300.0);
        let container_x = (viewport_width - container_width) / 2.0;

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

        let header_rect = Rect::new(container_x, 40.0, container_width, 140.0);
        let filter_tabs_rect = Rect::new(container_x, header_rect.y + header_rect.height + 20.0, container_width, 40.0);

        Self {
            container_x,
            container_width,
            columns,
            card_width,
            card_height,
            gap,
            header_rect,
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
        if item_count == 0 {
            return 400.0;
        }
        let rows = (item_count + self.columns - 1) / self.columns;
        let start_y = self.filter_tabs_rect.y + self.filter_tabs_rect.height + 24.0;
        start_y + rows as f64 * (self.card_height + self.gap) + 60.0
    }
}
