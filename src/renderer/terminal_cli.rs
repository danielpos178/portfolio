use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;

use crate::renderer::layout::Rect;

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
    let is_small = state.viewport_width < 600.0;
    let mw = if is_small {
        (state.viewport_width - 16.0).max(280.0)
    } else {
        (state.viewport_width * 0.85).min(780.0).max(320.0)
    };
    let mh = if is_small {
        (state.viewport_height - 40.0).min(560.0).max(320.0)
    } else {
        (state.viewport_height * 0.80).min(580.0).max(360.0)
    };
    let mx = (state.viewport_width - mw) / 2.0;
    let my = (state.viewport_height - mh) / 2.0;
    let modal_rect = Rect::new(mx, my, mw, mh);

    let palette = state.active_palette();

    // 3. Render Terminal Header Title Bar
    // Fill main terminal modal background panel
    ctx.set_fill_style_str(palette.background);
    ctx.fill_rect(modal_rect.x, modal_rect.y, modal_rect.width, modal_rect.height);

    // Matrix Digital Rain Stream Overlay Effect when 'matrix' command is triggered
    if state.terminal_shell.is_matrix_active {
        ctx.set_font("11px monospace");
        ctx.set_fill_style_str("rgba(0, 255, 102, 0.25)");
        let glyphs = ["0", "1", "RUST", "WASM", "0101", "1010", "SYSTEMS", "CANVAS"];
        for col in 0..12 {
            let cx = modal_rect.x + 20.0 + col as f64 * (modal_rect.width / 12.0);
            let drop_y = modal_rect.y + 40.0 + ((state.frame_count * ((col % 3) as u64 + 2) + col as u64 * 30) % (modal_rect.height as u64 - 50)) as f64;
            let glyph = glyphs[(state.frame_count as usize + col) % glyphs.len()];
            ctx.fill_text(glyph, cx, drop_y).unwrap_or(());
        }
    }
    let header_h = 32.0;
    ctx.set_fill_style_str(palette.panel_bg);
    ctx.fill_rect(modal_rect.x, modal_rect.y, modal_rect.width, header_h);
    ctx.set_stroke_style_str(palette.border);
    ctx.set_line_width(1.0);
    ctx.stroke_rect(modal_rect.x, modal_rect.y, modal_rect.width, header_h);

    // Title Bar Icon & Text
    let title_text = if is_small { "🐚 BASH TERMINAL" } else { "🐚 DANIEL@PORTFOLIO:~ (BASH)" };
    ctx.set_font("11px 'Silkscreen', monospace");
    ctx.set_fill_style_str(palette.primary);
    ctx.fill_text(title_text, modal_rect.x + 12.0, modal_rect.y + 21.0).unwrap_or(());

    // Close [X] Button on Top-Right of Title Bar
    let close_w = 32.0;
    let close_h = 24.0;
    let close_rect = Rect::new(modal_rect.x + modal_rect.width - close_w - 4.0, modal_rect.y + 4.0, close_w, close_h);
    let is_close_hovered = close_rect.contains(state.mouse_x, state.mouse_y);

    let close_bg = if is_close_hovered { palette.border } else { "transparent" };
    ctx.set_fill_style_str(close_bg);
    ctx.fill_rect(close_rect.x, close_rect.y, close_rect.width, close_rect.height);

    ctx.set_font("12px 'Silkscreen', monospace");
    let close_color = if is_close_hovered { palette.primary } else { palette.text_muted };
    ctx.set_fill_style_str(close_color);
    ctx.fill_text("[X]", close_rect.x + 6.0, close_rect.y + 16.0).unwrap_or(());

    // 4. Render Scrollable CLI Terminal Output Area
    let content_y = modal_rect.y + 44.0;
    let line_height = 18.0;
    let mut curr_y = content_y - state.cli_modal_scroll_y;

    let font_size = if is_small { "11px" } else { "12px" };
    let char_w = if is_small { 6.6 } else { 7.2 };
    ctx.set_font(&format!("{} 'Fira Code', monospace", font_size));

    // Clip output rendering to the terminal content region below the title bar
    ctx.save();
    ctx.begin_path();
    ctx.rect(modal_rect.x + 2.0, modal_rect.y + 34.0, modal_rect.width - 4.0, modal_rect.height - 38.0);
    ctx.clip();

    for line in &state.terminal_shell.output_history {
        if curr_y + line_height >= modal_rect.y + 30.0 && curr_y <= modal_rect.y + modal_rect.height - 10.0 {
            let color = match line.line_type {
                crate::engine::terminal::OutputType::Banner => palette.primary,
                crate::engine::terminal::OutputType::Command => palette.secondary,
                crate::engine::terminal::OutputType::Info => palette.text_main,
                crate::engine::terminal::OutputType::Success => "#00FF66",
                crate::engine::terminal::OutputType::Warning => "#FFB000",
                crate::engine::terminal::OutputType::Error => "#FF3366",
                crate::engine::terminal::OutputType::Prompt => palette.primary,
            };
            ctx.set_fill_style_str(color);
            ctx.fill_text(&line.text, modal_rect.x + 16.0, curr_y).unwrap_or(());
        }
        curr_y += line_height;
    }

    // 5. Render Active Input Prompt Line
    let prompt_y = curr_y;
    if prompt_y >= modal_rect.y + 30.0 && prompt_y <= modal_rect.y + modal_rect.height - 10.0 {
        let prefix = state.terminal_shell.prompt_prefix();
        ctx.set_fill_style_str(palette.primary);
        ctx.fill_text(&prefix, modal_rect.x + 16.0, prompt_y).unwrap_or(());

        let prefix_w = prefix.len() as f64 * char_w;
        ctx.set_fill_style_str(palette.text_main);
        ctx.fill_text(&state.terminal_shell.input_buffer, modal_rect.x + 16.0 + prefix_w, prompt_y).unwrap_or(());

        // Blinking Text Cursor Block
        if (state.frame_count / 30) % 2 == 0 {
            let cursor_x = modal_rect.x + 16.0 + prefix_w + state.terminal_shell.input_buffer.len() as f64 * char_w;
            ctx.set_fill_style_str(palette.primary);
            ctx.fill_rect(cursor_x + 1.0, prompt_y - 12.0, 7.0, 14.0);
        }
    }

    ctx.restore();

    // Cyberpunk border stroke & neon shadow blur
    ctx.set_stroke_style_str(palette.primary);
    ctx.set_line_width(1.5);
    let shadow_str = palette.primary_rgb.to_rgba_string(0.4);
    ctx.set_shadow_color(&shadow_str);
    ctx.set_shadow_blur(20.0);
    ctx.stroke_rect(modal_rect.x, modal_rect.y, modal_rect.width, modal_rect.height);
    ctx.set_shadow_blur(0.0);

    let total_content_height = (state.terminal_shell.output_history.len() + 1) as f64 * 18.0 + 24.0;

    ctx.restore();
    total_content_height
}
