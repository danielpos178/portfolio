use web_sys::CanvasRenderingContext2d;
use crate::data::models::UserStats;
use crate::renderer::layout::Rect;
use crate::renderer::palette::{
    COLOR_ACCENT, COLOR_CODEBERG, COLOR_GITHUB, COLOR_PANEL, COLOR_PRIMARY, COLOR_TEXT_MAIN,
    COLOR_TEXT_MUTED,
};

pub fn draw_header(
    ctx: &CanvasRenderingContext2d,
    rect: &Rect,
    stats: Option<&UserStats>,
    scroll_y: f64,
) {
    let y = rect.y - scroll_y;
    if y + rect.height < 0.0 {
        return; // Offscreen
    }

    ctx.save();

    // Profile card container background
    ctx.set_fill_style_str(COLOR_PANEL);
    ctx.fill_rect(rect.x, y, rect.width, rect.height);

    // Glowing border outline
    ctx.set_stroke_style_str("rgba(0, 243, 255, 0.3)");
    ctx.set_line_width(1.5);
    ctx.stroke_rect(rect.x, y, rect.width, rect.height);

    // Header Title
    ctx.set_font("bold 26px monospace");
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.fill_text("danielpos178", rect.x + 24.0, y + 42.0).unwrap_or(());

    // Online Status Indicator Dot & Text
    ctx.set_font("12px monospace");
    ctx.set_fill_style_str(COLOR_ACCENT);
    ctx.fill_rect(rect.x + 220.0, y + 28.0, 8.0, 8.0);
    ctx.fill_text("ONLINE", rect.x + 234.0, y + 36.0).unwrap_or(());

    // Subtitle / Bio tag
    ctx.set_font("14px monospace");
    ctx.set_fill_style_str(COLOR_TEXT_MUTED);
    ctx.fill_text(
        "Software Engineer // Open Source // Rust & WebAssembly Canvas",
        rect.x + 24.0,
        y + 68.0,
    )
    .unwrap_or(());

    // Stats bar below bio
    if let Some(st) = stats {
        let stats_y = y + 105.0;

        // Total Repos Stat Box
        ctx.set_font("13px monospace");
        ctx.set_fill_style_str(COLOR_TEXT_MAIN);
        ctx.fill_text(&format!("REPOS: {}", st.total_repos), rect.x + 24.0, stats_y)
            .unwrap_or(());

        // GitHub Badge Stat
        ctx.set_fill_style_str(COLOR_GITHUB);
        ctx.fill_text(&format!("GITHUB: {}", st.github_repos), rect.x + 150.0, stats_y)
            .unwrap_or(());

        // Codeberg Badge Stat
        ctx.set_fill_style_str(COLOR_CODEBERG);
        ctx.fill_text(&format!("CODEBERG: {}", st.codeberg_repos), rect.x + 280.0, stats_y)
            .unwrap_or(());

        // Total Stars Stat
        ctx.set_fill_style_str(COLOR_PRIMARY);
        ctx.fill_text(&format!("STARS: {}", st.total_stars), rect.x + 420.0, stats_y)
            .unwrap_or(());
    }

    ctx.restore();
}
