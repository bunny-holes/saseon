//! The examples of [`Icon`] and [`IconName`].

use saseon::ActiveTheme as _;
use saseon::icon::{Icon, IconName};
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["icon", "all"];

/// The keys the page lists: none, as an icon takes no focus; the test below shows it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "all" => all(cx).into_any_element(),
        _ => icon().into_any_element(),
    }
}

fn icon() -> impl IntoElement {
    row()
        .gap(px(16.))
        .child(
            Icon::new(IconName::Info)
                .id("info")
                .accessibility_label("Information"),
        )
        .child(
            Icon::new(IconName::Warn)
                .id("warn")
                .accessibility_label("Warning"),
        )
        .child(
            Icon::new(IconName::Off)
                .id("off")
                .accessibility_label("Offline"),
        )
}

fn all(cx: &Context<Demo>) -> impl IntoElement {
    let ink = cx.theme().ink();
    div()
        .w_full()
        .max_w(px(640.))
        .flex()
        .flex_wrap()
        .gap(px(16.))
        // One by one: an array of them all, handed on by value, takes nearly all of a thread's stack in a debug build.
        .children(IconName::DRAWN.iter().map(|name| {
            saseon::svg()
                .path(name.path())
                .size(px(20.))
                .flex_none()
                .text_color(ink)
        }))
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn an_icon_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Icon, "icon");
        assert!(reaches_nothing(&mut window));
    }
}
