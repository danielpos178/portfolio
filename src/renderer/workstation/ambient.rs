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
    let grad = ctx.create_linear_gradient(x, y, x, y + height);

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

    ctx.set_fill_style(&grad.into());
    ctx.fill_rect(x, y, width, height);

    // Render Twinkling Pixel Stars in Night/Synthwave Mode
    if state.ambient_light_mode == AmbientLightingMode::Night || state.ambient_light_mode == AmbientLightingMode::Synthwave {
        ctx.set_fill_style_str("#FFFFFF");
        let t = state.frame_count;
        for i in 0..12 {
            let sx = x + 25.0 + ((i * 37) % (width as usize - 50)) as f64;
            let sy = y + 25.0 + ((i * 23) % (height as usize * 4 / 10)) as f64;
            let alpha = (((t + i * 15) % 40) as f64 / 40.0 * 0.8 + 0.2).clamp(0.2, 1.0);
            ctx.set_global_alpha(alpha);
            ctx.fill_rect(sx, sy, 2.0, 2.0);
        }
        ctx.set_global_alpha(1.0);
    }

    // Render Retro Synthwave Sun in Synthwave Mode
    if state.ambient_light_mode == AmbientLightingMode::Synthwave {
        let sun_cx = x + width * 0.70;
        let sun_cy = y + height * 0.35;
        ctx.set_fill_style_str("#FF007F");
        ctx.begin_path();
        ctx.arc(sun_cx, sun_cy, 24.0, 0.0, 6.28).unwrap_or(());
        ctx.fill();

        // Horizontal Slice Cut lines
        ctx.set_fill_style_str("#170B28");
        ctx.fill_rect(sun_cx - 24.0, sun_cy + 4.0, 48.0, 2.0);
        ctx.fill_rect(sun_cx - 24.0, sun_cy + 10.0, 48.0, 3.0);
        ctx.fill_rect(sun_cx - 24.0, sun_cy + 17.0, 48.0, 4.0);
    }

    // Render Cherry Blossom Tree Silhouette Branch
    let win_x = x + 16.0;
    let win_y = y + 16.0;
    ctx.set_stroke_style_str("#1B121E");
    ctx.set_line_width(4.0);
    ctx.begin_path();
    ctx.move_to(win_x + 10.0, win_y + 10.0);
    ctx.bezier_curve_to(win_x + 40.0, win_y + 35.0, win_x + 80.0, win_y + 20.0, win_x + 120.0, win_y + 45.0);
    ctx.stroke();

    // Pink Blossom Petal Clusters
    ctx.set_fill_style_str("#FFB7C5");
    let clusters = [(30.0, 25.0), (50.0, 32.0), (85.0, 24.0), (110.0, 42.0), (125.0, 48.0)];
    for (cx, cy) in clusters {
        ctx.begin_path();
        ctx.arc(win_x + cx, win_y + cy, 5.0, 0.0, 6.28).unwrap_or(());
        ctx.fill();
    }

    // 2. Render Retro Pixel Window Frame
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
