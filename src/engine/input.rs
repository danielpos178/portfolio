use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{MouseEvent, WheelEvent};
use crate::data::models::Platform;
use crate::engine::state::{AppState, FilterTab};
use crate::renderer::layout::LayoutConfig;

pub fn setup_input_listeners(state: Rc<RefCell<AppState>>) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("No global window found")?;

    // Mouse move event: pointer tracking & card hit-testing
    let state_move = state.clone();
    let mouse_move_closure = Closure::<dyn FnMut(MouseEvent)>::new(move |event: MouseEvent| {
        let mut st = state_move.borrow_mut();
        let mx = event.client_x() as f64;
        let my = event.client_y() as f64;
        st.mouse_x = mx;
        st.mouse_y = my;

        // Perform hit-testing against visible filtered cards
        if let Some(ref data) = st.data {
            let layout = LayoutConfig::calculate(st.viewport_width, st.viewport_height);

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

            let mut hovered = None;
            for (idx, _repo) in filtered_repos.iter().enumerate() {
                let rect = layout.get_card_rect(idx, st.scroll_y);
                if rect.contains(mx, my) {
                    hovered = Some(idx);
                    break;
                }
            }
            st.hovered_card_index = hovered;

            // Update document cursor style
            if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
                if let Some(body) = doc.body() {
                    if let Some(html_el) = body.dyn_ref::<web_sys::HtmlElement>() {
                        let cursor = if hovered.is_some() { "pointer" } else { "default" };
                        let _ = html_el.style().set_property("cursor", cursor);
                    }
                }
            }
        }
    });

    window.add_event_listener_with_callback(
        "mousemove",
        mouse_move_closure.as_ref().unchecked_ref(),
    )?;
    mouse_move_closure.forget();

    // Wheel event for smooth scrolling
    let state_wheel = state.clone();
    let wheel_closure = Closure::<dyn FnMut(WheelEvent)>::new(move |event: WheelEvent| {
        let mut st = state_wheel.borrow_mut();
        st.scroll_by(event.delta_y());
    });

    window.add_event_listener_with_callback(
        "wheel",
        wheel_closure.as_ref().unchecked_ref(),
    )?;
    wheel_closure.forget();

    // Click event for URL navigation and tab selection
    let state_click = state.clone();
    let click_closure = Closure::<dyn FnMut(MouseEvent)>::new(move |event: MouseEvent| {
        let mut st = state_click.borrow_mut();
        let mx = event.client_x() as f64;
        let my = event.client_y() as f64;

        let layout = LayoutConfig::calculate(st.viewport_width, st.viewport_height);

        // Check Filter Tabs hitboxes
        let y_tabs = layout.filter_tabs_rect.y - st.scroll_y;
        let tab_width = 110.0;
        let tab_height = 34.0;
        let gap = 12.0;

        let tab_all = crate::renderer::layout::Rect::new(layout.filter_tabs_rect.x, y_tabs, tab_width, tab_height);
        let tab_gh = crate::renderer::layout::Rect::new(layout.filter_tabs_rect.x + tab_width + gap, y_tabs, tab_width + 10.0, tab_height);
        let tab_cb = crate::renderer::layout::Rect::new(layout.filter_tabs_rect.x + (tab_width + gap) * 2.0 + 10.0, y_tabs, tab_width + 20.0, tab_height);

        if tab_all.contains(mx, my) {
            st.active_filter = FilterTab::All;
            st.target_scroll_y = 0.0;
            return;
        } else if tab_gh.contains(mx, my) {
            st.active_filter = FilterTab::GitHub;
            st.target_scroll_y = 0.0;
            return;
        } else if tab_cb.contains(mx, my) {
            st.active_filter = FilterTab::Codeberg;
            st.target_scroll_y = 0.0;
            return;
        }

        // Check Project Card click navigation
        if let Some(ref data) = st.data {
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

            for (idx, repo) in filtered_repos.iter().enumerate() {
                let rect = layout.get_card_rect(idx, st.scroll_y);
                if rect.contains(mx, my) {
                    if let Ok(w) = web_sys::window().ok_or("No window") {
                        let _ = w.open_with_url_and_target(&repo.html_url, "_blank");
                    }
                    break;
                }
            }
        }
    });

    window.add_event_listener_with_callback(
        "click",
        click_closure.as_ref().unchecked_ref(),
    )?;
    click_closure.forget();

    Ok(())
}
