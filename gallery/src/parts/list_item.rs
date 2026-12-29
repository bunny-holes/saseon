//! The examples of [`ListItem`].

use saseon::icon::{Icon, IconName};
use saseon::list::ListItem;
use saseon::readout::Readout;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};
use saseon::{Disableable as _, Sizable as _};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 5] = ["list-item", "large", "chosen", "offline", "disabled"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 2] = [("Tab", "focus"), ("Return", "press")];

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "large" => large().into_any_element(),
        "chosen" => chosen().into_any_element(),
        "offline" => offline().into_any_element(),
        "disabled" => disabled().into_any_element(),
        _ => list_item(demo, cx).into_any_element(),
    }
}

/// Rows down a column, as a list holds them.
fn rows() -> saseon::Div {
    div().w_full().max_w(px(420.)).flex().flex_col().gap(px(4.))
}

fn list_item(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let meta = match demo.presses {
        0 => "Today".to_owned(),
        presses => format!("Opened {presses} times"),
    };
    rows()
        .child(
            ListItem::new("plain")
                .title("A row")
                .meta(meta)
                .on_click(cx.listener(|demo, _, _, cx| {
                    demo.presses += 1;
                    cx.notify();
                })),
        )
        .child(
            ListItem::new("new")
                .title("A new row")
                .meta("Today")
                .new_mark(true),
        )
}

fn large() -> impl IntoElement {
    let devices = [
        ("desk-pc", "192.168.0.21", Some("3")),
        ("kiosk", "192.168.0.61", Some("14")),
        ("thinkpad", "192.168.0.34", None),
    ];
    div()
        .w_full()
        .max_w(px(420.))
        .flex()
        .flex_col()
        .children(devices.map(|(name, address, latency)| {
            ListItem::new(name)
                .large()
                .title(name)
                .meta(address)
                .leading(Icon::new(IconName::Grid))
                .offline(latency.is_none())
                .selected(name == "desk-pc")
                .suffix(move |_, _| {
                    let reading =
                        Readout::new(format!("{name}-latency")).accessibility_label("Latency");
                    match latency {
                        Some(latency) => reading.value(latency).unit("ms"),
                        None => reading,
                    }
                })
        }))
}

fn chosen() -> impl IntoElement {
    rows().child(
        ListItem::new("chosen")
            .title("A chosen row")
            .meta("Yesterday")
            .selected(true),
    )
}

fn offline() -> impl IntoElement {
    rows().child(
        ListItem::new("offline")
            .title("A row out of reach")
            .meta("Not here")
            .offline(true),
    )
}

fn disabled() -> impl IntoElement {
    rows().child(
        ListItem::new("disabled")
            .title("A row not now")
            .meta("Locked")
            .on_click(|_, _, _| {})
            .disabled(true),
    )
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::{line, open, reaches_nothing};

    #[saseon::test]
    fn tab_reaches_a_row_and_return_opens_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::ListItem, "list-item");
        // Tab
        window.simulate_keystrokes("tab");
        assert!(line(&mut window, "A row").ends_with("focused"));
        // Return
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.presses), 1);
    }

    #[saseon::test]
    fn a_disabled_row_is_out_of_the_tab_order(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::ListItem, "disabled");
        assert!(reaches_nothing(&mut window));
    }
}
