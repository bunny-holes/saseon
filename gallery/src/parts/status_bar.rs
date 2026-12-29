//! The examples of [`StatusBar`].

use saseon::Sizable as _;
use saseon::description_list::DescriptionList;
use saseon::readout::Readout;
use saseon::status_bar::StatusBar;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["status-bar", "large"];

/// The keys the page lists: none, as a status bar takes no focus.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "large" => large().into_any_element(),
        _ => status_bar().into_any_element(),
    }
}

fn status_bar() -> impl IntoElement {
    div().w_full().max_w(px(480.)).child(
        StatusBar::new()
            .left("main")
            .left("2 changes")
            .child("Saved")
            .right("Ln 12, Col 4")
            .right("UTF-8"),
    )
}

fn large() -> impl IntoElement {
    div().w_full().max_w(px(640.)).child(
        StatusBar::new()
            .large()
            .left(
                DescriptionList::strip()
                    .large()
                    .item("Pointer on", "surface", 1),
            )
            .right(
                Readout::new("code")
                    .accessibility_label("Pairing code")
                    .value("482913")
                    .grouped(3),
            ),
    )
}
