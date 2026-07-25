use web_sys::CanvasRenderingContext2d;
use crate::engine::state::FilterTab;
use crate::renderer::layout::Rect;
use crate::renderer::palette::{
    COLOR_BORDER, COLOR_CODEBERG, COLOR_GITHUB, COLOR_PANEL, COLOR_PRIMARY, COLOR_TEXT_MUTED,
};

pub fn draw_filter_tabs(
    ctx: &CanvasRenderingContext2d,
    rect: &Rect,
    active_filter: FilterTab,
    scroll_y: f64,
    all_count: usize,
    gh_count: usize,
    cb_count: usize,
) -> (Rect, Rect, Rect) {
    let y = rect.y - scroll_y;

    ctx.save();

    let tab_width = 110.0;
    let tab_height = 34.0;
    let gap = 12.0;

    let tab_all_rect = Rect::new(rect.x, y, tab_width, tab_height);
    let tab_gh_rect = Rect::new(rect.x + tab_width + gap, y, tab_width + 10.0, tab_height);
    let tab_cb_rect = Rect::new(rect.x + (tab_width + gap) * 2.0 + 10.0, y, tab_width + 20.0, tab_height);

    let tabs = [
        (&tab_all_rect, FilterTab::All, format!("ALL ({})", all_count), COLOR_PRIMARY),
        (&tab_gh_rect, FilterTab::GitHub, format!("GITHUB ({})", gh_count), COLOR_GITHUB),
        (&tab_cb_rect, FilterTab::Codeberg, format!("CODEBERG ({})", cb_count), COLOR_CODEBERG),
    ];

    for (tab_rect, filter_type, label, accent_color) in tabs {
        let is_active = active_filter == filter_type;

        ctx.set_fill_style_str(if is_active { "rgba(18, 24, 38, 0.9)" } else { COLOR_PANEL });
        ctx.fill_rect(tab_rect.x, tab_rect.y, tab_rect.width, tab_rect.height);

        if is_active {
            ctx.set_stroke_style_str(accent_color);
            ctx.set_line_width(2.0);
        } else {
            ctx.set_stroke_style_str(COLOR_BORDER);
            ctx.set_line_width(1.0);
        }
        ctx.stroke_rect(tab_rect.x, tab_rect.y, tab_rect.width, tab_rect.height);

        ctx.set_font(if is_active { "bold 13px 'Fira Code', monospace" } else { "13px 'Fira Code', monospace" });
        ctx.set_fill_style_str(if is_active { accent_color } else { COLOR_TEXT_MUTED });
        ctx.fill_text(&label, tab_rect.x + 12.0, tab_rect.y + 21.0).unwrap_or(());
    }

    ctx.restore();

    (tab_all_rect, tab_gh_rect, tab_cb_rect)
}
