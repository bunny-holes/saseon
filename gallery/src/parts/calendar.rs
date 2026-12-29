//! The examples of [`Calendar`].

use saseon::calendar::{Calendar, CalendarState, civil};
use saseon::{AnyElement, AppContext as _, Context, Entity, IntoElement, Window, div};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["calendar", "range"];

/// The keys the page lists, each with what it does by the name of its words; the test below presses each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 4] = [
    ("Tab", "focus_calendar"),
    ("Left Right Up Down", "next_day"),
    ("PageUp PageDown", "next_month"),
    ("Return Space", "choose_day"),
];

/// The days, made the first time they are drawn: a calendar's state needs the window. A day in March 2026, or a span
/// over the end of the month.
pub(super) fn prepare(example: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let range = example == "range";
    let state: Entity<CalendarState> = cx.new(|cx| {
        let mut state = CalendarState::new(window, cx);
        if range {
            state.set_date(
                (civil::date(2026, 3, 27), civil::date(2026, 4, 3)),
                window,
                cx,
            );
        } else {
            state.set_date(civil::date(2026, 3, 14), window, cx);
        }
        state
    });
    demo.held = Some(state.into_any());
}

pub(super) fn draw(example: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(state) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<CalendarState>().ok())
    else {
        return div().into_any_element();
    };
    let calendar = Calendar::new(&state);
    if example == "range" {
        calendar.number_of_months(2).into_any_element()
    } else {
        calendar.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::calendar::{CalendarState, Date, civil};
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn the_keys_go_along_the_days_and_choose_one(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Calendar, "calendar");
        // Return in a test window carries no character, which the behaviour layer takes for an input method's key:
        // Space chooses as Return does.
        for key in ["tab", "right", "down", "pagedown", "pageup", "space"] {
            window.update(|window, cx| window.press(key, cx));
        }
        window.run_until_parked();
        let state = demo
            .read_with(&window, |demo, _| demo.held.clone())
            .and_then(|held| held.downcast::<CalendarState>().ok())
            .expect("the page holds its calendar");
        let date = state.read_with(&window, |state, _| state.date());
        assert_eq!(date, Date::Single(Some(civil::date(2026, 3, 22))));
    }
}
