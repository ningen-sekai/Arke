//! The sidebar's empty space moves the window when it is dragged, as the title bar does.
//!
//! It isn't a caption area (`ChromeExt::caption_area`): the space keeps its own right click menu
//! and takes tabs dropped on it, so it stays part of the client area and starts the move itself
//! once the pointer passes the system's drag threshold, like the search box in the top row.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    DispatchPhase, Div, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    canvas, prelude::*,
};

/// Where the left button went down in the empty space; `None` once released or moving the window.
pub(super) type SpacePress = Rc<Cell<Option<Point<Pixels>>>>;

/// Makes `space`, an element with no controls in it, move the window when dragged. The pointer is
/// followed across the whole window, so a quick flick out of a small space counts too.
pub(super) fn moves_window(space: Div, press: &SpacePress) -> Div {
    let down = Rc::clone(press);
    let held = Rc::clone(press);
    space
        .relative()
        .on_mouse_down(MouseButton::Left, move |e: &MouseDownEvent, _, _| {
            down.set(Some(e.position));
        })
        .child(
            canvas(
                |_, _, _| {},
                move |_, (), window, _| {
                    let released = Rc::clone(&held);
                    window.on_mouse_event(move |_: &MouseUpEvent, phase, _, _| {
                        if phase == DispatchPhase::Capture {
                            released.set(None);
                        }
                    });
                    window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                        if phase != DispatchPhase::Capture {
                            return;
                        }
                        let Some(start) = held.get() else {
                            return;
                        };
                        if e.pressed_button != Some(MouseButton::Left) {
                            held.set(None);
                            return;
                        }
                        let moved = e.position - start;
                        let threshold = cx.drag_threshold();
                        if moved.x.abs() <= threshold.width && moved.y.abs() <= threshold.height {
                            return;
                        }
                        held.set(None);
                        window.start_window_move();
                    });
                },
            )
            .absolute()
            .size_full(),
        )
}
