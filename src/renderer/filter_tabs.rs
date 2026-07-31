use web_sys::CanvasRenderingContext2d;
use crate::engine::state::{AppState, FilterTab};
use crate::renderer::layout::Rect;

pub fn draw_filter_tabs(
    ctx: &CanvasRenderingContext2d,
    rect: &Rect,
    active_filter: FilterTab,
    state: &AppState,
    all_count: usize,
    gh_count: usize,
    cb_count: usize,
) -> (Rect, Rect, Rect) {
    let y = rect.y - state.scroll_y;
    let palette = state.active_palette();

    ctx.save();

    let is_small = rect.width < 500.0;
    let tab_height = 34.0;
    let gap = if is_small { 6.0 } else { 12.0 };

    let (tab_all_rect, tab_gh_rect, tab_cb_rect) = if is_small {
        let tab_w = (rect.width - gap * 2.0) / 3.0;
        (
            Rect::new(rect.x, y, tab_w, tab_height),
            Rect::new(rect.x + tab_w + gap, y, tab_w, tab_height),
            Rect::new(rect.x + (tab_w + gap) * 2.0, y, tab_w, tab_height),
        )
    } else {
        let tab_width = 110.0;
        (
            Rect::new(rect.x, y, tab_width, tab_height),
            Rect::new(rect.x + tab_width + gap, y, tab_width + 10.0, tab_height),
            Rect::new(rect.x + (tab_width + gap) * 2.0 + 10.0, y, tab_width + 20.0, tab_height),
        )
    };

    let label_all = format!("ALL ({})", all_count);
    let label_gh = if is_small { format!("GH ({})", gh_count) } else { format!("GITHUB ({})", gh_count) };
    let label_cb = if is_small { format!("CB ({})", cb_count) } else { format!("CODEBERG ({})", cb_count) };

    let tabs = [
        (&tab_all_rect, FilterTab::All, label_all, palette.primary),
        (&tab_gh_rect, FilterTab::GitHub, label_gh, palette.primary),
        (&tab_cb_rect, FilterTab::Codeberg, label_cb, "#3A90FF"),
    ];

    for (tab_rect, filter_type, label, accent_color) in tabs {
        let is_active = active_filter == filter_type;

        ctx.set_fill_style_str(if is_active { palette.border } else { palette.panel_bg });
        ctx.fill_rect(tab_rect.x, tab_rect.y, tab_rect.width, tab_rect.height);

        if is_active {
            ctx.set_stroke_style_str(accent_color);
            ctx.set_line_width(2.0);
        } else {
            ctx.set_stroke_style_str(palette.border);
            ctx.set_line_width(1.0);
        }
        ctx.stroke_rect(tab_rect.x, tab_rect.y, tab_rect.width, tab_rect.height);

        let font_size = if is_small { "12px" } else { "14px" };
        let font_str = if is_active {
            format!("bold {} 'Share Tech Mono', 'Fira Code', monospace", font_size)
        } else {
            format!("{} 'Share Tech Mono', 'Fira Code', monospace", font_size)
        };
        ctx.set_font(&font_str);
        ctx.set_fill_style_str(if is_active { accent_color } else { palette.text_muted });

        if is_small {
            ctx.set_text_align("center");
            ctx.fill_text(&label, tab_rect.x + tab_rect.width / 2.0, tab_rect.y + 21.0).unwrap_or(());
            ctx.set_text_align("left");
        } else {
            ctx.fill_text(&label, tab_rect.x + 12.0, tab_rect.y + 21.0).unwrap_or(());
        }
    }

    ctx.restore();

    (tab_all_rect, tab_gh_rect, tab_cb_rect)
}
