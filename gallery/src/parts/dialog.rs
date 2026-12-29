//! The examples of [`Dialog`](saseon::dialog::Dialog), opened over the window.

use saseon::WindowExt as _;
use saseon::a11y::static_text;
use saseon::button::{Button, ButtonVariants as _};
use saseon::{
    AnyElement, App, Context, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["dialog"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 5] = [
    ("Tab", "focus"),
    ("Space", "open_dialog"),
    ("Tab Shift-Tab", "round_the_dialog"),
    ("Return", "confirm"),
    ("Escape", "close_dialog"),
];

pub(super) fn draw(_: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    dialog(demo, cx).into_any_element()
}

fn dialog(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let said = match demo.presses {
        0 => "Not saved yet".to_owned(),
        presses => format!("Saved {presses} times"),
    };
    let view = cx.entity();
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.))
        .child(
            Button::new("open")
                .label("Open settings")
                .on_click(move |_, window, cx| {
                    let view = view.clone();
                    window.open_dialog(cx, move |dialog, _, _| {
                        // Save, by its button or by Return: count it, then close.
                        let count = {
                            let view = view.clone();
                            move |cx: &mut App| {
                                view.update(cx, |demo, cx| {
                                    demo.presses += 1;
                                    cx.notify();
                                });
                            }
                        };
                        let confirm = count.clone();
                        let save = move |window: &mut Window, cx: &mut App| {
                            count(cx);
                            window.close_dialog(cx);
                        };
                        dialog
                            .title("Settings")
                            .note("0.4.0")
                            .detail("Return saves, Escape closes")
                            .on_ok(move |_, _, cx| {
                                confirm(cx);
                                true
                            })
                            .child(static_text(
                                "body",
                                "A dialog holds any body and any commands.",
                                div().child("A dialog holds any body and any commands."),
                            ))
                            .action(
                                Button::new("cancel")
                                    .label("Cancel")
                                    .ghost()
                                    .on_click(|_, window, cx| window.close_dialog(cx)),
                            )
                            .action(
                                Button::new("save")
                                    .label("Save")
                                    .plate()
                                    .on_click(move |_, window, cx| save(window, cx)),
                            )
                    });
                }),
        )
        .child(static_text("said", said.clone(), div().child(said)))
}

#[cfg(test)]
mod tests {
    use saseon::WindowExt;
    use saseon::test::{self, TestWindowExt as _};
    use saseon::{TestAppContext, VisualTestContext};

    use super::super::Part;
    use super::super::tests::open;

    fn focused(window: &mut VisualTestContext) -> String {
        test::a11y_tree(window)
            .lines()
            .find(|line| line.ends_with("focused"))
            .unwrap_or_default()
            .trim()
            .to_owned()
    }

    #[saseon::test]
    fn space_opens_it_tab_goes_round_it_return_confirms_and_escape_closes(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Dialog, "dialog");
        let open = |window: &mut VisualTestContext| window.update(WindowExt::has_active_dialog);
        // Tab, Space
        window.simulate_keystrokes("tab");
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(open(&mut window));
        // Tab and Shift-Tab go round the dialog's controls and stay in it.
        // Its three controls, Close, Cancel and Save, then round to Close; Shift-Tab goes back.
        let mut stops = Vec::new();
        for _ in 0..4 {
            window.update(|window, cx| window.press("tab", cx));
            window.run_until_parked();
            stops.push(focused(&mut window));
        }
        assert!(stops[0].contains("\"Close\""), "{stops:?}");
        assert!(stops[1].contains("\"Cancel\""), "{stops:?}");
        assert!(stops[2].contains("\"Save\""), "{stops:?}");
        assert_eq!(stops[3], stops[0], "round");
        window.update(|window, cx| window.press("shift-tab", cx));
        window.run_until_parked();
        assert_eq!(focused(&mut window), stops[2]);
        // Escape
        window.update(|window, cx| window.press("escape", cx));
        window.run_until_parked();
        assert!(!open(&mut window));
        assert_eq!(demo.read_with(&window, |demo, _| demo.presses), 0);
        // Return, wherever the focus is in it
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(!open(&mut window));
        assert_eq!(demo.read_with(&window, |demo, _| demo.presses), 1);
    }
}
