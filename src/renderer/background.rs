use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;

pub fn draw_grid(_ctx: &CanvasRenderingContext2d, _state: &AppState) {
    // Pure black background - grid disabled for minimalist terminal aesthetic
}

pub fn draw_scanlines(_ctx: &CanvasRenderingContext2d, _state: &AppState) {
    // Pure black background - CRT scanlines disabled for clean layout
}
