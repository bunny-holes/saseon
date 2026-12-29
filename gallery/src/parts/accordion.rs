//! The examples of [`Accordion`].

use saseon::accordion::Accordion;
use saseon::icon::IconName;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["accordion", "multiple"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus"), ("Return", "open_section")];

/// The first section starts open.
pub(super) fn start(_: &str, demo: &mut Demo) {
    demo.chosen = 1;
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    let open = |ix: usize| demo.chosen & (1 << ix) != 0;
    let accordion = Accordion::new(example.to_owned())
        .multiple(example == "multiple")
        .item(|item| {
            item.title("What is saseon?")
                .icon(IconName::Info)
                .open(open(0))
                .child("A line language for GPUI: every part drawn from one theme.")
        })
        .item(|item| {
            item.title("Which systems does it run on?")
                .open(open(1))
                .child("macOS, Windows, Linux, iOS and the web.")
        })
        .item(|item| {
            item.title("Can I bring my own colours?")
                .open(open(2))
                .child("Yes: make a Scheme of your own.")
        })
        .on_toggle_click(cx.listener(|demo, open: &[usize], _, cx| {
            demo.chosen = open.iter().fold(0, |mask, ix| mask | (1 << ix));
            cx.notify();
        }));
    div()
        .w_full()
        .max_w(px(420.))
        .child(accordion)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open};

    #[saseon::test]
    fn return_opens_the_focused_section(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Accordion, "accordion");
        window.update(|window, cx| window.press("tab", cx));
        window.update(|window, cx| window.press("tab", cx));
        window.run_until_parked();
        assert!(line(&mut window, "Which systems does it run on?").ends_with("focused"));
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.chosen), 0b10);
    }
}
