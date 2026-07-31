use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{KeyboardEvent, MouseEvent, WheelEvent};
use crate::data::fetcher::fetch_live_readme;
use crate::data::models::Platform;
use crate::engine::state::{AppState, FilterTab};
use crate::renderer::layout::LayoutConfig;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = openReadmeModal)]
    fn js_open_readme_modal(repo_name: &str, platform: &str);

    #[wasm_bindgen(js_name = updateReadmeModalContent)]
    fn js_update_readme_modal_content(repo_name: &str, platform: &str, content: &str, is_error: bool);

    #[wasm_bindgen(js_name = closeReadmeModal)]
    fn js_close_readme_modal();
}

pub fn update_hover_state(st: &mut AppState) {
    let mx = st.mouse_x;
    let my = st.mouse_y;
    let layout = LayoutConfig::calculate(st.viewport_width, st.viewport_height);
    let mut is_hovering = false;

    if st.is_cli_modal_open {
        let mw = (st.viewport_width * 0.85).min(780.0).max(320.0);
        let mh = (st.viewport_height * 0.80).min(580.0).max(360.0);
        let mx_pos = (st.viewport_width - mw) / 2.0;
        let my_pos = (st.viewport_height - mh) / 2.0;
        if mx >= mx_pos && mx <= mx_pos + mw && my >= my_pos && my <= my_pos + mh {
            is_hovering = true;
        }
    } else if st.active_modal_repo.is_some() {
        let mw = (st.viewport_width * 0.85).min(760.0);
        let mh = (st.viewport_height * 0.80).min(560.0);
        let mx_pos = (st.viewport_width - mw) / 2.0;
        let my_pos = (st.viewport_height - mh) / 2.0;
        if mx >= mx_pos && mx <= mx_pos + mw && my >= my_pos && my <= my_pos + mh {
            is_hovering = true;
        }
    } else {
        // Check Top Nav Bar Links
        let y_nav = layout.nav_rect.y - st.scroll_y;
        if my >= y_nav && my <= y_nav + 30.0 {
            if layout.nav_audio_rect.contains(mx, my) {
                is_hovering = true;
            } else if mx >= layout.nav_github_rect.x && mx <= layout.nav_github_rect.x + 60.0 {
                is_hovering = true;
            } else if mx >= layout.nav_codeberg_rect.x && mx <= layout.nav_codeberg_rect.x + 75.0 {
                is_hovering = true;
            } else if mx >= layout.nav_email_rect.x && mx <= layout.nav_email_rect.x + 60.0 {
                is_hovering = true;
            }
        }

        // Check Theme Selector Badge
        let theme_badge_rect = crate::renderer::layout::Rect::new(
            layout.nav_theme_rect.x,
            y_nav,
            layout.nav_theme_rect.width,
            layout.nav_theme_rect.height,
        );
        if theme_badge_rect.contains(mx, my) {
            is_hovering = true;
        }

        // Check Theme Dropdown Menu Items
        if st.is_theme_menu_open {
            let menu_y = y_nav + layout.nav_theme_rect.height + 4.0;
            let menu_rect = crate::renderer::layout::Rect::new(
                layout.nav_theme_rect.x,
                menu_y,
                165.0,
                5.0 * 28.0 + 8.0,
            );
            if menu_rect.contains(mx, my) {
                is_hovering = true;
            }
        }

        // Check Scroll Indicator
        let y_scroll = layout.scroll_indicator_rect.y - st.scroll_y;
        if mx >= layout.scroll_indicator_rect.x && mx <= layout.scroll_indicator_rect.x + layout.scroll_indicator_rect.width
            && my >= y_scroll && my <= y_scroll + layout.scroll_indicator_rect.height {
            is_hovering = true;
        }

        // Check Filter Tabs
        let y_tabs = layout.filter_tabs_rect.y - st.scroll_y;
        let tab_width = 110.0;
        let tab_height = 34.0;
        let gap = 12.0;

        let tab_all = crate::renderer::layout::Rect::new(layout.filter_tabs_rect.x, y_tabs, tab_width, tab_height);
        let tab_gh = crate::renderer::layout::Rect::new(layout.filter_tabs_rect.x + tab_width + gap, y_tabs, tab_width + 10.0, tab_height);
        let tab_cb = crate::renderer::layout::Rect::new(layout.filter_tabs_rect.x + (tab_width + gap) * 2.0 + 10.0, y_tabs, tab_width + 20.0, tab_height);

        if tab_all.contains(mx, my) || tab_gh.contains(mx, my) || tab_cb.contains(mx, my) {
            is_hovering = true;
        }

        // Check Clear Skill Filter Button
        if st.selected_skill.is_some() {
            let sy = layout.skills_section_rect.y - st.scroll_y;
            let clear_skill_rect = crate::renderer::layout::Rect::new(layout.container_x + 320.0, sy, 160.0, 24.0);
            if clear_skill_rect.contains(mx, my) {
                is_hovering = true;
            }
        }

        // Check Skill Matrix Cards Hover
        let skills = AppState::get_skills();
        let mut hovered_skill_name = None;
        for (idx, skill) in skills.iter().enumerate() {
            if idx < layout.skill_item_rects.len() {
                let base_rect = layout.skill_item_rects[idx];
                let rect = crate::renderer::layout::Rect::new(base_rect.x, base_rect.y - st.scroll_y, base_rect.width, base_rect.height);
                if rect.contains(mx, my) {
                    hovered_skill_name = Some(skill.name.to_string());
                    is_hovering = true;
                    break;
                }
            }
        }
        if st.hovered_skill != hovered_skill_name {
            st.hovered_skill = hovered_skill_name;
            if st.hovered_skill.is_some() {
                st.sound_engine.play_card_hover();
            }
        }

        // Check Search Input Box & Clear Search Button
        let search_rect = crate::renderer::layout::Rect::new(
            layout.search_bar_rect.x,
            layout.search_bar_rect.y - st.scroll_y,
            layout.search_bar_rect.width,
            layout.search_bar_rect.height,
        );
        if search_rect.contains(mx, my) {
            is_hovering = true;
        }

        // Check Sort Mode Button & Dropdown
        let sort_rect = crate::renderer::layout::Rect::new(
            layout.search_bar_rect.x + layout.search_bar_rect.width - 150.0,
            layout.search_bar_rect.y - st.scroll_y,
            150.0,
            38.0,
        );
        if sort_rect.contains(mx, my) {
            is_hovering = true;
        }
        if st.is_sort_menu_open {
            let menu_y = sort_rect.y + sort_rect.height + 4.0;
            let sort_menu_rect = crate::renderer::layout::Rect::new(sort_rect.x, menu_y, sort_rect.width, 120.0);
            if sort_menu_rect.contains(mx, my) {
                is_hovering = true;
            }
        }

        // Check Language Tag Pills
        let lang_y = layout.language_tags_rect.y - st.scroll_y;
        let available_langs = st.get_available_languages();
        let mut tag_x = layout.container_x + 55.0;
        for (lang_name, _count) in available_langs.iter().take(6) {
            let pill_w = lang_name.len() as f64 * 8.0 + 36.0;
            let pill_rect = crate::renderer::layout::Rect::new(tag_x, lang_y, pill_w, 24.0);
            if pill_rect.contains(mx, my) {
                is_hovering = true;
                break;
            }
            tag_x += pill_w + 8.0;
        }

        // Check Workstation Monitor Screen
        let mon_rect = crate::renderer::layout::Rect::new(
            layout.monitor_rect.x,
            layout.monitor_rect.y - st.scroll_y,
            layout.monitor_rect.width,
            layout.monitor_rect.height,
        );
        if mon_rect.contains(mx, my) {
            is_hovering = true;
        }

        // Check Card Hit Testing
        let filtered_repos = st.get_filtered_and_sorted_repos();
        let mut hovered = None;
        for (idx, _repo) in filtered_repos.iter().enumerate() {
            let rect = layout.get_card_rect(idx, st.scroll_y);
            if rect.contains(mx, my) {
                hovered = Some(idx);
                is_hovering = true;
                break;
            }
        }
        if st.hovered_card_index != hovered {
            st.hovered_card_index = hovered;
            if hovered.is_some() {
                st.sound_engine.play_card_hover();
            }
        }
    }

    st.is_hovering = is_hovering;
    st.sound_engine.set_hovering(is_hovering);

    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        if let Some(body) = doc.body() {
            if let Some(html_el) = body.dyn_ref::<web_sys::HtmlElement>() {
                let cursor = if is_hovering { "pointer" } else { "default" };
                let _ = html_el.style().set_property("cursor", cursor);
            }
        }
    }
}

