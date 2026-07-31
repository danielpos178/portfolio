use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;

pub fn draw_grid(ctx: &CanvasRenderingContext2d, state: &AppState) {
    let palette = state.active_palette();

    // Fill background with active theme background color
    ctx.set_fill_style_str(palette.background);
    ctx.fill_rect(0.0, 0.0, state.viewport_width, state.viewport_height);
}

pub fn draw_scanlines(ctx: &CanvasRenderingContext2d, state: &AppState) {
    let palette = state.active_palette();
    ctx.save();
    ctx.set_fill_style_str(palette.scanline);

    let scanline_gap = 4.0;
    let mut y = 0.0;
    while y <= state.viewport_height {
        ctx.fill_rect(0.0, y, state.viewport_width, 1.0);
        y += scanline_gap;
    }
    ctx.restore();
}
