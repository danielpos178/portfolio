use std::cell::RefCell;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlImageElement};
use crate::engine::state::AppState;
use crate::renderer::palette::COLOR_PRIMARY;

thread_local! {
    static SAKURA_IMAGE: RefCell<Option<HtmlImageElement>> = RefCell::new(None);
    static SAKURA_LOADED: RefCell<bool> = RefCell::new(false);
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

    // Ensure image-rendering pixelated crispness
    ctx.set_image_smoothing_enabled(false);

    // Load static/sakura.png image asset once
    let is_loaded = SAKURA_LOADED.with(|l| *l.borrow());

    if !is_loaded {
        SAKURA_IMAGE.with(|img_slot| {
            if img_slot.borrow().is_none() {
                if let Ok(img) = HtmlImageElement::new() {
                    let onload = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
                        SAKURA_LOADED.with(|l| *l.borrow_mut() = true);
                    });
                    img.set_onload(Some(onload.as_ref().unchecked_ref()));
                    onload.forget();
                    img.set_src("./static/sakura.png");
                    *img_slot.borrow_mut() = Some(img);
                }
            }
        });
    }

    let mut drawn_image = false;

    if is_loaded {
        SAKURA_IMAGE.with(|img_slot| {
            if let Some(ref img) = *img_slot.borrow() {
                // Draw pixel art asset centered flush inside container with transparent background
                let img_w = img.natural_width() as f64;
                let img_h = img.natural_height() as f64;

                if img_w > 0.0 && img_h > 0.0 {
                    let scale = (width / img_w).min(height / img_h).min(1.2);
                    let draw_w = img_w * scale;
                    let draw_h = img_h * scale;

                    let draw_x = x + (width - draw_w) / 2.0;
                    let draw_y = y + (height - draw_h) / 2.0;

                    if ctx
                        .draw_image_with_html_image_element_and_dw_and_dh(img, draw_x, draw_y, draw_w, draw_h)
                        .is_ok()
                    {
                        drawn_image = true;
                    }
                }
            }
        });
    }

    // Vector procedural fallback if image is still loading
    if !drawn_image {
        let tree_cx = x + width * 0.5;
        let tree_cy = y + height * 0.38;

        ctx.set_fill_style_str("#3D2314");
        ctx.fill_rect(tree_cx - 8.0, tree_cy - 20.0, 16.0, 60.0);

        let clusters = [
            (tree_cx, tree_cy - 45.0, 50.0, "#FFA7C4"),
            (tree_cx - 40.0, tree_cy - 30.0, 36.0, "#FF85AD"),
            (tree_cx + 40.0, tree_cy - 32.0, 38.0, "#FF69B4"),
        ];

        for &(cx, cy, radius, color) in &clusters {
            ctx.set_fill_style_str(color);
            ctx.set_global_alpha(0.85);
            ctx.begin_path();
            ctx.arc(cx, cy, radius, 0.0, 6.28).unwrap_or(());
            ctx.fill();
        }
        ctx.set_global_alpha(1.0);

        let desk_w = (width * 0.85).min(260.0);
        let desk_x = x + (width - desk_w) / 2.0;
        let desk_y = y + height - 25.0;

        ctx.set_fill_style_str("#2A1B12");
        ctx.fill_rect(desk_x, desk_y, desk_w, 10.0);

        ctx.set_font("10px 'Fira Code', monospace");
        ctx.set_fill_style_str(COLOR_PRIMARY);
        ctx.fill_text("LOADING SAKURA.PNG...", desk_x + 30.0, desk_y - 15.0).unwrap_or(());
    }

    ctx.restore();
}
