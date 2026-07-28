use web_sys::CanvasRenderingContext2d;
use crate::data::models::UserStats;
use crate::engine::state::AppState;
use crate::renderer::layout::LayoutConfig;
use crate::renderer::palette::{
    COLOR_BORDER, COLOR_CODEBERG, COLOR_PRIMARY, COLOR_TEXT_MUTED,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavHover {
    None,
    Audio,
    Github,
    Codeberg,
    Email,
}

pub fn draw_top_nav(
    ctx: &CanvasRenderingContext2d,
    layout: &LayoutConfig,
    hover: NavHover,
    audio_muted: bool,
    state: &AppState,
) {
    let y = layout.nav_rect.y - state.scroll_y;
    if y + layout.nav_rect.height < 0.0 {
        return;
    }

    let palette = state.active_palette();
    ctx.save();

    // Far Top-Left ~/ CLI Prompt Tag
    ctx.set_font("14px 'Fira Code', monospace");
    ctx.set_fill_style_str(palette.primary);
    ctx.fill_text("~/", layout.nav_rect.x, y + 20.0).unwrap_or(());

    // Far Top-Right Navigation Links (AUDIO / GITHUB / CODEBERG / EMAIL)
    ctx.set_font("14px 'Fira Code', monospace");

    // AUDIO Equalizer / Mute Toggle Button
    let audio_color = if hover == NavHover::Audio { palette.primary } else { palette.text_main };
    ctx.set_fill_style_str(audio_color);
    if audio_muted {
        ctx.fill_text("[MUTED]", layout.nav_audio_rect.x, y + 20.0).unwrap_or(());
    } else {
        let bar_x = layout.nav_audio_rect.x;
        let base_y = y + 18.0;
        let t = state.frame_count as f64 * 0.15;
        let heights = [
            ((t * 1.2).sin() * 4.0 + 6.0).clamp(2.0, 10.0),
            ((t * 0.8 + 1.0).sin() * 5.0 + 7.0).clamp(2.0, 11.0),
            ((t * 1.5 + 2.0).sin() * 4.0 + 5.0).clamp(2.0, 9.0),
            ((t * 1.0 + 3.0).sin() * 4.0 + 6.0).clamp(2.0, 10.0),
        ];
        for (i, &h) in heights.iter().enumerate() {
            ctx.fill_rect(bar_x + i as f64 * 4.0, base_y - h, 2.5, h);
        }
        ctx.fill_text("AUDIO", bar_x + 18.0, y + 20.0).unwrap_or(());
    }

    // Slash Separator 0
    ctx.set_fill_style_str(palette.text_muted);
    ctx.fill_text("/", layout.nav_audio_rect.x + 62.0, y + 20.0).unwrap_or(());

    // GITHUB Link
    let gh_color = if hover == NavHover::Github { palette.primary } else { palette.text_main };
    ctx.set_fill_style_str(gh_color);
    ctx.fill_text("GITHUB", layout.nav_github_rect.x, y + 20.0).unwrap_or(());

    // Slash Separator 1
    ctx.set_fill_style_str(palette.text_muted);
    ctx.fill_text("/", layout.nav_github_rect.x + 56.0, y + 20.0).unwrap_or(());

    // CODEBERG Link
    let cb_color = if hover == NavHover::Codeberg { palette.primary } else { palette.text_main };
    ctx.set_fill_style_str(cb_color);
    ctx.fill_text("CODEBERG", layout.nav_codeberg_rect.x, y + 20.0).unwrap_or(());

    // Slash Separator 2
    ctx.set_fill_style_str(palette.text_muted);
    ctx.fill_text("/", layout.nav_codeberg_rect.x + 72.0, y + 20.0).unwrap_or(());

    // EMAIL Link
    let email_color = if hover == NavHover::Email { palette.primary } else { palette.text_main };
    ctx.set_fill_style_str(email_color);
    ctx.fill_text("EMAIL", layout.nav_email_rect.x, y + 20.0).unwrap_or(());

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

    let palette = state.active_palette();
    ctx.save();

    let left_x = layout.hero_left_rect.x;
    let left_y = layout.hero_left_rect.y - scroll_y;

    // 1. Streamlined Main Header [DANIEL POSTELNICU] directly under top navigation ~/
    ctx.set_font("20px 'DotGothic16', 'Silkscreen', monospace");
    ctx.set_fill_style_str(palette.text_main);
    ctx.fill_text("[DANIEL POSTELNICU]", left_x, left_y + 24.0).unwrap_or(());

    // 2. Subtitle: SOFTWARE ENGINEER & OPEN SOURCE CONTRIBUTOR
    ctx.set_font("12px 'Silkscreen', monospace");
    ctx.set_fill_style_str(palette.primary);
    ctx.fill_text("SOFTWARE ENGINEER & OPEN SOURCE CONTRIBUTOR", left_x, left_y + 48.0).unwrap_or(());

    // 3. Bio Paragraphs: Monospace All-Caps with Wide Line-Height (1.6)
    ctx.set_font("12px 'Fira Code', monospace");
    ctx.set_fill_style_str(palette.text_main);

    let about_lines = [
        "PASSIONATE SOFTWARE ENGINEER BUILDING HIGH-PERFORMANCE",
        "WEB APPS, WEBASSEMBLY GRAPHIC ENGINES, AND OPEN SOURCE",
        "TOOLS WITH RUST, TYPESCRIPT, AND C. FOCUSED ON CLEAN",
        "CODE, RETRO DIGITAL AESTHETICS, AND FAST UX.",
    ];

    let line_height = 22.0;
    for (idx, line) in about_lines.iter().enumerate() {
        ctx.fill_text(line, left_x, left_y + 90.0 + idx as f64 * line_height)
            .unwrap_or(());
    }

    // 4. Horizontal Stats Row
    if let Some(st) = stats {
        let stats_y = left_y + 90.0 + about_lines.len() as f64 * line_height + 24.0;
        ctx.set_font("12px 'Fira Code', monospace");

        let col_gap = 100.0;
        ctx.set_fill_style_str(palette.text_main);
        ctx.fill_text(&format!("REPOS: {}", st.total_repos), left_x, stats_y).unwrap_or(());

        ctx.set_fill_style_str(palette.primary);
        ctx.fill_text(&format!("GITHUB: {}", st.github_repos), left_x + col_gap, stats_y).unwrap_or(());

        ctx.set_fill_style_str(COLOR_CODEBERG);
        ctx.fill_text(&format!("CODEBERG: {}", st.codeberg_repos), left_x + col_gap * 2.1, stats_y).unwrap_or(());

        ctx.set_fill_style_str(palette.primary);
        ctx.fill_text(&format!("STARS: {}", st.total_stars), left_x + col_gap * 3.4, stats_y).unwrap_or(());
    }

    // 5. Text-Only Scroll Prompt (SCROLL v) Centered at Bottom of Section 1
    let scroll_y_pos = layout.scroll_indicator_rect.y - scroll_y;
    let bounce = ((state.frame_count as f64 * 0.08).sin() * 4.0).abs();

    ctx.set_font("11px 'Silkscreen', monospace");
    ctx.set_fill_style_str(palette.primary);
    ctx.fill_text("SCROLL v", layout.scroll_indicator_rect.x + 25.0, scroll_y_pos + bounce).unwrap_or(());

    ctx.restore();
}

pub fn draw_projects_header(ctx: &CanvasRenderingContext2d, layout: &LayoutConfig, state: &AppState) {
    let y = layout.projects_section_y - state.scroll_y;
    if y + 40.0 < 0.0 {
        return;
    }

    let palette = state.active_palette();
    ctx.save();

    ctx.set_font("14px 'Silkscreen', monospace");
    ctx.set_fill_style_str(palette.primary);
    ctx.fill_text("[PROJECTS SHOWCASE]", layout.container_x, y + 20.0).unwrap_or(());

    ctx.set_fill_style_str(palette.border);
    let mut dot_x = layout.container_x + 260.0;
    while dot_x < layout.container_x + layout.container_width {
        ctx.fill_rect(dot_x, y + 14.0, 2.0, 2.0);
        dot_x += 8.0;
    }

    ctx.restore();
}
