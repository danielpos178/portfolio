use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;
use crate::renderer::layout::LayoutConfig;

use crate::renderer::layout::Rect;

pub fn draw_theme_selector(
    ctx: &CanvasRenderingContext2d,
    layout: &LayoutConfig,
    state: &AppState,
) {
    let palette = state.active_palette();
    let y = layout.nav_theme_rect.y - state.scroll_y;
    if y + 36.0 < 0.0 || y > state.viewport_height {
        return;
    }

    ctx.save();
    let rect = Rect::new(layout.nav_theme_rect.x, y, layout.nav_theme_rect.width, layout.nav_theme_rect.height);
    let is_hovered = rect.contains(state.mouse_x, state.mouse_y);

    // Render Top Nav Theme Button Container
    ctx.set_fill_style_str(palette.panel_bg);
    ctx.fill_rect(rect.x, rect.y, rect.width, rect.height);

    let border_color = if is_hovered || state.is_theme_menu_open { palette.primary } else { palette.border };
    ctx.set_stroke_style_str(border_color);
    ctx.set_line_width(1.0);
    ctx.stroke_rect(rect.x, rect.y, rect.width, rect.height);

    // Button Label Text & Color Preview Dot
    ctx.set_fill_style_str(palette.primary);
    ctx.begin_path();
    ctx.arc(rect.x + 8.0, rect.y + 12.0, 3.5, 0.0, 6.28).unwrap_or(());
    ctx.fill();

    ctx.set_font("10px 'Silkscreen', monospace");
    let text_color = if is_hovered || state.is_theme_menu_open { palette.primary } else { palette.text_main };
    ctx.set_fill_style_str(text_color);
    let label = format!("{} v", state.current_theme.label());
    ctx.fill_text(&label, rect.x + 16.0, rect.y + 16.0).unwrap_or(());

    // Render Theme Dropdown Selection Menu Overlay
    if state.is_theme_menu_open {
        let menu_y = rect.y + rect.height + 4.0;
        let menu_w = 145.0;
        let menu_h = 140.0;
        let menu_rect = Rect::new(rect.x, menu_y, menu_w, menu_h);

        ctx.set_fill_style_str(palette.panel_bg);
        ctx.fill_rect(menu_rect.x, menu_rect.y, menu_rect.width, menu_rect.height);

        ctx.set_stroke_style_str(palette.primary);
        ctx.set_line_width(1.2);
        ctx.stroke_rect(menu_rect.x, menu_rect.y, menu_rect.width, menu_rect.height);

        let themes = [
            crate::renderer::palette::ThemePreset::SynthwaveOrange,
            crate::renderer::palette::ThemePreset::CyberpunkNeon,
            crate::renderer::palette::ThemePreset::MatrixGreen,
            crate::renderer::palette::ThemePreset::SolarizedDark,
            crate::renderer::palette::ThemePreset::NordicMidnight,
        ];

        for (idx, theme) in themes.iter().enumerate() {
            let item_y = menu_rect.y + idx as f64 * 26.0 + 4.0;
            let item_rect = Rect::new(menu_rect.x + 4.0, item_y, menu_rect.width - 8.0, 24.0);
            let is_item_hovered = item_rect.contains(state.mouse_x, state.mouse_y);
            let is_item_active = state.current_theme == *theme;

            if is_item_active {
                ctx.set_fill_style_str("#1E1B2E");
                ctx.fill_rect(item_rect.x, item_rect.y, item_rect.width, item_rect.height);
            } else if is_item_hovered {
                ctx.set_fill_style_str("#151622");
                ctx.fill_rect(item_rect.x, item_rect.y, item_rect.width, item_rect.height);
            }

            // Theme Item Color Swatch Dot
            let item_palette = crate::renderer::palette::ThemePalette::get(*theme);
            ctx.set_fill_style_str(item_palette.primary);
            ctx.begin_path();
            ctx.arc(item_rect.x + 10.0, item_y + 12.0, 3.5, 0.0, 6.28).unwrap_or(());
            ctx.fill();

            ctx.set_font("10px 'Silkscreen', monospace");
            let item_text_color = if is_item_active { palette.primary } else if is_item_hovered { palette.text_main } else { palette.text_muted };
            ctx.set_fill_style_str(item_text_color);
            let item_label = theme.label();
            ctx.fill_text(item_label, item_rect.x + 20.0, item_y + 16.0).unwrap_or(());

            if is_item_active {
                ctx.fill_text("*", item_rect.x + item_rect.width - 12.0, item_y + 16.0).unwrap_or(());
            }
        }
    }

    ctx.restore();
}
