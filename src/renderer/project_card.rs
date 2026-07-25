use web_sys::CanvasRenderingContext2d;
use crate::data::models::{Platform, Repository};
use crate::renderer::layout::Rect;
use crate::renderer::palette::{
    COLOR_BORDER, COLOR_CODEBERG, COLOR_GITHUB, COLOR_PANEL, COLOR_PRIMARY, COLOR_TEXT_MAIN,
    COLOR_TEXT_MUTED,
};

pub fn draw_project_card(
    ctx: &CanvasRenderingContext2d,
    rect: &Rect,
    repo: &Repository,
    is_hovered: bool,
    viewport_height: f64,
) {
    if rect.y + rect.height < 0.0 || rect.y > viewport_height {
        return;
    }

    ctx.save();

    ctx.set_fill_style_str(COLOR_PANEL);
    ctx.fill_rect(rect.x, rect.y, rect.width, rect.height);

    if is_hovered {
        ctx.set_stroke_style_str(COLOR_PRIMARY);
        ctx.set_line_width(2.0);
        ctx.set_shadow_color("rgba(255, 102, 0, 0.4)");
        ctx.set_shadow_blur(12.0);
    } else {
        ctx.set_stroke_style_str(COLOR_BORDER);
        ctx.set_line_width(1.0);
        ctx.set_shadow_blur(0.0);
    }
    ctx.stroke_rect(rect.x, rect.y, rect.width, rect.height);
    ctx.set_shadow_blur(0.0);

    let (badge_text, badge_color) = match repo.platform {
        Platform::GitHub => ("GH", COLOR_GITHUB),
        Platform::Codeberg => ("CB", COLOR_CODEBERG),
    };

    let badge_width = 32.0;
    let badge_x = rect.x + rect.width - badge_width - 12.0;
    let badge_y = rect.y + 14.0;

    ctx.set_fill_style_str(badge_color);
    ctx.fill_rect(badge_x, badge_y, badge_width, 18.0);

    ctx.set_font("10px 'Press Start 2P', monospace");
    ctx.set_fill_style_str("#000000");
    ctx.fill_text(badge_text, badge_x + 6.0, badge_y + 13.0).unwrap_or(());

    ctx.set_font("11px 'Press Start 2P', monospace");
    ctx.set_fill_style_str(COLOR_PRIMARY);
    let raw_name = if repo.name.len() > 15 {
        format!("{}...", &repo.name[..13])
    } else {
        repo.name.clone()
    };
    let title = format!("> {}", raw_name);
    ctx.fill_text(&title, rect.x + 14.0, rect.y + 28.0).unwrap_or(());

    ctx.set_font("12px 'Fira Code', monospace");
    ctx.set_fill_style_str(COLOR_TEXT_MAIN);
    if let Some(ref desc) = repo.description {
        let max_len = (rect.width / 8.5) as usize;
        let line1 = desc.as_str();
        if line1.len() > max_len {
            let space_idx = line1[..max_len].rfind(' ').unwrap_or(max_len);
            let (l1, l2) = line1.split_at(space_idx);
            ctx.fill_text(l1, rect.x + 14.0, rect.y + 60.0).unwrap_or(());

            let line2 = l2.trim();
            let l2_trunc = if line2.len() > max_len {
                format!("{}...", &line2[..max_len.saturating_sub(3)])
            } else {
                line2.to_string()
            };
            ctx.fill_text(&l2_trunc, rect.x + 14.0, rect.y + 78.0).unwrap_or(());
        } else {
            ctx.fill_text(line1, rect.x + 14.0, rect.y + 60.0).unwrap_or(());
        }
    } else {
        ctx.set_fill_style_str(COLOR_TEXT_MUTED);
        ctx.fill_text("// no description provided", rect.x + 14.0, rect.y + 60.0).unwrap_or(());
    }

    let footer_y = rect.y + rect.height - 16.0;

    if let Some(ref lang) = repo.language {
        ctx.set_font("12px 'Fira Code', monospace");
        ctx.set_fill_style_str(COLOR_TEXT_MUTED);
        ctx.fill_text(&format!("#{}", lang), rect.x + 14.0, footer_y).unwrap_or(());
    }

    ctx.set_font("12px 'Fira Code', monospace");
    ctx.set_fill_style_str(badge_color);
    let meta = format!("* {}  F {}", repo.stars, repo.forks);
    ctx.fill_text(&meta, rect.x + rect.width - 90.0, footer_y).unwrap_or(());

    ctx.restore();
}
