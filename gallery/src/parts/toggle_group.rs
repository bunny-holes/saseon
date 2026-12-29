//! The examples of [`ToggleGroup`].

use saseon::button::{Toggle, ToggleGroup};
use saseon::icon::IconName;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _, Styled as _, div, px};
use saseon::{Disableable as _, Sizable as _, component::Size};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 5] = ["toggle-group", "icons", "wrap", "multiple", "disabled"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 5] = [
    ("Tab", "focus_group"),
    ("→ ↓", "next_choice"),
    ("← ↑", "previous_choice"),
    ("Home", "first_choice"),
    ("End", "last_choice"),
];

/// How an example starts: the middle cell chosen.
pub(super) fn start(_: &str, demo: &mut Demo) {
    demo.chosen = 1;
}

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "icons" => icons(demo, cx).into_any_element(),
        "wrap" => wrap(demo, cx).into_any_element(),
        "multiple" => multiple(demo, cx).into_any_element(),
        "disabled" => disabled().into_any_element(),
        _ => toggle_group(demo, cx).into_any_element(),
    }
}

fn toggle_group(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    ToggleGroup::new("look")
        .segmented()
        .single()
        .accessibility_label("Look")
        .children(
            ["System", "Light", "Dark"]
                .into_iter()
                .enumerate()
                .map(|(at, label)| {
                    Toggle::new(("look", at))
                        .label(label)
                        .checked(at == demo.chosen)
                }),
        )
        .on_click(cx.listener(|demo, cells: &Vec<bool>, _, cx| {
            demo.chosen = cells.iter().position(|on| *on).unwrap_or_default();
            cx.notify();
        }))
}

fn icons(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    ToggleGroup::new("view")
        .segmented()
        .single()
        .accessibility_label("View")
        .with_size(Size::Small)
        .children(
            [
                (IconName::Grid, "Grid"),
                (IconName::Large, "Large"),
                (IconName::List, "List"),
            ]
            .into_iter()
            .enumerate()
            .map(|(at, (icon, name))| {
                Toggle::new(("view", at))
                    .icon(icon)
                    .tooltip(name)
                    .checked(at == demo.chosen)
            }),
        )
        .on_click(cx.listener(|demo, cells: &Vec<bool>, _, cx| {
            demo.chosen = cells.iter().position(|on| *on).unwrap_or_default();
            cx.notify();
        }))
}

fn wrap(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    div().max_w(px(240.)).child(
        ToggleGroup::new("speed")
            .single()
            .accessibility_label("Speed")
            .with_size(Size::Small)
            .wrap()
            .children(
                ["0.5×", "0.75×", "1×", "1.25×", "1.5×", "2×", "3×"]
                    .into_iter()
                    .enumerate()
                    .map(|(at, label)| {
                        Toggle::new(("speed", at))
                            .label(label)
                            .checked(at == demo.chosen)
                    }),
            )
            .on_click(cx.listener(|demo, cells: &Vec<bool>, _, cx| {
                demo.chosen = cells.iter().position(|on| *on).unwrap_or_default();
                cx.notify();
            })),
    )
}

fn disabled() -> impl IntoElement {
    ToggleGroup::new("look-disabled")
        .segmented()
        .single()
        .accessibility_label("Look")
        .children(
            ["System", "Light", "Dark"]
                .into_iter()
                .enumerate()
                .map(|(at, label)| {
                    Toggle::new(("look-disabled", at))
                        .label(label)
                        .checked(at == 1)
                }),
        )
        .disabled(true)
}

/// Marks of a text, any of them on at once: the cells the demo's bits say are on.
fn multiple(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    ToggleGroup::new("marks")
        .segmented()
        .accessibility_label("Marks")
        .multiple(true)
        .children(
            ["Bold", "Italic", "Underline"]
                .into_iter()
                .enumerate()
                .map(|(at, label)| {
                    Toggle::new(("marks", at))
                        .label(label)
                        .checked(demo.chosen & (1 << at) != 0)
                }),
        )
        .on_click(cx.listener(|demo, cells: &Vec<bool>, _, cx| {
            demo.chosen = cells
                .iter()
                .enumerate()
                .filter(|(_, on)| **on)
                .fold(0, |bits, (at, _)| bits | (1 << at));
            cx.notify();
        }))
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;
    use saseon::test::TestWindowExt as _;

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn tab_lands_on_the_chosen_cell_and_the_arrows_home_and_end_choose(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::ToggleGroup, "toggle-group");
        let chosen =
            |window: &mut saseon::VisualTestContext| demo.read_with(window, |demo, _| demo.chosen);
        // Tab
        window.simulate_keystrokes("tab");
        assert_eq!(
            window
                .update(|window, _| window.find(("look", 1usize)))
                .focused(),
            Some(true)
        );
        // → ↓, round from the last
        window.simulate_keystrokes("right");
        assert_eq!(chosen(&mut window), 2);
        window.simulate_keystrokes("down");
        assert_eq!(chosen(&mut window), 0);
        // ← ↑, round from the first
        window.simulate_keystrokes("left");
        assert_eq!(chosen(&mut window), 2);
        window.simulate_keystrokes("up");
        assert_eq!(chosen(&mut window), 1);
        // Home, End
        window.simulate_keystrokes("home");
        assert_eq!(chosen(&mut window), 0);
        window.simulate_keystrokes("end");
        assert_eq!(chosen(&mut window), 2);
    }

    #[saseon::test]
    fn a_disabled_group_is_out_of_the_tab_order(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::ToggleGroup, "disabled");
        window.simulate_keystrokes("tab");
        let cell = window.update(|window, _| window.find(("look-disabled", 1usize)));
        assert_ne!(cell.focused(), Some(true));
        assert_eq!(cell.disabled(), Some(true));
    }
}
