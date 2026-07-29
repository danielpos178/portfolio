use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;

use crate::renderer::layout::Rect;
use crate::renderer::palette::{COLOR_BORDER, COLOR_PRIMARY};

pub fn draw_cli_terminal_modal(
    ctx: &CanvasRenderingContext2d,
    state: &AppState,
) -> f64 {
    if !state.is_cli_modal_open {
        return 0.0;
    }

    ctx.save();

    // 1. Semi-transparent backdrop overlay
    ctx.set_fill_style_str("rgba(0, 0, 0, 0.75)");
    ctx.fill_rect(0.0, 0.0, state.viewport_width, state.viewport_height);

    // 2. Calculate Modal Window Bounds
    let mw = (state.viewport_width * 0.85).min(780.0).max(320.0);
    let mh = (state.viewport_height * 0.80).min(580.0).max(360.0);
    let mx = (state.viewport_width - mw) / 2.0;
    let my = (state.viewport_height - mh) / 2.0;
    let modal_rect = Rect::new(mx, my, mw, mh);

    // 3. Render Terminal Header Title Bar
    let header_h = 32.0;
    ctx.set_fill_style_str("#141620");
    ctx.fill_rect(modal_rect.x, modal_rect.y, modal_rect.width, header_h);
    ctx.set_stroke_style_str(COLOR_BORDER);
    ctx.set_line_width(1.0);
    ctx.stroke_rect(modal_rect.x, modal_rect.y, modal_rect.width, header_h);

    // Title Bar Icon & Text
    ctx.set_font("11px 'Silkscreen', monospace");
    ctx.set_fill_style_str("#00F0FF");
    ctx.fill_text("🐚 DANIEL@PORTFOLIO:~ (BASH)", modal_rect.x + 12.0, modal_rect.y + 21.0).unwrap_or(());

    // Window Close Button [CLOSE X]
    let close_rect = Rect::new(modal_rect.x + modal_rect.width - 70.0, modal_rect.y + 4.0, 62.0, 24.0);
    let is_close_hovered = close_rect.contains(state.mouse_x, state.mouse_y);
    ctx.set_font("10px 'Silkscreen', monospace");
    let close_color = if is_close_hovered { COLOR_PRIMARY } else { "#9CA3AF" };
    ctx.set_fill_style_str(close_color);
    ctx.fill_text("[CLOSE X]", close_rect.x + 2.0, modal_rect.y + 20.0).unwrap_or(());

    // Cyberpunk border stroke & neon cyan shadow blur
    ctx.set_stroke_style_str("#00F0FF");
    ctx.set_line_width(1.5);
    ctx.set_shadow_color("rgba(0, 240, 255, 0.4)");
    ctx.set_shadow_blur(20.0);
    ctx.stroke_rect(modal_rect.x, modal_rect.y, modal_rect.width, modal_rect.height);
    ctx.set_shadow_blur(0.0);

    ctx.restore();
    0.0
}
