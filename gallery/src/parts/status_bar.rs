//! The examples of [`StatusBar`].

use gpui::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};
use saseon::status_bar::StatusBar;

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["status-bar"];

/// The keys the page lists: none, as a status bar takes no focus.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(_: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    div()
        .w(px(480.))
        .child(
            StatusBar::new()
                .left("main")
                .left("2 changes")
                .child("Saved")
                .right("Ln 12, Col 4")
                .right("UTF-8"),
        )
        .into_any_element()
}
