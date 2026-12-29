//! The examples of shimmering text.

use std::time::Duration;

use saseon::shimmer::{ShimmerStyle, ShimmerText};
use saseon::{ActiveTheme as _, StyledExt as _, styled::ThemeStyled as _, text::Step};
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["shimmer", "slow"];

/// The keys the page lists: none, as the words take no focus.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    let theme = cx.theme();
    let words = match example {
        "slow" => ShimmerText::new("Reading 1,284 files…").with_shimmer_style(
            ShimmerStyle::new()
                .duration(Duration::from_secs(4))
                .spread(0.5),
        ),
        _ => ShimmerText::new("Thinking…"),
    };
    div()
        .p(px(12.))
        .v_flex()
        .bg(theme.panel())
        .text_color(theme.muted())
        .step(Step::Body)
        .child(words)
        .into_any_element()
}
