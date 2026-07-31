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
use engine::state::AppState;
use renderer::background::{draw_grid, draw_scanlines};
use renderer::filter_tabs::draw_filter_tabs;
use renderer::header::{draw_hero_about_section, draw_projects_header, draw_top_nav, NavHover};
use renderer::layout::LayoutConfig;
use renderer::modal::draw_terminal_modal;
use renderer::project_card::draw_project_card;
use renderer::search_bar::{draw_empty_search_state, draw_search_and_filter_bar};
use renderer::skills::draw_skill_matrix;
use renderer::terminal_cli::draw_cli_terminal_modal;
use renderer::theme_selector::{draw_theme_dropdown_menu, draw_theme_selector_badge};
use renderer::workstation::draw_pixel_workstation;

fn request_animation_frame(f: &Closure<dyn FnMut()>) {
    web_sys::window()
        .expect("global window object unavailable")
        .request_animation_frame(f.as_ref().unchecked_ref())
        .expect("requestAnimationFrame call failed");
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

    setup_input_listeners(state.clone())?;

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
            .expect("window object unavailable")
            .add_event_listener_with_callback("resize", closure.as_ref().unchecked_ref())
            .expect("failed to add resize listener");

        closure.forget();
    }

    {
        let state_data = state.clone();
        spawn_local(async move {
            match fetch_portfolio_data().await {
                Ok(data) => {
                    let mut st = state_data.borrow_mut();
                    st.data = Some(data);
                }
                Err(err) => {
                    web_sys::console::error_1(&format!("portfolio data load failed: {}", err).into());
                }
            }
        });
    }

    let f = Rc::new(RefCell::new(None::<Closure<dyn FnMut()>>));
    let g = f.clone();

    let canvas_ctx_loop = canvas_ctx.clone();
    let state_loop = state.clone();

    *g.borrow_mut() = Some(Closure::wrap(Box::new(move || {
        let mut st = state_loop.borrow_mut();
        st.update();

        let frame_count = st.frame_count;
        st.sound_engine.tick_ambient_arpeggio(frame_count);

        let ctx_ref = canvas_ctx_loop.borrow();
        ctx_ref.ctx.set_fill_style_str("#000000");
        ctx_ref.ctx.fill_rect(0.0, 0.0, ctx_ref.width, ctx_ref.height);

        draw_grid(&ctx_ref.ctx, &st);
        draw_scanlines(&ctx_ref.ctx, &st);

        let layout = LayoutConfig::calculate(st.viewport_width, st.viewport_height);

        // Top Navigation Bar
        let mut nav_hover = NavHover::None;
        if layout.nav_audio_rect.contains(st.mouse_x, st.mouse_y) {
            nav_hover = NavHover::Audio;
        } else if layout.nav_github_rect.contains(st.mouse_x, st.mouse_y) {
            nav_hover = NavHover::Github;
        } else if layout.nav_codeberg_rect.contains(st.mouse_x, st.mouse_y) {
            nav_hover = NavHover::Codeberg;
        } else if layout.nav_email_rect.contains(st.mouse_x, st.mouse_y) {
            nav_hover = NavHover::Email;
        }
        draw_top_nav(&ctx_ref.ctx, &layout, nav_hover, st.is_audio_muted(), &st);
        draw_theme_selector_badge(&ctx_ref.ctx, &layout, &st);

        // Section 1: Hero & About Me (Top Section)
        let stats = st.data.as_ref().map(|d| &d.stats);
        draw_hero_about_section(&ctx_ref.ctx, &layout, stats, st.scroll_y, &st);

        // Right Column Centerpiece: 16-bit pixel-art workstation setup under cherry blossoms
        let ws_x = layout.hero_right_rect.x;
        let ws_y = layout.hero_right_rect.y - st.scroll_y;
        let ws_w = layout.hero_right_rect.width;
        let ws_h = layout.hero_right_rect.height;
        draw_pixel_workstation(&ctx_ref.ctx, &st, ws_x, ws_y, ws_w, ws_h);

        // Section 2: Technical Skills Matrix & Core Proficiency
        draw_skill_matrix(&ctx_ref.ctx, &layout, &st);

        // Section 3: Projects Showcase (Bottom Section)
        draw_projects_header(&ctx_ref.ctx, &layout, &st);

        let mut computed_max_scroll = 0.0;

        if let Some(ref data) = st.data {
            let gh_count = data.repos.iter().filter(|r| r.platform == Platform::GitHub).count();
            let cb_count = data.repos.iter().filter(|r| r.platform == Platform::Codeberg).count();
            let all_count = data.repos.len();

            draw_filter_tabs(
                &ctx_ref.ctx,
                &layout.filter_tabs_rect,
                st.active_filter,
                &st,
                all_count,
                gh_count,
                cb_count,
            );

            draw_search_and_filter_bar(&ctx_ref.ctx, &layout, &st);

            let filtered_repos = st.get_filtered_and_sorted_repos();

            let total_height = layout.calculate_total_height(filtered_repos.len());
            computed_max_scroll = (total_height - st.viewport_height).max(0.0);

            if filtered_repos.is_empty() && (!st.search_query.trim().is_empty() || st.selected_language.is_some() || st.selected_skill.is_some()) {
                draw_empty_search_state(&ctx_ref.ctx, &layout, st.scroll_y, &st.search_query);
            } else {
                let hovered_idx = st.hovered_card_index;
                for (idx, repo) in filtered_repos.iter().enumerate() {
                    let rect = layout.get_card_rect(idx, st.scroll_y);
                    let is_hovered = hovered_idx == Some(idx);
                    draw_project_card(&ctx_ref.ctx, &rect, repo, is_hovered, st.viewport_height, &st);
                }
            }
        }

        st.max_scroll_y = computed_max_scroll;

        // Render Theme Dropdown Menu Overlay if active
        draw_theme_dropdown_menu(&ctx_ref.ctx, &layout, &st);

        // Render Interactive CLI Terminal Shell Modal Pop-Up Overlay if active
        if st.is_cli_modal_open {
            let content_height = draw_cli_terminal_modal(&ctx_ref.ctx, &st);
            let is_small = st.viewport_width < 600.0;
            let mh = if is_small {
                (st.viewport_height - 40.0).min(560.0).max(320.0)
            } else {
                (st.viewport_height * 0.80).min(580.0).max(360.0)
            };
            let modal_body_height = mh - 50.0;
            st.cli_modal_max_scroll_y = (content_height - modal_body_height).max(0.0);
            if st.cli_modal_should_scroll_to_bottom {
                st.cli_modal_scroll_y = st.cli_modal_max_scroll_y;
                st.cli_modal_should_scroll_to_bottom = false;
            }
        }

        // Render Interactive Terminal README Modal Pop-Up Overlay if active
        if let Some(ref active_repo) = st.active_modal_repo.clone() {
            let content_height = draw_terminal_modal(&ctx_ref.ctx, &st, active_repo);
            let modal_body_height = (st.viewport_height * 0.80).min(560.0) - 60.0;
            st.modal_max_scroll_y = (content_height - modal_body_height).max(0.0);
        }

        if let Some(ref callback) = *f.borrow() {
            request_animation_frame(callback);
        }
    }) as Box<dyn FnMut()>));

    if let Some(ref callback) = *g.borrow() {
        request_animation_frame(callback);
    }

    Ok(())
}