pub fn setup_input_listeners(state: Rc<RefCell<AppState>>) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("global window object unavailable")?;

    // Mouse Move Listener
    let state_move = state.clone();
    let mouse_move_closure = Closure::<dyn FnMut(MouseEvent)>::new(move |event: MouseEvent| {
        let mut st = state_move.borrow_mut();
        st.mouse_x = event.client_x() as f64;
        st.mouse_y = event.client_y() as f64;
        update_hover_state(&mut st);
    });

    window.add_event_listener_with_callback(
        "mousemove",
        mouse_move_closure.as_ref().unchecked_ref(),
    )?;
    mouse_move_closure.forget();

    // Mouse Leave Listener
    let state_leave = state.clone();
    let mouse_leave_closure = Closure::<dyn FnMut(MouseEvent)>::new(move |_event: MouseEvent| {
        let mut st = state_leave.borrow_mut();
        st.is_hovering = false;
        st.sound_engine.set_hovering(false);
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(body) = doc.body() {
                if let Some(html_el) = body.dyn_ref::<web_sys::HtmlElement>() {
                    let _ = html_el.style().set_property("cursor", "default");
                }
            }
        }
    });

    window.add_event_listener_with_callback(
        "mouseleave",
        mouse_leave_closure.as_ref().unchecked_ref(),
    )?;
    mouse_leave_closure.forget();

    // Wheel Scroll Listener
    let state_wheel = state.clone();
    let wheel_closure = Closure::<dyn FnMut(WheelEvent)>::new(move |event: WheelEvent| {
        let mut st = state_wheel.borrow_mut();
        st.scroll_by(event.delta_y());
        update_hover_state(&mut st);
    });

    window.add_event_listener_with_callback(
        "wheel",
        wheel_closure.as_ref().unchecked_ref(),
    )?;
    wheel_closure.forget();

    // Keyboard Listener (Escape key to close modal, 'M' key to toggle audio mute)
    let state_key = state.clone();
    let key_closure = Closure::<dyn FnMut(KeyboardEvent)>::new(move |event: KeyboardEvent| {
        let key = event.key();
        let mut st = state_key.borrow_mut();

        if st.is_cli_modal_open {
            if key == "Escape" {
                st.sound_engine.play_modal_close_sound();
                st.close_cli_terminal();
            } else if key == "ArrowUp" {
                st.terminal_shell.history_prev();
            } else if key == "ArrowDown" {
                st.terminal_shell.history_next();
            } else if key == "Tab" {
                event.prevent_default();
                st.terminal_shell.auto_complete();
            } else if key == "Backspace" {
                st.terminal_shell.pop_char();
            } else if key == "Enter" {
                let frame_count = st.frame_count;
                let repos: Vec<_> = st.data.as_ref().map(|d| d.repos.clone()).unwrap_or_default();
                let current_theme = st.current_theme;
                st.sound_engine.play_click_sound();
                st.cli_modal_should_scroll_to_bottom = true;
                let action = st.terminal_shell.execute_current_command(frame_count, &repos, current_theme);
                match action {
                    crate::engine::terminal::TerminalAction::Exit => {
                        st.sound_engine.play_modal_close_sound();
                        st.close_cli_terminal();
                    }
                    crate::engine::terminal::TerminalAction::SetTheme(preset) => {
                        st.set_theme(preset);
                        st.sound_engine.play_tab_switch();
                    }
                    crate::engine::terminal::TerminalAction::OpenRepo(repo) => {
                        st.open_modal(repo);
                        st.sound_engine.play_click_sound();
                    }
                    crate::engine::terminal::TerminalAction::None => {}
                }
            } else if key.len() == 1 {
                if let Some(ch) = key.chars().next() {
                    if !ch.is_control() {
                        st.terminal_shell.push_char(ch);
                    }
                }
            }
            return;
        }
        if key == "Escape" {
            if st.is_search_focused {
                st.set_search_focused(false);
            } else if st.active_modal_repo.is_some() {
                st.sound_engine.play_modal_close_sound();
                st.close_modal();
                js_close_readme_modal();
            }
        } else if (key == "t" || key == "T") && !st.is_search_focused && st.active_modal_repo.is_none() {
            st.cycle_theme();
            st.sound_engine.play_tab_switch();
        } else if (key == "m" || key == "M") && !st.is_search_focused {
            st.toggle_audio();
            st.sound_engine.play_click_sound();
        } else if (key == "s" || key == "S") && !st.is_search_focused && st.active_modal_repo.is_none() {
            let skills = AppState::get_skills();
            let next_skill = match st.selected_skill.as_deref() {
                None => Some(skills[0].name.to_string()),
                Some(current) => {
                    let idx = skills.iter().position(|s| s.name == current).unwrap_or(0);
                    if idx + 1 < skills.len() {
                        Some(skills[idx + 1].name.to_string())
                    } else {
                        None
                    }
                }
            };
            st.selected_skill = next_skill;
            st.sound_engine.play_tab_switch();
        } else if key == "/" && !st.is_search_focused && st.active_modal_repo.is_none() {
            event.prevent_default();
            st.set_search_focused(true);
            st.sound_engine.play_click_sound();
        } else if st.is_search_focused {
            if key == "Backspace" {
                st.pop_search_char();
            } else if key == "Enter" {
                st.set_search_focused(false);
            } else if key.len() == 1 {
                if let Some(ch) = key.chars().next() {
                    if !ch.is_control() {
                        st.push_search_char(ch);
                    }
                }
            }
        }
    });

    window.add_event_listener_with_callback(
        "keydown",
        key_closure.as_ref().unchecked_ref(),
    )?;
    key_closure.forget();

    // Click Listener
    let state_click = state.clone();
    let click_closure = Closure::<dyn FnMut(MouseEvent)>::new(move |event: MouseEvent| {
        let mut st = state_click.borrow_mut();
        let mx = event.client_x() as f64;
        let my = event.client_y() as f64;

        if st.is_cli_modal_open {
            let is_small = st.viewport_width < 600.0;
            let mw = if is_small {
                (st.viewport_width - 16.0).max(280.0)
            } else {
                (st.viewport_width * 0.85).min(780.0).max(320.0)
            };
            let mh = if is_small {
                (st.viewport_height - 40.0).min(560.0).max(320.0)
            } else {
                (st.viewport_height * 0.80).min(580.0).max(360.0)
            };
            let mx_pos = (st.viewport_width - mw) / 2.0;
            let my_pos = (st.viewport_height - mh) / 2.0;
            let close_rect = crate::renderer::layout::Rect::new(mx_pos + mw - 40.0, my_pos + 4.0, 36.0, 24.0);

            if close_rect.contains(mx, my) || mx < mx_pos || mx > mx_pos + mw || my < my_pos || my > my_pos + mh {
                st.sound_engine.play_modal_close_sound();
                st.close_cli_terminal();
            }
            return;
        }

        if st.active_modal_repo.is_some() {
            let mw = (st.viewport_width * 0.85).min(760.0);
            let mh = (st.viewport_height * 0.80).min(560.0);
            let mx_pos = (st.viewport_width - mw) / 2.0;
            let my_pos = (st.viewport_height - mh) / 2.0;

            let close_rect = crate::renderer::layout::Rect::new(mx_pos + mw - 70.0, my_pos + 8.0, 60.0, 24.0);

            if close_rect.contains(mx, my) || mx < mx_pos || mx > mx_pos + mw || my < my_pos || my > my_pos + mh {
                st.sound_engine.play_modal_close_sound();
                st.close_modal();
                js_close_readme_modal();
            }
            return;
        }

        let layout = LayoutConfig::calculate(st.viewport_width, st.viewport_height);

        // Check Theme Menu Dropdown Overlay Click
        let y_nav = layout.nav_rect.y - st.scroll_y;
        let theme_badge_rect = crate::renderer::layout::Rect::new(layout.nav_theme_rect.x, y_nav, layout.nav_theme_rect.width, layout.nav_theme_rect.height);

        if st.is_theme_menu_open {
            let menu_y = y_nav + layout.nav_theme_rect.height + 4.0;
            let menu_w = 165.0;
            let item_h = 28.0;
            let presets = [
                crate::renderer::palette::ThemePreset::SynthwaveSunset,
                crate::renderer::palette::ThemePreset::TokyoNight,
                crate::renderer::palette::ThemePreset::DraculaDusk,
                crate::renderer::palette::ThemePreset::AmberTerminal,
                crate::renderer::palette::ThemePreset::MatrixStream,
            ];
            let menu_h = presets.len() as f64 * item_h + 8.0;
            let menu_rect = crate::renderer::layout::Rect::new(layout.nav_theme_rect.x, menu_y, menu_w, menu_h);

            if menu_rect.contains(mx, my) {
                let idx = ((my - (menu_y + 4.0)) / item_h) as usize;
                if idx < presets.len() {
                    st.set_theme(presets[idx]);
                    st.sound_engine.play_tab_switch();
                }
                return;
            } else if !theme_badge_rect.contains(mx, my) {
                st.is_theme_menu_open = false;
            }
        }

        // Check Top Nav Bar Links
        if theme_badge_rect.contains(mx, my) {
            st.toggle_theme_menu();
            st.sound_engine.play_click_sound();
            return;
        } else if layout.nav_audio_rect.contains(mx, my) {
            st.toggle_audio();
            st.sound_engine.play_click_sound();
            return;
        } else if mx >= layout.nav_github_rect.x && mx <= layout.nav_github_rect.x + 60.0 && my >= y_nav && my <= y_nav + 30.0 {
            if let Ok(w) = web_sys::window().ok_or("no window") {
                let _ = w.open_with_url_and_target("https://github.com/danielpos178", "_blank");
            }
            return;
        } else if mx >= layout.nav_codeberg_rect.x && mx <= layout.nav_codeberg_rect.x + 75.0 && my >= y_nav && my <= y_nav + 30.0 {
            if let Ok(w) = web_sys::window().ok_or("no window") {
                let _ = w.open_with_url_and_target("https://codeberg.org/danielpos178", "_blank");
            }
            return;
        } else if mx >= layout.nav_email_rect.x && mx <= layout.nav_email_rect.x + 60.0 && my >= y_nav && my <= y_nav + 30.0 {
            if let Ok(w) = web_sys::window().ok_or("no window") {
                let _ = w.open_with_url_and_target("mailto:danielpos178@gmail.com", "_blank");
            }
            return;
        }

        // Check Workstation Monitor Click -> Open Interactive CLI Shell Modal!
        let mon_rect = crate::renderer::layout::Rect::new(
            layout.monitor_rect.x,
            layout.monitor_rect.y - st.scroll_y,
            layout.monitor_rect.width,
            layout.monitor_rect.height,
        );
        if mon_rect.contains(mx, my) {
            st.sound_engine.play_modal_open_sound();
            st.open_cli_terminal();
            return;
        }

        // Check Scroll Indicator Click
        let y_scroll = layout.scroll_indicator_rect.y - st.scroll_y;
        if mx >= layout.scroll_indicator_rect.x && mx <= layout.scroll_indicator_rect.x + layout.scroll_indicator_rect.width
            && my >= y_scroll && my <= y_scroll + layout.scroll_indicator_rect.height {
            st.target_scroll_y = (layout.projects_section_y - 20.0).clamp(0.0, st.max_scroll_y);
            return;
        }

        // Check Filter Tabs
        let y_tabs = layout.filter_tabs_rect.y - st.scroll_y;
        let tab_width = 110.0;
        let tab_height = 34.0;
        let gap = 12.0;

        let tab_all = crate::renderer::layout::Rect::new(layout.filter_tabs_rect.x, y_tabs, tab_width, tab_height);
        let tab_gh = crate::renderer::layout::Rect::new(layout.filter_tabs_rect.x + tab_width + gap, y_tabs, tab_width + 10.0, tab_height);
        let tab_cb = crate::renderer::layout::Rect::new(layout.filter_tabs_rect.x + (tab_width + gap) * 2.0 + 10.0, y_tabs, tab_width + 20.0, tab_height);

        if tab_all.contains(mx, my) {
            st.active_filter = FilterTab::All;
            st.sound_engine.play_tab_switch();
            return;
        } else if tab_gh.contains(mx, my) {
            st.active_filter = FilterTab::GitHub;
            st.sound_engine.play_tab_switch();
            return;
        } else if tab_cb.contains(mx, my) {
            st.active_filter = FilterTab::Codeberg;
            st.sound_engine.play_tab_switch();
            return;
        }

        // Check Skill Matrix Header Clear Button Click
        if st.selected_skill.is_some() {
            let sy = layout.skills_section_rect.y - st.scroll_y;
            let clear_skill_rect = crate::renderer::layout::Rect::new(layout.container_x + 320.0, sy, 160.0, 24.0);
            if clear_skill_rect.contains(mx, my) {
                st.clear_skill_filter();
                st.sound_engine.play_click_sound();
                return;
            }
        }

        // Check Skill Matrix Cards Click Selection
        let skills = AppState::get_skills();
        for (idx, skill) in skills.iter().enumerate() {
            if idx < layout.skill_item_rects.len() {
                let base_rect = layout.skill_item_rects[idx];
                let rect = crate::renderer::layout::Rect::new(base_rect.x, base_rect.y - st.scroll_y, base_rect.width, base_rect.height);
                if rect.contains(mx, my) {
                    let s_name = skill.name.to_string();
                    st.toggle_skill(&s_name);
                    st.sound_engine.play_tab_switch();
                    return;
                }
            }
        }

        // Check Search Input Box Click Focus
        let search_rect = crate::renderer::layout::Rect::new(
            layout.search_bar_rect.x,
            layout.search_bar_rect.y - st.scroll_y,
            layout.search_bar_rect.width,
            layout.search_bar_rect.height,
        );
        if search_rect.contains(mx, my) {
            let clear_x = search_rect.x + search_rect.width - 32.0;
            let clear_rect = crate::renderer::layout::Rect::new(clear_x, search_rect.y + 6.0, 24.0, 24.0);
            if !st.search_query.is_empty() && clear_rect.contains(mx, my) {
                st.clear_search_query();
                st.sound_engine.play_click_sound();
                return;
            }
            st.set_search_focused(true);
            return;
        } else {
            st.set_search_focused(false);
        }

        // Check Language Tag Pills Click
        let lang_y = layout.language_tags_rect.y - st.scroll_y;
        let available_langs = st.get_available_languages();
        let mut tag_x = layout.container_x + 55.0;
        for (lang_name, count) in available_langs.iter().take(6) {
            let label = format!("{} ({})", lang_name, count);
            let pill_width = label.len() as f64 * 7.5 + 16.0;
            let pill_rect = crate::renderer::layout::Rect::new(tag_x, lang_y + 2.0, pill_width, 22.0);
            if pill_rect.contains(mx, my) {
                let name = lang_name.clone();
                st.toggle_language(&name);
                st.sound_engine.play_tab_switch();
                return;
            }
            tag_x += pill_width + 8.0;
        }

        // Check Sort Mode Toggle Button & Dropdown Menu Click
        let sort_y = layout.sort_dropdown_rect.y - st.scroll_y;
        let sort_rect = crate::renderer::layout::Rect::new(
            layout.sort_dropdown_rect.x,
            sort_y,
            layout.sort_dropdown_rect.width,
            layout.sort_dropdown_rect.height,
        );

        if st.is_sort_menu_open {
            let menu_y = sort_rect.y + sort_rect.height + 4.0;
            let menu_rect = crate::renderer::layout::Rect::new(sort_rect.x, menu_y, sort_rect.width, 120.0);

            if menu_rect.contains(mx, my) {
                let modes = [
                    crate::engine::state::SortMode::StarsDesc,
                    crate::engine::state::SortMode::UpdatedDesc,
                    crate::engine::state::SortMode::NameAsc,
                    crate::engine::state::SortMode::ForksDesc,
                ];
                let idx = ((my - menu_y) / 28.0) as usize;
                if idx < modes.len() {
                    st.sort_mode = modes[idx];
                    st.sound_engine.play_tab_switch();
                }
                st.is_sort_menu_open = false;
                return;
            } else if !sort_rect.contains(mx, my) {
                st.is_sort_menu_open = false;
            }
        }

        if sort_rect.contains(mx, my) {
            st.is_sort_menu_open = !st.is_sort_menu_open;
            st.sound_engine.play_click_sound();
            return;
        }

        // Check Project Card Click -> Open Terminal Modal & Fetch Live README!
        let mut clicked_repo = None;
        let filtered_repos = st.get_filtered_and_sorted_repos();
        for (idx, repo) in filtered_repos.iter().enumerate() {
            let rect = layout.get_card_rect(idx, st.scroll_y);
            if rect.contains(mx, my) {
                clicked_repo = Some((*repo).clone());
                break;
            }
        }

        if let Some(repo) = clicked_repo {
            let platform_str = match repo.platform {
                Platform::GitHub => "GitHub",
                Platform::Codeberg => "Codeberg",
            };

            st.sound_engine.play_modal_open_sound();
            st.open_modal(repo.clone());
            js_open_readme_modal(&repo.name, platform_str);

            let state_fetch = state_click.clone();
            spawn_local(async move {
                let res = fetch_live_readme(&repo).await;
                let platform_str = match repo.platform {
                    Platform::GitHub => "GitHub",
                    Platform::Codeberg => "Codeberg",
                };

                let mut st = state_fetch.borrow_mut();
                match res {
                    Ok(text) => {
                        js_update_readme_modal_content(&repo.name, platform_str, &text, false);
                        st.modal_readme_content = Some(Ok(text));
                    }
                    Err(err) => {
                        js_update_readme_modal_content(&repo.name, platform_str, &err, true);
                        st.modal_readme_content = Some(Err(err));
                    }
                }
                st.modal_is_loading = false;
            });
        }
    });

    window.add_event_listener_with_callback(
        "click",
        click_closure.as_ref().unchecked_ref(),
    )?;
    click_closure.forget();

    Ok(())
}
