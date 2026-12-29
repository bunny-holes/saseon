//! The examples of [`DescriptionList`].

use saseon::description_list::DescriptionList;
use saseon::{AnyElement, Context, IntoElement, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 4] = ["description-list", "bordered", "vertical", "strip"];

/// The keys the page lists: none, as a list of details takes no focus.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "bordered" => list()
            .bordered(true)
            .label_width(px(96.))
            .into_any_element(),
        "vertical" => vertical().into_any_element(),
        "strip" => strip().into_any_element(),
        _ => list().into_any_element(),
    }
}

fn list() -> DescriptionList {
    DescriptionList::new()
        .columns(2)
        .item("Name", "saseon", 1)
        .item("Version", "0.6.0", 1)
        .separator()
        .item("Licence", "MIT OR Apache-2.0", 2)
}

fn vertical() -> impl IntoElement {
    DescriptionList::vertical()
        .columns(3)
        .item("Kind", "Library", 1)
        .item("Since", "2026", 1)
        .item("Platforms", "macOS, Windows, Linux, iOS, web", 1)
}

fn strip() -> impl IntoElement {
    DescriptionList::strip()
        .item("Address", "192.168.0.12", 1)
        .item("Port", "24800", 1)
        .item("Cipher", "ML-KEM", 1)
        .separator()
        .item("Uptime", "14 days", 1)
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn a_list_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::DescriptionList, "bordered");
        assert!(reaches_nothing(&mut window));
    }
}
