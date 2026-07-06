use web_sys::CanvasRenderingContext2d;
use crate::renderer::palette::{COLOR_BORDER, RGB_BORDER};
use crate::engine::state::AppState;

pub fn draw_grid(ctx: &CanvasRenderingContext2d, state: &AppState) {
    let grid_size = 40.0;

    ctx.save();
    ctx.set_stroke_style_str(COLOR_BORDER);
    ctx.set_line_width(1.0);
    ctx.set_global_alpha(0.35);

    ctx.begin_path();

    // Vertical grid lines
    let mut x = 0.0;
    while x <= state.viewport_width {
        ctx.move_to(x, 0.0);
        ctx.line_to(x, state.viewport_height);
        x += grid_size;
    }

    // Horizontal grid lines
    let mut y = 0.0;
    while y <= state.viewport_height {
        ctx.move_to(0.0, y);
        ctx.line_to(state.viewport_width, y);
        y += grid_size;
    }

    ctx.stroke();
    ctx.restore();
}
