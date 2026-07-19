use web_sys::CanvasRenderingContext2d;
use crate::data::models::UserStats;
use crate::renderer::layout::Rect;
use crate::renderer::palette::{
    COLOR_ACCENT, COLOR_BORDER, COLOR_CODEBERG, COLOR_GITHUB, COLOR_PANEL, COLOR_PRIMARY,
    COLOR_TEXT_MAIN, COLOR_TEXT_MUTED,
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

    // Terminal Container Background Fill (Deep Charcoal)
    ctx.set_fill_style_str(COLOR_PANEL);
    ctx.fill_rect(rect.x, y, rect.width, rect.height);

    // Glowing Neon Orange Border Outline
    ctx.set_stroke_style_str("rgba(255, 107, 0, 0.4)");
    ctx.set_line_width(1.5);
    ctx.stroke_rect(rect.x, y, rect.width, rect.height);

    // Terminal Top Header Bar
    ctx.set_fill_style_str("#161A22");
    ctx.fill_rect(rect.x, y, rect.width, 24.0);

    // Retro Terminal Buttons (Dot Matrix Dots)
    ctx.set_fill_style_str("#FF5F56");
    ctx.fill_rect(rect.x + 12.0, y + 8.0, 8.0, 8.0);
    ctx.set_fill_style_str("#FFBD2E");
    ctx.fill_rect(rect.x + 26.0, y + 8.0, 8.0, 8.0);
    ctx.set_fill_style_str("#27C93F");
    ctx.fill_rect(rect.x + 40.0, y + 8.0, 8.0, 8.0);

    // CLI Terminal Header Path
    ctx.set_font("14px 'VT323', monospace");
    ctx.set_fill_style_str(COLOR_TEXT_MUTED);
    ctx.fill_text("danielpos178@terminal:~", rect.x + 60.0, y + 16.0).unwrap_or(());

    // Dot-Matrix Title Heading with Bracket Accent
    ctx.set_font("bold 30px 'VT323', 'Silkscreen', monospace");
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.fill_text("[DANIEL_POS178]", rect.x + 20.0, y + 58.0).unwrap_or(());

    // Online Status Indicator Tag
    ctx.set_font("16px 'VT323', monospace");
    ctx.set_fill_style_str(COLOR_ACCENT);
    ctx.fill_text("► SYSTEM ONLINE", rect.x + 250.0, y + 54.0).unwrap_or(());

    // Monospace CLI-style body text in light gray
    ctx.set_font("17px 'VT323', monospace");
    ctx.set_fill_style_str(COLOR_TEXT_MAIN);
    ctx.fill_text(
        "software engineer :: open source contributor :: 16-bit retro terminal",
        rect.x + 20.0,
        y + 82.0,
    )
    .unwrap_or(());

    // Decorative Dotted Divider Line
    ctx.set_fill_style_str(COLOR_BORDER);
    let mut dot_x = rect.x + 20.0;
    while dot_x < rect.x + rect.width - 20.0 {
        ctx.fill_rect(dot_x, y + 96.0, 2.0, 2.0);
        dot_x += 8.0;
    }

    // Stats Bar (Monochrome CLI with Neon Orange Accents)
    if let Some(st) = stats {
        let stats_y = y + 122.0;

        ctx.set_font("18px 'VT323', monospace");

        // Total Repos Stat Box
        ctx.set_fill_style_str(COLOR_TEXT_MAIN);
        ctx.fill_text(&format!("REPOS: {}", st.total_repos), rect.x + 20.0, stats_y)
            .unwrap_or(());

        // GitHub Badge Stat
        ctx.set_fill_style_str(COLOR_GITHUB);
        ctx.fill_text(&format!("GITHUB: {}", st.github_repos), rect.x + 140.0, stats_y)
            .unwrap_or(());

        // Codeberg Badge Stat
        ctx.set_fill_style_str(COLOR_CODEBERG);
        ctx.fill_text(&format!("CODEBERG: {}", st.codeberg_repos), rect.x + 270.0, stats_y)
            .unwrap_or(());

        // Total Stars Stat
        ctx.set_fill_style_str(COLOR_PRIMARY);
        ctx.fill_text(&format!("STARS: {}", st.total_stars), rect.x + 410.0, stats_y)
            .unwrap_or(());
    }

    ctx.restore();
}
