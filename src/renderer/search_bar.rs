use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;
use crate::renderer::layout::{LayoutConfig, Rect};
use crate::renderer::palette::{COLOR_BORDER, COLOR_PRIMARY};

pub fn draw_search_and_filter_bar(
    ctx: &CanvasRenderingContext2d,
    layout: &LayoutConfig,
    state: &AppState,
) {
    let y = layout.search_bar_rect.y - state.scroll_y;
    if y + 100.0 < 0.0 || y > state.viewport_height {
        return;
    }

    let palette = state.active_palette();
    ctx.save();
    let rect = Rect::new(layout.search_bar_rect.x, y, layout.search_bar_rect.width, layout.search_bar_rect.height);

    // 1. Draw Search Input Box Container
    ctx.set_fill_style_str(palette.panel_bg);
    ctx.fill_rect(rect.x, rect.y, rect.width, rect.height);

    let border_color = if state.is_search_focused {
        palette.primary
    } else {
        palette.border
    };
    ctx.set_stroke_style_str(border_color);
    ctx.set_line_width(1.5);
    ctx.stroke_rect(rect.x, rect.y, rect.width, rect.height);

    // 2. Render Search Prompt Prefix Icon [Q]
    ctx.set_font("13px 'Share Tech Mono', 'VT323', monospace");
    ctx.set_fill_style_str(palette.primary);
    ctx.fill_text("SEARCH >", rect.x + 12.0, rect.y + 23.0).unwrap_or(());

    // 3. Render Query Text or Muted Placeholder
    ctx.set_font("14px 'Share Tech Mono', 'Fira Code', monospace");
    if state.search_query.is_empty() {
        ctx.set_fill_style_str(palette.text_muted);
        let placeholder = if state.is_search_focused {
            "Type keyword to filter..."
        } else {
            "Filter projects... (press '/' to focus)"
        };
        ctx.fill_text(placeholder, rect.x + 105.0, rect.y + 23.0).unwrap_or(());
    } else {
        ctx.set_fill_style_str(palette.text_main);
        ctx.fill_text(&state.search_query, rect.x + 105.0, rect.y + 23.0).unwrap_or(());
    }

    // 4. Render Blinking Text Cursor when Focused
    if state.is_search_focused && (state.frame_count / 30) % 2 == 0 {
        let text_width = state.search_query.len() as f64 * 8.2;
        let cursor_x = rect.x + 106.0 + text_width;
        ctx.set_fill_style_str(palette.primary);
        ctx.fill_rect(cursor_x, rect.y + 10.0, 2.0, 16.0);
    }

    // 5. Render Clear [X] Button when Search Text is Non-Empty
    if !state.search_query.is_empty() {
        let clear_x = rect.x + rect.width - 32.0;
        let clear_rect = Rect::new(clear_x, rect.y + 6.0, 24.0, 24.0);
        let is_clear_hovered = clear_rect.contains(state.mouse_x, state.mouse_y);
        ctx.set_font("12px 'Share Tech Mono', 'Fira Code', monospace");
        let clear_color = if is_clear_hovered { palette.primary } else { palette.text_muted };
        ctx.set_fill_style_str(clear_color);
        ctx.fill_text("[X]", clear_x + 2.0, rect.y + 22.0).unwrap_or(());
    }

    // 6. Render Language Filter Tags Row
    let lang_y = layout.language_tags_rect.y - state.scroll_y;
    let available_langs = state.get_available_languages();

    ctx.set_font("12px 'Share Tech Mono', 'Fira Code', monospace");
    ctx.set_fill_style_str(palette.text_muted);
    ctx.fill_text("LANGS:", layout.container_x, lang_y + 18.0).unwrap_or(());

    let mut tag_x = layout.container_x + 58.0;
    for (lang_name, count) in available_langs.iter().take(6) {
        let label = format!("{} ({})", lang_name, count);
        let text_width = label.len() as f64 * 8.0;
        let pill_width = text_width + 16.0;
        let pill_rect = Rect::new(tag_x, lang_y + 2.0, pill_width, 22.0);

        let is_selected = state.selected_language.as_deref() == Some(lang_name);
        let is_hovered = pill_rect.contains(state.mouse_x, state.mouse_y);

        if is_selected {
            ctx.set_fill_style_str(palette.border);
            ctx.fill_rect(pill_rect.x, pill_rect.y, pill_rect.width, pill_rect.height);
            ctx.set_stroke_style_str(palette.primary);
            ctx.set_line_width(1.2);
            ctx.stroke_rect(pill_rect.x, pill_rect.y, pill_rect.width, pill_rect.height);
            ctx.set_fill_style_str(palette.primary);
        } else if is_hovered {
            ctx.set_fill_style_str(palette.panel_bg);
            ctx.fill_rect(pill_rect.x, pill_rect.y, pill_rect.width, pill_rect.height);
            ctx.set_stroke_style_str(palette.text_muted);
            ctx.set_line_width(1.0);
            ctx.stroke_rect(pill_rect.x, pill_rect.y, pill_rect.width, pill_rect.height);
            ctx.set_fill_style_str(palette.text_main);
        } else {
            ctx.set_fill_style_str(palette.panel_bg);
            ctx.fill_rect(pill_rect.x, pill_rect.y, pill_rect.width, pill_rect.height);
            ctx.set_stroke_style_str(palette.border);
            ctx.set_line_width(1.0);
            ctx.stroke_rect(pill_rect.x, pill_rect.y, pill_rect.width, pill_rect.height);
            ctx.set_fill_style_str(palette.text_muted);
        }

        ctx.fill_text(&label, pill_rect.x + 8.0, lang_y + 17.0).unwrap_or(());
        tag_x += pill_width + 8.0;
    }

    // 7. Render Sort Mode Toggle Button
    let sort_y = layout.sort_dropdown_rect.y - state.scroll_y;
    let sort_rect = Rect::new(
        layout.sort_dropdown_rect.x,
        sort_y,
        layout.sort_dropdown_rect.width,
        layout.sort_dropdown_rect.height,
    );
    let is_sort_hovered = sort_rect.contains(state.mouse_x, state.mouse_y);

    ctx.set_fill_style_str(palette.panel_bg);
    ctx.fill_rect(sort_rect.x, sort_rect.y, sort_rect.width, sort_rect.height);

    let sort_border = if is_sort_hovered || state.is_sort_menu_open {
        palette.primary
    } else {
        palette.border
    };
    ctx.set_stroke_style_str(sort_border);
    ctx.set_line_width(1.2);
    ctx.stroke_rect(sort_rect.x, sort_rect.y, sort_rect.width, sort_rect.height);

    ctx.set_font("12px 'Share Tech Mono', 'Fira Code', monospace");
    let sort_color = if is_sort_hovered || state.is_sort_menu_open { palette.primary } else { palette.text_main };
    ctx.set_fill_style_str(sort_color);
    let sort_label = format!("SORT: {} v", state.sort_mode_label());
    ctx.fill_text(&sort_label, sort_rect.x + 10.0, sort_rect.y + 22.0).unwrap_or(());

    // 8. Render Sort Dropdown Options Menu Overlay when Active
    if state.is_sort_menu_open {
        let menu_y = sort_rect.y + sort_rect.height + 4.0;
        let menu_w = sort_rect.width;
        let menu_h = 120.0;
        let menu_rect = Rect::new(sort_rect.x, menu_y, menu_w, menu_h);

        ctx.set_fill_style_str(palette.panel_bg);
        ctx.fill_rect(menu_rect.x, menu_rect.y, menu_rect.width, menu_rect.height);
        ctx.set_stroke_style_str(palette.primary);
        ctx.set_line_width(1.2);
        ctx.stroke_rect(menu_rect.x, menu_rect.y, menu_rect.width, menu_rect.height);

        let options = [
            (crate::engine::state::SortMode::StarsDesc, "⭐ STARS"),
            (crate::engine::state::SortMode::UpdatedDesc, "🕒 UPDATED"),
            (crate::engine::state::SortMode::NameAsc, "🔤 NAME"),
            (crate::engine::state::SortMode::ForksDesc, "🍴 FORKS"),
        ];

        for (idx, (mode, opt_label)) in options.iter().enumerate() {
            let item_y = menu_rect.y + idx as f64 * 28.0;
            let item_rect = Rect::new(menu_rect.x, item_y, menu_rect.width, 28.0);
            let is_item_hovered = item_rect.contains(state.mouse_x, state.mouse_y);
            let is_item_active = state.sort_mode == *mode;

            if is_item_active {
                ctx.set_fill_style_str(palette.border);
                ctx.fill_rect(item_rect.x, item_rect.y, item_rect.width, item_rect.height);
                ctx.set_fill_style_str(palette.primary);
            } else if is_item_hovered {
                ctx.set_fill_style_str(palette.panel_bg);
                ctx.fill_rect(item_rect.x, item_rect.y, item_rect.width, item_rect.height);
                ctx.set_fill_style_str(palette.text_main);
            } else {
                ctx.set_fill_style_str(palette.text_muted);
            }

            ctx.set_font("12px 'Share Tech Mono', 'Fira Code', monospace");
            ctx.fill_text(opt_label, item_rect.x + 10.0, item_y + 18.0).unwrap_or(());
        }
    }

    ctx.restore();
}

