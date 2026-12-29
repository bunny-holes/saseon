//! The examples of [`Kbd`].

use saseon::kbd::Kbd;
use saseon::{AnyElement, Context, IntoElement, Keystroke, ParentElement as _};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["kbd", "outline"];

/// The keys the page lists: none, as a key's hint takes no focus.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "outline" => outline().into_any_element(),
        _ => kbd().into_any_element(),
    }
}

fn key(text: &'static str) -> Kbd {
    Kbd::new(Keystroke::parse(text).expect("a keystroke the page writes"))
}

fn kbd() -> impl IntoElement {
    row()
        .child(key("cmd-k"))
        .child(key("ctrl-shift-p"))
        .child(key("escape"))
        .child(Kbd::label("↑↓"))
}

fn outline() -> impl IntoElement {
    row()
        .child(key("cmd-k").outline())
        .child(key("enter").outline())
        .child(key("tab").appearance(false))
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn a_key_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Kbd, "kbd");
        assert!(reaches_nothing(&mut window));
    }
}
