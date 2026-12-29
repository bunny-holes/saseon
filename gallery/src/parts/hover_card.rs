//! The examples of [`HoverCard`].

use saseon::avatar::Avatar;
use saseon::hover_card::HoverCard;
use saseon::link::Link;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["hover-card"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(_: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    HoverCard::new("author")
        .trigger(
            Link::new("author-link")
                .label("@ada")
                .on_click(|_, _, _| {}),
        )
        .content(|_, _, _| {
            div()
                .w(px(240.))
                .flex()
                .gap(px(12.))
                .child(Avatar::new().name("Ada Lovelace"))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child("Ada Lovelace")
                        .child("Wrote the first program, in 1843."),
                )
        })
        .into_any_element()
}
