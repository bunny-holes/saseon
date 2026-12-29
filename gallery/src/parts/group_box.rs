//! The examples of [`GroupBox`].

use saseon::group_box::{GroupBox, GroupBoxVariant, GroupBoxVariants as _};
use saseon::switch::Switch;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["group-box", "fill", "outline"];

/// The keys the page lists: none, as a group takes no focus; the controls in it do.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    let variant = match example {
        "fill" => GroupBoxVariant::Fill,
        "outline" => GroupBoxVariant::Outline,
        _ => GroupBoxVariant::Normal,
    };
    div()
        .w_full()
        .max_w(px(360.))
        .child(
            GroupBox::new()
                .id(example.to_owned())
                .with_variant(variant)
                .title("Notifications")
                .accessibility_label("Notifications")
                .child(Switch::new("sounds").label("Play a sound").checked(true))
                .child(Switch::new("badges").label("Show a badge"))
                .footer("Changes apply at once."),
        )
        .into_any_element()
}
