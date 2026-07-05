pub struct AppState {
    pub frame_count: u64,
    pub mouse_x: f64,
    pub mouse_y: f64,
    pub viewport_width: f64,
    pub viewport_height: f64,
}

impl AppState {
    pub fn new(width: f64, height: f64) -> Self {
        Self {
            frame_count: 0,
            mouse_x: width / 2.0,
            mouse_y: height / 2.0,
            viewport_width: width,
            viewport_height: height,
        }
    }

    pub fn update(&mut self) {
        self.frame_count = self.frame_count.wrapping_add(1);
    }
}
