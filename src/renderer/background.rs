use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;

pub fn draw_grid(ctx: &CanvasRenderingContext2d, state: &AppState) {
    ctx.save();
    ctx.set_fill_style_str("#000000");
    ctx.fill_rect(0.0, 0.0, state.viewport_width, state.viewport_height);
    ctx.restore();
}

pub fn draw_scanlines(_ctx: &CanvasRenderingContext2d, _state: &AppState) {
    // Pure black background without CRT scanlines or particles
}
