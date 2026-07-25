use web_sys::CanvasRenderingContext2d;
use crate::data::models::{Platform, Repository};
use crate::engine::state::AppState;
use crate::renderer::palette::{COLOR_BORDER, COLOR_PANEL, COLOR_PRIMARY, COLOR_TEXT_MUTED};

pub fn resolve_relative_url(repo: &Repository, raw_url: &str) -> String {
    if raw_url.starts_with("http://") || raw_url.starts_with("https://") || raw_url.starts_with("data:") {
        return raw_url.to_string();
    }

    let clean_path = raw_url.trim_start_matches("./");
    match repo.platform {
        Platform::GitHub => format!(
            "https://raw.githubusercontent.com/danielpos178/{}/main/{}",
            repo.name, clean_path
        ),
        Platform::Codeberg => format!(
            "https://codeberg.org/danielpos178/{}/raw/branch/main/{}",
            repo.name, clean_path
        ),
    }
}

pub fn draw_terminal_modal(
    ctx: &CanvasRenderingContext2d,
    state: &AppState,
    repo: &Repository,
) -> f64 {
    let vw = state.viewport_width;
    let vh = state.viewport_height;

    ctx.save();

    // 1. Dark Backdrop Overlay
    ctx.set_fill_style_str("rgba(0, 0, 0, 0.85)");
    ctx.fill_rect(0.0, 0.0, vw, vh);

    // 2. Centered Modal Window Bounds
    let mw = (vw * 0.85).min(760.0);
    let mh = (vh * 0.80).min(560.0);
    let mx = (vw - mw) / 2.0;
    let my = (vh - mh) / 2.0;

    // Window Container Panel
    ctx.set_fill_style_str(COLOR_PANEL);
    ctx.fill_rect(mx, my, mw, mh);

    ctx.set_stroke_style_str(COLOR_PRIMARY);
    ctx.set_line_width(2.0);
    ctx.set_shadow_color("rgba(255, 102, 0, 0.3)");
    ctx.set_shadow_blur(16.0);
    ctx.stroke_rect(mx, my, mw, mh);
    ctx.set_shadow_blur(0.0);

    // 3. Terminal Window Header Bar
    ctx.set_fill_style_str("#161A22");
    ctx.fill_rect(mx, my, mw, 36.0);

    // Window Control Dots
    ctx.set_fill_style_str("#FF5F56");
    ctx.fill_rect(mx + 12.0, my + 14.0, 8.0, 8.0);
    ctx.set_fill_style_str("#FFBD2E");
    ctx.fill_rect(mx + 26.0, my + 14.0, 8.0, 8.0);
    ctx.set_fill_style_str("#27C93F");
    ctx.fill_rect(mx + 40.0, my + 14.0, 8.0, 8.0);

    // CLI Title Path
    ctx.set_font("12px 'Fira Code', monospace");
    ctx.set_fill_style_str(COLOR_TEXT_MUTED);
    let title_path = format!("~/projects/{}/README.md", repo.name);
    ctx.fill_text(&title_path, mx + 60.0, my + 22.0).unwrap_or(());

    // Top Right [X] CLOSE Button
    let close_btn_x = mx + mw - 70.0;
    ctx.set_font("11px 'Silkscreen', monospace");
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.fill_text("[X] CLOSE", close_btn_x, my + 22.0).unwrap_or(());

    // Header Separator Line
    ctx.set_fill_style_str(COLOR_BORDER);
    ctx.fill_rect(mx, my + 36.0, mw, 1.0);

    // Clipping Region inside Modal Body Content
    ctx.begin_path();
    ctx.rect(mx + 2.0, my + 37.0, mw - 4.0, mh - 39.0);
    ctx.clip();

    let body_x = mx + 24.0;
    let body_y = my + 64.0 - state.modal_scroll_y;
    let body_max_w = mw - 48.0;

    let mut total_rendered_height = 0.0;

    if state.modal_is_loading {
        let progress = (state.frame_count / 4) % 10;
        let mut bars = String::new();
        for i in 0..10 {
            if i <= progress {
                bars.push('|');
            } else {
                bars.push(' ');
            }
        }
        let loader_str = format!("> FETCHING README.MD... [{}]", bars);

        ctx.set_font("13px 'Fira Code', monospace");
        ctx.set_fill_style_str(COLOR_PRIMARY);
        ctx.fill_text(&loader_str, body_x, my + 120.0).unwrap_or(());
        ctx.restore();
        return 100.0;
    }

    if let Some(Err(ref err_msg)) = state.modal_readme_content {
        ctx.set_font("13px 'Fira Code', monospace");
        ctx.set_fill_style_str("#FF5F56");
        ctx.fill_text(err_msg, body_x, my + 100.0).unwrap_or(());

        ctx.set_fill_style_str(COLOR_TEXT_MUTED);
        ctx.fill_text("Showing repository default description:", body_x, my + 130.0).unwrap_or(());

        ctx.set_fill_style_str("#E0E0E0");
        let desc = repo.description.as_deref().unwrap_or("No description available.");
        ctx.fill_text(desc, body_x, my + 155.0).unwrap_or(());

        ctx.restore();
        return 200.0;
    }

    if let Some(Ok(ref markdown_text)) = state.modal_readme_content {
        let mut current_y = body_y;
        let start_y = body_y;

        let mut in_code_block = false;

        for line in markdown_text.lines() {
            let mut trimmed = line.trim();

            if trimmed.is_empty() {
                current_y += 12.0;
                continue;
            }

            // Image tag handling <img src="..."> or ![alt](url)
            if trimmed.contains("<img") || trimmed.starts_with("![") {
                let img_url = if let Some(src_idx) = trimmed.find("src=\"") {
                    let rest = &trimmed[src_idx + 5..];
                    if let Some(end_quote) = rest.find('"') {
                        &rest[..end_quote]
                    } else {
                        ""
                    }
                } else if let Some(open_paren) = trimmed.find('(') {
                    if let Some(close_paren) = trimmed.find(')') {
                        &trimmed[open_paren + 1..close_paren]
                    } else {
                        ""
                    }
                } else {
                    ""
                };

                let resolved = resolve_relative_url(repo, img_url);

                ctx.set_font("12px 'Fira Code', monospace");
                ctx.set_fill_style_str(COLOR_PRIMARY);
                ctx.fill_text(&format!("► [IMAGE ASSET: {}]", resolved), body_x, current_y)
                    .unwrap_or(());
                current_y += 24.0;
                continue;
            }

            // Raw HTML Container Tag Stripping & Inner Text Extraction
            if trimmed.starts_with('<') && trimmed.ends_with('>') && !trimmed.contains(" ") {
                continue; // Skip structural tags like <div>, </div>, <p>, </p>, <details>, </details>
            }

            if trimmed.starts_with("<div") || trimmed.starts_with("<p") || trimmed.starts_with("<h") {
                if let Some(open_idx) = trimmed.find('>') {
                    if let Some(close_idx) = trimmed.rfind('<') {
                        if close_idx > open_idx {
                            trimmed = trimmed[open_idx + 1..close_idx].trim();
                        } else {
                            trimmed = trimmed[open_idx + 1..].trim();
                        }
                    } else {
                        trimmed = trimmed[open_idx + 1..].trim();
                    }
                }
            }

            if trimmed.starts_with("```") {
                in_code_block = !in_code_block;
                current_y += 6.0;
                continue;
            }

            if in_code_block {
                ctx.set_fill_style_str("#04070D");
                ctx.fill_rect(body_x, current_y - 14.0, body_max_w, 20.0);

                ctx.set_font("12px 'Fira Code', monospace");
                ctx.set_fill_style_str("#89E051");
                ctx.fill_text(line, body_x + 8.0, current_y).unwrap_or(());
                current_y += 20.0;
                continue;
            }

            if trimmed.starts_with("# ") {
                ctx.set_font("15px 'Silkscreen', monospace");
                ctx.set_fill_style_str(COLOR_PRIMARY);
                ctx.fill_text(&line[2..], body_x, current_y).unwrap_or(());
                current_y += 28.0;
            } else if trimmed.starts_with("## ") {
                ctx.set_font("14px 'Fira Code', monospace");
                ctx.set_fill_style_str(COLOR_PRIMARY);
                ctx.fill_text(&line[3..], body_x, current_y).unwrap_or(());
                current_y += 24.0;
            } else if trimmed.starts_with("### ") {
                ctx.set_font("13px 'Fira Code', monospace");
                ctx.set_fill_style_str("#3A90FF");
                ctx.fill_text(&line[4..], body_x, current_y).unwrap_or(());
                current_y += 22.0;
            } else if trimmed.starts_with("- ") || trimmed.starts_with("* ") {
                ctx.set_font("12px 'Fira Code', monospace");
                ctx.set_fill_style_str("#E0E0E0");
                let bullet_text = format!("► {}", &line[2..]);
                ctx.fill_text(&bullet_text, body_x + 12.0, current_y).unwrap_or(());
                current_y += 20.0;
            } else if !trimmed.is_empty() {
                ctx.set_font("12px 'Fira Code', monospace");
                ctx.set_fill_style_str("#E0E0E0");

                let max_chars = (body_max_w / 7.5) as usize;
                if line.len() > max_chars {
                    let mut start = 0;
                    while start < line.len() {
                        let end = (start + max_chars).min(line.len());
                        let chunk = &line[start..end];
                        ctx.fill_text(chunk, body_x, current_y).unwrap_or(());
                        current_y += 18.0;
                        start = end;
                    }
                } else {
                    ctx.fill_text(line, body_x, current_y).unwrap_or(());
                    current_y += 20.0;
                }
            } else {
                current_y += 12.0;
            }
        }

        total_rendered_height = current_y - start_y;
    }

    ctx.restore();

    total_rendered_height
}
