//! The examples of [`Alert`].

use saseon::Sizable as _;
use saseon::a11y::static_text;
use saseon::alert::{Alert, AlertVariant};
use saseon::button::Button;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 5] = ["alert", "success", "warning", "error", "closable"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] = [
    ("Tab", "focus_command"),
    ("Return", "press"),
    ("Space", "press"),
];

/// How an example starts: shown, in `closable`.
pub(super) fn start(example: &str, demo: &mut Demo) {
    demo.on = example == "closable";
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "success" => success().into_any_element(),
        "warning" => warning().into_any_element(),
        "error" => error(demo, cx).into_any_element(),
        "closable" => closable(demo, cx).into_any_element(),
        _ => alert().into_any_element(),
    }
}

fn alert() -> impl IntoElement {
    div()
        .w_full()
        .max_w(px(420.))
        .child(Alert::new("info", "A new version is ready"))
}

fn success() -> impl IntoElement {
    div()
        .w_full()
        .max_w(px(420.))
        .child(Alert::new("saved", "Saved to the library").with_variant(AlertVariant::Success))
}

fn warning() -> impl IntoElement {
    div()
        .w_full()
        .max_w(px(420.))
        .child(Alert::new("space", "Little room is left").with_variant(AlertVariant::Warning))
}

fn error(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let said = match demo.presses {
        0 => "Not retried yet".to_owned(),
        presses => format!("Retried {presses} times"),
    };
    div()
        .w_full()
        .max_w(px(420.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            Alert::new("failed", "The copy failed")
                .with_variant(AlertVariant::Error)
                .action(
                    Button::new("retry")
                        .label("Retry")
                        .small()
                        .on_click(cx.listener(|demo, _, _, cx| {
                            demo.presses += 1;
                            cx.notify();
                        })),
                ),
        )
        .child(static_text("said", said.clone(), div().child(said)))
}

fn closable(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let alert = demo.on.then(|| {
        Alert::new("paused", "Sync is paused").on_close(cx.listener(|demo, _, _, cx| {
            demo.on = false;
            cx.notify();
        }))
    });
    div().w_full().max_w(px(420.)).children(alert)
}

#[cfg(test)]
mod tests {
    use saseon::test::TestWindowExt as _;
    use saseon::{TestAppContext, Window};

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn tab_reaches_its_command_and_return_presses_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Alert, "error");
        // Tab, Return
        window.update(Window::focus_next);
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.presses), 1);
    }

    #[saseon::test]
    fn tab_reaches_its_close_button_and_space_closes_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Alert, "closable");
        // Tab, Space
        window.update(Window::focus_next);
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(!demo.read_with(&window, |demo, _| demo.on));
    }
}
