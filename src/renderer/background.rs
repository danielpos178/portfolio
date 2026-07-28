use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;

pub fn draw_grid(ctx: &CanvasRenderingContext2d, state: &AppState) {
    let palette = state.active_palette();

    // Fill background with active theme background color
    ctx.set_fill_style_str(palette.background);
    ctx.fill_rect(0.0, 0.0, state.viewport_width, state.viewport_height);

    ctx.save();
    let grid_size = 40.0;
    let grid_color = palette.primary_rgb.to_rgba_string(0.04);
    ctx.set_stroke_style_str(&grid_color);
    ctx.set_line_width(1.0);

    let offset_y = (state.scroll_y * 0.2) % grid_size;

    // Vertical grid lines
    let mut x = 0.0;
    while x <= state.viewport_width {
        ctx.begin_path();
        ctx.move_to(x, 0.0);
        ctx.line_to(x, state.viewport_height);
        ctx.stroke();
        x += grid_size;
    }

    // Horizontal grid lines
    let mut y = -offset_y;
    while y <= state.viewport_height {
        ctx.begin_path();
        ctx.move_to(0.0, y);
        ctx.line_to(state.viewport_width, y);
        ctx.stroke();
        y += grid_size;
    }

    ctx.restore();
}

pub fn draw_scanlines(ctx: &CanvasRenderingContext2d, state: &AppState) {
    let palette = state.active_palette();
    ctx.save();
    ctx.set_fill_style_str(&palette.primary_rgb.to_rgba_string(0.015));

    let scanline_gap = 4.0;
    let mut y = 0.0;
    while y <= state.viewport_height {
        ctx.fill_rect(0.0, y, state.viewport_width, 1.0);
        y += scanline_gap;
    }
    ctx.restore();
}
