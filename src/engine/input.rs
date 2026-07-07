use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::MouseEvent;
use crate::engine::state::AppState;

pub fn setup_input_listeners(state: Rc<RefCell<AppState>>) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("No global window found")?;

    let state_move = state.clone();
    let mouse_move_closure = Closure::<dyn FnMut(MouseEvent)>::new(move |event: MouseEvent| {
        let mut st = state_move.borrow_mut();
        st.mouse_x = event.client_x() as f64;
        st.mouse_y = event.client_y() as f64;
    });

    window.add_event_listener_with_callback(
        "mousemove",
        mouse_move_closure.as_ref().unchecked_ref(),
    )?;
    mouse_move_closure.forget();

    Ok(())
}
