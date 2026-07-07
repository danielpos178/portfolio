use web_sys::CanvasRenderingContext2d;
use crate::renderer::palette::COLOR_BORDER;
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

    // Mouse pointer radial glow effect on background grid
    let glow_radius = 180.0;
    if let Ok(radial_grad) = ctx.create_radial_gradient(
        state.mouse_x,
        state.mouse_y,
        0.0,
        state.mouse_x,
        state.mouse_y,
        glow_radius,
    ) {
        let _ = radial_grad.add_color_stop(0.0, "rgba(0, 243, 255, 0.08)");
        let _ = radial_grad.add_color_stop(0.5, "rgba(0, 243, 255, 0.03)");
        let _ = radial_grad.add_color_stop(1.0, "rgba(0, 243, 255, 0.0)");

        ctx.set_fill_style_canvas_gradient(&radial_grad);
        ctx.fill_rect(
            state.mouse_x - glow_radius,
            state.mouse_y - glow_radius,
            glow_radius * 2.0,
            glow_radius * 2.0,
        );
    }

    ctx.restore();
}

pub fn draw_scanlines(ctx: &CanvasRenderingContext2d, state: &AppState) {
    ctx.save();

    // Subtle dark scanline stripes
    ctx.set_fill_style_str("rgba(0, 0, 0, 0.12)");
    let step = 4.0;
    let mut y = 0.0;
    while y < state.viewport_height {
        ctx.fill_rect(0.0, y, state.viewport_width, 1.0);
        y += step;
    }

    // Moving CRT sweep beam
    let speed = 2.0;
    let beam_y = (state.frame_count as f64 * speed) % (state.viewport_height + 100.0) - 50.0;

    let gradient = ctx.create_linear_gradient(0.0, beam_y - 20.0, 0.0, beam_y + 20.0);

    if let Ok(grad) = gradient {
        let _ = grad.add_color_stop(0.0, "rgba(0, 243, 255, 0.0)");
        let _ = grad.add_color_stop(0.5, "rgba(0, 243, 255, 0.04)");
        let _ = grad.add_color_stop(1.0, "rgba(0, 243, 255, 0.0)");

        ctx.set_fill_style_canvas_gradient(&grad);
        ctx.fill_rect(0.0, beam_y - 20.0, state.viewport_width, 40.0);
    }

    ctx.restore();
}
