use std::cell::RefCell;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlImageElement};
use crate::engine::state::AppState;
use crate::renderer::palette::COLOR_PRIMARY;

thread_local! {
    static HERO_SVG_IMAGE: RefCell<Option<HtmlImageElement>> = RefCell::new(None);
    static HERO_SVG_LOADED: RefCell<bool> = RefCell::new(false);
}

pub fn draw_pixel_workstation(
    ctx: &CanvasRenderingContext2d,
    _state: &AppState,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) {
    if width < 180.0 || height < 140.0 {
        return;
    }

    ctx.save();

    // Enable vector crisp rendering for hero CRT SVG artwork
    ctx.set_image_smoothing_enabled(true);

    let is_loaded = HERO_SVG_LOADED.with(|l| *l.borrow());

    if !is_loaded {
        HERO_SVG_IMAGE.with(|img_slot| {
            if img_slot.borrow().is_none() {
                if let Ok(img) = HtmlImageElement::new() {
                    let onload = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
                        HERO_SVG_LOADED.with(|l| *l.borrow_mut() = true);
                    });
                    img.set_onload(Some(onload.as_ref().unchecked_ref()));
                    onload.forget();
                    img.set_src("./static/hero.svg");
                    *img_slot.borrow_mut() = Some(img);
                }
            }
        });
    }

    let mut drawn = false;

    if is_loaded {
        HERO_SVG_IMAGE.with(|img_slot| {
            if let Some(ref img) = *img_slot.borrow() {
                let img_w = 400.0;
                let img_h = 320.0;

                let scale = (width / img_w).min(height / img_h).min(1.15);
                let draw_w = img_w * scale;
                let draw_h = img_h * scale;

                let draw_x = x + (width - draw_w) / 2.0;
                let draw_y = y + (height - draw_h) / 2.0;

                if ctx
                    .draw_image_with_html_image_element_and_dw_and_dh(img, draw_x, draw_y, draw_w, draw_h)
                    .is_ok()
                {
                    drawn = true;
                }
            }
        });
    }

    if !drawn {
        // High-contrast retro procedural fallback while SVG initializes
        let scale = (width / 400.0).min(height / 320.0).min(1.15);
        let draw_w = 400.0 * scale;
        let draw_h = 320.0 * scale;
        let draw_x = x + (width - draw_w) / 2.0;
        let draw_y = y + (height - draw_h) / 2.0;

        let mon_x = draw_x + 64.0 * scale;
        let mon_y = draw_y + 24.0 * scale;
        let mon_w = 272.0 * scale;
        let mon_h = 228.0 * scale;

        ctx.set_fill_style_str("#161920");
        ctx.fill_rect(mon_x, mon_y, mon_w, mon_h);
        ctx.set_stroke_style_str(COLOR_PRIMARY);
        ctx.set_line_width(2.0);
        ctx.stroke_rect(mon_x, mon_y, mon_w, mon_h);

        ctx.set_font("12px 'Fira Code', monospace");
        ctx.set_fill_style_str(COLOR_PRIMARY);
        ctx.fill_text("> LOADING HERO.SVG...", mon_x + 20.0, mon_y + mon_h / 2.0).unwrap_or(());
    }

    // Monitor Screen Hover Glow Overlay
    let layout = crate::renderer::layout::LayoutConfig::calculate(_state.viewport_width, _state.viewport_height);
    let mon_rect = crate::renderer::layout::Rect::new(layout.monitor_rect.x, layout.monitor_rect.y - _state.scroll_y, layout.monitor_rect.width, layout.monitor_rect.height);
    let y_nav = layout.nav_rect.y - _state.scroll_y;
    let menu_y = y_nav + layout.nav_theme_rect.height + 4.0;
    let menu_rect = crate::renderer::layout::Rect::new(layout.nav_theme_rect.x, menu_y, 165.0, 5.0 * 28.0 + 8.0);
    let is_menu_hovered = _state.is_theme_menu_open && menu_rect.contains(_state.mouse_x, _state.mouse_y);

    if !is_menu_hovered && mon_rect.contains(_state.mouse_x, _state.mouse_y) {
        let palette = _state.active_palette();
        ctx.set_stroke_style_str(palette.primary);
        ctx.set_line_width(2.0);
        let shadow_str = palette.primary_rgb.to_rgba_string(0.6);
        ctx.set_shadow_color(&shadow_str);
        ctx.set_shadow_blur(16.0);
        ctx.stroke_rect(mon_rect.x, mon_rect.y, mon_rect.width, mon_rect.height);
        ctx.set_shadow_blur(0.0);

        // Retro Tooltip Prompt Banner
        ctx.set_font("11px 'Share Tech Mono', 'VT323', monospace");
        ctx.set_fill_style_str(palette.primary);
        ctx.fill_text("[CLICK MONITOR FOR CLI TERMINAL]", mon_rect.x + 10.0, mon_rect.y - 8.0).unwrap_or(());
    }

    ctx.restore();
}
