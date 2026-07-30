use web_sys::CanvasRenderingContext2d;
use crate::data::models::{Platform, Repository};
use crate::renderer::layout::Rect;

pub fn draw_project_card(
    ctx: &CanvasRenderingContext2d,
    rect: &Rect,
    repo: &Repository,
    is_hovered: bool,
    viewport_height: f64,
    state: &crate::engine::state::AppState,
) {
    if rect.y + rect.height < 0.0 || rect.y > viewport_height {
        return;
    }

    let palette = state.active_palette();
    ctx.save();

    let active_skill = state.hovered_skill.as_deref().or(state.selected_skill.as_deref());
    let is_skill_matched = active_skill
        .map(|s| state.repo_matches_skill(repo, s))
        .unwrap_or(false);

    // Card background panel
    ctx.set_fill_style_str(if is_skill_matched { palette.border } else { palette.panel_bg });
    ctx.fill_rect(rect.x, rect.y, rect.width, rect.height);

    // Border line & primary / secondary glow highlight
    if is_hovered {
        ctx.set_stroke_style_str(palette.primary);
        ctx.set_line_width(2.0);
        let shadow_str = palette.primary_rgb.to_rgba_string(0.4);
        ctx.set_shadow_color(&shadow_str);
        ctx.set_shadow_blur(14.0);
    } else if is_skill_matched {
        ctx.set_stroke_style_str(palette.secondary);
        ctx.set_line_width(1.5);
        let shadow_str = palette.primary_rgb.to_rgba_string(0.3);
        ctx.set_shadow_color(&shadow_str);
        ctx.set_shadow_blur(10.0);
    } else {
        ctx.set_stroke_style_str(palette.border);
        ctx.set_line_width(1.0);
        ctx.set_shadow_blur(0.0);
    }
    ctx.stroke_rect(rect.x, rect.y, rect.width, rect.height);
    ctx.set_shadow_blur(0.0);

    // Platform Badge Tag (Top Right Pixel Tag)
    let (badge_text, badge_color) = match repo.platform {
        Platform::GitHub => ("GH", palette.primary),
        Platform::Codeberg => ("CB", palette.secondary),
    };

    let badge_width = 32.0;
    let badge_x = rect.x + rect.width - badge_width - 12.0;
    let badge_y = rect.y + 14.0;

    ctx.set_fill_style_str(badge_color);
    ctx.fill_rect(badge_x, badge_y, badge_width, 18.0);

    ctx.set_font("11px 'Share Tech Mono', 'Fira Code', monospace");
    ctx.set_fill_style_str(palette.background);
    ctx.fill_text(badge_text, badge_x + 6.0, badge_y + 13.0).unwrap_or(());

    // PRIMARY VISUAL ELEMENT 1: Project Name Title in Dynamic Palette Monospace Font
    ctx.set_font("14px 'Share Tech Mono', 'Fira Code', monospace");
    ctx.set_fill_style_str(palette.primary);
    let raw_name = if repo.name.len() > 15 {
        format!("{}...", &repo.name[..13])
    } else {
        repo.name.clone()
    };
    let title = format!("> {}", raw_name);
    ctx.fill_text(&title, rect.x + 14.0, rect.y + 28.0).unwrap_or(());

    // PRIMARY VISUAL ELEMENT 2: High Contrast Description Copy
    ctx.set_font("13px 'Share Tech Mono', 'Fira Code', monospace");
    ctx.set_fill_style_str(palette.text_main);
    if let Some(ref desc) = repo.description {
        let max_len = (rect.width / 9.0) as usize;
        let line1 = desc.as_str();
        if line1.len() > max_len {
            let space_idx = line1[..max_len].rfind(' ').unwrap_or(max_len);
            let (l1, l2) = line1.split_at(space_idx);
            ctx.fill_text(l1, rect.x + 14.0, rect.y + 58.0).unwrap_or(());

            let line2 = l2.trim();
            let l2_trunc = if line2.len() > max_len {
                format!("{}...", &line2[..max_len.saturating_sub(3)])
            } else {
                line2.to_string()
            };
            ctx.fill_text(&l2_trunc, rect.x + 14.0, rect.y + 78.0).unwrap_or(());
        } else {
            ctx.fill_text(line1, rect.x + 14.0, rect.y + 58.0).unwrap_or(());
        }
    } else {
        ctx.set_fill_style_str(palette.text_muted);
        ctx.fill_text("// no description provided", rect.x + 14.0, rect.y + 58.0).unwrap_or(());
    }

    // Language Color Dot & Name
    let lang_color = repo.get_language_color();
    if let Some(ref lang) = repo.language {
        ctx.set_fill_style_str(lang_color);
        ctx.begin_path();
        ctx.arc(rect.x + 18.0, rect.y + 112.0, 4.5, 0.0, 6.28).unwrap_or(());
        ctx.fill();

        ctx.set_font("13px 'Share Tech Mono', 'Fira Code', monospace");
        ctx.set_fill_style_str(palette.text_main);
        ctx.fill_text(lang, rect.x + 28.0, rect.y + 116.0).unwrap_or(());
    }

    // Matching Skill Tag Badge (e.g., #RUST)
    if is_skill_matched {
        if let Some(skill_name) = active_skill {
            ctx.set_font("12px 'Share Tech Mono', 'Fira Code', monospace");
            ctx.set_fill_style_str(palette.secondary);
            let tag_str = format!("#{}", skill_name.to_uppercase());
            ctx.fill_text(&tag_str, rect.x + 110.0, rect.y + 116.0).unwrap_or(());
        }
    }

    // SECONDARY METADATA GROUP: Muted Color for License & Date
    ctx.set_font("12px 'Share Tech Mono', 'Fira Code', monospace");
    ctx.set_fill_style_str(palette.text_muted);

    let license_badge = repo.formatted_license();
    ctx.fill_text(&license_badge, rect.x + 14.0, rect.y + rect.height - 15.0).unwrap_or(());

    // Secondary Metadata Metrics (Stars, Forks, Last Updated Date)
    let meta = match (repo.stars, repo.forks) {
        (s, f) if s > 0 && f > 0 => format!("* {} F {} | {}", s, f, repo.formatted_updated_at()),
        (s, _) if s > 0 => format!("* {} | {}", s, repo.formatted_updated_at()),
        (_, f) if f > 0 => format!("F {} | {}", f, repo.formatted_updated_at()),
        _ => repo.formatted_updated_at(),
    };
    ctx.fill_text(&meta, rect.x + rect.width - 165.0, rect.y + 116.0).unwrap_or(());

    // [ VIEW README ] Retro Button (Bottom Right)
    let btn_w = 125.0;
    let btn_h = 26.0;
    let btn_x = rect.x + rect.width - btn_w - 12.0;
    let btn_y = rect.y + rect.height - btn_h - 10.0;

    if is_hovered {
        let hover_bg = palette.primary_rgb.to_rgba_string(0.15);
        ctx.set_fill_style_str(&hover_bg);
        ctx.fill_rect(btn_x, btn_y, btn_w, btn_h);
        ctx.set_stroke_style_str(palette.primary);
        ctx.set_line_width(1.5);
    } else {
        ctx.set_fill_style_str(palette.panel_bg);
        ctx.fill_rect(btn_x, btn_y, btn_w, btn_h);
        ctx.set_stroke_style_str(palette.border);
        ctx.set_line_width(1.0);
    }
    ctx.stroke_rect(btn_x, btn_y, btn_w, btn_h);

    ctx.set_font("12px 'Share Tech Mono', 'Fira Code', monospace");
    ctx.set_fill_style_str(if is_hovered { palette.primary } else { palette.text_main });
    ctx.fill_text("[ VIEW README ]", btn_x + 8.0, btn_y + 17.0).unwrap_or(());

    ctx.restore();
}
