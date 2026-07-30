use web_sys::CanvasRenderingContext2d;
use crate::engine::state::AppState;
use crate::renderer::layout::{LayoutConfig, Rect};
use crate::renderer::palette::ThemePreset;

pub fn draw_theme_selector_badge(
    ctx: &CanvasRenderingContext2d,
    layout: &LayoutConfig,
    state: &AppState,
) {
    let y = layout.nav_rect.y - state.scroll_y;
    if y + layout.nav_rect.height < 0.0 {
        return;
    }

    let palette = state.active_palette();
    let rect = &layout.nav_theme_rect;
    let is_hovered = Rect::new(rect.x, y, rect.width, rect.height).contains(state.mouse_x, state.mouse_y);

    ctx.save();

    // Theme Badge Outline Container
    let bg_color = if is_hovered || state.is_theme_menu_open { palette.panel_bg } else { "transparent" };
    ctx.set_fill_style_str(bg_color);
    ctx.fill_rect(rect.x, y, rect.width, rect.height);

    ctx.set_stroke_style_str(if is_hovered || state.is_theme_menu_open { palette.primary } else { palette.border });
    ctx.set_line_width(1.0);
    ctx.stroke_rect(rect.x, y, rect.width, rect.height);

    // Color Swatch Dot Indicator
    ctx.set_fill_style_str(palette.primary);
    ctx.fill_rect(rect.x + 8.0, y + 8.0, 8.0, 8.0);

    ctx.set_fill_style_str(palette.secondary);
    ctx.fill_rect(rect.x + 18.0, y + 8.0, 8.0, 8.0);

    // Active Theme Label
    ctx.set_font("11px 'Share Tech Mono', 'Fira Code', monospace");
    let text_color = if is_hovered || state.is_theme_menu_open { palette.primary } else { palette.text_main };
    ctx.set_fill_style_str(text_color);
    let label = state.current_theme.label();
    ctx.fill_text(label, rect.x + 30.0, y + 16.0).unwrap_or(());

    ctx.restore();
}

pub fn draw_theme_dropdown_menu(
    ctx: &CanvasRenderingContext2d,
    layout: &LayoutConfig,
    state: &AppState,
) {
    if !state.is_theme_menu_open {
        return;
    }

    let y = layout.nav_rect.y - state.scroll_y;
    let rect = &layout.nav_theme_rect;
    let menu_x = rect.x;
    let menu_y = y + rect.height + 4.0;
    let menu_w = 165.0;
    let item_h = 28.0;
    let presets = [
        ThemePreset::SynthwaveSunset,
        ThemePreset::TokyoNight,
        ThemePreset::DraculaDusk,
        ThemePreset::AmberTerminal,
        ThemePreset::MatrixStream,
    ];
    let menu_h = presets.len() as f64 * item_h + 8.0;

    let palette = state.active_palette();
    ctx.save();

    // Dropdown Background Panel & Shadow
    ctx.set_fill_style_str(palette.panel_bg);
    ctx.set_shadow_color("rgba(0, 0, 0, 0.6)");
    ctx.set_shadow_blur(12.0);
    ctx.fill_rect(menu_x, menu_y, menu_w, menu_h);
    ctx.set_shadow_blur(0.0);

    ctx.set_stroke_style_str(palette.primary);
    ctx.set_line_width(1.0);
    ctx.stroke_rect(menu_x, menu_y, menu_w, menu_h);

    // Theme Items
    for (idx, &preset) in presets.iter().enumerate() {
        let item_y = menu_y + 4.0 + idx as f64 * item_h;
        let item_rect = Rect::new(menu_x + 4.0, item_y, menu_w - 8.0, item_h);
        let is_hovered = item_rect.contains(state.mouse_x, state.mouse_y);
        let is_selected = state.current_theme == preset;

        let preset_palette = crate::renderer::palette::ThemePalette::get(preset);

        if is_hovered {
            ctx.set_fill_style_str(palette.border);
            ctx.fill_rect(item_rect.x, item_rect.y, item_rect.width, item_rect.height);
        }

        // Preset Swatch Dots
        ctx.set_fill_style_str(preset_palette.primary);
        ctx.fill_rect(item_rect.x + 8.0, item_rect.y + 10.0, 6.0, 6.0);

        ctx.set_fill_style_str(preset_palette.secondary);
        ctx.fill_rect(item_rect.x + 16.0, item_rect.y + 10.0, 6.0, 6.0);

        // Preset Name Text
        ctx.set_font("11px 'Share Tech Mono', 'Fira Code', monospace");
        let text_color = if is_selected {
            palette.primary
        } else if is_hovered {
            palette.text_main
        } else {
            palette.text_muted
        };
        ctx.set_fill_style_str(text_color);

        let prefix = if is_selected { "> " } else { "  " };
        let text = format!("{}{}", prefix, preset.label());
        ctx.fill_text(&text, item_rect.x + 26.0, item_rect.y + 18.0).unwrap_or(());
    }

    ctx.restore();
}
