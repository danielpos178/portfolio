use web_sys::CanvasRenderingContext2d;
use crate::data::models::UserStats;
use crate::engine::state::AppState;
use crate::renderer::layout::LayoutConfig;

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

    let is_small = layout.container_width < 600.0;
    let font_size = if is_small { "11px" } else { "13px" };
    ctx.set_font(&format!("{} 'Fira Code', monospace", font_size));

    // Only render ~/ prompt tag when not on small mobile (theme badge takes top-left on small mobile)
    if !is_small {
        ctx.set_fill_style_str(palette.primary);
        ctx.fill_text("~/", layout.nav_rect.x, y + 17.0).unwrap_or(());
    }

    // AUDIO Equalizer / Mute Toggle Button
    let audio_color = if hover == NavHover::Audio { palette.primary } else { palette.text_main };
    ctx.set_fill_style_str(audio_color);
    if audio_muted {
        let mute_text = if is_small { "[MUTE]" } else { "[MUTED]" };
        ctx.fill_text(mute_text, layout.nav_audio_rect.x, y + 17.0).unwrap_or(());
    } else {
        let bar_x = layout.nav_audio_rect.x;
        let base_y = y + 15.0;
        let t = state.frame_count as f64 * 0.15;
        let heights = [
            ((t * 1.2).sin() * 3.0 + 4.0).clamp(2.0, 7.0),
            ((t * 0.8 + 1.0).sin() * 4.0 + 5.0).clamp(2.0, 8.0),
            ((t * 1.5 + 2.0).sin() * 3.0 + 4.0).clamp(2.0, 7.0),
        ];
        for (i, &h) in heights.iter().enumerate() {
            ctx.fill_rect(bar_x + i as f64 * 3.0, base_y - h, 2.0, h);
        }
        let text_offset = if is_small { 11.0 } else { 16.0 };
        let audio_label = if is_small { "AUD" } else { "AUDIO" };
        ctx.fill_text(audio_label, bar_x + text_offset, y + 17.0).unwrap_or(());
    }

    // Slash Separator 0
    let sep0_offset = if is_small { 36.0 } else { 62.0 };
    ctx.set_fill_style_str(palette.text_muted);
    ctx.fill_text("/", layout.nav_audio_rect.x + sep0_offset, y + 17.0).unwrap_or(());

    // GITHUB Link
    let gh_color = if hover == NavHover::Github { palette.primary } else { palette.text_main };
    ctx.set_fill_style_str(gh_color);
    let gh_label = if is_small { "GH" } else { "GITHUB" };
    ctx.fill_text(gh_label, layout.nav_github_rect.x, y + 17.0).unwrap_or(());

    // Slash Separator 1
    let sep1_offset = if is_small { 20.0 } else { 56.0 };
    ctx.set_fill_style_str(palette.text_muted);
    ctx.fill_text("/", layout.nav_github_rect.x + sep1_offset, y + 17.0).unwrap_or(());

    // CODEBERG Link
    let cb_color = if hover == NavHover::Codeberg { palette.primary } else { palette.text_main };
    ctx.set_fill_style_str(cb_color);
    let cb_label = if is_small { "CB" } else { "CODEBERG" };
    ctx.fill_text(cb_label, layout.nav_codeberg_rect.x, y + 17.0).unwrap_or(());

    // Slash Separator 2
    let sep2_offset = if is_small { 20.0 } else { 72.0 };
    ctx.set_fill_style_str(palette.text_muted);
    ctx.fill_text("/", layout.nav_codeberg_rect.x + sep2_offset, y + 17.0).unwrap_or(());

    // EMAIL Link
    let email_color = if hover == NavHover::Email { palette.primary } else { palette.text_main };
    ctx.set_fill_style_str(email_color);
    let email_label = if is_small { "MAIL" } else { "EMAIL" };
    ctx.fill_text(email_label, layout.nav_email_rect.x, y + 17.0).unwrap_or(());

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

    let is_small = layout.container_width < 600.0;

    // 1. Main Header [DANIEL POSTELNICU]
    let title_font = if is_small { "18px 'DotGothic16', 'Silkscreen', monospace" } else { "24px 'DotGothic16', 'Silkscreen', monospace" };
    ctx.set_font(title_font);
    ctx.set_fill_style_str(palette.text_main);
    ctx.fill_text("[DANIEL POSTELNICU]", left_x, left_y + 26.0).unwrap_or(());

    // 2. Subtitle: SOFTWARE ENGINEER & OPEN SOURCE CONTRIBUTOR
    let is_narrow_phone = layout.container_width < 450.0;
    if is_narrow_phone {
        ctx.set_font("10px 'Silkscreen', monospace");
        ctx.set_fill_style_str(palette.primary);
        ctx.fill_text("SOFTWARE ENGINEER &", left_x, left_y + 44.0).unwrap_or(());
        ctx.fill_text("OPEN SOURCE CONTRIBUTOR", left_x, left_y + 58.0).unwrap_or(());
    } else {
        let sub_font = if is_small { "10.5px 'Silkscreen', monospace" } else { "13px 'Silkscreen', monospace" };
        ctx.set_font(sub_font);
        ctx.set_fill_style_str(palette.primary);
        ctx.fill_text("SOFTWARE ENGINEER & OPEN SOURCE CONTRIBUTOR", left_x, left_y + 50.0).unwrap_or(());
    }

    // 3. Bio Paragraphs: Monospace All-Caps
    let bio_font = if is_small { "12px 'Share Tech Mono', 'Fira Code', monospace" } else { "14px 'Share Tech Mono', 'Fira Code', monospace" };
    ctx.set_font(bio_font);
    ctx.set_fill_style_str(palette.text_main);

    let desktop_about_lines = [
        "PASSIONATE SOFTWARE ENGINEER BUILDING HIGH-PERFORMANCE",
        "WEB APPS, WEBASSEMBLY GRAPHIC ENGINES, AND OPEN SOURCE",
        "TOOLS WITH RUST, TYPESCRIPT, AND C. FOCUSED ON CLEAN",
        "CODE, RETRO DIGITAL AESTHETICS, AND FAST UX.",
    ];

    let mobile_about_lines = [
        "PASSIONATE SOFTWARE ENGINEER BUILDING",
        "HIGH-PERFORMANCE WEB APPS, WEBASSEMBLY",
        "GRAPHIC ENGINES, AND OPEN SOURCE TOOLS",
        "WITH RUST, TYPESCRIPT, AND C. FOCUSED",
        "ON CLEAN CODE & FAST UX.",
    ];

    let about_lines: &[&str] = if is_small { &mobile_about_lines } else { &desktop_about_lines };
    let line_height = if is_small { 20.0 } else { 24.0 };
    let bio_start_y = if is_narrow_phone { left_y + 88.0 } else { left_y + 82.0 };

    for (idx, line) in about_lines.iter().enumerate() {
        ctx.fill_text(line, left_x, bio_start_y + idx as f64 * line_height).unwrap_or(());
    }

    // 4. Horizontal / 2x2 Stats Row
    if let Some(st) = stats {
        let stats_start_y = bio_start_y + about_lines.len() as f64 * line_height + 18.0;
        let stat_font = if is_small { "11px 'Share Tech Mono', 'Fira Code', monospace" } else { "13px 'Share Tech Mono', 'Fira Code', monospace" };
        ctx.set_font(stat_font);

        if is_small {
            let col_gap = (layout.container_width * 0.48).max(125.0);
            // Row 1: REPOS & GITHUB
            ctx.set_fill_style_str(palette.text_main);
            ctx.fill_text(&format!("REPOS: {}", st.total_repos), left_x, stats_start_y).unwrap_or(());

            ctx.set_fill_style_str(palette.primary);
            ctx.fill_text(&format!("GITHUB: {}", st.github_repos), left_x + col_gap, stats_start_y).unwrap_or(());

            // Row 2: CODEBERG & STARS
            let row2_y = stats_start_y + 20.0;
            ctx.set_fill_style_str(palette.secondary);
            ctx.fill_text(&format!("CODEBERG: {}", st.codeberg_repos), left_x, row2_y).unwrap_or(());

            ctx.set_fill_style_str(palette.primary);
            ctx.fill_text(&format!("STARS: {}", st.total_stars), left_x + col_gap, row2_y).unwrap_or(());
        } else {
            let col_gap = 105.0;
            ctx.set_fill_style_str(palette.text_main);
            ctx.fill_text(&format!("REPOS: {}", st.total_repos), left_x, stats_start_y).unwrap_or(());

            ctx.set_fill_style_str(palette.primary);
            ctx.fill_text(&format!("GITHUB: {}", st.github_repos), left_x + col_gap, stats_start_y).unwrap_or(());

            ctx.set_fill_style_str(palette.secondary);
            ctx.fill_text(&format!("CODEBERG: {}", st.codeberg_repos), left_x + col_gap * 2.1, stats_start_y).unwrap_or(());

            ctx.set_fill_style_str(palette.primary);
            ctx.fill_text(&format!("STARS: {}", st.total_stars), left_x + col_gap * 3.4, stats_start_y).unwrap_or(());
        }
    }

    // 5. Text-Only Scroll Prompt (SCROLL v) Centered at Bottom of Section 1
    let scroll_y_pos = layout.scroll_indicator_rect.y - scroll_y;
    let bounce = ((state.frame_count as f64 * 0.08).sin() * 4.0).abs();

    ctx.set_font("12px 'Silkscreen', monospace");
    ctx.set_fill_style_str(palette.primary);
    ctx.fill_text("SCROLL v", layout.scroll_indicator_rect.x + 20.0, scroll_y_pos + bounce).unwrap_or(());

    ctx.restore();
}

pub fn draw_projects_header(ctx: &CanvasRenderingContext2d, layout: &LayoutConfig, state: &AppState) {
    let y = layout.projects_section_y - state.scroll_y;
    if y + 40.0 < 0.0 {
        return;
    }

    let palette = state.active_palette();
    ctx.save();

    let is_small = layout.container_width < 600.0;
    let font_size = if is_small { "13px 'Silkscreen', monospace" } else { "16px 'Silkscreen', monospace" };
    ctx.set_font(font_size);
    ctx.set_fill_style_str(palette.primary);
    ctx.fill_text("[PROJECTS SHOWCASE]", layout.container_x, y + 20.0).unwrap_or(());

    ctx.set_fill_style_str(palette.border);
    let dot_start_offset = if is_small { 200.0 } else { 260.0 };
    let mut dot_x = layout.container_x + dot_start_offset;
    while dot_x < layout.container_x + layout.container_width {
        ctx.fill_rect(dot_x, y + 14.0, 2.0, 2.0);
        dot_x += 8.0;
    }

    ctx.restore();
}
