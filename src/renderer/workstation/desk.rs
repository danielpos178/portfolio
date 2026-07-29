use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;
use crate::renderer::palette::{COLOR_BORDER, COLOR_PRIMARY};

pub fn draw_pixel_desk_environment(
    ctx: &CanvasRenderingContext2d,
    state: &AppState,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) {
    ctx.save();

    let desk_y = y + height * 0.70;
    let desk_h = height * 0.30;

    // Wooden Desk Top Surface (Warm Pixel Mahogany)
    ctx.set_fill_style_str("#1C151B");
    ctx.fill_rect(x, desk_y, width, 8.0);
    ctx.set_fill_style_str("#2A1E27");
    ctx.fill_rect(x, desk_y + 8.0, width, desk_h - 8.0);

    ctx.set_stroke_style_str(COLOR_BORDER);
    ctx.set_line_width(1.0);
    ctx.stroke_rect(x, desk_y, width, desk_h);

    // Warm Desk Lamp Light Cone Glow
    if state.is_desk_lamp_on {
        ctx.set_fill_style_str("rgba(255, 170, 51, 0.08)");
        ctx.begin_path();
        ctx.move_to(x + width * 0.85, desk_y - 80.0);
        ctx.line_to(x + width * 0.40, desk_y + desk_h);
        ctx.line_to(x + width, desk_y + desk_h);
        ctx.close_path();
        ctx.fill();
    }

    ctx.restore();
}
