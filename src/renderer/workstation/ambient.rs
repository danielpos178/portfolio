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

    ctx.restore();
}
