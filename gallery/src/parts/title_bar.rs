//! The examples of [`TitleBar`].

use saseon::ActiveTheme as _;
use saseon::draw::Cut;
use saseon::label::Label;
use saseon::title_bar::{TitleBar, WindowKey};
use saseon::window_border::WindowBorder;
use saseon::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _,
    div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["title-bar", "close-only"];

/// The keys the page lists: none, as a window's keys are not in the Tab order, as on a Mac; the test below shows it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "close-only" => close_only(cx).into_any_element(),
        _ => title_bar(cx).into_any_element(),
    }
}

fn title_bar(cx: &Context<Demo>) -> impl IntoElement {
    div()
        .id("window")
        .w_full()
        .max_w(px(420.))
        .h(px(80.))
        .child(
            WindowBorder::new().child(
                TitleBar::new()
                    .on_close_window(|_, _, _| {})
                    .child(Label::micro("TITLE").text_color(cx.theme().ink())),
            ),
        )
}

fn close_only(cx: &Context<Demo>) -> impl IntoElement {
    div()
        .id("small-window")
        .w_full()
        .max_w(px(420.))
        .h(px(80.))
        .child(
            WindowBorder::new()
                .cut(Cut::top_right(16.))
                .marks(false)
                .child(
                    TitleBar::new()
                        .on_close_window(|_, _, _| {})
                        .keys([WindowKey::Close])
                        .child(Label::micro("PICTURE").text_color(cx.theme().ink())),
                ),
        )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn its_keys_are_not_in_the_tab_order(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::TitleBar, "title-bar");
        assert!(reaches_nothing(&mut window));
    }
}
