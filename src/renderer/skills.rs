use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;
use crate::renderer::layout::LayoutConfig;



pub fn draw_skill_matrix(
    ctx: &CanvasRenderingContext2d,
    layout: &LayoutConfig,
    state: &AppState,
) {
    let y = layout.skills_section_rect.y - state.scroll_y;
    if y + layout.skills_section_rect.height < 0.0 || y > state.viewport_height {
        return;
    }

    let palette = state.active_palette();
    ctx.save();

    // 1. Render Section Header Title [TECH MATRIX & CORE PROFICIENCY]
    ctx.set_font("15px 'Silkscreen', monospace");
    ctx.set_fill_style_str(palette.primary);
    ctx.fill_text("[TECH MATRIX & CORE PROFICIENCY]", layout.container_x, y + 16.0).unwrap_or(());

    if let Some(ref active_skill) = state.selected_skill {
        let btn_x = layout.container_x + 340.0;
        let btn_rect = crate::renderer::layout::Rect::new(btn_x, y + 2.0, 160.0, 20.0);
        let is_hovered = btn_rect.contains(state.mouse_x, state.mouse_y);

        ctx.set_font("12px 'Share Tech Mono', 'Fira Code', monospace");
        let btn_color = if is_hovered { palette.primary } else { palette.text_muted };
        ctx.set_fill_style_str(btn_color);
        let btn_label = format!("[CLEAR: {} X]", active_skill.to_uppercase());
        ctx.fill_text(&btn_label, btn_x, y + 16.0).unwrap_or(());
    }

    // 2. Render Retro Dotted Horizontal Divider
    ctx.set_stroke_style_str(palette.border);
    ctx.set_line_width(1.0);
    ctx.begin_path();
    ctx.set_line_dash(&js_sys::Array::of2(&4.into(), &4.into())).unwrap_or(());
    ctx.move_to(layout.container_x + 330.0, y + 12.0);
    ctx.line_to(layout.container_x + layout.container_width, y + 12.0);
    ctx.stroke();
    ctx.set_line_dash(&js_sys::Array::new()).unwrap_or(());

    // 3. Render Skill Cards Matrix
    let skills = AppState::get_skills();
    let max_repo_count = state
        .data
        .as_ref()
        .map(|d| {
            skills
                .iter()
                .map(|s| d.repos.iter().filter(|r| state.repo_matches_skill(r, s.name)).count())
                .max()
                .unwrap_or(1)
        })
        .unwrap_or(1)
        .max(1);

    for (idx, skill) in skills.iter().enumerate() {
        if idx >= layout.skill_item_rects.len() {
            break;
        }
        let base_rect = layout.skill_item_rects[idx];
        let rect = crate::renderer::layout::Rect::new(base_rect.x, base_rect.y - state.scroll_y, base_rect.width, base_rect.height);

        let is_selected = state.selected_skill.as_deref() == Some(skill.name);
        let is_hovered = state.hovered_skill.as_deref() == Some(skill.name)
            || rect.contains(state.mouse_x, state.mouse_y);

        // Fill skill card panel
        let bg_color = if is_selected {
            palette.border
        } else if is_hovered {
            palette.panel_bg
        } else {
            palette.panel_bg
        };
        ctx.set_fill_style_str(bg_color);
        ctx.fill_rect(rect.x, rect.y, rect.width, rect.height);

        let border_color = if is_selected {
            palette.primary
        } else if is_hovered {
            palette.text_muted
        } else {
            palette.border
        };
        ctx.set_stroke_style_str(border_color);
        ctx.set_line_width(if is_selected { 1.5 } else { 1.0 });
        ctx.stroke_rect(rect.x, rect.y, rect.width, rect.height);

        if is_hovered && !is_selected {
            ctx.set_stroke_style_str(palette.primary);
            ctx.set_line_width(1.5);
            ctx.begin_path();
            ctx.move_to(rect.x, rect.y + 6.0);
            ctx.line_to(rect.x, rect.y);
            ctx.line_to(rect.x + 6.0, rect.y);
            ctx.stroke();
        }

        // Icon Badge Tag (e.g., [RS], [WA])
        ctx.set_font("12px 'Share Tech Mono', 'Fira Code', monospace");
        ctx.set_fill_style_str(palette.primary);
        let tag_str = format!("[{}]", skill.icon_tag);
        ctx.fill_text(&tag_str, rect.x + 10.0, rect.y + 20.0).unwrap_or(());

        // Skill Name Title
        ctx.set_font("14px 'Share Tech Mono', 'Fira Code', monospace");
        let name_color = if is_selected { palette.primary } else if is_hovered { palette.text_main } else { palette.text_muted };
        ctx.set_fill_style_str(name_color);
        let tag_offset = skill.icon_tag.len() as f64 * 8.5 + 22.0;
        ctx.fill_text(skill.name, rect.x + tag_offset + 4.0, rect.y + 20.0).unwrap_or(());

        // Matching Project Repos Count Badge
        let match_count = state
            .data
            .as_ref()
            .map(|d| d.repos.iter().filter(|r| state.repo_matches_skill(r, skill.name)).count())
            .unwrap_or(0);
        if match_count > 0 {
            ctx.set_font("12px 'Share Tech Mono', 'Fira Code', monospace");
            ctx.set_fill_style_str(palette.text_muted);
            ctx.set_text_align("right");
            let count_str = format!("({} repos)", match_count);
            ctx.fill_text(&count_str, rect.x + rect.width - 10.0, rect.y + 20.0).unwrap_or(());
            ctx.set_text_align("left");
        }

        let level_pct = if match_count > 0 {
            (45.0 + (match_count as f64 / max_repo_count as f64) * 50.0).round() as u32
        } else {
            skill.level_pct
        };

        // Progress Bar Track & Neon Fill
        let bar_x = rect.x + 10.0;
        let bar_y = rect.y + 32.0;
        let bar_max_w = (rect.width - 60.0).max(40.0);
        let bar_h = 12.0;

        ctx.set_fill_style_str(palette.background);
        ctx.fill_rect(bar_x, bar_y, bar_max_w, bar_h);
        ctx.set_stroke_style_str(palette.border);
        ctx.set_line_width(1.0);
        ctx.stroke_rect(bar_x, bar_y, bar_max_w, bar_h);

        let anim_factor = ((state.frame_count as f64 * 0.05).sin() * 0.05 + 0.95).clamp(0.0, 1.0);
        let fill_w = bar_max_w * (level_pct as f64 / 100.0) * anim_factor;
        let bar_fill_color = if is_selected || is_hovered { palette.primary } else { palette.secondary };
        ctx.set_fill_style_str(bar_fill_color);
        ctx.fill_rect(bar_x + 1.0, bar_y + 1.0, (fill_w - 2.0).max(0.0), bar_h - 2.0);

        // Level Percentage Indicator Text (e.g. 95%)
        ctx.set_font("12px 'Share Tech Mono', 'Fira Code', monospace");
        let pct_color = if is_selected { palette.primary } else { palette.text_muted };
        ctx.set_fill_style_str(pct_color);
        ctx.set_text_align("right");
        let pct_str = format!("{}%", level_pct);
        ctx.fill_text(&pct_str, rect.x + rect.width - 10.0, bar_y + 10.0).unwrap_or(());
        ctx.set_text_align("left");
    }

    ctx.restore();
}
