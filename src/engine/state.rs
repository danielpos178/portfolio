use crate::data::models::PortfolioData;

#[derive(Debug, Clone)]
pub struct Petal {
    pub x: f64,
    pub y: f64,
    pub speed_x: f64,
    pub speed_y: f64,
    pub size: f64,
    pub rotation: f64,
    pub rot_speed: f64,
}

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
    pub petals: Vec<Petal>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterTab {
    All,
    GitHub,
    Codeberg,
}

impl AppState {
    pub fn new(width: f64, height: f64) -> Self {
        let mut petals = Vec::with_capacity(45);
        let mut seed = 12345u64;

        for _ in 0..45 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let rx = (seed % 1000) as f64 / 1000.0;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let ry = (seed % 1000) as f64 / 1000.0;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let rsize = 3.0 + (seed % 4) as f64;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let rspeed_y = 0.8 + (seed % 100) as f64 / 80.0;

            petals.push(Petal {
                x: rx * width.max(800.0),
                y: ry * height.max(600.0),
                speed_x: -0.5 + (rx * 1.0),
                speed_y: rspeed_y,
                size: rsize,
                rotation: rx * 6.28,
                rot_speed: 0.02 + (ry * 0.03),
            });
        }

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
            petals,
        }
    }

    pub fn update(&mut self) {
        self.frame_count = self.frame_count.wrapping_add(1);

        // Smooth scroll interpolation
        let delta = self.target_scroll_y - self.scroll_y;
        if delta.abs() > 0.1 {
            self.scroll_y += delta * 0.15;
        } else {
            self.scroll_y = self.target_scroll_y;
        }

        // Falling Cherry Blossom Petal Particle Animation
        let t = self.frame_count as f64 * 0.03;
        let v_w = self.viewport_width.max(100.0);
        let v_h = self.viewport_height.max(100.0);

        for p in self.petals.iter_mut() {
            p.y += p.speed_y;
            p.x += p.speed_x + (t + p.y * 0.01).sin() * 0.6;
            p.rotation += p.rot_speed;

            if p.y > v_h {
                p.y = -10.0;
                p.x = ((t * 137.0 + p.size * 50.0) % v_w).abs();
            }
            if p.x < 0.0 {
                p.x = v_w;
            } else if p.x > v_w {
                p.x = 0.0;
            }
        }
    }

    pub fn scroll_by(&mut self, delta_y: f64) {
        self.target_scroll_y = (self.target_scroll_y + delta_y).clamp(0.0, self.max_scroll_y);
    }
}
