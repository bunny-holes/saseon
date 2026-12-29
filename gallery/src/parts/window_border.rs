//! The examples of [`WindowBorder`].

use saseon::ActiveTheme as _;
use saseon::a11y::static_text;
use saseon::draw::Cut;
use saseon::styled::ThemeStyled as _;
use saseon::text::Step;
use saseon::theme::Tone;
use saseon::window_border::WindowBorder;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["window-border", "cut", "maximized"];

/// The keys the page lists: none, as an edge takes no focus; the test below shows it.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "cut" => cut(cx).into_any_element(),
        "maximized" => maximized(cx).into_any_element(),
        _ => window_border(cx).into_any_element(),
    }
}

/// What a window holds, in muted words.
fn body(line: &'static str, cx: &Context<Demo>) -> impl IntoElement {
    div()
        .p(px(16.))
        .step(Step::Small)
        .tone(Tone::Muted, cx.theme())
        .child(static_text(line, line, div().child(line)))
}

fn window_border(cx: &Context<Demo>) -> impl IntoElement {
    div()
        .w_full()
        .max_w(px(420.))
        .h(px(110.))
        .child(WindowBorder::new().child(body("A window's own edge", cx)))
}

fn cut(cx: &Context<Demo>) -> impl IntoElement {
    div().w_full().max_w(px(420.)).h(px(110.)).child(
        WindowBorder::new()
            .cut(Cut::top_right(16.))
            .marks(false)
            .child(body("A picture in picture", cx)),
    )
}

fn maximized(cx: &Context<Demo>) -> impl IntoElement {
    div().w_full().max_w(px(420.)).h(px(110.)).child(
        WindowBorder::new()
            .maximized(true)
            .child(body("Edge to edge", cx)),
    )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn an_edge_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::WindowBorder, "window-border");
        assert!(reaches_nothing(&mut window));
    }
}
