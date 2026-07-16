use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

pub mod data;
pub mod engine;
pub mod renderer;

use data::fetcher::fetch_portfolio_data;
use data::models::Platform;
use engine::canvas::CanvasContext;
use engine::input::setup_input_listeners;
use engine::state::{AppState, FilterTab};
use renderer::background::{draw_grid, draw_scanlines};
use renderer::filter_tabs::draw_filter_tabs;
use renderer::header::draw_header;
use renderer::layout::LayoutConfig;
use renderer::project_card::draw_project_card;
use renderer::workstation::{draw_falling_petals, draw_pixel_workstation};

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

    // Connect input listeners (mousemove, wheel, click)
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

    // Fetch GitHub & Codeberg portfolio data asynchronously
    {
        let state_data = state.clone();
        spawn_local(async move {
            match fetch_portfolio_data().await {
                Ok(data) => {
                    let mut st = state_data.borrow_mut();
                    st.data = Some(data);
                    web_sys::console::log_1(&"Portfolio data state populated successfully.".into());
                }
                Err(err) => {
                    web_sys::console::error_1(&format!("Failed to load portfolio data: {}", err).into());
                }
            }
        });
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
        ctx_ref.ctx.set_fill_style_str("#000000");
        ctx_ref.ctx.fill_rect(0.0, 0.0, ctx_ref.width, ctx_ref.height);

        // 1. Render background grid & CRT scanlines
        draw_grid(&ctx_ref.ctx, &st);
        draw_scanlines(&ctx_ref.ctx, &st);

        // 2. Render Falling Cherry Blossom Petals
        draw_falling_petals(&ctx_ref.ctx, &st);

        // Calculate layout geometry
        let layout = LayoutConfig::calculate(st.viewport_width, st.viewport_height);

        // 3. Render Pixel-Art Cherry Blossom Workstation on right side if space permits
        if st.viewport_width >= 960.0 {
            let ws_x = layout.container_x + layout.container_width - 320.0;
            let ws_y = layout.header_rect.y - st.scroll_y;
            draw_pixel_workstation(&ctx_ref.ctx, &st, ws_x, ws_y, 300.0, 140.0);
        }

        // 4. Render Header
        let stats = st.data.as_ref().map(|d| &d.stats);
        draw_header(&ctx_ref.ctx, &layout.header_rect, stats, st.scroll_y);

        let mut computed_max_scroll = 0.0;

        // 5. Render Filter Tabs & Project Cards
        if let Some(ref data) = st.data {
            let gh_count = data.repos.iter().filter(|r| r.platform == Platform::GitHub).count();
            let cb_count = data.repos.iter().filter(|r| r.platform == Platform::Codeberg).count();
            let all_count = data.repos.len();

            draw_filter_tabs(
                &ctx_ref.ctx,
                &layout.filter_tabs_rect,
                st.active_filter,
                st.scroll_y,
                all_count,
                gh_count,
                cb_count,
            );

            // Filter repos
            let filter = st.active_filter;
            let filtered_repos: Vec<_> = data
                .repos
                .iter()
                .filter(|r| match filter {
                    FilterTab::All => true,
                    FilterTab::GitHub => r.platform == Platform::GitHub,
                    FilterTab::Codeberg => r.platform == Platform::Codeberg,
                })
                .collect();

            let total_height = layout.calculate_total_height(filtered_repos.len());
            computed_max_scroll = (total_height - st.viewport_height).max(0.0);

            // 6. Render Project Cards
            let hovered_idx = st.hovered_card_index;
            for (idx, repo) in filtered_repos.iter().enumerate() {
                let rect = layout.get_card_rect(idx, st.scroll_y);
                let is_hovered = hovered_idx == Some(idx);
                draw_project_card(&ctx_ref.ctx, &rect, repo, is_hovered, st.viewport_height);
            }
        }

        st.max_scroll_y = computed_max_scroll;

        // Schedule next frame
        if let Some(ref callback) = *f.borrow() {
            request_animation_frame(callback);
        }
    }) as Box<dyn FnMut()>));

    if let Some(ref callback) = *g.borrow() {
        request_animation_frame(callback);
    }

    web_sys::console::log_1(&"16-bit Retro Terminal WASM Engine initialized.".into());
    Ok(())
}
