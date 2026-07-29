use web_sys::CanvasRenderingContext2d;
use crate::engine::state::{AmbientLightingMode, AppState};

pub fn draw_ambient_lighting_sky(
    ctx: &CanvasRenderingContext2d,
    state: &AppState,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) {
    ctx.save();

    // 1. Draw Ambient Sky Gradient Layer
    let grad = match ctx.create_linear_gradient(x, y, x, y + height) {
        Ok(g) => g,
        Err(_) => return,
    };

    match state.ambient_light_mode {
        AmbientLightingMode::Day => {
            let _ = grad.add_color_stop(0.0, "#1A2639");
            let _ = grad.add_color_stop(1.0, "#111827");
        }
        AmbientLightingMode::Dusk => {
            let _ = grad.add_color_stop(0.0, "#3B1530");
            let _ = grad.add_color_stop(0.6, "#221124");
            let _ = grad.add_color_stop(1.0, "#0F0B15");
        }
        AmbientLightingMode::Night => {
            let _ = grad.add_color_stop(0.0, "#080A12");
            let _ = grad.add_color_stop(1.0, "#030408");
        }
        AmbientLightingMode::Synthwave => {
            let _ = grad.add_color_stop(0.0, "#2D0A31");
            let _ = grad.add_color_stop(0.5, "#170B28");
            let _ = grad.add_color_stop(1.0, "#0B0716");
        }
    }

    ctx.set_fill_style(&grad);
    ctx.fill_rect(x, y, width, height);

    // 2. Render Retro Pixel Window Frame
    let win_x = x + 16.0;
    let win_y = y + 16.0;
    let win_w = width - 32.0;
    let win_h = height * 0.65;

    ctx.set_stroke_style_str("#2A2D3D");
    ctx.set_line_width(2.0);
    ctx.stroke_rect(win_x, win_y, win_w, win_h);
    ctx.set_stroke_style_str("#161924");
    ctx.set_line_width(1.0);
    ctx.stroke_rect(win_x + 3.0, win_y + 3.0, win_w - 6.0, win_h - 6.0);

    ctx.restore();
}
