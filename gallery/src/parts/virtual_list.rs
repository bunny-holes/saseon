//! The examples of the virtual list.

use std::rc::Rc;

use saseon::h_virtual_list;
use saseon::{ActiveTheme as _, styled::ThemeStyled as _, text::Step, v_virtual_list};
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px, size};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["rows", "columns"];

/// The keys the page lists: none, as the list takes no focus of its own.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "columns" => columns(cx).into_any_element(),
        _ => rows(cx).into_any_element(),
    }
}

/// Ten thousand rows of one height; only those in view are made.
fn rows(cx: &Context<Demo>) -> impl IntoElement {
    let theme = cx.theme();
    let (ink, muted) = (theme.ink(), theme.muted());
    let sizes = Rc::new(vec![size(px(280.), px(28.)); 10_000]);
    div()
        .w_full()
        .max_w(px(280.))
        .h(px(168.))
        .bg(theme.panel())
        .child(
            v_virtual_list(cx.entity(), "rows", sizes, move |_, range, _, _| {
                range
                    .map(|row| {
                        div()
                            .w_full()
                            .h(px(28.))
                            .px(px(12.))
                            .flex()
                            .items_center()
                            .justify_between()
                            .step(Step::Body)
                            .text_color(ink)
                            .child(format!("Row {}", row + 1))
                            .child(
                                div()
                                    .step(Step::Mono)
                                    .text_color(muted)
                                    .child(format!("{row:04x}")),
                            )
                    })
                    .collect()
            })
            .size_full(),
        )
}

/// A thousand columns side by side, scrolled across.
fn columns(cx: &Context<Demo>) -> impl IntoElement {
    let theme = cx.theme();
    let (ink, hair) = (theme.ink(), theme.hair());
    let sizes = Rc::new(vec![size(px(64.), px(96.)); 1000]);
    div()
        .w_full()
        .max_w(px(280.))
        .h(px(96.))
        .bg(theme.panel())
        .child(
            h_virtual_list(cx.entity(), "columns", sizes, move |_, range, _, _| {
                range
                    .map(|column| {
                        div()
                            .w(px(64.))
                            .h_full()
                            .border_r_1()
                            .border_color(hair)
                            .flex()
                            .items_center()
                            .justify_center()
                            .step(Step::Mono)
                            .text_color(ink)
                            .child(format!("{}", column + 1))
                    })
                    .collect()
            })
            .size_full(),
        )
}
