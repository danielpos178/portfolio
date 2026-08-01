use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;
use crate::renderer::layout::Rect;

fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    if text.is_empty() {
        return vec![String::new()];
    }
    if max_chars == 0 {
        return vec![text.to_string()];
    }

    let total_chars = text.chars().count();
    if total_chars <= max_chars {
        return vec![text.to_string()];
    }

    // Preserve ASCII box drawing and frame borders from word-splitting
    let is_box_line = text.contains('╔') || text.contains('║') || text.contains('╚')
        || text.contains('┌') || text.contains('│') || text.contains('└')
        || text.contains('═') || text.contains('─');

    if is_box_line {
        let chars: Vec<char> = text.chars().collect();
        let mut lines = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            let end = (i + max_chars).min(chars.len());
            let chunk: String = chars[i..end].iter().collect();
            lines.push(chunk);
            i = end;
        }
        return lines;
    }

    let mut lines = Vec::new();
    let mut current_line = String::new();
    let mut current_len = 0;

    for word in text.split(' ') {
        let word_len = word.chars().count();
        if word_len == 0 {
            if current_len + 1 <= max_chars {
                current_line.push(' ');
                current_len += 1;
            } else {
                lines.push(current_line);
                current_line = String::new();
                current_len = 0;
            }
            continue;
        }

        if current_len == 0 {
            if word_len <= max_chars {
                current_line.push_str(word);
                current_len = word_len;
            } else {
                let chars: Vec<char> = word.chars().collect();
                let mut i = 0;
                while i < chars.len() {
                    let end = (i + max_chars).min(chars.len());
                    let chunk: String = chars[i..end].iter().collect();
                    if end < chars.len() {
                        lines.push(chunk);
                    } else {
                        current_line = chunk;
                        current_len = current_line.chars().count();
                    }
                    i = end;
                }
            }
        } else {
            if current_len + 1 + word_len <= max_chars {
                current_line.push(' ');
                current_line.push_str(word);
                current_len += 1 + word_len;
            } else {
                lines.push(current_line);
                if word_len <= max_chars {
                    current_line = word.to_string();
                    current_len = word_len;
                } else {
                    current_line = String::new();
                    current_len = 0;
                    let chars: Vec<char> = word.chars().collect();
                    let mut i = 0;
                    while i < chars.len() {
                        let end = (i + max_chars).min(chars.len());
                        let chunk: String = chars[i..end].iter().collect();
                        if end < chars.len() {
                            lines.push(chunk);
                        } else {
                            current_line = chunk;
                            current_len = current_line.chars().count();
                        }
                        i = end;
                    }
                }
            }
        }
    }

    if !current_line.is_empty() || lines.is_empty() {
        lines.push(current_line);
    }

    lines
}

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
    ctx.set_font("11px 'Share Tech Mono', 'VT323', monospace");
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

    ctx.set_font("12px 'Share Tech Mono', 'VT323', monospace");
    let close_color = if is_close_hovered { palette.primary } else { palette.text_muted };
    ctx.set_fill_style_str(close_color);
    ctx.fill_text("[X]", close_rect.x + 6.0, close_rect.y + 16.0).unwrap_or(());

    // 4. Render Scrollable CLI Terminal Output Area
    let content_y = modal_rect.y + 44.0;
    let line_height = 18.0;
    let mut curr_y = content_y - state.cli_modal_scroll_y;

    let font_size = if is_small { "11px" } else { "12px" };
    let font_spec = format!("{} 'Fira Code', monospace", font_size);
    ctx.set_font(&font_spec);

    let text_margin = 16.0;
    let available_w = (modal_rect.width - text_margin * 2.0).max(100.0);
    let measured_char_w = ctx.measure_text("M").map(|m| m.width()).unwrap_or(if is_small { 6.6 } else { 7.2 });
    let char_w = if measured_char_w > 0.0 { measured_char_w } else { if is_small { 6.6 } else { 7.2 } };
    let max_chars = ((available_w / char_w).floor() as usize).max(10);

    let clip_top = modal_rect.y + 30.0;
    let clip_bottom = modal_rect.y + modal_rect.height - 10.0;
    let text_x = modal_rect.x + text_margin;
    let mut total_rendered_lines = 0;

    // Clip output rendering to the terminal content region below the title bar
    ctx.save();
    ctx.begin_path();
    ctx.rect(modal_rect.x + 2.0, modal_rect.y + 34.0, modal_rect.width - 4.0, modal_rect.height - 38.0);
    ctx.clip();

    for line in &state.terminal_shell.output_history {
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

        let wrapped = wrap_text(&line.text, max_chars);
        for sub_line in wrapped {
            total_rendered_lines += 1;
            if curr_y + line_height >= clip_top && curr_y <= clip_bottom {
                ctx.fill_text(&sub_line, text_x, curr_y).unwrap_or(());
            }
            curr_y += line_height;
        }
    }

    // 5. Render Active Input Prompt Line
    let prefix = state.terminal_shell.prompt_prefix();
    let prefix_chars_count = prefix.chars().count();
    let full_prompt = format!("{}{}", prefix, state.terminal_shell.input_buffer);
    let wrapped_prompt = wrap_text(&full_prompt, max_chars);

    let mut prompt_char_offset = 0;

    for (line_idx, sub_line) in wrapped_prompt.iter().enumerate() {
        total_rendered_lines += 1;
        let sub_len = sub_line.chars().count();
        let line_start = prompt_char_offset;
        let line_end = line_start + sub_len;
        prompt_char_offset = line_end;

        if curr_y + line_height >= clip_top && curr_y <= clip_bottom {
            if line_end <= prefix_chars_count {
                ctx.set_fill_style_str(palette.primary);
                ctx.fill_text(sub_line, text_x, curr_y).unwrap_or(());
            } else if line_start >= prefix_chars_count {
                ctx.set_fill_style_str(palette.text_main);
                ctx.fill_text(sub_line, text_x, curr_y).unwrap_or(());
            } else {
                let split_idx = prefix_chars_count - line_start;
                let sub_chars: Vec<char> = sub_line.chars().collect();
                let prefix_part: String = sub_chars[..split_idx].iter().collect();
                let input_part: String = sub_chars[split_idx..].iter().collect();

                ctx.set_fill_style_str(palette.primary);
                ctx.fill_text(&prefix_part, text_x, curr_y).unwrap_or(());

                let prefix_part_w = prefix_part.chars().count() as f64 * char_w;
                ctx.set_fill_style_str(palette.text_main);
                ctx.fill_text(&input_part, text_x + prefix_part_w, curr_y).unwrap_or(());
            }

            // Blinking Text Cursor Block
            if line_idx == wrapped_prompt.len() - 1 && (state.frame_count / 30) % 2 == 0 {
                let cursor_x = text_x + sub_len as f64 * char_w;
                ctx.set_fill_style_str(palette.primary);
                ctx.fill_rect(cursor_x + 1.0, curr_y - 12.0, 7.0, 14.0);
            }
        }
        curr_y += line_height;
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

    let total_content_height = total_rendered_lines as f64 * line_height + 24.0;

    ctx.restore();
    total_content_height
}
