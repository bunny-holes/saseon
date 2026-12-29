//! The examples of [`Tooltip`](saseon::tooltip::Tooltip): a button's, and the label alone.

use saseon::button::Button;
use saseon::icon::IconName;
use saseon::tooltip::TooltipLabel;
use saseon::{AnyElement, Context, IntoElement, ParentElement as _};

use super::{Demo, row};

/// The examples, in the order of the page.
pub(super) const EXAMPLES: [&str; 2] = ["tooltip", "label"];

/// The keys the page lists, each with what it does by the name of its words; the tests below press each.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the site reads it out of this file")
)]
pub(super) const KEYS: [(&str, &str); 1] = [("Tab", "show_tip")];

pub(super) fn draw(example: &str, _: &Demo, _: &Context<Demo>) -> AnyElement {
    match example {
        "label" => label().into_any_element(),
        _ => tooltip().into_any_element(),
    }
}

fn tooltip() -> impl IntoElement {
    row()
        .child(Button::icon_only("copy", IconName::Copy, "Copy").on_click(|_, _, _| {}))
        .child(
            Button::icon_only("settings", IconName::Settings, "Settings")
                .tooltip_placement(saseon::Placement::Right)
                .on_click(|_, _, _| {}),
        )
}

fn label() -> impl IntoElement {
    TooltipLabel::new("Settings")
}

#[cfg(test)]
mod tests {
    use saseon::TestAppContext;

    use super::super::Part;
    use super::super::tests::open;

    #[saseon::test]
    fn tab_shows_the_tip_of_what_it_reaches(cx: &mut TestAppContext) {
        let (_, mut window) = open(cx, Part::Tooltip, "tooltip");
        assert!(window.debug_bounds("tip").is_none());
        // Tab
        window.simulate_keystrokes("tab");
        window.run_until_parked();
        assert!(window.debug_bounds("tip").is_some());
    }
}
