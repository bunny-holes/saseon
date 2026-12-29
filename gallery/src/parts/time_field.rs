//! The examples of [`TimeField`].

use saseon::calendar::civil;
use saseon::time_field::{HourCycle, TimeField, TimeFieldState, TimePrecision};
use saseon::{AnyElement, AppContext as _, Context, Entity, IntoElement, Window, div};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["time-field", "seconds"];

/// The keys the page lists, each with what it does by the name of its words; the test below presses each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 4] = [
    ("Tab", "focus_field"),
    ("Left Right", "next_part"),
    ("Up Down", "step_part"),
    ("Backspace", "empty_part"),
];

/// The time, made the first time it is drawn: a field's state needs the window. Half past nine, or five past six in
/// the evening to the second on a twelve-hour clock.
pub(super) fn prepare(example: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let seconds = example == "seconds";
    let state: Entity<TimeFieldState> = cx.new(|cx| {
        if seconds {
            let mut state = TimeFieldState::new(window, cx)
                .precision(TimePrecision::Second)
                .hour_cycle(HourCycle::H12);
            state.set_time(civil::time(18, 5, 42, 0), window, cx);
            state
        } else {
            let mut state = TimeFieldState::new(window, cx);
            state.set_time(civil::time(9, 30, 0, 0), window, cx);
            state
        }
    });
    demo.held = Some(state.into_any());
}

pub(super) fn draw(_: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(state) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<TimeFieldState>().ok())
    else {
        return div().into_any_element();
    };
    TimeField::new(&state).into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::calendar::civil;
    use saseon::test::TestWindowExt as _;
    use saseon::time_field::TimeFieldState;

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn the_keys_step_and_empty_the_parts(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::TimeField, "time-field");
        for key in ["tab", "up", "right", "left", "right", "down", "backspace"] {
            window.update(|window, cx| window.press(key, cx));
        }
        window.run_until_parked();
        let state = demo
            .read_with(&window, |demo, _| demo.held.clone())
            .and_then(|held| held.downcast::<TimeFieldState>().ok())
            .expect("the page holds its field");
        let time = state.read_with(&window, |state, _| state.time());
        assert_eq!(time, civil::time(10, 0, 0, 0));
    }
}
