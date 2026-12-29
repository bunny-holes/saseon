//! The examples of [`Sheet`](saseon::sheet::Sheet), opened over the window.

use saseon::button::{Button, ButtonVariants as _};
use saseon::switch::Switch;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};
use saseon::{Placement, WindowExt as _};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["sheet", "bottom"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 4] = [
    ("Tab", "focus"),
    ("Return Space", "open_sheet"),
    ("Tab Shift-Tab", "round_the_sheet"),
    ("Escape", "close_sheet"),
];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    let placement = if example == "bottom" {
        Placement::Bottom
    } else {
        Placement::Right
    };
    div()
        .child(
            Button::new("open")
                .label("Filters")
                .on_click(move |_, window, cx| {
                    window.open_sheet_at(placement, cx, move |sheet, _, _| {
                        sheet
                            .title("Filters")
                            .size(px(if matches!(placement, Placement::Bottom) {
                                240.
                            } else {
                                320.
                            }))
                            .child("Only what changed this week, in the folders you follow.")
                            .child(
                                Switch::new("unread")
                                    .label("Unread only")
                                    .on_click(|_, _, _| {}),
                            )
                            .footer(
                                div()
                                    .flex()
                                    .gap(px(8.))
                                    .child(
                                        Button::new("reset")
                                            .label("Reset")
                                            .ghost()
                                            .on_click(|_, window, cx| window.close_sheet(cx)),
                                    )
                                    .child(
                                        Button::new("apply")
                                            .label("Apply")
                                            .plate()
                                            .on_click(|_, window, cx| window.close_sheet(cx)),
                                    ),
                            )
                    });
                }),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::WindowExt;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn return_opens_it_and_escape_closes_it(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Sheet, "sheet");
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Filters").ends_with("focused"));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(window.update(WindowExt::has_active_sheet));
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("shift-tab", cx));
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(!window.update(WindowExt::has_active_sheet));
        assert!(line(&mut window, "Filters").ends_with("focused"));
    }
}
