//! The examples of [`DatePicker`].

use saseon::calendar::civil;
use saseon::date_picker::{DatePicker, DatePickerState, DateRangePreset};
use saseon::{
    AnyElement, AppContext as _, Context, Entity, IntoElement, ParentElement as _, Styled as _,
    Window, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["date-picker", "range", "presets"];

/// The keys the page lists, each with what it does by the name of its words; the test below presses each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 4] = [
    ("Tab", "focus_field"),
    ("Return Space", "open_calendar"),
    ("Left Right Up Down", "next_day"),
    ("Escape", "close_calendar"),
];

/// The field, made the first time it is drawn: a picker's state needs the window. A day in March 2026, or a span
/// over the end of the month (with presets beside the calendar, a span in the middle of it).
pub(super) fn prepare(example: &str, demo: &mut Demo, window: &mut Window, cx: &mut Context<Demo>) {
    if demo.held.is_some() {
        return;
    }
    let range = example != "date-picker";
    let state: Entity<DatePickerState> = cx.new(|cx| {
        if range {
            let mut state = DatePickerState::range(window, cx).date_format("%b %-d, %Y");
            state.set_date(
                (civil::date(2026, 3, 27), civil::date(2026, 4, 3)),
                window,
                cx,
            );
            state
        } else {
            let mut state = DatePickerState::new(window, cx);
            state.set_date(civil::date(2026, 3, 14), window, cx);
            state
        }
    });
    demo.held = Some(state.into_any());
}

pub(super) fn draw(example: &str, demo: &Demo, _: &Context<Demo>) -> AnyElement {
    let Some(state) = demo
        .held
        .clone()
        .and_then(|held| held.downcast::<DatePickerState>().ok())
    else {
        return div().into_any_element();
    };
    let picker = DatePicker::new(&state).placeholder("Due").cleanable(true);
    let today = civil::date(2026, 3, 14);
    div()
        .w_full()
        .max_w(px(280.))
        .child(match example {
            "range" => picker.number_of_months(2),
            "presets" => picker.presets(vec![
                DateRangePreset::single("Today", today),
                DateRangePreset::range("Last 7 days", civil::date(2026, 3, 8), today),
                DateRangePreset::range(
                    "This month",
                    civil::date(2026, 3, 1),
                    civil::date(2026, 3, 31),
                ),
            ]),
            _ => picker,
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn the_keys_open_the_calendar_and_choose(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::DatePicker, "date-picker");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Due").ends_with("focused"));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Due").contains("expanded=true"));
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Due").contains("expanded=false"));
        window.update(|window, cx| window.press("space", cx));
        for key in ["right", "down", "left", "up", "up", "space"] {
            window.update(|window, cx| window.press(key, cx));
        }
        window.run_until_parked();
        let due = line(&mut window, "Due");
        assert!(
            due.contains("expanded=false") && due.contains("2026/03/07"),
            "{due}"
        );
    }
}
