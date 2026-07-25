use web_sys::CanvasRenderingContext2d;
use crate::data::models::UserStats;
use crate::engine::state::AppState;
use crate::renderer::layout::LayoutConfig;
use crate::renderer::palette::{
    COLOR_BORDER, COLOR_CODEBERG, COLOR_GITHUB, COLOR_PRIMARY, COLOR_TEXT_MUTED,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavHover {
    None,
    Github,
    Codeberg,
    Email,
}

pub fn draw_top_nav(
    ctx: &CanvasRenderingContext2d,
    layout: &LayoutConfig,
    scroll_y: f64,
    hover: NavHover,
) {
    let y = layout.nav_rect.y - scroll_y;
    if y + layout.nav_rect.height < 0.0 {
        return;
    }

    ctx.save();

    // Top Bar Brand Logo
    ctx.set_font("12px 'Press Start 2P', monospace");
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.fill_text("[DANIEL_POS178]", layout.nav_rect.x, y + 20.0).unwrap_or(());

    // Navigation Links (GITHUB / CODEBERG / EMAIL)
    ctx.set_font("14px 'Fira Code', monospace");

    // GITHUB Link
    let gh_color = if hover == NavHover::Github { COLOR_PRIMARY } else { "#E0E0E0" };
    ctx.set_fill_style_str(gh_color);
    ctx.fill_text("GITHUB", layout.nav_github_rect.x, y + 20.0).unwrap_or(());

    // Slash Separator 1
    ctx.set_fill_style_str(COLOR_TEXT_MUTED);
    ctx.fill_text("/", layout.nav_github_rect.x + 56.0, y + 20.0).unwrap_or(());

    // CODEBERG Link
    let cb_color = if hover == NavHover::Codeberg { COLOR_PRIMARY } else { "#E0E0E0" };
    ctx.set_fill_style_str(cb_color);
    ctx.fill_text("CODEBERG", layout.nav_codeberg_rect.x, y + 20.0).unwrap_or(());

    // Slash Separator 2
    ctx.set_fill_style_str(COLOR_TEXT_MUTED);
    ctx.fill_text("/", layout.nav_codeberg_rect.x + 72.0, y + 20.0).unwrap_or(());

    // EMAIL Link
    let email_color = if hover == NavHover::Email { COLOR_PRIMARY } else { "#E0E0E0" };
    ctx.set_fill_style_str(email_color);
    ctx.fill_text("EMAIL", layout.nav_email_rect.x, y + 20.0).unwrap_or(());

    ctx.restore();
}

pub fn draw_monochrome_landmark(ctx: &CanvasRenderingContext2d, x: f64, y: f64) {
    ctx.save();
    ctx.set_stroke_style_str("#4B5563");
    ctx.set_line_width(1.5);

    // Architectural Landmark Vector Motif (Dedicated Middle Slot)
    ctx.begin_path();

    // Central Spire
    ctx.stroke_rect(x + 20.0, y + 20.0, 40.0, 50.0);
    ctx.stroke_rect(x + 30.0, y + 5.0, 20.0, 15.0);
    ctx.move_to(x + 40.0, y + 5.0);
    ctx.line_to(x + 40.0, y - 8.0);

    // Grid details
    ctx.move_to(x + 25.0, y + 35.0);
    ctx.line_to(x + 55.0, y + 35.0);
    ctx.move_to(x + 25.0, y + 50.0);
    ctx.line_to(x + 55.0, y + 50.0);

    // Side Wings
    ctx.stroke_rect(x, y + 38.0, 20.0, 32.0);
    ctx.stroke_rect(x + 60.0, y + 38.0, 20.0, 32.0);

    ctx.stroke();
    ctx.restore();
}

pub fn draw_hero_about_section(
    ctx: &CanvasRenderingContext2d,
    layout: &LayoutConfig,
    stats: Option<&UserStats>,
    scroll_y: f64,
    state: &AppState,
) {
    let y = layout.hero_rect.y - scroll_y;
    if y + layout.hero_rect.height < 0.0 {
        return;
    }

    ctx.save();

    let left_x = layout.hero_left_rect.x;
    let left_y = layout.hero_left_rect.y - scroll_y;

    // 1. TOP: Single [DANIEL_POS178] Primary Header
    ctx.set_font("16px 'Press Start 2P', monospace");
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.fill_text("[DANIEL_POS178]", left_x, left_y + 20.0).unwrap_or(());

    // 2. MIDDLE: Architectural Vector Graphic (Dedicated Vertical Space)
    draw_monochrome_landmark(ctx, left_x, left_y + 40.0);

    // 3. BOTTOM: Subheading & High-Contrast Bio Body Text
    let text_start_y = left_y + 140.0;

    ctx.set_font("13px 'Fira Code', monospace");
    ctx.set_fill_style_str(COLOR_TEXT_MUTED);
    ctx.fill_text("software engineer & open source contributor", left_x, text_start_y).unwrap_or(());

    ctx.set_font("13px 'Fira Code', monospace");
    ctx.set_fill_style_str("#E0E0E0");

    let about_lines = [
        "Passionate software engineer building high-performance",
        "web apps, WebAssembly graphic engines, and open source",
        "tools with Rust, TypeScript, and C. Focused on clean",
        "code, retro digital aesthetics, and fast UX.",
    ];

    let line_height = 24.0;
    for (idx, line) in about_lines.iter().enumerate() {
        ctx.fill_text(line, left_x, text_start_y + 32.0 + idx as f64 * line_height)
            .unwrap_or(());
    }

    // Stats Bar (Bright Orange Accent)
    if let Some(st) = stats {
        let stats_y = text_start_y + 32.0 + about_lines.len() as f64 * line_height + 24.0;
        ctx.set_font("13px 'Fira Code', monospace");

        ctx.set_fill_style_str("#E0E0E0");
        ctx.fill_text(&format!("REPOS: {}", st.total_repos), left_x, stats_y).unwrap_or(());

        ctx.set_fill_style_str(COLOR_PRIMARY);
        ctx.fill_text(&format!("GITHUB: {}", st.github_repos), left_x + 110.0, stats_y).unwrap_or(());

        ctx.set_fill_style_str(COLOR_CODEBERG);
        ctx.fill_text(&format!("CODEBERG: {}", st.codeberg_repos), left_x + 230.0, stats_y).unwrap_or(());

        ctx.set_fill_style_str(COLOR_PRIMARY);
        ctx.fill_text(&format!("STARS: {}", st.total_stars), left_x + 360.0, stats_y).unwrap_or(());
    }

    // Text-based Scroll Indicator ([ SCROLL v ])
    let scroll_y_pos = layout.scroll_indicator_rect.y - scroll_y;
    let bounce = ((state.frame_count as f64 * 0.08).sin() * 4.0).abs();

    ctx.set_font("12px 'Press Start 2P', monospace");
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.fill_text("[ SCROLL v ]", layout.scroll_indicator_rect.x, scroll_y_pos + bounce).unwrap_or(());

    ctx.restore();
}

pub fn draw_projects_header(ctx: &CanvasRenderingContext2d, layout: &LayoutConfig, scroll_y: f64) {
    let y = layout.projects_section_y - scroll_y;
    if y + 40.0 < 0.0 {
        return;
    }

    ctx.save();

    ctx.set_font("14px 'Press Start 2P', monospace");
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.fill_text("[PROJECTS SHOWCASE]", layout.container_x, y + 20.0).unwrap_or(());

    ctx.set_fill_style_str(COLOR_BORDER);
    let mut dot_x = layout.container_x + 260.0;
    while dot_x < layout.container_x + layout.container_width {
        ctx.fill_rect(dot_x, y + 14.0, 2.0, 2.0);
        dot_x += 8.0;
    }

    ctx.restore();
}
