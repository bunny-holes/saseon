//! The examples of [`Card`].

use gpui::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};
use saseon::ActiveTheme as _;
use saseon::card::Card;
use saseon::draw::Cut;
use saseon::{Disableable as _, Selectable as _};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 4] = ["card", "chosen", "offline", "disabled"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus"), ("Return", "press")];

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "chosen" => chosen(cx).into_any_element(),
        "offline" => offline(cx).into_any_element(),
        "disabled" => disabled(cx).into_any_element(),
        _ => card(demo, cx).into_any_element(),
    }
}

/// A picture a card shows.
fn picture(cx: &Context<Demo>) -> gpui::Div {
    div().h(px(64.)).bg(cx.theme().panel2())
}

fn card(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let meta = match demo.presses {
        0 => "12:04".to_owned(),
        presses => format!("Opened {presses} times"),
    };
    div().w(px(180.)).child(
        Card::new("new", "A new one")
            .media(picture(cx))
            .meta(meta)
            .new_mark(demo.presses == 0)
            .on_click(cx.listener(|demo, _, _, cx| {
                demo.presses += 1;
                cx.notify();
            })),
    )
}

fn chosen(cx: &Context<Demo>) -> impl IntoElement {
    div().w(px(180.)).child(
        Card::new(
            "chosen",
            "A chosen one, with a name too long for its two lines",
        )
        .media(picture(cx))
        .meta("Kept")
        .selected(true)
        .on_click(|_, _, _| {}),
    )
}

fn offline(cx: &Context<Demo>) -> impl IntoElement {
    div().w(px(180.)).child(
        Card::new("offline", "Out of reach")
            .media(picture(cx))
            .meta("Not here")
            .offline(true),
    )
}

fn disabled(cx: &Context<Demo>) -> impl IntoElement {
    div().w(px(180.)).child(
        Card::new("disabled", "Not now")
            .media(picture(cx))
            .meta("Locked")
            .cut(Cut::top_right(12.))
            .on_click(|_, _, _| {})
            .disabled(true),
    )
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open, reaches_nothing};

    #[gpui::test]
    fn tab_reaches_it_and_return_opens_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Card, "card");
        // Tab
        window.simulate_keystrokes("tab");
        assert!(line(&mut window, "A new one").ends_with("focused"));
        // Return
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.presses), 1);
    }

    #[gpui::test]
    fn a_disabled_card_is_out_of_the_tab_order(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Card, "disabled");
        assert!(reaches_nothing(&mut window));
    }
}
