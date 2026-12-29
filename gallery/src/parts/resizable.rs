//! The examples of [`h_resizable`] and [`v_resizable`].

use saseon::ActiveTheme as _;
use saseon::resizable::{h_resizable, resizable_panel, v_resizable};
use saseon::{
    AnyElement, Context, InteractiveElement as _, IntoElement, ParentElement as _, Styled as _,
    div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["resizable", "nested"];

/// The keys the page lists: none, as a divider is moved by the pointer alone; the test below shows it takes no focus.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 0] = [];

fn pane(name: &'static str, cx: &Context<Demo>) -> impl IntoElement {
    let theme = *cx.theme();
    div()
        .id(name)
        .size_full()
        .p(px(12.))
        .bg(theme.panel())
        .text_color(theme.muted())
        .child(name)
}

pub(super) fn draw(example: &str, _: &Demo, cx: &Context<Demo>) -> AnyElement {
    let group = if example == "nested" {
        h_resizable("layout")
            .child(resizable_panel().size(px(180.)).child(pane("Files", cx)))
            .child(
                resizable_panel().child(
                    v_resizable("page")
                        .child(resizable_panel().size(px(120.)).child(pane("Page", cx)))
                        .child(resizable_panel().child(pane("Log", cx))),
                ),
            )
    } else {
        h_resizable("layout")
            .child(resizable_panel().size(px(200.)).child(pane("Files", cx)))
            .child(resizable_panel().child(pane("Page", cx)))
    };
    div()
        .w_full()
        .max_w(px(560.))
        .h(px(200.))
        .child(group)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::{open, reaches_nothing};

    #[saseon::test]
    fn a_divider_takes_no_focus(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Resizable, "resizable");
        assert!(reaches_nothing(&mut window));
    }
}
