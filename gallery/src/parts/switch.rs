//! The examples of [`Switch`].

use gpui::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};
use saseon::Disableable as _;
use saseon::checkbox::Checkbox;
use saseon::icon::IconName;
use saseon::radio::Radio;
use saseon::space::Space;
use saseon::styled::ThemeStyled as _;
use saseon::styles::{Controls, StyleSheet};
use saseon::switch::Switch;
use saseon::text::Step;

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 4] = ["switch", "row", "disabled", "styles"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 3] =
    [("Tab", "focus"), ("Space", "toggle"), ("Return", "toggle")];

/// How an example starts: on, in `row`.
pub(super) fn start(example: &str, demo: &mut Demo) {
    demo.on = example == "row";
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "styles" => styles(demo, cx).into_any_element(),
        "row" => with_a_label(demo, cx).into_any_element(),
        "disabled" => disabled().into_any_element(),
        _ => switch(demo, cx).into_any_element(),
    }
}

/// The switch, the checkbox and the radio in each of the ways a style sheet makes them.
fn styles(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    let ways = [
        ("Instrument", Controls::Instrument),
        ("Cut", Controls::Cut),
        ("Block", Controls::Block),
        ("Round", Controls::Round),
    ];
    div()
        .w_full()
        .flex()
        .flex_wrap()
        .gap_by(Space::Section)
        .children(ways.map(|(name, way)| {
            let id = |part: &str| gpui::ElementId::Name(format!("{name}-{part}").into());
            let turn = || {
                cx.listener(|demo, on: &bool, _, cx| {
                    demo.on = *on;
                    cx.notify();
                })
            };
            let check = |at: usize| {
                cx.listener(move |demo, _: &bool, _, cx| {
                    demo.presses ^= 1 << at;
                    cx.notify();
                })
            };
            let choose = |at: usize| {
                cx.listener(move |demo, _: &bool, _, cx| {
                    demo.chosen = at;
                    cx.notify();
                })
            };
            let line = || div().flex().items_center().gap_by(Space::Inset);
            StyleSheet::default().controls(way).scope(
                div()
                    .flex()
                    .flex_col()
                    .gap_by(Space::Inset)
                    .child(div().step(Step::Name).child(name))
                    .child(
                        line()
                            .child(
                                Switch::new(id("on"))
                                    .accessibility_label("Sync")
                                    .checked(!demo.on)
                                    .on_change(cx.listener(|demo, on: &bool, _, cx| {
                                        demo.on = !*on;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                Switch::new(id("off"))
                                    .accessibility_label("Sleep")
                                    .checked(demo.on)
                                    .on_change(turn()),
                            )
                            .child(
                                Switch::new(id("dim"))
                                    .accessibility_label("Locked")
                                    .checked(true)
                                    .disabled(true),
                            ),
                    )
                    .child(
                        line()
                            .child(
                                Checkbox::new(id("a"))
                                    .label("One")
                                    .checked(demo.presses & 1 == 0)
                                    .on_change(check(0)),
                            )
                            .child(
                                Checkbox::new(id("b"))
                                    .label("Two")
                                    .checked(demo.presses & 2 != 0)
                                    .on_change(check(1)),
                            )
                            .child(
                                Checkbox::new(id("c"))
                                    .label("Some")
                                    .indeterminate(true)
                                    .on_change(check(2)),
                            ),
                    )
                    .child(
                        line().children(["Light", "Dark", "System"].iter().enumerate().map(
                            |(at, label)| {
                                Radio::new(id(label))
                                    .label(*label)
                                    .checked(demo.chosen == at)
                                    .on_change(choose(at))
                            },
                        )),
                    ),
            )
        }))
}

fn switch(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    Switch::new("sync")
        .accessibility_label("Sync")
        .checked(demo.on)
        .on_change(cx.listener(|demo, on: &bool, _, cx| {
            demo.on = *on;
            cx.notify();
        }))
}

fn with_a_label(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    div().w_full().max_w(px(320.)).child(
        Switch::new("keep")
            .label("Keep in sync")
            .icon(IconName::Link)
            .checked(demo.on)
            .on_change(cx.listener(|demo, on: &bool, _, cx| {
                demo.on = *on;
                cx.notify();
            })),
    )
}

fn disabled() -> impl IntoElement {
    row()
        .child(
            Switch::new("dimmed")
                .accessibility_label("Dimmed")
                .disabled(true),
        )
        .child(
            Switch::new("dimmed-on")
                .accessibility_label("Dimmed and on")
                .checked(true)
                .disabled(true),
        )
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::open;

    #[gpui::test]
    fn tab_reaches_it_and_space_and_return_turn_it(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Switch, "switch");
        // Tab
        window.simulate_keystrokes("tab");
        assert_eq!(
            window.update(|window, _| window.find("sync")).focused(),
            Some(true)
        );
        // Space
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert!(demo.read_with(&window, |demo, _| demo.on));
        // Return
        window.update(|window, cx| window.press("enter", cx));
        window.run_until_parked();
        assert!(!demo.read_with(&window, |demo, _| demo.on));
    }

    #[gpui::test]
    fn a_disabled_switch_is_out_of_the_tab_order(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Switch, "disabled");
        window.simulate_keystrokes("tab");
        let dimmed = window.update(|window, _| window.find("dimmed"));
        assert_ne!(dimmed.focused(), Some(true));
        assert_eq!(dimmed.disabled(), Some(true));
    }
}
