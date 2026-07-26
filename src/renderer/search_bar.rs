use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;
use crate::renderer::layout::{LayoutConfig, Rect};
use crate::renderer::palette::{COLOR_BACKGROUND, COLOR_BORDER, COLOR_PRIMARY};

pub fn draw_search_and_filter_bar(
    ctx: &CanvasRenderingContext2d,
    layout: &LayoutConfig,
    state: &AppState,
) {
    let y = layout.search_bar_rect.y - state.scroll_y;
    if y + 100.0 < 0.0 || y > state.viewport_height {
        return;
    }

    ctx.save();
    let rect = Rect::new(layout.search_bar_rect.x, y, layout.search_bar_rect.width, layout.search_bar_rect.height);

    // 1. Draw Search Input Box Container
    ctx.set_fill_style_str("#0D0E15");
    ctx.fill_rect(rect.x, rect.y, rect.width, rect.height);

    let border_color = if state.is_search_focused {
        COLOR_PRIMARY
    } else {
        COLOR_BORDER
    };
    ctx.set_stroke_style_str(border_color);
    ctx.set_line_width(1.5);
    ctx.stroke_rect(rect.x, rect.y, rect.width, rect.height);

    // 2. Render Search Prompt Prefix Icon [Q]
    ctx.set_font("12px 'Silkscreen', monospace");
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.fill_text("SEARCH >", rect.x + 12.0, rect.y + 22.0).unwrap_or(());

    // 3. Render Query Text or Muted Placeholder
    ctx.set_font("13px 'Fira Code', monospace");
    if state.search_query.is_empty() {
        ctx.set_fill_style_str("#6B7280");
        let placeholder = if state.is_search_focused {
            "Type keyword to filter..."
        } else {
            "Filter projects... (press '/' to focus)"
        };
        ctx.fill_text(placeholder, rect.x + 95.0, rect.y + 22.0).unwrap_or(());
    } else {
        ctx.set_fill_style_str("#E0E0E0");
        ctx.fill_text(&state.search_query, rect.x + 95.0, rect.y + 22.0).unwrap_or(());
    }

    ctx.restore();
}
