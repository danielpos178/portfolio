use web_sys::CanvasRenderingContext2d;
use crate::data::models::Repository;
use crate::engine::state::AppState;
use crate::renderer::palette::{COLOR_BORDER, COLOR_PANEL, COLOR_PRIMARY, COLOR_TEXT_MUTED};

pub fn draw_terminal_modal(ctx: &CanvasRenderingContext2d, state: &AppState, repo: &Repository) {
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

    // Window Container (Deep Charcoal Panel & Safety Orange Border)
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

    // 4. Modal Body Scanned Text Content
    let body_x = mx + 24.0;
    let body_y = my + 64.0 - state.modal_scroll_y;
    let body_max_w = mw - 48.0;

    // Clipping Region inside Modal Body
    ctx.begin_path();
    ctx.rect(mx + 2.0, my + 37.0, mw - 4.0, mh - 39.0);
    ctx.clip();

    let mut current_y = body_y;

    // H1 Heading
    ctx.set_font("16px 'Silkscreen', monospace");
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.fill_text(&format!("# {}", repo.name.to_uppercase()), body_x, current_y).unwrap_or(());
    current_y += 28.0;

    // Subheading Metadata
    ctx.set_font("12px 'Fira Code', monospace");
    ctx.set_fill_style_str(COLOR_TEXT_MUTED);
    let lang = repo.language.as_deref().unwrap_or("Plain Text");
    ctx.fill_text(&format!("Primary Language: {} | Stars: {} | Forks: {}", lang, repo.stars, repo.forks), body_x, current_y).unwrap_or(());
    current_y += 24.0;

    // Horizontal Rule
    ctx.set_fill_style_str(COLOR_BORDER);
    ctx.fill_rect(body_x, current_y, body_max_w, 1.0);
    current_y += 20.0;

    // Description Header
    ctx.set_font("13px 'Fira Code', monospace");
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.fill_text("## Description", body_x, current_y).unwrap_or(());
    current_y += 22.0;

    // Description Content
    ctx.set_font("13px 'Fira Code', monospace");
    ctx.set_fill_style_str("#E0E0E0");
    if let Some(ref desc) = repo.description {
        ctx.fill_text(desc, body_x, current_y).unwrap_or(());
    } else {
        ctx.fill_text("No detailed description provided for this repository.", body_x, current_y).unwrap_or(());
    }
    current_y += 32.0;

    // Code Block Example Snippet
    ctx.set_font("13px 'Fira Code', monospace");
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.fill_text("## Quick Start", body_x, current_y).unwrap_or(());
    current_y += 20.0;

    ctx.set_fill_style_str("#04070D");
    ctx.fill_rect(body_x, current_y, body_max_w, 75.0);
    ctx.set_stroke_style_str(COLOR_BORDER);
    ctx.stroke_rect(body_x, current_y, body_max_w, 75.0);

    ctx.set_font("12px 'Fira Code', monospace");
    ctx.set_fill_style_str("#89E051");
    ctx.fill_text(&format!("$ git clone {}", repo.html_url), body_x + 12.0, current_y + 24.0).unwrap_or(());
    ctx.fill_text(&format!("$ cd {}", repo.name), body_x + 12.0, current_y + 44.0).unwrap_or(());
    ctx.fill_text("$ cargo build --release", body_x + 12.0, current_y + 64.0).unwrap_or(());
    current_y += 95.0;

    // External Link Footer Button
    ctx.set_font("12px 'Fira Code', monospace");
    ctx.set_fill_style_str(COLOR_TEXT_MUTED);
    ctx.fill_text("Press [Esc] or click anywhere outside to close window.", body_x, current_y).unwrap_or(());

    ctx.restore();
}
