//! The examples of the scroll area.

use saseon::button::Button;
use saseon::scroll::{ScrollableElement as _, ScrollableMask};
use saseon::theme::Theme;
use saseon::{ActiveTheme as _, Sizable as _, styled::ThemeStyled as _, text::Step};
use saseon::{
    AnyElement, Axis, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    StatefulInteractiveElement as _, Styled as _, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 4] = ["scroll", "both", "strip", "glide"];

/// The keys the page lists: none, as the area takes no focus of its own; one in it that does is scrolled into view.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "both" => both(cx).into_any_element(),
        "strip" => strip(demo, cx).into_any_element(),
        "glide" => glide(demo, cx).into_any_element(),
        _ => scroll(cx).into_any_element(),
    }
}

/// Twenty releases in a column that shows six of them.
fn scroll(cx: &Context<Demo>) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .id("releases")
        .w_full()
        .max_w(px(280.))
        .h(px(168.))
        .bg(theme.panel())
        .overflow_y_scrollbar()
        .children((1..=20).rev().map(|minor| release(minor, theme)))
}

fn release(minor: usize, theme: &Theme) -> impl IntoElement {
    div()
        .h(px(28.))
        .px(px(12.))
        .flex()
        .items_center()
        .step(Step::Body)
        .text_color(theme.ink())
        .child(format!("Version 0.{minor}.0"))
}

/// A grid of cells wider and taller than the area, scrolled either way.
fn both(cx: &Context<Demo>) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .id("grid")
        .w_full()
        .max_w(px(280.))
        .h(px(168.))
        .bg(theme.panel())
        .overflow_scrollbar()
        .child(div().flex().flex_col().children((1..=12).map(|row| {
            div().flex().children((b'A'..=b'L').map(move |column| {
                div()
                    .w(px(56.))
                    .h(px(28.))
                    .flex_none()
                    .px(px(8.))
                    .flex()
                    .items_center()
                    .step(Step::Mono)
                    .text_color(theme.muted())
                    .child(format!("{}{row}", char::from(column)))
            }))
        })))
}

/// A strip of tags that scrolls sideways inside a column that scrolls down: the mask takes the sideways wheel and
/// leaves the rest to the column.
fn strip(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let theme = cx.theme();
    let handle = &demo.strip;
    div()
        .id("column")
        .w_full()
        .max_w(px(280.))
        .h(px(168.))
        .bg(theme.panel())
        .overflow_y_scrollbar()
        .child(
            div()
                .relative()
                .h(px(40.))
                .child(
                    div()
                        .id("tags")
                        .size_full()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .px(px(12.))
                        .overflow_hidden()
                        .track_scroll(handle)
                        .children((1..=16).map(|tag| {
                            div()
                                .flex_none()
                                .px(px(8.))
                                .border_1()
                                .border_color(theme.hair())
                                .step(Step::Mono)
                                .text_color(theme.ink())
                                .child(format!("tag-{tag}"))
                        })),
                )
                .child(ScrollableMask::new(Axis::Horizontal, handle)),
        )
        .children((1..=8).map(|row| {
            div()
                .h(px(28.))
                .px(px(12.))
                .flex()
                .items_center()
                .step(Step::Body)
                .text_color(theme.ink())
                .child(format!("Row {row}"))
        }))
}

/// The releases again, with a button that takes the column to one of them over a moment.
fn glide(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let theme = cx.theme();
    let scroll = &demo.releases;
    div()
        .w_full()
        .max_w(px(280.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(div().flex().gap(px(8.)).children(
            [("newest", 20), ("middle", 10), ("oldest", 1)].map(|(id, minor)| {
                let scroll = scroll.clone();
                Button::new(id)
                    .label(format!("0.{minor}.0"))
                    .small()
                    .on_click(move |_, window, cx| {
                        scroll.glide_to_top_of_item(20 - minor, window, cx);
                    })
            }),
        ))
        .child(
            div()
                .relative()
                .child(
                    div()
                        .id("releases")
                        .h(px(168.))
                        .bg(theme.panel())
                        .overflow_y_scroll()
                        .track_scroll(scroll)
                        .children((1..=20).rev().map(|minor| release(minor, theme))),
                )
                .vertical_scrollbar(scroll),
        )
}
