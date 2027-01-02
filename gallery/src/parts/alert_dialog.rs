//! The examples of [`AlertDialog`].

use saseon::WindowExt as _;
use saseon::a11y::static_text;
use saseon::button::{Button, ButtonVariant, ButtonVariants as _};
use saseon::dialog::AlertDialog;
use saseon::icon::IconName;
use saseon::{
    AnyElement, ClickEvent, Context, IntoElement, ParentElement as _, Styled as _, div, px,
};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["alert-dialog", "over-the-window"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] = [
    ("Tab", "focus_answer"),
    ("Return", "answer_focused"),
    ("Escape", "answer_no"),
];

pub(super) fn draw(example: &str, demo: &Demo, cx: &mut Context<Demo>) -> AnyElement {
    match example {
        "over-the-window" => over_the_window().into_any_element(),
        _ => alert_dialog(demo, cx),
    }
}

fn alert_dialog(demo: &Demo, cx: &mut Context<Demo>) -> AnyElement {
    if let Some(removed) = demo.answer {
        let said = if removed { "Removed" } else { "Cancelled" };
        return row()
            .child(static_text("said", said, div().child(said)))
            .child(
                Button::new("again")
                    .label("Ask again")
                    .icon(IconName::Undo)
                    .on_click(cx.listener(|demo, _: &ClickEvent, _, cx| {
                        demo.answer = None;
                        cx.notify();
                    })),
            )
            .into_any_element();
    }
    let (ok, cancel) = (
        cx.listener(|demo, _: &ClickEvent, _, cx| {
            demo.answer = Some(true);
            cx.notify();
        }),
        cx.listener(|demo, _: &ClickEvent, _, cx| {
            demo.answer = Some(false);
            cx.notify();
        }),
    );
    div()
        .w_full()
        .max_w(px(420.))
        .child(
            AlertDialog::new(cx)
                .icon(IconName::Trash)
                .title("Remove this one?")
                .description("It can be added again later.")
                .confirm()
                .ok_text("Remove")
                .ok_variant(ButtonVariant::Danger)
                .on_ok(move |event, window, cx| {
                    ok(event, window, cx);
                    true
                })
                .on_cancel(move |event, window, cx| {
                    cancel(event, window, cx);
                    true
                }),
        )
        .into_any_element()
}

fn over_the_window() -> impl IntoElement {
    Button::new("ask")
        .label("Remove")
        .icon(IconName::Trash)
        .danger()
        .outline()
        .on_click(|_, window, cx| {
            window.open_alert_dialog(cx, |dialog, _, _| {
                dialog
                    .icon(IconName::Trash)
                    .title("Remove this one?")
                    .description("It can be added again later.")
                    .ok_text("Remove")
                    .confirm()
                    .ok_variant(ButtonVariant::Danger)
                    .on_ok(|_, _, _| true)
            });
        })
}

#[cfg(test)]
mod tests {
    use saseon::test::{self as snap, TestWindowExt as _};
    use saseon::{TestAppContext, VisualTestContext};

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn tab_reaches_an_answer_return_presses_it_and_escape_says_no(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::AlertDialog, "alert-dialog");
        let answer = |window: &mut VisualTestContext| demo.read_with(window, |demo, _| demo.answer);
        // Tab: the first stop is Cancel.
        window.simulate_keystrokes("tab");
        let tree = snap::a11y_tree(&mut window);
        assert!(
            tree.lines()
                .any(|line| line.contains("\"Cancel\"") && line.ends_with("focused")),
            "{tree}"
        );
        // Return presses the answer that has the focus.
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(answer(&mut window), Some(false));
        // Ask again; Escape answers no.
        demo.update(&mut window, |demo, cx| {
            demo.answer = None;
            cx.notify();
        });
        window.run_until_parked();
        window.simulate_keystrokes("tab");
        window.simulate_keystrokes("escape");
        assert_eq!(answer(&mut window), Some(false));
    }
}
