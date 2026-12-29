//! The examples of [`MessageScroller`].

use saseon::ActiveTheme as _;
use saseon::Sizable as _;
use saseon::a11y::static_text;
use saseon::button::Button;
use saseon::message_scroller::{MessageRow, MessageScroller, MessageScrollerState};
use saseon::styled::ThemeStyled as _;
use saseon::text::Step;
use saseon::{
    AnyElement, AppContext as _, Context, IntoElement, ParentElement as _, Styled as _, div, px,
};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 1] = ["message-scroller"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus"), ("Space", "add_a_line")];

/// How many lines the list starts with.
const LINES: usize = 1_000;

/// The list's lines, made the first time it is drawn: its state is an entity.
pub(super) fn prepare(demo: &mut Demo, cx: &mut Context<Demo>) {
    if demo.lines.is_none() {
        demo.lines = Some(cx.new(|cx| MessageScrollerState::new(LINES, cx)));
    }
}

pub(super) fn draw(_: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    message_scroller(demo, cx).into_any_element()
}

fn message_scroller(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let Some(lines) = demo.lines.clone() else {
        return div();
    };
    let muted = cx.theme().muted();
    let add = lines.clone();
    div()
        .w_full()
        .max_w(px(420.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(
            div().h(px(140.)).flex().flex_col().child(
                MessageScroller::new("lines", lines, |ix, _, _| {
                    let line = format!("Line {}", ix + 1);
                    MessageRow::new(
                        ("row", ix),
                        static_text(
                            ("line", ix),
                            line.clone(),
                            div().step(Step::Body).child(line),
                        ),
                    )
                })
                .accessibility_label("Lines")
                .gap(px(4.))
                .head(Some(move |_: &mut saseon::Window, _: &mut saseon::App| {
                    static_text(
                        "start",
                        "The first line",
                        div()
                            .step(Step::Small)
                            .text_color(muted)
                            .child("The first line"),
                    )
                    .into_any_element()
                }))
                .with_jump_button_count_label(|unseen| {
                    if unseen == 0 {
                        "Newest".into()
                    } else {
                        format!("{unseen} new").into()
                    }
                }),
            ),
        )
        .child(
            div()
                .flex()
                .child(
                    Button::new("add")
                        .label("Add a line")
                        .small()
                        .on_click(move |_, _, cx| {
                            add.update(cx, |lines, cx| lines.append(1, cx));
                        }),
                ),
        )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn tab_reaches_the_button_and_space_adds_a_line(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::MessageScroller, "message-scroller");
        let lines = demo.read_with(&window, |demo, _| demo.lines.clone().expect("drawn"));
        // Tab
        window.simulate_keystrokes("tab");
        assert_eq!(
            window.update(|window, _| window.find("add")).focused(),
            Some(true)
        );
        // Space
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(
            lines.read_with(&window, |lines, _| lines.item_count()),
            super::LINES + 1
        );
    }
}
