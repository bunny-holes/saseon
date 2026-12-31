//! Whether the pointer is on an element, for what a part shows under it: a lit fill, a tip. It comes with the pointer
//! and goes when the pointer leaves. A press is kept too, since a tip goes at a press and comes back only when the pointer
//! comes again.
//!
//! GPUI hears the pointer leave from a pointer move, the pointer leaving the window, or a frame drawn with the pointer
//! elsewhere. A window that goes to the back by a press on its own Minimize key gets none of these: it draws nothing
//! while it is away. So what shows under the pointer is let go when the window goes to the back; when it comes to the
//! front GPUI reads where the pointer really is, and what is under it comes again from there.

use gpui::{App, ElementId, Entity, StatefulInteractiveElement, Subscription, Window};

/// What the pointer has done on the element, kept between frames.
struct Pointer {
    /// The pointer is on the element.
    on: bool,
    /// The element was pressed since the pointer came on it.
    pressed: bool,
    /// Lets it all go when the window goes to the back.
    _activation: Subscription,
}

/// The pointer on one element, as it is now, and the state that keeps it between frames.
pub struct Hover {
    pointer: Entity<Pointer>,
    on: bool,
    pressed: bool,
}

impl Hover {
    /// The pointer on the element kept under `id`.
    pub fn of(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        let pointer = window.use_keyed_state(id.into(), cx, |window, cx| Pointer {
            on: false,
            pressed: false,
            _activation: cx.observe_window_activation(
                window,
                |pointer: &mut Pointer, window, cx| {
                    if !window.is_window_active() && (pointer.on || pointer.pressed) {
                        pointer.on = false;
                        pointer.pressed = false;
                        cx.notify();
                    }
                },
            ),
        });
        let &Pointer { on, pressed, .. } = pointer.read(cx);
        Self {
            pointer,
            on,
            pressed,
        }
    }

    /// The pointer is on the element.
    pub fn on(&self) -> bool {
        self.on
    }

    /// The pointer is on the element and has not pressed it since it came: where a tip shows.
    pub fn resting(&self) -> bool {
        self.on && !self.pressed
    }

    /// Listens on `host`, the element itself, for the pointer coming, going and pressing.
    pub fn listen<E: StatefulInteractiveElement>(self, host: E) -> E {
        self.listen_with(host, |_, _, _| {})
    }

    /// Also notify the host when the pointer enters or leaves. GPUI allows one
    /// hover listener per element, so the host and its tip must share this one.
    pub fn listen_with<E: StatefulInteractiveElement>(
        self,
        host: E,
        on_hover: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> E {
        let pointer = self.pointer;
        let pressed = pointer.clone();
        host.on_hover(move |inside, window, cx| {
            pointer.update(cx, |pointer, cx| {
                // Leaving forgets the press, so the next coming shows the tip again.
                let pressed = pointer.pressed && *inside;
                if pointer.on != *inside || pointer.pressed != pressed {
                    pointer.on = *inside;
                    pointer.pressed = pressed;
                    cx.notify();
                }
            });
            on_hover(inside, window, cx);
        })
        // Before the element's own press, which may stop the press from going further.
        .capture_any_mouse_down(move |_, _, cx| {
            pressed.update(cx, |pointer, cx| {
                if !pointer.pressed {
                    pointer.pressed = true;
                    cx.notify();
                }
            });
        })
    }
}
