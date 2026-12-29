//! Public GPUI Kit paths used by the stories, exercised by an application with only saseon.

use std::cell::Cell;
use std::rc::Rc;

use saseon::component::{SelectionChange, SelectionEvents};
use saseon::{Entity, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, VisualTestContext};

mod list;
mod tabs;

fn observe(window: &mut VisualTestContext, events: &Entity<SelectionEvents>) -> Rc<Cell<usize>> {
    let changes = Rc::new(Cell::new(0));
    let count = changes.clone();
    window.update(|_, cx| {
        cx.subscribe(events, move |_, _: &SelectionChange, _| {
            count.set(count.get() + 1);
        })
        .detach();
    });
    changes
}

fn select_all(window: &mut VisualTestContext) {
    let keys = window.update(|_, cx| {
        if cx.platform_info().is_mac() {
            "cmd-a"
        } else {
            "ctrl-a"
        }
    });
    window.simulate_keystrokes(keys);
}

fn click(
    window: &mut VisualTestContext,
    id: &'static str,
    modifiers: Modifiers,
    click_count: usize,
) {
    let position = window.debug_bounds(id).expect("visible control").center();
    window.simulate_event(MouseDownEvent {
        position,
        modifiers,
        button: MouseButton::Left,
        click_count,
        first_mouse: false,
    });
    window.simulate_event(MouseUpEvent {
        position,
        modifiers,
        button: MouseButton::Left,
        click_count,
    });
    window.run_until_parked();
}