pub fn draw_empty_search_state(
    ctx: &CanvasRenderingContext2d,
    layout: &LayoutConfig,
    scroll_y: f64,
    query: &str,
) {
    let y = layout.language_tags_rect.y + layout.language_tags_rect.height + 40.0 - scroll_y;

    ctx.save();
    let container = Rect::new(layout.container_x, y, layout.container_width, 100.0);

    ctx.set_fill_style_str("#0D0E15");
    ctx.fill_rect(container.x, container.y, container.width, container.height);

    ctx.set_stroke_style_str(COLOR_BORDER);
    ctx.set_line_width(1.0);
    ctx.stroke_rect(container.x, container.y, container.width, container.height);

    ctx.set_font("16px 'VT323', 'Share Tech Mono', monospace");
    ctx.set_fill_style_str(COLOR_PRIMARY);
    ctx.fill_text("[!] NO MATCHING PROJECTS FOUND", container.x + 24.0, container.y + 42.0).unwrap_or(());

    ctx.set_font("13px 'Share Tech Mono', 'Fira Code', monospace");
    ctx.set_fill_style_str("#9CA3AF");
    let msg = format!("No repositories match query '{}'. Press Esc to clear filter.", query);
    ctx.fill_text(&msg, container.x + 24.0, container.y + 68.0).unwrap_or(());

    ctx.restore();
}
