//! The examples of [`TabBar`] and its [`Tab`]s.

use saseon::Sizable as _;
use saseon::icon::IconName;
use saseon::tab::{Tab, TabBar};
use saseon::{AnyElement, Axis, Context, IntoElement};

use super::Demo;

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 3] = ["tabs", "icons", "side"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 6] = [
    ("Tab", "focus_chosen_tab"),
    ("→ ↓", "next_tab"),
    ("← ↑", "previous_tab"),
    ("Home", "first_tab"),
    ("End", "last_tab"),
    ("Space", "choose_tab"),
];

pub(super) fn draw(example: &str, demo: &Demo, cx: &Context<Demo>) -> AnyElement {
    match example {
        "icons" => icons(demo, cx).into_any_element(),
        "side" => side(demo, cx).into_any_element(),
        _ => tabs(demo, cx).into_any_element(),
    }
}

fn tabs(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    TabBar::new("pages")
        .accessibility_label("Pages")
        .child(Tab::new().label("Examples"))
        .child(Tab::new().label("Library"))
        .child(Tab::new().label("Notes"))
        .selected_index(demo.chosen)
        .on_click(cx.listener(|demo, at: &usize, _, cx| {
            demo.chosen = *at;
            cx.notify();
        }))
}

fn icons(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    TabBar::new("views")
        .accessibility_label("Views")
        .small()
        .child(Tab::new().icon(IconName::Grid).tooltip("Grid"))
        .child(Tab::new().icon(IconName::List).tooltip("List"))
        .selected_index(demo.chosen)
        .on_click(cx.listener(|demo, at: &usize, _, cx| {
            demo.chosen = *at;
            cx.notify();
        }))
}

fn side(demo: &Demo, cx: &Context<Demo>) -> impl IntoElement {
    TabBar::new("sections")
        .accessibility_label("Sections")
        .axis(Axis::Vertical)
        .child(Tab::new().icon(IconName::Layout).tooltip("Layout"))
        .child(Tab::new().icon(IconName::Settings).tooltip("Settings"))
        .child(Tab::new().icon(IconName::Log).tooltip("Log").dot(true))
        .selected_index(demo.chosen)
        .on_click(cx.listener(|demo, at: &usize, _, cx| {
            demo.chosen = *at;
            cx.notify();
        }))
}

#[cfg(test)]
mod tests {
    use saseon::test::TestWindowExt as _;
    use saseon::{ElementId, TestAppContext, VisualTestContext};

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn tab_lands_on_the_chosen_tab_the_arrows_move_the_focus_and_space_chooses(
        cx: &mut TestAppContext,
    ) {
        let (demo, mut window) = open(cx, Part::Tabs, "tabs");
        let focused = |window: &mut VisualTestContext, at: u64| {
            window
                .update(|window, _| window.find(ElementId::NamedInteger("pages-tab".into(), at)))
                .focused()
        };
        // Tab
        window.simulate_keystrokes("tab");
        assert_eq!(focused(&mut window, 0), Some(true));
        // →, round from the last; ←, round from the first: the focus moves, the choice stays
        window.simulate_keystrokes("right");
        assert_eq!(focused(&mut window, 1), Some(true));
        window.simulate_keystrokes("left left");
        assert_eq!(focused(&mut window, 2), Some(true));
        // Home, End
        window.simulate_keystrokes("home");
        assert_eq!(focused(&mut window, 0), Some(true));
        window.simulate_keystrokes("end");
        assert_eq!(focused(&mut window, 2), Some(true));
        assert_eq!(demo.read_with(&window, |demo, _| demo.chosen), 0);
        // Space
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.chosen), 2);
    }

    #[saseon::test]
    fn down_the_side_the_arrows_are_down_and_up(cx: &mut TestAppContext) {
        let (demo, mut window) = open(cx, Part::Tabs, "side");
        let focused = |window: &mut VisualTestContext, at: u64| {
            window
                .update(|window, _| window.find(ElementId::NamedInteger("sections-tab".into(), at)))
                .focused()
        };
        // Tab
        window.simulate_keystrokes("tab");
        assert_eq!(focused(&mut window, 0), Some(true));
        // ↓, round from the last; ↑, round from the first: the focus moves, the choice stays
        window.simulate_keystrokes("down");
        assert_eq!(focused(&mut window, 1), Some(true));
        window.simulate_keystrokes("up up");
        assert_eq!(focused(&mut window, 2), Some(true));
        window.simulate_keystrokes("down");
        assert_eq!(focused(&mut window, 0), Some(true));
        // → and ← are not the column's
        window.simulate_keystrokes("right left");
        assert_eq!(focused(&mut window, 0), Some(true));
        // Home, End
        window.simulate_keystrokes("home");
        assert_eq!(focused(&mut window, 0), Some(true));
        window.simulate_keystrokes("end");
        assert_eq!(focused(&mut window, 2), Some(true));
        assert_eq!(demo.read_with(&window, |demo, _| demo.chosen), 0);
        // Space
        window.update(|window, cx| window.press("space", cx));
        window.run_until_parked();
        assert_eq!(demo.read_with(&window, |demo, _| demo.chosen), 2);
    }
}
