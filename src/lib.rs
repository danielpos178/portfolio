use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;

pub mod engine;
pub mod renderer;

use engine::canvas::CanvasContext;
use engine::input::setup_input_listeners;
use engine::state::AppState;
use renderer::background::{draw_grid, draw_scanlines};

fn request_animation_frame(f: &Closure<dyn FnMut()>) {
    web_sys::window()
        .expect("No global window exists")
        .request_animation_frame(f.as_ref().unchecked_ref())
        .expect("Failed to call requestAnimationFrame");
}

#[wasm_bindgen(start)]
pub fn main() -> Result<(), JsValue> {
    std::panic::set_hook(Box::new(console_error_panic_hook::hook));

    let canvas_ctx = Rc::new(RefCell::new(
        CanvasContext::new("app-canvas").map_err(|e| JsValue::from_str(&e))?,
    ));

    let state = Rc::new(RefCell::new(AppState::new(
        canvas_ctx.borrow().width,
        canvas_ctx.borrow().height,
    )));

    // Connect input listeners (mousemove)
    setup_input_listeners(state.clone())?;

    // Handle window resize events
    {
        let canvas_ctx = canvas_ctx.clone();
        let state = state.clone();
        let closure = Closure::<dyn FnMut()>::new(move || {
            if let Some(window) = web_sys::window() {
                let mut ctx = canvas_ctx.borrow_mut();
                if let Ok(()) = ctx.resize(&window) {
                    let mut st = state.borrow_mut();
                    st.viewport_width = ctx.width;
                    st.viewport_height = ctx.height;
                }
            }
        });

        web_sys::window()
            .expect("No window exists")
            .add_event_listener_with_callback("resize", closure.as_ref().unchecked_ref())
            .expect("Failed to add resize listener");

        closure.forget();
    }

    // Animation tick loop
    let f = Rc::new(RefCell::new(None::<Closure<dyn FnMut()>>));
    let g = f.clone();

    let canvas_ctx_loop = canvas_ctx.clone();
    let state_loop = state.clone();

    *g.borrow_mut() = Some(Closure::wrap(Box::new(move || {
        let mut st = state_loop.borrow_mut();
        st.update();

        let ctx_ref = canvas_ctx_loop.borrow();
        ctx_ref.ctx.set_fill_style_str("#0A0E17");
        ctx_ref.ctx.fill_rect(0.0, 0.0, ctx_ref.width, ctx_ref.height);

        // Render background grid & scanlines
        draw_grid(&ctx_ref.ctx, &st);
        draw_scanlines(&ctx_ref.ctx, &st);

        // Schedule next frame
        if let Some(ref callback) = *f.borrow() {
            request_animation_frame(callback);
        }
    }) as Box<dyn FnMut()>));

    if let Some(ref callback) = *g.borrow() {
        request_animation_frame(callback);
    }

    web_sys::console::log_1(&"Synthwave Canvas Engine running with CRT scanlines & mouse grid effect.".into());
    Ok(())
}
